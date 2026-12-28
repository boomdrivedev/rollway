//! The base places of a drive's bolts: what Rollway knows of each from
//! flume's store, and what a pass asks of flume for them. A bolt's place
//! makes its branch before its first unit starts, and is merged into its
//! repository's branch once its units have ended
//! (a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended). What is
//! due of a bolt, and which of flume's records are of it, are the rules' to
//! say ([`rollway_rules::due`], [`rollway_rules::records`]).
//!
//! Rollway's store holds a bolt's end, `v1.BoltClosed`, and not its start.
//! It holds each ask for its merge by a number, `v5.BoltMergeRequested`, and
//! the cancel of one, `v5.BoltMergeCancelRequested`, each before flume or the
//! merge queue is asked. Where the merge stands is flume's to say, so a pass
//! that stops at any point asks for nothing twice.

use std::collections::{BTreeMap, BTreeSet};

use livestore_schema::Event as _;
use rollway_rules::records::{bolt_launch, branch, has, Newest, Places};
use rollway_rules::{Bolt, BoltPlace, BoltStage, Standing, UnitState};
use serde_json::{json, Value};
use weir_resident::children::Run;

use super::follow::{changes, quoted, waits, Change, Followed, Told, What};
use super::run::Clones;
use super::{command_on, next_command, Host};
use crate::events::{v5, Event};
use crate::flume::{self, Launch, Place, Queued};
use crate::sluice;
use crate::store::drive_store::{MergeAsk, Runs};

/// The kind of a bolt's base place, which Rollway's own plugin holds.
const KIND: &str = "rollway/bolt";

/// What Rollway knows of the bolts' places.
#[derive(Default)]
pub(super) struct Bolts {
    /// Whether flume's store was read from its start, as the launch of a
    /// bolt's place can be older than Rollway's position.
    pub(super) read: bool,
    /// Each place that flume's records give.
    pub(super) places: Places,
    /// The bolts whose place flume made for this command.
    made: BTreeSet<String>,
    /// Why nothing more is done of a bolt in this pass, by its id.
    pub(super) refused: BTreeMap<String, Change>,
    /// The submission of each bolt whose merge is asked for, by the bolt's
    /// id: its number in the merge queue, and the branch that it lands on.
    submissions: BTreeMap<String, (String, Option<String>)>,
}

/// The record that `bolt` changed by `change`.
pub(super) fn change_of(bolt: &Bolt, change: What) -> Change {
    Change::of(&bolt.repository, &branch(&bolt.name), change)
}

/// The command that drops `bolt` of the drive `drive`.
pub(super) fn drops(bolt: &Bolt, drive: &str) -> String {
    let (name, repository) = (&bolt.name, &bolt.repository);
    let command = format!("rollway drop --bolt {name} --repository {repository}");
    command_on(drive, &command)
}

/// The place of `bolt` of the drive `drive` in its repository's clone.
pub(super) fn followed(
    bolt: &Bolt,
    drive: &str,
    run: &dyn Run,
    clones: &mut Clones,
) -> Result<Followed, String> {
    Ok(Followed {
        repository: bolt.repository.clone(),
        name: branch(&bolt.name),
        place: flume::place_name(KIND, &bolt.name),
        id: None,
        folder: clones.folder(run, &bolt.repository)?,
        given: None,
        drop_command: Some(drops(bolt, drive)),
    })
}

/// Where the live place `place` of a bolt stands, by its request to the
/// merge queue.
///
/// That nobody asked comes first: the merge queue's newest request is still
/// the failed one once a fix of it has landed. flume says it itself, so an
/// ask that the merge queue has not taken yet is not made twice. A
/// submission that is withdrawn leaves the bolt unasked where `ask`, the
/// newest ask that Rollway's store holds, was taken back or never reached
/// flume. One that a person withdrew waits for the person.
fn stage(place: &Place, ask: Option<&MergeAsk>) -> BoltStage {
    if place.is_unsubmitted() {
        return BoltStage::BranchCreated;
    }
    let withdrawn = place.submission.as_ref();
    let withdrawn = withdrawn.filter(|given| given.is_withdrawn());
    if let Some((given, ask)) = withdrawn.zip(ask) {
        if ask.is_canceled || given.submits < ask.number {
            return BoltStage::BranchCreated;
        }
    }
    match place.submission.as_ref().and_then(|given| given.queued()) {
        Some((_, Queued::Failed(_))) => BoltStage::MergeFailed,
        _ => BoltStage::MergeRequested,
    }
}

/// `place`, the place of a bolt whose newest ask is `ask`, as a person reads
/// it: one whose submission Rollway itself took back waits for no person.
pub(super) fn as_told(mut place: Place, ask: Option<&MergeAsk>) -> Place {
    let is_withdrawn = |place: &Place| {
        let given = place.submission.as_ref();
        given.is_some_and(|given| given.is_withdrawn())
    };
    if is_withdrawn(&place) && stage(&place, ask) == BoltStage::BranchCreated {
        place.waiting_on = None;
    }
    place
}

/// The event `name` of the ask numbered `number` for the merge of `bolt` of
/// `drive`, with the fields `more`. A drive with no cloud counts no attempts
/// at a bolt's place, so its launch is that of its first.
fn of_ask(
    name: &str,
    (drive, bolt): (&str, &Bolt),
    number: i64,
    at: &str,
    more: Value,
) -> Result<Event, String> {
    let mut args = json!({
        "bolt": bolt.bolt,
        "launch": bolt_launch(drive, &bolt.bolt, 1),
        "request_number": number,
        "at": at,
    });
    if let (Some(args), Value::Object(more)) = (args.as_object_mut(), more) {
        args.extend(more);
    }
    Event::write(name, args).map_err(|why| why.to_string())
}

/// The ask for the merge of `bolt` of `drive` at `head`, where `ask` is the
/// newest that the store holds, as the store holds it from then on and as
/// its event; none where `ask` asks for that head already, and so is made
/// again under its number.
pub(super) fn next_ask(
    of: (&str, &Bolt),
    ask: Option<&MergeAsk>,
    head: &str,
    at: &str,
) -> Result<Option<(MergeAsk, Event)>, String> {
    if ask.is_some_and(|ask| !ask.is_canceled && ask.head.as_deref() == Some(head)) {
        return Ok(None);
    }
    let next = MergeAsk {
        number: ask.map_or(1, |ask| ask.number + 1),
        head: Some(head.to_owned()),
        is_canceled: false,
    };
    let name = v5::BoltMergeRequested::NAME;
    let event = of_ask(name, of, next.number, at, json!({ "head": head }))?;
    Ok(Some((next, event)))
}

/// The cancel of `ask`, the newest ask for the merge of `bolt` of `drive`, as
/// the store holds the ask from then on and as its event; none where it was
/// taken back already. An ask that the store does not hold is the first.
pub(super) fn cancel_of(
    of: (&str, &Bolt),
    ask: Option<&MergeAsk>,
    at: &str,
) -> Result<Option<(MergeAsk, Event)>, String> {
    if ask.is_some_and(|ask| ask.is_canceled) {
        return Ok(None);
    }
    let canceled = MergeAsk {
        number: ask.map_or(1, |ask| ask.number),
        head: ask.and_then(|ask| ask.head.clone()),
        is_canceled: true,
    };
    let name = v5::BoltMergeCancelRequested::NAME;
    let event = of_ask(name, of, canceled.number, at, json!({}))?;
    Ok(Some((canceled, event)))
}

/// The record that the ask for the merge of `bolt` is taken back.
pub(super) fn taken_back(bolt: &Bolt) -> Change {
    let words = "a new unit joined it, so the ask for its merge is taken back";
    change_of(bolt, What::MergeCanceled).with_words(words)
}

impl Bolts {
    /// Forgets what the last pass was refused, so that this one asks again.
    pub(super) fn begin(&mut self) {
        self.refused.clear();
        self.submissions.clear();
    }

    /// What is known of the place of each open bolt of `standing`. flume is
    /// asked for the status of a place only where its merge can have been
    /// asked for: a unit of the bolt has merged and none runs.
    pub(super) fn known(
        &mut self,
        run: &dyn Run,
        standing: &Standing,
        runs: &Runs,
        (drive, recipient): (&str, Option<&str>),
        clones: &mut Clones,
    ) -> Vec<BoltPlace> {
        let mut known = Vec::new();
        for bolt in standing.plan.bolts.iter().filter(|bolt| bolt.is_open()) {
            let stage = match self.places.newest(standing, &runs.entered, bolt) {
                Newest::None if self.made.contains(&bolt.bolt) => BoltStage::BranchCreated,
                Newest::None => continue,
                Newest::Merged(..) => BoltStage::Merged,
                Newest::Dropped => {
                    let words = "its place was dropped, so start it again";
                    let change = match clones.folder(run, &bolt.repository) {
                        Ok(folder) => Change {
                            command: Some(format!(
                                "flume launch --kind {KIND} --name {} --repository {} --drive {drive} --recipient {}",
                                bolt.name,
                                quoted(&folder),
                                quoted(recipient.unwrap_or(flume::RECIPIENT).as_ref()),
                            )),
                            drop_command: Some(drops(bolt, drive)),
                            ..change_of(bolt, What::Waits).with_words(words)
                        },
                        Err(why) => {
                            change_of(bolt, What::Waits).with_words(format!("{words}; {why}"))
                        }
                    };
                    self.refused.insert(bolt.bolt.clone(), change);
                    BoltStage::Dropped
                }
                Newest::Live(_)
                    if has(standing, bolt, UnitState::Started)
                        || !has(standing, bolt, UnitState::Merged) =>
                {
                    BoltStage::BranchCreated
                }
                Newest::Live(_) => {
                    let read = followed(bolt, drive, run, clones)
                        .and_then(|unit| flume::status(run, &unit.folder, &unit.place));
                    match read {
                        Ok(Some(place)) => {
                            let given = place.submission.as_ref();
                            if let Some((given, (id, _))) =
                                given.and_then(|given| Some((given, given.queued()?)))
                            {
                                let target = given.target().map(str::to_owned);
                                let submission = (id.to_owned(), target);
                                self.submissions.insert(bolt.bolt.clone(), submission);
                            }
                            stage(&place, runs.merge_asks.get(&bolt.bolt))
                        }
                        // Its end is the next record of flume's store.
                        Ok(None) => BoltStage::MergeRequested,
                        Err(why) => {
                            let why = format!("flume does not say where its merge stands: {why}");
                            let change = change_of(bolt, What::NotRecorded).with_words(why);
                            self.refused.insert(bolt.bolt.clone(), change);
                            BoltStage::MergeRequested
                        }
                    }
                }
            };
            known.push(BoltPlace {
                bolt: bolt.bolt.clone(),
                stage,
                head_commit: self.places.head(bolt).map(str::to_owned),
            });
        }
        known
    }

    /// Asks flume for the place of `bolt`, which makes its branch or takes
    /// the one that stands.
    pub(super) fn start(
        &mut self,
        run: &dyn Run,
        bolt: &Bolt,
        drive: &str,
        recipient: Option<&str>,
        clones: &mut Clones,
    ) -> Option<Change> {
        let made = clones.folder(run, &bolt.repository).and_then(|folder| {
            let launch = Launch {
                drive: drive.to_owned(),
                repository: folder,
                kind: KIND.to_owned(),
                name: bolt.name.clone(),
                recipient: recipient.map(str::to_owned),
                ..Launch::default()
            };
            flume::launch(run, &launch).map_err(|why| why.words)
        });
        match made {
            Ok(_) => {
                self.made.insert(bolt.bolt.clone());
                Some(change_of(bolt, What::Started))
            }
            Err(why) => {
                let change = Change {
                    command: flume::unlocked(&why),
                    ..change_of(bolt, What::NotStarted).with_words(why)
                };
                self.refused.insert(bolt.bolt.clone(), change);
                None
            }
        }
    }

    /// Holds back the merge of `bolt`, whose units an approval that does not
    /// verify changed because of `why`, for the person to ask for.
    pub(super) fn unverified(
        &mut self,
        run: &dyn Run,
        bolt: &Bolt,
        drive: &str,
        why: &str,
        clones: &mut Clones,
    ) {
        let words = format!(
            "{why}; it changed which units the bolt holds, so read what it holds and ask for its merge yourself"
        );
        let change = Change {
            command: followed(bolt, drive, run, clones)
                .ok()
                .map(|unit| unit.flume("retry", "--submission")),
            ..change_of(bolt, What::Waits).with_words(words)
        };
        self.refused.insert(bolt.bolt.clone(), change);
    }

    /// Asks flume for the merge of `bolt`, whose ask Rollway's store holds.
    pub(super) fn request_merge(
        &mut self,
        run: &dyn Run,
        bolt: &Bolt,
        drive: &str,
        clones: &mut Clones,
    ) -> Option<Change> {
        let asked = followed(bolt, drive, run, clones)
            .and_then(|unit| flume::submit(run, &unit.folder, &unit.place));
        match asked {
            Ok(()) => {
                let words = "each unit has ended, so Sluice is asked to merge it";
                Some(change_of(bolt, What::MergeRequested).with_words(words))
            }
            Err(why) => {
                let why = format!("flume did not take the ask for its merge: {why}");
                let change = change_of(bolt, What::Waits).with_words(why);
                self.refused.insert(bolt.bolt.clone(), change);
                None
            }
        }
    }

    /// Does nothing more of `bolt` in this pass, as Rollway's store did not
    /// take the ask for its merge, or its cancel, because of `why`.
    pub(super) fn not_recorded(&mut self, bolt: &Bolt, why: &str) {
        let why = format!("Rollway's store does not hold the ask for its merge: {why}");
        let change = change_of(bolt, What::NotRecorded).with_words(why);
        self.refused.insert(bolt.bolt.clone(), change);
    }

    /// Whether flume named the submission of `bolt` in this pass, so that
    /// the ask for its merge can be taken back.
    pub(super) fn is_submitted(&self, bolt: &Bolt) -> bool {
        self.submissions.contains_key(&bolt.bolt)
    }

    /// Asks the merge queue to take the submission of `bolt` out, whose
    /// newest ask `ask` was taken back in Rollway's store, and gives whether
    /// flume's store shows that it is out. Until it does, flume takes no
    /// launch on the bolt's branch.
    pub(super) fn take_back(
        &self,
        run: &dyn Run,
        (drive, bolt): (&str, &Bolt),
        ask: Option<&MergeAsk>,
        clones: &mut Clones,
    ) -> Result<bool, String> {
        let Some((id, target)) = self.submissions.get(&bolt.bolt) else {
            return Ok(false);
        };
        let unit = followed(bolt, drive, run, clones)?;
        sluice::withdraw(run, &unit.folder, id, target.as_deref())?;
        let place = flume::status(run, &unit.folder, &unit.place)?;
        Ok(place.is_some_and(|place| stage(&place, ask) == BoltStage::BranchCreated))
    }

    /// Whether a pass can go further than the last one with the bolt `bolt`,
    /// whose newest ask `ask` is due to be taken back, now that flume gives
    /// its place as `place`: no submission holds its branch, the merge queue
    /// holds one that the last pass did not know, or that pass was refused.
    pub(super) fn is_freed(&self, bolt: &str, place: &Place, ask: Option<&MergeAsk>) -> bool {
        let queued = place.submission.as_ref().and_then(|given| given.queued());
        let known = self.submissions.get(bolt).map(|(id, _)| id.as_str());
        stage(place, ask) != BoltStage::MergeRequested
            || queued.is_some_and(|(id, _)| Some(id) != known)
            || self.refused.contains_key(bolt)
    }

    /// The close of each open bolt of `standing` that has merged, as the
    /// arguments of `v1.BoltClosed`, with the bolt.
    pub(super) fn closes<'a>(
        &'a self,
        standing: &'a Standing,
        entered: &BTreeMap<String, String>,
    ) -> Vec<(&'a Bolt, serde_json::Value)> {
        let closes = self.places.closes(standing, entered).into_iter();
        closes
            .map(|(bolt, launch, end)| {
                let close = json!({
                    "bolt": bolt.bolt, "branch": launch.base, "revision": end.commit, "at": end.ended_at,
                });
                (bolt, close)
            })
            .collect()
    }
}

/// The record that the manual bolt `bolt` waits for an approval of its head
/// `head`, with the command that gives it, and says where an approval that
/// it has does not verify.
pub(super) fn approval_awaited(
    host: &Host,
    bolt: &Bolt,
    head: Option<&str>,
    is_refused: bool,
) -> Change {
    let words = if is_refused {
        "its units have merged, and an approval of it does not verify, so it waits for yours"
    } else {
        "its units have merged, and it waits for your approval"
    };
    let head = head.unwrap_or("<commit>");
    let yes = format!("rollway approve --bolt {} --artifact {head}", bolt.name);
    Change {
        words: Some(words.to_owned()),
        command: Some(next_command(host, &yes)),
        ..change_of(bolt, What::Waits)
    }
}

/// How many times flume launched a place of `bolt` of the host's drive from
/// the moment `since` on, or why flume does not say.
pub(super) fn attempts(host: &Host, bolt: &Bolt, since: &str) -> Result<usize, String> {
    let read = flume::launches(&*host.run, host.store.drive().as_str(), 0)?;
    let mut places = Places::default();
    places.take(&read.records);
    Ok(places.attempts(bolt, since))
}

/// The command that gives up the place of the dropped `bolt`, or none where
/// flume names none that stands.
pub(super) fn dropped(host: &Host, bolt: &Bolt) -> Option<String> {
    let drive = host.store.drive().as_str();
    let unit = followed(bolt, drive, &*host.run, &mut Clones::default()).ok()?;
    let place = flume::status(&*host.run, &unit.folder, &unit.place).ok()?;
    place.map(|_| unit.flume("drop", ""))
}

/// Each open bolt of `standing` whose place was dropped, whose merge failed
/// or whose agent asks, by what flume gives now, with the commands that
/// answer it; or why flume gives nothing.
pub(super) fn waiting(host: &Host, standing: &Standing, runs: &Runs) -> Vec<Change> {
    if !standing.plan.bolts.iter().any(Bolt::is_open) {
        return Vec::new();
    }
    let (run, drive) = (&*host.run, host.store.drive().as_str());
    let mut bolts = Bolts::default();
    match flume::launches(run, drive, 0) {
        Ok(read) => bolts.places.take(&read.records),
        Err(why) => {
            let change = Change::of("", "flume's store", What::NotRecorded);
            return vec![change.with_words(why)];
        }
    }
    let clones = &mut Clones::default();
    bolts.known(run, standing, runs, (drive, None), clones);
    let mut said: Vec<Change> = bolts.refused.into_values().collect();
    let merges = merges(host, standing, &runs.merge_asks, clones);
    let merges = merges.into_values().flatten();
    said.extend(merges.filter(|change| change.change == What::Waits));
    said
}

/// Where the merge of each open bolt of `standing` whose units have ended
/// stands, as flume's status of its place gives it, with what each live fix
/// of it waits for from a person, or why flume gives none, by the bolt's id.
/// `asks` holds the newest ask for the merge of each.
pub(super) fn merges(
    host: &Host,
    standing: &Standing,
    asks: &BTreeMap<String, MergeAsk>,
    clones: &mut Clones,
) -> BTreeMap<String, Vec<Change>> {
    let open = standing.plan.bolts.iter().filter(|bolt| bolt.is_open());
    open.filter(|bolt| standing.plan.has_ended_units(&bolt.bolt))
        .map(|bolt| {
            let run = &*host.run;
            let drive = host.store.drive().as_str();
            let read = followed(bolt, drive, run, clones).and_then(|unit| {
                let place = flume::status(run, &unit.folder, &unit.place)?;
                Ok((unit, place))
            });
            let said = match read {
                Ok((unit, Some(place))) => {
                    let place = as_told(place, asks.get(&bolt.bolt));
                    let now = (host.clock)();
                    let mut said = changes(&mut Told::default(), &unit, &place, &[], now);
                    for fix in place.fixes.iter().filter(|fix| fix.ended == "live") {
                        said.extend(asked(run, &unit.fix(fix)));
                    }
                    said
                }
                Ok((_, None)) => Vec::new(),
                Err(why) => vec![change_of(bolt, What::NotRecorded).with_words(why)],
            };
            (bolt.bolt.clone(), said)
        })
        .collect()
}

/// What the place of `unit` waits for from a person, or why flume does not
/// say it; none where it waits for nobody.
pub(super) fn asked(run: &dyn Run, unit: &Followed) -> Option<Change> {
    match flume::status(run, &unit.folder, &unit.place) {
        Ok(place) => waits(unit, &place?),
        Err(why) => {
            let change = Change::of(&unit.repository, &unit.name, What::NotRecorded);
            Some(change.with_words(why))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// While a fix of a bolt is live, flume can say that nobody asked for
    /// the merge: the bolt then does not count as unasked, or the same
    /// failed head is asked for again.
    #[test]
    fn a_bolt_with_a_live_fix_counts_as_asked() {
        let place = |ended: &str| -> Place {
            serde_json::from_value(json!({
                "submission": {"read": {"found": {"submission": {
                    "id": "3", "state": {"failed": {"words": "#3 failed on main."}},
                }}}},
                "fixes": [
                    {"name": "the-bolt-1", "place": "/places/1", "ended": "dropped"},
                    {"name": "the-bolt-2", "place": "/places/2", "ended": ended},
                ],
                "waiting_on": {"act": "retry", "why": "unsubmitted"},
            }))
            .unwrap()
        };
        assert_eq!(stage(&place("live"), None), BoltStage::MergeFailed);
        assert_eq!(stage(&place("landed"), None), BoltStage::BranchCreated);
    }

    /// A withdrawn submission leaves the bolt unasked where Rollway took its
    /// newest ask back, or where flume never took that ask. Where a person
    /// withdrew it, the ask is not made again.
    #[test]
    fn a_bolt_whose_submission_is_withdrawn() {
        let place = |submits: i64| -> Place {
            serde_json::from_value(json!({
                "submission": {
                    "read": {"found": {"submission": {"id": "3", "state": "withdrawn"}}},
                    "submits": submits, "verdict": "withdrawn",
                },
                "waiting_on": {"act": "retry", "why": "submission"},
            }))
            .unwrap()
        };
        let ask = |number, is_canceled| MergeAsk {
            number,
            head: None,
            is_canceled,
        };
        let is_unasked = |submits, ask: Option<MergeAsk>| {
            stage(&place(submits), ask.as_ref()) == BoltStage::BranchCreated
        };
        assert!(is_unasked(1, Some(ask(1, true))));
        assert!(is_unasked(1, Some(ask(2, false))));
        assert!(!is_unasked(2, Some(ask(2, false))));
        assert!(!is_unasked(1, None));
    }
}

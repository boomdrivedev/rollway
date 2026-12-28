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
use rollway_rules::{Bolt, BoltPlace, BoltStage, Standing, Unit, UnitState};
use serde_json::{json, Value};
use weir_bounded::{Halt, TRY_FOR};
use weir_resident::children::Run;

use super::follow::{changes, quoted, waits, Change, Followed, Told, What};
use super::places::Endings;
use super::record::Asks;
use super::run::Clones;
use super::{next_command, Host};
use crate::events::{v5, Event};
use crate::flume::{self, Hold, Launch, Place, Queued};
use crate::sheet::title_of;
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
    /// Why flume refused the priority of a bolt's launch, until the pass
    /// says it.
    pub(super) no_priority: Option<String>,
    /// Why nothing more is done of a bolt in this pass, by its id.
    pub(super) refused: BTreeMap<String, Change>,
    /// The submission of each bolt whose merge is asked for, by the bolt's
    /// id: its number in the merge queue, and the branch that it lands on.
    submissions: BTreeMap<String, (String, Option<String>)>,
    /// The places that a follow's looks found since the last pass, by the
    /// bolt's id, or none for a single pass, which reads each itself. No pass
    /// of a follow waits for flume's status of a bolt.
    pub(super) looked: Option<BTreeMap<String, Place>>,
    /// The ends that a follow asks for beside its passes, or none for a
    /// single pass, which waits for each.
    pub(super) endings: Option<Endings>,
}

/// What a person calls `bolt`: its goal.
pub(super) fn goal_of(bolt: &Bolt) -> String {
    bolt.goal.trim().trim_end_matches('.').to_owned()
}

/// The record that `bolt` changed by `change`.
pub(super) fn change_of(bolt: &Bolt, change: What) -> Change {
    Change::of(&bolt.repository, &branch(&bolt.name), change).titled(goal_of(bolt))
}

/// The place of `bolt` in its repository's clone.
pub(super) fn followed(
    bolt: &Bolt,
    run: &dyn Run,
    clones: &mut Clones,
) -> Result<Followed, String> {
    Ok(Followed {
        repository: bolt.repository.clone(),
        name: branch(&bolt.name),
        title: goal_of(bolt),
        heading: None,
        place: flume::place_name(KIND, &bolt.name),
        id: None,
        folder: clones.folder(run, &bolt.repository)?,
        given: None,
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

/// Whether nobody asked for the merge of what the bolt's place `place` holds
/// now, whose newest ask is `ask`, or Rollway took that ask back.
pub(super) fn is_unasked(place: &Place, ask: Option<&MergeAsk>) -> bool {
    stage(place, ask) == BoltStage::BranchCreated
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
        (drive, recipient, priority): (&str, Option<&str>, Option<i64>),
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
                                "flume launch --kind {KIND} --name {} --repository {} --drive {drive} --recipient {}{}",
                                bolt.name,
                                quoted(&folder),
                                quoted(recipient.unwrap_or(flume::RECIPIENT).as_ref()),
                                priority.map_or_else(String::new, |priority| format!(
                                    " --priority {priority}"
                                )),
                            )),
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
                    let read = match &mut self.looked {
                        Some(looked) => Ok(looked.remove(&bolt.bolt)),
                        None => followed(bolt, run, clones)
                            .and_then(|unit| flume::status(run, &unit.folder, &unit.place)),
                    };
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
                        // Its end is the next record of flume's store, or the
                        // next look finds where it stands.
                        Ok(None) => BoltStage::MergeRequested,
                        Err(why) => {
                            let why = format!("flume does not say where its merge stands: {why}");
                            let change = change_of(bolt, What::NotRead).with_words(why);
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
        // What no pass took says nothing of a later one.
        if let Some(looked) = &mut self.looked {
            looked.clear();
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
        priority: Option<i64>,
        clones: &mut Clones,
    ) -> Option<Change> {
        let made = clones.folder(run, &bolt.repository).and_then(|folder| {
            let launch = Launch {
                drive: drive.to_owned(),
                repository: folder,
                kind: KIND.to_owned(),
                name: bolt.name.clone(),
                recipient: recipient.map(str::to_owned),
                priority,
                ..Launch::default()
            };
            flume::launch(run, &launch)
        });
        match made {
            Ok(place) => {
                self.no_priority = self.no_priority.take().or(place.no_priority);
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
        why: &str,
        clones: &mut Clones,
    ) {
        let words = format!(
            "{why}; it changed which units the bolt holds, so read what it holds and ask for its merge yourself"
        );
        let change = Change {
            command: followed(bolt, run, clones)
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
        clones: &mut Clones,
    ) -> Option<Change> {
        let asked = followed(bolt, run, clones)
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
        let why = format!(
            "Rollway's store does not hold the ask for its merge: {why}; the next pass tries again"
        );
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
        bolt: &Bolt,
        ask: Option<&MergeAsk>,
        clones: &mut Clones,
    ) -> Result<bool, String> {
        let Some((id, target)) = self.submissions.get(&bolt.bolt) else {
            return Ok(false);
        };
        let unit = followed(bolt, run, clones)?;
        sluice::withdraw(run, &unit.folder, id, target.as_deref())?;
        // A follow's next look finds it.
        if self.looked.is_some() {
            return Ok(false);
        }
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

/// Where flume says that a started unit stands, or a bolt whose units have
/// ended.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Stands {
    /// What a person is told of it: what it waits for from them, where its
    /// merge stands, or why flume refuses to say it.
    pub(super) said: Vec<Change>,
    /// The head of its branch, where flume gives it.
    pub(super) head: Option<String>,
    /// Whether its own place waits for the person: not where it is on hold,
    /// nor where its agent asks a role.
    pub(super) is_for_a_person: bool,
    /// The hold that covers the next move of its own place.
    pub(super) hold: Option<Hold>,
    /// The role that its own agent asks.
    pub(super) role: Option<String>,
    /// The hold of a fix of it.
    pub(super) fix_hold: Option<Hold>,
    /// The role that the agent of a fix of it asks.
    pub(super) fix_role: Option<String>,
    pub(super) is_under_test: bool,
    /// Whether the merge queue sent it back.
    pub(super) is_sent_back: bool,
    /// Whether the agent of a fix of it waits for the person.
    pub(super) is_fix_asking: bool,
    /// Whether a fix of it is at work.
    pub(super) is_mended: bool,
}

impl Stands {
    /// Of `place`, the place of `unit`.
    fn of(unit: &Followed, place: &Place) -> Stands {
        let queued = place.submission.as_ref().and_then(|given| given.queued());
        let queued = queued.map(|(_, queued)| queued);
        let waits = waits(unit, place).map(|waits| waits.shown);
        let hold = waits.as_ref().and_then(|waits| waits.hold.clone());
        let role = match waits.as_ref().and_then(|waits| waits.asks.as_ref()) {
            Some(Asks::Role(role)) => Some(role.clone()),
            _ => None,
        };
        Stands {
            said: Vec::new(),
            head: place.head.clone(),
            is_for_a_person: waits.is_some() && hold.is_none() && role.is_none(),
            hold,
            role,
            is_under_test: queued == Some(Queued::UnderTest),
            is_sent_back: matches!(queued, Some(Queued::Failed(_))) && !place.is_unsubmitted(),
            ..Stands::default()
        }
    }

    /// That flume refuses to say it, by the record `why`.
    fn unsaid(why: Change) -> Stands {
        Stands {
            said: vec![why],
            ..Stands::default()
        }
    }

    /// Whether flume refuses to say where it stands.
    pub(super) fn is_unsaid(&self) -> bool {
        let mut said = self.said.iter();
        said.any(|change| change.change == What::NotRead)
    }
}

/// What a slow flume did not answer a command that does not wait for it.
#[derive(Default)]
pub(super) struct Unanswered {
    /// A place's one line: nothing more is then asked.
    pub(super) line: bool,
    /// A place's whole status: no other is then asked for its words.
    pub(super) status: bool,
}

impl Unanswered {
    /// Whether flume was slow with a read.
    pub(super) fn is_any(&self) -> bool {
        self.line || self.status
    }
}

/// Where the started unit `unit` stands; none where flume does not answer in
/// time, which `unanswered` then says.
pub(super) fn unit_stands(
    run: &dyn Run,
    unit: &Unit,
    clones: &mut Clones,
    unanswered: &mut Unanswered,
) -> Option<Stands> {
    let folder = match clones.folder(run, &unit.repository) {
        Ok(folder) => folder,
        Err(why) if flume::is_slow(&why) => {
            unanswered.line = true;
            return None;
        }
        Err(why) => {
            let change = Change::of(&unit.repository, &unit.name, What::NotRead);
            return Some(Stands::unsaid(change.with_words(why)));
        }
    };
    let unit = Followed {
        repository: unit.repository.clone(),
        name: unit.name.clone(),
        title: title_of(&unit.words, &unit.name),
        heading: None,
        place: flume::place_name(&unit.kind, &unit.name),
        id: None,
        folder,
        given: None,
    };
    place_stands(run, &unit, unanswered)
}

/// Where the place of `unit` stands; none where flume does not answer in
/// time, which `unanswered` then says.
///
/// The place's one line says whether it can wait for a person. Its whole
/// status, which gives the words, is asked only then. Where flume does not
/// give them in time, the line's own stand.
fn place_stands(run: &dyn Run, unit: &Followed, unanswered: &mut Unanswered) -> Option<Stands> {
    if unanswered.line {
        return None;
    }
    let refused = |why: String| {
        let change = Change::of(&unit.repository, &unit.name, What::NotRead);
        Some(Stands::unsaid(change.with_words(why)))
    };
    let (folder, place) = (&unit.folder, &unit.place);
    let line = match flume::line(run, &Halt::default(), TRY_FOR, folder, place) {
        Ok(Some(line)) if !line.goes_on() => line,
        Ok(_) => return Some(Stands::default()),
        Err(why) if flume::is_slow(&why) => {
            unanswered.line = true;
            return None;
        }
        Err(why) => return refused(why),
    };
    if !unanswered.status {
        match flume::status(run, folder, place) {
            Ok(Some(place)) => {
                return Some(Stands {
                    said: waits(unit, &place)
                        .into_iter()
                        .filter(|waits| waits.shown.hold.is_none())
                        .collect(),
                    ..Stands::of(unit, &place)
                })
            }
            Ok(None) => return Some(Stands::default()),
            Err(why) if flume::is_slow(&why) => unanswered.status = true,
            Err(why) => return refused(why),
        }
    }
    if line.is_held() {
        // The line says neither who holds it nor until when.
        return Some(Stands {
            hold: Some(Hold::default()),
            ..Stands::default()
        });
    }
    line.waits().then(|| Stands {
        said: vec![Change {
            command: Some(unit.flume("status", "")),
            ..Change::of(&unit.repository, &unit.name, What::Waits)
                .with_words(format!("{}, whose words flume gives here", line.state))
        }],
        is_for_a_person: true,
        ..Stands::default()
    })
}

/// Where the merge of `bolt` stands, whose units have ended and whose newest
/// ask is `ask`, as flume's status of its place gives it, with what each live
/// fix of it waits for from a person; none where flume does not answer in
/// time, which `unanswered` then says.
pub(super) fn merge_stands(
    host: &Host,
    bolt: &Bolt,
    ask: Option<&MergeAsk>,
    clones: &mut Clones,
    unanswered: &mut Unanswered,
) -> Option<Stands> {
    let run = &*host.run;
    let read = followed(bolt, run, clones).and_then(|unit| {
        let place = flume::status(run, &unit.folder, &unit.place)?;
        Ok((unit, place))
    });
    let (unit, place) = match read {
        Ok((unit, Some(place))) => (unit, as_told(place, ask)),
        Ok((_, None)) => return Some(Stands::default()),
        Err(why) if flume::is_slow(&why) => {
            unanswered.status = true;
            return None;
        }
        Err(why) => {
            let change = change_of(bolt, What::NotRead).with_words(why);
            return Some(Stands::unsaid(change));
        }
    };
    let mut stands = Stands::of(&unit, &place);
    stands.said = changes(&mut Told::default(), &unit, &place, &[], (host.clock)());
    stands.said.retain(|change| change.shown.hold.is_none());
    for fix in place.fixes.iter().filter(|fix| fix.ended == "live") {
        stands.is_mended = true;
        if let Some(fix) = place_stands(run, &unit.fix(fix), unanswered) {
            stands.is_fix_asking |= fix.is_for_a_person;
            stands.said.extend(fix.said);
            stands.fix_hold = stands.fix_hold.or(fix.hold);
            stands.fix_role = stands.fix_role.or(fix.role);
        }
    }
    Some(stands)
}

/// [`merge_stands`] of each open bolt of `standing` whose units have ended,
/// by the bolt's id, until flume is slow, which `unanswered` then says.
/// `asks` holds the newest ask for the merge of each.
pub(super) fn merges(
    host: &Host,
    standing: &Standing,
    asks: &BTreeMap<String, MergeAsk>,
    clones: &mut Clones,
    unanswered: &mut Unanswered,
) -> BTreeMap<String, Stands> {
    let mut merges = BTreeMap::new();
    let open = standing.plan.bolts.iter().filter(|bolt| bolt.is_open());
    for bolt in open.filter(|bolt| standing.plan.has_ended_units(&bolt.bolt)) {
        if unanswered.is_any() {
            break;
        }
        let ask = asks.get(&bolt.bolt);
        if let Some(stands) = merge_stands(host, bolt, ask, clones, unanswered) {
            merges.insert(bolt.bolt.clone(), stands);
        }
    }
    merges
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

//! The base places of a drive's bolts: what Rollway knows of each from
//! flume's store, and what a pass asks of flume for them. A bolt's place
//! makes its branch before its first unit starts, and is merged into its
//! repository's branch once its units have ended
//! (a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended). What is
//! due of a bolt, and which of flume's records are of it, are the rules' to
//! say ([`rollway_rules::due`], [`rollway_rules::records`]).
//!
//! Rollway's store holds a bolt's end, `v1.BoltClosed`, and neither its
//! start nor the ask for its merge: flume's store gives both, so a pass
//! that stops at any point asks for nothing twice.

use std::collections::{BTreeMap, BTreeSet};

use rollway_rules::records::{branch, has, Newest, Places};
use rollway_rules::{Bolt, BoltPlace, BoltStage, Standing, UnitState};
use serde_json::json;
use weir_resident::children::Run;

use super::follow::{changes, quoted, Change, Piece, Told, What};
use super::run::Clones;
use super::{command_on, next_command, Host};
use crate::flume::{self, Launch, Place, Queued};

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
pub(super) fn piece(
    bolt: &Bolt,
    drive: &str,
    run: &dyn Run,
    clones: &mut Clones,
) -> Result<Piece, String> {
    Ok(Piece {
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
/// ask that the merge queue has not taken yet is not made twice.
fn stage(place: &Place) -> BoltStage {
    if place.is_unsubmitted() {
        return BoltStage::BranchCreated;
    }
    match place.submission.as_ref().and_then(|given| given.queued()) {
        Some((_, Queued::Failed(_))) => BoltStage::MergeFailed,
        _ => BoltStage::MergeRequested,
    }
}

impl Bolts {
    /// Forgets what the last pass was refused, so that this one asks again.
    pub(super) fn begin(&mut self) {
        self.refused.clear();
    }

    /// What is known of the place of each open bolt of `standing`. flume is
    /// asked for the status of a place only where its merge can have been
    /// asked for: a unit of the bolt has merged and none runs.
    pub(super) fn known(
        &mut self,
        run: &dyn Run,
        standing: &Standing,
        entered: &BTreeMap<String, String>,
        (drive, recipient): (&str, Option<&str>),
        clones: &mut Clones,
    ) -> Vec<BoltPlace> {
        let mut known = Vec::new();
        for bolt in standing.plan.bolts.iter().filter(|bolt| bolt.is_open()) {
            let stage = match self.places.newest(standing, entered, bolt) {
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
                    let read = piece(bolt, drive, run, clones)
                        .and_then(|piece| flume::status(run, &piece.folder, &piece.place));
                    match read {
                        Ok(Some(place)) => stage(&place),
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
            command: piece(bolt, drive, run, clones)
                .ok()
                .map(|piece| piece.flume("retry", "--submission")),
            ..change_of(bolt, What::Waits).with_words(words)
        };
        self.refused.insert(bolt.bolt.clone(), change);
    }

    /// Asks flume for the merge of `bolt`.
    pub(super) fn request_merge(
        &mut self,
        run: &dyn Run,
        bolt: &Bolt,
        drive: &str,
        clones: &mut Clones,
    ) -> Option<Change> {
        let asked = piece(bolt, drive, run, clones)
            .and_then(|piece| flume::submit(run, &piece.folder, &piece.place));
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
    let piece = piece(bolt, drive, &*host.run, &mut Clones::default()).ok()?;
    let place = flume::status(&*host.run, &piece.folder, &piece.place).ok()?;
    place.map(|_| piece.flume("drop", ""))
}

/// Each open bolt of `standing` whose place was dropped, whose merge failed
/// or whose agent asks, by what flume gives now, with the commands that
/// answer it; or why flume gives nothing.
pub(super) fn waiting(
    host: &Host,
    standing: &Standing,
    entered: &BTreeMap<String, String>,
) -> Vec<Change> {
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
    bolts.known(run, standing, entered, (drive, None), clones);
    let mut said: Vec<Change> = bolts.refused.into_values().collect();
    let merges = merges(host, standing).into_values().flatten();
    said.extend(merges.filter(|change| change.change == What::Waits));
    said
}

/// Where the merge of each open bolt of `standing` whose units have ended
/// stands, as flume's status of its place gives it, or why flume gives none,
/// by the bolt's id.
pub(super) fn merges(host: &Host, standing: &Standing) -> BTreeMap<String, Vec<Change>> {
    let mut clones = Clones::default();
    let open = standing.plan.bolts.iter().filter(|bolt| bolt.is_open());
    open.filter(|bolt| standing.plan.has_ended_units(&bolt.bolt))
        .map(|bolt| {
            let run = &*host.run;
            let drive = host.store.drive().as_str();
            let read = piece(bolt, drive, run, &mut clones).and_then(|piece| {
                let place = flume::status(run, &piece.folder, &piece.place)?;
                Ok((piece, place))
            });
            let said = match read {
                Ok((piece, Some(place))) => {
                    changes(&mut Told::default(), &piece, &place, &[], (host.clock)())
                }
                Ok((_, None)) => Vec::new(),
                Err(why) => vec![change_of(bolt, What::NotRecorded).with_words(why)],
            };
            (bolt.bolt.clone(), said)
        })
        .collect()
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
        assert_eq!(stage(&place("live")), BoltStage::MergeFailed);
        assert_eq!(stage(&place("landed")), BoltStage::BranchCreated);
    }
}

//! The base places of a drive's bolts: what Rollway knows of each from
//! flume's store, and what a pass asks of flume for them. A bolt's place
//! makes its branch before its first unit starts, and is merged into its
//! repository's branch once its units have ended
//! (a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended). What is
//! due of a bolt is the rules' to say ([`rollway_rules::due`]).
//!
//! Rollway's store holds a bolt's end, `v1.BoltClosed`, and neither its
//! start nor the ask for its merge: flume's store gives both, so a pass
//! that stops at any point asks for nothing twice.

use std::collections::{BTreeMap, BTreeSet};

use rollway_rules::{Bolt, BoltPlace, BoltStage, Policy, Standing, Unit, UnitState};
use serde_json::json;
use weir_resident::children::Run;

use super::follow::{changes, quoted, Change, Piece, Told, What};
use super::run::{is_before, is_kind, Clones};
use super::{next_command, Host};
use crate::flume::{self, End, Fact, Launch, Launched, Place, Queued, Record};
use crate::store::drive_store::Started;

/// The kind of a bolt's base place, which Rollway's own plugin holds.
const KIND: &str = "rollway/bolt";

/// The name of each kind whose place is a bolt's: the kind of another
/// source serves as Rollway's own does.
const BOLT: &str = "bolt";

/// What Rollway knows of the bolts' places.
#[derive(Default)]
pub(super) struct Bolts {
    /// Whether flume's store was read from its start, as the launch of a
    /// bolt's place can be older than Rollway's position.
    pub(super) read: bool,
    /// Each launch with its end, in flume's order.
    places: Vec<(String, Launched, Option<End>)>,
    /// Each record that is no launch, in flume's order: a started unit's
    /// end that no run holds is taken again in each pass.
    ends: Vec<Record>,
    /// The bolts whose place flume made for this command.
    made: BTreeSet<String>,
    /// Why nothing more is done of a bolt in this pass, by its id.
    pub(super) refused: BTreeMap<String, Change>,
}

/// The newest place of a bolt.
enum Newest<'a> {
    None,
    /// Its place, by its id in flume's store.
    Live(&'a str),
    Merged(&'a Launched, &'a End),
    Dropped,
}

/// The branch of the bolt named `name`.
pub(super) fn branch(name: &str) -> String {
    format!("bolt/{name}")
}

fn units_of<'a>(standing: &'a Standing, bolt: &'a Bolt) -> impl Iterator<Item = &'a Unit> {
    let units = standing.plan.units.iter();
    units.filter(|unit| unit.bolt.as_ref() == Some(&bolt.bolt))
}

fn has(standing: &Standing, bolt: &Bolt, state: UnitState) -> bool {
    units_of(standing, bolt).any(|unit| unit.state == state)
}

/// The record that `bolt` changed by `change`.
pub(super) fn change_of(bolt: &Bolt, change: What) -> Change {
    Change::of(&bolt.repository, &branch(&bolt.name), change)
}

/// The place of `bolt` in its repository's clone.
pub(super) fn piece(bolt: &Bolt, run: &dyn Run, clones: &mut Clones) -> Result<Piece, String> {
    Ok(Piece {
        repository: bolt.repository.clone(),
        name: branch(&bolt.name),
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
    /// Takes `records`, each once, however often it is read.
    pub(super) fn take(&mut self, records: &[Record]) {
        for record in records {
            let is_launch = matches!(record.fact, Fact::Launch(_));
            let is_held = self.ends.iter().any(|held| held.number == record.number);
            if !is_launch && !is_held {
                self.ends.push(record.clone());
            }
            let held = self.places.iter().position(|each| each.0 == record.place);
            match (&record.fact, held) {
                (Fact::Launch(launch), None) => {
                    self.places
                        .push((record.place.clone(), launch.clone(), None));
                }
                (Fact::End(end), Some(at)) => {
                    self.places[at].2.get_or_insert_with(|| end.clone());
                }
                _ => {}
            }
        }
    }

    /// The ends up to the number `position` of the places in which the units
    /// of `started` run: no run of the plan holds them.
    pub(super) fn unheld(&self, started: &BTreeMap<String, Started>, position: i64) -> Vec<Record> {
        let runs = |place: &str| started.values().any(|started| started.place == place);
        let ends = self.ends.iter();
        ends.filter(|end| end.number <= position && runs(&end.place))
            .cloned()
            .collect()
    }

    /// The newest place of `bolt`. One that ended before the bolt was in
    /// the plan was an earlier bolt's of the same name: `entered` says when
    /// each queued unit entered it.
    fn newest(
        &self,
        standing: &Standing,
        entered: &BTreeMap<String, String>,
        bolt: &Bolt,
    ) -> Newest<'_> {
        let newest = self.places.iter().rev().find(|(_, launch, end)| {
            launch.name == bolt.name
                && launch.repository.as_ref() == Some(&bolt.repository)
                && is_kind(BOLT, &launch.kind)
                && end.as_ref().is_none_or(|end| end.outcome != "refused")
        });
        let Some((place, launch, end)) = newest else {
            return Newest::None;
        };
        let Some(end) = end else {
            return Newest::Live(place);
        };
        let has_run =
            has(standing, bolt, UnitState::Merged) || has(standing, bolt, UnitState::Started);
        let first = units_of(standing, bolt)
            .filter_map(|unit| entered.get(&unit.id))
            .reduce(|first, next| if is_before(next, first) { next } else { first });
        let is_earlier =
            !has_run && first.is_none_or(|first| is_before(&launch.launched_at, first));
        match end.outcome.as_str() {
            "landed" if has(standing, bolt, UnitState::Merged) => Newest::Merged(launch, end),
            "dropped" if !is_earlier => Newest::Dropped,
            _ => Newest::None,
        }
    }

    /// The head of the branch of `bolt`: the commit of the newest landing
    /// on it.
    fn head(&self, bolt: &Bolt) -> Option<&str> {
        let landed = self.places.iter().filter(|(_, launch, _)| {
            launch.base == branch(&bolt.name)
                && launch.repository.as_ref() == Some(&bolt.repository)
        });
        landed
            .filter_map(|(_, _, end)| end.as_ref())
            .filter_map(|end| Some((&end.ended_at, end.commit.as_deref()?)))
            .max()
            .map(|(_, commit)| commit)
    }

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
            let stage = match self.newest(standing, entered, bolt) {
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
                    let read = piece(bolt, run, clones)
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
                head_commit: self.head(bolt).map(str::to_owned),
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
            flume::launch(run, &launch)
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
        why: &str,
        clones: &mut Clones,
    ) {
        let words = format!(
            "{why}; it changed which units the bolt holds, so read what it holds and ask for its merge yourself"
        );
        let change = Change {
            command: piece(bolt, run, clones)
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
        clones: &mut Clones,
    ) -> Option<Change> {
        let asked = piece(bolt, run, clones)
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
        &self,
        standing: &'a Standing,
        entered: &BTreeMap<String, String>,
    ) -> Vec<(&'a Bolt, serde_json::Value)> {
        let open = standing.plan.bolts.iter().filter(|bolt| bolt.is_open());
        open.filter_map(|bolt| {
            let Newest::Merged(launch, end) = self.newest(standing, entered, bolt) else {
                return None;
            };
            let close = json!({
                "bolt": bolt.bolt, "branch": launch.base, "revision": end.commit, "at": end.ended_at,
            });
            Some((bolt, close))
        })
        .collect()
    }

    /// The id of the live place of `bolt` in flume's store.
    pub(super) fn live(
        &self,
        standing: &Standing,
        entered: &BTreeMap<String, String>,
        bolt: &Bolt,
    ) -> Option<&str> {
        match self.newest(standing, entered, bolt) {
            Newest::Live(place) => Some(place),
            _ => None,
        }
    }

    /// The end of the newest place named `name` on the branch `base` of
    /// `repository`, or none while it is live.
    pub(super) fn end_on(&self, repository: &str, base: &str, name: &str) -> Option<&End> {
        let newest = self.places.iter().rev().find(|(_, launch, _)| {
            launch.name == name
                && launch.base == base
                && launch.repository.as_deref() == Some(repository)
        })?;
        newest.2.as_ref()
    }

    /// The branch that the place of `bolt` was made from.
    pub(super) fn base(&self, bolt: &Bolt) -> Option<String> {
        let mut places = self.places.iter().rev();
        let place = places.find(|(_, launch, _)| {
            launch.name == bolt.name
                && launch.repository.as_ref() == Some(&bolt.repository)
                && is_kind(BOLT, &launch.kind)
        })?;
        Some(place.1.base.clone())
    }
}

/// The record that the manual bolt `bolt` waits for an approval of its head
/// `head`, with the command that gives it, and says where an approval that
/// it has does not verify.
pub(super) fn waits_for_approval(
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

/// Whether `bolt` is manual and its units have ended, and `place` is known
/// to wait for nothing but an approval.
pub(super) fn needs_approval(standing: &Standing, bolt: &Bolt, place: &BoltPlace) -> bool {
    bolt.policy == Some(Policy::Manual)
        && !bolt.held
        && place.stage == BoltStage::BranchCreated
        && standing.plan.has_ended_units(&bolt.bolt)
        && !bolt
            .approvals
            .iter()
            .any(|yes| Some(&yes.artifact) == place.head_commit.as_ref())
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
            let read = piece(bolt, run, &mut clones).and_then(|piece| {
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

//! What is due next of a plan: which bolt's place starts, which unit
//! starts, and which bolt's merge is asked for or whose ask is taken back
//! (a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended). It reads
//! the plan and what its caller knows of the bolts' places, and calls
//! nothing, so the command line on a drive with no cloud and the cloud do
//! what one function says.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::again::Taken;
use crate::plan::{Bolt, Plan, Policy, Standing, Unit, UnitState};
use crate::turns::turns;

/// What is known of the place of an open bolt. A bolt that no such record
/// names has no place yet, and so has one that is tried again, until its next
/// launch makes one: the place of an earlier launch is given no more.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoltPlace {
    pub bolt: String,
    pub stage: BoltStage,
    /// The last commit of the bolt's branch, which an approval names, or
    /// none where it is not known.
    #[serde(default)]
    pub head_commit: Option<String>,
}

/// Where the place of a bolt stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BoltStage {
    /// Its branch stands, and no request for its merge does.
    BranchCreated,
    MergeRequested,
    /// The merge queue sent its merge back.
    MergeFailed,
    Merged,
    /// It ended with nothing merged, and nothing starts it again by itself.
    Dropped,
}

/// One thing that is due, with the id of its bolt or its unit.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Due {
    /// The bolt's place is started, which makes its branch.
    StartBolt(String),
    StartUnit(String),
    /// The merge of the bolt into its repository's branch is asked for.
    RequestMerge(String),
    /// The ask for the merge of the bolt is taken back, since a unit joined
    /// the bolt after it.
    CancelMerge(String),
}

impl Plan {
    /// Whether each unit of the bolt `bolt` has merged or was dropped, and
    /// at least one has merged.
    pub fn has_ended_units(&self, bolt: &str) -> bool {
        let units = || self.units.iter().filter(|unit| is_in(unit, bolt));
        units().all(|unit| !unit.in_work()) && units().any(|unit| unit.state == UnitState::Merged)
    }
}

/// What is due of `standing` now, where `places` is what is known of its
/// bolts: in the order of the repositories' names, each repository's bolts
/// in the order of its line and then its units with no bolt.
///
/// A bolt's place is due before its first unit, and its units once its
/// branch stands and while no request for its merge does. Its merge is due
/// once its units have ended, and for a manual bolt once an approval names
/// its head. While its merge is asked for and a unit of it is queued, the
/// ask is due to be taken back, and the unit once no ask stands. Of a held
/// bolt nothing is due, nor of one that came back, until a member's retry.
/// Its place is then due again, also where each unit of it has merged.
///
/// A unit that is tried again is not due while it waits for planning
/// ([`Standing::waits_for_planning`]), where `taken` are the amendments that the
/// places of ended tries took.
pub fn due(standing: &Standing, places: &[BoltPlace], taken: &[Taken]) -> Vec<Due> {
    let plan = &standing.plan;
    let turns = turns(standing, taken);
    let start = |unit: &&Unit| Due::StartUnit(unit.id.clone());
    let lines = plan.lines.keys().map(String::as_str);
    let repositories: BTreeSet<&str> = lines
        .chain(turns.iter().map(|unit| unit.repository.as_str()))
        .collect();
    let mut due = Vec::new();
    for repository in repositories {
        for id in plan.lines.get(repository).into_iter().flatten() {
            let Some(bolt) = plan.bolt(id).filter(|bolt| is_at_work(bolt)) else {
                continue;
            };
            let place = places.iter().find(|place| place.bolt == *id);
            match place.map(|place| place.stage) {
                None => {
                    let mut units = plan.units.iter().filter(|unit| is_in(unit, id));
                    let is_again = !standing.bolt_tries(id).is_empty();
                    if units.any(|unit| {
                        unit.state == UnitState::Queued
                            || is_again && unit.state != UnitState::Dropped
                    }) {
                        due.push(Due::StartBolt(id.clone()));
                    }
                }
                Some(BoltStage::BranchCreated | BoltStage::MergeFailed) => {
                    due.extend(turns.iter().filter(|unit| is_in(unit, id)).map(start));
                    if place.is_some_and(|place| {
                        is_ready(plan, bolt, place) && is_let_through(bolt, place)
                    }) {
                        due.push(Due::RequestMerge(id.clone()));
                    }
                }
                Some(BoltStage::MergeRequested) => {
                    let mut units = plan.units.iter().filter(|unit| is_in(unit, id));
                    if units.any(|unit| unit.state == UnitState::Queued) {
                        due.push(Due::CancelMerge(id.clone()));
                    }
                }
                Some(BoltStage::Merged | BoltStage::Dropped) => {}
            }
        }
        let with_no_bolt = turns
            .iter()
            .filter(|unit| unit.repository == repository && unit.bolt.is_none());
        due.extend(with_no_bolt.map(start));
    }
    due
}

/// Whether something can be due of `bolt`: it is open, and it waits for
/// no answer.
fn is_at_work(bolt: &Bolt) -> bool {
    bolt.is_open() && !bolt.came_back
}

fn is_in(unit: &Unit, bolt: &str) -> bool {
    unit.bolt.as_deref() == Some(bolt)
}

/// Whether `bolt` of `plan`, whose place is `place`, waits for nothing but an
/// approval of its head: its merge is due once one names it.
pub fn waits_for_approval(plan: &Plan, bolt: &Bolt, place: &BoltPlace) -> bool {
    is_ready(plan, bolt, place) && !is_let_through(bolt, place)
}

/// Whether the merge of `bolt` at `place` waits for nothing, or for an
/// approval alone: the bolt is open and not back, its units have ended, and
/// nobody has asked for its merge.
fn is_ready(plan: &Plan, bolt: &Bolt, place: &BoltPlace) -> bool {
    is_at_work(bolt) && place.stage == BoltStage::BranchCreated && plan.has_ended_units(&bolt.bolt)
}

/// Whether the merge of `bolt` at the head of `place` waits for no approval
/// (an-approval-lets-through-only-the-artifact-it-names).
fn is_let_through(bolt: &Bolt, place: &BoltPlace) -> bool {
    bolt.policy != Some(Policy::Manual)
        || bolt
            .approvals
            .iter()
            .any(|approval| Some(&approval.artifact) == place.head_commit.as_ref())
}

//! What is due next of a plan: which bolt's place starts, which unit
//! starts, and which bolt's merge is asked for or whose ask is taken back
//! (a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended). It reads
//! the plan and what its caller knows of the bolts' places, and calls
//! nothing, so the command line on a drive with no cloud and the cloud do
//! what one function says.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::plan::{Bolt, NewWork, Plan, Policy, Standing, Unit, UnitState};
use crate::records::{canceled_launches, Places};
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
/// A bolt's place is due while `places` gives none of it and any unit of it was
/// not dropped, also where each has started or merged: whoever makes the place
/// writes the bolt's start first, where the plan holds none
/// (a-unit-starts-in-the-plan-before-its-launch-is-asked-for). Its units are due
/// once its branch stands and while no request for its merge does. Its merge is due
/// once its units have ended, and for a manual bolt once an approval names
/// its head. While its merge is asked for and a unit of it is queued, the
/// ask is due to be taken back, and the unit once no ask stands. Of a held
/// bolt nothing is due, nor of one that came back, until a member's retry.
/// Its place is then due again.
///
/// While new work may not start in the drive ([`Standing::new_work`]), no unit is
/// due, nor the place of a bolt of which nothing has started. What has started goes
/// on to its landing, so an ask for a merge stands: taken back, it would leave the
/// bolt open with a unit that can't start.
pub fn due(standing: &Standing, places: &[BoltPlace]) -> Vec<Due> {
    let plan = &standing.plan;
    let turns = turns(standing);
    let may_start = standing.new_work == NewWork::Starts;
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
                    if (may_start || is_under_way(plan, bolt))
                        && units.any(|unit| unit.state != UnitState::Dropped)
                    {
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
                    if may_start && units.any(|unit| unit.state == UnitState::Queued) {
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

/// How much of a plan a run would take further, as [`for_a_run`] counts it. One
/// bolt can be in more than one of the counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ForARun {
    /// The queued units whose turn has come.
    pub with_turn: usize,
    /// The units that have started and not ended.
    pub started: usize,
    /// The bolts whose units have ended and whose merge is let through.
    pub merges: usize,
    /// The bolts whose place is to be made.
    pub places: usize,
    /// The bolts whose merge was asked for and has not ended.
    pub asked: usize,
    /// The launches that a member took back, whose place flume can still make.
    pub taken_back: usize,
}

impl ForARun {
    /// Whether a run has anything to take further.
    pub fn is_any(&self) -> bool {
        *self != ForARun::default()
    }
}

/// Counts what of `standing` a run would take further, where `places` is what is
/// known of its bolts, as [`due`] reads them. What waits for an answer counts for
/// nothing: a unit or a bolt that came back, and a manual bolt with no approval of
/// the head of its place. A bolt with no place yet has no head, so any approval of
/// it counts.
pub fn for_a_run(standing: &Standing, places: &[BoltPlace]) -> ForARun {
    let plan = &standing.plan;
    let place_of = |bolt: &Bolt| places.iter().find(|place| place.bolt == bolt.bolt);
    let is_merged_next = |bolt: &&Bolt| {
        let is_let = match place_of(bolt) {
            Some(place) => is_let_through(bolt, place),
            None => bolt.policy != Some(Policy::Manual) || !bolt.approvals.is_empty(),
        };
        is_let && plan.has_ended_units(&bolt.bolt)
    };
    let is_asked = |bolt: &&Bolt| {
        let stage = place_of(bolt).map(|place| place.stage);
        matches!(
            stage,
            Some(BoltStage::MergeRequested | BoltStage::MergeFailed)
        )
    };
    let at_work = || plan.bolts.iter().filter(|bolt| is_at_work(bolt));
    let units = plan.units.iter();
    let started = units.filter(|unit| unit.state == UnitState::Started);
    let due = due(standing, places);
    let starts = due.iter().filter(|due| matches!(due, Due::StartBolt(_)));
    ForARun {
        with_turn: turns(standing).len(),
        started: started.count(),
        merges: at_work().filter(is_merged_next).count(),
        places: starts.count(),
        asked: at_work().filter(is_asked).count(),
        taken_back: canceled_launches(standing, &Places::default()).len(),
    }
}

/// Whether a record of flume's store, a launch or an end of the launch `record`, is of
/// the plan: the launch is one of `launches`, those that the starts in the plan name
/// of its units and its bolts, or one that ended with nothing merged, as a member took
/// it back or for another reason. A record that names no launch is of other work
/// (a-launch-belongs-to-the-unit-whose-start-names-its-id).
pub fn is_of_the_plan(
    standing: &Standing,
    launches: &BTreeSet<String>,
    record: Option<&str>,
) -> bool {
    let ended = || standing.tries.values().chain(standing.bolt_tries.values());
    record.is_some_and(|launch| {
        launches.contains(launch) || ended().flatten().any(|ran| ran.launch == launch)
    })
}

/// Whether something can be due of `bolt`: it is open, and it waits for
/// no answer.
fn is_at_work(bolt: &Bolt) -> bool {
    bolt.is_open() && !bolt.came_back
}

/// Whether work of `bolt` has started: its own try, or a unit of it, which may have
/// merged since.
fn is_under_way(plan: &Plan, bolt: &Bolt) -> bool {
    let mut units = plan.units.iter().filter(|unit| is_in(unit, &bolt.bolt));
    bolt.started || units.any(|unit| matches!(unit.state, UnitState::Started | UnitState::Merged))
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

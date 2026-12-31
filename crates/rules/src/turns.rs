//! The units whose turn has come: each queued unit whose start the judge
//! takes against the plan as it stands, and whose bolt has not come back. So one
//! that waits for planning has no turn, tried before or not, where the standing
//! says it, and none has one while new work may not start in the drive.

use std::collections::BTreeSet;

use crate::act::{Act, OnUnit};
use crate::judge::judge;
use crate::plan::{NewWork, Standing, Unit, UnitState};

/// Each unit of `standing` whose turn has come, in the order of the
/// repositories' names, each repository's bolts in the order of its line
/// and then its units with no bolt, and the units of one bolt in the order
/// of the plan.
///
/// The judge takes a start in a bolt that came back, since a place that
/// started just before is a fact, so that is read here: the bolt's units wait
/// until it is tried again.
///
/// There is none unless new work may start in the drive
/// ([`Standing::new_work`]), and [`held_back`] gives those that wait for it.
pub fn turns(standing: &Standing) -> Vec<&Unit> {
    match standing.new_work {
        NewWork::Starts => with_turn(standing),
        NewWork::Joining { .. } | NewWork::Unknown { .. } => Vec::new(),
    }
}

/// Each unit of `standing` that would have its turn if new work might start in its
/// drive, in the order of [`turns`]: it waits for that alone. There is none where
/// new work may start.
pub fn held_back(standing: &Standing) -> Vec<&Unit> {
    match standing.new_work {
        NewWork::Starts => Vec::new(),
        NewWork::Joining { .. } | NewWork::Unknown { .. } => with_turn(standing),
    }
}

/// Each unit of `standing` whose turn has come where new work may start.
fn with_turn(standing: &Standing) -> Vec<&Unit> {
    let plan = &standing.plan;
    let queued: Vec<&Unit> = plan
        .units
        .iter()
        .filter(|unit| unit.state == UnitState::Queued)
        .collect();
    let repositories: BTreeSet<&str> = queued.iter().map(|unit| unit.repository.as_str()).collect();
    let mut turns = Vec::new();
    for repository in repositories {
        let line = plan.lines.get(repository).into_iter().flatten();
        let bolts = line
            .filter(|bolt| plan.bolt(bolt).is_some_and(|bolt| !bolt.came_back))
            .map(|bolt| Some(bolt.as_str()));
        for bolt in bolts.chain([None]) {
            turns.extend(queued.iter().copied().filter(|unit| {
                unit.repository == repository
                    && unit.bolt.as_deref() == bolt
                    && starts(standing, unit)
            }));
        }
    }
    turns
}

/// Whether the judge takes the start of `unit`, over a copy of `standing`.
fn starts(standing: &Standing, unit: &Unit) -> bool {
    let start = Act::StartUnit(OnUnit {
        unit: unit.id.clone(),
    });
    judge(&mut standing.clone(), &start).is_ok()
}

//! The units whose turn has come: each queued unit whose start the judge
//! takes against the plan as it stands, and whose bolt is neither held nor back.

use std::collections::BTreeSet;

use crate::act::{Act, OnUnit};
use crate::judge::judge;
use crate::plan::{Standing, Unit, UnitState};

/// Each unit of `standing` whose turn has come, in the order of the
/// repositories' names, each repository's bolts in the order of its line
/// and then its units with no bolt, and the units of one bolt in the order
/// of the plan.
///
/// The judge takes a start in a held bolt, since a place that started just
/// before the hold is a fact, so the hold is read here, and so is a bolt that
/// came back, whose units wait until it is tried again.
pub fn turns(standing: &Standing) -> Vec<&Unit> {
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
            .filter(|bolt| {
                plan.bolt(bolt)
                    .is_some_and(|bolt| !bolt.held && !bolt.came_back)
            })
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

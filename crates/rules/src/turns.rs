//! The units whose turn has come: each queued unit whose start the judge
//! takes against the plan as it stands, whose bolt has not come back, and
//! which does not wait for planning.

use std::collections::BTreeSet;

use crate::act::{Act, OnUnit};
use crate::again::Taken;
use crate::judge::judge;
use crate::plan::{Standing, Unit, UnitState};

/// Each unit of `standing` whose turn has come, in the order of the
/// repositories' names, each repository's bolts in the order of its line
/// and then its units with no bolt, and the units of one bolt in the order
/// of the plan.
///
/// The judge takes a start in a bolt that came back, since a place that
/// started just before is a fact, so that is read here: the bolt's units wait
/// until it is tried again. So is a unit that waits for planning
/// ([`Standing::waits_for_planning`]), where `taken` are the amendments that
/// the places of ended tries took: the store's order does not say which they
/// are.
pub fn turns<'a>(standing: &'a Standing, taken: &[Taken]) -> Vec<&'a Unit> {
    let plan = &standing.plan;
    let queued: Vec<&'a Unit> = plan
        .units
        .iter()
        .filter(|unit| unit.state == UnitState::Queued)
        .filter(|unit| !standing.waits_for_planning(unit, taken))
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

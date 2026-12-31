//! The units whose turn has come: each queued unit whose start the judge
//! takes against the plan as it stands, and whose bolt has not come back. So one
//! that waits for planning has no turn, tried before or not, where the standing
//! says it, and none has one while new work may not start in the drive.

use crate::act::{Act, OnUnit};
use crate::judge::judge;
use crate::order::InOrder;
use crate::plan::{NewWork, Standing, Unit, UnitState};

/// Each unit of `standing` whose turn has come, in the order of
/// [`Standing::in_order`], over all repositories, and the units of one bolt in
/// the order of the plan.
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
    let units = standing.plan.units.iter();
    let queued: Vec<&Unit> = units
        .filter(|unit| unit.state == UnitState::Queued)
        .collect();
    let mut turns = Vec::new();
    for next in standing.in_order() {
        let is_of_it = |unit: &&Unit| match next {
            InOrder::Bolt(bolt) => !bolt.came_back && unit.bolt.as_ref() == Some(&bolt.bolt),
            InOrder::Unit(chore) => unit.id == chore.id,
        };
        let of_it = queued.iter().copied().filter(is_of_it);
        turns.extend(of_it.filter(|unit| starts(standing, unit)));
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

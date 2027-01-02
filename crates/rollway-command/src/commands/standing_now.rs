//! How the work of the plan stands now: where flume says that each started unit stands,
//! and the merge of each bolt whose units have ended. Each command that shows the plan
//! takes it from here, so that no two of them differ.

use std::collections::BTreeMap;

use rollway_rules::{Standing, UnitState};
use weir_resident::children::Run;

use super::bolts::{self, Stands, Unanswered};
use super::run::Clones;
use super::Host;
use crate::store::drive_store::Runs;

/// Where the work of the plan stands.
#[derive(Debug, Default)]
pub(super) struct StandingNow {
    /// Where flume says that a started unit or an ended bolt stands, by its id.
    pub(super) stands: BTreeMap<String, Stands>,
    /// Whether flume was slow, so that `stands` lacks what it did not say.
    pub(super) is_slow: bool,
}

/// Where each started unit and each ended bolt of `standing` stands, of which the store
/// holds `runs`. On a drive with the cloud, which runs its work itself, no other tool is
/// asked, and none is given.
pub(super) fn gathered(host: &Host, standing: &Standing, runs: &Runs) -> StandingNow {
    if host.store.syncing().is_some() {
        return StandingNow::default();
    }
    let (mut clones, mut unanswered) = (Clones::default(), Unanswered::of(host));
    let mut stands = bolts::merges(host, standing, runs, &mut clones, &mut unanswered);
    stands.extend(units_stand(
        &*host.run,
        standing,
        &mut clones,
        &mut unanswered,
    ));
    StandingNow {
        stands,
        is_slow: unanswered.is_any(),
    }
}

/// Where each started unit of `standing` stands, by its id. A run's places
/// belong to the drive, so no window is told of it. Once a place's one line
/// gets no answer in time, which `unanswered` says, no other is asked for,
/// and each stands as a run last knew it.
fn units_stand(
    run: &dyn Run,
    standing: &Standing,
    clones: &mut Clones,
    unanswered: &mut Unanswered,
) -> BTreeMap<String, Stands> {
    let units = standing.plan.units.iter();
    let mut all = BTreeMap::new();
    for unit in units.filter(|unit| unit.state == UnitState::Started) {
        if let Some(stands) = bolts::unit_stands(run, unit, clones, unanswered) {
            all.insert(unit.id.clone(), stands);
        }
    }
    all
}

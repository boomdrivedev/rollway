//! The one order in which a drive's work goes, over all its repositories: by
//! the yes that put it in the plan, the earliest first
//! (a-bolt-stands-in-the-order-of-the-first-milestone-it-serves, of the bolts
//! that serve no milestone). What starts, which merge is asked for and what
//! the plan lists take it from here.

use std::collections::{BTreeMap, BTreeSet};

use crate::plan::{is_no_event, Bolt, Plan, Standing, Unit};
use crate::proposal::ProposalState;

/// One thing that has a place in the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InOrder<'a> {
    /// An open bolt, whose units go in the plan's order.
    Bolt(&'a Bolt),
    /// A unit in work with no bolt.
    Unit(&'a Unit),
}

impl InOrder<'_> {
    fn repository(&self) -> &str {
        match self {
            InOrder::Bolt(bolt) => &bolt.repository,
            InOrder::Unit(unit) => &unit.repository,
        }
    }
}

/// A place in the order: the yes, then what one yes leaves open, which is the
/// repository as the approved proposals name them, a bolt before a unit with
/// none, and the plan's own order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Place {
    yes: u64,
    repository: usize,
    has_no_bolt: bool,
    at: usize,
}

/// The place in the store's order of the event `number`. What no numbered
/// event put in the plan, such as the work of a yes that is only tried out,
/// comes last.
fn yes(number: u64) -> u64 {
    if is_no_event(&number) {
        u64::MAX
    } else {
        number
    }
}

impl Standing {
    /// Each open bolt and each unit in work with no bolt, in the order in which
    /// the yeses put them in the plan.
    ///
    /// The bolts of one repository keep the order of its line, where a member
    /// can have moved one: together they hold the places that their yeses gave
    /// them, so a move changes nothing for another repository.
    pub fn in_order(&self) -> Vec<InOrder<'_>> {
        self.placed().into_iter().map(|(_, each)| each).collect()
    }

    fn placed(&self) -> Vec<(Place, InOrder<'_>)> {
        let plan = &self.plan;
        let named = self.named();
        let repository = |name: &str| {
            let mut named = named.iter();
            named.position(|each| *each == name).unwrap_or(usize::MAX)
        };
        let bolts = plan.bolts.iter().enumerate();
        let bolts: BTreeMap<&str, (usize, &Bolt)> = bolts
            .map(|(at, bolt)| (bolt.bolt.as_str(), (at, bolt)))
            .collect();
        let mut placed = Vec::new();
        for line in plan.lines.values() {
            let line = line.iter().filter_map(|id| bolts.get(id.as_str()));
            let line: Vec<(usize, &Bolt)> = line.copied().collect();
            let places = line.iter().map(|(at, bolt)| Place {
                yes: yes(bolt.entered_event),
                repository: repository(&bolt.repository),
                has_no_bolt: false,
                at: *at,
            });
            let mut places: Vec<Place> = places.collect();
            places.sort_unstable();
            let line = line.into_iter().map(|(_, bolt)| InOrder::Bolt(bolt));
            placed.extend(places.into_iter().zip(line));
        }
        let units = plan.units.iter().enumerate();
        let units = units.filter(|(_, unit)| unit.bolt.is_none() && unit.in_work());
        placed.extend(units.map(|(at, unit)| {
            let place = Place {
                yes: yes(unit.entered_event),
                repository: repository(&unit.repository),
                has_no_bolt: true,
                at,
            };
            (place, InOrder::Unit(unit))
        }));
        placed.sort_by_key(|(place, _)| *place);
        placed
    }

    /// Each unit of the plan: those of [`Standing::in_order`], a bolt's in the
    /// plan's order, and then each other one, as of a bolt that has landed.
    pub fn units_in_order(&self) -> Vec<&Unit> {
        let units = &self.plan.units;
        let mut ordered: Vec<&Unit> = Vec::new();
        for each in self.in_order() {
            match each {
                InOrder::Bolt(bolt) => ordered.extend(
                    units
                        .iter()
                        .filter(|unit| unit.bolt.as_ref() == Some(&bolt.bolt)),
                ),
                InOrder::Unit(unit) => ordered.push(unit),
            }
        }
        let given: BTreeSet<&str> = ordered.iter().map(|unit| unit.id.as_str()).collect();
        let left = units.iter().filter(|unit| !given.contains(&*unit.id));
        ordered.extend(left);
        ordered
    }

    /// The repositories `held` of the plan, each at the place of the first of
    /// its work in [`Standing::in_order`], and those with no open work last.
    /// Those of one yes stand as the approved proposals name them, then by
    /// name.
    pub fn repositories_in_order(&self, held: &BTreeSet<&str>) -> Vec<&str> {
        let placed = self.placed();
        let first = |repository: &str| {
            let mut placed = placed.iter();
            let first = placed.find(|(_, each)| each.repository() == repository);
            first.map_or(u64::MAX, |(place, _)| place.yes)
        };
        let mut ordered = self.named();
        ordered.retain(|repository| held.contains(repository));
        ordered.sort_by_key(|repository| first(repository));
        ordered
    }

    /// The repositories of the plan in the order in which the approved
    /// proposals name them, then by name.
    fn named(&self) -> Vec<&str> {
        let bolts = self.plan.bolts.iter().map(|bolt| bolt.repository.as_str());
        let units = self.plan.units.iter().map(|unit| unit.repository.as_str());
        let held: BTreeSet<&str> = bolts.chain(units).collect();
        let approved = self.proposals.iter();
        let approved = approved
            .filter(|proposal| proposal.state == ProposalState::Approved)
            .flat_map(|proposal| proposal.repositories.iter().map(String::as_str));
        let mut named: Vec<&str> = Vec::new();
        for repository in approved.chain(held.iter().copied()) {
            if held.contains(repository) && !named.contains(&repository) {
                named.push(repository);
            }
        }
        named
    }
}

/// The ids of the bolts and the units of `plan`.
pub(crate) fn ids(plan: &Plan) -> BTreeSet<String> {
    let bolts = plan.bolts.iter().map(|bolt| bolt.bolt.clone());
    let units = plan.units.iter().map(|unit| unit.id.clone());
    bolts.chain(units).collect()
}

/// Keeps `number`, that of the event just taken, on each bolt and each unit
/// that it put in `plan`, which held those of `before`.
pub(crate) fn numbered(plan: &mut Plan, before: &BTreeSet<String>, number: u64) {
    for bolt in &mut plan.bolts {
        if !before.contains(&bolt.bolt) {
            bolt.entered_event = number;
        }
    }
    for unit in &mut plan.units {
        if !before.contains(&unit.id) {
            unit.entered_event = number;
        }
    }
}

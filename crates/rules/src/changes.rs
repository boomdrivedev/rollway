//! What a proposal changes of the plan, read once for whoever shows it: of
//! each unit that it touches, whether it is new, changed or dropped, how the
//! plan held it before, the bolt that it came from and why it is dropped; and
//! of each bolt that it touches, whether it is new, changed or only named, its
//! name and goal before, the points that the proposal adds to it, and the units
//! in work that stay as they are
//! (a-bolt-plans-change-is-computed-by-code;
//! a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources).
//!
//! While the proposal waits, the plan is as it was before it. The answer that
//! ends a proposal changes the plan, or lets it go on, so the rules then keep
//! what the proposal touches as that answer found it, [`Proposal::found`]. A
//! standing written before they kept it says nothing of how an answered
//! proposal's units were.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::plan::{Bolt, Plan, Unit};
use crate::proposal::{Does, Proposal, Proposed, ProposedBolt, ProposedUnit};
use crate::proposing::View;

/// What a proposal does to a unit that it touches, for whoever shows it. A
/// unit that it moves is changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UnitIs {
    New,
    Changed,
    Dropped,
}

/// What a proposal does to a bolt that it touches, for whoever shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BoltIs {
    New,
    /// It gets another name or goal, or a unit that is in it, or was, is
    /// touched.
    Changed,
    /// The proposal names it and changes nothing of it.
    Named,
}

/// A unit that a proposal touches, by its id, with what the proposal changes
/// of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitChange {
    pub id: String,
    pub is: UnitIs,
    /// The unit as the plan held it before the proposal, or none where it is
    /// new.
    pub was: Option<Unit>,
    /// Where it came from, or none where it stays where it was.
    pub from: Option<CameFrom>,
    /// Why it is dropped, or none where code cannot say.
    pub why: Option<Replaced>,
}

/// Where a unit was before a proposal puts it elsewhere: its bolt and that
/// bolt's name, or none where it had no bolt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CameFrom {
    pub bolt: Option<String>,
    pub name: Option<String>,
}

/// A rule that another replaced, or a newer version of its own, each by its
/// id, `<name>@<version>`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Replaced {
    pub claim: String,
    pub by: String,
}

/// A bolt that a proposal touches, as the proposal leaves it, with what the
/// proposal changes of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoltChange {
    pub bolt: String,
    pub repository: String,
    pub name: String,
    pub goal: String,
    pub is: BoltIs,
    /// Its name and goal before the proposal, or none where it is new.
    pub was: Option<BoltWas>,
    /// The points that the proposal adds to it: those of its new units, and
    /// what its changed units gained. A dropped unit takes nothing off, and a
    /// moved one brings only what it gained.
    pub more_points: u32,
    /// Its units in work that the proposal leaves as they are, in the order of
    /// their ids.
    pub stays: Vec<Stays>,
}

/// A bolt's name and goal before a proposal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoltWas {
    pub name: String,
    pub goal: String,
}

/// A unit that a proposal leaves as it is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stays {
    pub id: String,
    pub name: String,
    pub words: String,
    pub points: u32,
}

impl Proposed {
    /// What the proposal changes of the unit whose id is `id`, or none where
    /// it does not touch it.
    pub fn unit_change(&self, id: &str) -> Option<&UnitChange> {
        self.unit_changes.iter().find(|change| change.id == id)
    }
}

/// The plan before `proposal`, whose answered ones keep it: `plan` as it
/// stands while the proposal waits. None for an answered proposal of a
/// standing written before the rules kept it.
pub(crate) fn before<'a>(proposal: &'a Proposal, plan: &'a Plan) -> Option<&'a Plan> {
    if proposal.waits() {
        Some(plan)
    } else {
        proposal.found.as_ref()
    }
}

/// What the proposal, as `view` holds it, touches of `plan`: each unit that it
/// touches, each bolt that it names or that one of these units is in, before it
/// or after, and each other unit in work of those bolts.
pub(crate) fn found(view: &View, plan: &Plan) -> Plan {
    let touched = view.units.keys().filter_map(|id| plan.unit(id));
    let was_in = touched.filter_map(|unit| unit.bolt.as_deref());
    let is_in = view.units.values().filter_map(|unit| unit.bolt.as_deref());
    let named = view.bolts.iter().map(|bolt| bolt.bolt.as_str());
    let bolts: BTreeSet<&str> = named.chain(is_in).chain(was_in).collect();
    let is_of_them = |unit: &Unit| {
        let is_in = |bolt: &str| bolts.contains(bolt);
        view.units.contains_key(&unit.id)
            || (unit.in_work() && unit.bolt.as_deref().is_some_and(is_in))
    };
    let mut found = Plan {
        bolts: bolts
            .iter()
            .filter_map(|id| plan.bolt(id))
            .map(|bolt| Bolt {
                approvals: Vec::new(),
                ..bolt.clone()
            })
            .collect(),
        units: plan
            .units
            .iter()
            .filter(|unit| is_of_them(unit))
            .cloned()
            .collect(),
        lines: BTreeMap::new(),
    };
    found.units.sort_by(|a, b| a.id.cmp(&b.id));
    found
}

/// `view`, a proposal over `plan` as it stands, with what it changes of
/// `before`, the plan before it, where that is known. `replaced` is what the
/// caller knows of the rules that were replaced.
pub(crate) fn read(
    view: View,
    before: Option<&Plan>,
    plan: &Plan,
    replaced: &[Replaced],
) -> Proposed {
    let unit_changes: Vec<UnitChange> = view
        .units
        .values()
        .map(|unit| unit_change(&view, unit, before, plan, replaced))
        .collect();
    let bolt_changes = touched_bolts(&view, &unit_changes)
        .into_iter()
        .map(|(id, repository)| bolt_change(&view, id, repository, &unit_changes, before, plan))
        .collect();
    Proposed {
        bolts: view.bolts,
        units: view.units.into_values().collect(),
        bolt_changes,
        unit_changes,
    }
}

/// The bolt `id` as the plan held it before the proposal, else as `plan` holds
/// it.
fn held<'a>(before: Option<&'a Plan>, plan: &'a Plan, id: &str) -> Option<&'a Bolt> {
    before
        .and_then(|before| before.bolt(id))
        .or_else(|| plan.bolt(id))
}

fn unit_change(
    view: &View,
    unit: &ProposedUnit,
    before: Option<&Plan>,
    plan: &Plan,
    replaced: &[Replaced],
) -> UnitChange {
    let was = before
        .and_then(|before| before.unit(&unit.id))
        .filter(|_| unit.does != Does::Add);
    let is = match unit.does {
        Does::Add => UnitIs::New,
        Does::Change | Does::Move => UnitIs::Changed,
        Does::Drop => UnitIs::Dropped,
    };
    let from = was
        .filter(|was| is == UnitIs::Changed && was.bolt != unit.bolt)
        .map(|was| CameFrom {
            bolt: was.bolt.clone(),
            name: was.bolt.as_ref().map(|id| {
                held(before, plan, id).map_or_else(|| id.clone(), |bolt| bolt.name.clone())
            }),
        });
    let why = (is == UnitIs::Dropped)
        .then(|| {
            let claims = was.map_or(&unit.claims, |was| &was.claims);
            claims
                .iter()
                .find_map(|claim| replacement(view, claim, before, replaced))
        })
        .flatten();
    UnitChange {
        id: unit.id.clone(),
        is,
        was: was.cloned(),
        from,
        why,
    }
}

/// The name of `claim`, `<name>@<version>`, without its version.
fn claim_name(claim: &str) -> &str {
    claim.rsplit_once('@').map_or(claim, |(name, _)| name)
}

/// What replaced the rule `claim`: what `replaced` says of it, else the other
/// version of the same rule that the proposal newly gives to a unit that it
/// adds, changes or moves.
fn replacement(
    view: &View,
    claim: &str,
    before: Option<&Plan>,
    replaced: &[Replaced],
) -> Option<Replaced> {
    let name = claim_name(claim);
    let by = |by: &str| Replaced {
        claim: claim.to_owned(),
        by: by.to_owned(),
    };
    // A rule that another replaced went at each of its versions, and one that
    // got a newer version only at the version that this one replaced.
    let told = replaced.iter().find(|each| {
        each.claim == claim || (claim_name(&each.claim) == name && claim_name(&each.by) != name)
    });
    if let Some(told) = told {
        return Some(by(&told.by));
    }
    let newer = view.staying().find_map(|unit| {
        let was = before.and_then(|before| before.unit(&unit.id));
        if unit.does != Does::Add && was.is_none() {
            return None;
        }
        unit.claims.iter().find(|given| {
            claim_name(given) == name
                && given.as_str() != claim
                && !was.is_some_and(|was| was.claims.contains(given))
        })
    });
    newer.map(|newer| by(newer))
}

/// Each bolt that the proposal touches, once, with its repository: those that
/// it makes or names, in its order, then each that a unit of it is in, then
/// each that only a unit moved or dropped was in.
fn touched_bolts<'a>(view: &'a View, changes: &'a [UnitChange]) -> Vec<(&'a str, &'a str)> {
    let named = view
        .bolts
        .iter()
        .map(|bolt| (bolt.bolt.as_str(), bolt.repository.as_str()));
    let is_in = view
        .units
        .values()
        .filter_map(|unit| Some((unit.bolt.as_deref()?, unit.repository.as_str())));
    let was_in = changes
        .iter()
        .filter_map(|change| change.was.as_ref())
        .filter_map(|was| Some((was.bolt.as_deref()?, was.repository.as_str())));
    let mut seen = BTreeSet::new();
    named
        .chain(is_in)
        .chain(was_in)
        .filter(|(id, _)| seen.insert(*id))
        .collect()
}

fn bolt_change(
    view: &View,
    id: &str,
    repository: &str,
    changes: &[UnitChange],
    before: Option<&Plan>,
    plan: &Plan,
) -> BoltChange {
    let proposed: Option<&ProposedBolt> = view.bolts.iter().find(|bolt| bolt.bolt == id);
    let is_new = proposed.is_some_and(|bolt| bolt.new);
    let was = before
        .and_then(|before| before.bolt(id))
        .filter(|_| !is_new)
        .map(|bolt| BoltWas {
            name: bolt.name.clone(),
            goal: bolt.goal.clone(),
        });
    let (name, goal) = match (proposed, held(before, plan, id)) {
        (Some(bolt), _) => (bolt.name.clone(), bolt.goal.clone()),
        (None, Some(bolt)) => (bolt.name.clone(), bolt.goal.clone()),
        (None, None) => (id.to_owned(), String::new()),
    };
    let is_in = |bolt: &Option<String>| bolt.as_deref() == Some(id);
    // The units and what changes of them come in one order, that of their ids.
    let units = || view.units.values().zip(changes);
    let is_touched = units().any(|(unit, change)| {
        is_in(&unit.bolt) || change.was.as_ref().is_some_and(|was| is_in(&was.bolt))
    });
    let is_reworded = was
        .as_ref()
        .is_some_and(|was| was.name != name || was.goal != goal);
    let more_points = units()
        .filter(|(unit, _)| is_in(&unit.bolt))
        .map(|(unit, change)| match (change.is, &change.was) {
            (UnitIs::New, _) => unit.points,
            (UnitIs::Changed, Some(was)) => unit.points.saturating_sub(was.points),
            _ => 0,
        })
        .sum();
    let mut stays: Vec<Stays> = before
        .map_or(&[][..], |before| &before.units)
        .iter()
        .filter(|unit| unit.in_work() && is_in(&unit.bolt) && !view.units.contains_key(&unit.id))
        .map(|unit| Stays {
            id: unit.id.clone(),
            name: unit.name.clone(),
            words: unit.words.clone(),
            points: unit.points,
        })
        .collect();
    stays.sort_by(|a, b| a.id.cmp(&b.id));
    BoltChange {
        bolt: id.to_owned(),
        repository: repository.to_owned(),
        name,
        goal,
        is: if is_new {
            BoltIs::New
        } else if is_touched || is_reworded {
            BoltIs::Changed
        } else {
            BoltIs::Named
        },
        was,
        more_points,
        stays,
    }
}

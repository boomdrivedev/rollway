//! How an agent's draft joins the proposal that waits for its repository:
//! which changes to ask the rules for, in an order that they can take, and
//! what stays as a member made it
//! (a-repository-is-in-at-most-one-waiting-proposal;
//! an-agent-proposes-to-rollway-from-a-draft-that-names-bolts-and-units-by-name;
//! a-member-shapes-a-waiting-proposal-before-answering-it).
//!
//! A draft names everything by its name. A name finds a unit or a bolt of the
//! proposal by its name now, else by the name that its proposer gave it, so
//! that one that a member renamed or dropped is found again. [`crate::judge`]
//! alone takes or refuses each change.

use std::collections::{BTreeMap, BTreeSet};

use crate::milestones::kept_offer;
use crate::plan::{NewUnit, Plan, Standing, Wait};
use crate::proposal::{Change, Does, Proposal, ProposedUnit};
use crate::proposing::{Before, View};

/// Who made one change of a proposal, by the change's number: the place that
/// it names or none, and whether a member signed it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeMaker {
    pub number: u64,
    pub place: Option<String>,
    pub signed: bool,
}

/// Who made a proposal and each of its changes.
#[derive(Clone, Copy, Debug)]
pub struct Makers<'a> {
    /// The place that made the proposal, or none.
    pub place: Option<&'a str>,
    pub changes: &'a [ChangeMaker],
}

/// A draft's new bolt, with the id that it takes where it is new.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftedBolt {
    pub id: String,
    pub repository: String,
    pub name: String,
    pub goal: String,
}

/// A draft's unit, with the id that it takes where it is new, its bolt by
/// name or none, and each unit that it waits for by name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftedUnit {
    pub id: String,
    pub repository: String,
    pub bolt: Option<String>,
    pub name: String,
    pub kind: String,
    pub words: String,
    pub points: u32,
    pub claims: Vec<String>,
    pub waits: Vec<String>,
}

/// A unit that a draft names to take out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TakenOut {
    pub repository: String,
    pub name: String,
}

/// What a draft gives for the repositories of one waiting proposal, by the
/// place that proposes it or none. No two of its bolts, its units or its
/// names to take out are one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Drafted {
    pub place: Option<String>,
    pub bolts: Vec<DraftedBolt>,
    pub units: Vec<DraftedUnit>,
    pub take_out: Vec<TakenOut>,
}

/// A unit that a draft names and that stays as a member made it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftUnit {
    pub id: String,
    pub repository: String,
    /// Its name now, or the last one that it had where a member dropped it.
    pub name: String,
    /// The name that the draft gives it.
    pub drafted: String,
    /// Whether a member dropped it.
    pub dropped: bool,
}

/// How a draft joins a proposal: the changes to make, in order, each unit
/// that stays as a member made it, and how many units the changes add, change
/// and take out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Joining {
    pub changes: Vec<Change>,
    pub left: Vec<LeftUnit>,
    pub added: usize,
    pub changed: usize,
    pub taken_out: usize,
}

/// A unit that a proposal adds, or added before a drop.
struct Put {
    unit: ProposedUnit,
    /// The name under which it was put in last.
    put_as: String,
    /// The place that put it in last, or none.
    by: Option<String>,
    /// Whether a signed change names it.
    is_members: bool,
    /// Whether the proposal holds it.
    is_held: bool,
}

/// Each unit that `proposal`, made by `makers`, adds or added, in the order
/// in which each was put in first. One that an answer settled is none of them: a
/// draft finds it in the plan.
fn puts(proposal: &Proposal, plan: &Plan, makers: Makers<'_>) -> Vec<Put> {
    let mut view = View::first(proposal);
    let added = proposal.units.iter().filter(|unit| unit.does == Does::Add);
    let added = added.filter(|unit| view.units.contains_key(&unit.id));
    let mut puts: Vec<Put> = added
        .map(|unit| Put {
            unit: unit.clone(),
            put_as: unit.name.clone(),
            by: makers.place.map(str::to_owned),
            is_members: false,
            is_held: true,
        })
        .collect();
    for change in &proposal.changes {
        let maker = makers
            .changes
            .iter()
            .find(|one| one.number == change.number);
        let signed = maker.is_some_and(|maker| maker.signed);
        view.step(proposal, plan, change);
        let id = match &change.change {
            Change::Add { unit } => {
                let by = maker.and_then(|maker| maker.place.clone());
                let added = ProposedUnit::of(unit, Does::Add);
                match puts.iter_mut().find(|put| put.unit.id == unit.id) {
                    Some(put) => {
                        put.unit = added;
                        put.put_as.clone_from(&unit.name);
                        put.by = by;
                    }
                    None => puts.push(Put {
                        unit: added,
                        put_as: unit.name.clone(),
                        by,
                        is_members: false,
                        is_held: true,
                    }),
                }
                Some(&unit.id)
            }
            Change::Move { unit, .. }
            | Change::RenameUnit { unit, .. }
            | Change::Kind { unit, .. }
            | Change::Points { unit, .. }
            | Change::Waits { unit, .. }
            | Change::Drop { unit } => Some(unit),
            Change::NewBolt { .. }
            | Change::RenameBolt { .. }
            | Change::NoWork { .. }
            | Change::Milestones { .. } => None,
        };
        if let Some(put) = puts.iter_mut().find(|put| Some(&put.unit.id) == id) {
            put.is_members |= signed;
            let now = view.units.get(&put.unit.id);
            put.is_held = now.is_some();
            if let Some(now) = now {
                put.unit.clone_from(now);
            }
        }
        for settled in proposal.settled_at(change.number) {
            puts.retain(|put| !settled.units.contains(&put.unit.id));
        }
    }
    puts
}

/// The place in `puts` of the unit of `repository` that `name` finds: one
/// that the proposal holds before one that was dropped, and of each by its
/// name now before the name that it was put in under. Of several dropped it is
/// the last.
fn found(puts: &[Put], repository: &str, name: &str) -> Option<usize> {
    let find = |is_held: bool, is_named: &dyn Fn(&Put) -> bool| {
        puts.iter().rposition(|put| {
            put.is_held == is_held && put.unit.repository == repository && is_named(put)
        })
    };
    let is_now = |put: &Put| put.unit.name == name;
    let was_put = |put: &Put| put.put_as == name;
    find(true, &is_now)
        .or_else(|| find(true, &was_put))
        .or_else(|| find(false, &is_now))
        .or_else(|| find(false, &was_put))
}

/// A bolt that a proposal makes.
struct MadeBolt {
    id: String,
    repository: String,
    name: String,
    goal: String,
    /// The name under which it was made.
    made_as: String,
}

/// Each bolt that `proposal` makes, as `view`, its last change, leaves it.
fn made_bolts(proposal: &Proposal, view: &View) -> Vec<MadeBolt> {
    let as_made = |id: &str| {
        let first = proposal.bolts.iter().find(|bolt| bolt.bolt == id);
        first.map(|bolt| bolt.name.clone()).or_else(|| {
            proposal.changes.iter().find_map(|each| match &each.change {
                Change::NewBolt { bolt, name, .. } if bolt == id => Some(name.clone()),
                _ => None,
            })
        })
    };
    let made = view.bolts.iter().filter(|bolt| bolt.new);
    made.map(|bolt| MadeBolt {
        id: bolt.bolt.clone(),
        repository: bolt.repository.clone(),
        name: bolt.name.clone(),
        goal: bolt.goal.clone(),
        made_as: as_made(&bolt.bolt).unwrap_or_else(|| bolt.name.clone()),
    })
    .collect()
}

/// The bolt of `made` in `repository` that `name` finds.
fn found_bolt<'a>(made: &'a [MadeBolt], repository: &str, name: &str) -> Option<&'a MadeBolt> {
    let here = || made.iter().filter(|bolt| bolt.repository == repository);
    here()
        .find(|bolt| bolt.name == name)
        .or_else(|| here().find(|bolt| bolt.made_as == name))
}

/// Whether `held` is the unit that `given` gives, whatever the order of its
/// claims and its waits.
fn is_as(held: &ProposedUnit, given: &NewUnit) -> bool {
    let set = |texts: &[String]| texts.iter().cloned().collect::<BTreeSet<String>>();
    held.bolt == given.bolt
        && held.name == given.name
        && held.kind == given.kind
        && held.words == given.words
        && held.points == given.points
        && set(&held.claims) == set(&given.claims)
        && held.waits.iter().collect::<BTreeSet<_>>() == given.waits.iter().collect()
}

/// The waits for `units`, by their ids, of a unit that a draft gives and that
/// the proposal holds as `held` or not. A draft names a unit alone, so a wait
/// that `held` has for that unit stays whole, with where its work must run, and
/// any other ends once the unit merged.
fn waits_for(units: &[String], held: Option<&ProposedUnit>) -> Vec<Wait> {
    let waits_of = |unit: &String| {
        let had = held.into_iter().flat_map(|held| &held.waits);
        let had: Vec<Wait> = had.filter(|wait| wait.unit() == unit).cloned().collect();
        if had.is_empty() {
            vec![Wait::merged(unit)]
        } else {
            had
        }
    };
    units.iter().flat_map(waits_of).collect()
}

/// What a draft's names are resolved against.
struct Names<'a> {
    plan: &'a Plan,
    drafted: &'a Drafted,
    puts: &'a [Put],
    made: &'a [MadeBolt],
    /// The id of each bolt of the draft, by its repository and its name.
    bolts: BTreeMap<(&'a str, &'a str), String>,
}

impl Names<'_> {
    /// The id of the bolt that `unit` names: one of the draft, else one that
    /// the proposal makes, else an open bolt of the plan.
    fn bolt_of(&self, unit: &DraftedUnit) -> Result<Option<String>, String> {
        let Some(name) = &unit.bolt else {
            return Ok(None);
        };
        let repository = &unit.repository;
        let drafted = self.bolts.get(&(repository.as_str(), name.as_str()));
        drafted
            .cloned()
            .or_else(|| found_bolt(self.made, repository, name).map(|bolt| bolt.id.clone()))
            .or_else(|| {
                let open = self.plan.open_bolt_named(repository, name, "");
                open.map(|open| open.bolt.clone())
            })
            .map(Some)
            .ok_or_else(|| {
                format!(
                    "unit {} of {repository} is in the bolt {name}, which is no bolt of the draft or of the plan that waits, and no open bolt of {repository}",
                    unit.name
                )
            })
    }

    /// The id of the unit that `unit` waits for by the name `wait`: one of the
    /// draft, else one that the proposal adds, else one in work of the plan.
    fn wait_of(&self, unit: &DraftedUnit, wait: &str) -> Result<String, String> {
        let repository = &unit.repository;
        let refused = |why: &str| {
            Err(format!(
                "unit {} of {repository} waits for {wait}, {why}",
                unit.name
            ))
        };
        let dropped = "which a member dropped from the plan that waits";
        let put = found(self.puts, repository, wait).map(|at| &self.puts[at]);
        // A unit that was renamed is found by either name, so the draft can take
        // out by one the unit that it waits for by the other.
        let is_out = |put: &Put| {
            self.drafted.take_out.iter().any(|one| {
                let out = found(self.puts, &one.repository, &one.name);
                out.is_some_and(|at| self.puts[at].unit.id == put.unit.id)
            })
        };
        if put.is_some_and(|put| put.is_held && !put.is_members && is_out(put)) {
            return refused("which the draft takes out");
        }
        let mut drafted = self.drafted.units.iter();
        if let Some(drafted) = drafted.find(|one| one.repository == *repository && one.name == wait)
        {
            return match put {
                Some(put) if !put.is_held && put.is_members => refused(dropped),
                Some(put) => Ok(put.unit.id.clone()),
                None => Ok(drafted.id.clone()),
            };
        }
        if let Some(put) = put.filter(|put| put.is_held) {
            return Ok(put.unit.id.clone());
        }
        if let Some(held) = self.plan.unit_in_work_named(repository, wait, "") {
            return Ok(held.id.clone());
        }
        match put {
            Some(put) if put.is_members => refused(dropped),
            _ => refused(&format!(
                "which is no unit of the draft or of the plan that waits, and no queued or started unit of {repository}"
            )),
        }
    }
}

/// The refusal of the unit `name` of `repository`, which another proposer
/// put in.
fn of_another(repository: &str, name: &str) -> String {
    format!("unit {name} of {repository} was put into the plan that waits by another proposer, who alone changes it or takes it out")
}

/// How `drafted` joins the waiting proposal `proposal` of `standing`, made
/// and changed by `makers`, or why it is refused, in words that name what they
/// refuse.
///
/// A unit of the draft that the proposal holds as the draft gives it changes
/// nothing. One that a signed change names stays as the member left it. One
/// that the same place put in last, or none for both, is dropped and added
/// again under its id, by which it keeps its part and each wait on it. The
/// changes come in the order in which the rules take each: the new bolts, the
/// waits on a unit that is dropped here and added again taken off, the drops,
/// the adds, those waits put back, and the places in the milestones that
/// the drops took from claims that the proposal still holds.
pub fn joined(
    standing: &Standing,
    proposal: &str,
    makers: Makers<'_>,
    drafted: &Drafted,
) -> Result<Joining, String> {
    let held = standing
        .proposal(proposal)
        .ok_or_else(|| format!("no proposal {proposal} is made"))?;
    let plan = &standing.plan;
    let view = View::waiting(held, plan, held.last_change());
    let puts = puts(held, plan, makers);
    let made = made_bolts(held, &view);
    let mut joining = Joining::default();

    let mut names = Names {
        plan,
        drafted,
        puts: &puts,
        made: &made,
        bolts: BTreeMap::new(),
    };
    for bolt in &drafted.bolts {
        let id = match found_bolt(&made, &bolt.repository, &bolt.name) {
            Some(there) if there.goal == bolt.goal => there.id.clone(),
            Some(_) => {
                return Err(format!(
                    "bolt {} of {} is in the plan that waits with another goal",
                    bolt.name, bolt.repository
                ));
            }
            None => {
                joining.changes.push(Change::NewBolt {
                    bolt: bolt.id.clone(),
                    repository: bolt.repository.clone(),
                    name: bolt.name.clone(),
                    goal: bolt.goal.clone(),
                });
                bolt.id.clone()
            }
        };
        names.bolts.insert((&bolt.repository, &bolt.name), id);
    }

    let is_own = |put: &Put| put.by == drafted.place;
    let mut left = |put: &Put, drafted: &str| {
        if !joining.left.iter().any(|one| one.id == put.unit.id) {
            joining.left.push(LeftUnit {
                id: put.unit.id.clone(),
                repository: put.unit.repository.clone(),
                name: put.unit.name.clone(),
                drafted: drafted.to_owned(),
                dropped: !put.is_held,
            });
        }
    };
    // Each unit of the proposal that the draft drops, and by its id the
    // name by which the draft names it.
    let mut drops: Vec<&ProposedUnit> = Vec::new();
    let mut named: BTreeMap<&str, &str> = BTreeMap::new();
    let mut adds: Vec<NewUnit> = Vec::new();
    for unit in &drafted.units {
        let (repository, name) = (unit.repository.as_str(), unit.name.as_str());
        let mut out = drafted.take_out.iter();
        if out.any(|one| one.repository == repository && one.name == name) {
            return Err(format!(
                "the draft gives unit {name} of {repository} and takes it out too"
            ));
        }
        let waits: Result<Vec<String>, String> = unit
            .waits
            .iter()
            .map(|wait| names.wait_of(unit, wait))
            .collect();
        let put = found(&puts, repository, name).map(|at| &puts[at]);
        let held = put.filter(|put| put.is_held).map(|put| &put.unit);
        let given = NewUnit {
            id: put.map_or(&unit.id, |put| &put.unit.id).clone(),
            repository: unit.repository.clone(),
            bolt: names.bolt_of(unit)?,
            name: unit.name.clone(),
            kind: unit.kind.clone(),
            words: unit.words.clone(),
            points: unit.points,
            claims: unit.claims.clone(),
            waits: waits_for(&waits?, held),
        };
        let Some(put) = put else {
            joining.added += 1;
            adds.push(given);
            continue;
        };
        if put.is_held && is_as(&put.unit, &given) {
            continue;
        }
        if put.is_members {
            left(put, name);
            continue;
        }
        if put.is_held && !is_own(put) {
            return Err(of_another(repository, name));
        }
        if let Some(other) = named.insert(&put.unit.id, name) {
            return Err(format!(
                "the draft gives the units {other} and {name} of {repository}, which are one unit of the plan that waits"
            ));
        }
        if put.is_held {
            joining.changed += 1;
            drops.push(&put.unit);
        } else {
            joining.added += 1;
        }
        adds.push(given);
    }
    for one in &drafted.take_out {
        let (repository, name) = (one.repository.as_str(), one.name.as_str());
        let put = found(&puts, repository, name).map(|at| &puts[at]);
        let Some(put) = put.filter(|put| put.is_held || put.is_members) else {
            return Err(format!(
                "the draft takes out unit {name} of {repository}, which is no unit that the plan that waits adds"
            ));
        };
        if put.is_members {
            left(put, name);
            continue;
        }
        if !is_own(put) {
            return Err(of_another(repository, name));
        }
        if let Some(other) = named.insert(&put.unit.id, name) {
            return Err(format!(
                "the draft names unit {name} of {repository} to take out, and it is the unit {other} that the draft names too"
            ));
        }
        joining.taken_out += 1;
        drops.push(&put.unit);
    }

    let (off, on) = around(&view, &drops, &adds);
    joining.changes.extend(off);
    // A unit that waits goes before the one that it waits for.
    let mut order = in_order(&drops, |unit| (&unit.id, &unit.waits));
    order.reverse();
    joining
        .changes
        .extend(order.into_iter().map(|at| Change::Drop {
            unit: drops[at].id.clone(),
        }));
    joining.changes.extend(added(&adds));
    joining.changes.extend(on);
    let mut left = view.clone();
    for change in &joining.changes {
        left.apply(&Before::plan(plan), change);
    }
    let kept = kept_offer(standing, &view.milestones, &left.milestones, left.staying());
    let kept = kept.map(|milestones| Change::Milestones { milestones });
    joining.changes.extend(kept);
    Ok(joining)
}

/// The changes that take each wait on a unit that is both of `drops` and of
/// `adds` off each unit of `view` that stays, and those that put them back.
fn around(view: &View, drops: &[&ProposedUnit], adds: &[NewUnit]) -> (Vec<Change>, Vec<Change>) {
    let is_dropped = |id: &str| drops.iter().any(|unit| unit.id == id);
    let is_again = |wait: &Wait| {
        let id = wait.unit();
        is_dropped(id) && adds.iter().any(|unit| unit.id == id)
    };
    view.staying()
        .filter(|unit| !is_dropped(&unit.id) && unit.waits.iter().any(is_again))
        .map(|unit| {
            let rest = unit.waits.iter().filter(|wait| !is_again(wait));
            let waits = |waits: Vec<Wait>| Change::Waits {
                unit: unit.id.clone(),
                waits,
            };
            (waits(rest.cloned().collect()), waits(unit.waits.clone()))
        })
        .unzip()
}

/// The changes that add `adds`, a unit that is waited for before the one
/// that waits. Units that wait for each other in a circle are added without
/// those waits, which come last, so that the rules refuse the circle by its
/// own rule.
fn added(adds: &[NewUnit]) -> Vec<Change> {
    let mut changes = Vec::new();
    let mut circle = Vec::new();
    let mut later: BTreeSet<&str> = adds.iter().map(|unit| unit.id.as_str()).collect();
    for at in in_order(adds, |unit| (&unit.id, &unit.waits)) {
        let unit = &adds[at];
        let is_there = |wait: &&Wait| !later.contains(wait.unit());
        let waits: Vec<Wait> = unit.waits.iter().filter(is_there).cloned().collect();
        if waits.len() < unit.waits.len() {
            circle.push(Change::Waits {
                unit: unit.id.clone(),
                waits: unit.waits.clone(),
            });
        }
        changes.push(Change::Add {
            unit: NewUnit {
                waits,
                ..unit.clone()
            },
        });
        later.remove(unit.id.as_str());
    }
    changes.extend(circle);
    changes
}

/// The places in `units`, each with its id and its waits by `of`, in their
/// order, but each unit after those of them that it waits for.
fn in_order<T>(units: &[T], of: impl Fn(&T) -> (&String, &Vec<Wait>)) -> Vec<usize> {
    fn visit(at: usize, waits: &[Vec<usize>], seen: &mut [bool], order: &mut Vec<usize>) {
        if std::mem::replace(&mut seen[at], true) {
            return;
        }
        for &wait in &waits[at] {
            visit(wait, waits, seen, order);
        }
        order.push(at);
    }
    let place = |wait: &Wait| units.iter().position(|unit| of(unit).0 == wait.unit());
    let waits: Vec<Vec<usize>> = units
        .iter()
        .map(|unit| of(unit).1.iter().filter_map(place).collect())
        .collect();
    let (mut seen, mut order) = (vec![false; units.len()], Vec::new());
    for at in 0..units.len() {
        visit(at, &waits, &mut seen, &mut order);
    }
    order
}

//! The acts on a proposal: a proposal made, each change to a waiting
//! proposal, and its answer
//! (rollways-rules-judge-each-act-against-the-plan-as-it-stands;
//! a-proposal-covers-one-or-more-repositories-and-each-bolt-belongs-to-one;
//! a-repository-is-in-at-most-one-waiting-proposal; each-edit-is-its-own-call;
//! a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources;
//! a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom).

use std::collections::{BTreeMap, BTreeSet};

use crate::act::{Act, Answer, AnswerProposal, AnsweredUnit, ChangeProposal, Propose};
use crate::changes::{self, Replaced};
use crate::judge::{
    bolt_open, bolt_words, name_taken, no_circle, not_queued, off_scale, take, unit_words,
    waits_hold, waits_in_reach, waits_known,
};
use crate::milestones::{self, Offered};
use crate::plan::{on_scale, Bolt, BoltState, Plan, Standing, Unit, UnitState};
use crate::proposal::{
    Change, Does, How, NumberedChange, Proposal, ProposalState, Proposed, ProposedBolt,
    ProposedUnit, Settled,
};
use crate::reasons::{self, NoWork};
use crate::signed::{proposal_hash, unchanged};
use crate::tries::drop_empty;
use crate::verdict::{Refusal, Rule};

/// Where a reading of a proposal finds a bolt or a unit of the plan that a change
/// joins: as the first answer that settled it found it, else in the plan.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Before<'a> {
    plan: &'a Plan,
    settled: &'a [Settled],
}

impl<'a> Before<'a> {
    /// The plan as it stands.
    pub fn plan(plan: &'a Plan) -> Before<'a> {
        Before { plan, settled: &[] }
    }

    /// The plan before `proposal`, whatever its answers have settled, where `plan`
    /// is the one that stands.
    pub fn whole(proposal: &'a Proposal, plan: &'a Plan) -> Before<'a> {
        Before {
            plan: changes::before(proposal, plan).unwrap_or(plan),
            settled: &proposal.settled,
        }
    }

    fn unit(&self, id: &str) -> Option<&'a Unit> {
        let mut settled = self.settled.iter();
        let first = settled.find(|settled| settled.units.iter().any(|unit| unit == id));
        let found = first.and_then(|settled| settled.found.unit(id));
        found.or_else(|| self.plan.unit(id))
    }

    pub fn bolt(&self, id: &str) -> Option<&'a Bolt> {
        let mut settled = self.settled.iter();
        let first = settled.find(|settled| settled.bolts.iter().any(|bolt| bolt == id));
        let found = first.and_then(|settled| settled.found.bolt(id));
        found.or_else(|| self.plan.bolt(id))
    }
}

/// A proposal as its changes up to one leave it: the bolts that it makes
/// or names, in its order, the units that it touches, and why a claim needs no
/// work and what it offers the milestones.
///
/// There are two readings. [`View::waiting`] holds what still waits, and
/// [`View::whole`] holds what answers settled too, so no answer changes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct View {
    pub bolts: Vec<ProposedBolt>,
    pub units: BTreeMap<String, ProposedUnit>,
    pub no_work: Vec<NoWork>,
    pub milestones: Offered,
}

impl View {
    /// The proposal as it was made.
    fn made(
        bolts: &[ProposedBolt],
        units: &[ProposedUnit],
        no_work: &[NoWork],
        milestones: &Offered,
    ) -> View {
        View {
            bolts: bolts.to_vec(),
            units: units
                .iter()
                .map(|unit| (unit.id.clone(), unit.clone()))
                .collect(),
            no_work: no_work.to_vec(),
            milestones: milestones.clone(),
        }
    }

    /// `proposal` before its first change, without what its answers settled there.
    pub fn first(proposal: &Proposal) -> View {
        let mut view = View::made(
            &proposal.bolts,
            &proposal.units,
            &proposal.no_work,
            &proposal.milestones,
        );
        view.take_out_at(proposal, 0);
        view
    }

    /// Takes the reading of what waits in `proposal` over its next change,
    /// `change`: each unit or bolt that it joins is read from `plan`, and what the
    /// answers after it settled goes out.
    pub fn step(&mut self, proposal: &Proposal, plan: &Plan, change: &NumberedChange) {
        self.apply(&Before::plan(plan), &change.change);
        self.take_out_at(proposal, change.number);
    }

    /// What of `proposal` still waits, as its changes up to the one numbered `last`
    /// leave it. What an answer settled is out of it, and a later change to that
    /// joins it from `plan` again.
    pub fn waiting(proposal: &Proposal, plan: &Plan, last: u64) -> View {
        #[cfg(test)]
        replays::count();
        let mut view = View::first(proposal);
        for change in up_to(proposal, last) {
            view.step(proposal, plan, change);
        }
        view
    }

    /// The whole of `proposal`, as its changes up to the one numbered `last` leave
    /// it, with what its answers settled. `plan` is the one that stands.
    pub fn whole(proposal: &Proposal, plan: &Plan, last: u64) -> View {
        #[cfg(test)]
        replays::count();
        let mut view = View::made(
            &proposal.bolts,
            &proposal.units,
            &proposal.no_work,
            &proposal.milestones,
        );
        let before = Before::whole(proposal, plan);
        for change in up_to(proposal, last) {
            view.apply(&before, &change.change);
        }
        view
    }

    /// What a reader of `proposal` is shown: what still waits while it waits, and
    /// the whole once it ended.
    pub fn shown(proposal: &Proposal, plan: &Plan, last: u64) -> View {
        if proposal.waits() {
            View::waiting(proposal, plan, last)
        } else {
            View::whole(proposal, plan, last)
        }
    }

    /// Takes out each bolt and unit that an answer settled while the change
    /// numbered `last` was the last of `proposal`. The places in the milestones
    /// that the work among them took go with it, and so does each new milestone
    /// that it made.
    fn take_out_at(&mut self, proposal: &Proposal, last: u64) {
        for settled in proposal.settled_at(last) {
            let out = settled.units.iter();
            let out: Vec<ProposedUnit> = out.filter_map(|unit| self.units.remove(unit)).collect();
            self.bolts
                .retain(|bolt| !settled.bolts.contains(&bolt.bolt));
            if settled.how == How::Work {
                let work: Vec<ProposedUnit> = out
                    .into_iter()
                    .filter(|unit| unit.does != Does::Drop)
                    .collect();
                let taken = self.milestones.of_units(&work);
                self.milestones.take_out(&taken);
            }
            self.keep_places();
        }
    }

    /// The reasons that `proposal` gives as its changes up to the one numbered
    /// `last` leave them: those of the newest change that gives them, else
    /// those that it was made with.
    pub fn reasons_of(proposal: &Proposal, last: u64) -> &[NoWork] {
        let mut changes = proposal.changes.iter().rev();
        changes
            .find_map(|each| match &each.change {
                Change::NoWork { no_work } if each.number <= last => Some(no_work.as_slice()),
                _ => None,
            })
            .unwrap_or(&proposal.no_work)
    }

    /// The bolt that the proposal makes or names whose id is `id`.
    fn bolt(&self, id: &str) -> Option<&ProposedBolt> {
        self.bolts.iter().find(|bolt| bolt.bolt == id)
    }

    /// The unit whose id is `id`, joined from `plan` as `does` where the
    /// proposal does not touch it yet.
    fn join(&mut self, plan: &Before<'_>, id: &str, does: Does) -> Option<&mut ProposedUnit> {
        if !self.units.contains_key(id) {
            let unit = plan.unit(id)?;
            self.units.insert(id.to_owned(), proposed(unit, does));
        }
        self.units.get_mut(id)
    }

    /// The bolt whose id is `id`, joined from `plan` where the proposal
    /// does not name it yet.
    fn join_open(&mut self, plan: &Before<'_>, id: &str) -> Option<&mut ProposedBolt> {
        if self.bolt(id).is_none() {
            let open = plan.bolt(id)?;
            self.bolts.push(ProposedBolt {
                bolt: open.bolt.clone(),
                repository: open.repository.clone(),
                name: open.name.clone(),
                goal: open.goal.clone(),
                new: false,
            });
        }
        self.bolts.iter_mut().find(|bolt| bolt.bolt == id)
    }

    /// Applies `change`, which the rules took, reading from `plan` each
    /// unit or bolt that it joins. A drop of a unit that the proposal adds takes it
    /// out of the proposal. A reading of what waits goes by [`View::step`].
    pub fn apply(&mut self, plan: &Before<'_>, change: &Change) {
        match change {
            Change::Move { unit, bolt } => {
                if let Some(unit) = self.join(plan, unit, Does::Move) {
                    unit.bolt.clone_from(bolt);
                }
            }
            Change::NewBolt {
                bolt,
                repository,
                name,
                goal,
            } => {
                // One that a drop took out with its units can be made again.
                self.bolts.retain(|held| held.bolt != *bolt);
                self.bolts.push(ProposedBolt {
                    bolt: bolt.clone(),
                    repository: repository.clone(),
                    name: name.clone(),
                    goal: goal.clone(),
                    new: true,
                });
            }
            Change::RenameUnit { unit, name } => {
                if let Some(unit) = self.join(plan, unit, Does::Change) {
                    unit.name.clone_from(name);
                }
            }
            Change::RenameBolt { bolt, name } => {
                if let Some(open) = self.join_open(plan, bolt) {
                    open.name.clone_from(name);
                }
            }
            Change::Kind { unit, kind } => {
                if let Some(unit) = self.join(plan, unit, Does::Change) {
                    unit.kind.clone_from(kind);
                }
            }
            Change::Points { unit, points } => {
                if let Some(unit) = self.join(plan, unit, Does::Change) {
                    unit.points = *points;
                }
            }
            Change::Waits { unit, waits } => {
                if let Some(unit) = self.join(plan, unit, Does::Change) {
                    unit.waits.clone_from(waits);
                }
            }
            Change::Drop { unit } => {
                if self
                    .units
                    .get(unit)
                    .is_some_and(|unit| unit.does == Does::Add)
                {
                    self.units.remove(unit);
                } else if let Some(unit) = self.join(plan, unit, Does::Change) {
                    unit.does = Does::Drop;
                }
                self.keep_places();
            }
            Change::Add { unit } => {
                // One that it drops is work of the plan, which this changes.
                let does = match self.units.get(&unit.id) {
                    Some(_) => Does::Change,
                    None => Does::Add,
                };
                self.units
                    .insert(unit.id.clone(), ProposedUnit::of(unit, does));
            }
            Change::NoWork { no_work } => self.no_work.clone_from(no_work),
            Change::Milestones { milestones } => self.milestones.clone_from(milestones),
        }
    }

    /// Takes out each place of a claim whose last unit the proposal drops
    /// (a-proposal-offers-each-claim-it-plans-a-place-in-a-milestone).
    pub fn keep_places(&mut self) {
        let mut milestones = std::mem::take(&mut self.milestones);
        milestones.keep_for(self.staying());
        self.milestones = milestones;
    }

    /// The plan as the proposal leaves it: each bolt that it makes open at
    /// the end of its repository's line, in the proposal's order, each
    /// open bolt that it names with its name and goal, each unit that it
    /// adds queued, each unit that it changes or moves with its fields, and
    /// each unit that it drops dropped.
    pub fn leaves(&self, plan: &Plan) -> Plan {
        let mut left = plan.clone();
        for proposed in &self.bolts {
            if proposed.new {
                if left.bolt(&proposed.bolt).is_none() {
                    let made = Bolt {
                        bolt: proposed.bolt.clone(),
                        repository: proposed.repository.clone(),
                        name: proposed.name.clone(),
                        goal: proposed.goal.clone(),
                        state: BoltState::Open,
                        policy: None,
                        approvals: Vec::new(),
                        came_back: false,
                        placed_by_member: false,
                        started: false,
                        entered_event: 0,
                    };
                    left.enqueue(&made);
                    left.bolts.push(made);
                }
            } else if let Some(open) = left.bolt_mut(&proposed.bolt) {
                open.name.clone_from(&proposed.name);
                open.goal.clone_from(&proposed.goal);
            }
        }
        for unit in self.units.values() {
            let exists = left.unit(&unit.id).is_some();
            match unit.does {
                Does::Add => {
                    if !exists {
                        left.units.push(unit_of(unit, UnitState::Queued));
                    }
                }
                Does::Change | Does::Move => {
                    if let Some(held) = left.unit_mut(&unit.id) {
                        let state = held.state;
                        let (waits_set, entered_event) = (held.waits_set, held.entered_event);
                        *held = unit_of(unit, state);
                        held.waits_set = waits_set;
                        held.entered_event = entered_event;
                    }
                }
                Does::Drop => {
                    if let Some(held) = left.unit_mut(&unit.id) {
                        held.state = UnitState::Dropped;
                    }
                }
            }
        }
        left
    }

    /// The bolts of `plan` that the proposal takes a unit out of: each that
    /// holds a unit that it drops or puts elsewhere.
    pub fn takes_from(&self, plan: &Plan) -> BTreeSet<String> {
        let taken = self.units.values().filter_map(|unit| {
            let held = plan.unit(&unit.id)?;
            let leaves = unit.does == Does::Drop || unit.bolt != held.bolt;
            held.bolt.clone().filter(|_| leaves)
        });
        taken.collect()
    }

    /// The units that the proposal adds, changes or moves.
    pub fn staying(&self) -> impl Iterator<Item = &ProposedUnit> {
        self.units.values().filter(|unit| unit.does != Does::Drop)
    }

    /// The name of the unit whose id is `id`, as the proposal or `plan`
    /// holds it.
    fn name_of(&self, plan: &Plan, id: &str) -> String {
        self.units
            .get(id)
            .map(|unit| unit.name.clone())
            .or_else(|| plan.unit(id).map(|unit| unit.name.clone()))
            .unwrap_or_default()
    }
}

impl Standing {
    /// The units that a yes of the proposal `proposal`, which read its
    /// changes up to the one numbered `changes`, names: each unit that the
    /// proposal then adds, changes or moves, with the claims that it gives
    /// it, in the order of their ids. None where no proposal `proposal` is
    /// made.
    pub fn yes_units(&self, proposal: &str, changes: u64) -> Option<Vec<AnsweredUnit>> {
        let proposal = self.proposal(proposal)?;
        let view = View::shown(proposal, &self.plan, changes);
        Some(
            view.staying()
                .map(|unit| AnsweredUnit {
                    unit: unit.id.clone(),
                    claims: unit.claims.clone(),
                })
                .collect(),
        )
    }

    /// The proposal `proposal` as its changes up to the one numbered
    /// `changes` leave it: its bolts in its order, then each open bolt that
    /// a change names, and its units in the order of their ids, each unit
    /// of the plan that a change touches read from the plan before the
    /// proposal; and what it changes of each. None where no proposal
    /// `proposal` is made. Of one that waits it is what still waits, and of one
    /// that ended the whole.
    pub fn proposed(&self, proposal: &str, changes: u64) -> Option<Proposed> {
        self.proposed_with(proposal, changes, &[])
    }

    /// The proposal as [`Standing::proposed`] gives it, where `replaced` is
    /// what the caller knows from Boom of the rules that were replaced, by
    /// which it says why a unit is dropped.
    pub fn proposed_with(
        &self,
        proposal: &str,
        changes: u64,
        replaced: &[Replaced],
    ) -> Option<Proposed> {
        let proposal = self.proposal(proposal)?;
        let before = changes::before(proposal, &self.plan);
        let view = View::shown(proposal, &self.plan, changes);
        let mut proposed = changes::read(view, before, &self.plan, replaced);
        proposed.left_out = self.left_out(proposal, &proposed.milestones);
        Some(proposed)
    }
}

impl Standing {
    /// The units that a yes of the proposal `proposal` dropped from the plan, by their
    /// ids, also while the rest of it waits. None where no proposal `proposal` is made.
    pub fn dropped_by_yes(&self, proposal: &str) -> Option<BTreeSet<String>> {
        let proposal = self.proposal(proposal)?;
        if !proposal.has_work() {
            return Some(BTreeSet::new());
        }
        let whole = View::whole(proposal, &self.plan, proposal.last_change());
        let units = whole.units.into_values();
        let dropped = units.filter(|unit| unit.does == Does::Drop && proposal.made_work(&unit.id));
        Some(dropped.map(|unit| unit.id).collect())
    }
}

/// The changes of `proposal` up to the one numbered `last`, in their order.
fn up_to(proposal: &Proposal, last: u64) -> impl Iterator<Item = &NumberedChange> {
    let changes = proposal.changes.iter();
    changes.filter(move |change| change.number <= last)
}

/// `unit` of the plan, as a proposal that does `does` to it touches it.
pub(crate) fn proposed(unit: &Unit, does: Does) -> ProposedUnit {
    ProposedUnit {
        does,
        id: unit.id.clone(),
        repository: unit.repository.clone(),
        bolt: unit.bolt.clone(),
        name: unit.name.clone(),
        kind: unit.kind.clone(),
        words: unit.words.clone(),
        points: unit.points,
        claims: unit.claims.clone(),
        waits: unit.waits.clone(),
    }
}

/// The unit of the plan that `unit` leaves, in `state`.
fn unit_of(unit: &ProposedUnit, state: UnitState) -> Unit {
    Unit {
        id: unit.id.clone(),
        repository: unit.repository.clone(),
        bolt: unit.bolt.clone(),
        name: unit.name.clone(),
        kind: unit.kind.clone(),
        words: unit.words.clone(),
        points: unit.points,
        claims: unit.claims.clone(),
        waits: unit.waits.clone(),
        state,
        waits_set: 0,
        entered_event: 0,
    }
}

/// A proposal made, checked whole against the plan as it stands.
pub(crate) fn propose(standing: &mut Standing, propose: &Propose) -> Result<(), Refusal> {
    let id = &propose.proposal;
    if standing.proposal(id).is_some() {
        return Err(Refusal::new(
            Rule::ProposalExists,
            format!("proposal {id} is made already"),
        ));
    }
    let mut bolts = BTreeSet::new();
    for proposed in &propose.bolts {
        if !bolts.insert(&proposed.bolt) {
            return Err(Refusal::new(
                Rule::NamedTwice,
                format!(
                    "proposal {id} names bolt {} ({}) twice",
                    proposed.bolt, proposed.name
                ),
            ));
        }
    }
    let mut units = BTreeSet::new();
    for unit in &propose.units {
        if !units.insert(&unit.id) {
            return Err(Refusal::new(
                Rule::NamedTwice,
                format!("proposal {id} names unit {} ({}) twice", unit.id, unit.name),
            ));
        }
    }
    for repository in &propose.repositories {
        if let Some(waiting) = standing
            .proposals
            .iter()
            .find(|proposal| proposal.waits() && proposal.covers(repository))
        {
            return Err(Refusal::new(
                Rule::RepositoryWaits,
                format!(
                    "proposal {id} covers {repository}, which proposal {} covers and which waits",
                    waiting.proposal
                ),
            ));
        }
    }
    waits_as_read(&standing.plan, propose)?;
    let view = View::made(
        &propose.bolts,
        &propose.units,
        &propose.no_work,
        &propose.milestones,
    );
    check(&standing.plan, &view, &propose.repositories)?;
    milestones::may_offer(standing, &propose.milestones, view.staying())?;
    standing.proposals.push(Proposal {
        must_read: 0,
        settled: Vec::new(),
        yeses: Vec::new(),
        last_no: 0,
        proposal: id.clone(),
        repositories: propose.repositories.clone(),
        bolts: propose.bolts.clone(),
        units: propose.units.clone(),
        no_work: propose.no_work.clone(),
        milestones: propose.milestones.clone(),
        left_out: Vec::new(),
        changes: Vec::new(),
        state: ProposalState::Waiting,
        parts: Vec::new(),
        answers: Vec::new(),
        member_signed: false,
        withdrawn: None,
        found: None,
    });
    Ok(())
}

/// That a proposal holds the waits of each unit that it changes or moves as a
/// member last set them: none was set after the proposal's point, since its
/// yes would write the older ones again.
fn waits_as_read(plan: &Plan, propose: &Propose) -> Result<(), Refusal> {
    let rewrites = |unit: &&ProposedUnit| matches!(unit.does, Does::Change | Does::Move);
    let mut rewritten = propose.units.iter().filter(rewrites);
    let set_since = rewritten.find_map(|unit| {
        let held = plan.unit(&unit.id)?;
        (held.waits_set > propose.point).then_some(held)
    });
    let Some(unit) = set_since else {
        return Ok(());
    };
    Err(Refusal::new(
        Rule::WaitsSetSince,
        format!(
            "proposal {} was made after event {}, and event {} then set what {} waits for: read the plan again",
            propose.proposal,
            propose.point,
            unit.waits_set,
            unit_words(unit)
        ),
    ))
}

/// That a proposal, as `view` holds it, applies to `plan` as it stands:
/// each of its bolts and units is its own and of a repository in
/// `covered`, and the plan as it leaves it is sound. A proposal made and a
/// yes each take this check.
pub(crate) fn check(plan: &Plan, view: &View, covered: &[String]) -> Result<(), Refusal> {
    let covers = |repository: &str| covered.iter().any(|covered| covered == repository);
    for proposed in &view.bolts {
        let named = format!("bolt {} ({})", proposed.bolt, proposed.name);
        if !covers(&proposed.repository) {
            return Err(not_covered(&named, &proposed.repository));
        }
        if proposed.new {
            if let Some(existing) = plan.bolt(&proposed.bolt) {
                return Err(bolt_exists(&named, existing));
            }
        } else {
            let open = bolt_open(plan, &proposed.bolt)?;
            if open.repository != proposed.repository {
                return Err(Refusal::new(
                    Rule::BoltOfAnotherRepository,
                    format!(
                        "{} is of {}, and the proposal gives it {}",
                        bolt_words(open),
                        open.repository,
                        proposed.repository
                    ),
                ));
            }
        }
    }
    for unit in view.units.values() {
        let named = format!("unit {} ({})", unit.id, unit.name);
        if !covers(&unit.repository) {
            return Err(not_covered(&named, &unit.repository));
        }
        if unit.does == Does::Add {
            if let Some(existing) = plan.unit(&unit.id) {
                return Err(unit_exists(&named, existing));
            }
        } else {
            let Some(held) = plan.unit(&unit.id) else {
                return Err(Refusal::new(
                    Rule::UnitUnknown,
                    format!("{named} is no unit of the plan"),
                ));
            };
            if held.state != UnitState::Queued {
                return Err(not_queued(held));
            }
            if held.repository != unit.repository {
                return Err(Refusal::new(
                    Rule::UnitOfAnotherRepository,
                    format!(
                        "{} is of {}, and the proposal gives it {}",
                        unit_words(held),
                        held.repository,
                        unit.repository
                    ),
                ));
            }
        }
        if unit.does != Does::Drop {
            placed(plan, view, unit)?;
            if !on_scale(unit.points) {
                return Err(off_scale(&named, unit.points));
            }
        }
    }
    reasons::hold(&view.no_work, covered)?;
    let left = view.leaves(plan);
    for proposed in &view.bolts {
        if let Some(other) =
            left.open_bolt_named(&proposed.repository, &proposed.name, &proposed.bolt)
        {
            return Err(name_taken(
                &format!("bolt {} ({})", proposed.bolt, proposed.name),
                &proposed.repository,
                &bolt_words(other),
            ));
        }
    }
    for unit in view.staying() {
        if let Some(other) = left.unit_in_work_named(&unit.repository, &unit.name, &unit.id) {
            return Err(name_taken(
                &format!("unit {} ({})", unit.id, unit.name),
                &unit.repository,
                &unit_words(other),
            ));
        }
    }
    let staying: Vec<&Unit> = view
        .staying()
        .filter_map(|unit| left.unit(&unit.id))
        .collect();
    for unit in &staying {
        waits_known(&left, unit)?;
    }
    for unit in &staying {
        no_circle(&left, unit)?;
    }
    for unit in by_id(&left) {
        let touched = view.units.contains_key(&unit.id)
            || (unit.waits.iter()).any(|wait| view.units.contains_key(wait.unit()));
        if unit.state != UnitState::Queued || !touched {
            continue;
        }
        waits_in_reach(&left, unit)?;
    }
    for dropped in view.units.values().filter(|unit| unit.does == Does::Drop) {
        if let Some(waiter) = waiter(&left, &dropped.id) {
            return Err(waited_for(&dropped.id, &dropped.name, waiter));
        }
    }
    Ok(())
}

/// That `unit` has no bolt, or is in a bolt of its own repository that the
/// proposal makes or names, or that is open.
fn placed(plan: &Plan, view: &View, unit: &ProposedUnit) -> Result<(), Refusal> {
    let Some(target) = &unit.bolt else {
        return Ok(());
    };
    let (repository, words) = match view.bolt(target) {
        Some(proposed) => (
            proposed.repository.clone(),
            format!("bolt {} ({})", proposed.bolt, proposed.name),
        ),
        None => {
            let open = bolt_open(plan, target)?;
            (open.repository.clone(), bolt_words(open))
        }
    };
    if repository != unit.repository {
        return Err(Refusal::new(
            Rule::BoltOfAnotherRepository,
            format!(
                "unit {} ({}) is of {}, and {words} is of {repository}",
                unit.id, unit.name, unit.repository
            ),
        ));
    }
    Ok(())
}

/// Each unit of `plan`, in the order of its ids.
fn by_id(plan: &Plan) -> Vec<&Unit> {
    let mut units: Vec<&Unit> = plan.units.iter().collect();
    units.sort_by(|a, b| a.id.cmp(&b.id));
    units
}

/// The first unit in work of `plan`, by id, that waits for `unit`.
fn waiter<'a>(plan: &'a Plan, unit: &str) -> Option<&'a Unit> {
    by_id(plan)
        .into_iter()
        .find(|waiter| waiter.in_work() && waiter.waits_for(unit))
}

/// A change to a waiting proposal, judged alone against the proposal as
/// the changes before it leave it and the plan as it stands. A refused move
/// or drop offers the changes that take its dependent units along, where
/// `offering` holds.
pub(crate) fn change(
    standing: &mut Standing,
    change: &ChangeProposal,
    offering: bool,
) -> Result<(), Refusal> {
    let Some(index) = standing
        .proposals
        .iter()
        .position(|proposal| proposal.proposal == change.proposal)
    else {
        return Err(unknown(&change.proposal));
    };
    let proposal = &standing.proposals[index];
    if !proposal.waits() {
        return Err(not_waiting(proposal));
    }
    let last = proposal.last_change();
    if change.number != last + 1 {
        return Err(Refusal::new(
            Rule::ChangeOutOfOrder,
            format!(
                "change {} to proposal {} is not one past its last change, {last}",
                change.number, proposal.proposal
            ),
        ));
    }
    unchanged(standing, proposal, &change.proposal_hash, None)?;
    let plan = &standing.plan;
    let view = View::waiting(proposal, plan, last);
    touches(plan, &view, proposal, &change.change)?;
    if let Change::Milestones { milestones } = &change.change {
        milestones::may_offer(standing, milestones, view.staying())?;
    }
    let mut next = view.clone();
    next.apply(&Before::plan(plan), &change.change);
    let left = next.leaves(plan);
    if let Err(mut refusal) = holds(&left, &view, plan, &change.change) {
        if offering {
            let offer = match &change.change {
                Change::Move { unit, bolt } => move_offer(&left, unit, bolt.as_deref()),
                Change::Drop { unit } => drop_offer(&left, unit),
                _ => Vec::new(),
            };
            refusal.offer = offered(standing, change, offer);
        }
        return Err(refusal);
    }
    let held = &mut standing.proposals[index];
    held.member_signed |= change.by_member;
    held.changes.push(NumberedChange {
        number: change.number,
        change: change.change.clone(),
    });
    Ok(())
}

/// That `change` acts on what a change may touch: a unit or a bolt that
/// the proposal touches, or a queued unit or an open bolt of a repository
/// that it covers, and that what it gives a unit or a bolt is of the
/// unit's or the bolt's repository, new where it makes one, and on the
/// scale. A reason is of a repository that the proposal covers.
fn touches(plan: &Plan, view: &View, proposal: &Proposal, change: &Change) -> Result<(), Refusal> {
    match change {
        Change::Move { unit, bolt } => {
            let unit = touched_unit(plan, view, proposal, unit)?;
            let moved = ProposedUnit {
                bolt: bolt.clone(),
                ..unit
            };
            placed(plan, view, &moved)
        }
        Change::RenameUnit { unit, .. }
        | Change::Kind { unit, .. }
        | Change::Waits { unit, .. }
        | Change::Drop { unit } => touched_unit(plan, view, proposal, unit).map(|_| ()),
        Change::Points { unit, points } => {
            let unit = touched_unit(plan, view, proposal, unit)?;
            if on_scale(*points) {
                Ok(())
            } else {
                Err(off_scale(
                    &format!("unit {} ({})", unit.id, unit.name),
                    *points,
                ))
            }
        }
        Change::RenameBolt { bolt, .. } => {
            if view.bolt(bolt).is_some() {
                return Ok(());
            }
            let Some(held) = plan.bolt(bolt) else {
                return Err(Refusal::new(
                    Rule::BoltNotOpen,
                    format!("bolt {bolt} is no bolt of the plan, and the proposal makes none"),
                ));
            };
            if !proposal.covers(&held.repository) {
                return Err(not_covered(&bolt_words(held), &held.repository));
            }
            bolt_open(plan, bolt).map(|_| ())
        }
        Change::NewBolt {
            bolt,
            repository,
            name,
            ..
        } => {
            let named = format!("bolt {bolt} ({name})");
            if !proposal.covers(repository) {
                return Err(not_covered(&named, repository));
            }
            if let Some(existing) = plan.bolt(bolt) {
                return Err(bolt_exists(&named, existing));
            }
            if view.bolt(bolt).is_some() {
                return Err(Refusal::new(
                    Rule::BoltExists,
                    format!("{named} names a bolt that the proposal makes"),
                ));
            }
            Ok(())
        }
        Change::Add { unit } => {
            let named = format!("unit {} ({})", unit.id, unit.name);
            // A log of an older build drops a unit that waits and adds it again under its
            // id, where a yes now made it work before: it changes that unit.
            let is_dropped = |unit: &ProposedUnit| unit.does == Does::Drop;
            if proposal.settled_as_work(&unit.id)
                && view.units.get(&unit.id).is_some_and(is_dropped)
            {
                return placed(plan, view, &ProposedUnit::of(unit, Does::Change));
            }
            if let Some(existing) = plan.unit(&unit.id) {
                return Err(unit_exists(&named, existing));
            }
            if view.units.contains_key(&unit.id) {
                return Err(Refusal::new(
                    Rule::UnitExists,
                    format!("{named} names a unit of the proposal"),
                ));
            }
            if !proposal.covers(&unit.repository) {
                return Err(not_covered(&named, &unit.repository));
            }
            placed(plan, view, &ProposedUnit::of(unit, Does::Add))?;
            if on_scale(unit.points) {
                Ok(())
            } else {
                Err(off_scale(&named, unit.points))
            }
        }
        Change::NoWork { no_work } => reasons::hold(no_work, &proposal.repositories),
        // The drive's milestones, which this does not hold, say which places
        // it may offer: `milestones::may_offer` asks them.
        Change::Milestones { .. } => Ok(()),
    }
}

/// The unit that a change acts on: one that the proposal touches and does
/// not drop, or a queued unit of a repository that it covers.
fn touched_unit(
    plan: &Plan,
    view: &View,
    proposal: &Proposal,
    id: &str,
) -> Result<ProposedUnit, Refusal> {
    if let Some(unit) = view.units.get(id) {
        if unit.does == Does::Drop {
            return Err(Refusal::new(
                Rule::UnitNotQueued,
                format!(
                    "unit {} ({}) is one that the proposal drops",
                    unit.id, unit.name
                ),
            ));
        }
        return Ok(unit.clone());
    }
    let Some(held) = plan.unit(id) else {
        return Err(Refusal::new(
            Rule::UnitUnknown,
            format!("unit {id} is no unit of the plan or the proposal"),
        ));
    };
    if !proposal.covers(&held.repository) {
        return Err(not_covered(&unit_words(held), &held.repository));
    }
    if held.state != UnitState::Queued {
        return Err(not_queued(held));
    }
    Ok(proposed(held, Does::Change))
}

/// That the plan as `change` leaves it, `left`, holds the rules of the
/// change's kind: a moved unit's waits can end, and the move closes no circle, which
/// can only pass through that unit; a
/// name is free; waits name units, make no circle and stay in one bolt; and no
/// unit that stays waits for a dropped one. `view` is the proposal before
/// the change, over `plan` as it stands.
fn holds(left: &Plan, view: &View, plan: &Plan, change: &Change) -> Result<(), Refusal> {
    match change {
        Change::Move { unit, .. } => {
            let Some(moved) = left.unit(unit) else {
                return Ok(());
            };
            no_circle(left, moved)?;
            waits_in_reach(left, moved)
        }
        Change::NewBolt { bolt, .. } | Change::RenameBolt { bolt, .. } => {
            let Some(named) = left.bolt(bolt) else {
                return Ok(());
            };
            match left.open_bolt_named(&named.repository, &named.name, bolt) {
                Some(other) => Err(name_taken(
                    &bolt_words(named),
                    &named.repository,
                    &bolt_words(other),
                )),
                None => Ok(()),
            }
        }
        Change::RenameUnit { unit, .. } => {
            let Some(named) = left.unit(unit) else {
                return Ok(());
            };
            match left.unit_in_work_named(&named.repository, &named.name, unit) {
                Some(other) => Err(name_taken(
                    &unit_words(named),
                    &named.repository,
                    &unit_words(other),
                )),
                None => Ok(()),
            }
        }
        Change::Waits { unit, .. } => match left.unit(unit) {
            Some(changed) => waits_hold(left, changed),
            None => Ok(()),
        },
        Change::Add { unit } => {
            let Some(added) = left.unit(&unit.id) else {
                return Ok(());
            };
            if let Some(other) = left.unit_in_work_named(&added.repository, &added.name, &added.id)
            {
                return Err(name_taken(
                    &unit_words(added),
                    &added.repository,
                    &unit_words(other),
                ));
            }
            waits_hold(left, added)
        }
        Change::Drop { unit } => match waiter(left, unit) {
            Some(waiter) => Err(waited_for(unit, &view.name_of(plan, unit), waiter)),
            None => Ok(()),
        },
        Change::Kind { .. }
        | Change::Points { .. }
        | Change::NoWork { .. }
        | Change::Milestones { .. } => Ok(()),
    }
}

/// The moves that take along each unit that the moved `unit` waits for to merge,
/// at any remove, and that is neither in the bolt `target` nor merged,
/// the farthest wait first. A merged unit moves no more, so where its bolt
/// has not landed no offer helps, and [`offered`] gives none.
fn move_offer(left: &Plan, unit: &str, target: Option<&str>) -> Vec<Change> {
    fn visit(
        left: &Plan,
        unit: &Unit,
        target: Option<&str>,
        seen: &mut BTreeSet<String>,
        offer: &mut Vec<Change>,
    ) {
        let merged = unit.waits.iter().filter(|wait| wait.is_merged());
        let mut waits: Vec<String> = merged.map(|wait| wait.unit().to_owned()).collect();
        waits.sort();
        for wait in waits {
            let Some(waited) = left.unit(&wait) else {
                continue;
            };
            let there = waited.bolt.as_deref() == target && waited.repository == unit.repository;
            if waited.state == UnitState::Merged || there || !seen.insert(wait.clone()) {
                continue;
            }
            visit(left, waited, target, seen, offer);
            offer.push(Change::Move {
                unit: wait,
                bolt: target.map(str::to_owned),
            });
        }
    }
    let Some(moved) = left.unit(unit) else {
        return Vec::new();
    };
    let mut seen = BTreeSet::from([unit.to_owned()]);
    let mut offer = Vec::new();
    visit(left, moved, target, &mut seen, &mut offer);
    offer
}

/// The drops that take along each unit that stays and waits for the
/// dropped `unit`, at any remove, the last waiter first.
fn drop_offer(left: &Plan, unit: &str) -> Vec<Change> {
    fn visit(left: &Plan, unit: &str, seen: &mut BTreeSet<String>, offer: &mut Vec<Change>) {
        for waiter in by_id(left) {
            if waiter.in_work() && waiter.waits_for(unit) && seen.insert(waiter.id.clone()) {
                visit(left, &waiter.id, seen, offer);
                offer.push(Change::Drop {
                    unit: waiter.id.clone(),
                });
            }
        }
    }
    let mut seen = BTreeSet::from([unit.to_owned()]);
    let mut offer = Vec::new();
    visit(left, unit, &mut seen, &mut offer);
    offer
}

/// `offer`, where each of its changes, made in order, is taken, and the
/// refused `change` after them is taken; otherwise no change, since none
/// can help.
fn offered(standing: &Standing, change: &ChangeProposal, offer: Vec<Change>) -> Vec<Change> {
    if offer.is_empty() {
        return offer;
    }
    let mut trial = standing.clone();
    for (number, each) in (change.number..).zip(offer.iter().chain([&change.change])) {
        let Some(proposal_hash) = proposal_hash(&trial, &change.proposal) else {
            return Vec::new();
        };
        let act = Act::Change(ChangeProposal {
            proposal: change.proposal.clone(),
            number,
            change: each.clone(),
            proposal_hash,
            by_member: change.by_member,
        });
        if take(&mut trial, &act, false).is_err() {
            return Vec::new();
        }
    }
    offer
}

/// A member's answer to a waiting proposal. A yes applies the proposal as
/// the change that it names leaves it, all or none, and drops each bolt that
/// it leaves empty; a send back or a drop ends it and leaves the plan.
pub(crate) fn answer(standing: &mut Standing, answer: &AnswerProposal) -> Result<(), Refusal> {
    let Some(index) = standing
        .proposals
        .iter()
        .position(|proposal| proposal.proposal == answer.proposal)
    else {
        return Err(unknown(&answer.proposal));
    };
    let proposal = &standing.proposals[index];
    if !proposal.waits() {
        return Err(not_waiting(proposal));
    }
    read_change(proposal, answer.changes)?;
    unchanged(
        standing,
        proposal,
        &answer.proposal_hash,
        Some(answer.changes),
    )?;
    if proposal.has_parts() {
        return Err(Refusal::new(
            Rule::ProposalHasParts,
            format!(
                "proposal {} has parts, and each part takes its own answer",
                proposal.proposal
            ),
        ));
    }
    let last = View::waiting(proposal, &standing.plan, proposal.last_change());
    let found = changes::found(&last, &standing.plan);
    let mut applies = None;
    let state = match answer.answer {
        Answer::Approved => {
            let view = View::waiting(proposal, &standing.plan, answer.changes);
            let at = format!(
                "proposal {} at change {}",
                proposal.proposal, answer.changes
            );
            units_agree(&view.staying().collect::<Vec<_>>(), &answer.units, &at)?;
            check(&standing.plan, &view, &proposal.repositories)?;
            applies = Some(view);
            ProposalState::Approved
        }
        Answer::SentBack | Answer::Dropped => {
            if let Some(unit) = answer.units.first() {
                return Err(Refusal::new(
                    Rule::AnswerUnitsDiffer,
                    format!(
                        "a send back or a drop of proposal {} names no unit, and the answer names unit {}",
                        proposal.proposal, unit.unit
                    ),
                ));
            }
            if answer.answer == Answer::SentBack {
                ProposalState::SentBack
            } else {
                ProposalState::Dropped
            }
        }
    };
    standing.proposals[index].state = state;
    standing.proposals[index].found = Some(found);
    if let Some(view) = applies {
        apply(standing, index, &view);
    }
    Ok(())
}

/// Approves the proposal at `index` of `standing` as `view` holds it: the plan
/// is as the view leaves it, but for each bolt that this leaves empty, which is
/// dropped, and the drive's milestones take what the view offers them.
pub(crate) fn apply(standing: &mut Standing, index: usize, view: &View) {
    let takes_from = view.takes_from(&standing.plan);
    standing.plan = view.leaves(&standing.plan);
    let left_out = milestones::take_offer(standing, &view.milestones);
    standing.proposals[index].left_out = left_out;
    standing.proposals[index].state = ProposalState::Approved;
    drop_empty(standing, &takes_from);
}

/// That a yes names each unit of `staying`, the units that the proposal or
/// its part, as `at` names it, adds, changes or moves, and no other, each
/// with the claims that the proposal gives it.
pub(crate) fn units_agree(
    staying: &[&ProposedUnit],
    given: &[AnsweredUnit],
    at: &str,
) -> Result<(), Refusal> {
    let differ = |words: String| Err(Refusal::new(Rule::AnswerUnitsDiffer, words));
    let named = named_units(given)?;
    for unit in staying {
        match named.get(unit.id.as_str()) {
            None => {
                return differ(format!(
                    "the approval does not name unit {} ({}), which {at} adds, changes or moves",
                    unit.id, unit.name
                ));
            }
            Some(claims) => claims_agree(unit, claims, at)?,
        }
    }
    for unit in named.keys() {
        if !staying.iter().any(|staying| staying.id == *unit) {
            return differ(format!(
                "the approval names unit {unit}, which {at} does not add, change or move"
            ));
        }
    }
    Ok(())
}

/// The units that a yes names, `given`, each once, with their claims.
pub(crate) fn named_units(
    given: &[AnsweredUnit],
) -> Result<BTreeMap<&str, BTreeSet<&str>>, Refusal> {
    let mut named: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for unit in given {
        let claims = unit.claims.iter().map(String::as_str).collect();
        if named.insert(&unit.unit, claims).is_some() {
            return Err(Refusal::new(
                Rule::AnswerUnitsDiffer,
                format!("the approval names unit {} twice", unit.unit),
            ));
        }
    }
    Ok(named)
}

/// That a yes names `unit` with the claims that it has, where `given` are those that
/// the yes gives it and `at` names what the yes answers.
pub(crate) fn claims_agree(
    unit: &ProposedUnit,
    given: &BTreeSet<&str>,
    at: &str,
) -> Result<(), Refusal> {
    let claims: BTreeSet<&str> = unit.claims.iter().map(String::as_str).collect();
    if *given == claims {
        return Ok(());
    }
    Err(Refusal::new(
        Rule::AnswerUnitsDiffer,
        format!(
            "the approval names unit {} ({}) with the claims {}, and {at} gives it {}",
            unit.id,
            unit.name,
            listed(given),
            listed(&claims)
        ),
    ))
}

/// `claims` in words.
fn listed(claims: &BTreeSet<&str>) -> String {
    if claims.is_empty() {
        "none".to_owned()
    } else {
        claims.iter().copied().collect::<Vec<_>>().join(", ")
    }
}

/// That an answer to `proposal` that read its changes up to `changes`
/// names no change past its last.
pub(crate) fn read_change(proposal: &Proposal, changes: u64) -> Result<(), Refusal> {
    let last = proposal.last_change();
    if changes > last {
        return Err(Refusal::new(
            Rule::ChangeUnknown,
            format!(
                "the answer to proposal {} names change {changes}, and its last change is {last}",
                proposal.proposal
            ),
        ));
    }
    Ok(())
}

/// The refusal of an act on no proposal.
pub(crate) fn unknown(id: &str) -> Refusal {
    Refusal::new(Rule::ProposalUnknown, format!("no proposal {id} is made"))
}

/// The refusal of an act on `proposal`, which does not wait.
pub(crate) fn not_waiting(proposal: &Proposal) -> Refusal {
    let state = match proposal.state {
        ProposalState::Waiting => "waiting",
        ProposalState::Approved => "approved",
        ProposalState::SentBack => "sent back",
        ProposalState::Dropped => "dropped",
        ProposalState::Withdrawn => "withdrawn",
    };
    Refusal::new(
        Rule::ProposalNotWaiting,
        format!(
            "proposal {} is {state}, and waits no more",
            proposal.proposal
        ),
    )
}

/// The refusal of `named` of `repository`, which the proposal does not
/// cover.
pub(crate) fn not_covered(named: &str, repository: &str) -> Refusal {
    Refusal::new(
        Rule::RepositoryNotCovered,
        format!("{named} is of {repository}, which the proposal does not cover"),
    )
}

/// The refusal of a new bolt `named` whose id names `existing`.
fn bolt_exists(named: &str, existing: &Bolt) -> Refusal {
    Refusal::new(
        Rule::BoltExists,
        format!("{named} names {}, a bolt of the plan", bolt_words(existing)),
    )
}

/// The refusal of a new unit `named` whose id names `existing`.
fn unit_exists(named: &str, existing: &Unit) -> Refusal {
    Refusal::new(
        Rule::UnitExists,
        format!("{named} names {}, a unit of the plan", unit_words(existing)),
    )
}

/// The refusal of a drop of the unit `id`, named `name`, which `waiter`
/// stays and waits for.
fn waited_for(id: &str, name: &str, waiter: &Unit) -> Refusal {
    Refusal::new(
        Rule::UnitWaitedFor,
        format!(
            "{} stays and waits for unit {id} ({name}), which the proposal drops",
            unit_words(waiter)
        ),
    )
}

/// How often the changes of a proposal were replayed, which a test counts
/// (code-behaves-correctly-under-load).
#[cfg(test)]
pub(crate) mod replays {
    use std::cell::Cell;

    thread_local!(static REPLAYS: Cell<usize> = const { Cell::new(0) });

    pub fn count() {
        REPLAYS.set(REPLAYS.get() + 1);
    }

    /// How often `work` replays the changes of a proposal.
    pub fn of(work: impl FnOnce()) -> usize {
        let before = REPLAYS.get();
        work();
        REPLAYS.get() - before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::judge::judge;
    use crate::plan::NewUnit;

    const ROLLWAY: &str = "boomdrivedev/rollway";

    fn id(n: u8) -> String {
        format!("{n:032x}")
    }

    /// The plan's open bolt `a` of `ROLLWAY`, with its queued unit `u`,
    /// and the waiting proposal `p` that covers `ROLLWAY`, whose change 1
    /// makes the bolt `b` and whose change 2 moves `u` to `b`.
    fn standing() -> Standing {
        let (a, b, u, p) = (id(0xa), id(0xb), id(0x1), id(0xf));
        let mut standing = Standing::default();
        standing.plan.bolts.push(Bolt {
            bolt: a.clone(),
            repository: ROLLWAY.to_owned(),
            name: "the-plan".to_owned(),
            goal: "The plan is kept.".to_owned(),
            state: BoltState::Open,
            policy: None,
            approvals: Vec::new(),
            came_back: false,
            placed_by_member: false,
            started: false,
            entered_event: 0,
        });
        standing
            .plan
            .lines
            .insert(ROLLWAY.to_owned(), vec![a.clone()]);
        standing.plan.units.push(Unit::made(
            &NewUnit {
                id: u.clone(),
                repository: ROLLWAY.to_owned(),
                bolt: Some(a),
                name: "keep-it".to_owned(),
                kind: "change".to_owned(),
                words: "Keep it.".to_owned(),
                points: 3,
                claims: vec!["the-plan-is-kept@0123456789ab".to_owned()],
                waits: Vec::new(),
            },
            UnitState::Queued,
        ));
        let propose = Act::Propose(Propose {
            proposal: p.clone(),
            repositories: vec![ROLLWAY.to_owned()],
            no_work: Vec::new(),
            milestones: Offered::default(),
            point: 0,
            bolts: Vec::new(),
            units: Vec::new(),
        });
        let take = |standing: &mut Standing, act| {
            judge(standing, &act).unwrap_or_else(|refusal| panic!("{refusal:?}"));
        };
        take(&mut standing, propose);
        let changes = [
            Change::NewBolt {
                bolt: b.clone(),
                repository: ROLLWAY.to_owned(),
                name: "the-next-plan".to_owned(),
                goal: "The next plan is kept.".to_owned(),
            },
            Change::Move {
                unit: u,
                bolt: Some(b),
            },
        ];
        for (number, change) in (1..).zip(changes) {
            let act = Act::Change(ChangeProposal {
                by_member: false,
                proposal: p.clone(),
                proposal_hash: proposal_hash(&standing, &p).unwrap(),
                number,
                change,
            });
            take(&mut standing, act);
        }
        standing
    }

    /// A change that moves a queued unit of the plan to a new bolt gives
    /// the unit in the new bolt, moved, with its fields from the plan.
    #[test]
    fn proposed_gives_a_unit_moved_to_a_new_bolt_there() {
        let proposed = standing().proposed(&id(0xf), 2).unwrap();
        assert_eq!(
            proposed.bolts,
            [ProposedBolt {
                bolt: id(0xb),
                repository: ROLLWAY.to_owned(),
                name: "the-next-plan".to_owned(),
                goal: "The next plan is kept.".to_owned(),
                new: true,
            }]
        );
        assert_eq!(proposed.units.len(), 1, "{proposed:?}");
        let unit = &proposed.units[0];
        assert_eq!(unit.id, id(0x1));
        assert_eq!(unit.does, Does::Move);
        assert_eq!(unit.bolt, Some(id(0xb)));
        assert_eq!(unit.name, "keep-it");
        assert_eq!(unit.claims, ["the-plan-is-kept@0123456789ab"]);
    }

    /// A change past `changes` is left out: at change 1 the proposal makes
    /// the bolt and touches no unit, and at change 0 it holds nothing.
    #[test]
    fn proposed_leaves_out_a_change_past_the_one_read() {
        let standing = standing();
        let at_one = standing.proposed(&id(0xf), 1).unwrap();
        assert_eq!(at_one.bolts.len(), 1);
        assert_eq!(at_one.units, []);
        let at_none = standing.proposed(&id(0xf), 0).unwrap();
        assert_eq!(at_none.bolts, []);
        assert_eq!(at_none.units, []);
    }

    #[test]
    fn proposed_gives_none_for_an_unknown_id() {
        assert_eq!(standing().proposed(&id(0xe), 2), None);
    }

    /// The standing of [`standing`] in which an answer at change 2 made work of
    /// `b` with `u`.
    fn settled() -> Standing {
        let mut standing = standing();
        let view = View::waiting(&standing.proposals[0], &standing.plan, 2);
        let found = changes::found(&view, &standing.plan);
        standing.plan = view.leaves(&standing.plan);
        standing.proposals[0].settled.push(Settled {
            changes: 2,
            how: How::Work,
            owners: vec![None],
            bolts: vec![id(0xb)],
            units: vec![id(0x1)],
            found,
        });
        standing
    }

    /// The change 3 of the proposal, which sets the points of `u`.
    fn points(points: u32) -> NumberedChange {
        let unit = id(0x1);
        NumberedChange {
            number: 3,
            change: Change::Points { unit, points },
        }
    }

    /// What waits is without the bolt and the unit that became work, and a
    /// reading at the change before the answer has both.
    #[test]
    fn what_waits_is_without_a_settled_bolt() {
        let standing = settled();
        let waiting = |last| View::waiting(&standing.proposals[0], &standing.plan, last);
        assert!(waiting(2).bolts.is_empty() && waiting(2).units.is_empty());
        assert_eq!(waiting(1).bolts.len(), 1);
    }

    /// A later change to the unit that became work joins it again, as a change to
    /// a unit of the plan, where it now is.
    #[test]
    fn a_change_joins_a_settled_unit_from_the_plan() {
        let mut standing = settled();
        standing.plan.units[0].words = "Keep it so.".to_owned();
        standing.proposals[0].changes.push(points(8));
        let waiting = View::waiting(&standing.proposals[0], &standing.plan, 3);
        assert!(waiting.bolts.is_empty());
        let unit = &waiting.units[&id(0x1)];
        assert_eq!((unit.does, unit.points), (Does::Change, 8));
        assert_eq!(unit.bolt, Some(id(0xb)));
        assert_eq!(unit.words, "Keep it so.");
    }

    /// The whole is the same before the bolt became work and after, whatever the
    /// plan then does to the unit.
    #[test]
    fn the_whole_is_unchanged_by_what_became_work() {
        let whole =
            |standing: &Standing, last| View::whole(&standing.proposals[0], &standing.plan, last);
        let before = standing();
        let mut after = settled();
        assert_eq!(whole(&after, 2), whole(&before, 2));
        after.plan.units[0].state = UnitState::Merged;
        after.plan.units[0].words = "Kept.".to_owned();
        after.plan.bolts[0].name = "the-plan-that-was".to_owned();
        assert_eq!(whole(&after, 2), whole(&before, 2));
        after.proposals[0].changes.push(points(8));
        let unit = &whole(&after, 3).units[&id(0x1)];
        assert_eq!((unit.does, unit.points), (Does::Move, 8));
        assert_eq!(unit.words, "Keep it.");
    }
}

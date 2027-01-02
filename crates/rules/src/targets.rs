//! Whether a milestone's target is met, and why
//! (a-milestones-state-is-worked-out-and-only-its-reaching-is-stored;
//! timber-answers-what-runs-where-and-rollways-rules-take-the-answer).
//!
//! The plan decides most targets by itself. For the others the caller asks
//! Boom where the claim stands, and then where the work runs, and gives what
//! it found: [`Standing::target_step`] says each time what to ask next, or the
//! target's state. What nobody can tell is not known, and never "not met".

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::milestones::{Milestone, MilestoneState, Target};
use crate::plan::{intent_name, Standing, Unit, UnitState};
use crate::proposal::ProposalState;

/// The names of the rules that Boom gives for each repository, by the
/// repository, or why it does not give them.
pub type Stands = BTreeMap<String, Result<BTreeSet<String>, String>>;

/// What the caller found of a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Runs {
    /// It is at the version `version`, which holds each landing of the work.
    Holds { version: String },
    /// Nobody can tell, for this reason.
    NotKnown { why: String },
}

/// What is known of a target.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TargetState {
    Met,
    /// Something of it is still to do.
    Left,
    /// No unit of the plan is for its claim.
    NoWork,
    NotKnown,
}

/// Why a target is in its state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why<'a> {
    /// Its milestone was reached, once and for good.
    Reached,
    /// The member that it names ended it.
    Ended,
    /// It ends by the word of the member `by`.
    WaitsForWord { by: &'a str },
    /// A proposal with a unit for its claim waits for its answer.
    Proposal,
    /// So many of its units landed, and not all of them.
    Landed { landed: usize, of: usize },
    /// No unit is for its claim at its version, and so many for another one.
    NoWork { other_versions: usize },
    /// Planning has not said whether these repositories need work for it.
    Planning { repositories: Vec<&'a str> },
    /// Its place is at this version, which holds its work.
    Holds { version: String },
    /// Boom does not say where its claim stands, or nobody can tell what its
    /// place holds, for this reason.
    NotKnown { why: String },
}

/// What the plan and its proposals say of the work for a claim at a version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Work<'a> {
    /// The units that count: each that names the claim at the version and was
    /// not dropped.
    pub units: Vec<&'a Unit>,
    /// How many units that were not dropped name the claim at another version
    /// alone.
    pub other_versions: usize,
    /// Whether a waiting proposal holds a unit for the claim, at any version.
    pub is_proposed: bool,
    /// The repositories for which planning has answered: one of the units that
    /// count is in it, or an approved proposal says why it needs no work.
    pub answered: BTreeSet<&'a str>,
}

/// What a caller does next to know a target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step<'a> {
    /// Nothing: the target is in this state.
    Is { state: TargetState, why: Why<'a> },
    /// It asks Boom for the rules of each of these repositories.
    AskBoom { repositories: Vec<&'a str> },
    /// It asks where the work of these units runs, each of which landed.
    AskPlace { units: Vec<&'a Unit> },
}

impl<'a> Step<'a> {
    fn is(state: TargetState, why: Why<'a>) -> Step<'a> {
        Step::Is { state, why }
    }
}

impl Target {
    /// The claim that it names, by its version, or none where it is in words.
    pub fn claim(&self) -> Option<&str> {
        match self {
            Target::Channel { claim, .. } | Target::Installation { claim, .. } => Some(claim),
            Target::Words { .. } => None,
        }
    }
}

/// Whether `claims` hold the claim named `name` at any version.
fn names(claims: &[String], name: &str) -> bool {
    claims.iter().any(|claim| intent_name(claim) == name)
}

impl Standing {
    /// The work for `claim`, `<name>@<version>`, and what else the plan says
    /// of it.
    pub fn work_of(&self, claim: &str) -> Work<'_> {
        let name = intent_name(claim);
        let kept = self.plan.units.iter();
        let (units, others): (Vec<&Unit>, Vec<&Unit>) = kept
            .filter(|unit| unit.state != UnitState::Dropped && names(&unit.claims, name))
            .partition(|unit| unit.claims.iter().any(|own| own == claim));
        let mut waiting = self.proposals.iter().filter(|proposal| proposal.waits());
        let is_proposed = waiting.any(|proposal| {
            let units = self.yes_units(&proposal.proposal, proposal.last_change());
            let mut units = units.into_iter().flatten();
            units.any(|unit| names(&unit.claims, name))
        });
        let approved = self.proposals.iter();
        let approved = approved.filter(|proposal| proposal.state == ProposalState::Approved);
        let reasons = approved.flat_map(|proposal| proposal.reasons());
        let reasons = reasons.filter(|reason| reason.claim == claim);
        let in_units = units.iter().map(|unit| unit.repository.as_str());
        let answered = in_units
            .chain(reasons.map(|reason| reason.repository.as_str()))
            .collect();
        Work {
            other_versions: others.len(),
            is_proposed,
            answered,
            units,
        }
    }

    /// What the caller does next to know `target` of `milestone`, where Boom
    /// gave `stands` so far, and `runs` is what the caller found of the
    /// target's place, or none before it asked. The first rule that fits
    /// decides, so nothing is asked for a target that the plan decides, and
    /// its place only once planning has answered.
    pub fn target_step<'a>(
        &'a self,
        milestone: &Milestone,
        target: &'a Target,
        stands: &Stands,
        runs: Option<&Runs>,
    ) -> Step<'a> {
        if milestone.state == MilestoneState::Reached {
            return Step::is(TargetState::Met, Why::Reached);
        }
        let claim = match target {
            Target::Words { id, .. } if milestone.ended.contains(id) => {
                return Step::is(TargetState::Met, Why::Ended);
            }
            Target::Words { by, .. } => {
                return Step::is(TargetState::Left, Why::WaitsForWord { by });
            }
            Target::Channel { claim, .. } | Target::Installation { claim, .. } => claim,
        };
        let work = self.work_of(claim);
        if work.is_proposed {
            return Step::is(TargetState::Left, Why::Proposal);
        }
        if work.units.is_empty() {
            let other_versions = work.other_versions;
            return Step::is(TargetState::NoWork, Why::NoWork { other_versions });
        }
        let has_landed = |unit: &&&Unit| self.plan.has_landed(unit);
        let (landed, of) = (
            work.units.iter().filter(has_landed).count(),
            work.units.len(),
        );
        if landed < of {
            return Step::is(TargetState::Left, Why::Landed { landed, of });
        }
        if let Some(step) = self.planning_step(claim, &work, stands) {
            return step;
        }
        match runs {
            None => Step::AskPlace { units: work.units },
            Some(Runs::NotKnown { why }) => {
                Step::is(TargetState::NotKnown, Why::NotKnown { why: why.clone() })
            }
            Some(Runs::Holds { version }) => {
                let version = version.clone();
                Step::is(TargetState::Met, Why::Holds { version })
            }
        }
    }

    /// What is next before each repository of the plan has planning's answer
    /// for `claim`, whose work is `work`, or none once each that owes one has
    /// it. A repository owes one where Boom gives the claim as one that stands
    /// there, or where a unit there names another version of it.
    fn planning_step<'a>(
        &'a self,
        claim: &str,
        work: &Work<'a>,
        stands: &Stands,
    ) -> Option<Step<'a>> {
        let name = intent_name(claim);
        let units = self.plan.units.iter();
        let units = units.filter(|unit| !work.answered.contains(unit.repository.as_str()));
        let (mut owe, mut others) = (BTreeSet::new(), BTreeSet::new());
        for unit in units {
            others.insert(unit.repository.as_str());
            if unit.state != UnitState::Dropped && names(&unit.claims, name) {
                owe.insert(unit.repository.as_str());
            }
        }
        others.retain(|repository| !owe.contains(repository));
        let is_unasked = |repository: &&&str| !stands.contains_key(**repository);
        let repositories: Vec<&str> = others.iter().filter(is_unasked).copied().collect();
        if !repositories.is_empty() {
            return Some(Step::AskBoom { repositories });
        }
        let mut unread = None;
        for repository in others {
            match &stands[repository] {
                Ok(rules) if rules.contains(name) => {
                    owe.insert(repository);
                }
                Ok(_) => {}
                Err(why) => unread = unread.or(Some(why)),
            }
        }
        if !owe.is_empty() {
            let repositories = owe.into_iter().collect();
            let why = Why::Planning { repositories };
            return Some(Step::is(TargetState::NotKnown, why));
        }
        let why = unread?.clone();
        Some(Step::is(TargetState::NotKnown, Why::NotKnown { why }))
    }
}

//! An agent takes back a proposal that waits, with a reason for each claim
//! that the plan then loses (`v1.ProposalWithdrawn`). It ends nothing that a
//! member signed, and no claim gets lost by it.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::act::Withdraw;
use crate::changes;
use crate::plan::Standing;
use crate::proposal::{Change, Proposal, ProposalState};
use crate::proposing::{not_waiting, unknown, View};
use crate::reasons::{self, NoWork};
use crate::signed::unchanged;
use crate::verdict::{Refusal, Rule};

/// What a withdrawal said, which stands with no yes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Withdrawn {
    /// Why the plan was taken back.
    pub words: String,
    /// Why each claim that it would have lost needs no work.
    pub no_work: Vec<NoWork>,
}

/// A claim of one repository, by its version.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ClaimThere {
    pub repository: String,
    pub claim: String,
}

impl Standing {
    /// Each claim that a withdrawal of the proposal `proposal` gives a reason
    /// for, in the order of the repositories and then of the claims: each that
    /// a unit of it ever named, as it was made or in one of its changes, also
    /// where that unit was dropped from it since, but one that an open unit of
    /// the plan names there without it. None where no proposal `proposal` is
    /// made.
    pub fn claims_without(&self, proposal: &str) -> Option<Vec<ClaimThere>> {
        let mut lost = named_ever(self.proposal(proposal)?, self);
        let open = self.plan.units.iter().filter(|unit| unit.in_work());
        for unit in open {
            lost.retain(|lost| {
                lost.repository != unit.repository || !unit.claims.contains(&lost.claim)
            });
        }
        Some(lost.into_iter().collect())
    }
}

/// Each claim that a unit of `proposal` ever named, in its repository. A unit
/// of the plan that a change alone touches names the claims that it has there.
fn named_ever(proposal: &Proposal, standing: &Standing) -> BTreeSet<ClaimThere> {
    let mut named = BTreeSet::new();
    let mut name = |repository: &str, claims: &[String]| {
        named.extend(claims.iter().map(|claim| ClaimThere {
            repository: repository.to_owned(),
            claim: claim.clone(),
        }));
    };
    for unit in &proposal.units {
        name(&unit.repository, &unit.claims);
    }
    for numbered in &proposal.changes {
        match &numbered.change {
            Change::Add { unit } => name(&unit.repository, &unit.claims),
            Change::Move { unit, .. }
            | Change::RenameUnit { unit, .. }
            | Change::Kind { unit, .. }
            | Change::Points { unit, .. }
            | Change::Waits { unit, .. }
            | Change::Drop { unit } => {
                if let Some(held) = standing.plan.unit(unit) {
                    name(&held.repository, &held.claims);
                }
            }
            Change::NewBolt { .. }
            | Change::RenameBolt { .. }
            | Change::NoWork { .. }
            | Change::Milestones { .. } => {}
        }
    }
    named
}

/// An agent's withdrawal of a waiting proposal as it stands, which no member
/// answered in part or changed, with a reason for each claim that it loses. It
/// leaves the plan as it was, and the proposal's repositories free.
pub(crate) fn withdraw(standing: &mut Standing, withdraw: &Withdraw) -> Result<(), Refusal> {
    let id = &withdraw.proposal;
    let Some(proposal) = standing.proposal(id) else {
        return Err(unknown(id));
    };
    if !proposal.waits() {
        return Err(not_waiting(proposal));
    }
    if proposal.member_signed || !proposal.answers.is_empty() {
        return Err(Refusal::new(
            Rule::ProposalSignedByMember,
            format!(
                "a member answered a part of proposal {id} or made one of its changes, and an agent ends nothing that a member signed: tell the member why, and they drop it"
            ),
        ));
    }
    unchanged(standing, proposal, &withdraw.proposal_hash, None)?;
    reasons::hold(&withdraw.no_work, &proposal.repositories)?;
    let lost = standing.claims_without(id).unwrap_or_default();
    let has_no_reason = |lost: &&ClaimThere| {
        !withdraw
            .no_work
            .iter()
            .any(|given| given.repository == lost.repository && given.claim == lost.claim)
    };
    let missing: Vec<String> = lost
        .iter()
        .filter(has_no_reason)
        .map(|lost| format!("{} in {}", lost.claim, lost.repository))
        .collect();
    if !missing.is_empty() {
        return Err(Refusal::new(
            Rule::ClaimWithNoReason,
            format!(
                "the withdrawal of proposal {id} gives no reason why no work is needed for {}, and no open unit of the plan names that claim there",
                missing.join(", or ")
            ),
        ));
    }
    let view = View::waiting(proposal, &standing.plan, proposal.last_change());
    let found = changes::found(&view, &standing.plan);
    let mut held = standing.proposals.iter_mut();
    if let Some(proposal) = held.find(|held| held.proposal == *id) {
        proposal.state = ProposalState::Withdrawn;
        proposal.found = Some(found);
        proposal.withdrawn = Some(Withdrawn {
            words: withdraw.words.clone(),
            no_work: withdraw.no_work.clone(),
        });
    }
    Ok(())
}

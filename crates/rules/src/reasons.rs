//! Why a claim needs no work in a repository: the reasons that a proposal
//! gives beside its work, which a yes approves with it
//! (a-planning-run-gives-each-due-claim-work-or-says-why-it-needs-none).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::plan::Standing;
use crate::proposal::{Proposal, ProposalState};
use crate::proposing::{not_covered, View};
use crate::verdict::{Refusal, Rule};

/// Why a claim needs no work in one repository: the store's `no_work`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoWork {
    pub repository: String,
    /// The claim, by its version.
    pub claim: String,
    /// The reason, in words.
    pub why: String,
    pub looked_at: LookedAt,
}

/// What a planning run looked at in the repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LookedAt {
    /// The commit that the run read.
    pub revision: String,
    /// The files that show the reason, or none where the claim has nothing to
    /// do with the repository.
    pub paths: Vec<String>,
}

/// `reasons` as a hash holds them, each whole, in the order of their
/// repositories and then of their claims.
pub(crate) fn in_order(reasons: &[NoWork]) -> Vec<&NoWork> {
    let mut reasons: Vec<&NoWork> = reasons.iter().collect();
    reasons.sort_by(|a, b| (&a.repository, &a.claim).cmp(&(&b.repository, &b.claim)));
    reasons
}

/// That each of `reasons`, those of a proposal that covers `covered`, is of a
/// repository that it covers, and that no two are of one claim there.
pub(crate) fn hold(reasons: &[NoWork], covered: &[String]) -> Result<(), Refusal> {
    let mut given = BTreeSet::new();
    for reason in reasons {
        let named = format!("the reason that {} needs no work", reason.claim);
        if !covered.contains(&reason.repository) {
            return Err(not_covered(&named, &reason.repository));
        }
        if !given.insert((&reason.repository, &reason.claim)) {
            return Err(Refusal::new(
                Rule::NamedTwice,
                format!(
                    "{named} is given twice for the repository {}",
                    reason.repository
                ),
            ));
        }
    }
    Ok(())
}

impl Proposal {
    /// The reasons that it gives as its last change leaves them.
    pub fn reasons(&self) -> &[NoWork] {
        View::reasons_of(self, self.last_change())
    }
}

impl Standing {
    /// Each reason of a proposal that stands: those of each proposal that has
    /// its yes, those that a withdrawal gave, which need none, and of no
    /// proposal that was sent back or dropped. A run that made no
    /// proposal keeps its reasons with its result, which the rules do not
    /// hold.
    pub fn reasons_that_stand(&self) -> impl Iterator<Item = &NoWork> {
        self.proposals
            .iter()
            .flat_map(|proposal| match (&proposal.state, &proposal.withdrawn) {
                (ProposalState::Approved, _) => proposal.reasons(),
                (ProposalState::Withdrawn, Some(withdrawn)) => &withdrawn.no_work,
                _ => &[],
            })
    }
}

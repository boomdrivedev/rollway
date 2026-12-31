//! What the judge gives: the act taken, with the standing that it leaves,
//! or the act refused, with its rule, its reason in words and the changes
//! that it offers.

use serde::{Deserialize, Serialize};

use crate::plan::Standing;
use crate::proposal::Change;

/// The judge's answer to one act.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Verdict {
    /// The act is taken, and leaves this standing.
    Taken(Box<Standing>),
    /// The act is refused, and the standing is as it was.
    Refused(Refusal),
}

/// Why an act is refused, and what it offers instead.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refusal {
    pub rule: Rule,
    /// The reason, naming the bolt, the unit or the proposal by id and by
    /// name, or the next elaboration by id and by its intents.
    pub words: String,
    /// The changes that take a refused move's or drop's dependent units
    /// along, each its own change, in the order to make them; empty where
    /// it offers none.
    pub offer: Vec<Change>,
    /// The command of Rollway's that lets the refused work go on, whole, where
    /// it names what the refusal is about.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

impl Refusal {
    /// A refusal under `rule` with `words`, which offers no change.
    pub fn new(rule: Rule, words: impl Into<String>) -> Refusal {
        Refusal {
            rule,
            words: words.into(),
            offer: Vec::new(),
            next: None,
        }
    }
}

/// Each rule that an act is refused under, as one kebab-case word.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Rule {
    /// A proposal whose id names one already made.
    ProposalExists,
    /// A change or an answer to no proposal.
    ProposalUnknown,
    /// A change or an answer to a proposal that does not wait.
    ProposalNotWaiting,
    /// A proposal that covers a repository that a waiting proposal covers.
    RepositoryWaits,
    /// A bolt, a unit or new work of a repository that the proposal does
    /// not cover.
    RepositoryNotCovered,
    /// A change whose number is not one past the last.
    ChangeOutOfOrder,
    /// An answer that names a change past the last.
    ChangeUnknown,
    /// An answer to a proposal, or a change of one, that changed after its
    /// maker read it: a hash that it names is no longer the proposal's or its
    /// part's.
    ProposalChangedSince,
    /// An answer whose units or claims differ from the proposal's.
    AnswerUnitsDiffer,
    /// A proposal that names one bolt or one unit twice.
    NamedTwice,
    /// A new bolt whose id names a bolt.
    BoltExists,
    /// An act on, in or after a bolt that is not open, or that no proposal
    /// makes.
    BoltNotOpen,
    /// A unit in, or a move to or after, a bolt of another repository.
    BoltOfAnotherRepository,
    /// A close or a removal of a bolt with a started unit.
    BoltHasWork,
    /// A bolt moved after itself.
    LineAfterItself,
    /// A new unit whose id names a unit.
    UnitExists,
    /// An act on no unit of the plan or the proposal.
    UnitUnknown,
    /// A change, a move, a drop or a start of a unit that is not queued,
    /// a change on a unit that the proposal drops, or a removal of a unit
    /// that is neither queued nor back.
    UnitNotQueued,
    /// An end of a unit that is not started.
    UnitNotStarted,
    /// A retry of a unit that did not come back.
    UnitNotCameBack,
    /// A retry of a bolt that did not come back.
    BoltNotCameBack,
    /// A retry of a bolt that came back, from an agent's place: a bolt's own
    /// question is a member's alone.
    BoltRetryNotAMembers,
    /// An end that the plan holds already, a start with another number than
    /// the work's next or with the launch of a try that ended, a start of a
    /// bolt that has started or that waits for its answer, or an answer that
    /// names another launch than the work's last that ended.
    LaunchNotLast,
    /// A removal that does not name just the units that go with its work
    /// (a-unit-that-came-back-is-tried-again-or-dropped).
    DependentsDiffer,
    /// A removal of work, a move of a bolt or a unit added to one, where the
    /// work or the bolt changed after the act's maker read it, or a start from
    /// another branch than the unit's.
    WorkChangedSince,
    /// A unit that a proposal gives another repository than its own.
    UnitOfAnotherRepository,
    /// A name that an open bolt or a unit in work of the repository holds.
    NameTaken,
    /// Points that are no Fibonacci number from 1 to 89.
    PointsOffScale,
    /// A wait on no unit of the plan or the proposal.
    WaitUnknown,
    /// A wait on a unit that is not in the unit's own bolt and whose work
    /// has not landed.
    WaitAcrossBolts,
    /// Waits that make a circle.
    WaitsCircle,
    /// A drop of a unit that a unit that stays waits for.
    UnitWaitedFor,
    /// A start of a unit that waits for a unit that has not merged, or that
    /// merged into another bolt that has not landed.
    WaitNotMerged,
    /// A start of a unit that waits for planning, since a rule of it was replaced,
    /// or an ended try of it had an amendment, and planning has not answered for
    /// that in the plan. The unit can be one that was never tried.
    UnitWaitsForPlanning,
    /// A start of a unit with a version of a rule of which the host's versions in
    /// force say nothing, so that nobody knows whether the rule changed
    /// (a-figure-a-tool-cannot-measure-is-absent-with-its-reason). Any other
    /// refusal of the start comes first.
    RuleNotKnown,
    /// A next elaboration whose id names one already proposed.
    ElaborationExists,
    /// A next elaboration that covers an intent, by its name, whose next
    /// elaboration waits (an-intent-has-at-most-one-next-elaboration-waiting).
    IntentWaits,
    /// An answer to no next elaboration.
    ElaborationUnknown,
    /// An answer to a next elaboration that does not wait.
    ElaborationNotWaiting,
    /// An answer to a next elaboration that is not as its maker read it.
    ElaborationChangedSince,
    /// A policy of a bolt whose policy is manual, which keeps it
    /// (a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed).
    BoltManual,
    /// A policy of `auto` for a bolt whose policy is auto.
    PolicyUnchanged,
    /// An approval of a bolt whose policy is auto.
    BoltAuto,
    /// A parts set that does not hold the proposal's work at its last
    /// change (a-unit-is-in-the-part-of-each-owner-of-its-intents).
    PartsDiffer,
    /// A part's answer to a part that the proposal does not have.
    PartUnknown,
    /// A whole answer to a proposal that holds a parts set or a part's
    /// answer (a-proposal-takes-a-yes-for-each-owners-part).
    ProposalHasParts,
    /// A member's act whose signature does not verify with a key that the
    /// drive's ledger holds for them, over what the store holds
    /// (a-carried-act-counts-only-by-its-makers-own-signature).
    ActNotCounted,
    /// A member's act of which nothing says whether it counts, as the drive's
    /// ledger does not read or is not known up to the act: it is neither a
    /// yes nor none (a-gate-check-fails-what-it-cannot-read).
    ActNotJudged,
    /// An event of a store that the rules cannot read, or that is no act on
    /// the plan or a proposal: the store passes it over, and goes on.
    Unreadable,
}

impl Rule {
    /// Each rule, in the order of the design's list.
    pub const ALL: [Rule; 49] = [
        Rule::ProposalExists,
        Rule::ProposalUnknown,
        Rule::ProposalNotWaiting,
        Rule::RepositoryWaits,
        Rule::RepositoryNotCovered,
        Rule::ChangeOutOfOrder,
        Rule::ChangeUnknown,
        Rule::ProposalChangedSince,
        Rule::AnswerUnitsDiffer,
        Rule::NamedTwice,
        Rule::BoltExists,
        Rule::BoltNotOpen,
        Rule::BoltOfAnotherRepository,
        Rule::BoltHasWork,
        Rule::LineAfterItself,
        Rule::UnitExists,
        Rule::UnitUnknown,
        Rule::UnitNotQueued,
        Rule::UnitNotStarted,
        Rule::UnitNotCameBack,
        Rule::BoltNotCameBack,
        Rule::BoltRetryNotAMembers,
        Rule::LaunchNotLast,
        Rule::DependentsDiffer,
        Rule::WorkChangedSince,
        Rule::UnitOfAnotherRepository,
        Rule::NameTaken,
        Rule::PointsOffScale,
        Rule::WaitUnknown,
        Rule::WaitAcrossBolts,
        Rule::WaitsCircle,
        Rule::UnitWaitedFor,
        Rule::WaitNotMerged,
        Rule::UnitWaitsForPlanning,
        Rule::RuleNotKnown,
        Rule::ElaborationExists,
        Rule::IntentWaits,
        Rule::ElaborationUnknown,
        Rule::ElaborationNotWaiting,
        Rule::ElaborationChangedSince,
        Rule::BoltManual,
        Rule::PolicyUnchanged,
        Rule::BoltAuto,
        Rule::PartsDiffer,
        Rule::PartUnknown,
        Rule::ProposalHasParts,
        Rule::ActNotCounted,
        Rule::ActNotJudged,
        Rule::Unreadable,
    ];
}

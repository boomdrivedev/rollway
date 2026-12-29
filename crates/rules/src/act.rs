//! The acts on a drive's plan, on a waiting proposal or on an intent's
//! next elaboration: thirty events of versions 1, 2, 4 and 5 of
//! Rollway's store, each read with the arguments that the rules judge, the
//! rest ignored. Version 2's unit runs are version 1's acts. The events of
//! the form `rollway-act/1`, and `v5.BoltOwnerSet` and `v5.BoltOwnerRemoved`,
//! are what Rollway writes; the five that they follow stay read, so that an
//! old store opens.

use livestore_schema::Event as _;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::events::{v1, v2, v4, v5};
use crate::plan::{present, NewUnit, OwnerSource, Policy};
use crate::proposal::{Change, Part, ProposedBolt, ProposedUnit};

/// One act on a drive's plan, on a waiting proposal or on an intent's next
/// elaboration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// `v1.ProposalMade`.
    Propose(Propose),
    /// `v5.ProposalChanged`, or `v1.ProposalChanged` of an old store.
    Change(ChangeProposal),
    /// `v5.ProposalAnswered`, or `v1.ProposalAnswered` of an old store.
    Answer(AnswerProposal),
    /// `v1.UnitAdded`: a unit added to an open bolt.
    AddUnit(AddUnit),
    /// `v1.BoltMoved`: a bolt moved in its repository's line.
    MoveBolt(MoveBolt),
    /// `v1.BoltHeld`.
    HoldBolt(OnBolt),
    /// `v1.BoltReleased`.
    ReleaseBolt(OnBolt),
    /// `v1.BoltClosed`.
    CloseBolt(OnBolt),
    /// `v1.UnitStarted` or `v2.UnitStarted`.
    StartUnit(OnUnit),
    /// `v1.UnitMerged` or `v2.UnitMerged`.
    MergeUnit(OnUnit),
    /// `v1.UnitDropped` or `v2.UnitDropped`.
    DropUnit(OnUnit),
    /// `v5.WorkAttemptFinished`: a launch of the plan's work ended
    /// (a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged).
    FinishTry(FinishTry),
    /// `v5.WorkRetryRequested`: work that came back is to be tried again
    /// (a-unit-that-came-back-is-tried-again-or-dropped).
    Retry(Retry),
    /// `v5.WorkRemoved`: a member's removal of work from the plan.
    Remove(Remove),
    /// `v1.ElaborationProposed`: an intent's next elaboration proposed
    /// (rollway-holds-an-intents-next-elaboration-for-a-members-yes).
    ProposeElaboration(ProposeElaboration),
    /// `v1.ElaborationAnswered`.
    AnswerElaboration(AnswerElaboration),
    /// `v2.BoltPolicySet`: a bolt's promotion policy set.
    SetPolicy(SetPolicy),
    /// `v2.BoltApproved`: one head of a bolt approved.
    Approve(Approve),
    /// `v5.BoltOwnerSet`, or `v4.BoltOwned` of an old store: a bolt's owner set, a member or none
    /// (work-takes-the-owner-of-the-intent-it-comes-from).
    OwnBolt(OwnBolt),
    /// `v5.ProposalPartsSet`: a waiting proposal's parts set as of its last
    /// change (a-unit-is-in-the-part-of-each-owner-of-its-intents).
    SetParts(SetParts),
    /// `v5.ProposalPartAnswered`, or `v5.PartAnswered` of an old store: one
    /// part of a waiting proposal answered
    /// (a-proposal-takes-a-yes-for-each-owners-part;
    /// a-parts-answer-stands-while-its-part-is-as-the-answer-read-it).
    AnswerPart(AnswerPart),
    /// `v5.BoltOwnerRemoved`, or `v5.BoltUnowned` of an old store: a bolt
    /// left with no owner because its owner left the Account (a-member-who-leaves-leaves-their-open-work-unowned-on-one-card).
    UnownBolt(UnownBolt),
}

/// The arguments of `v1.ProposalMade` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Propose {
    pub proposal: String,
    pub repositories: Vec<String>,
    pub bolts: Vec<ProposedBolt>,
    pub units: Vec<ProposedUnit>,
}

/// The arguments of a proposal's change that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeProposal {
    pub proposal: String,
    /// The proposal as its maker read it, by [`crate::signed::proposal_hash`];
    /// none where the event is one of an old store, which names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposal_hash: Option<String>,
    pub number: u64,
    pub change: Change,
}

/// The arguments of an answer to a whole proposal that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerProposal {
    pub proposal: String,
    /// The proposal as its maker read it, by [`crate::signed::proposal_hash`];
    /// none where the event is one of an old store, which names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposal_hash: Option<String>,
    pub answer: Answer,
    /// The last change that the member read.
    pub changes: u64,
    pub units: Vec<AnsweredUnit>,
}

/// A member's answer to a waiting proposal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Answer {
    Approved,
    SentBack,
    Dropped,
}

/// A unit that a yes makes or changes, with the claims that it makes hold,
/// each by its version: version 1's `answered_unit`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnsweredUnit {
    pub unit: String,
    pub claims: Vec<String>,
}

/// The arguments of `v1.UnitAdded` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddUnit {
    pub unit: NewUnit,
}

/// The arguments of `v1.BoltMoved` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveBolt {
    pub bolt: String,
    /// The open bolt that it follows, or none for the head of the line.
    #[serde(deserialize_with = "present")]
    pub after: Option<String>,
}

/// The arguments of an act on one bolt that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnBolt {
    pub bolt: String,
}

/// The arguments of an act on one unit that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnUnit {
    pub unit: String,
}

/// A unit or a bolt of the plan, by its type and its id.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Work {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: WorkType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WorkType {
    Unit,
    Bolt,
}

/// The arguments of `v5.WorkAttemptFinished` that the rules read: neither
/// where it landed nor its time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinishTry {
    pub work: Work,
    /// The launch that ended, by its id.
    pub launch: String,
    pub outcome: Outcome,
    /// The words of the end, or none.
    #[serde(deserialize_with = "present")]
    pub words: Option<String>,
    /// The head of the branch that flume kept, or none.
    #[serde(deserialize_with = "present")]
    pub head: Option<String>,
}

/// How a launch ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Landed,
    Done,
    Dropped,
    Refused,
    Canceled,
}

/// The arguments of `v5.WorkRetryRequested` that the rules read: neither
/// the member who asked nor when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Retry {
    pub work: Work,
    /// The launch whose end it answers.
    pub launch: String,
    /// The words that it gives the next try, or none.
    #[serde(deserialize_with = "present")]
    pub words: Option<String>,
    /// The bolt's request to merge that failed or was rejected and that it
    /// answers, or none where it answers a launch that ended.
    #[serde(default)]
    pub request_number: Option<i64>,
    /// The place of the agent that asked, or none where a member did.
    #[serde(default)]
    pub place: Option<String>,
}

/// The arguments of `v5.WorkRemoved` that the rules read: neither its
/// signature nor its time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Remove {
    pub work: Work,
    /// The work as its maker read it, by [`Standing::work_hash`].
    ///
    /// [`Standing::work_hash`]: crate::Standing::work_hash
    pub work_hash: String,
    /// The launch whose end it answers, or none for work that no launch of
    /// has ended.
    #[serde(deserialize_with = "present")]
    pub launch: Option<String>,
    /// Each unit that goes with the work.
    pub dependents: Vec<String>,
}

/// The arguments of `v1.ElaborationProposed` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposeElaboration {
    pub elaboration: String,
    /// What it is about, in one line of 1 to 80 characters.
    pub subject: String,
    /// The intents that it covers, one or more, each by its version, as Boom
    /// cites it
    /// (an-elaboration-covers-one-or-more-intents-and-curation-gathers-them).
    pub intents: Vec<String>,
    /// The kind that runs it.
    pub kind: String,
}

/// The arguments of `v1.ElaborationAnswered` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerElaboration {
    pub elaboration: String,
    pub answer: Answer,
}

/// The arguments of `v2.BoltPolicySet` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetPolicy {
    pub bolt: String,
    pub policy: Policy,
}

/// The arguments of `v2.BoltApproved` that the rules read: neither its
/// signature nor its time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Approve {
    pub bolt: String,
    /// The head that it lets through, a full commit id.
    pub artifact: String,
    /// The approver, by their member id.
    pub approver: String,
}

/// The arguments of a bolt's owner set that the rules read. Its branch and its
/// time are the event's alone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnBolt {
    pub bolt: String,
    pub repository: String,
    /// The member who owns the bolt, by their id, or none.
    #[serde(deserialize_with = "present")]
    pub owner: Option<String>,
    pub from: OwnerSource,
    /// The intent whose owner the bolt took, or none.
    #[serde(deserialize_with = "present")]
    pub intent: Option<String>,
}

/// The arguments of `v5.ProposalPartsSet` that the rules read: not its
/// time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetParts {
    pub proposal: String,
    /// The proposal's last change that the parts follow, or 0.
    pub change: u64,
    pub parts: Vec<Part>,
}

/// The arguments of an answer to one part that the rules read: neither its
/// notes, its signature nor its time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerPart {
    pub proposal: String,
    /// The proposal as its maker read it, by [`crate::signed::proposal_hash`];
    /// none where the event is one of an old store, which names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposal_hash: Option<String>,
    /// The part as its maker read it, by [`crate::signed::part_hash`]; none
    /// where `proposal_hash` is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_hash: Option<String>,
    /// The owner of the part that it answers, by their id, or none for the
    /// part of no owner.
    #[serde(deserialize_with = "present")]
    pub owner: Option<String>,
    pub answer: Answer,
    /// The last change that the member read.
    pub changes: u64,
    pub units: Vec<AnsweredUnit>,
    /// How far its maker had read the store; none where the event is one of
    /// an old store, which does not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_up_to: Option<Read>,
}

/// How far the maker of an act had read the store, as the rules read it: the
/// number of the newest event. [`crate::signed::check`] holds its head to the
/// store's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Read {
    pub number: u64,
}

/// The arguments of a bolt's owner removed that the rules read: not its branch,
/// its entry, its units or its time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnownBolt {
    pub bolt: String,
    pub repository: String,
    /// The member who owned the bolt and left, by their id.
    pub member: String,
}

/// Why an event is no act that the rules can read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unreadable {
    /// The event's name names no act on the plan or a proposal.
    NoAct(String),
    /// The event's arguments lack a field that the rules read, or hold one
    /// of another form, with serde's words.
    Args(String, String),
}

impl Act {
    /// The act that the event named `name` with the arguments `args` is,
    /// each event named by its generated type
    /// (a-reader-names-each-event-by-its-stores-generated-definition).
    pub fn from_event(name: &str, args: Value) -> Result<Act, Unreadable> {
        Ok(match name {
            v1::ProposalMade::NAME => Act::Propose(read(name, args)?),
            v1::ProposalChanged::NAME => Act::Change(read(name, args)?),
            v5::ProposalChanged::NAME => Act::Change(read(name, hashed(name, args, &[PROPOSAL])?)?),
            v1::ProposalAnswered::NAME => Act::Answer(read(name, args)?),
            v5::ProposalAnswered::NAME => {
                Act::Answer(read(name, hashed(name, args, &[PROPOSAL])?)?)
            }
            v1::UnitAdded::NAME => Act::AddUnit(read(name, args)?),
            v1::BoltMoved::NAME => Act::MoveBolt(read(name, args)?),
            v1::BoltHeld::NAME => Act::HoldBolt(read(name, args)?),
            v1::BoltReleased::NAME => Act::ReleaseBolt(read(name, args)?),
            v1::BoltClosed::NAME => Act::CloseBolt(read(name, args)?),
            v1::UnitStarted::NAME | v2::UnitStarted::NAME => Act::StartUnit(read(name, args)?),
            v1::UnitMerged::NAME | v2::UnitMerged::NAME => Act::MergeUnit(read(name, args)?),
            v1::UnitDropped::NAME | v2::UnitDropped::NAME => Act::DropUnit(read(name, args)?),
            v5::WorkAttemptFinished::NAME => Act::FinishTry(read(name, args)?),
            v5::WorkRetryRequested::NAME => Act::Retry(read(name, args)?),
            v5::WorkRemoved::NAME => Act::Remove(read(name, args)?),
            v1::ElaborationProposed::NAME => Act::ProposeElaboration(read(name, args)?),
            v1::ElaborationAnswered::NAME => Act::AnswerElaboration(read(name, args)?),
            v2::BoltPolicySet::NAME => Act::SetPolicy(read(name, args)?),
            v2::BoltApproved::NAME => Act::Approve(read(name, args)?),
            v4::BoltOwned::NAME | v5::BoltOwnerSet::NAME => Act::OwnBolt(read(name, args)?),
            v5::ProposalPartsSet::NAME => Act::SetParts(read(name, args)?),
            v5::PartAnswered::NAME => Act::AnswerPart(read(name, args)?),
            v5::ProposalPartAnswered::NAME => {
                Act::AnswerPart(read(name, hashed(name, args, &[PROPOSAL, PART])?)?)
            }
            v5::BoltUnowned::NAME | v5::BoltOwnerRemoved::NAME => Act::UnownBolt(read(name, args)?),
            _ => return Err(Unreadable::NoAct(name.to_owned())),
        })
    }
}

/// The field that names a proposal by its hash.
const PROPOSAL: &str = "proposal_hash";
/// The field that names a part by its hash.
const PART: &str = "part_hash";

/// `args` where each field of `hashes` is a text: an event of the form
/// `rollway-act/1` that names no hash is no act, so none is judged as an old
/// store's, which names none.
fn hashed(name: &str, args: Value, hashes: &[&str]) -> Result<Value, Unreadable> {
    match hashes.iter().find(|hash| !args[**hash].is_string()) {
        Some(hash) => Err(Unreadable::Args(
            name.to_owned(),
            format!("missing field `{hash}`"),
        )),
        None => Ok(args),
    }
}

/// Reads the arguments of the event `name` that the rules judge.
fn read<T: DeserializeOwned>(name: &str, args: Value) -> Result<T, Unreadable> {
    serde_json::from_value(args)
        .map_err(|error| Unreadable::Args(name.to_owned(), error.to_string()))
}

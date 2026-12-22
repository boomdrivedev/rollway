//! The acts on a drive's plan, on a waiting proposal or on an intent's
//! next elaboration: the twenty-two events of versions 1, 2, 4 and 5 of
//! Rollway's store, each read with the arguments that the rules judge, the
//! rest ignored. Version 2's unit runs are version 1's acts.

use livestore_schema::Event as _;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::events::{v1, v2, v4, v5};
use crate::plan::{present, NewUnit, OwnerSource, Policy};
use crate::proposal::{Change, Part, ProposedBolt, ProposedUnit};

/// One act on a drive's plan, on a waiting proposal or on an intent's next
/// elaboration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// `v1.ProposalMade`.
    Propose(Propose),
    /// `v1.ProposalChanged`.
    Change(ChangeProposal),
    /// `v1.ProposalAnswered`.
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
    /// `v1.ElaborationProposed`: an intent's next elaboration proposed
    /// (rollway-holds-an-intents-next-elaboration-for-a-members-yes).
    ProposeElaboration(ProposeElaboration),
    /// `v1.ElaborationAnswered`.
    AnswerElaboration(AnswerElaboration),
    /// `v2.BoltPolicySet`: a bolt's promotion policy set.
    SetPolicy(SetPolicy),
    /// `v2.BoltApproved`: one head of a bolt approved.
    Approve(Approve),
    /// `v4.BoltOwned`: a bolt's owner set, a member or none
    /// (work-takes-the-owner-of-the-intent-it-comes-from).
    OwnBolt(OwnBolt),
    /// `v5.ProposalPartsSet`: a waiting proposal's parts set as of its last
    /// change (a-unit-is-in-the-part-of-each-owner-of-its-intents).
    SetParts(SetParts),
    /// `v5.PartAnswered`: one part of a waiting proposal answered
    /// (a-proposal-takes-a-yes-for-each-owners-part;
    /// a-parts-answer-stands-while-its-part-is-as-the-answer-read-it).
    AnswerPart(AnswerPart),
    /// `v5.BoltUnowned`: a bolt left with no owner because its owner left
    /// the Account (a-member-who-leaves-leaves-their-open-work-unowned-on-one-card).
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

/// The arguments of `v1.ProposalChanged` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeProposal {
    pub proposal: String,
    pub number: u64,
    pub change: Change,
}

/// The arguments of `v1.ProposalAnswered` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerProposal {
    pub proposal: String,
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

/// The arguments of `v1.ElaborationProposed` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposeElaboration {
    pub elaboration: String,
    /// The intent, by its version, as Boom cites it.
    pub intent: String,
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

/// The arguments of `v4.BoltOwned` that the rules read. Its branch and its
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

/// The arguments of `v5.PartAnswered` that the rules read: neither its
/// notes, its signature nor its time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerPart {
    pub proposal: String,
    /// The owner of the part that it answers, by their id, or none for the
    /// part of no owner.
    #[serde(deserialize_with = "present")]
    pub owner: Option<String>,
    pub answer: Answer,
    /// The last change that the member read.
    pub changes: u64,
    pub units: Vec<AnsweredUnit>,
}

/// The arguments of `v5.BoltUnowned` that the rules read: not its branch,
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
    pub fn from_event(name: &str, args: serde_json::Value) -> Result<Act, Unreadable> {
        Ok(match name {
            v1::ProposalMade::NAME => Act::Propose(read(name, args)?),
            v1::ProposalChanged::NAME => Act::Change(read(name, args)?),
            v1::ProposalAnswered::NAME => Act::Answer(read(name, args)?),
            v1::UnitAdded::NAME => Act::AddUnit(read(name, args)?),
            v1::BoltMoved::NAME => Act::MoveBolt(read(name, args)?),
            v1::BoltHeld::NAME => Act::HoldBolt(read(name, args)?),
            v1::BoltReleased::NAME => Act::ReleaseBolt(read(name, args)?),
            v1::BoltClosed::NAME => Act::CloseBolt(read(name, args)?),
            v1::UnitStarted::NAME | v2::UnitStarted::NAME => Act::StartUnit(read(name, args)?),
            v1::UnitMerged::NAME | v2::UnitMerged::NAME => Act::MergeUnit(read(name, args)?),
            v1::UnitDropped::NAME | v2::UnitDropped::NAME => Act::DropUnit(read(name, args)?),
            v1::ElaborationProposed::NAME => Act::ProposeElaboration(read(name, args)?),
            v1::ElaborationAnswered::NAME => Act::AnswerElaboration(read(name, args)?),
            v2::BoltPolicySet::NAME => Act::SetPolicy(read(name, args)?),
            v2::BoltApproved::NAME => Act::Approve(read(name, args)?),
            v4::BoltOwned::NAME => Act::OwnBolt(read(name, args)?),
            v5::ProposalPartsSet::NAME => Act::SetParts(read(name, args)?),
            v5::PartAnswered::NAME => Act::AnswerPart(read(name, args)?),
            v5::BoltUnowned::NAME => Act::UnownBolt(read(name, args)?),
            _ => return Err(Unreadable::NoAct(name.to_owned())),
        })
    }
}

/// Reads the arguments of the event `name` that the rules judge.
fn read<T: DeserializeOwned>(name: &str, args: serde_json::Value) -> Result<T, Unreadable> {
    serde_json::from_value(args)
        .map_err(|error| Unreadable::Args(name.to_owned(), error.to_string()))
}

//! The acts on a drive's plan, on a waiting proposal, on the drive's
//! milestones or on an elaboration: thirty-two events of Rollway's store, each read with
//! the arguments that the rules judge, the rest ignored.

use livestore_schema::Event as _;
use serde::de::{DeserializeOwned, IgnoredAny};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::elaborations::Cause;
use crate::events::v1;
use crate::milestones::{MilestoneChange, Offered, Target};
use crate::plan::ClosedBy;
use crate::plan::{present, NewUnit, OwnerSource, Policy, Wait};
use crate::proposal::{Change, Part, ProposedBolt, ProposedUnit};
use crate::reasons::NoWork;
use crate::signed::act_hash;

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
    /// `v1.ProposalWithdrawn`: a waiting proposal that an agent took back.
    Withdraw(Withdraw),
    /// `v1.UnitAdded`: a unit added to an open bolt.
    AddUnit(AddUnit),
    /// `v1.UnitWaitsSet`: a member's change of what a queued unit waits for
    /// (a-unit-can-wait-for-where-another-units-work-runs).
    SetWaits(SetWaits),
    /// `v1.BoltMoved`: a bolt moved in its repository's line.
    MoveBolt(MoveBolt),
    /// `v1.BoltClosed`.
    CloseBolt(OnBolt),
    /// `v1.UnitStarted`.
    StartUnit(OnUnit),
    /// `v1.WorkAttemptStarted`: a try of the plan's work started, before its
    /// launch is asked for
    /// (a-unit-starts-in-the-plan-before-its-launch-is-asked-for).
    StartTry(StartTry),
    /// `v1.UnitMerged`.
    MergeUnit(OnUnit),
    /// `v1.WorkAttemptFinished`: a launch of the plan's work ended
    /// (a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged).
    FinishTry(FinishTry),
    /// `v1.WorkRetryRequested`: work that came back is to be tried again
    /// (a-unit-that-came-back-is-tried-again-or-dropped).
    Retry(Retry),
    /// `v1.WorkRemoved`: a member's removal of work from the plan.
    Remove(Remove),
    /// `v1.ElaborationProposed`: an elaboration proposed
    /// (rollway-holds-an-intents-next-elaboration-for-a-members-yes).
    ProposeElaboration(ProposeElaboration),
    /// `v1.ElaborationAnswered`.
    AnswerElaboration(AnswerElaboration),
    /// `v1.ElaborationStarted`.
    StartElaboration(StartElaboration),
    /// `v1.ElaborationEnded`.
    EndElaboration(EndElaboration),
    /// `v1.ElaborationRenamed`.
    RenameElaboration(RenameElaboration),
    /// `v1.IntentJoined`: an intent that an elaboration covers from now on.
    JoinIntent(IntentOf),
    /// `v1.IntentLeft`: an intent that an elaboration covers no more.
    LeaveIntent(IntentOf),
    /// `v1.ElaborationSignalsRead`: signals of an elaboration that a member
    /// left alone.
    ReadSignals(ReadSignals),
    /// `v1.IntentOwnerSet`: an intent that a member handed on.
    OwnIntent(OwnIntent),
    /// `v1.BoltPolicySet`: a bolt's promotion policy set.
    SetPolicy(SetPolicy),
    /// `v1.BoltApproved`: one head of a bolt approved.
    Approve(Approve),
    /// `v1.BoltOwnerSet`: a bolt's owner set, a member or none
    /// (work-takes-the-owner-of-the-intent-it-comes-from).
    OwnBolt(OwnBolt),
    /// `v1.ProposalPartsSet`: a waiting proposal's parts set as of its last
    /// change (a-unit-is-in-the-part-of-each-owner-of-its-intents).
    SetParts(SetParts),
    /// `v1.ProposalPartAnswered`: one part of a waiting proposal answered
    /// (a-proposal-takes-a-yes-for-each-owners-part;
    /// a-parts-answer-stands-while-its-part-is-as-the-answer-read-it).
    AnswerPart(AnswerPart),
    /// `v1.BoltOwnerRemoved`: a bolt left with no owner because its owner left
    /// the Account
    /// (a-member-who-leaves-leaves-their-open-work-unowned-on-one-card).
    UnownBolt(UnownBolt),
    /// `v1.MilestonesChanged`: a member's changes of the drive's milestones
    /// (a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once).
    ChangeMilestones(ChangeMilestones),
    /// `v1.MilestoneTargetEnded`: a target in words ended
    /// (a-target-in-words-ends-by-the-word-of-the-member-it-names).
    EndTarget(EndTarget),
    /// `v1.MilestoneReached`: each target of a milestone met at one moment.
    ReachMilestone(ReachMilestone),
}

/// The arguments of `v1.ProposalMade` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Propose {
    pub proposal: String,
    pub repositories: Vec<String>,
    /// How many events of the store it was made after.
    pub point: u64,
    pub bolts: Vec<ProposedBolt>,
    pub units: Vec<ProposedUnit>,
    /// Why a claim needs no work in a repository that it covers.
    pub no_work: Vec<NoWork>,
    /// What it offers the drive's milestones.
    pub milestones: Offered,
}

/// The arguments of a proposal's change that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeProposal {
    pub proposal: String,
    /// The proposal as its maker read it, by [`crate::signed::proposal_hash`].
    pub proposal_hash: String,
    pub number: u64,
    pub change: Change,
    /// Whether a member made it, as its signature says; an agent's has none.
    #[serde(
        default,
        rename = "signature",
        deserialize_with = "is_signed",
        skip_serializing
    )]
    pub by_member: bool,
}

/// The arguments of `v1.ProposalWithdrawn` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Withdraw {
    pub proposal: String,
    /// The proposal as the agent read it, by [`crate::signed::proposal_hash`].
    pub proposal_hash: String,
    /// Why, in words.
    pub words: String,
    /// A reason for each claim that the plan then loses, by
    /// [`Standing::claims_without`](crate::Standing::claims_without).
    pub no_work: Vec<NoWork>,
}

/// The arguments of an answer to a whole proposal that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerProposal {
    pub proposal: String,
    /// The proposal as its maker read it, by [`crate::signed::proposal_hash`].
    pub proposal_hash: String,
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
/// each by its version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnsweredUnit {
    pub unit: String,
    pub claims: Vec<String>,
}

/// The arguments of `v1.UnitAdded` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddUnit {
    /// The bolt that the unit names, as the act's maker read it, by
    /// [`Standing::bolt_hash`](crate::Standing::bolt_hash).
    pub bolt_hash: String,
    pub unit: NewUnit,
}

/// The arguments of `v1.UnitWaitsSet` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetWaits {
    pub unit: String,
    /// The unit as the act's maker read it, by
    /// [`Standing::unit_hash`](crate::Standing::unit_hash).
    pub work_hash: String,
    /// What it waits for from here on, whole.
    pub waits: Vec<Wait>,
}

/// The arguments of `v1.BoltMoved` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveBolt {
    pub bolt: String,
    /// The bolt as the act's maker read it, by
    /// [`Standing::bolt_hash`](crate::Standing::bolt_hash).
    pub bolt_hash: String,
    pub to: MoveTo,
    /// Whether a member made it, as its signature says; an agent's has none.
    #[serde(
        default,
        rename = "signature",
        deserialize_with = "is_signed",
        skip_serializing
    )]
    pub by_member: bool,
}

/// Where in its repository's line a moved bolt then stands, by its tag `at`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "at", rename_all = "kebab-case")]
pub enum MoveTo {
    /// At the head of the line.
    First,
    /// After the open bolt `bolt`.
    After { bolt: String },
    /// Where the order of the milestones puts it
    /// (a-bolt-stands-in-the-order-of-the-first-milestone-it-serves).
    Milestones,
}

/// Whether an act that a member or an agent can make has a signature, which
/// only a member's has. [`crate::counted`] checks it.
fn is_signed<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    Option::<IgnoredAny>::deserialize(deserializer).map(|signature| signature.is_some())
}

/// The arguments of `v1.MilestonesChanged` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeMilestones {
    /// The drive's milestones as the act's maker read them, by
    /// [`crate::signed::milestones_hash`].
    pub milestones_hash: String,
    /// The changes, in the order in which they apply.
    pub changes: Vec<MilestoneChange>,
}

/// The arguments of `v1.MilestoneTargetEnded` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndTarget {
    pub milestone: String,
    /// The target in words, by its id.
    pub target: String,
    /// The drive's milestones as the act's maker read them, by
    /// [`crate::signed::milestones_hash`].
    pub milestones_hash: String,
}

/// The arguments of `v1.MilestoneReached` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReachMilestone {
    pub milestone: String,
    /// Its targets, each claim at the version that it was reached with.
    pub targets: Vec<Target>,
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

/// The arguments of `v1.WorkAttemptStarted` that the rules read: not its
/// time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartTry {
    pub work: Work,
    /// The launch that will run it, by its id.
    pub launch: String,
    /// The number of the try, from 1.
    pub attempt: u64,
    /// The branch that it starts from.
    pub branch: String,
}

/// The arguments of `v1.WorkAttemptFinished` that the rules read: neither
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

/// The arguments of `v1.WorkRetryRequested` that the rules read: not when it
/// was asked. Exactly one of `member` and `place` is given.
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
    /// The member who asked, by their id, or none where an agent did.
    #[serde(default)]
    pub member: Option<String>,
    /// The place of the agent that asked, or none where a member did.
    #[serde(default)]
    pub place: Option<String>,
}

/// The arguments of `v1.WorkRemoved` that the rules read: neither its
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
    /// The elaborations that it is based on, by their ids, in the order that
    /// its page shows.
    pub based_on: Vec<String>,
}

/// The arguments of `v1.ElaborationAnswered` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnswerElaboration {
    pub elaboration: String,
    /// The elaboration as its maker read it, by
    /// [`crate::signed::elaboration_hash`].
    pub elaboration_hash: String,
    pub answer: Answer,
    /// What a yes starts, by [`crate::starts::Started::digest`], or none with
    /// any other answer.
    #[serde(deserialize_with = "present")]
    pub starts: Option<String>,
    /// The computer that the member picked, by its id, or none where they
    /// picked none.
    #[serde(deserialize_with = "present")]
    pub host: Option<String>,
    /// The signals whose words go with a yes, each `<key>#<n>`, in the order
    /// that the card shows them. Any other answer takes none.
    pub signals: Vec<String>,
    /// The hash of the signed act, by which a start names a yes. It is no
    /// argument of the event: [`Act::from_event`] makes it.
    #[serde(skip)]
    pub act: String,
}

/// The arguments of `v1.ElaborationStarted` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartElaboration {
    pub elaboration: String,
    /// The act that it rests on.
    pub cause: Cause,
    /// The launch that runs it, by its id.
    pub launch: String,
}

/// The arguments of `v1.ElaborationEnded` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndElaboration {
    pub elaboration: String,
    /// The launch that ran last, or none where none ran.
    #[serde(deserialize_with = "present")]
    pub launch: Option<String>,
    pub closed_by: ClosedBy,
    /// The newest entry of Boom's log when it closed, or 0.
    pub boom_entry: u64,
}

/// The arguments of `v1.ElaborationRenamed` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenameElaboration {
    pub elaboration: String,
    pub subject: String,
}

/// The arguments of `v1.IntentJoined` and of `v1.IntentLeft` that the rules
/// read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntentOf {
    pub elaboration: String,
    /// The intent, by its version.
    pub intent: String,
    /// The member who did it, or none where no member did, as where the
    /// intent was rejected.
    #[serde(deserialize_with = "present")]
    pub by: Option<String>,
}

/// The arguments of `v1.ElaborationSignalsRead` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadSignals {
    pub elaboration: String,
    /// The signals that the member left alone, each `<key>#<n>`.
    pub signals: Vec<String>,
}

/// The arguments of `v1.IntentOwnerSet` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnIntent {
    /// The intent, by its name with no version.
    pub intent: String,
    /// The member who owns it from now on, by their id, or none for nobody.
    #[serde(deserialize_with = "present")]
    pub owner: Option<String>,
}

/// The arguments of `v1.BoltPolicySet` that the rules read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetPolicy {
    pub bolt: String,
    pub policy: Policy,
}

/// The arguments of `v1.BoltApproved` that the rules read: neither its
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

/// The arguments of `v1.ProposalPartsSet` that the rules read: not its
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
    /// The proposal as its maker read it, by [`crate::signed::proposal_hash`].
    pub proposal_hash: String,
    /// The part as its maker read it, by [`crate::signed::part_hash`].
    pub part_hash: String,
    /// The owner of the part that it answers, by their id, or none for the
    /// part of no owner.
    #[serde(deserialize_with = "present")]
    pub owner: Option<String>,
    pub answer: Answer,
    /// The last change that the member read.
    pub changes: u64,
    pub units: Vec<AnsweredUnit>,
    /// How far its maker had read the store.
    pub read_up_to: Read,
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
            v1::ProposalWithdrawn::NAME => Act::Withdraw(read(name, args)?),
            v1::ProposalAnswered::NAME => Act::Answer(read(name, args)?),
            v1::UnitAdded::NAME => Act::AddUnit(read(name, args)?),
            v1::UnitWaitsSet::NAME => Act::SetWaits(read(name, args)?),
            v1::BoltMoved::NAME => Act::MoveBolt(read(name, args)?),
            v1::BoltClosed::NAME => Act::CloseBolt(read(name, args)?),
            v1::UnitStarted::NAME => Act::StartUnit(read(name, args)?),
            v1::WorkAttemptStarted::NAME => Act::StartTry(read(name, args)?),
            v1::UnitMerged::NAME => Act::MergeUnit(read(name, args)?),
            v1::WorkAttemptFinished::NAME => Act::FinishTry(read(name, args)?),
            v1::WorkRetryRequested::NAME => Act::Retry(read(name, args)?),
            v1::WorkRemoved::NAME => Act::Remove(read(name, args)?),
            v1::ElaborationProposed::NAME => Act::ProposeElaboration(read(name, args)?),
            v1::ElaborationAnswered::NAME => {
                // Its hash is of the whole event, and no argument of it.
                let act = act_hash(&args);
                let answer = read::<AnswerElaboration>(name, args)?;
                Act::AnswerElaboration(AnswerElaboration { act, ..answer })
            }
            v1::ElaborationStarted::NAME => Act::StartElaboration(read(name, args)?),
            v1::ElaborationEnded::NAME => Act::EndElaboration(read(name, args)?),
            v1::ElaborationRenamed::NAME => Act::RenameElaboration(read(name, args)?),
            v1::IntentJoined::NAME => Act::JoinIntent(read(name, args)?),
            v1::IntentLeft::NAME => Act::LeaveIntent(read(name, args)?),
            v1::ElaborationSignalsRead::NAME => Act::ReadSignals(read(name, args)?),
            v1::IntentOwnerSet::NAME => Act::OwnIntent(read(name, args)?),
            v1::BoltPolicySet::NAME => Act::SetPolicy(read(name, args)?),
            v1::BoltApproved::NAME => Act::Approve(read(name, args)?),
            v1::BoltOwnerSet::NAME => Act::OwnBolt(read(name, args)?),
            v1::ProposalPartsSet::NAME => Act::SetParts(read(name, args)?),
            v1::ProposalPartAnswered::NAME => Act::AnswerPart(read(name, args)?),
            v1::BoltOwnerRemoved::NAME => Act::UnownBolt(read(name, args)?),
            v1::MilestonesChanged::NAME => Act::ChangeMilestones(read(name, args)?),
            v1::MilestoneTargetEnded::NAME => Act::EndTarget(read(name, args)?),
            v1::MilestoneReached::NAME => Act::ReachMilestone(read(name, args)?),
            _ => return Err(Unreadable::NoAct(name.to_owned())),
        })
    }
}

/// Reads the arguments of the event `name` that the rules judge.
fn read<T: DeserializeOwned>(name: &str, args: Value) -> Result<T, Unreadable> {
    serde_json::from_value(args)
        .map_err(|error| Unreadable::Args(name.to_owned(), error.to_string()))
}

// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///A member's act, signed: an armored SSH signature in the namespace `rollway`, by the member's passkey or security key, over the RFC 8785 JSON, in UTF-8, of the event's arguments without `signature`. Nothing is signed that the event does not hold, and the event holds nothing but the signature that is not signed. The key that the signature carries names the member, by the Account's ledger.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ActSignature(pub ::std::string::String);
impl ::std::ops::Deref for ActSignature {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ActSignature> for ::std::string::String {
    fn from(value: ActSignature) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for ActSignature {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A member's answer: approved, sent back, or dropped.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Answer {
    #[serde(rename = "approved")]
    Approved,
    #[serde(rename = "sent-back")]
    SentBack,
    #[serde(rename = "dropped")]
    Dropped,
}
///A unit that a proposal's yes makes or changes, with the claims it makes hold, each by its version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AnsweredUnit {
    ///The claims the unit makes hold, each by its version.
    pub claims: ::std::vec::Vec<Record>,
    pub unit: Id,
}
///An approver's act, signed: an armored SSH signature in the namespace `rollway`, by the approver's passkey itself in OpenSSH's `webauthn-sk` form or by a security key, each a key that the ledger holds for them, over the RFC 8785 canonical JSON of the event's arguments without `signature`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ApproverSignature(pub ::std::string::String);
impl ::std::ops::Deref for ApproverSignature {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ApproverSignature> for ::std::string::String {
    fn from(value: ApproverSignature) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for ApproverSignature {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The number of an attempt at a unit or a bolt, from 1. A retry is the next attempt.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Attempt(pub i64);
impl ::std::ops::Deref for Attempt {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<Attempt> for i64 {
    fn from(value: Attempt) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for Attempt {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
///A bolt that a proposal touches: its id, its repository, its name, its goal, and whether the proposal makes it new or adds to it open.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Bolt {
    pub bolt: Id,
    ///What the bolt delivers once its units have merged.
    pub goal: Words,
    pub name: Name,
    ///Whether the proposal makes the bolt, or touches an open one.
    pub new: bool,
    pub repository: Repository,
}
///An approver approved one head of a manual bolt, signed with their passkey or security key. The bolt lands at that head alone, and `artifact`, the head, is the hash of what they read. It is a signed act of the form `rollway-act/1`: the approver signs every field of it but `signature`.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BoltApproved")]
pub struct BoltApproved {
    ///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
    pub act: BoltApprovedAct,
    ///The approver who signed it, by their member id.
    pub approver: Member,
    ///The artifact it lets through: the bolt's head commit, by its full id.
    pub artifact: Revision,
    ///When it was approved.
    pub at: Time,
    pub bolt: Id,
    pub drive: Drive,
    ///The form of the signed act, with its version.
    pub format: BoltApprovedFormat,
    pub read_up_to: ReadUpTo,
    pub signature: ApproverSignature,
    ///The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
}
///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum BoltApprovedAct {
    BoltApproved,
}
///The form of the signed act, with its version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum BoltApprovedFormat {
    #[serde(rename = "rollway-act/1")]
    RollwayAct1,
}
///The launch of a bolt created its branch, so the bolt's units can start from it: read from the launch of the bolt's place in flume's store of the drive.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BoltBranchCreated")]
pub struct BoltBranchCreated {
    ///When the branch was created.
    pub at: Time,
    ///The bolt.
    pub bolt: Id,
    ///The bolt's branch.
    pub branch: Branch,
    ///The bolt's launch, which created the branch.
    pub launch: LaunchId,
    ///The number in flume's store of the drive of the place's launch, its `PlaceLaunched`, that this was read from.
    pub seq: Seq,
}
///A bolt closed: its branch landed, with each of its units merged or dropped.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BoltClosed")]
pub struct BoltClosed {
    ///When it closed.
    pub at: Time,
    pub bolt: Id,
    ///The branch its close landed on.
    pub branch: Branch,
    ///The revision its close landed as.
    pub revision: Revision,
}
///The bolt as the plan holds it, by its hash as `work_hash` gives a bolt's, with `dependents` empty: its `bolt`, `repository`, `name` and `goal`, and none of its units. An act on a bolt that changed after its maker read it is refused, since the hash is then another.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct BoltHash(pub ::std::string::String);
impl ::std::ops::Deref for BoltHash {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<BoltHash> for ::std::string::String {
    fn from(value: BoltHash) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for BoltHash {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The cancel of a request to merge a bolt was requested, since a member set the bolt to `manual` or a unit joined it. It has come to pass once the request's status is `canceled`, and the merge can come before it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BoltMergeCancelRequested")]
pub struct BoltMergeCancelRequested {
    ///When the cancel was requested.
    pub at: Time,
    ///The bolt.
    pub bolt: Id,
    ///The bolt's launch.
    pub launch: LaunchId,
    ///The number of the request that it cancels.
    pub request_number: RequestNumber,
}
///The merge of a bolt's branch was requested, at the commit that its writer judged. A request made again under its number is the same request.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BoltMergeRequested")]
pub struct BoltMergeRequested {
    ///When it was requested.
    pub at: Time,
    ///The bolt.
    pub bolt: Id,
    ///The commit of the bolt's branch that the writer judged, by its full id.
    pub head: Revision,
    ///The bolt's launch.
    pub launch: LaunchId,
    pub request_number: RequestNumber,
}
///The status of a request to merge a bolt changed, read from flume's store of the drive, so that Rollway's rules read it from the plan's own store. Its writer copies a status that changes what the rules can do: `canceled`, `merged`, `head-changed`, `rejected` or `failed`. The newest status of a request stands.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BoltMergeStatusChanged")]
pub struct BoltMergeStatusChanged {
    ///When the status changed.
    pub at: Time,
    ///The bolt.
    pub bolt: Id,
    ///The bolt's launch.
    pub launch: LaunchId,
    pub request_number: RequestNumber,
    ///The number in flume's store of the drive of the `v9.MergeStatusChanged` that this was read from.
    pub seq: Seq,
    pub status: MergeStatus,
    ///flume's words for the status, or null.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
}
///A member or an agent moved a bolt in its repository's line. A member's move carries their signature and no place. An agent's carries its place, and its `signature` and `signers_last_act` are null; it names the bolt by its hash, and how far the agent had read, as a member's does. A member's move is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BoltMoved")]
pub struct BoltMoved {
    ///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
    pub act: BoltMovedAct,
    ///When it was moved.
    pub at: Time,
    ///The bolt that moves.
    pub bolt: Id,
    pub bolt_hash: BoltHash,
    pub drive: Drive,
    ///The form of the signed act, with its version.
    pub format: BoltMovedFormat,
    ///The place of the agent that made the move, by its id in flume's store, or null where a member made it.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub place: ::std::option::Option<::std::string::String>,
    pub read_up_to: ReadUpTo,
    ///The member's signature, as `shared.schema.json#/$defs/act_signature` gives it, where a member made the move, or null where an agent made it.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signature: ::std::option::Option<::std::string::String>,
    ///The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first, and for an agent's move.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
    ///Where in its repository's line the bolt now stands, by the tag `at`: `first`, at the head of the line; `after`, after the bolt that it names; or `milestones`, given back to the order that the milestones give it.
    pub to: BoltMovedTo,
}
///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum BoltMovedAct {
    BoltMoved,
}
///The form of the signed act, with its version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum BoltMovedFormat {
    #[serde(rename = "rollway-act/1")]
    RollwayAct1,
}
///Where in its repository's line the bolt now stands, by the tag `at`: `first`, at the head of the line; `after`, after the bolt that it names; or `milestones`, given back to the order that the milestones give it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "at", content = "bolt")]
pub enum BoltMovedTo {
    #[serde(rename = "first")]
    First,
    #[serde(rename = "after")]
    After(Id),
    #[serde(rename = "milestones")]
    Milestones,
}
impl ::std::convert::From<Id> for BoltMovedTo {
    fn from(value: Id) -> Self {
        Self::After(value)
    }
}
///Rollway took a bolt's owner from it because the member who owned it left the Account, by the entry of the account's ledger that removed them. The bolt and its open units have no owner and are everyone's, and each approval the member gave still counts. Rollway writes it in place of a `v1.BoltOwnerSet` naming no owner, and a reader takes it as the bolt's newest owner, none.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BoltOwnerRemoved")]
pub struct BoltOwnerRemoved {
    ///When Rollway took the owner.
    pub at: Time,
    pub bolt: Id,
    ///The bolt's branch, the one Rollway asks flume to run its units from.
    pub branch: Branch,
    ///The entry of the account's ledger that removed the member.
    pub entry: Entry,
    ///The member who owned the bolt and left the Account, by their id.
    pub member: Member,
    ///The bolt's repository.
    pub repository: Repository,
    ///Each open unit of the bolt, which has no owner and is everyone's with it; empty where none is open.
    pub units: ::std::vec::Vec<UnownedUnit>,
}
///Rollway set a bolt's owner, a member or none, when it made the bolt or a plan changed it. The bolt's units take that owner.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BoltOwnerSet")]
pub struct BoltOwnerSet {
    ///When Rollway set it.
    pub at: Time,
    pub bolt: Id,
    ///The bolt's branch, the one Rollway asks flume to run its units from.
    pub branch: Branch,
    pub from: OwnerSource,
    ///The intent whose owner the bolt took, where `from` is `intent`, or null.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub intent: ::std::option::Option<::std::string::String>,
    ///The member who owns the bolt, by their id, or null for none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub owner: ::std::option::Option<::std::string::String>,
    ///The bolt's repository.
    pub repository: Repository,
}
///A member or an agent set a bolt's promotion policy, with no signature. The host that wrote the event gives who set it. A bolt with no such event takes its branch's policy.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BoltPolicySet")]
pub struct BoltPolicySet {
    ///When it was set.
    pub at: Time,
    pub bolt: Id,
    ///Who set it: a member's id, or the id of the place whose agent set it.
    pub by: ::std::string::String,
    pub policy: Policy,
}
///How many entries of Boom's store of the drive a planning run's brief was read after, from 0: the number of the newest entry it read. A repository's point is the greatest of the `v1.RepositoriesPlanned` that name it, and the repository is due when Boom's list of what does not hold there changed at an entry after it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct BoomPoint(pub i64);
impl ::std::ops::Deref for BoomPoint {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<BoomPoint> for i64 {
    fn from(value: BoomPoint) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for BoomPoint {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
///A branch, by its name in git.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Branch(pub ::std::string::String);
impl ::std::ops::Deref for Branch {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Branch> for ::std::string::String {
    fn from(value: Branch) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Branch {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///One member's or agent's act on a waiting proposal: move a unit to a bolt of its repository or out of its bolt, make a new bolt, rename a unit or a bolt, change a unit's kind, points or waits, drop a unit, add new work that joins the proposal, or give anew its reasons that nothing is needed or its places in milestones.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "act")]
pub enum Change {
    #[serde(rename = "move")]
    Move {
        ///The bolt of its repository it moves to, or null to stand in none.
        #[serde(deserialize_with = "::std::option::Option::deserialize")]
        bolt: ::std::option::Option<::std::string::String>,
        unit: Id,
    },
    #[serde(rename = "new-bolt")]
    NewBolt { bolt: Id, goal: Words, name: Name, repository: Repository },
    #[serde(rename = "rename-unit")]
    RenameUnit { name: Name, unit: Id },
    #[serde(rename = "rename-bolt")]
    RenameBolt { bolt: Id, name: Name },
    #[serde(rename = "kind")]
    Kind { kind: Kind, unit: Id },
    #[serde(rename = "points")]
    Points { points: Points, unit: Id },
    #[serde(rename = "waits")]
    Waits {
        unit: Id,
        ///What it waits for from now on, whole: no two equal, and empty where it waits for nothing.
        waits: ::std::vec::Vec<Wait>,
    },
    #[serde(rename = "drop")]
    Drop { unit: Id },
    #[serde(rename = "add")]
    Add {
        ///The new work, whole, which joins the waiting proposal marked as added.
        unit: Unit,
    },
    #[serde(rename = "no-work")]
    NoWork {
        ///The proposal's reasons that a claim needs no work, given anew and whole: a reason that no longer holds is gone.
        no_work: ::std::vec::Vec<NoWork>,
    },
    #[serde(rename = "milestones")]
    Milestones {
        ///The proposal's places in milestones, given anew and whole.
        milestones: Milestones,
    },
}
///A channel of a component, by its name, as timber's store names it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Channel(pub ::std::string::String);
impl ::std::ops::Deref for Channel {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Channel> for ::std::string::String {
    fn from(value: Channel) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Channel {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A component of a repository, by the name that its policy gives it, as timber's store names it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Component(pub ::std::string::String);
impl ::std::ops::Deref for Component {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Component> for ::std::string::String {
    fn from(value: Component) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Component {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The drive whose store holds a signed act, by its id, or `local` where the store is a host's own. So an act of one drive is none in another.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Drive(pub ::std::string::String);
impl ::std::ops::Deref for Drive {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Drive> for ::std::string::String {
    fn from(value: Drive) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Drive {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A member answered an elaboration: approved it, sent it back or dropped it. A yes starts a proposed one, opens a closed one again, or goes on with an open one on another computer, so an elaboration can have more than one. A send back or a drop answers a proposed one alone. An answer to an elaboration that is not as the member read it is refused, since `elaboration_hash` is then another. It is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ElaborationAnswered")]
pub struct ElaborationAnswered {
    ///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
    pub act: ElaborationAnsweredAct,
    pub answer: Answer,
    ///When it was answered.
    pub at: Time,
    pub drive: Drive,
    ///The elaboration that it answers.
    pub elaboration: Id,
    pub elaboration_hash: ElaborationHash,
    ///The form of the signed act, with its version.
    pub format: ElaborationAnsweredFormat,
    ///The computer that the member picked, by its id, or null where they picked none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub host: ::std::option::Option<::std::string::String>,
    ///The member's notes, empty where they wrote none.
    pub notes: Words,
    pub read_up_to: ReadUpTo,
    ///The words that go with this yes, each by its signal as `<key>#<n>`, no two the same, in the order that the card shows them. Empty for a send back, for a drop, and where there are none.
    pub signals: ::std::vec::Vec<::std::string::String>,
    pub signature: ActSignature,
    ///The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
    ///What the yes starts, or null for a send back and a drop, which start nothing: the SHA-256, 64 lowercase hexadecimal characters, of the RFC 8785 canonical JSON, in UTF-8, of the object that holds `subject`, `intents`, `kind` and `repository`, `questions` and `answers` where the card had questions, and `note` where the member wrote one. A yes whose `starts` is null does not count. `subject` is the elaboration's name, as the card shows it. `intents` is a list of each intent that it covers, `<name>@<version>`, in the order of the elaboration's own `intents`, also where there is one. `kind` has its source and its version, such as `boomdrive/research@4`, and `repository` is `<owner>/<name>`. `questions` is the SHA-256, written the same way, of the canonical JSON of the questions' `set`, and `answers` their `answers`, both as version 1 of `formats/questions` gives them. Where the member left every question empty, `answers` is an empty object. `note` is what `notes` holds, left out only where that is empty. For example, `{"intents":["checkout-in-under-a-minute@7c41d0e2a9b3"],"kind":"boomdrive/research@4","repository":"acme/shop","subject":"A faster checkout"}` gives `9a10b92a57dbb8acfd772096099849468ca0840f43c5387836c4b670a4dc4ed6`, `{"answers":{"who":{"options":["second-person"]}},"intents":["refunds-reach-the-buyer@51f7d3e8a2c6","checkout-in-under-a-minute@7c41d0e2a9b3"],"kind":"boomdrive/ruling@7","questions":"3f1c5b0e9a7d42c8b6e4f0a1d2c3958776655443322110ffeeddccbbaa998877","repository":"acme/shop","subject":"Who checks a refund"}` gives `378fd064fc2d684631cbac6928d127a534bda7a5ce5c6f0982f881297c820957`, `{"answers":{},"intents":["refunds-reach-the-buyer@51f7d3e8a2c6"],"kind":"boomdrive/ruling@7","questions":"3f1c5b0e9a7d42c8b6e4f0a1d2c3958776655443322110ffeeddccbbaa998877","repository":"acme/shop","subject":"Who checks a refund"}` gives `4891052835ae76ef3f00f29384ecc90689b0a4ab78c3306309f7c83be1c2f6f4`, and `{"intents":["the-shop-has-one-rule-on-phone-orders@9e02c4b7d1f3"],"kind":"boomdrive/ruling@7","note":"Tell the baker first.","repository":"acme/shop","subject":"Orders by phone"}` gives `b91d480c8cc14de4f790d34af67202a5f332358c4fe25e6f953ddd1aa2ba5090`.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub starts: ::std::option::Option<::std::string::String>,
}
///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ElaborationAnsweredAct {
    ElaborationAnswered,
}
///The form of the signed act, with its version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ElaborationAnsweredFormat {
    #[serde(rename = "rollway-act/1")]
    RollwayAct1,
}
///An elaboration was closed: by a member, by the end of its intents, or by its kind once it proposed and has nothing left to do. No answer closes one, and a new yes or a sent note opens it again. It carries no signature: nothing starts by it and nothing merges, and a member can undo it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ElaborationEnded")]
pub struct ElaborationEnded {
    ///When it was closed.
    pub at: Time,
    ///The newest entry of Boom's log when it closed, or 0 where the log was empty.
    pub boom_entry: i64,
    ///Who closed it, by the tag `by`: a member, the end of its intents, or its kind.
    pub closed_by: ElaborationEndedClosedBy,
    pub elaboration: Id,
    ///The launch that ran last, by its id, or null where none ran.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub launch: ::std::option::Option<::std::string::String>,
}
///Who closed it, by the tag `by`: a member, the end of its intents, or its kind.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "by")]
pub enum ElaborationEndedClosedBy {
    #[serde(rename = "member")]
    Member { member: Member },
    #[serde(rename = "intents")]
    Intents {
        ///How the intent ended whose end closed the elaboration, the last one to end in Boom's log.
        outcome: ElaborationEndedClosedByOutcome,
    },
    #[serde(rename = "kind")]
    Kind { kind: Kind },
}
///How the intent ended whose end closed the elaboration, the last one to end in Boom's log.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ElaborationEndedClosedByOutcome {
    #[serde(rename = "done")]
    Done,
    #[serde(rename = "canceled")]
    Canceled,
    #[serde(rename = "rejected")]
    Rejected,
}
///An elaboration as it stands, by its hash: the SHA-256, in 64 lowercase hexadecimal digits, of the RFC 8785 JSON, in UTF-8, of one object. Its fields are `format`, `rollway-elaboration/1`; `elaboration`, its id; `subject`, its newest name; `intents`, in the order of the elaboration's own event, which nobody sorts, with those that joined at the end and without those that left; `kind`, as that event names it, with no version; `based_on`, in the order of that event; and `last_event`, the number, in this store, of the newest event about the elaboration that Rollway took, `v1.ElaborationSignalsRead` among them: an event that Rollway refused doesn't count. So of two members who press at once one counts, and a yes that was signed before a close opens nothing after it. No repository is in it. For example, `{"based_on":["9d1f3b5c7e902a4c6e8b0d2f4a6c8e1b"],"elaboration":"0c5e7a1b2d3f4a5b6c7d8e9f00112233","format":"rollway-elaboration/1","intents":["refunds-reach-the-buyer@51f7d3e8a2c6","checkout-in-under-a-minute@7c41d0e2a9b3"],"kind":"ruling","last_event":112,"subject":"Who checks a refund"}` gives `961bf8b2c1077f1828364d486b8816e673e6c836db4b2592f6604f29a726e413`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ElaborationHash(pub ::std::string::String);
impl ::std::ops::Deref for ElaborationHash {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ElaborationHash> for ::std::string::String {
    fn from(value: ElaborationHash) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for ElaborationHash {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///An elaboration, with the kind that runs it. Rollway proposed an intent's next one, and holds it for a member's yes. An intent's first one is written at the yes to the intent, by whoever makes the launch and before the launch: it covers that intent alone, and no `v1.ElaborationAnswered` is written for it, since the yes is Boom's.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ElaborationProposed")]
pub struct ElaborationProposed {
    ///When it was proposed.
    pub at: Time,
    ///The elaborations that it is based on, by their ids, in the order that its page shows, and empty where there is none.
    pub based_on: ::std::vec::Vec<Id>,
    ///The elaboration's id. For an intent's first elaboration it is the first 32 hexadecimal digits of the SHA-256 digest of the text `first-elaboration:<drive>:<the intent's name>` in UTF-8, so written twice it is one.
    pub elaboration: Id,
    ///The intents that the elaboration covers, one or more, each as Boom cites it.
    pub intents: ::std::vec::Vec<Record>,
    ///The kind the elaboration runs as.
    pub kind: Kind,
    ///The place of the planning run or the agent that proposed it, or null where none did.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub place: ::std::option::Option<::std::string::String>,
    ///The elaboration in one line, what it is about: the name that each surface shows of it.
    pub subject: ::std::string::String,
}
///A member gave an elaboration another name. It carries no signature: nothing starts by it and nothing merges, and a member can undo it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ElaborationRenamed")]
pub struct ElaborationRenamed {
    ///When it was renamed.
    pub at: Time,
    ///The member who renamed it, by their id.
    pub by: Member,
    pub elaboration: Id,
    ///Its name from now on, in one line, as `subject` of `v1.ElaborationProposed` is.
    pub subject: ::std::string::String,
}
///A member left new words of an elaboration as read. The words stay with the elaboration, count as new no more, and start nothing. It carries no signature: nothing starts by it and nothing merges.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ElaborationSignalsRead")]
pub struct ElaborationSignalsRead {
    ///When they were left.
    pub at: Time,
    ///The member who left them, by their id.
    pub by: Member,
    pub elaboration: Id,
    ///The signals whose words the member left, each as `<key>#<n>`, one or more, no two the same.
    pub signals: ::std::vec::Vec<::std::string::String>,
}
///An elaboration started in flume's place: read from the place's launch in flume's store of the drive. A start ends the one before it. Rollway takes a start only where its cause is what opened the elaboration last, so a computer that comes back late with an older launch starts nothing.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ElaborationStarted")]
pub struct ElaborationStarted {
    ///When it started.
    pub at: Time,
    ///The member's act that the start rests on, by the tag `type`. `yes`: the newest yes for this elaboration, with no end after it and nothing started by it yet. `intent`: the accept of an intent, for the intent's first elaboration, whose id is worked out from the intent's name and which has no start, no end and no yes of its own. `send`: a member sent notes, or sent a proposal back, which opens a closed elaboration again. It counts only where the elaboration's newest event among its yeses, starts and ends is an end, and the entry is above that end's `boom_entry`.
    pub cause: ElaborationStartedCause,
    pub elaboration: Id,
    ///The launch that runs it, whose id is made from the cause.
    pub launch: LaunchId,
    ///flume's place that runs it.
    pub place: PlaceId,
    ///The number in flume's store of the drive of the place's launch, its `PlaceLaunched`, that the start was read from.
    pub seq: Seq,
}
///The member's act that the start rests on, by the tag `type`. `yes`: the newest yes for this elaboration, with no end after it and nothing started by it yet. `intent`: the accept of an intent, for the intent's first elaboration, whose id is worked out from the intent's name and which has no start, no end and no yes of its own. `send`: a member sent notes, or sent a proposal back, which opens a closed elaboration again. It counts only where the elaboration's newest event among its yeses, starts and ends is an end, and the entry is above that end's `boom_entry`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "type")]
pub enum ElaborationStartedCause {
    #[serde(rename = "yes")]
    Yes {
        ///The yes, by the SHA-256 of the signed bytes of its `v1.ElaborationAnswered`, in 64 lowercase hexadecimal digits.
        act: ::std::string::String,
    },
    #[serde(rename = "intent")]
    Intent {
        ///The intent that was accepted, by its version.
        intent: Record,
    },
    #[serde(rename = "send")]
    Send {
        ///The entry of Boom's log in which the member sent it.
        entry: i64,
    },
}
///An entry of the account's ledger, by its leaf's digest as the ledger writes an entry's: `sha256:` and 64 lowercase hexadecimal digits.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Entry(pub ::std::string::String);
impl ::std::ops::Deref for Entry {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Entry> for ::std::string::String {
    fn from(value: Entry) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Entry {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The id Rollway gives a proposal, a bolt, a unit, an elaboration, a milestone or a milestone's target: 32 lowercase hexadecimal digits, made at random by the host that makes the object. An intent's first elaboration alone has one that is worked out, as `v1.ElaborationProposed` says.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Id(pub ::std::string::String);
impl ::std::ops::Deref for Id {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Id> for ::std::string::String {
    fn from(value: Id) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Id {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///An installation of a component, by the name that its policy declares, as timber's store names it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Installation(pub ::std::string::String);
impl ::std::ops::Deref for Installation {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Installation> for ::std::string::String {
    fn from(value: Installation) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Installation {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///An intent joined an elaboration, which covers it from now on. It carries no signature: nothing starts by it and nothing merges, and a member can undo it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.IntentJoined")]
pub struct IntentJoined {
    ///When it joined.
    pub at: Time,
    ///The member who added it, by their id, or null where no member did.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub by: ::std::option::Option<::std::string::String>,
    pub elaboration: Id,
    ///The intent, by its version.
    pub intent: Record,
}
///An intent left an elaboration: a member took it off, or the intent was rejected. An intent that a member leaves out before the yes leaves before that yes. Rollway refuses a member who takes off the last one. Where the last one was rejected, the elaboration ends by `v1.ElaborationEnded` with `intents`. It carries no signature: nothing starts by it and nothing merges, and a member can undo it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.IntentLeft")]
pub struct IntentLeft {
    ///When it left.
    pub at: Time,
    ///The member who took it off, by their id, or null where it left because a member rejected the intent.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub by: ::std::option::Option<::std::string::String>,
    pub elaboration: Id,
    ///The intent, by its name and version, as the elaboration holds it: Rollway refuses one at another version.
    pub intent: Record,
}
///A member handed an intent on to a member or to nobody. An intent with no such event has the owner that its maker gives it, and an owner who left the account counts as nobody, with no event. It carries no signature: nothing starts by it and nothing merges, and a member can undo it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.IntentOwnerSet")]
pub struct IntentOwnerSet {
    ///When it was handed on.
    pub at: Time,
    ///The member who handed it on, by their id.
    pub by: Member,
    ///The intent, by its name with no version, since the owner stays when its words change.
    pub intent: ::std::string::String,
    ///The member who owns the intent from now on, by their id, or null for nobody.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub owner: ::std::option::Option<::std::string::String>,
}
///A kind, by the name the drive gives it and with no version: the launch picks the kind's version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Kind(pub ::std::string::String);
impl ::std::ops::Deref for Kind {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Kind> for ::std::string::String {
    fn from(value: Kind) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Kind {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The id of a launch of the plan or of an elaboration: `lch-` and the first 32 hexadecimal digits of the SHA-256 digest of a text in UTF-8, `unit:<drive>:<unit>:<n>` for a unit, or `bolt:<drive>:<bolt>:<n>` for a bolt. The drive, the unit, the bolt and the elaboration are each by their id, and n is the number of the attempt, in decimal, from 1. So a launch asked for again within one attempt has one id, and a retry has a new one. For an elaboration the text is `elaboration:<drive>:<elaboration>:yes:<sha256>`, or it ends in `intent:<name>@<version>` or `send:<entry>` in place of `yes:<sha256>`, as the start's `cause` has it. So one act gives one launch on every computer.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct LaunchId(pub ::std::string::String);
impl ::std::ops::Deref for LaunchId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<LaunchId> for ::std::string::String {
    fn from(value: LaunchId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for LaunchId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A member, by their id.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Member(pub ::std::string::String);
impl ::std::ops::Deref for Member {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Member> for ::std::string::String {
    fn from(value: Member) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Member {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The status of a request to merge a branch. `queued`: the branch is in the merge queue. `canceled`: the request was canceled before it merged. `merged`: the merge came before the cancel. `blocked`: nothing was queued, since a place on the branch has not ended. `head-changed`: nothing was queued, since the branch stands at another commit than the request names. `rejected`: nothing was queued, for the reason that the event gives. `failed`: the merge conflicted or failed, and its fixes are past their bound.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum MergeStatus {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "canceled")]
    Canceled,
    #[serde(rename = "merged")]
    Merged,
    #[serde(rename = "blocked")]
    Blocked,
    #[serde(rename = "head-changed")]
    HeadChanged,
    #[serde(rename = "rejected")]
    Rejected,
    #[serde(rename = "failed")]
    Failed,
}
///A milestone whole, as a member makes it: its id, its name, one sentence and one target or more. It names no unit and no bolt.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Milestone {
    pub milestone: Id,
    ///The milestone's name, in kebab case.
    pub name: Name,
    ///What the milestone is, in one sentence.
    pub says: ::std::string::String,
    ///Its targets, one or more, no two with one id.
    pub targets: ::std::vec::Vec<Target>,
}
///Each target of a milestone was met at one moment, so it was reached, once and for good. The one that starts the drive's work writes it. Rollway takes it only where the ids of `targets` are exactly those of the targets that the milestone has at that moment, each with the same claim by name and the same channel or installation. The claim's version can be a newer one.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.MilestoneReached")]
pub struct MilestoneReached {
    ///When it was reached.
    pub at: Time,
    ///The milestone.
    pub milestone: Id,
    ///Its targets, whole, each claim at the version that it was reached with.
    pub targets: ::std::vec::Vec<Target>,
}
///The member that a target in words names ended it, by their signed word. Rollway refuses it from anybody else. Nothing else ends such a target, and a target that names a claim is met by what runs, with no event. It is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.MilestoneTargetEnded")]
pub struct MilestoneTargetEnded {
    ///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
    pub act: MilestoneTargetEndedAct,
    ///When it was ended.
    pub at: Time,
    pub drive: Drive,
    ///The form of the signed act, with its version.
    pub format: MilestoneTargetEndedFormat,
    ///The milestone.
    pub milestone: Id,
    pub milestones_hash: MilestonesHash,
    pub read_up_to: ReadUpTo,
    pub signature: ActSignature,
    ///The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
    ///The target in words, by its id.
    pub target: Id,
    ///What the member adds, empty where they add nothing.
    pub words: Words,
}
///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum MilestoneTargetEndedAct {
    MilestoneTargetEnded,
}
///The form of the signed act, with its version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum MilestoneTargetEndedFormat {
    #[serde(rename = "rollway-act/1")]
    RollwayAct1,
}
///The places in milestones that a proposal offers the claims that it plans, and the new milestones that it makes for them. Both lists are empty on a drive with no open milestone.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Milestones {
    ///The milestones that the yes makes, each last in the drive's order, in the order of this list. Its targets are its places.
    pub new: ::std::vec::Vec<MilestonesNewItem>,
    ///The places, by the tag `type`. `channel` and `installation`: the yes gives the milestone a target of the claim, with the channel or the installation where its work must run. It adds none where the milestone has a target with the same claim, by name, and the same channel or installation already. `none`: the claim gets no place, for the reason that `why` gives.
    pub places: ::std::vec::Vec<MilestonesPlacesItem>,
}
///A member changed the drive's milestones by one change or more, with one signature. The changes apply in their order, and all of them or none. An act on milestones that changed after the member read them is refused, since `milestones_hash` is then another. It is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.MilestonesChanged")]
pub struct MilestonesChanged {
    ///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
    pub act: MilestonesChangedAct,
    ///When they were changed.
    pub at: Time,
    ///The changes, one or more, in the order in which they apply, by the tag `act`: `make` a milestone, `describe` one with another name or sentence, `add-target` and `remove-target`, which Rollway refuses on a milestone that was reached, `move` one in the drive's order, or `drop` one.
    pub changes: ::std::vec::Vec<MilestonesChangedChangesItem>,
    pub drive: Drive,
    ///The form of the signed act, with its version.
    pub format: MilestonesChangedFormat,
    pub milestones_hash: MilestonesHash,
    pub read_up_to: ReadUpTo,
    pub signature: ActSignature,
    ///The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
}
///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum MilestonesChangedAct {
    MilestonesChanged,
}
///`MilestonesChangedChangesItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "act")]
pub enum MilestonesChangedChangesItem {
    #[serde(rename = "make")]
    Make {
        ///The milestone that it stands after in the drive's order, or null for the first place.
        #[serde(deserialize_with = "::std::option::Option::deserialize")]
        after: ::std::option::Option<::std::string::String>,
        milestone: Milestone,
    },
    #[serde(rename = "describe")]
    Describe {
        ///The milestone.
        milestone: Id,
        ///Its name from now on, in kebab case.
        name: Name,
        ///What it is from now on, in one sentence.
        says: ::std::string::String,
    },
    #[serde(rename = "add-target")]
    AddTarget {
        ///The milestone.
        milestone: Id,
        target: Target,
    },
    #[serde(rename = "remove-target")]
    RemoveTarget {
        ///The milestone.
        milestone: Id,
        ///The target, by its id.
        target: Id,
    },
    #[serde(rename = "move")]
    Move {
        ///The milestone that it now stands after, or null for the first place.
        #[serde(deserialize_with = "::std::option::Option::deserialize")]
        after: ::std::option::Option<::std::string::String>,
        ///The milestone.
        milestone: Id,
    },
    #[serde(rename = "drop")]
    Drop {
        ///The milestone.
        milestone: Id,
    },
}
///The form of the signed act, with its version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum MilestonesChangedFormat {
    #[serde(rename = "rollway-act/1")]
    RollwayAct1,
}
///The drive's milestones as the maker of an act read them, by one hash: the SHA-256, in 64 lowercase hexadecimal digits, of the RFC 8785 JSON, in UTF-8, of one object. Its fields are `format`, `rollway-milestones/1`, and `milestones`: every milestone that isn't dropped, in the drive's order, each with `milestone`, `name`, `says`, `targets` and `reached`, true or false. The targets stand in the order of their ids, each as the event that set it has it: a claim that moved to a newer version since then changes no hash. A target that a proposal's place gave stands in the form of `$defs/target`: its `id` is the place's `target`, and the place's `milestone` isn't in it. An act on milestones that changed after its maker read them is refused, since the hash is then another.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct MilestonesHash(pub ::std::string::String);
impl ::std::ops::Deref for MilestonesHash {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<MilestonesHash> for ::std::string::String {
    fn from(value: MilestonesHash) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for MilestonesHash {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///`MilestonesNewItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MilestonesNewItem {
    pub milestone: Id,
    ///The milestone's name, in kebab case.
    pub name: Name,
    ///What the milestone is, in one sentence.
    pub says: ::std::string::String,
}
///`MilestonesPlacesItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "type")]
pub enum MilestonesPlacesItem {
    #[serde(rename = "channel")]
    Channel {
        channel: Channel,
        ///A claim that a unit of the proposal names, by its version.
        claim: Record,
        component: Component,
        ///The milestone that the claim gets a place in: an open one, or one of `new`.
        milestone: Id,
        repository: Repository,
        ///The id that the target has once the plan has its yes, so that every computer gives it the same one.
        target: Id,
    },
    #[serde(rename = "installation")]
    Installation {
        ///A claim that a unit of the proposal names, by its version.
        claim: Record,
        component: Component,
        installation: Installation,
        ///The milestone that the claim gets a place in: an open one, or one of `new`.
        milestone: Id,
        repository: Repository,
        ///The id that the target has once the plan has its yes, so that every computer gives it the same one.
        target: Id,
    },
    #[serde(rename = "none")]
    None {
        ///A claim that a unit of the proposal names, by its version.
        claim: Record,
        ///Why the claim gets no place.
        why: ::std::string::String,
    },
}
///A bolt's or a unit's name, in kebab case, as its branch names it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Name(pub ::std::string::String);
impl ::std::ops::Deref for Name {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Name> for ::std::string::String {
    fn from(value: Name) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Name {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///Why a claim needs no work in one repository: the repository, the claim by its version, the reason in words, and what the run looked at there.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct NoWork {
    pub claim: Record,
    pub looked_at: NoWorkLookedAt,
    pub repository: Repository,
    ///The reason, in words.
    pub why: ::std::string::String,
}
///What the run looked at.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct NoWorkLookedAt {
    ///The files of the repository that show it, by their paths in it, or empty where the claim has nothing to do with the repository.
    pub paths: ::std::vec::Vec<::std::string::String>,
    ///The commit of the repository that the run read.
    pub revision: Revision,
}
///Where a bolt's owner came from: `drive`, the member the drive names for new bolts in the bolt's repository; `intent`, the owner of the intent the bolt comes from; `plan`, the member a proposal named or its answerer chose.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum OwnerSource {
    #[serde(rename = "drive")]
    Drive,
    #[serde(rename = "intent")]
    Intent,
    #[serde(rename = "plan")]
    Plan,
}
///One part of a proposal: the work of one owner's intents, which takes its own yes. Each unit is in the part of the owner of the intent it comes from.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Part {
    ///Each bolt it touches. A bolt that holds units of two parts is in each.
    pub bolts: ::std::vec::Vec<Id>,
    ///The intents its work comes from, each by its version; empty for work of no intent.
    pub intents: ::std::vec::Vec<Record>,
    ///The owner of the intents its work comes from, by their id, or null for work of no owner, such as a unit from a signal. The owner names the part, and never who may answer it.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub owner: ::std::option::Option<::std::string::String>,
    ///Each unit it touches.
    pub units: ::std::vec::Vec<Id>,
}
///A part of a proposal as the proposal's last change leaves it, by its hash: the SHA-256, in 64 lowercase hexadecimal digits, of the RFC 8785 JSON, in UTF-8, of one object. Its fields are `format`, `rollway-part/1`; `proposal`, the proposal's id; `owner`, the part's owner, or null; `intents`, in the order of their text; the part's `bolts` and `units`, each whole and in its order as `proposal_hash` has them; `no_work`, the proposal's whole list as `proposal_hash` has it, the same in each part; and `milestones`, whose `places` are those of the claims whose units are in the part, and whose `new` are the new milestones that those places name, each in its order as `proposal_hash` has them. So a changed reason asks each part for its yes again. A field with no value is null, and a list with none is empty: neither is left out. A unit that no part names is in the part of no owner.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct PartHash(pub ::std::string::String);
impl ::std::ops::Deref for PartHash {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<PartHash> for ::std::string::String {
    fn from(value: PartHash) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for PartHash {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A place, by its id in flume's store: the 32 hexadecimal digits of its launch's trace.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct PlaceId(pub ::std::string::String);
impl ::std::ops::Deref for PlaceId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<PlaceId> for ::std::string::String {
    fn from(value: PlaceId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for PlaceId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A unit's estimate in Flume's points, from 0 to 100, whose scale Rollway's rules check.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Points(pub i64);
impl ::std::ops::Deref for Points {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<Points> for i64 {
    fn from(value: Points) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for Points {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
///A bolt's promotion policy: `auto` lands it once its required checks pass, and `manual` also waits for an approval of its head.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Policy {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "manual")]
    Manual,
}
///A member answered a whole proposal, signed by their key: approved it, sent it back or dropped it, having read its changes up to the number it names. A yes names each unit it makes or changes with the claims the unit makes hold, each by its version. An answer to a proposal that changed after the member read it is refused, whichever part the change touched, since `proposal_hash` is then another. It is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ProposalAnswered")]
pub struct ProposalAnswered {
    ///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
    pub act: ProposalAnsweredAct,
    pub answer: Answer,
    ///When it was answered.
    pub at: Time,
    ///The number of the last change the member read, or 0 for none.
    pub changes: i64,
    pub drive: Drive,
    ///The form of the signed act, with its version.
    pub format: ProposalAnsweredFormat,
    ///The member's notes, empty where they wrote none.
    pub notes: Words,
    ///The proposal that it answers.
    pub proposal: Id,
    pub proposal_hash: ProposalHash,
    pub read_up_to: ReadUpTo,
    pub signature: ActSignature,
    ///The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
    ///Each unit the yes makes or changes, with the claims it makes hold; empty for a send back or a drop.
    pub units: ::std::vec::Vec<AnsweredUnit>,
}
///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ProposalAnsweredAct {
    ProposalAnswered,
}
///The form of the signed act, with its version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ProposalAnsweredFormat {
    #[serde(rename = "rollway-act/1")]
    RollwayAct1,
}
///A member or an agent changed a proposal that waits for an answer, by one act. A member's change carries their signature and no place. An agent's carries its place, and its `signature` and `signers_last_act` are null; it names the proposal by its hash, and how far the agent had read, as a member's does. A change of a proposal that changed after its maker read it is refused, since `proposal_hash` is then another. A member's change is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ProposalChanged")]
pub struct ProposalChanged {
    ///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
    pub act: ProposalChangedAct,
    ///When it was made.
    pub at: Time,
    pub change: Change,
    pub drive: Drive,
    ///The form of the signed act, with its version.
    pub format: ProposalChangedFormat,
    ///The change's number, from 1 in the proposal's order.
    pub number: i64,
    ///The place of the agent that made the change, by its id in flume's store, or null where a member made it.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub place: ::std::option::Option<::std::string::String>,
    ///The proposal that it changes.
    pub proposal: Id,
    pub proposal_hash: ProposalHash,
    pub read_up_to: ReadUpTo,
    ///The member's signature, as `shared.schema.json#/$defs/act_signature` gives it, where a member made the change, or null where an agent made it.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signature: ::std::option::Option<::std::string::String>,
    ///The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first, and for an agent's change.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
}
///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ProposalChangedAct {
    ProposalChanged,
}
///The form of the signed act, with its version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ProposalChangedFormat {
    #[serde(rename = "rollway-act/1")]
    RollwayAct1,
}
///A proposal as its last change leaves it, by its hash: the SHA-256, in 64 lowercase hexadecimal digits, of the RFC 8785 JSON, in UTF-8, of one object. Its fields are `format`, `rollway-proposal/1`; `proposal`, the proposal's id; `repositories`, in the order of their text; `changes`, the number of the proposal's last change, or 0; `bolts`, in the order of their ids, each with `bolt`, `repository`, `name`, `goal` and `new`; `units`, in the order of their ids, each with `does`, `id`, `repository`, `bolt`, `name`, `kind`, `words`, `points`, `claims` and `waits`, its claims in the order of their text, and its waits whole, in the order of the bytes of each one's own RFC 8785 JSON; `no_work`, the proposal's reasons that nothing is needed, whole, in the order of `repository` and then `claim`; and `milestones`, with `new` in the order of the event's own list, which nobody sorts, since the yes gives the new milestones that order, and `places` in the order of `claim` and then of the bytes of each one's own RFC 8785 JSON, each whole. A field with no value is null, and a list with none is empty: neither is left out. The order is that of the bytes. The proposal's answers and its parts are not in it, so an answer to one part refuses no answer to another; nor are its reasons, its point and its place, which no event changes.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ProposalHash(pub ::std::string::String);
impl ::std::ops::Deref for ProposalHash {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ProposalHash> for ::std::string::String {
    fn from(value: ProposalHash) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for ProposalHash {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A planning run or an agent proposed a change to the plan: the repositories it covers, why each is due, each bolt it touches, new or open, and each unit it adds, changes, moves or drops, as it leaves them. It gives a reason for each claim that a repository needs no work for, and offers the claims that it plans their places in milestones. A yes approves these too. It waits for a member's answer.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ProposalMade")]
pub struct ProposalMade {
    ///When it was made.
    pub at: Time,
    ///Each bolt it touches.
    pub bolts: ::std::vec::Vec<Bolt>,
    pub milestones: Milestones,
    ///Why a claim needs no work in a repository that it covers, one for each such claim and repository, and empty where there is none. The reasons stand once the proposal has its yes, and not after a drop or a send back.
    pub no_work: ::std::vec::Vec<NoWork>,
    ///The place of the planning run or the agent that made it, or null where none did.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub place: ::std::option::Option<::std::string::String>,
    ///How many events of Rollway's store it was made after.
    pub point: i64,
    pub proposal: Id,
    ///Why each repository is due.
    pub reasons: ::std::vec::Vec<Reason>,
    ///The repositories it covers, one or more.
    pub repositories: ::std::vec::Vec<Repository>,
    ///Each unit it touches.
    pub units: ::std::vec::Vec<ProposedUnit>,
}
///A member answered one part of a proposal, signed by their key: approved it, sent it back or dropped it, having read the proposal's changes up to the number it names. Any member with access answers any part. A yes names each unit of the part it makes or changes with the claims the unit makes hold, and the plan changes once every part has a yes, in one change. A send back returns the proposal to the planner, and each part that the planner leaves as it was keeps its yes. An answer to a proposal that changed after the member read it is refused, whichever part the change touched, since `proposal_hash` is then another. It is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ProposalPartAnswered")]
pub struct ProposalPartAnswered {
    ///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
    pub act: ProposalPartAnsweredAct,
    pub answer: Answer,
    ///When it was answered.
    pub at: Time,
    ///The number of the last change the member read, or 0 for none.
    pub changes: i64,
    pub drive: Drive,
    ///The form of the signed act, with its version.
    pub format: ProposalPartAnsweredFormat,
    ///The member's notes, empty where they wrote none.
    pub notes: Words,
    ///The owner of the part it answers, by their id, or null for the part of no owner. The owner names the part, and never who may answer it.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub owner: ::std::option::Option<::std::string::String>,
    pub part_hash: PartHash,
    ///The proposal whose part it answers.
    pub proposal: Id,
    pub proposal_hash: ProposalHash,
    pub read_up_to: ReadUpTo,
    pub signature: ActSignature,
    ///The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
    ///Each unit of the part that the yes makes or changes, with the claims it makes hold; empty for a send back or a drop.
    pub units: ::std::vec::Vec<AnsweredUnit>,
}
///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ProposalPartAnsweredAct {
    ProposalPartAnswered,
}
///The form of the signed act, with its version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ProposalPartAnsweredFormat {
    #[serde(rename = "rollway-act/1")]
    RollwayAct1,
}
///Rollway set a proposal's parts, one for each owner of the intents its work comes from, as of one of its changes. Each unit is in the part of the owner of the intent it comes from, and a bolt that holds units of two parts is in each. A proposal of one owner's work has one part, and a reader takes a proposal's newest parts.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ProposalPartsSet")]
pub struct ProposalPartsSet {
    ///When Rollway set them.
    pub at: Time,
    ///The number of the proposal's last change that the parts follow, or 0 for the proposal as made.
    pub change: i64,
    ///Each part, one for each owner.
    pub parts: ::std::vec::Vec<Part>,
    pub proposal: Id,
}
///An agent took back a proposal that waits for an answer, with its reason. It isn't signed, as an agent's `v1.ProposalChanged` isn't. Rollway refuses it where the proposal no longer waits or changed after the agent read it, where a part of it has any answer of a member or a member made one of its changes, and where a claim lacks its reason in `no_work`. Of a yes and a withdrawal written at the same moment, the first in the store's order counts, on every computer. After it the proposal is over: it takes no answer, no change and no parts, and its repositories are free for a new one. A plan that is to be made another way isn't withdrawn: the agent changes it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ProposalWithdrawn")]
pub struct ProposalWithdrawn {
    ///When it was taken back.
    pub at: Time,
    ///A reason for each claim, in its repository, that a unit of the proposal ever named, as the proposal was made or in one of its changes, also where that unit was dropped from it since. Left out is a claim that an open unit of the drive's plan names there without this proposal, so it is empty only where nothing is left after that. The reasons stand with no yes. Those that the proposal itself held don't stand, so they are given here once more.
    pub no_work: ::std::vec::Vec<NoWork>,
    ///The place of the agent that took it back, by its id in flume's store, or null where none did.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub place: ::std::option::Option<::std::string::String>,
    ///The proposal that it takes back.
    pub proposal: Id,
    pub proposal_hash: ProposalHash,
    ///Why, in words, which the page shows where the plan stood.
    pub words: ::std::string::String,
}
///A unit that a proposal touches, as the proposal leaves it, and what the proposal does to it: adds it, changes it, moves it, or drops it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProposedUnit {
    ///The bolt of its repository that it is in, or null where it is in none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub bolt: ::std::option::Option<::std::string::String>,
    ///The claims it makes hold, each by its version.
    pub claims: ::std::vec::Vec<Record>,
    ///What the proposal does to the unit.
    pub does: ProposedUnitDoes,
    pub id: Id,
    pub kind: Kind,
    pub name: Name,
    pub points: Points,
    pub repository: Repository,
    ///What it waits for, no two equal, and empty where it waits for nothing.
    pub waits: ::std::vec::Vec<Wait>,
    pub words: Words,
}
///What the proposal does to the unit.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ProposedUnitDoes {
    #[serde(rename = "add")]
    Add,
    #[serde(rename = "change")]
    Change,
    #[serde(rename = "move")]
    Move,
    #[serde(rename = "drop")]
    Drop,
}
///How far the signer had read this store when they signed: the number of the newest event they had read, and the head of the store's hash tree there.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ReadUpTo {
    ///The root of the store's hash tree over the events up to that number: 64 lowercase hexadecimal digits.
    pub head: ::std::string::String,
    ///The number of the newest event of the store that the signer had read, or 0 for an empty log.
    pub number: i64,
}
///Why a proposal is due: a claim stopped holding, a member asked, a signal named the repository, a proposal came back, a unit came back, or a milestone's target has no work, with a link to it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Reason {
    ///What it names: the claim that stopped holding, as a record; the ask, the signal, or the proposal or unit that came back, as its source gives it; the milestone, by its id; or null where it names none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub link: ::std::option::Option<::std::string::String>,
    ///What made the repository due.
    pub why: ReasonWhy,
}
///What made the repository due.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum ReasonWhy {
    #[serde(rename = "not-holding")]
    NotHolding,
    #[serde(rename = "asked")]
    Asked,
    #[serde(rename = "signal")]
    Signal,
    #[serde(rename = "proposal-back")]
    ProposalBack,
    #[serde(rename = "unit-back")]
    UnitBack,
    #[serde(rename = "milestone")]
    Milestone,
}
///A record of Boom's, a claim or an intent, as Boom cites it: its name in kebab case, `@` and its version, 12 lowercase hexadecimal digits. It never holds the record's words, which Boom keeps.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Record(pub ::std::string::String);
impl ::std::ops::Deref for Record {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Record> for ::std::string::String {
    fn from(value: Record) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Record {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A planning run planned these repositories, from a brief read after the entries of Boom's store that `boom_point` counts. The run writes it with its result alone: in one commit with the proposal, the joined changes and the next elaborations that it writes, after them, or by itself where it proposes nothing, and never at its launch or on its failure.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.RepositoriesPlanned")]
pub struct RepositoriesPlanned {
    ///When the run wrote it.
    pub at: Time,
    pub boom_point: BoomPoint,
    ///Why a claim needs no work in a repository, one for each such claim and repository, from a run that made no proposal. Beside a proposal it is empty, since the proposal holds the reasons, so none stands twice. The reasons here stand with no yes.
    pub no_work: ::std::vec::Vec<NoWork>,
    ///The planning run's place, or null where its brief named none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub place: ::std::option::Option<::std::string::String>,
    ///Each repository the run planned, whether it proposed work there or nothing.
    pub repositories: ::std::vec::Vec<Repository>,
}
///A repository, as flume's store names it: `owner/name` on its forge.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Repository(pub ::std::string::String);
impl ::std::ops::Deref for Repository {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Repository> for ::std::string::String {
    fn from(value: Repository) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Repository {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The number of a request to merge a bolt's branch, from 1 for each launch of the bolt. A request made again under its number is the same request.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct RequestNumber(pub i64);
impl ::std::ops::Deref for RequestNumber {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<RequestNumber> for i64 {
    fn from(value: RequestNumber) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for RequestNumber {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
///A commit, by its full id as sluice names it: 40 hexadecimal digits for SHA-1, or 64 for SHA-256.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Revision(pub ::std::string::String);
impl ::std::ops::Deref for Revision {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Revision> for ::std::string::String {
    fn from(value: Revision) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Revision {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The number of an event in flume's store of the drive, from 1: the event that this one was read from.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Seq(pub i64);
impl ::std::ops::Deref for Seq {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<Seq> for i64 {
    fn from(value: Seq) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for Seq {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
///One target of a milestone, by the tag `type`. `channel` and `installation`: a claim, by its version, with the channel or the installation where its work must run, each named by its repository, its component and its own name. `words`: a sentence that no tool can answer, which the member that it names ends by their signed word. That a target is met is worked out at each read, and no event says it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "type")]
pub enum Target {
    #[serde(rename = "channel")]
    Channel {
        channel: Channel,
        ///The accepted claim whose work must run there, by its version.
        claim: Record,
        component: Component,
        ///The target's id.
        id: Id,
        repository: Repository,
    },
    #[serde(rename = "installation")]
    Installation {
        ///The accepted claim whose work must run there, by its version.
        claim: Record,
        component: Component,
        ///The target's id.
        id: Id,
        installation: Installation,
        repository: Repository,
    },
    #[serde(rename = "words")]
    Words {
        ///The member who ends it, by their id.
        by: Member,
        ///The target's id.
        id: Id,
        ///The target, in one sentence.
        words: ::std::string::String,
    },
}
///A moment, in RFC 3339 in UTC.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Time(pub ::std::string::String);
impl ::std::ops::Deref for Time {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Time> for ::std::string::String {
    fn from(value: Time) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Time {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A unit: its id, its repository, its bolt, or null where it is in none, its name, its kind, its words, its points, the claims it makes hold, and what it waits for.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Unit {
    ///The bolt of its repository that it is in, or null where it is in none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub bolt: ::std::option::Option<::std::string::String>,
    ///The claims it makes hold, each by its version.
    pub claims: ::std::vec::Vec<Record>,
    pub id: Id,
    pub kind: Kind,
    pub name: Name,
    pub points: Points,
    pub repository: Repository,
    ///What it waits for, no two equal, and empty where it waits for nothing.
    pub waits: ::std::vec::Vec<Wait>,
    pub words: Words,
}
///A member added a unit to an open bolt. The act holds the unit whole, and names the bolt, `unit.bolt`, as the member read it, by `bolt_hash`. It is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.UnitAdded")]
pub struct UnitAdded {
    ///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
    pub act: UnitAddedAct,
    ///When it was added.
    pub at: Time,
    pub bolt_hash: BoltHash,
    pub drive: Drive,
    ///The form of the signed act, with its version.
    pub format: UnitAddedFormat,
    pub read_up_to: ReadUpTo,
    pub signature: ActSignature,
    ///The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
    ///The unit, whole, whose bolt is open.
    pub unit: Unit,
}
///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum UnitAddedAct {
    UnitAdded,
}
///The form of the signed act, with its version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum UnitAddedFormat {
    #[serde(rename = "rollway-act/1")]
    RollwayAct1,
}
///An amendment to a unit whose work has started, whole: its id, the amendment of the same attempt that it follows, the planning run that made it or none, each claim that caused it with the version that this replaced, the unit's new words, and what to change. A claim's difference is between its two versions, whose words Boom keeps. What approves an amendment is the person's signed accept of each claim's newer version, so it carries no signature of its own.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UnitAmendment {
    ///What to change in the work, in words for the unit's agent.
    pub change: ::std::string::String,
    ///Each claim whose newer version caused the amendment, with the version that the unit rested on: at least one.
    pub claims: ::std::vec::Vec<UnitAmendmentClaimsItem>,
    ///The amendment before it for the same attempt, by its id, or null for the attempt's first. Of two that follow the same one, the first in the store's order goes on.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub follows: ::std::option::Option<::std::string::String>,
    ///The amendment's id: 32 lowercase hexadecimal digits, made at random by the host that makes the amendment, and the same wherever the amendment is held.
    pub id: ::std::string::String,
    ///The place of the planning run that made it, by its id in flume's store: the 32 lowercase hexadecimal digits of its launch's trace. It is null where a person at the computer gave the amendment through flume's own command, and the drive's broker refuses such a one.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub made_by: ::std::option::Option<::std::string::String>,
    ///The unit's new words, whole, in place of the words it had.
    pub words: ::std::string::String,
}
///A claim's newer version and the version that it replaced, directly or through the versions between.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UnitAmendmentClaimsItem {
    ///The claim's newest version in force: its name in kebab case, `@` and its version, 12 lowercase hexadecimal digits.
    pub claim: ::std::string::String,
    ///The version that the unit rests on, by the plan or by the amendments handed over before this one, written as `claim` is.
    pub replaces: ::std::string::String,
}
///A unit merged: sluice landed its change. Read from the place's end in flume's store of the drive.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.UnitMerged")]
pub struct UnitMerged {
    ///When it merged.
    pub at: Time,
    ///The branch sluice landed it on.
    pub branch: Branch,
    ///The revision sluice landed it as.
    pub revision: Revision,
    ///The number in flume's store of the drive of the place's end, its `PlaceEnded` whose outcome is `landed`, that the merge was read from.
    pub seq: Seq,
    pub unit: Id,
}
///A unit started in flume's place, from the branch Rollway named: read from the place's launch in flume's store of the drive.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.UnitStarted")]
pub struct UnitStarted {
    ///When it started.
    pub at: Time,
    ///The branch it starts from.
    pub branch: Branch,
    ///flume's place that runs it.
    pub place: PlaceId,
    ///The number in flume's store of the drive of the place's launch, its `PlaceLaunched`, that the start was read from.
    pub seq: Seq,
    pub unit: Id,
}
///A member set what a queued unit waits for. It names the unit as the member read it, by `work_hash` with `dependents` empty. Rollway refuses it for a unit that a waiting proposal touches, since the yes to that proposal would write the old waits again: the member changes them there. It also refuses a `v1.ProposalMade` that changes or moves a unit whose waits were set after the proposal's `point`, and the planning run reads the plan again. It is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.UnitWaitsSet")]
pub struct UnitWaitsSet {
    ///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
    pub act: UnitWaitsSetAct,
    ///When it was set.
    pub at: Time,
    pub drive: Drive,
    ///The form of the signed act, with its version.
    pub format: UnitWaitsSetFormat,
    pub read_up_to: ReadUpTo,
    pub signature: ActSignature,
    ///The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
    ///The queued unit.
    pub unit: Id,
    ///What it waits for from now on, whole: no two equal, and empty where it waits for nothing.
    pub waits: ::std::vec::Vec<Wait>,
    pub work_hash: WorkHash,
}
///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum UnitWaitsSetAct {
    UnitWaitsSet,
}
///The form of the signed act, with its version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum UnitWaitsSetFormat {
    #[serde(rename = "rollway-act/1")]
    RollwayAct1,
}
///An open unit of a bolt left with no owner: its id and its name.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UnownedUnit {
    pub name: Name,
    pub unit: Id,
}
///What a unit waits for, by the tag `type`. `merged`: the unit has merged; it is one of the same bolt, or one whose work landed. `channel`: a version on the channel holds the unit's landing. `installation`: a version that the installation runs holds it, for as long as `soak_seconds` says. A place where work runs is named by its repository, its component and its own name, since two repositories can share a component's name, and a channel and an installation can share theirs. `repository` is the one whose policy declares the channel or the installation, which can be another than the unit's, since the work reaches it through pins. A plan file can write the place as `on = "api/production"` where only one thing of the drive has that name. Rollway refuses what no form can: a circle of waits, a channel or an installation for a unit of the same bolt, and a place that the work can't reach.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "type")]
pub enum Wait {
    #[serde(rename = "merged")]
    Merged { unit: Id },
    #[serde(rename = "channel")]
    Channel { channel: Channel, component: Component, repository: Repository, unit: Id },
    #[serde(rename = "installation")]
    Installation {
        component: Component,
        installation: Installation,
        repository: Repository,
        ///How long the installation must have run that work, in seconds: a whole number from 1, or null for no such time. A plan file writes it as `soak_time = "1d"`.
        #[serde(deserialize_with = "::std::option::Option::deserialize")]
        soak_seconds: ::std::option::Option<i64>,
        unit: Id,
    },
}
///Words a person or an agent wrote: a unit's words, a bolt's goal, or an answer's notes.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Words(pub ::std::string::String);
impl ::std::ops::Deref for Words {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Words> for ::std::string::String {
    fn from(value: Words) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Words {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A piece of work of the plan: a unit or a bolt, by its type and the id Rollway gives it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Work {
    pub id: ::std::string::String,
    #[serde(rename = "type")]
    pub type_: WorkType,
}
///An amendment of a unit whose work has started: newer versions of one claim or more caused it, and it gives the unit's agent the unit's new words and what to change, while the unit's work goes on in its bolt. It names the attempt by its launch, and no place, so it finds the work also before a host has it. Work that has not started takes the newer version with no such event. A split or a cancel of a unit is a change of the plan, and never this event. An attempt's amendments are in the store's order, and each names the one before it in `follows`. The store takes each one, also one written twice or of work that has ended.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.WorkAttemptAmended")]
pub struct WorkAttemptAmended {
    ///The amendment, whole.
    pub amendment: UnitAmendment,
    ///When it was amended.
    pub at: Time,
    ///The computer that writes this event, by its id as the cloud names it, `hst-` and 32 hexadecimal digits in lower case, and never by its name, which two computers can share and anybody can change. It is null on a drive with no account, where a computer has no such id. The cloud's store takes the event only from the computer that it names, and refuses null. The store does not check the amendment's `made_by`, so a reader compares this computer with the one that ran that planning run.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub host: ::std::option::Option<::std::string::String>,
    ///The launch that runs it, which the attempt's `WorkAttemptStarted` names.
    pub launch: LaunchId,
    ///The unit.
    pub unit: Id,
}
///A launch of the plan ended. `landed` and `done` leave the work merged: it landed, or the branch already held its change. `dropped`, `refused` and `canceled` bring the work back, and it then waits for a retry or a removal. Each field that an end has not is null.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.WorkAttemptFinished")]
pub struct WorkAttemptFinished {
    ///When it ended.
    pub at: Time,
    ///The branch that the merge put the work on, or null for an end that landed nothing.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub branch: ::std::option::Option<::std::string::String>,
    ///The head of the branch that flume kept, by its full id, or null where flume kept none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub head: ::std::option::Option<::std::string::String>,
    ///The launch that ended.
    pub launch: LaunchId,
    ///How it ended: flume's `landed`, `done`, `dropped` or `refused`, or `canceled`, an offer that a member canceled before a machine took it.
    pub outcome: WorkAttemptFinishedOutcome,
    ///The commit that the merge put it at, by its full id, or null for an end that landed nothing.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub revision: ::std::option::Option<::std::string::String>,
    ///The number in flume's store of the drive of the end that this was read from. It is null for the two ends that flume's store holds no event of: a launch that `flume launch` refused, and an offer that a member canceled. The writer then gives the words itself.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub seq: ::std::option::Option<i64>,
    ///flume's words for the end, or the writer's own where flume's store holds no event of it, or null.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
    ///What ended.
    pub work: Work,
}
///How it ended: flume's `landed`, `done`, `dropped` or `refused`, or `canceled`, an offer that a member canceled before a machine took it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum WorkAttemptFinishedOutcome {
    #[serde(rename = "landed")]
    Landed,
    #[serde(rename = "done")]
    Done,
    #[serde(rename = "dropped")]
    Dropped,
    #[serde(rename = "refused")]
    Refused,
    #[serde(rename = "canceled")]
    Canceled,
}
///A unit or a bolt of the plan started: the launch that will run it, by the id made for it, the number of the attempt, and the branch it starts from. It is written before the launch is asked for, so it names no place. A reader finds the work's launch, its place and its end by the launch's id alone.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.WorkAttemptStarted")]
pub struct WorkAttemptStarted {
    ///When it started.
    pub at: Time,
    pub attempt: Attempt,
    ///The branch it starts from: a bolt's base, the bolt's branch for a unit in one, or the base of a unit in no bolt.
    pub branch: Branch,
    ///The launch that will run it.
    pub launch: LaunchId,
    ///What starts.
    pub work: Work,
}
///A unit or a bolt as the plan holds it, with each unit that goes with it, by one hash: the SHA-256, in 64 lowercase hexadecimal digits, of the RFC 8785 JSON, in UTF-8, of one object. Its fields are `format`, `rollway-work/1`; `type`, `unit` or `bolt`; `work`, for a unit its `id`, `repository`, `bolt`, `name`, `kind`, `words`, `points`, `claims` and `waits`, its claims in the order of their text, and its waits whole, in the order of the bytes of each one's own RFC 8785 JSON, and for a bolt its `bolt`, `repository`, `name` and `goal`; and `dependents`, each unit that the event's `dependents` names, whole as a unit of `work` is, in the order of their ids. A field with no value is null, and a list with none is empty: neither is left out. Where the work stands, its owner, its landing policy and its place in line are not in it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct WorkHash(pub ::std::string::String);
impl ::std::ops::Deref for WorkHash {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<WorkHash> for ::std::string::String {
    fn from(value: WorkHash) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for WorkHash {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A member removed a unit or a bolt from the plan, with each unit that goes with it, signed by their key: work that came back, or work that never started. The key that signed it names the member. A removal is refused where the work, or a unit that goes with it, changed after the member read it, since `work_hash` is then another. It is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.WorkRemoved")]
pub struct WorkRemoved {
    ///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
    pub act: WorkRemovedAct,
    ///When it was signed.
    pub at: Time,
    ///Each unit that goes with the work, by its id, and empty where none does. For a unit: each queued unit that waits for it, one that waits through another among them too. For a bolt: each of its units that is queued, each that came back, and each queued unit of any other bolt that waits for one of its units, one that waits through another among them too.
    pub dependents: ::std::vec::Vec<Id>,
    pub drive: Drive,
    ///The form of the signed act, with its version.
    pub format: WorkRemovedFormat,
    ///The launch whose end the removal answers, or null for work that never started.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub launch: ::std::option::Option<::std::string::String>,
    pub read_up_to: ReadUpTo,
    pub signature: ActSignature,
    ///The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
    ///What is removed.
    pub work: Work,
    pub work_hash: WorkHash,
}
///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum WorkRemovedAct {
    WorkRemoved,
}
///The form of the signed act, with its version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum WorkRemovedFormat {
    #[serde(rename = "rollway-act/1")]
    RollwayAct1,
}
///A member or an agent asked for work to be tried again. It answers one of two things: a launch that ended with nothing merged, and then `request_number` is null; or a bolt's request to merge that has the status `failed` or `rejected`, whose launch has not ended, and then `request_number` is that request's number. A request that comes twice, or late, names an end or a failure that has its answer, and does nothing. Exactly one of `member` and `place` is given, and the other is null. It carries no signature.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.WorkRetryRequested")]
pub struct WorkRetryRequested {
    ///When it was asked.
    pub at: Time,
    ///The launch that it answers: the one that ended, or the bolt's that has not.
    pub launch: LaunchId,
    ///The member who asked, by their id, or null where an agent asked.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub member: ::std::option::Option<::std::string::String>,
    ///The place of the agent that asked, by its id in flume's store, or null where a member asked.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub place: ::std::option::Option<::std::string::String>,
    ///The number of the bolt's request to merge that failed or was rejected, or null where it answers a launch that ended.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub request_number: ::std::option::Option<i64>,
    ///Words that go into the brief of the next attempt, or null.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub words: ::std::option::Option<::std::string::String>,
    ///What is to be tried again.
    pub work: Work,
}
///`WorkType`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum WorkType {
    #[serde(rename = "unit")]
    Unit,
    #[serde(rename = "bolt")]
    Bolt,
}
impl ::livestore_schema::SchemaType for ActSignature {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Answer {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["approved", "sent-back", "dropped"])
    }
}
impl ::livestore_schema::SchemaType for AnsweredUnit {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "claims",
                <::std::vec::Vec<Record> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("unit", <Id as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for ApproverSignature {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Attempt {
    fn schema() -> ::livestore_schema::ValueSchema {
        <i64 as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Bolt {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("bolt", <Id as ::livestore_schema::SchemaType>::schema()),
            ("goal", <Words as ::livestore_schema::SchemaType>::schema()),
            ("name", <Name as ::livestore_schema::SchemaType>::schema()),
            ("new", <bool as ::livestore_schema::SchemaType>::schema()),
            ("repository", <Repository as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for BoltApprovedAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["BoltApproved"])
    }
}
impl ::livestore_schema::SchemaType for BoltApprovedFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["rollway-act/1"])
    }
}
impl ::livestore_schema::SchemaType for BoltHash {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for BoltMovedAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["BoltMoved"])
    }
}
impl ::livestore_schema::SchemaType for BoltMovedFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["rollway-act/1"])
    }
}
impl ::livestore_schema::SchemaType for BoltMovedTo {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("at", ::livestore_schema::value_schema::literal("first")),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("at", ::livestore_schema::value_schema::literal("after")),
                ("bolt", <Id as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("at", ::livestore_schema::value_schema::literal("milestones")),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for BoomPoint {
    fn schema() -> ::livestore_schema::ValueSchema {
        <i64 as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Branch {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Change {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("move")),
                (
                    "bolt",
                    <::std::option::Option<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("unit", <Id as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("new-bolt")),
                ("bolt", <Id as ::livestore_schema::SchemaType>::schema()),
                ("goal", <Words as ::livestore_schema::SchemaType>::schema()),
                ("name", <Name as ::livestore_schema::SchemaType>::schema()),
                ("repository", <Repository as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("rename-unit")),
                ("name", <Name as ::livestore_schema::SchemaType>::schema()),
                ("unit", <Id as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("rename-bolt")),
                ("bolt", <Id as ::livestore_schema::SchemaType>::schema()),
                ("name", <Name as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("kind")),
                ("kind", <Kind as ::livestore_schema::SchemaType>::schema()),
                ("unit", <Id as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("points")),
                ("points", <Points as ::livestore_schema::SchemaType>::schema()),
                ("unit", <Id as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("waits")),
                ("unit", <Id as ::livestore_schema::SchemaType>::schema()),
                (
                    "waits",
                    <::std::vec::Vec<Wait> as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("drop")),
                ("unit", <Id as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("add")),
                ("unit", <Unit as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("no-work")),
                (
                    "no_work",
                    <::std::vec::Vec<NoWork> as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("milestones")),
                ("milestones", <Milestones as ::livestore_schema::SchemaType>::schema()),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for Channel {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Component {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Drive {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ElaborationAnsweredAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["ElaborationAnswered"])
    }
}
impl ::livestore_schema::SchemaType for ElaborationAnsweredFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["rollway-act/1"])
    }
}
impl ::livestore_schema::SchemaType for ElaborationEndedClosedBy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("by", ::livestore_schema::value_schema::literal("member")),
                ("member", <Member as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("by", ::livestore_schema::value_schema::literal("intents")),
                (
                    "outcome",
                    <ElaborationEndedClosedByOutcome as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("by", ::livestore_schema::value_schema::literal("kind")),
                ("kind", <Kind as ::livestore_schema::SchemaType>::schema()),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for ElaborationEndedClosedByOutcome {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["done", "canceled", "rejected"])
    }
}
impl ::livestore_schema::SchemaType for ElaborationHash {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ElaborationStartedCause {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("type", ::livestore_schema::value_schema::literal("yes")),
                (
                    "act",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("type", ::livestore_schema::value_schema::literal("intent")),
                ("intent", <Record as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("type", ::livestore_schema::value_schema::literal("send")),
                ("entry", <i64 as ::livestore_schema::SchemaType>::schema()),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for Entry {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Id {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Installation {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Kind {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for LaunchId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Member {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for MergeStatus {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "queued",
            "canceled",
            "merged",
            "blocked",
            "head-changed",
            "rejected",
            "failed",
        ])
    }
}
impl ::livestore_schema::SchemaType for Milestone {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("milestone", <Id as ::livestore_schema::SchemaType>::schema()),
            ("name", <Name as ::livestore_schema::SchemaType>::schema()),
            (
                "says",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "targets",
                <::std::vec::Vec<Target> as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for MilestoneTargetEndedAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["MilestoneTargetEnded"])
    }
}
impl ::livestore_schema::SchemaType for MilestoneTargetEndedFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["rollway-act/1"])
    }
}
impl ::livestore_schema::SchemaType for Milestones {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "new",
                <::std::vec::Vec<
                    MilestonesNewItem,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "places",
                <::std::vec::Vec<
                    MilestonesPlacesItem,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for MilestonesChangedAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["MilestonesChanged"])
    }
}
impl ::livestore_schema::SchemaType for MilestonesChangedChangesItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("make")),
                (
                    "after",
                    <::std::option::Option<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("milestone", <Milestone as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("describe")),
                ("milestone", <Id as ::livestore_schema::SchemaType>::schema()),
                ("name", <Name as ::livestore_schema::SchemaType>::schema()),
                (
                    "says",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("add-target")),
                ("milestone", <Id as ::livestore_schema::SchemaType>::schema()),
                ("target", <Target as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("remove-target")),
                ("milestone", <Id as ::livestore_schema::SchemaType>::schema()),
                ("target", <Id as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("move")),
                (
                    "after",
                    <::std::option::Option<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("milestone", <Id as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("act", ::livestore_schema::value_schema::literal("drop")),
                ("milestone", <Id as ::livestore_schema::SchemaType>::schema()),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for MilestonesChangedFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["rollway-act/1"])
    }
}
impl ::livestore_schema::SchemaType for MilestonesHash {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for MilestonesNewItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("milestone", <Id as ::livestore_schema::SchemaType>::schema()),
            ("name", <Name as ::livestore_schema::SchemaType>::schema()),
            ("says", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for MilestonesPlacesItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("type", ::livestore_schema::value_schema::literal("channel")),
                ("channel", <Channel as ::livestore_schema::SchemaType>::schema()),
                ("claim", <Record as ::livestore_schema::SchemaType>::schema()),
                ("component", <Component as ::livestore_schema::SchemaType>::schema()),
                ("milestone", <Id as ::livestore_schema::SchemaType>::schema()),
                ("repository", <Repository as ::livestore_schema::SchemaType>::schema()),
                ("target", <Id as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("type", ::livestore_schema::value_schema::literal("installation")),
                ("claim", <Record as ::livestore_schema::SchemaType>::schema()),
                ("component", <Component as ::livestore_schema::SchemaType>::schema()),
                (
                    "installation",
                    <Installation as ::livestore_schema::SchemaType>::schema(),
                ),
                ("milestone", <Id as ::livestore_schema::SchemaType>::schema()),
                ("repository", <Repository as ::livestore_schema::SchemaType>::schema()),
                ("target", <Id as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("type", ::livestore_schema::value_schema::literal("none")),
                ("claim", <Record as ::livestore_schema::SchemaType>::schema()),
                (
                    "why",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for Name {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for NoWork {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("claim", <Record as ::livestore_schema::SchemaType>::schema()),
            ("looked_at", <NoWorkLookedAt as ::livestore_schema::SchemaType>::schema()),
            ("repository", <Repository as ::livestore_schema::SchemaType>::schema()),
            ("why", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for NoWorkLookedAt {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "paths",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("revision", <Revision as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for OwnerSource {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["drive", "intent", "plan"])
    }
}
impl ::livestore_schema::SchemaType for Part {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("bolts", <::std::vec::Vec<Id> as ::livestore_schema::SchemaType>::schema()),
            (
                "intents",
                <::std::vec::Vec<Record> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "owner",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("units", <::std::vec::Vec<Id> as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for PartHash {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for PlaceId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Points {
    fn schema() -> ::livestore_schema::ValueSchema {
        <i64 as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Policy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["auto", "manual"])
    }
}
impl ::livestore_schema::SchemaType for ProposalAnsweredAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["ProposalAnswered"])
    }
}
impl ::livestore_schema::SchemaType for ProposalAnsweredFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["rollway-act/1"])
    }
}
impl ::livestore_schema::SchemaType for ProposalChangedAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["ProposalChanged"])
    }
}
impl ::livestore_schema::SchemaType for ProposalChangedFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["rollway-act/1"])
    }
}
impl ::livestore_schema::SchemaType for ProposalHash {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ProposalPartAnsweredAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["ProposalPartAnswered"])
    }
}
impl ::livestore_schema::SchemaType for ProposalPartAnsweredFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["rollway-act/1"])
    }
}
impl ::livestore_schema::SchemaType for ProposedUnit {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "bolt",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "claims",
                <::std::vec::Vec<Record> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("does", <ProposedUnitDoes as ::livestore_schema::SchemaType>::schema()),
            ("id", <Id as ::livestore_schema::SchemaType>::schema()),
            ("kind", <Kind as ::livestore_schema::SchemaType>::schema()),
            ("name", <Name as ::livestore_schema::SchemaType>::schema()),
            ("points", <Points as ::livestore_schema::SchemaType>::schema()),
            ("repository", <Repository as ::livestore_schema::SchemaType>::schema()),
            (
                "waits",
                <::std::vec::Vec<Wait> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("words", <Words as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for ProposedUnitDoes {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["add", "change", "move", "drop"])
    }
}
impl ::livestore_schema::SchemaType for ReadUpTo {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "head",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("number", <i64 as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Reason {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "link",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("why", <ReasonWhy as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for ReasonWhy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "not-holding",
            "asked",
            "signal",
            "proposal-back",
            "unit-back",
            "milestone",
        ])
    }
}
impl ::livestore_schema::SchemaType for Record {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Repository {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for RequestNumber {
    fn schema() -> ::livestore_schema::ValueSchema {
        <i64 as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Revision {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Seq {
    fn schema() -> ::livestore_schema::ValueSchema {
        <i64 as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Target {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("type", ::livestore_schema::value_schema::literal("channel")),
                ("channel", <Channel as ::livestore_schema::SchemaType>::schema()),
                ("claim", <Record as ::livestore_schema::SchemaType>::schema()),
                ("component", <Component as ::livestore_schema::SchemaType>::schema()),
                ("id", <Id as ::livestore_schema::SchemaType>::schema()),
                ("repository", <Repository as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("type", ::livestore_schema::value_schema::literal("installation")),
                ("claim", <Record as ::livestore_schema::SchemaType>::schema()),
                ("component", <Component as ::livestore_schema::SchemaType>::schema()),
                ("id", <Id as ::livestore_schema::SchemaType>::schema()),
                (
                    "installation",
                    <Installation as ::livestore_schema::SchemaType>::schema(),
                ),
                ("repository", <Repository as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("type", ::livestore_schema::value_schema::literal("words")),
                ("by", <Member as ::livestore_schema::SchemaType>::schema()),
                ("id", <Id as ::livestore_schema::SchemaType>::schema()),
                (
                    "words",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for Time {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Unit {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "bolt",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "claims",
                <::std::vec::Vec<Record> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("id", <Id as ::livestore_schema::SchemaType>::schema()),
            ("kind", <Kind as ::livestore_schema::SchemaType>::schema()),
            ("name", <Name as ::livestore_schema::SchemaType>::schema()),
            ("points", <Points as ::livestore_schema::SchemaType>::schema()),
            ("repository", <Repository as ::livestore_schema::SchemaType>::schema()),
            (
                "waits",
                <::std::vec::Vec<Wait> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("words", <Words as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for UnitAddedAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["UnitAdded"])
    }
}
impl ::livestore_schema::SchemaType for UnitAddedFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["rollway-act/1"])
    }
}
impl ::livestore_schema::SchemaType for UnitAmendment {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "change",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "claims",
                <::std::vec::Vec<
                    UnitAmendmentClaimsItem,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "follows",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("id", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
            (
                "made_by",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "words",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for UnitAmendmentClaimsItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "claim",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "replaces",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for UnitWaitsSetAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["UnitWaitsSet"])
    }
}
impl ::livestore_schema::SchemaType for UnitWaitsSetFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["rollway-act/1"])
    }
}
impl ::livestore_schema::SchemaType for UnownedUnit {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("name", <Name as ::livestore_schema::SchemaType>::schema()),
            ("unit", <Id as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Wait {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("type", ::livestore_schema::value_schema::literal("merged")),
                ("unit", <Id as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("type", ::livestore_schema::value_schema::literal("channel")),
                ("channel", <Channel as ::livestore_schema::SchemaType>::schema()),
                ("component", <Component as ::livestore_schema::SchemaType>::schema()),
                ("repository", <Repository as ::livestore_schema::SchemaType>::schema()),
                ("unit", <Id as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("type", ::livestore_schema::value_schema::literal("installation")),
                ("component", <Component as ::livestore_schema::SchemaType>::schema()),
                (
                    "installation",
                    <Installation as ::livestore_schema::SchemaType>::schema(),
                ),
                ("repository", <Repository as ::livestore_schema::SchemaType>::schema()),
                (
                    "soak_seconds",
                    <::std::option::Option<
                        i64,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("unit", <Id as ::livestore_schema::SchemaType>::schema()),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for Words {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Work {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("id", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
            ("type", <WorkType as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for WorkAttemptFinishedOutcome {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "landed",
            "done",
            "dropped",
            "refused",
            "canceled",
        ])
    }
}
impl ::livestore_schema::SchemaType for WorkHash {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for WorkRemovedAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["WorkRemoved"])
    }
}
impl ::livestore_schema::SchemaType for WorkRemovedFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["rollway-act/1"])
    }
}
impl ::livestore_schema::SchemaType for WorkType {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["unit", "bolt"])
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 1,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What Rollway's events share: the id Rollway gives each of its objects, a repository, flume's place, a record of Boom's, a kind, a name, words, points, a revision, a branch, a time, a member, an answer, an approver's signature and that of an act that a member signs whole, why a proposal is due, a bolt and a unit as a proposal names them, a unit as the yes makes it, what a unit waits for, a component, a channel and an installation, why a claim needs no work, a milestone, its target and the places in milestones that a proposal offers, a change to a waiting proposal, one part of a proposal, the number of an event of flume's store, a bolt's promotion policy and where its owner came from, how far a planning run read Boom's store, an entry of the account's ledger, an open unit of a bolt left with no owner, a launch of the plan, a unit or a bolt, an attempt, an amendment of work that has started, a request to merge with its number and how it stands, a drive, how far a signer had read, and the hash of a proposal, of a part, of work, of a bolt, of an elaboration and of the drive's milestones.\",\n  \"$defs\": {\n    \"id\": {\n      \"description\": \"The id Rollway gives a proposal, a bolt, a unit, an elaboration, a milestone or a milestone's target: 32 lowercase hexadecimal digits, made at random by the host that makes the object. An intent's first elaboration alone has one that is worked out, as `v1.ElaborationProposed` says.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"repository\": {\n      \"description\": \"A repository, as flume's store names it: `owner/name` on its forge.\",\n      \"type\": \"string\",\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\"\n    },\n    \"place_id\": {\n      \"description\": \"A place, by its id in flume's store: the 32 hexadecimal digits of its launch's trace.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"record\": {\n      \"description\": \"A record of Boom's, a claim or an intent, as Boom cites it: its name in kebab case, `@` and its version, 12 lowercase hexadecimal digits. It never holds the record's words, which Boom keeps.\",\n      \"type\": \"string\",\n      \"maxLength\": 300,\n      \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*@[0-9a-f]{12}$\"\n    },\n    \"kind\": {\n      \"description\": \"A kind, by the name the drive gives it and with no version: the launch picks the kind's version.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[^@]+$\"\n    },\n    \"name\": {\n      \"description\": \"A bolt's or a unit's name, in kebab case, as its branch names it.\",\n      \"type\": \"string\",\n      \"maxLength\": 200,\n      \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n    },\n    \"words\": {\n      \"description\": \"Words a person or an agent wrote: a unit's words, a bolt's goal, or an answer's notes.\",\n      \"type\": \"string\",\n      \"maxLength\": 8000\n    },\n    \"points\": {\n      \"description\": \"A unit's estimate in Flume's points, from 0 to 100, whose scale Rollway's rules check.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 100\n    },\n    \"revision\": {\n      \"description\": \"A commit, by its full id as sluice names it: 40 hexadecimal digits for SHA-1, or 64 for SHA-256.\",\n      \"type\": \"string\",\n      \"pattern\": \"^([0-9a-f]{40}|[0-9a-f]{64})$\"\n    },\n    \"branch\": {\n      \"description\": \"A branch, by its name in git.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 255\n    },\n    \"time\": {\n      \"description\": \"A moment, in RFC 3339 in UTC.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"answer\": {\n      \"description\": \"A member's answer: approved, sent back, or dropped.\",\n      \"type\": \"string\",\n      \"enum\": [\"approved\", \"sent-back\", \"dropped\"]\n    },\n    \"reason\": {\n      \"description\": \"Why a proposal is due: a claim stopped holding, a member asked, a signal named the repository, a proposal came back, a unit came back, or a milestone's target has no work, with a link to it.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"why\", \"link\"],\n      \"properties\": {\n        \"why\": {\n          \"description\": \"What made the repository due.\",\n          \"type\": \"string\",\n          \"enum\": [\"not-holding\", \"asked\", \"signal\", \"proposal-back\", \"unit-back\", \"milestone\"]\n        },\n        \"link\": {\n          \"description\": \"What it names: the claim that stopped holding, as a record; the ask, the signal, or the proposal or unit that came back, as its source gives it; the milestone, by its id; or null where it names none.\",\n          \"type\": [\"string\", \"null\"],\n          \"minLength\": 1,\n          \"maxLength\": 2000\n        }\n      }\n    },\n    \"bolt\": {\n      \"description\": \"A bolt that a proposal touches: its id, its repository, its name, its goal, and whether the proposal makes it new or adds to it open.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"bolt\", \"repository\", \"name\", \"goal\", \"new\"],\n      \"properties\": {\n        \"bolt\": { \"$ref\": \"#/$defs/id\" },\n        \"repository\": { \"$ref\": \"#/$defs/repository\" },\n        \"name\": { \"$ref\": \"#/$defs/name\" },\n        \"goal\": {\n          \"description\": \"What the bolt delivers once its units have merged.\",\n          \"$ref\": \"#/$defs/words\"\n        },\n        \"new\": {\n          \"description\": \"Whether the proposal makes the bolt, or touches an open one.\",\n          \"type\": \"boolean\"\n        }\n      }\n    },\n    \"unit\": {\n      \"description\": \"A unit: its id, its repository, its bolt, or null where it is in none, its name, its kind, its words, its points, the claims it makes hold, and what it waits for.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"id\",\n        \"repository\",\n        \"bolt\",\n        \"name\",\n        \"kind\",\n        \"words\",\n        \"points\",\n        \"claims\",\n        \"waits\"\n      ],\n      \"properties\": {\n        \"id\": { \"$ref\": \"#/$defs/id\" },\n        \"repository\": { \"$ref\": \"#/$defs/repository\" },\n        \"bolt\": {\n          \"description\": \"The bolt of its repository that it is in, or null where it is in none.\",\n          \"type\": [\"string\", \"null\"],\n          \"pattern\": \"^[0-9a-f]{32}$\"\n        },\n        \"name\": { \"$ref\": \"#/$defs/name\" },\n        \"kind\": { \"$ref\": \"#/$defs/kind\" },\n        \"words\": { \"$ref\": \"#/$defs/words\" },\n        \"points\": { \"$ref\": \"#/$defs/points\" },\n        \"claims\": {\n          \"description\": \"The claims it makes hold, each by its version.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/record\" }\n        },\n        \"waits\": {\n          \"description\": \"What it waits for, no two equal, and empty where it waits for nothing.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/wait\" }\n        }\n      }\n    },\n    \"proposed_unit\": {\n      \"description\": \"A unit that a proposal touches, as the proposal leaves it, and what the proposal does to it: adds it, changes it, moves it, or drops it.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"does\",\n        \"id\",\n        \"repository\",\n        \"bolt\",\n        \"name\",\n        \"kind\",\n        \"words\",\n        \"points\",\n        \"claims\",\n        \"waits\"\n      ],\n      \"properties\": {\n        \"does\": {\n          \"description\": \"What the proposal does to the unit.\",\n          \"type\": \"string\",\n          \"enum\": [\"add\", \"change\", \"move\", \"drop\"]\n        },\n        \"id\": { \"$ref\": \"#/$defs/id\" },\n        \"repository\": { \"$ref\": \"#/$defs/repository\" },\n        \"bolt\": {\n          \"description\": \"The bolt of its repository that it is in, or null where it is in none.\",\n          \"type\": [\"string\", \"null\"],\n          \"pattern\": \"^[0-9a-f]{32}$\"\n        },\n        \"name\": { \"$ref\": \"#/$defs/name\" },\n        \"kind\": { \"$ref\": \"#/$defs/kind\" },\n        \"words\": { \"$ref\": \"#/$defs/words\" },\n        \"points\": { \"$ref\": \"#/$defs/points\" },\n        \"claims\": {\n          \"description\": \"The claims it makes hold, each by its version.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/record\" }\n        },\n        \"waits\": {\n          \"description\": \"What it waits for, no two equal, and empty where it waits for nothing.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/wait\" }\n        }\n      }\n    },\n    \"component\": {\n      \"description\": \"A component of a repository, by the name that its policy gives it, as timber's store names it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"channel\": {\n      \"description\": \"A channel of a component, by its name, as timber's store names it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"installation\": {\n      \"description\": \"An installation of a component, by the name that its policy declares, as timber's store names it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"wait\": {\n      \"description\": \"What a unit waits for, by the tag `type`. `merged`: the unit has merged; it is one of the same bolt, or one whose work landed. `channel`: a version on the channel holds the unit's landing. `installation`: a version that the installation runs holds it, for as long as `soak_seconds` says. A place where work runs is named by its repository, its component and its own name, since two repositories can share a component's name, and a channel and an installation can share theirs. `repository` is the one whose policy declares the channel or the installation, which can be another than the unit's, since the work reaches it through pins. A plan file can write the place as `on = \\\"api/production\\\"` where only one thing of the drive has that name. Rollway refuses what no form can: a circle of waits, a channel or an installation for a unit of the same bolt, and a place that the work can't reach.\",\n      \"oneOf\": [\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"type\", \"unit\"],\n          \"properties\": {\n            \"type\": { \"const\": \"merged\" },\n            \"unit\": { \"$ref\": \"#/$defs/id\" }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"type\", \"unit\", \"repository\", \"component\", \"channel\"],\n          \"properties\": {\n            \"type\": { \"const\": \"channel\" },\n            \"unit\": { \"$ref\": \"#/$defs/id\" },\n            \"repository\": { \"$ref\": \"#/$defs/repository\" },\n            \"component\": { \"$ref\": \"#/$defs/component\" },\n            \"channel\": { \"$ref\": \"#/$defs/channel\" }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"type\", \"unit\", \"repository\", \"component\", \"installation\", \"soak_seconds\"],\n          \"properties\": {\n            \"type\": { \"const\": \"installation\" },\n            \"unit\": { \"$ref\": \"#/$defs/id\" },\n            \"repository\": { \"$ref\": \"#/$defs/repository\" },\n            \"component\": { \"$ref\": \"#/$defs/component\" },\n            \"installation\": { \"$ref\": \"#/$defs/installation\" },\n            \"soak_seconds\": {\n              \"description\": \"How long the installation must have run that work, in seconds: a whole number from 1, or null for no such time. A plan file writes it as `soak_time = \\\"1d\\\"`.\",\n              \"type\": [\"integer\", \"null\"],\n              \"minimum\": 1,\n              \"maximum\": 9007199254740991\n            }\n          }\n        }\n      ]\n    },\n    \"no_work\": {\n      \"description\": \"Why a claim needs no work in one repository: the repository, the claim by its version, the reason in words, and what the run looked at there.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"repository\", \"claim\", \"why\", \"looked_at\"],\n      \"properties\": {\n        \"repository\": { \"$ref\": \"#/$defs/repository\" },\n        \"claim\": { \"$ref\": \"#/$defs/record\" },\n        \"why\": {\n          \"description\": \"The reason, in words.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 400\n        },\n        \"looked_at\": {\n          \"description\": \"What the run looked at.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"revision\", \"paths\"],\n          \"properties\": {\n            \"revision\": {\n              \"description\": \"The commit of the repository that the run read.\",\n              \"$ref\": \"#/$defs/revision\"\n            },\n            \"paths\": {\n              \"description\": \"The files of the repository that show it, by their paths in it, or empty where the claim has nothing to do with the repository.\",\n              \"type\": \"array\",\n              \"maxItems\": 20,\n              \"items\": { \"type\": \"string\", \"minLength\": 1, \"maxLength\": 1000 }\n            }\n          }\n        }\n      }\n    },\n    \"target\": {\n      \"description\": \"One target of a milestone, by the tag `type`. `channel` and `installation`: a claim, by its version, with the channel or the installation where its work must run, each named by its repository, its component and its own name. `words`: a sentence that no tool can answer, which the member that it names ends by their signed word. That a target is met is worked out at each read, and no event says it.\",\n      \"oneOf\": [\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"type\", \"id\", \"claim\", \"repository\", \"component\", \"channel\"],\n          \"properties\": {\n            \"type\": { \"const\": \"channel\" },\n            \"id\": { \"description\": \"The target's id.\", \"$ref\": \"#/$defs/id\" },\n            \"claim\": {\n              \"description\": \"The accepted claim whose work must run there, by its version.\",\n              \"$ref\": \"#/$defs/record\"\n            },\n            \"repository\": { \"$ref\": \"#/$defs/repository\" },\n            \"component\": { \"$ref\": \"#/$defs/component\" },\n            \"channel\": { \"$ref\": \"#/$defs/channel\" }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"type\", \"id\", \"claim\", \"repository\", \"component\", \"installation\"],\n          \"properties\": {\n            \"type\": { \"const\": \"installation\" },\n            \"id\": { \"description\": \"The target's id.\", \"$ref\": \"#/$defs/id\" },\n            \"claim\": {\n              \"description\": \"The accepted claim whose work must run there, by its version.\",\n              \"$ref\": \"#/$defs/record\"\n            },\n            \"repository\": { \"$ref\": \"#/$defs/repository\" },\n            \"component\": { \"$ref\": \"#/$defs/component\" },\n            \"installation\": { \"$ref\": \"#/$defs/installation\" }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"type\", \"id\", \"words\", \"by\"],\n          \"properties\": {\n            \"type\": { \"const\": \"words\" },\n            \"id\": { \"description\": \"The target's id.\", \"$ref\": \"#/$defs/id\" },\n            \"words\": {\n              \"description\": \"The target, in one sentence.\",\n              \"type\": \"string\",\n              \"minLength\": 1,\n              \"maxLength\": 400,\n              \"pattern\": \"^[^\\\\r\\\\n]+$\"\n            },\n            \"by\": {\n              \"description\": \"The member who ends it, by their id.\",\n              \"$ref\": \"#/$defs/member\"\n            }\n          }\n        }\n      ]\n    },\n    \"milestone\": {\n      \"description\": \"A milestone whole, as a member makes it: its id, its name, one sentence and one target or more. It names no unit and no bolt.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"milestone\", \"name\", \"says\", \"targets\"],\n      \"properties\": {\n        \"milestone\": { \"$ref\": \"#/$defs/id\" },\n        \"name\": { \"description\": \"The milestone's name, in kebab case.\", \"$ref\": \"#/$defs/name\" },\n        \"says\": {\n          \"description\": \"What the milestone is, in one sentence.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 200,\n          \"pattern\": \"^[^\\\\r\\\\n]+$\"\n        },\n        \"targets\": {\n          \"description\": \"Its targets, one or more, no two with one id.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": { \"$ref\": \"#/$defs/target\" }\n        }\n      }\n    },\n    \"milestones\": {\n      \"description\": \"The places in milestones that a proposal offers the claims that it plans, and the new milestones that it makes for them. Both lists are empty on a drive with no open milestone.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"new\", \"places\"],\n      \"properties\": {\n        \"new\": {\n          \"description\": \"The milestones that the yes makes, each last in the drive's order, in the order of this list. Its targets are its places.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"required\": [\"milestone\", \"name\", \"says\"],\n            \"properties\": {\n              \"milestone\": { \"$ref\": \"#/$defs/id\" },\n              \"name\": {\n                \"description\": \"The milestone's name, in kebab case.\",\n                \"$ref\": \"#/$defs/name\"\n              },\n              \"says\": {\n                \"description\": \"What the milestone is, in one sentence.\",\n                \"type\": \"string\",\n                \"minLength\": 1,\n                \"maxLength\": 200,\n                \"pattern\": \"^[^\\\\r\\\\n]+$\"\n              }\n            }\n          }\n        },\n        \"places\": {\n          \"description\": \"The places, by the tag `type`. `channel` and `installation`: the yes gives the milestone a target of the claim, with the channel or the installation where its work must run. It adds none where the milestone has a target with the same claim, by name, and the same channel or installation already. `none`: the claim gets no place, for the reason that `why` gives.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"oneOf\": [\n              {\n                \"type\": \"object\",\n                \"additionalProperties\": false,\n                \"required\": [\n                  \"type\",\n                  \"claim\",\n                  \"milestone\",\n                  \"target\",\n                  \"repository\",\n                  \"component\",\n                  \"channel\"\n                ],\n                \"properties\": {\n                  \"type\": { \"const\": \"channel\" },\n                  \"claim\": {\n                    \"description\": \"A claim that a unit of the proposal names, by its version.\",\n                    \"$ref\": \"#/$defs/record\"\n                  },\n                  \"milestone\": {\n                    \"description\": \"The milestone that the claim gets a place in: an open one, or one of `new`.\",\n                    \"$ref\": \"#/$defs/id\"\n                  },\n                  \"target\": {\n                    \"description\": \"The id that the target has once the plan has its yes, so that every computer gives it the same one.\",\n                    \"$ref\": \"#/$defs/id\"\n                  },\n                  \"repository\": { \"$ref\": \"#/$defs/repository\" },\n                  \"component\": { \"$ref\": \"#/$defs/component\" },\n                  \"channel\": { \"$ref\": \"#/$defs/channel\" }\n                }\n              },\n              {\n                \"type\": \"object\",\n                \"additionalProperties\": false,\n                \"required\": [\n                  \"type\",\n                  \"claim\",\n                  \"milestone\",\n                  \"target\",\n                  \"repository\",\n                  \"component\",\n                  \"installation\"\n                ],\n                \"properties\": {\n                  \"type\": { \"const\": \"installation\" },\n                  \"claim\": {\n                    \"description\": \"A claim that a unit of the proposal names, by its version.\",\n                    \"$ref\": \"#/$defs/record\"\n                  },\n                  \"milestone\": {\n                    \"description\": \"The milestone that the claim gets a place in: an open one, or one of `new`.\",\n                    \"$ref\": \"#/$defs/id\"\n                  },\n                  \"target\": {\n                    \"description\": \"The id that the target has once the plan has its yes, so that every computer gives it the same one.\",\n                    \"$ref\": \"#/$defs/id\"\n                  },\n                  \"repository\": { \"$ref\": \"#/$defs/repository\" },\n                  \"component\": { \"$ref\": \"#/$defs/component\" },\n                  \"installation\": { \"$ref\": \"#/$defs/installation\" }\n                }\n              },\n              {\n                \"type\": \"object\",\n                \"additionalProperties\": false,\n                \"required\": [\"type\", \"claim\", \"why\"],\n                \"properties\": {\n                  \"type\": { \"const\": \"none\" },\n                  \"claim\": {\n                    \"description\": \"A claim that a unit of the proposal names, by its version.\",\n                    \"$ref\": \"#/$defs/record\"\n                  },\n                  \"why\": {\n                    \"description\": \"Why the claim gets no place.\",\n                    \"type\": \"string\",\n                    \"minLength\": 1,\n                    \"maxLength\": 400\n                  }\n                }\n              }\n            ]\n          }\n        }\n      }\n    },\n    \"milestones_hash\": {\n      \"description\": \"The drive's milestones as the maker of an act read them, by one hash: the SHA-256, in 64 lowercase hexadecimal digits, of the RFC 8785 JSON, in UTF-8, of one object. Its fields are `format`, `rollway-milestones/1`, and `milestones`: every milestone that isn't dropped, in the drive's order, each with `milestone`, `name`, `says`, `targets` and `reached`, true or false. The targets stand in the order of their ids, each as the event that set it has it: a claim that moved to a newer version since then changes no hash. A target that a proposal's place gave stands in the form of `$defs/target`: its `id` is the place's `target`, and the place's `milestone` isn't in it. An act on milestones that changed after its maker read them is refused, since the hash is then another.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"answered_unit\": {\n      \"description\": \"A unit that a proposal's yes makes or changes, with the claims it makes hold, each by its version.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"unit\", \"claims\"],\n      \"properties\": {\n        \"unit\": { \"$ref\": \"#/$defs/id\" },\n        \"claims\": {\n          \"description\": \"The claims the unit makes hold, each by its version.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/record\" }\n        }\n      }\n    },\n    \"change\": {\n      \"description\": \"One member's or agent's act on a waiting proposal: move a unit to a bolt of its repository or out of its bolt, make a new bolt, rename a unit or a bolt, change a unit's kind, points or waits, drop a unit, add new work that joins the proposal, or give anew its reasons that nothing is needed or its places in milestones.\",\n      \"oneOf\": [\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"unit\", \"bolt\"],\n          \"properties\": {\n            \"act\": { \"const\": \"move\" },\n            \"unit\": { \"$ref\": \"#/$defs/id\" },\n            \"bolt\": {\n              \"description\": \"The bolt of its repository it moves to, or null to stand in none.\",\n              \"type\": [\"string\", \"null\"],\n              \"pattern\": \"^[0-9a-f]{32}$\"\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"bolt\", \"repository\", \"name\", \"goal\"],\n          \"properties\": {\n            \"act\": { \"const\": \"new-bolt\" },\n            \"bolt\": { \"$ref\": \"#/$defs/id\" },\n            \"repository\": { \"$ref\": \"#/$defs/repository\" },\n            \"name\": { \"$ref\": \"#/$defs/name\" },\n            \"goal\": { \"$ref\": \"#/$defs/words\" }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"unit\", \"name\"],\n          \"properties\": {\n            \"act\": { \"const\": \"rename-unit\" },\n            \"unit\": { \"$ref\": \"#/$defs/id\" },\n            \"name\": { \"$ref\": \"#/$defs/name\" }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"bolt\", \"name\"],\n          \"properties\": {\n            \"act\": { \"const\": \"rename-bolt\" },\n            \"bolt\": { \"$ref\": \"#/$defs/id\" },\n            \"name\": { \"$ref\": \"#/$defs/name\" }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"unit\", \"kind\"],\n          \"properties\": {\n            \"act\": { \"const\": \"kind\" },\n            \"unit\": { \"$ref\": \"#/$defs/id\" },\n            \"kind\": { \"$ref\": \"#/$defs/kind\" }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"unit\", \"points\"],\n          \"properties\": {\n            \"act\": { \"const\": \"points\" },\n            \"unit\": { \"$ref\": \"#/$defs/id\" },\n            \"points\": { \"$ref\": \"#/$defs/points\" }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"unit\", \"waits\"],\n          \"properties\": {\n            \"act\": { \"const\": \"waits\" },\n            \"unit\": { \"$ref\": \"#/$defs/id\" },\n            \"waits\": {\n              \"description\": \"What it waits for from now on, whole: no two equal, and empty where it waits for nothing.\",\n              \"type\": \"array\",\n              \"items\": { \"$ref\": \"#/$defs/wait\" }\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"unit\"],\n          \"properties\": {\n            \"act\": { \"const\": \"drop\" },\n            \"unit\": { \"$ref\": \"#/$defs/id\" }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"unit\"],\n          \"properties\": {\n            \"act\": { \"const\": \"add\" },\n            \"unit\": {\n              \"description\": \"The new work, whole, which joins the waiting proposal marked as added.\",\n              \"$ref\": \"#/$defs/unit\"\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"no_work\"],\n          \"properties\": {\n            \"act\": { \"const\": \"no-work\" },\n            \"no_work\": {\n              \"description\": \"The proposal's reasons that a claim needs no work, given anew and whole: a reason that no longer holds is gone.\",\n              \"type\": \"array\",\n              \"items\": { \"$ref\": \"#/$defs/no_work\" }\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"milestones\"],\n          \"properties\": {\n            \"act\": { \"const\": \"milestones\" },\n            \"milestones\": {\n              \"description\": \"The proposal's places in milestones, given anew and whole.\",\n              \"$ref\": \"#/$defs/milestones\"\n            }\n          }\n        }\n      ]\n    },\n    \"seq\": {\n      \"description\": \"The number of an event in flume's store of the drive, from 1: the event that this one was read from.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"policy\": {\n      \"description\": \"A bolt's promotion policy: `auto` lands it once its required checks pass, and `manual` also waits for an approval of its head.\",\n      \"type\": \"string\",\n      \"enum\": [\"auto\", \"manual\"]\n    },\n    \"member\": {\n      \"description\": \"A member, by their id.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"approver_signature\": {\n      \"description\": \"An approver's act, signed: an armored SSH signature in the namespace `rollway`, by the approver's passkey itself in OpenSSH's `webauthn-sk` form or by a security key, each a key that the ledger holds for them, over the RFC 8785 canonical JSON of the event's arguments without `signature`.\",\n      \"type\": \"string\",\n      \"maxLength\": 4000,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n[A-Za-z0-9+/=\\n]+\\n-----END SSH SIGNATURE-----\\n?$\"\n    },\n    \"boom_point\": {\n      \"description\": \"How many entries of Boom's store of the drive a planning run's brief was read after, from 0: the number of the newest entry it read. A repository's point is the greatest of the `v1.RepositoriesPlanned` that name it, and the repository is due when Boom's list of what does not hold there changed at an entry after it.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"owner_source\": {\n      \"description\": \"Where a bolt's owner came from: `drive`, the member the drive names for new bolts in the bolt's repository; `intent`, the owner of the intent the bolt comes from; `plan`, the member a proposal named or its answerer chose.\",\n      \"type\": \"string\",\n      \"enum\": [\"drive\", \"intent\", \"plan\"]\n    },\n    \"part\": {\n      \"description\": \"One part of a proposal: the work of one owner's intents, which takes its own yes. Each unit is in the part of the owner of the intent it comes from.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"owner\", \"intents\", \"bolts\", \"units\"],\n      \"properties\": {\n        \"owner\": {\n          \"description\": \"The owner of the intents its work comes from, by their id, or null for work of no owner, such as a unit from a signal. The owner names the part, and never who may answer it.\",\n          \"type\": [\"string\", \"null\"],\n          \"minLength\": 1,\n          \"maxLength\": 200\n        },\n        \"intents\": {\n          \"description\": \"The intents its work comes from, each by its version; empty for work of no intent.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/record\" }\n        },\n        \"bolts\": {\n          \"description\": \"Each bolt it touches. A bolt that holds units of two parts is in each.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/id\" }\n        },\n        \"units\": {\n          \"description\": \"Each unit it touches.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/id\" }\n        }\n      }\n    },\n    \"entry\": {\n      \"description\": \"An entry of the account's ledger, by its leaf's digest as the ledger writes an entry's: `sha256:` and 64 lowercase hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"unowned_unit\": {\n      \"description\": \"An open unit of a bolt left with no owner: its id and its name.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"unit\", \"name\"],\n      \"properties\": {\n        \"unit\": { \"$ref\": \"#/$defs/id\" },\n        \"name\": { \"$ref\": \"#/$defs/name\" }\n      }\n    },\n    \"launch_id\": {\n      \"description\": \"The id of a launch of the plan or of an elaboration: `lch-` and the first 32 hexadecimal digits of the SHA-256 digest of a text in UTF-8, `unit:<drive>:<unit>:<n>` for a unit, or `bolt:<drive>:<bolt>:<n>` for a bolt. The drive, the unit, the bolt and the elaboration are each by their id, and n is the number of the attempt, in decimal, from 1. So a launch asked for again within one attempt has one id, and a retry has a new one. For an elaboration the text is `elaboration:<drive>:<elaboration>:yes:<sha256>`, or it ends in `intent:<name>@<version>` or `send:<entry>` in place of `yes:<sha256>`, as the start's `cause` has it. So one act gives one launch on every computer.\",\n      \"type\": \"string\",\n      \"pattern\": \"^lch-[0-9a-f]{32}$\"\n    },\n    \"work\": {\n      \"description\": \"A piece of work of the plan: a unit or a bolt, by its type and the id Rollway gives it.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"type\", \"id\"],\n      \"properties\": {\n        \"type\": {\n          \"type\": \"string\",\n          \"enum\": [\"unit\", \"bolt\"]\n        },\n        \"id\": { \"type\": \"string\", \"pattern\": \"^[0-9a-f]{32}$\" }\n      }\n    },\n    \"attempt\": {\n      \"description\": \"The number of an attempt at a unit or a bolt, from 1. A retry is the next attempt.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"request_number\": {\n      \"description\": \"The number of a request to merge a bolt's branch, from 1 for each launch of the bolt. A request made again under its number is the same request.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"merge_status\": {\n      \"description\": \"The status of a request to merge a branch. `queued`: the branch is in the merge queue. `canceled`: the request was canceled before it merged. `merged`: the merge came before the cancel. `blocked`: nothing was queued, since a place on the branch has not ended. `head-changed`: nothing was queued, since the branch stands at another commit than the request names. `rejected`: nothing was queued, for the reason that the event gives. `failed`: the merge conflicted or failed, and its fixes are past their bound.\",\n      \"type\": \"string\",\n      \"enum\": [\"queued\", \"canceled\", \"merged\", \"blocked\", \"head-changed\", \"rejected\", \"failed\"]\n    },\n    \"drive\": {\n      \"description\": \"The drive whose store holds a signed act, by its id, or `local` where the store is a host's own. So an act of one drive is none in another.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"read_up_to\": {\n      \"description\": \"How far the signer had read this store when they signed: the number of the newest event they had read, and the head of the store's hash tree there.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"number\", \"head\"],\n      \"properties\": {\n        \"number\": {\n          \"description\": \"The number of the newest event of the store that the signer had read, or 0 for an empty log.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"head\": {\n          \"description\": \"The root of the store's hash tree over the events up to that number: 64 lowercase hexadecimal digits.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        }\n      }\n    },\n    \"act_signature\": {\n      \"description\": \"A member's act, signed: an armored SSH signature in the namespace `rollway`, by the member's passkey or security key, over the RFC 8785 JSON, in UTF-8, of the event's arguments without `signature`. Nothing is signed that the event does not hold, and the event holds nothing but the signature that is not signed. The key that the signature carries names the member, by the Account's ledger.\",\n      \"type\": \"string\",\n      \"maxLength\": 4000,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n[A-Za-z0-9+/=\\n]+\\n-----END SSH SIGNATURE-----\\n?$\"\n    },\n    \"proposal_hash\": {\n      \"description\": \"A proposal as its last change leaves it, by its hash: the SHA-256, in 64 lowercase hexadecimal digits, of the RFC 8785 JSON, in UTF-8, of one object. Its fields are `format`, `rollway-proposal/1`; `proposal`, the proposal's id; `repositories`, in the order of their text; `changes`, the number of the proposal's last change, or 0; `bolts`, in the order of their ids, each with `bolt`, `repository`, `name`, `goal` and `new`; `units`, in the order of their ids, each with `does`, `id`, `repository`, `bolt`, `name`, `kind`, `words`, `points`, `claims` and `waits`, its claims in the order of their text, and its waits whole, in the order of the bytes of each one's own RFC 8785 JSON; `no_work`, the proposal's reasons that nothing is needed, whole, in the order of `repository` and then `claim`; and `milestones`, with `new` in the order of the event's own list, which nobody sorts, since the yes gives the new milestones that order, and `places` in the order of `claim` and then of the bytes of each one's own RFC 8785 JSON, each whole. A field with no value is null, and a list with none is empty: neither is left out. The order is that of the bytes. The proposal's answers and its parts are not in it, so an answer to one part refuses no answer to another; nor are its reasons, its point and its place, which no event changes.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"part_hash\": {\n      \"description\": \"A part of a proposal as the proposal's last change leaves it, by its hash: the SHA-256, in 64 lowercase hexadecimal digits, of the RFC 8785 JSON, in UTF-8, of one object. Its fields are `format`, `rollway-part/1`; `proposal`, the proposal's id; `owner`, the part's owner, or null; `intents`, in the order of their text; the part's `bolts` and `units`, each whole and in its order as `proposal_hash` has them; `no_work`, the proposal's whole list as `proposal_hash` has it, the same in each part; and `milestones`, whose `places` are those of the claims whose units are in the part, and whose `new` are the new milestones that those places name, each in its order as `proposal_hash` has them. So a changed reason asks each part for its yes again. A field with no value is null, and a list with none is empty: neither is left out. A unit that no part names is in the part of no owner.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"work_hash\": {\n      \"description\": \"A unit or a bolt as the plan holds it, with each unit that goes with it, by one hash: the SHA-256, in 64 lowercase hexadecimal digits, of the RFC 8785 JSON, in UTF-8, of one object. Its fields are `format`, `rollway-work/1`; `type`, `unit` or `bolt`; `work`, for a unit its `id`, `repository`, `bolt`, `name`, `kind`, `words`, `points`, `claims` and `waits`, its claims in the order of their text, and its waits whole, in the order of the bytes of each one's own RFC 8785 JSON, and for a bolt its `bolt`, `repository`, `name` and `goal`; and `dependents`, each unit that the event's `dependents` names, whole as a unit of `work` is, in the order of their ids. A field with no value is null, and a list with none is empty: neither is left out. Where the work stands, its owner, its landing policy and its place in line are not in it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"bolt_hash\": {\n      \"description\": \"The bolt as the plan holds it, by its hash as `work_hash` gives a bolt's, with `dependents` empty: its `bolt`, `repository`, `name` and `goal`, and none of its units. An act on a bolt that changed after its maker read it is refused, since the hash is then another.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"elaboration_hash\": {\n      \"description\": \"An elaboration as it stands, by its hash: the SHA-256, in 64 lowercase hexadecimal digits, of the RFC 8785 JSON, in UTF-8, of one object. Its fields are `format`, `rollway-elaboration/1`; `elaboration`, its id; `subject`, its newest name; `intents`, in the order of the elaboration's own event, which nobody sorts, with those that joined at the end and without those that left; `kind`, as that event names it, with no version; `based_on`, in the order of that event; and `last_event`, the number, in this store, of the newest event about the elaboration that Rollway took, `v1.ElaborationSignalsRead` among them: an event that Rollway refused doesn't count. So of two members who press at once one counts, and a yes that was signed before a close opens nothing after it. No repository is in it. For example, `{\\\"based_on\\\":[\\\"9d1f3b5c7e902a4c6e8b0d2f4a6c8e1b\\\"],\\\"elaboration\\\":\\\"0c5e7a1b2d3f4a5b6c7d8e9f00112233\\\",\\\"format\\\":\\\"rollway-elaboration/1\\\",\\\"intents\\\":[\\\"refunds-reach-the-buyer@51f7d3e8a2c6\\\",\\\"checkout-in-under-a-minute@7c41d0e2a9b3\\\"],\\\"kind\\\":\\\"ruling\\\",\\\"last_event\\\":112,\\\"subject\\\":\\\"Who checks a refund\\\"}` gives `961bf8b2c1077f1828364d486b8816e673e6c836db4b2592f6604f29a726e413`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{64}$\",\n      \"examples\": [\"961bf8b2c1077f1828364d486b8816e673e6c836db4b2592f6604f29a726e413\"]\n    },\n    \"unit_amendment\": {\n      \"description\": \"An amendment to a unit whose work has started, whole: its id, the amendment of the same attempt that it follows, the planning run that made it or none, each claim that caused it with the version that this replaced, the unit's new words, and what to change. A claim's difference is between its two versions, whose words Boom keeps. What approves an amendment is the person's signed accept of each claim's newer version, so it carries no signature of its own.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"id\", \"follows\", \"made_by\", \"claims\", \"words\", \"change\"],\n      \"properties\": {\n        \"id\": {\n          \"description\": \"The amendment's id: 32 lowercase hexadecimal digits, made at random by the host that makes the amendment, and the same wherever the amendment is held.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{32}$\"\n        },\n        \"follows\": {\n          \"description\": \"The amendment before it for the same attempt, by its id, or null for the attempt's first. Of two that follow the same one, the first in the store's order goes on.\",\n          \"type\": [\"string\", \"null\"],\n          \"pattern\": \"^[0-9a-f]{32}$\"\n        },\n        \"made_by\": {\n          \"description\": \"The place of the planning run that made it, by its id in flume's store: the 32 lowercase hexadecimal digits of its launch's trace. It is null where a person at the computer gave the amendment through flume's own command, and the drive's broker refuses such a one.\",\n          \"type\": [\"string\", \"null\"],\n          \"pattern\": \"^[0-9a-f]{32}$\"\n        },\n        \"claims\": {\n          \"description\": \"Each claim whose newer version caused the amendment, with the version that the unit rested on: at least one.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": {\n            \"description\": \"A claim's newer version and the version that it replaced, directly or through the versions between.\",\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"required\": [\"claim\", \"replaces\"],\n            \"properties\": {\n              \"claim\": {\n                \"description\": \"The claim's newest version in force: its name in kebab case, `@` and its version, 12 lowercase hexadecimal digits.\",\n                \"type\": \"string\",\n                \"maxLength\": 300,\n                \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*@[0-9a-f]{12}$\"\n              },\n              \"replaces\": {\n                \"description\": \"The version that the unit rests on, by the plan or by the amendments handed over before this one, written as `claim` is.\",\n                \"type\": \"string\",\n                \"maxLength\": 300,\n                \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*@[0-9a-f]{12}$\"\n              }\n            }\n          }\n        },\n        \"words\": {\n          \"description\": \"The unit's new words, whole, in place of the words it had.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 8000\n        },\n        \"change\": {\n          \"description\": \"What to change in the work, in words for the unit's agent.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 8000\n        }\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "BoltApproved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A bolt approved\",\n  \"description\": \"An approver approved one head of a manual bolt, signed with their passkey or security key. The bolt lands at that head alone, and `artifact`, the head, is the hash of what they read. It is a signed act of the form `rollway-act/1`: the approver signs every field of it but `signature`.\",\n  \"x-permission\": \"rollway.answer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"format\",\n    \"act\",\n    \"drive\",\n    \"bolt\",\n    \"artifact\",\n    \"approver\",\n    \"read_up_to\",\n    \"signers_last_act\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"format\": {\n      \"description\": \"The form of the signed act, with its version.\",\n      \"const\": \"rollway-act/1\"\n    },\n    \"act\": {\n      \"description\": \"Which act it is: the event's name without its version, so that the bytes of one act are never those of another.\",\n      \"const\": \"BoltApproved\"\n    },\n    \"drive\": { \"$ref\": \"shared.schema.json#/$defs/drive\" },\n    \"bolt\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"artifact\": {\n      \"description\": \"The artifact it lets through: the bolt's head commit, by its full id.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"approver\": {\n      \"description\": \"The approver who signed it, by their member id.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"read_up_to\": { \"$ref\": \"shared.schema.json#/$defs/read_up_to\" },\n    \"signers_last_act\": {\n      \"description\": \"The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"signature\": { \"$ref\": \"shared.schema.json#/$defs/approver_signature\" },\n    \"at\": { \"description\": \"When it was approved.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"BoltApproved\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n      \"artifact\": \"77b0e3d9a1c2b3d4e5f6a7b8c9d0e1f2a3b4c5d6\",\n      \"approver\": \"member-7f3a\",\n      \"read_up_to\": {\n        \"number\": 18,\n        \"head\": \"eb12f94392938319605cb4c48c0d5dc8658f9e0a850964a4739eb2004a7c4098\"\n      },\n      \"signers_last_act\": \"54a8b4f913d59e7fa286aed1f5d50f170d7eb6d397dddea2c8f660f6a2d11f00\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEDGE+j2OSzGVQIIMmGWC9Y4hi94U06n/80GLE+bgvpYpeFL2Jr/XUg2qGiG8h\\n2X/VpYlIOk3LjNpfJJ8CMSVtkD\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-12T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BoltBranchCreated",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A bolt's branch created\",\n  \"description\": \"The launch of a bolt created its branch, so the bolt's units can start from it: read from the launch of the bolt's place in flume's store of the drive.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"bolt\", \"launch\", \"branch\", \"seq\", \"at\"],\n  \"properties\": {\n    \"bolt\": { \"description\": \"The bolt.\", \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"launch\": {\n      \"description\": \"The bolt's launch, which created the branch.\",\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"branch\": { \"description\": \"The bolt's branch.\", \"$ref\": \"shared.schema.json#/$defs/branch\" },\n    \"seq\": {\n      \"description\": \"The number in flume's store of the drive of the place's launch, its `PlaceLaunched`, that this was read from.\",\n      \"$ref\": \"shared.schema.json#/$defs/seq\"\n    },\n    \"at\": {\n      \"description\": \"When the branch was created.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"bolt\": \"a2fd697b8fc88845934e3ac225cbf08d\",\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"branch\": \"bolt/orders-exported-as-csv\",\n      \"seq\": 103,\n      \"at\": \"2026-12-24T09:01:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BoltClosed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A bolt closed\",\n  \"description\": \"A bolt closed: its branch landed, with each of its units merged or dropped.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"bolt\", \"branch\", \"revision\", \"at\"],\n  \"properties\": {\n    \"bolt\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"branch\": {\n      \"description\": \"The branch its close landed on.\",\n      \"$ref\": \"shared.schema.json#/$defs/branch\"\n    },\n    \"revision\": {\n      \"description\": \"The revision its close landed as.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"at\": { \"description\": \"When it closed.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n      \"branch\": \"main\",\n      \"revision\": \"4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c\",\n      \"at\": \"2026-12-12T16:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BoltMergeCancelRequested",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"The cancel of a bolt's merge requested\",\n  \"description\": \"The cancel of a request to merge a bolt was requested, since a member set the bolt to `manual` or a unit joined it. It has come to pass once the request's status is `canceled`, and the merge can come before it.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"bolt\", \"launch\", \"request_number\", \"at\"],\n  \"properties\": {\n    \"bolt\": { \"description\": \"The bolt.\", \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"launch\": {\n      \"description\": \"The bolt's launch.\",\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"request_number\": {\n      \"description\": \"The number of the request that it cancels.\",\n      \"$ref\": \"shared.schema.json#/$defs/request_number\"\n    },\n    \"at\": {\n      \"description\": \"When the cancel was requested.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"bolt\": \"a2fd697b8fc88845934e3ac225cbf08d\",\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"request_number\": 1,\n      \"at\": \"2026-12-24T11:25:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BoltMergeRequested",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A bolt's merge requested\",\n  \"description\": \"The merge of a bolt's branch was requested, at the commit that its writer judged. A request made again under its number is the same request.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"bolt\", \"launch\", \"request_number\", \"head\", \"at\"],\n  \"properties\": {\n    \"bolt\": { \"description\": \"The bolt.\", \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"launch\": {\n      \"description\": \"The bolt's launch.\",\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"request_number\": { \"$ref\": \"shared.schema.json#/$defs/request_number\" },\n    \"head\": {\n      \"description\": \"The commit of the bolt's branch that the writer judged, by its full id.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"at\": { \"description\": \"When it was requested.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"bolt\": \"a2fd697b8fc88845934e3ac225cbf08d\",\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"request_number\": 1,\n      \"head\": \"056c3fe5cfcbc85096f914c1e68d74ea88856225\",\n      \"at\": \"2026-12-24T11:21:00Z\"\n    },\n    {\n      \"bolt\": \"a2fd697b8fc88845934e3ac225cbf08d\",\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"request_number\": 2,\n      \"head\": \"056c3fe5cfcbc85096f914c1e68d74ea88856225\",\n      \"at\": \"2026-12-24T11:27:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BoltMergeStatusChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"The status of a bolt's merge changed\",\n  \"description\": \"The status of a request to merge a bolt changed, read from flume's store of the drive, so that Rollway's rules read it from the plan's own store. Its writer copies a status that changes what the rules can do: `canceled`, `merged`, `head-changed`, `rejected` or `failed`. The newest status of a request stands.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"bolt\", \"launch\", \"request_number\", \"status\", \"words\", \"seq\", \"at\"],\n  \"properties\": {\n    \"bolt\": { \"description\": \"The bolt.\", \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"launch\": {\n      \"description\": \"The bolt's launch.\",\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"request_number\": { \"$ref\": \"shared.schema.json#/$defs/request_number\" },\n    \"status\": { \"$ref\": \"shared.schema.json#/$defs/merge_status\" },\n    \"words\": {\n      \"description\": \"flume's words for the status, or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 8000\n    },\n    \"seq\": {\n      \"description\": \"The number in flume's store of the drive of the `v9.MergeStatusChanged` that this was read from.\",\n      \"$ref\": \"shared.schema.json#/$defs/seq\"\n    },\n    \"at\": { \"description\": \"When the status changed.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"bolt\": \"a2fd697b8fc88845934e3ac225cbf08d\",\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"request_number\": 1,\n      \"status\": \"canceled\",\n      \"words\": null,\n      \"seq\": 122,\n      \"at\": \"2026-12-24T11:26:00Z\"\n    },\n    {\n      \"bolt\": \"a2fd697b8fc88845934e3ac225cbf08d\",\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"request_number\": 1,\n      \"status\": \"head-changed\",\n      \"words\": \"The branch stands at f8e29370a232, and the request names 056c3fe5cfcb.\",\n      \"seq\": 120,\n      \"at\": \"2026-12-24T11:22:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BoltMoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A bolt moved in line\",\n  \"description\": \"A member or an agent moved a bolt in its repository's line. A member's move carries their signature and no place. An agent's carries its place, and its `signature` and `signers_last_act` are null; it names the bolt by its hash, and how far the agent had read, as a member's does. A member's move is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.\",\n  \"x-permission\": \"rollway.plan\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"format\",\n    \"act\",\n    \"drive\",\n    \"bolt\",\n    \"bolt_hash\",\n    \"to\",\n    \"place\",\n    \"read_up_to\",\n    \"signers_last_act\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"format\": {\n      \"description\": \"The form of the signed act, with its version.\",\n      \"const\": \"rollway-act/1\"\n    },\n    \"act\": {\n      \"description\": \"Which act it is: the event's name without its version, so that the bytes of one act are never those of another.\",\n      \"const\": \"BoltMoved\"\n    },\n    \"drive\": { \"$ref\": \"shared.schema.json#/$defs/drive\" },\n    \"bolt\": { \"description\": \"The bolt that moves.\", \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"bolt_hash\": { \"$ref\": \"shared.schema.json#/$defs/bolt_hash\" },\n    \"to\": {\n      \"description\": \"Where in its repository's line the bolt now stands, by the tag `at`: `first`, at the head of the line; `after`, after the bolt that it names; or `milestones`, given back to the order that the milestones give it.\",\n      \"oneOf\": [\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"at\"],\n          \"properties\": {\n            \"at\": { \"const\": \"first\" }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"at\", \"bolt\"],\n          \"properties\": {\n            \"at\": { \"const\": \"after\" },\n            \"bolt\": {\n              \"description\": \"The bolt of its repository that it now comes after.\",\n              \"$ref\": \"shared.schema.json#/$defs/id\"\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"at\"],\n          \"properties\": {\n            \"at\": { \"const\": \"milestones\" }\n          }\n        }\n      ]\n    },\n    \"place\": {\n      \"description\": \"The place of the agent that made the move, by its id in flume's store, or null where a member made it.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"read_up_to\": { \"$ref\": \"shared.schema.json#/$defs/read_up_to\" },\n    \"signers_last_act\": {\n      \"description\": \"The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first, and for an agent's move.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"signature\": {\n      \"description\": \"The member's signature, as `shared.schema.json#/$defs/act_signature` gives it, where a member made the move, or null where an agent made it.\",\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 4000,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n[A-Za-z0-9+/=\\n]+\\n-----END SSH SIGNATURE-----\\n?$\"\n    },\n    \"at\": { \"description\": \"When it was moved.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"BoltMoved\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"bolt\": \"7c9e0b2d4f6a8c1e3b5d7f9a0c2e4b6d\",\n      \"bolt_hash\": \"48ff2762e258595872eba076c781d5a8a393d94c68d859b1c7b6d8d14d4579fa\",\n      \"to\": { \"at\": \"first\" },\n      \"place\": null,\n      \"read_up_to\": {\n        \"number\": 6,\n        \"head\": \"b69fa80c8acd7e16ea473a69b42a06d70b5bfba6175af7d025b18bd85cf3e78d\"\n      },\n      \"signers_last_act\": \"23b7d50599c63340dce11f0b8330a45489992a70f5516ca1c0aa68bcea976df4\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAECzWOqrBvERxfzKNC0SNMrRD+GMHcoB9cN+d/fCypCsaRidDJnKenxzTCeMxf\\n4HanXmtVQHcBE06lA/9O9xWOUJ\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-10T11:10:00Z\"\n    },\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"BoltMoved\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n      \"bolt_hash\": \"b28e5c560279253111ccbbacef9b3dd455b355c42654c327c48427e96b9c473b\",\n      \"to\": { \"at\": \"after\", \"bolt\": \"7c9e0b2d4f6a8c1e3b5d7f9a0c2e4b6d\" },\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"read_up_to\": {\n        \"number\": 7,\n        \"head\": \"504c3bdffff8cc0c5af74ca768c7b53446a263b78da40258fff56a1c730b79a7\"\n      },\n      \"signers_last_act\": null,\n      \"signature\": null,\n      \"at\": \"2026-12-10T11:11:00Z\"\n    },\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"BoltMoved\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n      \"bolt_hash\": \"b28e5c560279253111ccbbacef9b3dd455b355c42654c327c48427e96b9c473b\",\n      \"to\": { \"at\": \"milestones\" },\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"read_up_to\": {\n        \"number\": 8,\n        \"head\": \"70c10f5bd7dd656c23279258c87be2857969c8bee4774ae7279f1d3fb37cc502\"\n      },\n      \"signers_last_act\": null,\n      \"signature\": null,\n      \"at\": \"2026-12-10T11:12:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BoltOwnerRemoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A bolt's owner removed\",\n  \"description\": \"Rollway took a bolt's owner from it because the member who owned it left the Account, by the entry of the account's ledger that removed them. The bolt and its open units have no owner and are everyone's, and each approval the member gave still counts. Rollway writes it in place of a `v1.BoltOwnerSet` naming no owner, and a reader takes it as the bolt's newest owner, none.\",\n  \"x-permission\": \"rollway.plan\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"bolt\", \"repository\", \"branch\", \"member\", \"entry\", \"units\", \"at\"],\n  \"properties\": {\n    \"bolt\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"repository\": {\n      \"description\": \"The bolt's repository.\",\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"branch\": {\n      \"description\": \"The bolt's branch, the one Rollway asks flume to run its units from.\",\n      \"$ref\": \"shared.schema.json#/$defs/branch\"\n    },\n    \"member\": {\n      \"description\": \"The member who owned the bolt and left the Account, by their id.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"entry\": {\n      \"description\": \"The entry of the account's ledger that removed the member.\",\n      \"$ref\": \"shared.schema.json#/$defs/entry\"\n    },\n    \"units\": {\n      \"description\": \"Each open unit of the bolt, which has no owner and is everyone's with it; empty where none is open.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/unowned_unit\" }\n    },\n    \"at\": {\n      \"description\": \"When Rollway took the owner.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"bolt\": \"a2fd697b8fc88845934e3ac225cbf08d\",\n      \"repository\": \"acme/site\",\n      \"branch\": \"bolt/orders-exported-as-csv\",\n      \"member\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n      \"entry\": \"sha256:4d1f8a2c6b9e0d3f7a5c1e8b2d6f0a4c9e3b7d1f5a8c2e6b0d4f9a3c7e1b5d82\",\n      \"units\": [\n        { \"unit\": \"554bbe2532433dc4b4c79ab0d4fa6780\", \"name\": \"write-the-rows\" }\n      ],\n      \"at\": \"2026-12-14T11:00:00Z\"\n    },\n    {\n      \"bolt\": \"2b4d6f8a0c1e3a5c7e9b1d3f5a7c9e0b\",\n      \"repository\": \"acme/shop\",\n      \"branch\": \"bolt/a-cart-keeps-its-items\",\n      \"member\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n      \"entry\": \"sha256:4d1f8a2c6b9e0d3f7a5c1e8b2d6f0a4c9e3b7d1f5a8c2e6b0d4f9a3c7e1b5d82\",\n      \"units\": [],\n      \"at\": \"2026-12-14T11:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BoltOwnerSet",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A bolt's owner set\",\n  \"description\": \"Rollway set a bolt's owner, a member or none, when it made the bolt or a plan changed it. The bolt's units take that owner.\",\n  \"x-permission\": \"rollway.plan\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"bolt\", \"repository\", \"branch\", \"owner\", \"from\", \"intent\", \"at\"],\n  \"properties\": {\n    \"bolt\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"repository\": {\n      \"description\": \"The bolt's repository.\",\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"branch\": {\n      \"description\": \"The bolt's branch, the one Rollway asks flume to run its units from.\",\n      \"$ref\": \"shared.schema.json#/$defs/branch\"\n    },\n    \"owner\": {\n      \"description\": \"The member who owns the bolt, by their id, or null for none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"from\": { \"$ref\": \"shared.schema.json#/$defs/owner_source\" },\n    \"intent\": {\n      \"description\": \"The intent whose owner the bolt took, where `from` is `intent`, or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 300,\n      \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*@[0-9a-f]{12}$\"\n    },\n    \"at\": { \"description\": \"When Rollway set it.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"bolt\": \"a2fd697b8fc88845934e3ac225cbf08d\",\n      \"repository\": \"acme/site\",\n      \"branch\": \"bolt/orders-exported-as-csv\",\n      \"owner\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n      \"from\": \"drive\",\n      \"intent\": null,\n      \"at\": \"2026-12-14T09:00:00Z\"\n    },\n    {\n      \"bolt\": \"a2fd697b8fc88845934e3ac225cbf08d\",\n      \"repository\": \"acme/site\",\n      \"branch\": \"bolt/orders-exported-as-csv\",\n      \"owner\": null,\n      \"from\": \"plan\",\n      \"intent\": null,\n      \"at\": \"2026-12-14T10:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BoltPolicySet",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A bolt's policy set\",\n  \"description\": \"A member or an agent set a bolt's promotion policy, with no signature. The host that wrote the event gives who set it. A bolt with no such event takes its branch's policy.\",\n  \"x-permission\": \"rollway.plan\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"bolt\", \"policy\", \"by\", \"at\"],\n  \"properties\": {\n    \"bolt\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"policy\": { \"$ref\": \"shared.schema.json#/$defs/policy\" },\n    \"by\": {\n      \"description\": \"Who set it: a member's id, or the id of the place whose agent set it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"at\": { \"description\": \"When it was set.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n      \"policy\": \"manual\",\n      \"by\": \"member-7f3a\",\n      \"at\": \"2026-12-12T09:00:00Z\"\n    },\n    {\n      \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n      \"policy\": \"manual\",\n      \"by\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"at\": \"2026-12-12T09:05:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ElaborationAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An elaboration answered\",\n  \"description\": \"A member answered an elaboration: approved it, sent it back or dropped it. A yes starts a proposed one, opens a closed one again, or goes on with an open one on another computer, so an elaboration can have more than one. A send back or a drop answers a proposed one alone. An answer to an elaboration that is not as the member read it is refused, since `elaboration_hash` is then another. It is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.\",\n  \"x-permission\": \"rollway.answer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"format\",\n    \"act\",\n    \"drive\",\n    \"elaboration\",\n    \"elaboration_hash\",\n    \"answer\",\n    \"starts\",\n    \"host\",\n    \"signals\",\n    \"notes\",\n    \"read_up_to\",\n    \"signers_last_act\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"format\": {\n      \"description\": \"The form of the signed act, with its version.\",\n      \"const\": \"rollway-act/1\"\n    },\n    \"act\": {\n      \"description\": \"Which act it is: the event's name without its version, so that the bytes of one act are never those of another.\",\n      \"const\": \"ElaborationAnswered\"\n    },\n    \"drive\": { \"$ref\": \"shared.schema.json#/$defs/drive\" },\n    \"elaboration\": {\n      \"description\": \"The elaboration that it answers.\",\n      \"$ref\": \"shared.schema.json#/$defs/id\"\n    },\n    \"elaboration_hash\": { \"$ref\": \"shared.schema.json#/$defs/elaboration_hash\" },\n    \"answer\": { \"$ref\": \"shared.schema.json#/$defs/answer\" },\n    \"starts\": {\n      \"description\": \"What the yes starts, or null for a send back and a drop, which start nothing: the SHA-256, 64 lowercase hexadecimal characters, of the RFC 8785 canonical JSON, in UTF-8, of the object that holds `subject`, `intents`, `kind` and `repository`, `questions` and `answers` where the card had questions, and `note` where the member wrote one. A yes whose `starts` is null does not count. `subject` is the elaboration's name, as the card shows it. `intents` is a list of each intent that it covers, `<name>@<version>`, in the order of the elaboration's own `intents`, also where there is one. `kind` has its source and its version, such as `boomdrive/research@4`, and `repository` is `<owner>/<name>`. `questions` is the SHA-256, written the same way, of the canonical JSON of the questions' `set`, and `answers` their `answers`, both as version 1 of `formats/questions` gives them. Where the member left every question empty, `answers` is an empty object. `note` is what `notes` holds, left out only where that is empty. For example, `{\\\"intents\\\":[\\\"checkout-in-under-a-minute@7c41d0e2a9b3\\\"],\\\"kind\\\":\\\"boomdrive/research@4\\\",\\\"repository\\\":\\\"acme/shop\\\",\\\"subject\\\":\\\"A faster checkout\\\"}` gives `9a10b92a57dbb8acfd772096099849468ca0840f43c5387836c4b670a4dc4ed6`, `{\\\"answers\\\":{\\\"who\\\":{\\\"options\\\":[\\\"second-person\\\"]}},\\\"intents\\\":[\\\"refunds-reach-the-buyer@51f7d3e8a2c6\\\",\\\"checkout-in-under-a-minute@7c41d0e2a9b3\\\"],\\\"kind\\\":\\\"boomdrive/ruling@7\\\",\\\"questions\\\":\\\"3f1c5b0e9a7d42c8b6e4f0a1d2c3958776655443322110ffeeddccbbaa998877\\\",\\\"repository\\\":\\\"acme/shop\\\",\\\"subject\\\":\\\"Who checks a refund\\\"}` gives `378fd064fc2d684631cbac6928d127a534bda7a5ce5c6f0982f881297c820957`, `{\\\"answers\\\":{},\\\"intents\\\":[\\\"refunds-reach-the-buyer@51f7d3e8a2c6\\\"],\\\"kind\\\":\\\"boomdrive/ruling@7\\\",\\\"questions\\\":\\\"3f1c5b0e9a7d42c8b6e4f0a1d2c3958776655443322110ffeeddccbbaa998877\\\",\\\"repository\\\":\\\"acme/shop\\\",\\\"subject\\\":\\\"Who checks a refund\\\"}` gives `4891052835ae76ef3f00f29384ecc90689b0a4ab78c3306309f7c83be1c2f6f4`, and `{\\\"intents\\\":[\\\"the-shop-has-one-rule-on-phone-orders@9e02c4b7d1f3\\\"],\\\"kind\\\":\\\"boomdrive/ruling@7\\\",\\\"note\\\":\\\"Tell the baker first.\\\",\\\"repository\\\":\\\"acme/shop\\\",\\\"subject\\\":\\\"Orders by phone\\\"}` gives `b91d480c8cc14de4f790d34af67202a5f332358c4fe25e6f953ddd1aa2ba5090`.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{64}$\",\n      \"examples\": [\n        \"9a10b92a57dbb8acfd772096099849468ca0840f43c5387836c4b670a4dc4ed6\",\n        \"378fd064fc2d684631cbac6928d127a534bda7a5ce5c6f0982f881297c820957\",\n        \"4891052835ae76ef3f00f29384ecc90689b0a4ab78c3306309f7c83be1c2f6f4\",\n        \"b91d480c8cc14de4f790d34af67202a5f332358c4fe25e6f953ddd1aa2ba5090\"\n      ]\n    },\n    \"host\": {\n      \"description\": \"The computer that the member picked, by its id, or null where they picked none.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^hst-[0-9a-f]{32}$\"\n    },\n    \"signals\": {\n      \"description\": \"The words that go with this yes, each by its signal as `<key>#<n>`, no two the same, in the order that the card shows them. Empty for a send back, for a drop, and where there are none.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"type\": \"string\",\n        \"minLength\": 1\n      }\n    },\n    \"notes\": {\n      \"description\": \"The member's notes, empty where they wrote none.\",\n      \"$ref\": \"shared.schema.json#/$defs/words\"\n    },\n    \"read_up_to\": { \"$ref\": \"shared.schema.json#/$defs/read_up_to\" },\n    \"signers_last_act\": {\n      \"description\": \"The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"signature\": { \"$ref\": \"shared.schema.json#/$defs/act_signature\" },\n    \"at\": { \"description\": \"When it was answered.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"ElaborationAnswered\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"elaboration\": \"4e6a8c0b2d4f6a8c1e3b5d7f9a0c2e4b\",\n      \"elaboration_hash\": \"73e48409c89eff4b193cd53546f85060db2fd6545527f8359198b5cbc950e107\",\n      \"answer\": \"approved\",\n      \"starts\": \"63a2fb824a06163f74296a01ac0bf377c4136b66612cfb066bf616e0bda56556\",\n      \"host\": null,\n      \"signals\": [\"palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\"],\n      \"notes\": \"\",\n      \"read_up_to\": {\n        \"number\": 4,\n        \"head\": \"6f37d5d28dc05a5226faf38b47b06872de23d97fe3015737a20e17164a407a47\"\n      },\n      \"signers_last_act\": null,\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEDDefclqmKTqhINitMhkycXKVHEB2Wnbwbw1xs7iN4rNYVei80+QjFSZHWFK/\\nnaqLXOHMVyBlB+GrLvfbV46QUL\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-10T10:05:00Z\"\n    },\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"ElaborationAnswered\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"elaboration\": \"4e6a8c0b2d4f6a8c1e3b5d7f9a0c2e4b\",\n      \"elaboration_hash\": \"73e48409c89eff4b193cd53546f85060db2fd6545527f8359198b5cbc950e107\",\n      \"answer\": \"dropped\",\n      \"starts\": null,\n      \"host\": null,\n      \"signals\": [],\n      \"notes\": \"Not now.\",\n      \"read_up_to\": {\n        \"number\": 4,\n        \"head\": \"6f37d5d28dc05a5226faf38b47b06872de23d97fe3015737a20e17164a407a47\"\n      },\n      \"signers_last_act\": null,\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEDdLC17MsmTzemBNG7/diDcFLwrJkZrybRPCI/K3t2Erp4+Hwk6kZ4LjHyxOb\\nEiV4Z/9dQihmXZjQAlTrs0BQEM\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-10T10:05:00Z\"\n    },\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"ElaborationAnswered\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"elaboration\": \"4e6a8c0b2d4f6a8c1e3b5d7f9a0c2e4b\",\n      \"elaboration_hash\": \"9d252e2b038c2bab8bcba5fbf07a7d089c1fb0f0d9db7ba92726bcca9f2d0cc8\",\n      \"answer\": \"approved\",\n      \"starts\": \"e8a4d4d903795d6f8d51366ed761a07353b3e24fe06c4029c3cfb6247449b894\",\n      \"host\": \"hst-0123456789abcdef0123456789abcdef\",\n      \"signals\": [\n        \"palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\",\n        \"palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#2\"\n      ],\n      \"notes\": \"Go on with what a page shows.\",\n      \"read_up_to\": {\n        \"number\": 30,\n        \"head\": \"eabd7d0db6e908bd237d76a63fd8c010ae7be6936ce39129d72cfcdcc6fdf363\"\n      },\n      \"signers_last_act\": \"98135b6176ee87cf7ccadebf9384509891c1381e82863ea0f8c2acd01c94a710\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAECzPVGm9N0LYZiXlVnlQxppiLxaHAUyn040/tpy6H5qx6zIY+3pS2gmQ+IZ+T\\nCLgOTIfsnhSk/bE+J9FlBF3qIL\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-17T09:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ElaborationEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An elaboration ended\",\n  \"description\": \"An elaboration was closed: by a member, by the end of its intents, or by its kind once it proposed and has nothing left to do. No answer closes one, and a new yes or a sent note opens it again. It carries no signature: nothing starts by it and nothing merges, and a member can undo it.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"elaboration\", \"launch\", \"closed_by\", \"boom_entry\", \"at\"],\n  \"properties\": {\n    \"elaboration\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"launch\": {\n      \"description\": \"The launch that ran last, by its id, or null where none ran.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^lch-[0-9a-f]{32}$\"\n    },\n    \"closed_by\": {\n      \"description\": \"Who closed it, by the tag `by`: a member, the end of its intents, or its kind.\",\n      \"oneOf\": [\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"by\", \"member\"],\n          \"properties\": {\n            \"by\": { \"const\": \"member\" },\n            \"member\": { \"$ref\": \"shared.schema.json#/$defs/member\" }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"by\", \"outcome\"],\n          \"properties\": {\n            \"by\": { \"const\": \"intents\" },\n            \"outcome\": {\n              \"description\": \"How the intent ended whose end closed the elaboration, the last one to end in Boom's log.\",\n              \"type\": \"string\",\n              \"enum\": [\"done\", \"canceled\", \"rejected\"]\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"by\", \"kind\"],\n          \"properties\": {\n            \"by\": { \"const\": \"kind\" },\n            \"kind\": { \"$ref\": \"shared.schema.json#/$defs/kind\" }\n          }\n        }\n      ]\n    },\n    \"boom_entry\": {\n      \"description\": \"The newest entry of Boom's log when it closed, or 0 where the log was empty.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"at\": { \"description\": \"When it was closed.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"elaboration\": \"4e6a8c0b2d4f6a8c1e3b5d7f9a0c2e4b\",\n      \"launch\": \"lch-d042409958877c573c55b4790a7bee29\",\n      \"closed_by\": { \"by\": \"member\", \"member\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\" },\n      \"boom_entry\": 9120,\n      \"at\": \"2026-12-16T16:00:00Z\"\n    },\n    {\n      \"elaboration\": \"9c978ff430463f2084c97610d0463ce5\",\n      \"launch\": \"lch-e6ba5e5a62452ca753d075e043efb54d\",\n      \"closed_by\": { \"by\": \"kind\", \"kind\": \"research\" },\n      \"boom_entry\": 10554,\n      \"at\": \"2026-12-27T18:00:00Z\"\n    },\n    {\n      \"elaboration\": \"f2852deb9772e669914954a14e171790\",\n      \"launch\": null,\n      \"closed_by\": { \"by\": \"intents\", \"outcome\": \"rejected\" },\n      \"boom_entry\": 10612,\n      \"at\": \"2026-12-28T12:00:00Z\"\n    },\n    {\n      \"elaboration\": \"9c978ff430463f2084c97610d0463ce5\",\n      \"launch\": \"lch-cf7779aa1b6e28f0a6ef0367ef0c7fdf\",\n      \"closed_by\": { \"by\": \"intents\", \"outcome\": \"rejected\" },\n      \"boom_entry\": 10612,\n      \"at\": \"2026-12-28T12:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ElaborationProposed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An intent's next elaboration proposed\",\n  \"description\": \"An elaboration, with the kind that runs it. Rollway proposed an intent's next one, and holds it for a member's yes. An intent's first one is written at the yes to the intent, by whoever makes the launch and before the launch: it covers that intent alone, and no `v1.ElaborationAnswered` is written for it, since the yes is Boom's.\",\n  \"x-permission\": \"rollway.propose\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"elaboration\", \"subject\", \"intents\", \"kind\", \"based_on\", \"place\", \"at\"],\n  \"properties\": {\n    \"elaboration\": {\n      \"description\": \"The elaboration's id. For an intent's first elaboration it is the first 32 hexadecimal digits of the SHA-256 digest of the text `first-elaboration:<drive>:<the intent's name>` in UTF-8, so written twice it is one.\",\n      \"$ref\": \"shared.schema.json#/$defs/id\"\n    },\n    \"subject\": {\n      \"description\": \"The elaboration in one line, what it is about: the name that each surface shows of it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 80,\n      \"pattern\": \"^[^\\\\r\\\\n]+$\",\n      \"examples\": [\"?\", \"Which acts a member signs, with which of their keys, and what a page says of all\"]\n    },\n    \"intents\": {\n      \"description\": \"The intents that the elaboration covers, one or more, each as Boom cites it.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/record\" }\n    },\n    \"kind\": {\n      \"description\": \"The kind the elaboration runs as.\",\n      \"$ref\": \"shared.schema.json#/$defs/kind\"\n    },\n    \"based_on\": {\n      \"description\": \"The elaborations that it is based on, by their ids, in the order that its page shows, and empty where there is none.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/id\" }\n    },\n    \"place\": {\n      \"description\": \"The place of the planning run or the agent that proposed it, or null where none did.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"at\": { \"description\": \"When it was proposed.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"elaboration\": \"4e6a8c0b2d4f6a8c1e3b5d7f9a0c2e4b\",\n      \"subject\": \"Which acts a member signs, and with which key\",\n      \"intents\": [\"members-sign-every-act@5e6f7a8b9c0d\"],\n      \"kind\": \"elaboration\",\n      \"based_on\": [],\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"at\": \"2026-12-10T10:00:00Z\"\n    },\n    {\n      \"elaboration\": \"9c978ff430463f2084c97610d0463ce5\",\n      \"subject\": \"Refunds reach the buyer\",\n      \"intents\": [\"refunds-reach-the-buyer@51f7d3e8a2c6\"],\n      \"kind\": \"research\",\n      \"based_on\": [],\n      \"place\": null,\n      \"at\": \"2026-12-27T09:00:00Z\"\n    },\n    {\n      \"elaboration\": \"f2852deb9772e669914954a14e171790\",\n      \"subject\": \"Who checks a refund, and when\",\n      \"intents\": [\n        \"refunds-reach-the-buyer@51f7d3e8a2c6\",\n        \"checkout-in-under-a-minute@7c41d0e2a9b3\"\n      ],\n      \"kind\": \"ruling\",\n      \"based_on\": [\"9c978ff430463f2084c97610d0463ce5\", \"4e6a8c0b2d4f6a8c1e3b5d7f9a0c2e4b\"],\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"at\": \"2026-12-28T09:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ElaborationRenamed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An elaboration renamed\",\n  \"description\": \"A member gave an elaboration another name. It carries no signature: nothing starts by it and nothing merges, and a member can undo it.\",\n  \"x-permission\": \"rollway.plan\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"elaboration\", \"subject\", \"by\", \"at\"],\n  \"properties\": {\n    \"elaboration\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"subject\": {\n      \"description\": \"Its name from now on, in one line, as `subject` of `v1.ElaborationProposed` is.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 80,\n      \"pattern\": \"^[^\\\\r\\\\n]+$\"\n    },\n    \"by\": {\n      \"description\": \"The member who renamed it, by their id.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"at\": { \"description\": \"When it was renamed.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"elaboration\": \"4e6a8c0b2d4f6a8c1e3b5d7f9a0c2e4b\",\n      \"subject\": \"Which acts a member signs, and what a page says of them\",\n      \"by\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n      \"at\": \"2026-12-16T09:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ElaborationSignalsRead",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An elaboration's new words left as read\",\n  \"description\": \"A member left new words of an elaboration as read. The words stay with the elaboration, count as new no more, and start nothing. It carries no signature: nothing starts by it and nothing merges.\",\n  \"x-permission\": \"rollway.plan\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"elaboration\",\n    \"signals\",\n    \"by\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"elaboration\": {\n      \"$ref\": \"shared.schema.json#/$defs/id\"\n    },\n    \"signals\": {\n      \"description\": \"The signals whose words the member left, each as `<key>#<n>`, one or more, no two the same.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": {\n        \"type\": \"string\",\n        \"minLength\": 1\n      }\n    },\n    \"by\": {\n      \"description\": \"The member who left them, by their id.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"at\": {\n      \"description\": \"When they were left.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"elaboration\": \"4e6a8c0b2d4f6a8c1e3b5d7f9a0c2e4b\",\n      \"signals\": [\n        \"palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\"\n      ],\n      \"by\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n      \"at\": \"2026-12-18T09:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ElaborationStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An elaboration started\",\n  \"description\": \"An elaboration started in flume's place: read from the place's launch in flume's store of the drive. A start ends the one before it. Rollway takes a start only where its cause is what opened the elaboration last, so a computer that comes back late with an older launch starts nothing.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"elaboration\", \"cause\", \"launch\", \"place\", \"at\", \"seq\"],\n  \"properties\": {\n    \"elaboration\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"cause\": {\n      \"description\": \"The member's act that the start rests on, by the tag `type`. `yes`: the newest yes for this elaboration, with no end after it and nothing started by it yet. `intent`: the accept of an intent, for the intent's first elaboration, whose id is worked out from the intent's name and which has no start, no end and no yes of its own. `send`: a member sent notes, or sent a proposal back, which opens a closed elaboration again. It counts only where the elaboration's newest event among its yeses, starts and ends is an end, and the entry is above that end's `boom_entry`.\",\n      \"oneOf\": [\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"type\", \"act\"],\n          \"properties\": {\n            \"type\": { \"const\": \"yes\" },\n            \"act\": {\n              \"description\": \"The yes, by the SHA-256 of the signed bytes of its `v1.ElaborationAnswered`, in 64 lowercase hexadecimal digits.\",\n              \"type\": \"string\",\n              \"pattern\": \"^[0-9a-f]{64}$\"\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"type\", \"intent\"],\n          \"properties\": {\n            \"type\": { \"const\": \"intent\" },\n            \"intent\": {\n              \"description\": \"The intent that was accepted, by its version.\",\n              \"$ref\": \"shared.schema.json#/$defs/record\"\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"type\", \"entry\"],\n          \"properties\": {\n            \"type\": { \"const\": \"send\" },\n            \"entry\": {\n              \"description\": \"The entry of Boom's log in which the member sent it.\",\n              \"type\": \"integer\",\n              \"minimum\": 1,\n              \"maximum\": 9007199254740991\n            }\n          }\n        }\n      ]\n    },\n    \"launch\": {\n      \"description\": \"The launch that runs it, whose id is made from the cause.\",\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"place\": {\n      \"description\": \"flume's place that runs it.\",\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"at\": { \"description\": \"When it started.\", \"$ref\": \"shared.schema.json#/$defs/time\" },\n    \"seq\": {\n      \"description\": \"The number in flume's store of the drive of the place's launch, its `PlaceLaunched`, that the start was read from.\",\n      \"$ref\": \"shared.schema.json#/$defs/seq\"\n    }\n  },\n  \"examples\": [\n    {\n      \"elaboration\": \"4e6a8c0b2d4f6a8c1e3b5d7f9a0c2e4b\",\n      \"cause\": {\n        \"type\": \"yes\",\n        \"act\": \"fe0633bc9c9564fe5f526a9dc2ae1845c218366c76f0f831871b31fa2691ea38\"\n      },\n      \"launch\": \"lch-d042409958877c573c55b4790a7bee29\",\n      \"place\": \"6ead3efd7912a3fe41d808ae5b985226\",\n      \"at\": \"2026-12-10T10:06:00Z\",\n      \"seq\": 12\n    },\n    {\n      \"elaboration\": \"9c978ff430463f2084c97610d0463ce5\",\n      \"cause\": { \"type\": \"intent\", \"intent\": \"refunds-reach-the-buyer@51f7d3e8a2c6\" },\n      \"launch\": \"lch-e6ba5e5a62452ca753d075e043efb54d\",\n      \"place\": \"2c56bd251b61be155c0cb09570c3d2db\",\n      \"at\": \"2026-12-27T09:01:00Z\",\n      \"seq\": 140\n    },\n    {\n      \"elaboration\": \"9c978ff430463f2084c97610d0463ce5\",\n      \"cause\": { \"type\": \"send\", \"entry\": 10555 },\n      \"launch\": \"lch-cf7779aa1b6e28f0a6ef0367ef0c7fdf\",\n      \"place\": \"6e919df69c72bdc9b24520ad356ef644\",\n      \"at\": \"2026-12-28T10:00:00Z\",\n      \"seq\": 171\n    }\n  ]\n}\n",
        ),
        (
            "IntentJoined",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An intent joined an elaboration\",\n  \"description\": \"An intent joined an elaboration, which covers it from now on. It carries no signature: nothing starts by it and nothing merges, and a member can undo it.\",\n  \"x-permission\": \"rollway.plan\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"elaboration\", \"intent\", \"by\", \"at\"],\n  \"properties\": {\n    \"elaboration\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"intent\": {\n      \"description\": \"The intent, by its version.\",\n      \"$ref\": \"shared.schema.json#/$defs/record\"\n    },\n    \"by\": {\n      \"description\": \"The member who added it, by their id, or null where no member did.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"at\": { \"description\": \"When it joined.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"elaboration\": \"4e6a8c0b2d4f6a8c1e3b5d7f9a0c2e4b\",\n      \"intent\": \"a-page-says-who-signed@2c4e6a8b0d1f\",\n      \"by\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n      \"at\": \"2026-12-16T09:05:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "IntentLeft",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An intent left an elaboration\",\n  \"description\": \"An intent left an elaboration: a member took it off, or the intent was rejected. An intent that a member leaves out before the yes leaves before that yes. Rollway refuses a member who takes off the last one. Where the last one was rejected, the elaboration ends by `v1.ElaborationEnded` with `intents`. It carries no signature: nothing starts by it and nothing merges, and a member can undo it.\",\n  \"x-permission\": \"rollway.plan\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"elaboration\", \"intent\", \"by\", \"at\"],\n  \"properties\": {\n    \"elaboration\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"intent\": {\n      \"description\": \"The intent, by its name and version, as the elaboration holds it: Rollway refuses one at another version.\",\n      \"$ref\": \"shared.schema.json#/$defs/record\"\n    },\n    \"by\": {\n      \"description\": \"The member who took it off, by their id, or null where it left because a member rejected the intent.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"at\": { \"description\": \"When it left.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"elaboration\": \"f2852deb9772e669914954a14e171790\",\n      \"intent\": \"checkout-in-under-a-minute@7c41d0e2a9b3\",\n      \"by\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n      \"at\": \"2026-12-28T09:30:00Z\"\n    },\n    {\n      \"elaboration\": \"f2852deb9772e669914954a14e171790\",\n      \"intent\": \"refunds-reach-the-buyer@51f7d3e8a2c6\",\n      \"by\": null,\n      \"at\": \"2026-12-28T12:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "IntentOwnerSet",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An intent's owner set\",\n  \"description\": \"A member handed an intent on to a member or to nobody. An intent with no such event has the owner that its maker gives it, and an owner who left the account counts as nobody, with no event. It carries no signature: nothing starts by it and nothing merges, and a member can undo it.\",\n  \"x-permission\": \"boomdrive.rail.assign\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"intent\",\n    \"owner\",\n    \"by\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"intent\": {\n      \"description\": \"The intent, by its name with no version, since the owner stays when its words change.\",\n      \"type\": \"string\",\n      \"maxLength\": 300,\n      \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n    },\n    \"owner\": {\n      \"description\": \"The member who owns the intent from now on, by their id, or null for nobody.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"by\": {\n      \"description\": \"The member who handed it on, by their id.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"at\": {\n      \"description\": \"When it was handed on.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"intent\": \"checkout-in-under-a-minute\",\n      \"owner\": \"mbr-4f1c2d3e-5a6b-4c7d-8e9f-0a1b2c3d4e5f\",\n      \"by\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n      \"at\": \"2026-12-18T09:30:00Z\"\n    },\n    {\n      \"intent\": \"refunds-reach-the-buyer\",\n      \"owner\": null,\n      \"by\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n      \"at\": \"2026-12-18T09:31:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MilestoneReached",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A milestone reached\",\n  \"description\": \"Each target of a milestone was met at one moment, so it was reached, once and for good. The one that starts the drive's work writes it. Rollway takes it only where the ids of `targets` are exactly those of the targets that the milestone has at that moment, each with the same claim by name and the same channel or installation. The claim's version can be a newer one.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"milestone\", \"targets\", \"at\"],\n  \"properties\": {\n    \"milestone\": { \"description\": \"The milestone.\", \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"targets\": {\n      \"description\": \"Its targets, whole, each claim at the version that it was reached with.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/target\" }\n    },\n    \"at\": { \"description\": \"When it was reached.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"milestone\": \"905e8932a3a2bceee105fad78d40e5bf\",\n      \"targets\": [\n        {\n          \"type\": \"channel\",\n          \"id\": \"c14f101e379d267e64889aee85248c20\",\n          \"claim\": \"each-screen-has-a-title@9f8e7d6c5b4a\",\n          \"repository\": \"acme/client\",\n          \"component\": \"client\",\n          \"channel\": \"beta\"\n        },\n        {\n          \"type\": \"installation\",\n          \"id\": \"0aeabda8bbfb5b845a2a303a15022a36\",\n          \"claim\": \"each-screen-has-a-title@9f8e7d6c5b4a\",\n          \"repository\": \"acme/client\",\n          \"component\": \"client\",\n          \"installation\": \"app-store\"\n        }\n      ],\n      \"at\": \"2026-12-15T09:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MilestoneTargetEnded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A milestone's target in words ended\",\n  \"description\": \"The member that a target in words names ended it, by their signed word. Rollway refuses it from anybody else. Nothing else ends such a target, and a target that names a claim is met by what runs, with no event. It is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.\",\n  \"x-permission\": \"rollway.answer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"format\",\n    \"act\",\n    \"drive\",\n    \"milestone\",\n    \"target\",\n    \"milestones_hash\",\n    \"words\",\n    \"read_up_to\",\n    \"signers_last_act\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"format\": {\n      \"description\": \"The form of the signed act, with its version.\",\n      \"const\": \"rollway-act/1\"\n    },\n    \"act\": {\n      \"description\": \"Which act it is: the event's name without its version, so that the bytes of one act are never those of another.\",\n      \"const\": \"MilestoneTargetEnded\"\n    },\n    \"drive\": { \"$ref\": \"shared.schema.json#/$defs/drive\" },\n    \"milestone\": { \"description\": \"The milestone.\", \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"target\": {\n      \"description\": \"The target in words, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/id\"\n    },\n    \"milestones_hash\": { \"$ref\": \"shared.schema.json#/$defs/milestones_hash\" },\n    \"words\": {\n      \"description\": \"What the member adds, empty where they add nothing.\",\n      \"$ref\": \"shared.schema.json#/$defs/words\"\n    },\n    \"read_up_to\": { \"$ref\": \"shared.schema.json#/$defs/read_up_to\" },\n    \"signers_last_act\": {\n      \"description\": \"The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"signature\": { \"$ref\": \"shared.schema.json#/$defs/act_signature\" },\n    \"at\": { \"description\": \"When it was ended.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"MilestoneTargetEnded\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"milestone\": \"b10491eacae080e350872a78c41be5b5\",\n      \"target\": \"6043d162c5152d48a587961a93fbc5ff\",\n      \"milestones_hash\": \"2a60da8718f47848e2c1baa7298a4f810bc2166749914bf05447402dfd815f89\",\n      \"words\": \"\",\n      \"read_up_to\": {\n        \"number\": 23,\n        \"head\": \"156633f9c929cfdfa9ddce68726f0da40635df22a7cde9d8221a9cfecc411cf7\"\n      },\n      \"signers_last_act\": \"a9fb2764daad7edb3724412d90a474129ac8b7142f603e56e6c4983bc384a20b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEB+oLpvwaXRZ35cuZ+zCzlU37iSoVhPO6rYr1yVxLl5Ig2jfp9f8ggc7VERoq\\nQFP9yel3cI9V9WAFXhF6oCia4M\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T09:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MilestonesChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"The milestones changed\",\n  \"description\": \"A member changed the drive's milestones by one change or more, with one signature. The changes apply in their order, and all of them or none. An act on milestones that changed after the member read them is refused, since `milestones_hash` is then another. It is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.\",\n  \"x-permission\": \"rollway.plan\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"format\",\n    \"act\",\n    \"drive\",\n    \"milestones_hash\",\n    \"changes\",\n    \"read_up_to\",\n    \"signers_last_act\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"format\": {\n      \"description\": \"The form of the signed act, with its version.\",\n      \"const\": \"rollway-act/1\"\n    },\n    \"act\": {\n      \"description\": \"Which act it is: the event's name without its version, so that the bytes of one act are never those of another.\",\n      \"const\": \"MilestonesChanged\"\n    },\n    \"drive\": { \"$ref\": \"shared.schema.json#/$defs/drive\" },\n    \"milestones_hash\": { \"$ref\": \"shared.schema.json#/$defs/milestones_hash\" },\n    \"changes\": {\n      \"description\": \"The changes, one or more, in the order in which they apply, by the tag `act`: `make` a milestone, `describe` one with another name or sentence, `add-target` and `remove-target`, which Rollway refuses on a milestone that was reached, `move` one in the drive's order, or `drop` one.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": {\n        \"oneOf\": [\n          {\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"required\": [\"act\", \"milestone\", \"after\"],\n            \"properties\": {\n              \"act\": { \"const\": \"make\" },\n              \"milestone\": { \"$ref\": \"shared.schema.json#/$defs/milestone\" },\n              \"after\": {\n                \"description\": \"The milestone that it stands after in the drive's order, or null for the first place.\",\n                \"type\": [\"string\", \"null\"],\n                \"pattern\": \"^[0-9a-f]{32}$\"\n              }\n            }\n          },\n          {\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"required\": [\"act\", \"milestone\", \"name\", \"says\"],\n            \"properties\": {\n              \"act\": { \"const\": \"describe\" },\n              \"milestone\": {\n                \"description\": \"The milestone.\",\n                \"$ref\": \"shared.schema.json#/$defs/id\"\n              },\n              \"name\": {\n                \"description\": \"Its name from now on, in kebab case.\",\n                \"$ref\": \"shared.schema.json#/$defs/name\"\n              },\n              \"says\": {\n                \"description\": \"What it is from now on, in one sentence.\",\n                \"type\": \"string\",\n                \"minLength\": 1,\n                \"maxLength\": 200,\n                \"pattern\": \"^[^\\\\r\\\\n]+$\"\n              }\n            }\n          },\n          {\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"required\": [\"act\", \"milestone\", \"target\"],\n            \"properties\": {\n              \"act\": { \"const\": \"add-target\" },\n              \"milestone\": {\n                \"description\": \"The milestone.\",\n                \"$ref\": \"shared.schema.json#/$defs/id\"\n              },\n              \"target\": { \"$ref\": \"shared.schema.json#/$defs/target\" }\n            }\n          },\n          {\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"required\": [\"act\", \"milestone\", \"target\"],\n            \"properties\": {\n              \"act\": { \"const\": \"remove-target\" },\n              \"milestone\": {\n                \"description\": \"The milestone.\",\n                \"$ref\": \"shared.schema.json#/$defs/id\"\n              },\n              \"target\": {\n                \"description\": \"The target, by its id.\",\n                \"$ref\": \"shared.schema.json#/$defs/id\"\n              }\n            }\n          },\n          {\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"required\": [\"act\", \"milestone\", \"after\"],\n            \"properties\": {\n              \"act\": { \"const\": \"move\" },\n              \"milestone\": {\n                \"description\": \"The milestone.\",\n                \"$ref\": \"shared.schema.json#/$defs/id\"\n              },\n              \"after\": {\n                \"description\": \"The milestone that it now stands after, or null for the first place.\",\n                \"type\": [\"string\", \"null\"],\n                \"pattern\": \"^[0-9a-f]{32}$\"\n              }\n            }\n          },\n          {\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"required\": [\"act\", \"milestone\"],\n            \"properties\": {\n              \"act\": { \"const\": \"drop\" },\n              \"milestone\": {\n                \"description\": \"The milestone.\",\n                \"$ref\": \"shared.schema.json#/$defs/id\"\n              }\n            }\n          }\n        ]\n      }\n    },\n    \"read_up_to\": { \"$ref\": \"shared.schema.json#/$defs/read_up_to\" },\n    \"signers_last_act\": {\n      \"description\": \"The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"signature\": { \"$ref\": \"shared.schema.json#/$defs/act_signature\" },\n    \"at\": { \"description\": \"When they were changed.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"MilestonesChanged\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"milestones_hash\": \"15ba5b0a7b6e9aa000da030ee7ae4e5b1cedf429caf2159f81f47735c0ae7fed\",\n      \"changes\": [\n        {\n          \"act\": \"make\",\n          \"milestone\": {\n            \"milestone\": \"b10491eacae080e350872a78c41be5b5\",\n            \"name\": \"sign-in-with-a-code\",\n            \"says\": \"A person can use a code.\",\n            \"targets\": [\n              {\n                \"type\": \"channel\",\n                \"id\": \"02312da9f253379e153b7b6b4e010e65\",\n                \"claim\": \"a-person-signs-in-with-a-code@1f0c2b3a4d5e\",\n                \"repository\": \"acme/client\",\n                \"component\": \"client\",\n                \"channel\": \"stable\"\n              },\n              {\n                \"type\": \"installation\",\n                \"id\": \"30f7c794fd62023d5d329e870c38523a\",\n                \"claim\": \"a-code-is-sent-within-a-minute@5d0c1e2f3a4b\",\n                \"repository\": \"acme/api\",\n                \"component\": \"api\",\n                \"installation\": \"production\"\n              },\n              {\n                \"type\": \"words\",\n                \"id\": \"6043d162c5152d48a587961a93fbc5ff\",\n                \"words\": \"The sender's address is confirmed.\",\n                \"by\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\"\n              }\n            ]\n          },\n          \"after\": null\n        },\n        {\n          \"act\": \"make\",\n          \"milestone\": {\n            \"milestone\": \"25b02783336ec4650a5810abcb7ec641\",\n            \"name\": \"receipts-at-once\",\n            \"says\": \"A receipt comes at once.\",\n            \"targets\": [\n              {\n                \"type\": \"installation\",\n                \"id\": \"76353e148dd455a08f2d1fed6f0f36ca\",\n                \"claim\": \"a-receipt-comes-within-a-minute@3c4d5e6f7a8b\",\n                \"repository\": \"acme/api\",\n                \"component\": \"api\",\n                \"installation\": \"production\"\n              }\n            ]\n          },\n          \"after\": \"b10491eacae080e350872a78c41be5b5\"\n        },\n        {\n          \"act\": \"make\",\n          \"milestone\": {\n            \"milestone\": \"905e8932a3a2bceee105fad78d40e5bf\",\n            \"name\": \"titles-on-each-screen\",\n            \"says\": \"Each screen says what it is.\",\n            \"targets\": [\n              {\n                \"type\": \"channel\",\n                \"id\": \"c14f101e379d267e64889aee85248c20\",\n                \"claim\": \"each-screen-has-a-title@0a1b2c3d4e5f\",\n                \"repository\": \"acme/client\",\n                \"component\": \"client\",\n                \"channel\": \"beta\"\n              }\n            ]\n          },\n          \"after\": \"25b02783336ec4650a5810abcb7ec641\"\n        }\n      ],\n      \"read_up_to\": {\n        \"number\": 21,\n        \"head\": \"c67c50ed106d3fb250ed539784ef8e7e5762f44e6e3fb53a1859c39724bf7478\"\n      },\n      \"signers_last_act\": \"d7413fd8869f5e58e273c9ad99d9b9c8046faa1afbf7d6baed8f05454e550d8a\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEBQdO2Tx6uyaQMHT6ud7fiomJ1FToLwlL+918Bv2sZ2ZifuRXoGJUoHazvMI5\\no4zZi46yJADKyO8VheHnFdjPgK\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T09:00:00Z\"\n    },\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"MilestonesChanged\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"milestones_hash\": \"dabb9c9725f41cf114a015519b123cf2c0e0eb282507d1fceaef2663b134f647\",\n      \"changes\": [\n        {\n          \"act\": \"describe\",\n          \"milestone\": \"b10491eacae080e350872a78c41be5b5\",\n          \"name\": \"sign-in-by-code\",\n          \"says\": \"A person signs in with a code.\"\n        },\n        {\n          \"act\": \"add-target\",\n          \"milestone\": \"905e8932a3a2bceee105fad78d40e5bf\",\n          \"target\": {\n            \"type\": \"installation\",\n            \"id\": \"0aeabda8bbfb5b845a2a303a15022a36\",\n            \"claim\": \"each-screen-has-a-title@0a1b2c3d4e5f\",\n            \"repository\": \"acme/client\",\n            \"component\": \"client\",\n            \"installation\": \"app-store\"\n          }\n        },\n        {\n          \"act\": \"remove-target\",\n          \"milestone\": \"b10491eacae080e350872a78c41be5b5\",\n          \"target\": \"30f7c794fd62023d5d329e870c38523a\"\n        },\n        { \"act\": \"move\", \"milestone\": \"905e8932a3a2bceee105fad78d40e5bf\", \"after\": null },\n        { \"act\": \"drop\", \"milestone\": \"25b02783336ec4650a5810abcb7ec641\" }\n      ],\n      \"read_up_to\": {\n        \"number\": 22,\n        \"head\": \"dc673845561c3356b5a8ab93fa5e137ca890cf5e9023823285dd8d02b5c1ed08\"\n      },\n      \"signers_last_act\": \"d6281db3f92fbd247c2f0d5a659d8f1452b718e32d7df14eda0cc06417f090a6\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEATaD52yHbJO83CPbSR3GGBWutcfF93cVTEpQ7yI+gcyzssIurtlug42TwtHQ\\nb5/yQewI0FIkaL3TeCUM8TFVkN\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T09:10:00Z\"\n    },\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"MilestonesChanged\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"milestones_hash\": \"3bb053e02cf15ccb847462ae87846303b58bfa46e8f9b8933ecabdc7d2ca3d4c\",\n      \"changes\": [\n        { \"act\": \"move\", \"milestone\": \"b10491eacae080e350872a78c41be5b5\", \"after\": null }\n      ],\n      \"read_up_to\": {\n        \"number\": 25,\n        \"head\": \"6445b784e08b42c1d4fa7fa4b6500e7fbeb416a84d7280aa9a984441051d61e1\"\n      },\n      \"signers_last_act\": \"28b799010c8c449e73deac27d4b5a5595514466ca2ba57c885907e52574a1c7f\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEAZUzmOt8p5FCQXKIlGGCDy49PJJdHDQmpj5r6PVJVVJAKscRAUtb54vdCnHz\\nhqaJwCfHDwyRuBnAwgWjakGxIN\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-15T10:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ProposalAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A proposal answered\",\n  \"description\": \"A member answered a whole proposal, signed by their key: approved it, sent it back or dropped it, having read its changes up to the number it names. A yes names each unit it makes or changes with the claims the unit makes hold, each by its version. An answer to a proposal that changed after the member read it is refused, whichever part the change touched, since `proposal_hash` is then another. It is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.\",\n  \"x-permission\": \"rollway.answer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"format\",\n    \"act\",\n    \"drive\",\n    \"proposal\",\n    \"proposal_hash\",\n    \"answer\",\n    \"changes\",\n    \"units\",\n    \"notes\",\n    \"read_up_to\",\n    \"signers_last_act\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"format\": {\n      \"description\": \"The form of the signed act, with its version.\",\n      \"const\": \"rollway-act/1\"\n    },\n    \"act\": {\n      \"description\": \"Which act it is: the event's name without its version, so that the bytes of one act are never those of another.\",\n      \"const\": \"ProposalAnswered\"\n    },\n    \"drive\": { \"$ref\": \"shared.schema.json#/$defs/drive\" },\n    \"proposal\": {\n      \"description\": \"The proposal that it answers.\",\n      \"$ref\": \"shared.schema.json#/$defs/id\"\n    },\n    \"proposal_hash\": { \"$ref\": \"shared.schema.json#/$defs/proposal_hash\" },\n    \"answer\": { \"$ref\": \"shared.schema.json#/$defs/answer\" },\n    \"changes\": {\n      \"description\": \"The number of the last change the member read, or 0 for none.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"units\": {\n      \"description\": \"Each unit the yes makes or changes, with the claims it makes hold; empty for a send back or a drop.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/answered_unit\" }\n    },\n    \"notes\": {\n      \"description\": \"The member's notes, empty where they wrote none.\",\n      \"$ref\": \"shared.schema.json#/$defs/words\"\n    },\n    \"read_up_to\": { \"$ref\": \"shared.schema.json#/$defs/read_up_to\" },\n    \"signers_last_act\": {\n      \"description\": \"The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"signature\": { \"$ref\": \"shared.schema.json#/$defs/act_signature\" },\n    \"at\": { \"description\": \"When it was answered.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"ProposalAnswered\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"proposal\": \"89f0cad36ea1fe11fd97be48c0be6a84\",\n      \"proposal_hash\": \"172607ebe63721e5c249a8f8ae272c5400e7ef4c56af1257de78b6884b99539c\",\n      \"answer\": \"approved\",\n      \"changes\": 1,\n      \"units\": [\n        {\n          \"unit\": \"554bbe2532433dc4b4c79ab0d4fa6780\",\n          \"claims\": [\"an-export-holds-one-row-for-each-line@3f1c7a9e5b20\"]\n        },\n        {\n          \"unit\": \"c03bb9317777ad1c77de97aebe4b6ce5\",\n          \"claims\": [\"an-export-names-each-column@8d2e4b6a0c17\"]\n        },\n        { \"unit\": \"0da36c53606008af74355ed27a3d33a7\", \"claims\": [] },\n        { \"unit\": \"65f92dbf610eeb7edd9da14bf4580e10\", \"claims\": [] }\n      ],\n      \"notes\": \"\",\n      \"read_up_to\": {\n        \"number\": 39,\n        \"head\": \"c9df930e490f763e25f09052eb7f80b39c40005e2c7863bd16f08cc2f7861178\"\n      },\n      \"signers_last_act\": \"144ebda9b2a7b626ba6ba8f2d78871fdaef1693fb7a5883b5f3a39d7d1cc1180\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEBGR4AuTMdxDSFymQx3qtGJPwrmBkaymyDlqf4DxSLZUgdTGejY3/1Mi+LtJC\\n88Y/qm/yLkUsFQ3CXQ/IiEulQD\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-24T08:58:00Z\"\n    },\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"ProposalAnswered\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"proposal\": \"2fd9179810631d97511d5664a8befe75\",\n      \"proposal_hash\": \"448f515bcb8a7bb68ee8888b8aa6197bd5cc701a39d19f16f4bde78cbc7a92fe\",\n      \"answer\": \"sent-back\",\n      \"changes\": 0,\n      \"units\": [],\n      \"notes\": \"Fix the header in the same unit.\",\n      \"read_up_to\": {\n        \"number\": 40,\n        \"head\": \"f399a2ea0b04022e108b92f7929afe6b6c4f5571af8921da86b24059bb43df0f\"\n      },\n      \"signers_last_act\": \"f8621aacb00b4833fbe99ed12a46fbe825e487b45bcf56b4a646daea140da418\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEC+Vmx8jC0/MvE1crUzVpK9UguSWS2MeI3mVjG3vLvXtnZ1ILiCYWnlCXGU7c\\nebzajqaN0BHK4LHH1+uXgItXkI\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-24T09:10:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ProposalChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A proposal changed\",\n  \"description\": \"A member or an agent changed a proposal that waits for an answer, by one act. A member's change carries their signature and no place. An agent's carries its place, and its `signature` and `signers_last_act` are null; it names the proposal by its hash, and how far the agent had read, as a member's does. A change of a proposal that changed after its maker read it is refused, since `proposal_hash` is then another. A member's change is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.\",\n  \"x-permission\": \"rollway.propose\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"format\",\n    \"act\",\n    \"drive\",\n    \"proposal\",\n    \"proposal_hash\",\n    \"number\",\n    \"change\",\n    \"place\",\n    \"read_up_to\",\n    \"signers_last_act\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"format\": {\n      \"description\": \"The form of the signed act, with its version.\",\n      \"const\": \"rollway-act/1\"\n    },\n    \"act\": {\n      \"description\": \"Which act it is: the event's name without its version, so that the bytes of one act are never those of another.\",\n      \"const\": \"ProposalChanged\"\n    },\n    \"drive\": { \"$ref\": \"shared.schema.json#/$defs/drive\" },\n    \"proposal\": {\n      \"description\": \"The proposal that it changes.\",\n      \"$ref\": \"shared.schema.json#/$defs/id\"\n    },\n    \"proposal_hash\": { \"$ref\": \"shared.schema.json#/$defs/proposal_hash\" },\n    \"number\": {\n      \"description\": \"The change's number, from 1 in the proposal's order.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"change\": { \"$ref\": \"shared.schema.json#/$defs/change\" },\n    \"place\": {\n      \"description\": \"The place of the agent that made the change, by its id in flume's store, or null where a member made it.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"read_up_to\": { \"$ref\": \"shared.schema.json#/$defs/read_up_to\" },\n    \"signers_last_act\": {\n      \"description\": \"The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first, and for an agent's change.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"signature\": {\n      \"description\": \"The member's signature, as `shared.schema.json#/$defs/act_signature` gives it, where a member made the change, or null where an agent made it.\",\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 4000,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n[A-Za-z0-9+/=\\n]+\\n-----END SSH SIGNATURE-----\\n?$\"\n    },\n    \"at\": { \"description\": \"When it was made.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"ProposalChanged\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"proposal\": \"89f0cad36ea1fe11fd97be48c0be6a84\",\n      \"proposal_hash\": \"2dfb892c8432714fda05be59b6cda608deb611f8bb03e77724ff72085c1857eb\",\n      \"number\": 1,\n      \"change\": { \"act\": \"points\", \"unit\": \"c03bb9317777ad1c77de97aebe4b6ce5\", \"points\": 2 },\n      \"place\": null,\n      \"read_up_to\": {\n        \"number\": 38,\n        \"head\": \"fdd49a2e440ba6d61b3c14a716d9fbcd3160940e782f4fc4778fb914dc14452c\"\n      },\n      \"signers_last_act\": null,\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAECWDh5aYTU7jVgCKIk1xLjwzXpbr98cZVemB3PvGLTrx8wkLcbTKejuQKzKRb\\n34v3fihTissEIMljU4Ca7wZecE\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-24T08:55:00Z\"\n    },\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"ProposalChanged\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"proposal\": \"89f0cad36ea1fe11fd97be48c0be6a84\",\n      \"proposal_hash\": \"172607ebe63721e5c249a8f8ae272c5400e7ef4c56af1257de78b6884b99539c\",\n      \"number\": 2,\n      \"change\": {\n        \"act\": \"add\",\n        \"unit\": {\n          \"id\": \"6c15caa7f5cbda3e908bf66b8347e6ca\",\n          \"repository\": \"acme/site\",\n          \"bolt\": \"a2fd697b8fc88845934e3ac225cbf08d\",\n          \"name\": \"show-the-date\",\n          \"kind\": \"change\",\n          \"words\": \"Show when each export was made.\",\n          \"points\": 1,\n          \"claims\": [],\n          \"waits\": [{ \"type\": \"merged\", \"unit\": \"554bbe2532433dc4b4c79ab0d4fa6780\" }]\n        }\n      },\n      \"place\": \"c2498615d2f47c625219c26200f608c1\",\n      \"read_up_to\": {\n        \"number\": 39,\n        \"head\": \"c9df930e490f763e25f09052eb7f80b39c40005e2c7863bd16f08cc2f7861178\"\n      },\n      \"signers_last_act\": null,\n      \"signature\": null,\n      \"at\": \"2026-12-24T08:57:00Z\"\n    },\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"ProposalChanged\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"proposal\": \"5af3edf50f8d495d4442969063410e6e\",\n      \"proposal_hash\": \"89ddd302a484d136023d59a87ac398ab6063def10ce15eae95b6f4bd8e73d90f\",\n      \"number\": 1,\n      \"change\": {\n        \"act\": \"waits\",\n        \"unit\": \"71ae6715148aeb8b7325e9144fe673d2\",\n        \"waits\": [\n          {\n            \"type\": \"installation\",\n            \"unit\": \"ff6876beda40a049a95688115890ae75\",\n            \"repository\": \"acme/api\",\n            \"component\": \"api\",\n            \"installation\": \"production\",\n            \"soak_seconds\": null\n          }\n        ]\n      },\n      \"place\": \"aceb977ec82994ff5343cef7f3b69cd2\",\n      \"read_up_to\": {\n        \"number\": 60,\n        \"head\": \"b6497014f465676f17e6fb35f491234354cebc4ec854157634d225926936abab\"\n      },\n      \"signers_last_act\": null,\n      \"signature\": null,\n      \"at\": \"2026-12-29T09:05:00Z\"\n    },\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"ProposalChanged\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"proposal\": \"5af3edf50f8d495d4442969063410e6e\",\n      \"proposal_hash\": \"157d9782e7175f7e9b0953cb9cb6e18deb901e967a840cb30df23634cfba5cda\",\n      \"number\": 2,\n      \"change\": {\n        \"act\": \"no-work\",\n        \"no_work\": [\n          {\n            \"repository\": \"acme/api\",\n            \"claim\": \"a-receipt-comes-within-a-minute@3c4d5e6f7a8b\",\n            \"why\": \"The queue already sends each receipt at once.\",\n            \"looked_at\": {\n              \"revision\": \"4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c\",\n              \"paths\": [\"src/mail/queue.ts\"]\n            }\n          },\n          {\n            \"repository\": \"acme/client\",\n            \"claim\": \"each-screen-has-a-title@0a1b2c3d4e5f\",\n            \"why\": \"The client has no screen without a title.\",\n            \"looked_at\": {\n              \"revision\": \"8d1e07b3c4f5a6978869504132b3c4d5e6f70819\",\n              \"paths\": [\"src/screens/index.ts\", \"src/screens/title.ts\"]\n            }\n          }\n        ]\n      },\n      \"place\": \"aceb977ec82994ff5343cef7f3b69cd2\",\n      \"read_up_to\": {\n        \"number\": 61,\n        \"head\": \"2d40a8cbba72597a2d36aeabdc41fd96836065c8b43005c08fd140a843ec8f41\"\n      },\n      \"signers_last_act\": null,\n      \"signature\": null,\n      \"at\": \"2026-12-29T09:06:00Z\"\n    },\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"ProposalChanged\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"proposal\": \"5af3edf50f8d495d4442969063410e6e\",\n      \"proposal_hash\": \"93bddbfa4e9c56e946d4e93f6433928d1c9cba53446ae52b68e5e84c433cb7c3\",\n      \"number\": 3,\n      \"change\": {\n        \"act\": \"milestones\",\n        \"milestones\": {\n          \"new\": [\n            {\n              \"milestone\": \"d27c6a0f4b8e1c3a5f7092b4d6e8fa1c\",\n              \"name\": \"codes-are-sent\",\n              \"says\": \"The server sends each code within a minute.\"\n            },\n            {\n              \"milestone\": \"b10491eacae080e350872a78c41be5b5\",\n              \"name\": \"sign-in-by-code\",\n              \"says\": \"A person signs in with a code.\"\n            }\n          ],\n          \"places\": [\n            {\n              \"type\": \"installation\",\n              \"claim\": \"a-code-is-sent-within-a-minute@5d0c1e2f3a4b\",\n              \"milestone\": \"d27c6a0f4b8e1c3a5f7092b4d6e8fa1c\",\n              \"target\": \"3eb54ccacdbfeaed8cddf43a78d3d24e\",\n              \"repository\": \"acme/api\",\n              \"component\": \"api\",\n              \"installation\": \"production\"\n            },\n            {\n              \"type\": \"channel\",\n              \"claim\": \"a-person-signs-in-with-a-code@1f0c2b3a4d5e\",\n              \"milestone\": \"b10491eacae080e350872a78c41be5b5\",\n              \"target\": \"a5a0980a82d25180c5c27179a6128bf4\",\n              \"repository\": \"acme/client\",\n              \"component\": \"client\",\n              \"channel\": \"stable\"\n            },\n            {\n              \"type\": \"installation\",\n              \"claim\": \"a-wrong-code-says-what-to-do@7a8b9c0d1e2f\",\n              \"milestone\": \"b10491eacae080e350872a78c41be5b5\",\n              \"target\": \"0ca18cef79c7a2d97375b6aa108e98b7\",\n              \"repository\": \"acme/client\",\n              \"component\": \"client\",\n              \"installation\": \"app-store\"\n            }\n          ]\n        }\n      },\n      \"place\": \"aceb977ec82994ff5343cef7f3b69cd2\",\n      \"read_up_to\": {\n        \"number\": 62,\n        \"head\": \"4323ba5fc0d88ad2cbf65fef1aa34bf680edd32f9484e726816e634c0bc23bfd\"\n      },\n      \"signers_last_act\": null,\n      \"signature\": null,\n      \"at\": \"2026-12-29T09:07:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ProposalMade",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A proposal made\",\n  \"description\": \"A planning run or an agent proposed a change to the plan: the repositories it covers, why each is due, each bolt it touches, new or open, and each unit it adds, changes, moves or drops, as it leaves them. It gives a reason for each claim that a repository needs no work for, and offers the claims that it plans their places in milestones. A yes approves these too. It waits for a member's answer.\",\n  \"x-permission\": \"rollway.propose\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"proposal\",\n    \"repositories\",\n    \"place\",\n    \"point\",\n    \"reasons\",\n    \"bolts\",\n    \"units\",\n    \"no_work\",\n    \"milestones\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"proposal\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"repositories\": {\n      \"description\": \"The repositories it covers, one or more.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/repository\" }\n    },\n    \"place\": {\n      \"description\": \"The place of the planning run or the agent that made it, or null where none did.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"point\": {\n      \"description\": \"How many events of Rollway's store it was made after.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"reasons\": {\n      \"description\": \"Why each repository is due.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/reason\" }\n    },\n    \"bolts\": {\n      \"description\": \"Each bolt it touches.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/bolt\" }\n    },\n    \"units\": {\n      \"description\": \"Each unit it touches.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/proposed_unit\" }\n    },\n    \"no_work\": {\n      \"description\": \"Why a claim needs no work in a repository that it covers, one for each such claim and repository, and empty where there is none. The reasons stand once the proposal has its yes, and not after a drop or a send back.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/no_work\" }\n    },\n    \"milestones\": { \"$ref\": \"shared.schema.json#/$defs/milestones\" },\n    \"at\": { \"description\": \"When it was made.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"proposal\": \"5d2c8e1f0a9b4c3d7e6f1a2b3c4d5e6f\",\n      \"repositories\": [\"acme/site\", \"boomdrivedev/timber\"],\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"point\": 41,\n      \"reasons\": [\n        { \"why\": \"not-holding\", \"link\": \"a-member-signs-every-act-with-a-passkey@0c1d2e3f4a5b\" },\n        { \"why\": \"asked\", \"link\": null }\n      ],\n      \"bolts\": [\n        {\n          \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n          \"repository\": \"acme/site\",\n          \"name\": \"a-member-signs-with-a-passkey\",\n          \"goal\": \"Every act a member signs is signed with their passkey.\",\n          \"new\": true\n        },\n        {\n          \"bolt\": \"2b4d6f8a0c1e3a5c7e9b1d3f5a7c9e0b\",\n          \"repository\": \"boomdrivedev/timber\",\n          \"name\": \"a-promotion-names-its-claims\",\n          \"goal\": \"A promotion names the claims it makes hold.\",\n          \"new\": true\n        }\n      ],\n      \"units\": [\n        {\n          \"does\": \"add\",\n          \"id\": \"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\",\n          \"repository\": \"acme/site\",\n          \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n          \"name\": \"the-page-signs-accept-with-the-passkey\",\n          \"kind\": \"change\",\n          \"words\": \"The page signs a member's accept with their passkey.\",\n          \"points\": 3,\n          \"claims\": [\"a-member-signs-every-act-with-a-passkey@0c1d2e3f4a5b\"],\n          \"waits\": []\n        },\n        {\n          \"does\": \"add\",\n          \"id\": \"9f1e2d3c4b5a69788796a5b4c3d2e1f0\",\n          \"repository\": \"acme/site\",\n          \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n          \"name\": \"send-back-and-drop-sign-the-same-way\",\n          \"kind\": \"change\",\n          \"words\": \"Send back and Drop sign as Accept does.\",\n          \"points\": 2,\n          \"claims\": [\"a-member-signs-every-act-with-a-passkey@0c1d2e3f4a5b\"],\n          \"waits\": [{ \"type\": \"merged\", \"unit\": \"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\" }]\n        },\n        {\n          \"does\": \"add\",\n          \"id\": \"1a3c5e7b9d0f2a4c6e8b1d3f5a7c9e2b\",\n          \"repository\": \"boomdrivedev/timber\",\n          \"bolt\": \"2b4d6f8a0c1e3a5c7e9b1d3f5a7c9e0b\",\n          \"name\": \"a-promotion-names-its-claims\",\n          \"kind\": \"change\",\n          \"words\": \"Each promotion names the claims its version makes hold.\",\n          \"points\": 5,\n          \"claims\": [\"a-promotion-names-its-claims@6a7b8c9d0e1f\"],\n          \"waits\": []\n        }\n      ],\n      \"no_work\": [],\n      \"milestones\": { \"new\": [], \"places\": [] },\n      \"at\": \"2026-12-10T09:00:00Z\"\n    },\n    {\n      \"proposal\": \"e1f2a3b4c5d6e7f8091a2b3c4d5e6f70\",\n      \"repositories\": [\"boomdrivedev/flume\"],\n      \"place\": null,\n      \"point\": 57,\n      \"reasons\": [{ \"why\": \"signal\", \"link\": \"https://github.com/boomdrivedev/flume/issues/12\" }],\n      \"bolts\": [],\n      \"units\": [\n        {\n          \"does\": \"add\",\n          \"id\": \"6b8d0f2a4c6e8b1d3f5a7c9e0b2d4f6a\",\n          \"repository\": \"boomdrivedev/flume\",\n          \"bolt\": null,\n          \"name\": \"move-to-the-next-version-of-its-parser\",\n          \"kind\": \"chore\",\n          \"words\": \"Move to the next version of its parser.\",\n          \"points\": 1,\n          \"claims\": [],\n          \"waits\": []\n        }\n      ],\n      \"no_work\": [],\n      \"milestones\": { \"new\": [], \"places\": [] },\n      \"at\": \"2026-12-10T09:05:00Z\"\n    },\n    {\n      \"proposal\": \"5af3edf50f8d495d4442969063410e6e\",\n      \"repositories\": [\"acme/api\", \"acme/client\"],\n      \"place\": \"aceb977ec82994ff5343cef7f3b69cd2\",\n      \"point\": 59,\n      \"reasons\": [\n        { \"why\": \"not-holding\", \"link\": \"a-code-is-sent-within-a-minute@5d0c1e2f3a4b\" },\n        { \"why\": \"milestone\", \"link\": \"b10491eacae080e350872a78c41be5b5\" }\n      ],\n      \"bolts\": [\n        {\n          \"bolt\": \"720769f60507535218cfec20b822a5aa\",\n          \"repository\": \"acme/api\",\n          \"name\": \"codes-are-sent\",\n          \"goal\": \"The server sends a code to sign in with.\",\n          \"new\": true\n        },\n        {\n          \"bolt\": \"4932d7dd30cbdcc2ac6985093e1718db\",\n          \"repository\": \"acme/client\",\n          \"name\": \"sign-in-by-code\",\n          \"goal\": \"A person signs in with a code.\",\n          \"new\": true\n        }\n      ],\n      \"units\": [\n        {\n          \"does\": \"add\",\n          \"id\": \"ff6876beda40a049a95688115890ae75\",\n          \"repository\": \"acme/api\",\n          \"bolt\": \"720769f60507535218cfec20b822a5aa\",\n          \"name\": \"send-the-code\",\n          \"kind\": \"change\",\n          \"words\": \"Send a code of six digits to the address.\",\n          \"points\": 3,\n          \"claims\": [\"a-code-is-sent-within-a-minute@5d0c1e2f3a4b\"],\n          \"waits\": []\n        },\n        {\n          \"does\": \"add\",\n          \"id\": \"71ae6715148aeb8b7325e9144fe673d2\",\n          \"repository\": \"acme/client\",\n          \"bolt\": \"4932d7dd30cbdcc2ac6985093e1718db\",\n          \"name\": \"the-client-signs-in-by-code\",\n          \"kind\": \"change\",\n          \"words\": \"Ask for the code, and sign the person in with it.\",\n          \"points\": 3,\n          \"claims\": [\"a-person-signs-in-with-a-code@1f0c2b3a4d5e\"],\n          \"waits\": [\n            {\n              \"type\": \"installation\",\n              \"unit\": \"ff6876beda40a049a95688115890ae75\",\n              \"repository\": \"acme/api\",\n              \"component\": \"api\",\n              \"installation\": \"production\",\n              \"soak_seconds\": 86400\n            }\n          ]\n        },\n        {\n          \"does\": \"add\",\n          \"id\": \"c78c4796f3b90d320817e299aa9aa3b8\",\n          \"repository\": \"acme/client\",\n          \"bolt\": \"4932d7dd30cbdcc2ac6985093e1718db\",\n          \"name\": \"say-that-a-code-is-wrong\",\n          \"kind\": \"change\",\n          \"words\": \"Say that the code is wrong, and offer a new one.\",\n          \"points\": 1,\n          \"claims\": [\"a-wrong-code-says-what-to-do@7a8b9c0d1e2f\"],\n          \"waits\": [\n            { \"type\": \"merged\", \"unit\": \"71ae6715148aeb8b7325e9144fe673d2\" },\n            {\n              \"type\": \"channel\",\n              \"unit\": \"ff6876beda40a049a95688115890ae75\",\n              \"repository\": \"acme/api\",\n              \"component\": \"api\",\n              \"channel\": \"stable\"\n            }\n          ]\n        }\n      ],\n      \"no_work\": [\n        {\n          \"repository\": \"acme/api\",\n          \"claim\": \"a-receipt-comes-within-a-minute@3c4d5e6f7a8b\",\n          \"why\": \"The queue already sends each receipt at once.\",\n          \"looked_at\": {\n            \"revision\": \"4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c\",\n            \"paths\": [\"src/mail/queue.ts\"]\n          }\n        }\n      ],\n      \"milestones\": {\n        \"new\": [\n          {\n            \"milestone\": \"b10491eacae080e350872a78c41be5b5\",\n            \"name\": \"sign-in-by-code\",\n            \"says\": \"A person signs in with a code.\"\n          }\n        ],\n        \"places\": [\n          {\n            \"type\": \"installation\",\n            \"claim\": \"a-code-is-sent-within-a-minute@5d0c1e2f3a4b\",\n            \"milestone\": \"b10491eacae080e350872a78c41be5b5\",\n            \"target\": \"3eb54ccacdbfeaed8cddf43a78d3d24e\",\n            \"repository\": \"acme/api\",\n            \"component\": \"api\",\n            \"installation\": \"production\"\n          },\n          {\n            \"type\": \"channel\",\n            \"claim\": \"a-person-signs-in-with-a-code@1f0c2b3a4d5e\",\n            \"milestone\": \"b10491eacae080e350872a78c41be5b5\",\n            \"target\": \"a5a0980a82d25180c5c27179a6128bf4\",\n            \"repository\": \"acme/client\",\n            \"component\": \"client\",\n            \"channel\": \"stable\"\n          },\n          {\n            \"type\": \"none\",\n            \"claim\": \"a-wrong-code-says-what-to-do@7a8b9c0d1e2f\",\n            \"why\": \"It holds for all work on the screen.\"\n          }\n        ]\n      },\n      \"at\": \"2026-12-29T09:00:00Z\"\n    },\n    {\n      \"proposal\": \"7b3e9d1f5a2c4e6088b0d2f4a6c8e0a2\",\n      \"repositories\": [\"acme/site\"],\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"point\": 71,\n      \"reasons\": [\n        {\n          \"why\": \"not-holding\",\n          \"link\": \"an-order-shows-its-receipt@2f4b6d8e0a1c\"\n        }\n      ],\n      \"bolts\": [],\n      \"units\": [\n        {\n          \"does\": \"add\",\n          \"id\": \"3d5f7092b4c6e8fa1c3e50729b4d6f81\",\n          \"repository\": \"acme/site\",\n          \"bolt\": null,\n          \"name\": \"show-the-receipt\",\n          \"kind\": \"change\",\n          \"words\": \"Show the receipt of an order, and name each of its lines.\",\n          \"points\": 2,\n          \"claims\": [\n            \"an-order-shows-its-receipt@2f4b6d8e0a1c\",\n            \"a-receipt-names-each-line@9a7c5e3b1d0f\"\n          ],\n          \"waits\": []\n        }\n      ],\n      \"no_work\": [],\n      \"milestones\": {\n        \"new\": [],\n        \"places\": []\n      },\n      \"at\": \"2026-12-29T10:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ProposalPartAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A part of a proposal answered\",\n  \"description\": \"A member answered one part of a proposal, signed by their key: approved it, sent it back or dropped it, having read the proposal's changes up to the number it names. Any member with access answers any part. A yes names each unit of the part it makes or changes with the claims the unit makes hold, and the plan changes once every part has a yes, in one change. A send back returns the proposal to the planner, and each part that the planner leaves as it was keeps its yes. An answer to a proposal that changed after the member read it is refused, whichever part the change touched, since `proposal_hash` is then another. It is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.\",\n  \"x-permission\": \"rollway.answer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"format\",\n    \"act\",\n    \"drive\",\n    \"proposal\",\n    \"proposal_hash\",\n    \"owner\",\n    \"part_hash\",\n    \"answer\",\n    \"changes\",\n    \"units\",\n    \"notes\",\n    \"read_up_to\",\n    \"signers_last_act\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"format\": {\n      \"description\": \"The form of the signed act, with its version.\",\n      \"const\": \"rollway-act/1\"\n    },\n    \"act\": {\n      \"description\": \"Which act it is: the event's name without its version, so that the bytes of one act are never those of another.\",\n      \"const\": \"ProposalPartAnswered\"\n    },\n    \"drive\": { \"$ref\": \"shared.schema.json#/$defs/drive\" },\n    \"proposal\": {\n      \"description\": \"The proposal whose part it answers.\",\n      \"$ref\": \"shared.schema.json#/$defs/id\"\n    },\n    \"proposal_hash\": { \"$ref\": \"shared.schema.json#/$defs/proposal_hash\" },\n    \"owner\": {\n      \"description\": \"The owner of the part it answers, by their id, or null for the part of no owner. The owner names the part, and never who may answer it.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"part_hash\": { \"$ref\": \"shared.schema.json#/$defs/part_hash\" },\n    \"answer\": { \"$ref\": \"shared.schema.json#/$defs/answer\" },\n    \"changes\": {\n      \"description\": \"The number of the last change the member read, or 0 for none.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"units\": {\n      \"description\": \"Each unit of the part that the yes makes or changes, with the claims it makes hold; empty for a send back or a drop.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/answered_unit\" }\n    },\n    \"notes\": {\n      \"description\": \"The member's notes, empty where they wrote none.\",\n      \"$ref\": \"shared.schema.json#/$defs/words\"\n    },\n    \"read_up_to\": { \"$ref\": \"shared.schema.json#/$defs/read_up_to\" },\n    \"signers_last_act\": {\n      \"description\": \"The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"signature\": { \"$ref\": \"shared.schema.json#/$defs/act_signature\" },\n    \"at\": { \"description\": \"When it was answered.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"ProposalPartAnswered\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"proposal\": \"89f0cad36ea1fe11fd97be48c0be6a84\",\n      \"proposal_hash\": \"172607ebe63721e5c249a8f8ae272c5400e7ef4c56af1257de78b6884b99539c\",\n      \"owner\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n      \"part_hash\": \"3fa58feed09adf35f1f6b85b6219edb2ab0626bb6c14e99a9f568819904506c5\",\n      \"answer\": \"approved\",\n      \"changes\": 1,\n      \"units\": [\n        {\n          \"unit\": \"554bbe2532433dc4b4c79ab0d4fa6780\",\n          \"claims\": [\"an-export-holds-one-row-for-each-line@3f1c7a9e5b20\"]\n        },\n        {\n          \"unit\": \"c03bb9317777ad1c77de97aebe4b6ce5\",\n          \"claims\": [\"an-export-names-each-column@8d2e4b6a0c17\"]\n        },\n        { \"unit\": \"0da36c53606008af74355ed27a3d33a7\", \"claims\": [] },\n        { \"unit\": \"65f92dbf610eeb7edd9da14bf4580e10\", \"claims\": [] }\n      ],\n      \"notes\": \"\",\n      \"read_up_to\": {\n        \"number\": 39,\n        \"head\": \"c9df930e490f763e25f09052eb7f80b39c40005e2c7863bd16f08cc2f7861178\"\n      },\n      \"signers_last_act\": \"144ebda9b2a7b626ba6ba8f2d78871fdaef1693fb7a5883b5f3a39d7d1cc1180\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAECj57J3ikKSlMX1Xgtfy8V4bs7xahOe2vCxn1sYniSBDZFpY/xMu5Vxq/4/7X\\nMcp4dge+UgRGc1thdjCNMPf3kC\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-24T08:58:00Z\"\n    },\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"ProposalPartAnswered\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"proposal\": \"2fd9179810631d97511d5664a8befe75\",\n      \"proposal_hash\": \"448f515bcb8a7bb68ee8888b8aa6197bd5cc701a39d19f16f4bde78cbc7a92fe\",\n      \"owner\": null,\n      \"part_hash\": \"bee17b510c5e2e99741d3a670d4c8562269a552766176c1b66421e501604fdb2\",\n      \"answer\": \"sent-back\",\n      \"changes\": 0,\n      \"units\": [],\n      \"notes\": \"Fix the header in the same unit.\",\n      \"read_up_to\": {\n        \"number\": 40,\n        \"head\": \"f399a2ea0b04022e108b92f7929afe6b6c4f5571af8921da86b24059bb43df0f\"\n      },\n      \"signers_last_act\": \"f8621aacb00b4833fbe99ed12a46fbe825e487b45bcf56b4a646daea140da418\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAECZsl6uAZgt2hOl7LmhanbHq5+u89zCGqhL8FO0HHvwMH0SFpdj8Y/SnqCZY9\\nW0EEg/CRUZia1V4Q0aUUFASoMK\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-24T09:10:00Z\"\n    },\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"ProposalPartAnswered\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"proposal\": \"5af3edf50f8d495d4442969063410e6e\",\n      \"proposal_hash\": \"89158e142722c44db9ed17679908a37efc3972e7f7af53dfad90095033a2d34a\",\n      \"owner\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n      \"part_hash\": \"669bf4640d56bf8b03f40c324bf49c4adbacc909ed7d6a292c292827f4cc4ada\",\n      \"answer\": \"approved\",\n      \"changes\": 3,\n      \"units\": [\n        {\n          \"unit\": \"ff6876beda40a049a95688115890ae75\",\n          \"claims\": [\"a-code-is-sent-within-a-minute@5d0c1e2f3a4b\"]\n        },\n        {\n          \"unit\": \"71ae6715148aeb8b7325e9144fe673d2\",\n          \"claims\": [\"a-person-signs-in-with-a-code@1f0c2b3a4d5e\"]\n        }\n      ],\n      \"notes\": \"\",\n      \"read_up_to\": {\n        \"number\": 64,\n        \"head\": \"2cbdff552e09a8726c62a163bbb3ff0c09aec442d233f77de47cca33876791b5\"\n      },\n      \"signers_last_act\": \"f8621aacb00b4833fbe99ed12a46fbe825e487b45bcf56b4a646daea140da418\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEAj8WfE9WGdIrEPR6Srg1r4fbKJJRH82Mlq2/SwJBQpbDxTCV+2D3ORmDK1tQ\\n+h43PwI5PqBY0A3UtotsvE+bkG\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-29T10:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ProposalPartsSet",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A proposal's parts set\",\n  \"description\": \"Rollway set a proposal's parts, one for each owner of the intents its work comes from, as of one of its changes. Each unit is in the part of the owner of the intent it comes from, and a bolt that holds units of two parts is in each. A proposal of one owner's work has one part, and a reader takes a proposal's newest parts.\",\n  \"x-permission\": \"rollway.propose\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"proposal\", \"change\", \"parts\", \"at\"],\n  \"properties\": {\n    \"proposal\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"change\": {\n      \"description\": \"The number of the proposal's last change that the parts follow, or 0 for the proposal as made.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"parts\": {\n      \"description\": \"Each part, one for each owner.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/part\" }\n    },\n    \"at\": { \"description\": \"When Rollway set them.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"proposal\": \"5d2c8e1f0a9b4c3d7e6f1a2b3c4d5e6f\",\n      \"change\": 0,\n      \"parts\": [\n        {\n          \"owner\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n          \"intents\": [\"every-act-is-signed-with-a-passkey@4b6d8f0a2c1e\"],\n          \"bolts\": [\"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\"],\n          \"units\": [\"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\"]\n        },\n        {\n          \"owner\": \"mbr-7e2a9c4b-1d6f-4b8e-a3c5-9f0d2e6b4a18\",\n          \"intents\": [\"a-promotion-names-what-it-makes-hold@9e1c3a5f7b2d\"],\n          \"bolts\": [\"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\", \"2b4d6f8a0c1e3a5c7e9b1d3f5a7c9e0b\"],\n          \"units\": [\"9f1e2d3c4b5a69788796a5b4c3d2e1f0\", \"1a3c5e7b9d0f2a4c6e8b1d3f5a7c9e2b\"]\n        }\n      ],\n      \"at\": \"2026-12-14T09:00:00Z\"\n    },\n    {\n      \"proposal\": \"e1f2a3b4c5d6e7f8091a2b3c4d5e6f70\",\n      \"change\": 0,\n      \"parts\": [\n        {\n          \"owner\": null,\n          \"intents\": [],\n          \"bolts\": [],\n          \"units\": [\"6b8d0f2a4c6e8b1d3f5a7c9e0b2d4f6a\"]\n        }\n      ],\n      \"at\": \"2026-12-14T09:05:00Z\"\n    },\n    {\n      \"proposal\": \"5af3edf50f8d495d4442969063410e6e\",\n      \"change\": 3,\n      \"parts\": [\n        {\n          \"owner\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n          \"intents\": [\"a-person-signs-in-with-no-password@6b0d2f4a8c1e\"],\n          \"bolts\": [\"720769f60507535218cfec20b822a5aa\", \"4932d7dd30cbdcc2ac6985093e1718db\"],\n          \"units\": [\"ff6876beda40a049a95688115890ae75\", \"71ae6715148aeb8b7325e9144fe673d2\"]\n        },\n        {\n          \"owner\": \"mbr-7e2a9c4b-1d6f-4b8e-a3c5-9f0d2e6b4a18\",\n          \"intents\": [\"a-screen-says-what-went-wrong@9e1c3a5f7b2d\"],\n          \"bolts\": [\"4932d7dd30cbdcc2ac6985093e1718db\"],\n          \"units\": [\"c78c4796f3b90d320817e299aa9aa3b8\"]\n        }\n      ],\n      \"at\": \"2026-12-29T09:07:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ProposalWithdrawn",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A proposal withdrawn\",\n  \"description\": \"An agent took back a proposal that waits for an answer, with its reason. It isn't signed, as an agent's `v1.ProposalChanged` isn't. Rollway refuses it where the proposal no longer waits or changed after the agent read it, where a part of it has any answer of a member or a member made one of its changes, and where a claim lacks its reason in `no_work`. Of a yes and a withdrawal written at the same moment, the first in the store's order counts, on every computer. After it the proposal is over: it takes no answer, no change and no parts, and its repositories are free for a new one. A plan that is to be made another way isn't withdrawn: the agent changes it.\",\n  \"x-permission\": \"rollway.propose\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"proposal\", \"proposal_hash\", \"place\", \"words\", \"no_work\", \"at\"],\n  \"properties\": {\n    \"proposal\": {\n      \"description\": \"The proposal that it takes back.\",\n      \"$ref\": \"shared.schema.json#/$defs/id\"\n    },\n    \"proposal_hash\": { \"$ref\": \"shared.schema.json#/$defs/proposal_hash\" },\n    \"place\": {\n      \"description\": \"The place of the agent that took it back, by its id in flume's store, or null where none did.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"words\": {\n      \"description\": \"Why, in words, which the page shows where the plan stood.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 400\n    },\n    \"no_work\": {\n      \"description\": \"A reason for each claim, in its repository, that a unit of the proposal ever named, as the proposal was made or in one of its changes, also where that unit was dropped from it since. Left out is a claim that an open unit of the drive's plan names there without this proposal, so it is empty only where nothing is left after that. The reasons stand with no yes. Those that the proposal itself held don't stand, so they are given here once more.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/no_work\" }\n    },\n    \"at\": { \"description\": \"When it was taken back.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"proposal\": \"7b3e9d1f5a2c4e6088b0d2f4a6c8e0a2\",\n      \"proposal_hash\": \"053d4a7951e41c3a19ebe05334b542ec2d9a2c4aa020585eb606488354a1277f\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"words\": \"Each rule holds on main since yesterday's merge.\",\n      \"no_work\": [\n        {\n          \"repository\": \"acme/site\",\n          \"claim\": \"an-order-shows-its-receipt@2f4b6d8e0a1c\",\n          \"why\": \"A merge of yesterday shows the receipt.\",\n          \"looked_at\": {\n            \"revision\": \"4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c\",\n            \"paths\": [\"src/orders/receipt.ts\"]\n          }\n        },\n        {\n          \"repository\": \"acme/site\",\n          \"claim\": \"a-receipt-names-each-line@9a7c5e3b1d0f\",\n          \"why\": \"The same merge names each line.\",\n          \"looked_at\": {\n            \"revision\": \"4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c\",\n            \"paths\": [\"src/orders/receipt.ts\"]\n          }\n        }\n      ],\n      \"at\": \"2026-12-29T11:00:00Z\"\n    },\n    {\n      \"proposal\": \"e1f2a3b4c5d6e7f8091a2b3c4d5e6f70\",\n      \"proposal_hash\": \"5f8beaa2f5d59c2cd043983b62cedac22fb5c0fdd3abea30c7ee66d16b3f25b0\",\n      \"place\": null,\n      \"words\": \"The parser is at its next version already.\",\n      \"no_work\": [],\n      \"at\": \"2026-12-14T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "RepositoriesPlanned",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"Repositories planned\",\n  \"description\": \"A planning run planned these repositories, from a brief read after the entries of Boom's store that `boom_point` counts. The run writes it with its result alone: in one commit with the proposal, the joined changes and the next elaborations that it writes, after them, or by itself where it proposes nothing, and never at its launch or on its failure.\",\n  \"x-permission\": \"rollway.propose\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repositories\", \"place\", \"boom_point\", \"no_work\", \"at\"],\n  \"properties\": {\n    \"repositories\": {\n      \"description\": \"Each repository the run planned, whether it proposed work there or nothing.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/repository\" }\n    },\n    \"place\": {\n      \"description\": \"The planning run's place, or null where its brief named none.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"boom_point\": { \"$ref\": \"shared.schema.json#/$defs/boom_point\" },\n    \"no_work\": {\n      \"description\": \"Why a claim needs no work in a repository, one for each such claim and repository, from a run that made no proposal. Beside a proposal it is empty, since the proposal holds the reasons, so none stands twice. The reasons here stand with no yes.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/no_work\" }\n    },\n    \"at\": { \"description\": \"When the run wrote it.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"repositories\": [\"acme/site\", \"boomdrivedev/timber\"],\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"boom_point\": 4725,\n      \"no_work\": [],\n      \"at\": \"2026-12-10T09:00:00Z\"\n    },\n    {\n      \"repositories\": [\"boomdrivedev/flume\"],\n      \"place\": null,\n      \"boom_point\": 0,\n      \"no_work\": [\n        {\n          \"repository\": \"boomdrivedev/flume\",\n          \"claim\": \"each-screen-has-a-title@0a1b2c3d4e5f\",\n          \"why\": \"The repository has no screen.\",\n          \"looked_at\": { \"revision\": \"77b0e3d9a1c2b3d4e5f6a7b8c9d0e1f2a3b4c5d6\", \"paths\": [] }\n        }\n      ],\n      \"at\": \"2026-12-10T09:05:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "UnitAdded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A unit added to an open bolt\",\n  \"description\": \"A member added a unit to an open bolt. The act holds the unit whole, and names the bolt, `unit.bolt`, as the member read it, by `bolt_hash`. It is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.\",\n  \"x-permission\": \"rollway.plan\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"format\",\n    \"act\",\n    \"drive\",\n    \"unit\",\n    \"bolt_hash\",\n    \"read_up_to\",\n    \"signers_last_act\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"format\": {\n      \"description\": \"The form of the signed act, with its version.\",\n      \"const\": \"rollway-act/1\"\n    },\n    \"act\": {\n      \"description\": \"Which act it is: the event's name without its version, so that the bytes of one act are never those of another.\",\n      \"const\": \"UnitAdded\"\n    },\n    \"drive\": { \"$ref\": \"shared.schema.json#/$defs/drive\" },\n    \"unit\": {\n      \"description\": \"The unit, whole, whose bolt is open.\",\n      \"$ref\": \"shared.schema.json#/$defs/unit\"\n    },\n    \"bolt_hash\": { \"$ref\": \"shared.schema.json#/$defs/bolt_hash\" },\n    \"read_up_to\": { \"$ref\": \"shared.schema.json#/$defs/read_up_to\" },\n    \"signers_last_act\": {\n      \"description\": \"The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"signature\": { \"$ref\": \"shared.schema.json#/$defs/act_signature\" },\n    \"at\": { \"description\": \"When it was added.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"UnitAdded\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"unit\": {\n        \"id\": \"5a7c9e1b3d5f7a9c0e2b4d6f8a1c3e5b\",\n        \"repository\": \"acme/site\",\n        \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n        \"name\": \"the-page-shows-who-signed\",\n        \"kind\": \"change\",\n        \"words\": \"The page shows the member whose key signed each act.\",\n        \"points\": 2,\n        \"claims\": [\"a-member-signs-every-act-with-a-passkey@0c1d2e3f4a5b\"],\n        \"waits\": [{ \"type\": \"merged\", \"unit\": \"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\" }]\n      },\n      \"bolt_hash\": \"b28e5c560279253111ccbbacef9b3dd455b355c42654c327c48427e96b9c473b\",\n      \"read_up_to\": {\n        \"number\": 5,\n        \"head\": \"4a8a6a317a7d9f89d796453e97da71e7a0308e1521035945d0ea6169a694a37a\"\n      },\n      \"signers_last_act\": \"fe0633bc9c9564fe5f526a9dc2ae1845c218366c76f0f831871b31fa2691ea38\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEDnzIvcVKdB0s2WdI6x2jSnT+ui4dAeYpW46gxX5e8BKKDwkSkUIsCDXzIxPe\\ny1jeNvoiG1HtSrE+ZGcim4O9AO\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-10T11:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "UnitMerged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A unit merged\",\n  \"description\": \"A unit merged: sluice landed its change. Read from the place's end in flume's store of the drive.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"unit\", \"branch\", \"revision\", \"at\", \"seq\"],\n  \"properties\": {\n    \"unit\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"branch\": {\n      \"description\": \"The branch sluice landed it on.\",\n      \"$ref\": \"shared.schema.json#/$defs/branch\"\n    },\n    \"revision\": {\n      \"description\": \"The revision sluice landed it as.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"at\": { \"description\": \"When it merged.\", \"$ref\": \"shared.schema.json#/$defs/time\" },\n    \"seq\": {\n      \"description\": \"The number in flume's store of the drive of the place's end, its `PlaceEnded` whose outcome is `landed`, that the merge was read from.\",\n      \"$ref\": \"shared.schema.json#/$defs/seq\"\n    }\n  },\n  \"examples\": [\n    {\n      \"unit\": \"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\",\n      \"branch\": \"bolt/a-member-signs-with-a-passkey\",\n      \"revision\": \"77b0e3d9a1c2b3d4e5f6a7b8c9d0e1f2a3b4c5d6\",\n      \"at\": \"2026-12-11T10:00:00Z\",\n      \"seq\": 31\n    }\n  ]\n}\n",
        ),
        (
            "UnitStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A unit started\",\n  \"description\": \"A unit started in flume's place, from the branch Rollway named: read from the place's launch in flume's store of the drive.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"unit\", \"place\", \"branch\", \"at\", \"seq\"],\n  \"properties\": {\n    \"unit\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"place\": {\n      \"description\": \"flume's place that runs it.\",\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"branch\": { \"description\": \"The branch it starts from.\", \"$ref\": \"shared.schema.json#/$defs/branch\" },\n    \"at\": { \"description\": \"When it started.\", \"$ref\": \"shared.schema.json#/$defs/time\" },\n    \"seq\": {\n      \"description\": \"The number in flume's store of the drive of the place's launch, its `PlaceLaunched`, that the start was read from.\",\n      \"$ref\": \"shared.schema.json#/$defs/seq\"\n    }\n  },\n  \"examples\": [\n    {\n      \"unit\": \"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"branch\": \"bolt/a-member-signs-with-a-passkey\",\n      \"at\": \"2026-12-10T13:00:00Z\",\n      \"seq\": 20\n    }\n  ]\n}\n",
        ),
        (
            "UnitWaitsSet",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A unit's waits set\",\n  \"description\": \"A member set what a queued unit waits for. It names the unit as the member read it, by `work_hash` with `dependents` empty. Rollway refuses it for a unit that a waiting proposal touches, since the yes to that proposal would write the old waits again: the member changes them there. It also refuses a `v1.ProposalMade` that changes or moves a unit whose waits were set after the proposal's `point`, and the planning run reads the plan again. It is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.\",\n  \"x-permission\": \"rollway.plan\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"format\",\n    \"act\",\n    \"drive\",\n    \"unit\",\n    \"work_hash\",\n    \"waits\",\n    \"read_up_to\",\n    \"signers_last_act\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"format\": {\n      \"description\": \"The form of the signed act, with its version.\",\n      \"const\": \"rollway-act/1\"\n    },\n    \"act\": {\n      \"description\": \"Which act it is: the event's name without its version, so that the bytes of one act are never those of another.\",\n      \"const\": \"UnitWaitsSet\"\n    },\n    \"drive\": { \"$ref\": \"shared.schema.json#/$defs/drive\" },\n    \"unit\": { \"description\": \"The queued unit.\", \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"work_hash\": { \"$ref\": \"shared.schema.json#/$defs/work_hash\" },\n    \"waits\": {\n      \"description\": \"What it waits for from now on, whole: no two equal, and empty where it waits for nothing.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/wait\" }\n    },\n    \"read_up_to\": { \"$ref\": \"shared.schema.json#/$defs/read_up_to\" },\n    \"signers_last_act\": {\n      \"description\": \"The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"signature\": { \"$ref\": \"shared.schema.json#/$defs/act_signature\" },\n    \"at\": { \"description\": \"When it was set.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"UnitWaitsSet\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"unit\": \"5a7c9e1b3d5f7a9c0e2b4d6f8a1c3e5b\",\n      \"work_hash\": \"15052ef024b9c17576c1aedaef8219207004d5a95725a24e61cdad99b47c8ac0\",\n      \"waits\": [\n        { \"type\": \"merged\", \"unit\": \"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\" },\n        {\n          \"type\": \"channel\",\n          \"unit\": \"1a3c5e7b9d0f2a4c6e8b1d3f5a7c9e2b\",\n          \"repository\": \"boomdrivedev/timber\",\n          \"component\": \"timber\",\n          \"channel\": \"stable\"\n        }\n      ],\n      \"read_up_to\": {\n        \"number\": 20,\n        \"head\": \"aa93acd2b9034ae420173aa063035ce23d0bdfb65f58712251038948c19f6b22\"\n      },\n      \"signers_last_act\": \"7d8dae52e6898b1e9a01e028b6419043fcdf0521434bbf33dd723d55d03d1dfd\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAED0Tfj7kNd17a5R4uDGnZVADUwwd/53YNXaWqjsqnZt1yahYN+XoSPyZEbuf+\\n2jN6HcelopJmriFknZPvuMLjoN\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-12T10:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WorkAttemptAmended",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An attempt at a unit amended\",\n  \"description\": \"An amendment of a unit whose work has started: newer versions of one claim or more caused it, and it gives the unit's agent the unit's new words and what to change, while the unit's work goes on in its bolt. It names the attempt by its launch, and no place, so it finds the work also before a host has it. Work that has not started takes the newer version with no such event. A split or a cancel of a unit is a change of the plan, and never this event. An attempt's amendments are in the store's order, and each names the one before it in `follows`. The store takes each one, also one written twice or of work that has ended.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"unit\",\n    \"launch\",\n    \"host\",\n    \"amendment\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"unit\": {\n      \"description\": \"The unit.\",\n      \"$ref\": \"shared.schema.json#/$defs/id\"\n    },\n    \"launch\": {\n      \"description\": \"The launch that runs it, which the attempt's `WorkAttemptStarted` names.\",\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"host\": {\n      \"description\": \"The computer that writes this event, by its id as the cloud names it, `hst-` and 32 hexadecimal digits in lower case, and never by its name, which two computers can share and anybody can change. It is null on a drive with no account, where a computer has no such id. The cloud's store takes the event only from the computer that it names, and refuses null. The store does not check the amendment's `made_by`, so a reader compares this computer with the one that ran that planning run.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^hst-[0-9a-f]{32}$\"\n    },\n    \"amendment\": {\n      \"description\": \"The amendment, whole.\",\n      \"$ref\": \"shared.schema.json#/$defs/unit_amendment\"\n    },\n    \"at\": {\n      \"description\": \"When it was amended.\",\n      \"$ref\": \"shared.schema.json#/$defs/time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"unit\": \"554bbe2532433dc4b4c79ab0d4fa6780\",\n      \"launch\": \"lch-7034704878bf24b504bbad616e392bb4\",\n      \"host\": \"hst-0123456789abcdef0123456789abcdef\",\n      \"amendment\": {\n        \"id\": \"6e1b9d3f5a7c4e2b8d0f6a1c3e5b7d92\",\n        \"follows\": null,\n        \"made_by\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n        \"claims\": [\n          {\n            \"claim\": \"an-exported-order-has-one-row-for-each-line@5f6a7b8c9d0e\",\n            \"replaces\": \"an-exported-order-has-one-row-for-each-line@0c1d2e3f4a5b\"\n          }\n        ],\n        \"words\": \"Write each order as one row for each line, and give each row the currency of its order.\",\n        \"change\": \"Add the column `currency` after the price. Leave the other columns as they are.\"\n      },\n      \"at\": \"2026-12-24T09:20:00Z\"\n    },\n    {\n      \"unit\": \"554bbe2532433dc4b4c79ab0d4fa6780\",\n      \"launch\": \"lch-7034704878bf24b504bbad616e392bb4\",\n      \"host\": \"hst-0123456789abcdef0123456789abcdef\",\n      \"amendment\": {\n        \"id\": \"b4d8f2a6c0e39517d3f7a1b5c9e02468\",\n        \"follows\": \"6e1b9d3f5a7c4e2b8d0f6a1c3e5b7d92\",\n        \"made_by\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n        \"claims\": [\n          {\n            \"claim\": \"an-export-writes-each-time-in-utc@2b3c4d5e6f70\",\n            \"replaces\": \"an-export-writes-each-time-in-utc@91a2b3c4d5e6\"\n          },\n          {\n            \"claim\": \"an-exported-order-has-one-row-for-each-line@8e9f0a1b2c3d\",\n            \"replaces\": \"an-exported-order-has-one-row-for-each-line@5f6a7b8c9d0e\"\n          }\n        ],\n        \"words\": \"Write each order as one row for each line, give each row the currency of its order, and write each time in UTC. Leave out an order that has no line.\",\n        \"change\": \"Write the time of each order in UTC, with a `Z` at its end. Leave out an order that has no line.\"\n      },\n      \"at\": \"2026-12-24T09:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WorkAttemptFinished",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An attempt at a unit or a bolt finished\",\n  \"description\": \"A launch of the plan ended. `landed` and `done` leave the work merged: it landed, or the branch already held its change. `dropped`, `refused` and `canceled` bring the work back, and it then waits for a retry or a removal. Each field that an end has not is null.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"work\", \"launch\", \"outcome\", \"branch\", \"revision\", \"head\", \"words\", \"seq\", \"at\"],\n  \"properties\": {\n    \"work\": { \"description\": \"What ended.\", \"$ref\": \"shared.schema.json#/$defs/work\" },\n    \"launch\": {\n      \"description\": \"The launch that ended.\",\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"outcome\": {\n      \"description\": \"How it ended: flume's `landed`, `done`, `dropped` or `refused`, or `canceled`, an offer that a member canceled before a machine took it.\",\n      \"type\": \"string\",\n      \"enum\": [\"landed\", \"done\", \"dropped\", \"refused\", \"canceled\"]\n    },\n    \"branch\": {\n      \"description\": \"The branch that the merge put the work on, or null for an end that landed nothing.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 255\n    },\n    \"revision\": {\n      \"description\": \"The commit that the merge put it at, by its full id, or null for an end that landed nothing.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^([0-9a-f]{40}|[0-9a-f]{64})$\"\n    },\n    \"head\": {\n      \"description\": \"The head of the branch that flume kept, by its full id, or null where flume kept none.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^([0-9a-f]{40}|[0-9a-f]{64})$\"\n    },\n    \"words\": {\n      \"description\": \"flume's words for the end, or the writer's own where flume's store holds no event of it, or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 8000\n    },\n    \"seq\": {\n      \"description\": \"The number in flume's store of the drive of the end that this was read from. It is null for the two ends that flume's store holds no event of: a launch that `flume launch` refused, and an offer that a member canceled. The writer then gives the words itself.\",\n      \"type\": [\"integer\", \"null\"],\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"at\": { \"description\": \"When it ended.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"work\": { \"type\": \"unit\", \"id\": \"554bbe2532433dc4b4c79ab0d4fa6780\" },\n      \"launch\": \"lch-7034704878bf24b504bbad616e392bb4\",\n      \"outcome\": \"landed\",\n      \"branch\": \"bolt/orders-exported-as-csv\",\n      \"revision\": \"16bc47d7376ede038af5e871c58aaaaf0277606f\",\n      \"head\": null,\n      \"words\": null,\n      \"seq\": 107,\n      \"at\": \"2026-12-24T09:40:00Z\"\n    },\n    {\n      \"work\": { \"type\": \"unit\", \"id\": \"c03bb9317777ad1c77de97aebe4b6ce5\" },\n      \"launch\": \"lch-9ff5ace8b34aa3f1a6b413bf3caaae5b\",\n      \"outcome\": \"dropped\",\n      \"branch\": null,\n      \"revision\": null,\n      \"head\": \"af11981ea066f1c2a50b6eb92f0930a98e75888a\",\n      \"words\": \"A person dropped the place: the export writes one row for each order, and the brief asks for one row for each line.\",\n      \"seq\": 111,\n      \"at\": \"2026-12-24T10:20:00Z\"\n    },\n    {\n      \"work\": { \"type\": \"unit\", \"id\": \"c03bb9317777ad1c77de97aebe4b6ce5\" },\n      \"launch\": \"lch-d61ee6289bc8b6f7c80277f9c2c4475e\",\n      \"outcome\": \"landed\",\n      \"branch\": \"bolt/orders-exported-as-csv\",\n      \"revision\": \"056c3fe5cfcbc85096f914c1e68d74ea88856225\",\n      \"head\": null,\n      \"words\": null,\n      \"seq\": 115,\n      \"at\": \"2026-12-24T11:10:00Z\"\n    },\n    {\n      \"work\": { \"type\": \"unit\", \"id\": \"0da36c53606008af74355ed27a3d33a7\" },\n      \"launch\": \"lch-4aabd9c3fca053f6223cd91e69eecca9\",\n      \"outcome\": \"refused\",\n      \"branch\": null,\n      \"revision\": null,\n      \"head\": null,\n      \"words\": \"a place of acme/site, flume/change@1 and link-the-export already stands: 4d1c0b7e9a2f\",\n      \"seq\": 118,\n      \"at\": \"2026-12-24T11:12:00Z\"\n    },\n    {\n      \"work\": { \"type\": \"bolt\", \"id\": \"a2fd697b8fc88845934e3ac225cbf08d\" },\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"outcome\": \"landed\",\n      \"branch\": \"main\",\n      \"revision\": \"9f909fa1ca637809f4d3a8a5c9b871a31edb7e2b\",\n      \"head\": null,\n      \"words\": null,\n      \"seq\": 125,\n      \"at\": \"2026-12-24T13:20:00Z\"\n    },\n    {\n      \"work\": { \"type\": \"unit\", \"id\": \"216da57d6bd58fe45f68dd972215660b\" },\n      \"launch\": \"lch-3c6a2c164f26abc87b344eeb6b9a0a02\",\n      \"outcome\": \"done\",\n      \"branch\": null,\n      \"revision\": null,\n      \"head\": null,\n      \"words\": \"The branch main already holds the change.\",\n      \"seq\": 131,\n      \"at\": \"2026-12-24T13:50:00Z\"\n    },\n    {\n      \"work\": { \"type\": \"unit\", \"id\": \"0da36c53606008af74355ed27a3d33a7\" },\n      \"launch\": \"lch-4aabd9c3fca053f6223cd91e69eecca9\",\n      \"outcome\": \"canceled\",\n      \"branch\": null,\n      \"revision\": null,\n      \"head\": null,\n      \"words\": \"A member canceled the launch before a machine took it.\",\n      \"seq\": null,\n      \"at\": \"2026-12-24T11:15:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WorkAttemptStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An attempt at a unit or a bolt started\",\n  \"description\": \"A unit or a bolt of the plan started: the launch that will run it, by the id made for it, the number of the attempt, and the branch it starts from. It is written before the launch is asked for, so it names no place. A reader finds the work's launch, its place and its end by the launch's id alone.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"work\", \"launch\", \"attempt\", \"branch\", \"at\"],\n  \"properties\": {\n    \"work\": { \"description\": \"What starts.\", \"$ref\": \"shared.schema.json#/$defs/work\" },\n    \"launch\": {\n      \"description\": \"The launch that will run it.\",\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"attempt\": { \"$ref\": \"shared.schema.json#/$defs/attempt\" },\n    \"branch\": {\n      \"description\": \"The branch it starts from: a bolt's base, the bolt's branch for a unit in one, or the base of a unit in no bolt.\",\n      \"$ref\": \"shared.schema.json#/$defs/branch\"\n    },\n    \"at\": { \"description\": \"When it started.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"work\": { \"type\": \"bolt\", \"id\": \"a2fd697b8fc88845934e3ac225cbf08d\" },\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"attempt\": 1,\n      \"branch\": \"main\",\n      \"at\": \"2026-12-24T09:00:00Z\"\n    },\n    {\n      \"work\": { \"type\": \"unit\", \"id\": \"554bbe2532433dc4b4c79ab0d4fa6780\" },\n      \"launch\": \"lch-7034704878bf24b504bbad616e392bb4\",\n      \"attempt\": 1,\n      \"branch\": \"bolt/orders-exported-as-csv\",\n      \"at\": \"2026-12-24T09:02:00Z\"\n    },\n    {\n      \"work\": { \"type\": \"unit\", \"id\": \"c03bb9317777ad1c77de97aebe4b6ce5\" },\n      \"launch\": \"lch-9ff5ace8b34aa3f1a6b413bf3caaae5b\",\n      \"attempt\": 1,\n      \"branch\": \"bolt/orders-exported-as-csv\",\n      \"at\": \"2026-12-24T10:00:00Z\"\n    },\n    {\n      \"work\": { \"type\": \"unit\", \"id\": \"c03bb9317777ad1c77de97aebe4b6ce5\" },\n      \"launch\": \"lch-d61ee6289bc8b6f7c80277f9c2c4475e\",\n      \"attempt\": 2,\n      \"branch\": \"bolt/orders-exported-as-csv\",\n      \"at\": \"2026-12-24T10:25:00Z\"\n    },\n    {\n      \"work\": { \"type\": \"unit\", \"id\": \"0da36c53606008af74355ed27a3d33a7\" },\n      \"launch\": \"lch-4aabd9c3fca053f6223cd91e69eecca9\",\n      \"attempt\": 1,\n      \"branch\": \"bolt/orders-exported-as-csv\",\n      \"at\": \"2026-12-24T11:11:00Z\"\n    },\n    {\n      \"work\": { \"type\": \"unit\", \"id\": \"216da57d6bd58fe45f68dd972215660b\" },\n      \"launch\": \"lch-3c6a2c164f26abc87b344eeb6b9a0a02\",\n      \"attempt\": 1,\n      \"branch\": \"main\",\n      \"at\": \"2026-12-24T13:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WorkRemoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A unit or a bolt removed\",\n  \"description\": \"A member removed a unit or a bolt from the plan, with each unit that goes with it, signed by their key: work that came back, or work that never started. The key that signed it names the member. A removal is refused where the work, or a unit that goes with it, changed after the member read it, since `work_hash` is then another. It is a signed act of the form `rollway-act/1`: the member signs every field of it but `signature`.\",\n  \"x-permission\": \"rollway.answer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"format\",\n    \"act\",\n    \"drive\",\n    \"work\",\n    \"work_hash\",\n    \"launch\",\n    \"dependents\",\n    \"read_up_to\",\n    \"signers_last_act\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"format\": {\n      \"description\": \"The form of the signed act, with its version.\",\n      \"const\": \"rollway-act/1\"\n    },\n    \"act\": {\n      \"description\": \"Which act it is: the event's name without its version, so that the bytes of one act are never those of another.\",\n      \"const\": \"WorkRemoved\"\n    },\n    \"drive\": { \"$ref\": \"shared.schema.json#/$defs/drive\" },\n    \"work\": { \"description\": \"What is removed.\", \"$ref\": \"shared.schema.json#/$defs/work\" },\n    \"work_hash\": { \"$ref\": \"shared.schema.json#/$defs/work_hash\" },\n    \"launch\": {\n      \"description\": \"The launch whose end the removal answers, or null for work that never started.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^lch-[0-9a-f]{32}$\"\n    },\n    \"dependents\": {\n      \"description\": \"Each unit that goes with the work, by its id, and empty where none does. For a unit: each queued unit that waits for it, one that waits through another among them too. For a bolt: each of its units that is queued, each that came back, and each queued unit of any other bolt that waits for one of its units, one that waits through another among them too.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/id\" }\n    },\n    \"read_up_to\": { \"$ref\": \"shared.schema.json#/$defs/read_up_to\" },\n    \"signers_last_act\": {\n      \"description\": \"The SHA-256 of the signed bytes of the signer's act before this one in this store, by any key of the same member, in 64 lowercase hexadecimal digits, or null for their first.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"signature\": { \"$ref\": \"shared.schema.json#/$defs/act_signature\" },\n    \"at\": { \"description\": \"When it was signed.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"WorkRemoved\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"work\": { \"type\": \"unit\", \"id\": \"0da36c53606008af74355ed27a3d33a7\" },\n      \"work_hash\": \"9fe4840ab6b5331ffcf38af861bb0d083fcc870895714cb2eec3968dbc53e6c5\",\n      \"launch\": \"lch-4aabd9c3fca053f6223cd91e69eecca9\",\n      \"dependents\": [\"65f92dbf610eeb7edd9da14bf4580e10\"],\n      \"read_up_to\": {\n        \"number\": 51,\n        \"head\": \"216183f81eabb9f53b6a164f7aad9a7b906ebae4d368e37a67eae84ddd7c85a9\"\n      },\n      \"signers_last_act\": \"f8621aacb00b4833fbe99ed12a46fbe825e487b45bcf56b4a646daea140da418\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEDo6lid1x+PZTXqrkaBuB/znRl9oy/8KmsYR1FfsNVnVTJPPUr3T715L74gfM\\n2YBLN5+WquEyx+VimsTsVPIH0G\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-24T11:20:00Z\"\n    },\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"WorkRemoved\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"work\": { \"type\": \"unit\", \"id\": \"65f92dbf610eeb7edd9da14bf4580e10\" },\n      \"work_hash\": \"f1c99755382260f52dd250d77b0b8ee12488b17478ab7e4fe11a655e73d12aa7\",\n      \"launch\": null,\n      \"dependents\": [],\n      \"read_up_to\": {\n        \"number\": 51,\n        \"head\": \"216183f81eabb9f53b6a164f7aad9a7b906ebae4d368e37a67eae84ddd7c85a9\"\n      },\n      \"signers_last_act\": \"f8621aacb00b4833fbe99ed12a46fbe825e487b45bcf56b4a646daea140da418\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEDwfxcQBEbKfM2m8WL0jWfgbq3/325qqoiMCaUh3W15NRY2yT48OtfMxsXiDV\\n3ISmpwSk19L2a6IXk8amwMg6EP\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-24T11:20:00Z\"\n    },\n    {\n      \"format\": \"rollway-act/1\",\n      \"act\": \"WorkRemoved\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"work\": { \"type\": \"bolt\", \"id\": \"a2fd697b8fc88845934e3ac225cbf08d\" },\n      \"work_hash\": \"75bc32280d6735a008b1992690b1e22a168e1e67f77bc6a09b035c5ef7d9d999\",\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"dependents\": [\"0da36c53606008af74355ed27a3d33a7\", \"65f92dbf610eeb7edd9da14bf4580e10\"],\n      \"read_up_to\": {\n        \"number\": 51,\n        \"head\": \"216183f81eabb9f53b6a164f7aad9a7b906ebae4d368e37a67eae84ddd7c85a9\"\n      },\n      \"signers_last_act\": \"f8621aacb00b4833fbe99ed12a46fbe825e487b45bcf56b4a646daea140da418\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgAdCQkPbmuGit9iNQ+OSKaBKyfH\\nTgRh2/VJOo6EVEo0oAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEDZeReGiYWO9kEa+7ydzze57504jZg5sizZ7m9exx2fMxxzdXHDzvC9rCUYhP\\n5NBMDaHE8JobaAX4UX+upsu1EP\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-24T11:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "WorkRetryRequested",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A retry of a unit or a bolt requested\",\n  \"description\": \"A member or an agent asked for work to be tried again. It answers one of two things: a launch that ended with nothing merged, and then `request_number` is null; or a bolt's request to merge that has the status `failed` or `rejected`, whose launch has not ended, and then `request_number` is that request's number. A request that comes twice, or late, names an end or a failure that has its answer, and does nothing. Exactly one of `member` and `place` is given, and the other is null. It carries no signature.\",\n  \"x-permission\": \"rollway.plan\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"work\", \"launch\", \"request_number\", \"member\", \"place\", \"words\", \"at\"],\n  \"properties\": {\n    \"work\": {\n      \"description\": \"What is to be tried again.\",\n      \"$ref\": \"shared.schema.json#/$defs/work\"\n    },\n    \"launch\": {\n      \"description\": \"The launch that it answers: the one that ended, or the bolt's that has not.\",\n      \"$ref\": \"shared.schema.json#/$defs/launch_id\"\n    },\n    \"request_number\": {\n      \"description\": \"The number of the bolt's request to merge that failed or was rejected, or null where it answers a launch that ended.\",\n      \"type\": [\"integer\", \"null\"],\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"member\": {\n      \"description\": \"The member who asked, by their id, or null where an agent asked.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"place\": {\n      \"description\": \"The place of the agent that asked, by its id in flume's store, or null where a member asked.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"words\": {\n      \"description\": \"Words that go into the brief of the next attempt, or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 8000\n    },\n    \"at\": { \"description\": \"When it was asked.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"work\": { \"type\": \"unit\", \"id\": \"c03bb9317777ad1c77de97aebe4b6ce5\" },\n      \"launch\": \"lch-9ff5ace8b34aa3f1a6b413bf3caaae5b\",\n      \"request_number\": null,\n      \"member\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n      \"place\": null,\n      \"words\": \"Keep one row for each line, and name the columns as the page names them.\",\n      \"at\": \"2026-12-24T10:24:00Z\"\n    },\n    {\n      \"work\": { \"type\": \"unit\", \"id\": \"0da36c53606008af74355ed27a3d33a7\" },\n      \"launch\": \"lch-4aabd9c3fca053f6223cd91e69eecca9\",\n      \"request_number\": null,\n      \"member\": null,\n      \"place\": \"ec876e00580f184cc2e4d625f196e5e4\",\n      \"words\": null,\n      \"at\": \"2026-12-24T11:15:00Z\"\n    },\n    {\n      \"work\": { \"type\": \"bolt\", \"id\": \"a2fd697b8fc88845934e3ac225cbf08d\" },\n      \"launch\": \"lch-6791e0ed211b1408b6d9da87523872c6\",\n      \"request_number\": 1,\n      \"member\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n      \"place\": null,\n      \"words\": null,\n      \"at\": \"2026-12-24T12:20:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};

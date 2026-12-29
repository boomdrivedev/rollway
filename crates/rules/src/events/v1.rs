// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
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
///A member held a bolt, in their own name and with no signature: no unit of it starts until it is released.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BoltHeld")]
pub struct BoltHeld {
    ///When it was held.
    pub at: Time,
    pub bolt: Id,
    ///The member's id.
    pub by: ::std::string::String,
}
///A member or an agent moved a bolt in its repository's line: a member's move carries their signature and no place, and an agent's its place and no signature.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BoltMoved")]
pub struct BoltMoved {
    ///The bolt of its repository it now comes after in line, or null for the line's head.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub after: ::std::option::Option<::std::string::String>,
    ///When it was moved.
    pub at: Time,
    pub bolt: Id,
    ///The place of the agent that made the act, or null where a member made it.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub place: ::std::option::Option<::std::string::String>,
    ///The member's signature, as `shared.schema.json#/$defs/signature` gives it, where a member made the act, or null where an agent made it.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signature: ::std::option::Option<::std::string::String>,
}
///A member released a held bolt, in their own name and with no signature.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BoltReleased")]
pub struct BoltReleased {
    ///When it was released.
    pub at: Time,
    pub bolt: Id,
    ///The member's id.
    pub by: ::std::string::String,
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
///One member's or agent's act on a waiting proposal: move a unit to a bolt of its repository or make it a chore, make a new bolt, rename a unit or a bolt, change a unit's kind, points or waits, drop a unit, or add new work that joins the proposal.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "act")]
pub enum Change {
    #[serde(rename = "move")]
    Move {
        ///The bolt of its repository it moves to, or null to make it a chore.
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
    Waits { unit: Id, waits: ::std::vec::Vec<Id> },
    #[serde(rename = "drop")]
    Drop { unit: Id },
    #[serde(rename = "add")]
    Add {
        ///The new work, whole, which joins the waiting proposal marked as added.
        unit: Unit,
    },
}
///A member answered an intent's next elaboration, signed by their key: approved it, sent it back or dropped it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ElaborationAnswered")]
pub struct ElaborationAnswered {
    pub answer: Answer,
    ///When it was answered.
    pub at: Time,
    pub elaboration: Id,
    ///The member's notes, empty where they wrote none.
    pub notes: Words,
    pub signature: Signature,
    ///The digest of what the yes starts: the SHA-256, 64 lowercase hexadecimal characters, of the RFC 8785 canonical JSON, in UTF-8, of one object. It holds `intent`, the intent's version, `<name>@<version>`; `kind`, the kind that runs, with its source and its version, such as `boomdrive/research@4` (`v1.ElaborationProposed` names it with no version); and `repository`, `<owner>/<name>`. Where the person was asked questions with it, it also holds `questions`, the SHA-256, written the same way, of the canonical JSON of their `set`, and `answers`, their `answers`, both as version 1 of `formats/questions` gives them. Left out where the answer starts nothing. A reader takes no notice of it beside another answer than `approved`. For example, `{"answers":{"who":{"options":["second-person"]}},"intent":"checkout-in-under-a-minute@7c41d0e2a9b3","kind":"boomdrive/research@4","questions":"3f1c5b0e9a7d42c8b6e4f0a1d2c3958776655443322110ffeeddccbbaa998877","repository":"acme/shop"}` gives `baf505108f58ee4505beb6b9da6100ded9ef878fa017973a8d04e4c9361fb4ad`.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub starts: ::std::option::Option<::std::string::String>,
}
///Rollway proposed an intent's next elaboration, the kind that runs it, and holds it for a member's yes.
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
///The id Rollway gives a proposal, a bolt, a unit or an elaboration: 32 lowercase hexadecimal digits, made at random by the host that makes the object.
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
///A member answered a proposal, signed by their key: approved it, sent it back or dropped it, having read its changes up to the number it names. A yes names each unit it makes or changes with the claims the unit makes hold, each by its version.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ProposalAnswered")]
pub struct ProposalAnswered {
    pub answer: Answer,
    ///When it was answered.
    pub at: Time,
    ///The number of the last change the member read, or 0 for none.
    pub changes: i64,
    ///The member's notes, empty where they wrote none.
    pub notes: Words,
    pub proposal: Id,
    pub signature: Signature,
    ///Each unit the yes makes or changes, with the claims it makes hold; empty for a send back or a drop.
    pub units: ::std::vec::Vec<AnsweredUnit>,
}
///A member or an agent changed a proposal that waits for an answer, by one act: a member's act carries their signature and no place, and an agent's its place and no signature.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ProposalChanged")]
pub struct ProposalChanged {
    ///When it was made.
    pub at: Time,
    pub change: Change,
    ///The change's number, from 1 in the proposal's order.
    pub number: i64,
    ///The place of the agent that made the act, or null where a member made it.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub place: ::std::option::Option<::std::string::String>,
    pub proposal: Id,
    ///The member's signature, as `shared.schema.json#/$defs/signature` gives it, where a member made the act, or null where an agent made it.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signature: ::std::option::Option<::std::string::String>,
}
///A planning run or an agent proposed a change to the plan: the repositories it covers, why each is due, each bolt it touches, new or open, and each unit it adds, changes, moves or drops, as it leaves them. It waits for a member's answer.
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
///A unit that a proposal touches, as the proposal leaves it, and what the proposal does to it: adds it, changes it, moves it, or drops it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProposedUnit {
    ///The bolt of its repository that it is in, or null for a chore.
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
    ///The units it waits for.
    pub waits: ::std::vec::Vec<Id>,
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
///Why a proposal is due: a claim stopped holding, a member asked, a signal named the repository, a proposal came back, or a unit came back, with a link to it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Reason {
    ///What it names: the claim that stopped holding, as a record; the ask, the signal, or the proposal or unit that came back, as its source gives it; or null where it names none.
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
///A member's act, signed: an armored SSH signature in the namespace `rollway`, by the member's signing key, over the RFC 8785 canonical JSON of the event's arguments without `signature`. The key it carries names the member, by the key log of the drive's Account.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Signature(pub ::std::string::String);
impl ::std::ops::Deref for Signature {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Signature> for ::std::string::String {
    fn from(value: Signature) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Signature {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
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
///A unit: its id, its repository, its bolt or null for a chore, its name, its kind, its words, its points, the claims it makes hold, and the units it waits for.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Unit {
    ///The bolt of its repository that it is in, or null for a chore.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub bolt: ::std::option::Option<::std::string::String>,
    ///The claims it makes hold, each by its version.
    pub claims: ::std::vec::Vec<Record>,
    pub id: Id,
    pub kind: Kind,
    pub name: Name,
    pub points: Points,
    pub repository: Repository,
    ///The units it waits for.
    pub waits: ::std::vec::Vec<Id>,
    pub words: Words,
}
///A member added a unit to an open bolt, signed by their key.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.UnitAdded")]
pub struct UnitAdded {
    ///When it was added.
    pub at: Time,
    pub signature: Signature,
    ///The unit, whole, whose bolt is open.
    pub unit: Unit,
}
///A unit in flight was dropped: the place that ran it was dropped.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.UnitDropped")]
pub struct UnitDropped {
    ///When it was dropped.
    pub at: Time,
    ///The place whose drop ended it.
    pub place: PlaceId,
    pub unit: Id,
}
///A unit merged: sluice landed its change.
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
    pub unit: Id,
}
///A unit started in flume's place, from the branch Rollway named.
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
    pub unit: Id,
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
                    <::std::vec::Vec<Id> as ::livestore_schema::SchemaType>::schema(),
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
        ])
    }
}
impl ::livestore_schema::SchemaType for Id {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Kind {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Name {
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
            ("waits", <::std::vec::Vec<Id> as ::livestore_schema::SchemaType>::schema()),
            ("words", <Words as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for ProposedUnitDoes {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["add", "change", "move", "drop"])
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
impl ::livestore_schema::SchemaType for Revision {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Signature {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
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
            ("waits", <::std::vec::Vec<Id> as ::livestore_schema::SchemaType>::schema()),
            ("words", <Words as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Words {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 1,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 1's events share: the id Rollway gives each of its objects, a repository, flume's place, a record of Boom's, a kind, a name, words, points, a revision, a branch, a time, an answer, a member's signature, why a proposal is due, a bolt and a unit as a proposal names them, a unit as the yes makes it, and a change to a waiting proposal.\",\n  \"$defs\": {\n    \"id\": {\n      \"description\": \"The id Rollway gives a proposal, a bolt, a unit or an elaboration: 32 lowercase hexadecimal digits, made at random by the host that makes the object.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"repository\": {\n      \"description\": \"A repository, as flume's store names it: `owner/name` on its forge.\",\n      \"type\": \"string\",\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\"\n    },\n    \"place_id\": {\n      \"description\": \"A place, by its id in flume's store: the 32 hexadecimal digits of its launch's trace.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"record\": {\n      \"description\": \"A record of Boom's, a claim or an intent, as Boom cites it: its name in kebab case, `@` and its version, 12 lowercase hexadecimal digits. It never holds the record's words, which Boom keeps.\",\n      \"type\": \"string\",\n      \"maxLength\": 300,\n      \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*@[0-9a-f]{12}$\"\n    },\n    \"kind\": {\n      \"description\": \"A kind, by the name the drive gives it and with no version: the launch picks the kind's version.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[^@]+$\"\n    },\n    \"name\": {\n      \"description\": \"A bolt's or a unit's name, in kebab case, as its branch names it.\",\n      \"type\": \"string\",\n      \"maxLength\": 200,\n      \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n    },\n    \"words\": {\n      \"description\": \"Words a person or an agent wrote: a unit's words, a bolt's goal, or an answer's notes.\",\n      \"type\": \"string\",\n      \"maxLength\": 8000\n    },\n    \"points\": {\n      \"description\": \"A unit's estimate in Flume's points, from 0 to 100, whose scale Rollway's rules check.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 100\n    },\n    \"revision\": {\n      \"description\": \"A commit, by its full id as sluice names it: 40 hexadecimal digits for SHA-1, or 64 for SHA-256.\",\n      \"type\": \"string\",\n      \"pattern\": \"^([0-9a-f]{40}|[0-9a-f]{64})$\"\n    },\n    \"branch\": {\n      \"description\": \"A branch, by its name in git.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 255\n    },\n    \"time\": {\n      \"description\": \"A moment, in RFC 3339 in UTC.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"answer\": {\n      \"description\": \"A member's answer: approved, sent back, or dropped.\",\n      \"type\": \"string\",\n      \"enum\": [\"approved\", \"sent-back\", \"dropped\"]\n    },\n    \"signature\": {\n      \"description\": \"A member's act, signed: an armored SSH signature in the namespace `rollway`, by the member's signing key, over the RFC 8785 canonical JSON of the event's arguments without `signature`. The key it carries names the member, by the key log of the drive's Account.\",\n      \"type\": \"string\",\n      \"maxLength\": 4000,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n[A-Za-z0-9+/=\\n]+\\n-----END SSH SIGNATURE-----\\n?$\"\n    },\n    \"reason\": {\n      \"description\": \"Why a proposal is due: a claim stopped holding, a member asked, a signal named the repository, a proposal came back, or a unit came back, with a link to it.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"why\", \"link\"],\n      \"properties\": {\n        \"why\": {\n          \"description\": \"What made the repository due.\",\n          \"type\": \"string\",\n          \"enum\": [\"not-holding\", \"asked\", \"signal\", \"proposal-back\", \"unit-back\"]\n        },\n        \"link\": {\n          \"description\": \"What it names: the claim that stopped holding, as a record; the ask, the signal, or the proposal or unit that came back, as its source gives it; or null where it names none.\",\n          \"type\": [\"string\", \"null\"],\n          \"minLength\": 1,\n          \"maxLength\": 2000\n        }\n      }\n    },\n    \"bolt\": {\n      \"description\": \"A bolt that a proposal touches: its id, its repository, its name, its goal, and whether the proposal makes it new or adds to it open.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"bolt\", \"repository\", \"name\", \"goal\", \"new\"],\n      \"properties\": {\n        \"bolt\": { \"$ref\": \"#/$defs/id\" },\n        \"repository\": { \"$ref\": \"#/$defs/repository\" },\n        \"name\": { \"$ref\": \"#/$defs/name\" },\n        \"goal\": {\n          \"description\": \"What the bolt delivers once its units have merged.\",\n          \"$ref\": \"#/$defs/words\"\n        },\n        \"new\": {\n          \"description\": \"Whether the proposal makes the bolt, or touches an open one.\",\n          \"type\": \"boolean\"\n        }\n      }\n    },\n    \"unit\": {\n      \"description\": \"A unit: its id, its repository, its bolt or null for a chore, its name, its kind, its words, its points, the claims it makes hold, and the units it waits for.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"id\",\n        \"repository\",\n        \"bolt\",\n        \"name\",\n        \"kind\",\n        \"words\",\n        \"points\",\n        \"claims\",\n        \"waits\"\n      ],\n      \"properties\": {\n        \"id\": { \"$ref\": \"#/$defs/id\" },\n        \"repository\": { \"$ref\": \"#/$defs/repository\" },\n        \"bolt\": {\n          \"description\": \"The bolt of its repository that it is in, or null for a chore.\",\n          \"type\": [\"string\", \"null\"],\n          \"pattern\": \"^[0-9a-f]{32}$\"\n        },\n        \"name\": { \"$ref\": \"#/$defs/name\" },\n        \"kind\": { \"$ref\": \"#/$defs/kind\" },\n        \"words\": { \"$ref\": \"#/$defs/words\" },\n        \"points\": { \"$ref\": \"#/$defs/points\" },\n        \"claims\": {\n          \"description\": \"The claims it makes hold, each by its version.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/record\" }\n        },\n        \"waits\": {\n          \"description\": \"The units it waits for.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/id\" }\n        }\n      }\n    },\n    \"proposed_unit\": {\n      \"description\": \"A unit that a proposal touches, as the proposal leaves it, and what the proposal does to it: adds it, changes it, moves it, or drops it.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"does\",\n        \"id\",\n        \"repository\",\n        \"bolt\",\n        \"name\",\n        \"kind\",\n        \"words\",\n        \"points\",\n        \"claims\",\n        \"waits\"\n      ],\n      \"properties\": {\n        \"does\": {\n          \"description\": \"What the proposal does to the unit.\",\n          \"type\": \"string\",\n          \"enum\": [\"add\", \"change\", \"move\", \"drop\"]\n        },\n        \"id\": { \"$ref\": \"#/$defs/id\" },\n        \"repository\": { \"$ref\": \"#/$defs/repository\" },\n        \"bolt\": {\n          \"description\": \"The bolt of its repository that it is in, or null for a chore.\",\n          \"type\": [\"string\", \"null\"],\n          \"pattern\": \"^[0-9a-f]{32}$\"\n        },\n        \"name\": { \"$ref\": \"#/$defs/name\" },\n        \"kind\": { \"$ref\": \"#/$defs/kind\" },\n        \"words\": { \"$ref\": \"#/$defs/words\" },\n        \"points\": { \"$ref\": \"#/$defs/points\" },\n        \"claims\": {\n          \"description\": \"The claims it makes hold, each by its version.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/record\" }\n        },\n        \"waits\": {\n          \"description\": \"The units it waits for.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/id\" }\n        }\n      }\n    },\n    \"answered_unit\": {\n      \"description\": \"A unit that a proposal's yes makes or changes, with the claims it makes hold, each by its version.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"unit\", \"claims\"],\n      \"properties\": {\n        \"unit\": { \"$ref\": \"#/$defs/id\" },\n        \"claims\": {\n          \"description\": \"The claims the unit makes hold, each by its version.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/record\" }\n        }\n      }\n    },\n    \"change\": {\n      \"description\": \"One member's or agent's act on a waiting proposal: move a unit to a bolt of its repository or make it a chore, make a new bolt, rename a unit or a bolt, change a unit's kind, points or waits, drop a unit, or add new work that joins the proposal.\",\n      \"oneOf\": [\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"unit\", \"bolt\"],\n          \"properties\": {\n            \"act\": { \"const\": \"move\" },\n            \"unit\": { \"$ref\": \"#/$defs/id\" },\n            \"bolt\": {\n              \"description\": \"The bolt of its repository it moves to, or null to make it a chore.\",\n              \"type\": [\"string\", \"null\"],\n              \"pattern\": \"^[0-9a-f]{32}$\"\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"bolt\", \"repository\", \"name\", \"goal\"],\n          \"properties\": {\n            \"act\": { \"const\": \"new-bolt\" },\n            \"bolt\": { \"$ref\": \"#/$defs/id\" },\n            \"repository\": { \"$ref\": \"#/$defs/repository\" },\n            \"name\": { \"$ref\": \"#/$defs/name\" },\n            \"goal\": { \"$ref\": \"#/$defs/words\" }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"unit\", \"name\"],\n          \"properties\": {\n            \"act\": { \"const\": \"rename-unit\" },\n            \"unit\": { \"$ref\": \"#/$defs/id\" },\n            \"name\": { \"$ref\": \"#/$defs/name\" }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"bolt\", \"name\"],\n          \"properties\": {\n            \"act\": { \"const\": \"rename-bolt\" },\n            \"bolt\": { \"$ref\": \"#/$defs/id\" },\n            \"name\": { \"$ref\": \"#/$defs/name\" }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"unit\", \"kind\"],\n          \"properties\": {\n            \"act\": { \"const\": \"kind\" },\n            \"unit\": { \"$ref\": \"#/$defs/id\" },\n            \"kind\": { \"$ref\": \"#/$defs/kind\" }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"unit\", \"points\"],\n          \"properties\": {\n            \"act\": { \"const\": \"points\" },\n            \"unit\": { \"$ref\": \"#/$defs/id\" },\n            \"points\": { \"$ref\": \"#/$defs/points\" }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"unit\", \"waits\"],\n          \"properties\": {\n            \"act\": { \"const\": \"waits\" },\n            \"unit\": { \"$ref\": \"#/$defs/id\" },\n            \"waits\": {\n              \"type\": \"array\",\n              \"items\": { \"$ref\": \"#/$defs/id\" }\n            }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"unit\"],\n          \"properties\": {\n            \"act\": { \"const\": \"drop\" },\n            \"unit\": { \"$ref\": \"#/$defs/id\" }\n          }\n        },\n        {\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\"act\", \"unit\"],\n          \"properties\": {\n            \"act\": { \"const\": \"add\" },\n            \"unit\": {\n              \"description\": \"The new work, whole, which joins the waiting proposal marked as added.\",\n              \"$ref\": \"#/$defs/unit\"\n            }\n          }\n        }\n      ]\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "BoltClosed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A bolt closed\",\n  \"description\": \"A bolt closed: its branch landed, with each of its units merged or dropped.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"bolt\", \"branch\", \"revision\", \"at\"],\n  \"properties\": {\n    \"bolt\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"branch\": {\n      \"description\": \"The branch its close landed on.\",\n      \"$ref\": \"shared.schema.json#/$defs/branch\"\n    },\n    \"revision\": {\n      \"description\": \"The revision its close landed as.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"at\": { \"description\": \"When it closed.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n      \"branch\": \"main\",\n      \"revision\": \"4f2a9c1e0b7d3a5f6c8e9d0a1b2c3d4e5f6a7b8c\",\n      \"at\": \"2026-12-12T16:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BoltHeld",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A bolt held\",\n  \"description\": \"A member held a bolt, in their own name and with no signature: no unit of it starts until it is released.\",\n  \"x-permission\": \"boomdrive.rail.answer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"bolt\", \"by\", \"at\"],\n  \"properties\": {\n    \"bolt\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"by\": { \"description\": \"The member's id.\", \"type\": \"string\", \"minLength\": 1, \"maxLength\": 200 },\n    \"at\": { \"description\": \"When it was held.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n      \"by\": \"member-7f3a\",\n      \"at\": \"2026-12-10T12:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BoltMoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A bolt moved in line\",\n  \"description\": \"A member or an agent moved a bolt in its repository's line: a member's move carries their signature and no place, and an agent's its place and no signature.\",\n  \"x-permission\": \"rollway.plan\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"bolt\", \"after\", \"place\", \"signature\", \"at\"],\n  \"properties\": {\n    \"bolt\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"after\": {\n      \"description\": \"The bolt of its repository it now comes after in line, or null for the line's head.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"place\": {\n      \"description\": \"The place of the agent that made the act, or null where a member made it.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"signature\": {\n      \"description\": \"The member's signature, as `shared.schema.json#/$defs/signature` gives it, where a member made the act, or null where an agent made it.\",\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 4000,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n[A-Za-z0-9+/=\\n]+\\n-----END SSH SIGNATURE-----\\n?$\"\n    },\n    \"at\": { \"description\": \"When it was moved.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"bolt\": \"7c9e0b2d4f6a8c1e3b5d7f9a0c2e4b6d\",\n      \"after\": null,\n      \"place\": null,\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAg16wvpfZPiDdJrhQ0z4G+i2L5PM\\nwS+ytCyYqpetFtXPYAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEALunIn9RlH+NKZaEA76zA0QtoHT7LYxLXq4GYzsggqt8gYatkgefZbl+68ru\\nD3R6VtAKm5UC49G//gKA6T42sO\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-10T11:10:00Z\"\n    },\n    {\n      \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n      \"after\": \"7c9e0b2d4f6a8c1e3b5d7f9a0c2e4b6d\",\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"signature\": null,\n      \"at\": \"2026-12-10T11:11:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "BoltReleased",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A bolt released\",\n  \"description\": \"A member released a held bolt, in their own name and with no signature.\",\n  \"x-permission\": \"boomdrive.rail.answer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"bolt\", \"by\", \"at\"],\n  \"properties\": {\n    \"bolt\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"by\": { \"description\": \"The member's id.\", \"type\": \"string\", \"minLength\": 1, \"maxLength\": 200 },\n    \"at\": { \"description\": \"When it was released.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n      \"by\": \"member-7f3a\",\n      \"at\": \"2026-12-10T12:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ElaborationAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An intent's next elaboration answered\",\n  \"description\": \"A member answered an intent's next elaboration, signed by their key: approved it, sent it back or dropped it.\",\n  \"x-permission\": \"rollway.answer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"elaboration\", \"answer\", \"notes\", \"signature\", \"at\"],\n  \"properties\": {\n    \"elaboration\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"answer\": { \"$ref\": \"shared.schema.json#/$defs/answer\" },\n    \"starts\": {\n      \"description\": \"The digest of what the yes starts: the SHA-256, 64 lowercase hexadecimal characters, of the RFC 8785 canonical JSON, in UTF-8, of one object. It holds `intent`, the intent's version, `<name>@<version>`; `kind`, the kind that runs, with its source and its version, such as `boomdrive/research@4` (`v1.ElaborationProposed` names it with no version); and `repository`, `<owner>/<name>`. Where the person was asked questions with it, it also holds `questions`, the SHA-256, written the same way, of the canonical JSON of their `set`, and `answers`, their `answers`, both as version 1 of `formats/questions` gives them. Left out where the answer starts nothing. A reader takes no notice of it beside another answer than `approved`. For example, `{\\\"answers\\\":{\\\"who\\\":{\\\"options\\\":[\\\"second-person\\\"]}},\\\"intent\\\":\\\"checkout-in-under-a-minute@7c41d0e2a9b3\\\",\\\"kind\\\":\\\"boomdrive/research@4\\\",\\\"questions\\\":\\\"3f1c5b0e9a7d42c8b6e4f0a1d2c3958776655443322110ffeeddccbbaa998877\\\",\\\"repository\\\":\\\"acme/shop\\\"}` gives `baf505108f58ee4505beb6b9da6100ded9ef878fa017973a8d04e4c9361fb4ad`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{64}$\",\n      \"examples\": [\"baf505108f58ee4505beb6b9da6100ded9ef878fa017973a8d04e4c9361fb4ad\"]\n    },\n    \"notes\": {\n      \"description\": \"The member's notes, empty where they wrote none.\",\n      \"$ref\": \"shared.schema.json#/$defs/words\"\n    },\n    \"signature\": { \"$ref\": \"shared.schema.json#/$defs/signature\" },\n    \"at\": { \"description\": \"When it was answered.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"elaboration\": \"4e6a8c0b2d4f6a8c1e3b5d7f9a0c2e4b\",\n      \"answer\": \"approved\",\n      \"notes\": \"\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAg16wvpfZPiDdJrhQ0z4G+i2L5PM\\nwS+ytCyYqpetFtXPYAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEBQ2WTAFspK/GC+2tPWL5z84xJnci0cpXv2UxXIsXzPpXbbV2GTOyk7B07vee\\nbUqZnfBS3TCRsQYJvi8XB4MSkM\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-10T10:05:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ElaborationProposed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An intent's next elaboration proposed\",\n  \"description\": \"Rollway proposed an intent's next elaboration, the kind that runs it, and holds it for a member's yes.\",\n  \"x-permission\": \"rollway.propose\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"elaboration\", \"subject\", \"intents\", \"kind\", \"place\", \"at\"],\n  \"properties\": {\n    \"elaboration\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"subject\": {\n      \"description\": \"The elaboration in one line, what it is about: the name that each surface shows of it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 80,\n      \"pattern\": \"^[^\\\\r\\\\n]+$\",\n      \"examples\": [\"?\", \"Which acts a member signs, with which of their keys, and what a page says of all\"]\n    },\n    \"intents\": {\n      \"description\": \"The intents that the elaboration covers, one or more, each as Boom cites it.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/record\" }\n    },\n    \"kind\": {\n      \"description\": \"The kind the elaboration runs as.\",\n      \"$ref\": \"shared.schema.json#/$defs/kind\"\n    },\n    \"place\": {\n      \"description\": \"The place of the planning run or the agent that proposed it, or null where none did.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"at\": { \"description\": \"When it was proposed.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"elaboration\": \"4e6a8c0b2d4f6a8c1e3b5d7f9a0c2e4b\",\n      \"subject\": \"Which acts a member signs, and with which key\",\n      \"intents\": [\"members-sign-every-act@5e6f7a8b9c0d\"],\n      \"kind\": \"elaboration\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"at\": \"2026-12-10T10:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ProposalAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A proposal answered\",\n  \"description\": \"A member answered a proposal, signed by their key: approved it, sent it back or dropped it, having read its changes up to the number it names. A yes names each unit it makes or changes with the claims the unit makes hold, each by its version.\",\n  \"x-permission\": \"rollway.answer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"proposal\", \"answer\", \"changes\", \"units\", \"notes\", \"signature\", \"at\"],\n  \"properties\": {\n    \"proposal\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"answer\": { \"$ref\": \"shared.schema.json#/$defs/answer\" },\n    \"changes\": {\n      \"description\": \"The number of the last change the member read, or 0 for none.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"units\": {\n      \"description\": \"Each unit the yes makes or changes, with the claims it makes hold; empty for a send back or a drop.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/answered_unit\" }\n    },\n    \"notes\": {\n      \"description\": \"The member's notes, empty where they wrote none.\",\n      \"$ref\": \"shared.schema.json#/$defs/words\"\n    },\n    \"signature\": { \"$ref\": \"shared.schema.json#/$defs/signature\" },\n    \"at\": { \"description\": \"When it was answered.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"proposal\": \"5d2c8e1f0a9b4c3d7e6f1a2b3c4d5e6f\",\n      \"answer\": \"approved\",\n      \"changes\": 4,\n      \"units\": [\n        {\n          \"unit\": \"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\",\n          \"claims\": [\"a-member-signs-every-act-with-a-passkey@0c1d2e3f4a5b\"]\n        },\n        {\n          \"unit\": \"9f1e2d3c4b5a69788796a5b4c3d2e1f0\",\n          \"claims\": [\"a-member-signs-every-act-with-a-passkey@0c1d2e3f4a5b\"]\n        },\n        {\n          \"unit\": \"1a3c5e7b9d0f2a4c6e8b1d3f5a7c9e2b\",\n          \"claims\": [\"a-promotion-names-its-claims@6a7b8c9d0e1f\"]\n        },\n        {\n          \"unit\": \"3f5a7c9e1b3d5f7a9c0e2b4d6f8a1c3e\",\n          \"claims\": [\"an-owner-adds-and-removes-a-key@2d3e4f5a6b7c\"]\n        }\n      ],\n      \"notes\": \"\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAg16wvpfZPiDdJrhQ0z4G+i2L5PM\\nwS+ytCyYqpetFtXPYAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEAeDCpxRbpPC7xQE8Wewf3a27xEMOFSf5gAfkThWAwuALrWdqFy66nVPexzIB\\nsnZjkl8iH7D2lfAeZJK7pqNwMB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-10T09:30:00Z\"\n    },\n    {\n      \"proposal\": \"e1f2a3b4c5d6e7f8091a2b3c4d5e6f70\",\n      \"answer\": \"sent-back\",\n      \"changes\": 0,\n      \"units\": [],\n      \"notes\": \"Make it a unit of the parser's bolt.\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAg16wvpfZPiDdJrhQ0z4G+i2L5PM\\nwS+ytCyYqpetFtXPYAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEAkUO4rDe4fgjnZk+8lHpNTPxdB+ygAPukhf30p3mbHNK17l387XRDE01R0TH\\nD59GTWV1tYuIxqPUJGcD++7WcG\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-10T09:31:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ProposalChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A change to a waiting proposal\",\n  \"description\": \"A member or an agent changed a proposal that waits for an answer, by one act: a member's act carries their signature and no place, and an agent's its place and no signature.\",\n  \"x-permission\": \"rollway.propose\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"proposal\", \"number\", \"change\", \"place\", \"signature\", \"at\"],\n  \"properties\": {\n    \"proposal\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"number\": {\n      \"description\": \"The change's number, from 1 in the proposal's order.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"change\": { \"$ref\": \"shared.schema.json#/$defs/change\" },\n    \"place\": {\n      \"description\": \"The place of the agent that made the act, or null where a member made it.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"signature\": {\n      \"description\": \"The member's signature, as `shared.schema.json#/$defs/signature` gives it, where a member made the act, or null where an agent made it.\",\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 4000,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n[A-Za-z0-9+/=\\n]+\\n-----END SSH SIGNATURE-----\\n?$\"\n    },\n    \"at\": { \"description\": \"When it was made.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"proposal\": \"5d2c8e1f0a9b4c3d7e6f1a2b3c4d5e6f\",\n      \"number\": 1,\n      \"change\": { \"act\": \"points\", \"unit\": \"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\", \"points\": 5 },\n      \"place\": null,\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAg16wvpfZPiDdJrhQ0z4G+i2L5PM\\nwS+ytCyYqpetFtXPYAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAECI/oQYVL1D88P91wp7xwLltlyvqdV3ehRB3jX7DqGRCjHl+dt7wJo4LfJ+Me\\nBCiUramPD9tlYFq7OVFsO7mA0B\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-10T09:10:00Z\"\n    },\n    {\n      \"proposal\": \"5d2c8e1f0a9b4c3d7e6f1a2b3c4d5e6f\",\n      \"number\": 2,\n      \"change\": {\n        \"act\": \"add\",\n        \"unit\": {\n          \"id\": \"3f5a7c9e1b3d5f7a9c0e2b4d6f8a1c3e\",\n          \"repository\": \"boomdrivedev/boomdrive-cloud\",\n          \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n          \"name\": \"a-keys-add-and-removal\",\n          \"kind\": \"change\",\n          \"words\": \"A key's add and its removal, each signed by an owner.\",\n          \"points\": 3,\n          \"claims\": [\"an-owner-adds-and-removes-a-key@2d3e4f5a6b7c\"],\n          \"waits\": [\"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\"]\n        }\n      },\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"signature\": null,\n      \"at\": \"2026-12-10T09:12:00Z\"\n    },\n    {\n      \"proposal\": \"5d2c8e1f0a9b4c3d7e6f1a2b3c4d5e6f\",\n      \"number\": 3,\n      \"change\": {\n        \"act\": \"new-bolt\",\n        \"bolt\": \"7c9e0b2d4f6a8c1e3b5d7f9a0c2e4b6d\",\n        \"repository\": \"boomdrivedev/boomdrive-cloud\",\n        \"name\": \"an-owner-manages-the-keys\",\n        \"goal\": \"An owner adds and removes each member's key.\"\n      },\n      \"place\": null,\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAg16wvpfZPiDdJrhQ0z4G+i2L5PM\\nwS+ytCyYqpetFtXPYAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEAkqzQhVdraEI2FCnrCTMaqlvnO92N9B0mGWkkIC+Z93slq+roKHYwj2POJpx\\n9B/eS3qw2uyThDpGEdr3M/YSAO\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-10T09:14:00Z\"\n    },\n    {\n      \"proposal\": \"5d2c8e1f0a9b4c3d7e6f1a2b3c4d5e6f\",\n      \"number\": 4,\n      \"change\": {\n        \"act\": \"move\",\n        \"unit\": \"3f5a7c9e1b3d5f7a9c0e2b4d6f8a1c3e\",\n        \"bolt\": \"7c9e0b2d4f6a8c1e3b5d7f9a0c2e4b6d\"\n      },\n      \"place\": null,\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAg16wvpfZPiDdJrhQ0z4G+i2L5PM\\nwS+ytCyYqpetFtXPYAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEAMD7p9Va7Bh5iff3fh6UNAPK3BgFnSmjwTuD6lHZoEe0QcYRAI8VNGyQDp5v\\nod/aUlQGRGXgiT8qIijBkZIZMG\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-10T09:15:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ProposalMade",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A proposal made\",\n  \"description\": \"A planning run or an agent proposed a change to the plan: the repositories it covers, why each is due, each bolt it touches, new or open, and each unit it adds, changes, moves or drops, as it leaves them. It waits for a member's answer.\",\n  \"x-permission\": \"rollway.propose\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"proposal\", \"repositories\", \"place\", \"point\", \"reasons\", \"bolts\", \"units\", \"at\"],\n  \"properties\": {\n    \"proposal\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"repositories\": {\n      \"description\": \"The repositories it covers, one or more.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/repository\" }\n    },\n    \"place\": {\n      \"description\": \"The place of the planning run or the agent that made it, or null where none did.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"point\": {\n      \"description\": \"How many events of Rollway's store it was made after.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"reasons\": {\n      \"description\": \"Why each repository is due.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/reason\" }\n    },\n    \"bolts\": {\n      \"description\": \"Each bolt it touches.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/bolt\" }\n    },\n    \"units\": {\n      \"description\": \"Each unit it touches.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/proposed_unit\" }\n    },\n    \"at\": { \"description\": \"When it was made.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"proposal\": \"5d2c8e1f0a9b4c3d7e6f1a2b3c4d5e6f\",\n      \"repositories\": [\"boomdrivedev/boomdrive-cloud\", \"boomdrivedev/timber\"],\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"point\": 41,\n      \"reasons\": [\n        { \"why\": \"not-holding\", \"link\": \"a-member-signs-every-act-with-a-passkey@0c1d2e3f4a5b\" },\n        { \"why\": \"asked\", \"link\": null }\n      ],\n      \"bolts\": [\n        {\n          \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n          \"repository\": \"boomdrivedev/boomdrive-cloud\",\n          \"name\": \"a-member-signs-with-a-passkey\",\n          \"goal\": \"Every act a member signs is signed with their passkey.\",\n          \"new\": true\n        },\n        {\n          \"bolt\": \"2b4d6f8a0c1e3a5c7e9b1d3f5a7c9e0b\",\n          \"repository\": \"boomdrivedev/timber\",\n          \"name\": \"a-promotion-names-its-claims\",\n          \"goal\": \"A promotion names the claims it makes hold.\",\n          \"new\": true\n        }\n      ],\n      \"units\": [\n        {\n          \"does\": \"add\",\n          \"id\": \"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\",\n          \"repository\": \"boomdrivedev/boomdrive-cloud\",\n          \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n          \"name\": \"the-page-signs-accept-with-the-passkey\",\n          \"kind\": \"change\",\n          \"words\": \"The page signs a member's accept with their passkey.\",\n          \"points\": 3,\n          \"claims\": [\"a-member-signs-every-act-with-a-passkey@0c1d2e3f4a5b\"],\n          \"waits\": []\n        },\n        {\n          \"does\": \"add\",\n          \"id\": \"9f1e2d3c4b5a69788796a5b4c3d2e1f0\",\n          \"repository\": \"boomdrivedev/boomdrive-cloud\",\n          \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n          \"name\": \"send-back-and-drop-sign-the-same-way\",\n          \"kind\": \"change\",\n          \"words\": \"Send back and Drop sign as Accept does.\",\n          \"points\": 2,\n          \"claims\": [\"a-member-signs-every-act-with-a-passkey@0c1d2e3f4a5b\"],\n          \"waits\": [\"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\"]\n        },\n        {\n          \"does\": \"add\",\n          \"id\": \"1a3c5e7b9d0f2a4c6e8b1d3f5a7c9e2b\",\n          \"repository\": \"boomdrivedev/timber\",\n          \"bolt\": \"2b4d6f8a0c1e3a5c7e9b1d3f5a7c9e0b\",\n          \"name\": \"a-promotion-names-its-claims\",\n          \"kind\": \"change\",\n          \"words\": \"Each promotion names the claims its version makes hold.\",\n          \"points\": 5,\n          \"claims\": [\"a-promotion-names-its-claims@6a7b8c9d0e1f\"],\n          \"waits\": []\n        }\n      ],\n      \"at\": \"2026-12-10T09:00:00Z\"\n    },\n    {\n      \"proposal\": \"e1f2a3b4c5d6e7f8091a2b3c4d5e6f70\",\n      \"repositories\": [\"boomdrivedev/flume\"],\n      \"place\": null,\n      \"point\": 57,\n      \"reasons\": [\n        { \"why\": \"signal\", \"link\": \"https://github.com/boomdrivedev/flume/issues/12\" }\n      ],\n      \"bolts\": [],\n      \"units\": [\n        {\n          \"does\": \"add\",\n          \"id\": \"6b8d0f2a4c6e8b1d3f5a7c9e0b2d4f6a\",\n          \"repository\": \"boomdrivedev/flume\",\n          \"bolt\": null,\n          \"name\": \"move-to-the-next-version-of-its-parser\",\n          \"kind\": \"chore\",\n          \"words\": \"Move to the next version of its parser.\",\n          \"points\": 1,\n          \"claims\": [],\n          \"waits\": []\n        }\n      ],\n      \"at\": \"2026-12-10T09:05:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "UnitAdded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A unit added to an open bolt\",\n  \"description\": \"A member added a unit to an open bolt, signed by their key.\",\n  \"x-permission\": \"rollway.plan\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"unit\", \"signature\", \"at\"],\n  \"properties\": {\n    \"unit\": {\n      \"description\": \"The unit, whole, whose bolt is open.\",\n      \"$ref\": \"shared.schema.json#/$defs/unit\"\n    },\n    \"signature\": { \"$ref\": \"shared.schema.json#/$defs/signature\" },\n    \"at\": { \"description\": \"When it was added.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"unit\": {\n        \"id\": \"5a7c9e1b3d5f7a9c0e2b4d6f8a1c3e5b\",\n        \"repository\": \"boomdrivedev/boomdrive-cloud\",\n        \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n        \"name\": \"the-page-shows-who-signed\",\n        \"kind\": \"change\",\n        \"words\": \"The page shows the member whose key signed each act.\",\n        \"points\": 2,\n        \"claims\": [\"a-member-signs-every-act-with-a-passkey@0c1d2e3f4a5b\"],\n        \"waits\": [\"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\"]\n      },\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAg16wvpfZPiDdJrhQ0z4G+i2L5PM\\nwS+ytCyYqpetFtXPYAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEBJBtDqT3hgl4Ykz4DwjtMiMqqhaaadaBz0tr2P6QbHtD7gSXRy8NIDpbwF7+\\nYPT0TBn89EpRm1zI/GgU1vBRkM\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-10T11:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "UnitDropped",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A unit dropped\",\n  \"description\": \"A unit in flight was dropped: the place that ran it was dropped.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"unit\", \"place\", \"at\"],\n  \"properties\": {\n    \"unit\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"place\": {\n      \"description\": \"The place whose drop ended it.\",\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"at\": { \"description\": \"When it was dropped.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"unit\": \"9f1e2d3c4b5a69788796a5b4c3d2e1f0\",\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"at\": \"2026-12-11T11:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "UnitMerged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A unit merged\",\n  \"description\": \"A unit merged: sluice landed its change.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"unit\", \"branch\", \"revision\", \"at\"],\n  \"properties\": {\n    \"unit\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"branch\": {\n      \"description\": \"The branch sluice landed it on.\",\n      \"$ref\": \"shared.schema.json#/$defs/branch\"\n    },\n    \"revision\": {\n      \"description\": \"The revision sluice landed it as.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"at\": { \"description\": \"When it merged.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"unit\": \"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\",\n      \"branch\": \"bolt/a-member-signs-with-a-passkey\",\n      \"revision\": \"77b0e3d9a1c2b3d4e5f6a7b8c9d0e1f2a3b4c5d6\",\n      \"at\": \"2026-12-11T10:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "UnitStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A unit started\",\n  \"description\": \"A unit started in flume's place, from the branch Rollway named.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"unit\", \"place\", \"branch\", \"at\"],\n  \"properties\": {\n    \"unit\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"place\": {\n      \"description\": \"flume's place that runs it.\",\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"branch\": { \"description\": \"The branch it starts from.\", \"$ref\": \"shared.schema.json#/$defs/branch\" },\n    \"at\": { \"description\": \"When it started.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"unit\": \"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"branch\": \"bolt/a-member-signs-with-a-passkey\",\n      \"at\": \"2026-12-10T13:00:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};

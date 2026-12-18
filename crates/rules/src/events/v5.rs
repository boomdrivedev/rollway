// Written by `weir schema gen` from version 5 of the store's schema. Do not edit it by hand.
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
#[serde(deny_unknown_fields)]
pub struct AnsweredUnit {
    ///The claims the unit makes hold, each by its version.
    pub claims: ::std::vec::Vec<Record>,
    pub unit: Id,
}
///Rollway took a bolt's owner from it because the member who owned it left the Account, by the entry of the account's ledger that removed them. The bolt and its open units have no owner and are everyone's, and each approval the member gave still counts. Rollway writes it in place of a `v4.BoltOwned` naming no owner, and a reader takes it as the bolt's newest owner, none.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v5.BoltUnowned")]
#[serde(deny_unknown_fields)]
pub struct BoltUnowned {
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
///One part of a proposal: the work of one owner's intents, which takes its own yes. Each unit is in the part of the owner of the intent it comes from.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Part {
    ///Each bolt it touches. A bolt that holds units of two parts is in each.
    pub bolts: ::std::vec::Vec<Id>,
    ///The intents its work comes from, each by its version; empty for work of no intent.
    pub intents: ::std::vec::Vec<Record>,
    ///The owner of the intents its work comes from, by their id, or null for work of no owner, such as a chore from a signal. The owner names the part, and never who may answer it.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub owner: ::std::option::Option<::std::string::String>,
    ///Each unit it touches.
    pub units: ::std::vec::Vec<Id>,
}
///A member answered one part of a proposal, signed by their key: approved it, sent it back or dropped it, having read the proposal's changes up to the number it names. Any member with access answers any part. A yes names each unit of the part it makes or changes with the claims the unit makes hold, and the plan changes once every part has a yes, in one change. A send back returns the proposal to the planner, and each part that the planner leaves as it was keeps its yes.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v5.PartAnswered")]
#[serde(deny_unknown_fields)]
pub struct PartAnswered {
    pub answer: Answer,
    ///When it was answered.
    pub at: Time,
    ///The number of the last change the member read, or 0 for none.
    pub changes: i64,
    ///The member's notes, empty where they wrote none.
    pub notes: Words,
    ///The owner of the part it answers, by their id, or null for the part of no owner. The owner names the part, and never who may answer it.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub owner: ::std::option::Option<::std::string::String>,
    pub proposal: Id,
    pub signature: Signature,
    ///Each unit of the part that the yes makes or changes, with the claims it makes hold; empty for a send back or a drop.
    pub units: ::std::vec::Vec<AnsweredUnit>,
}
///Rollway set a proposal's parts, one for each owner of the intents its work comes from, as of one of its changes. Each unit is in the part of the owner of the intent it comes from, and a bolt that holds units of two parts is in each. A proposal of one owner's work has one part, and a reader takes a proposal's newest parts.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v5.ProposalPartsSet")]
#[serde(deny_unknown_fields)]
pub struct ProposalPartsSet {
    ///When Rollway set them.
    pub at: Time,
    ///The number of the proposal's last change that the parts follow, or 0 for the proposal as made.
    pub change: i64,
    ///Each part, one for each owner.
    pub parts: ::std::vec::Vec<Part>,
    pub proposal: Id,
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
///An open unit of a bolt left with no owner: its id and its name.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct UnownedUnit {
    pub name: Name,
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
impl ::livestore_schema::SchemaType for Branch {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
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
impl ::livestore_schema::SchemaType for Member {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Name {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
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
impl ::livestore_schema::SchemaType for UnownedUnit {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("name", <Name as ::livestore_schema::SchemaType>::schema()),
            ("unit", <Id as ::livestore_schema::SchemaType>::schema()),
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
    number: 5,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 5's events share: the id Rollway gives each of its objects, a repository, a name, a record of Boom's, a time, words, a member's signature, an answer and a unit as a yes makes it, each as version 1's are, a branch and a member, each as version 2's are, one part of a proposal, an entry of the account's ledger, and an open unit of a bolt left with no owner.\",\n  \"$defs\": {\n    \"id\": {\n      \"description\": \"The id Rollway gives a proposal, a bolt, a unit or an elaboration: 32 lowercase hexadecimal digits, made at random by the host that makes the object.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"repository\": {\n      \"description\": \"A repository, as flume's store names it: `owner/name` on its forge.\",\n      \"type\": \"string\",\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\"\n    },\n    \"name\": {\n      \"description\": \"A bolt's or a unit's name, in kebab case, as its branch names it.\",\n      \"type\": \"string\",\n      \"maxLength\": 200,\n      \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n    },\n    \"record\": {\n      \"description\": \"A record of Boom's, a claim or an intent, as Boom cites it: its name in kebab case, `@` and its version, 12 lowercase hexadecimal digits. It never holds the record's words, which Boom keeps.\",\n      \"type\": \"string\",\n      \"maxLength\": 300,\n      \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*@[0-9a-f]{12}$\"\n    },\n    \"time\": {\n      \"description\": \"A moment, in RFC 3339 in UTC.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"words\": {\n      \"description\": \"Words a person or an agent wrote: a unit's words, a bolt's goal, or an answer's notes.\",\n      \"type\": \"string\",\n      \"maxLength\": 8000\n    },\n    \"signature\": {\n      \"description\": \"A member's act, signed: an armored SSH signature in the namespace `rollway`, by the member's signing key, over the RFC 8785 canonical JSON of the event's arguments without `signature`. The key it carries names the member, by the key log of the drive's Account.\",\n      \"type\": \"string\",\n      \"maxLength\": 4000,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n[A-Za-z0-9+/=\\n]+\\n-----END SSH SIGNATURE-----\\n?$\"\n    },\n    \"answer\": {\n      \"description\": \"A member's answer: approved, sent back, or dropped.\",\n      \"type\": \"string\",\n      \"enum\": [\"approved\", \"sent-back\", \"dropped\"]\n    },\n    \"answered_unit\": {\n      \"description\": \"A unit that a proposal's yes makes or changes, with the claims it makes hold, each by its version.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"unit\", \"claims\"],\n      \"properties\": {\n        \"unit\": { \"$ref\": \"#/$defs/id\" },\n        \"claims\": {\n          \"description\": \"The claims the unit makes hold, each by its version.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/record\" }\n        }\n      }\n    },\n    \"branch\": {\n      \"description\": \"A branch, by its name in git.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 255\n    },\n    \"member\": {\n      \"description\": \"A member, by their id.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"part\": {\n      \"description\": \"One part of a proposal: the work of one owner's intents, which takes its own yes. Each unit is in the part of the owner of the intent it comes from.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"owner\", \"intents\", \"bolts\", \"units\"],\n      \"properties\": {\n        \"owner\": {\n          \"description\": \"The owner of the intents its work comes from, by their id, or null for work of no owner, such as a chore from a signal. The owner names the part, and never who may answer it.\",\n          \"type\": [\"string\", \"null\"],\n          \"minLength\": 1,\n          \"maxLength\": 200\n        },\n        \"intents\": {\n          \"description\": \"The intents its work comes from, each by its version; empty for work of no intent.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/record\" }\n        },\n        \"bolts\": {\n          \"description\": \"Each bolt it touches. A bolt that holds units of two parts is in each.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/id\" }\n        },\n        \"units\": {\n          \"description\": \"Each unit it touches.\",\n          \"type\": \"array\",\n          \"items\": { \"$ref\": \"#/$defs/id\" }\n        }\n      }\n    },\n    \"entry\": {\n      \"description\": \"An entry of the account's ledger, by its leaf's digest as the ledger writes an entry's: `sha256:` and 64 lowercase hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"unowned_unit\": {\n      \"description\": \"An open unit of a bolt left with no owner: its id and its name.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"unit\", \"name\"],\n      \"properties\": {\n        \"unit\": { \"$ref\": \"#/$defs/id\" },\n        \"name\": { \"$ref\": \"#/$defs/name\" }\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "BoltUnowned",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A bolt left with no owner\",\n  \"description\": \"Rollway took a bolt's owner from it because the member who owned it left the Account, by the entry of the account's ledger that removed them. The bolt and its open units have no owner and are everyone's, and each approval the member gave still counts. Rollway writes it in place of a `v4.BoltOwned` naming no owner, and a reader takes it as the bolt's newest owner, none.\",\n  \"x-permission\": \"rollway.plan\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"bolt\", \"repository\", \"branch\", \"member\", \"entry\", \"units\", \"at\"],\n  \"properties\": {\n    \"bolt\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"repository\": {\n      \"description\": \"The bolt's repository.\",\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"branch\": {\n      \"description\": \"The bolt's branch, the one Rollway asks flume to run its units from.\",\n      \"$ref\": \"shared.schema.json#/$defs/branch\"\n    },\n    \"member\": {\n      \"description\": \"The member who owned the bolt and left the Account, by their id.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"entry\": {\n      \"description\": \"The entry of the account's ledger that removed the member.\",\n      \"$ref\": \"shared.schema.json#/$defs/entry\"\n    },\n    \"units\": {\n      \"description\": \"Each open unit of the bolt, which has no owner and is everyone's with it; empty where none is open.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/unowned_unit\" }\n    },\n    \"at\": { \"description\": \"When Rollway took the owner.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"bolt\": \"7c9e0b2d4f6a8c1e3b5d7f9a0c2e4b6d\",\n      \"repository\": \"boomdrivedev/boomdrive-cloud\",\n      \"branch\": \"bolt/a-member-signs-with-a-passkey\",\n      \"member\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n      \"entry\": \"sha256:4d1f8a2c6b9e0d3f7a5c1e8b2d6f0a4c9e3b7d1f5a8c2e6b0d4f9a3c7e1b5d82\",\n      \"units\": [{ \"unit\": \"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\", \"name\": \"each-act-is-signed\" }],\n      \"at\": \"2026-12-14T11:00:00Z\"\n    },\n    {\n      \"bolt\": \"2b4d6f8a0c1e3a5c7e9b1d3f5a7c9e0b\",\n      \"repository\": \"boomdrivedev/boomdrive\",\n      \"branch\": \"bolt/a-promotion-names-what-it-makes-hold\",\n      \"member\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n      \"entry\": \"sha256:4d1f8a2c6b9e0d3f7a5c1e8b2d6f0a4c9e3b7d1f5a8c2e6b0d4f9a3c7e1b5d82\",\n      \"units\": [],\n      \"at\": \"2026-12-14T11:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PartAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A proposal's part answered\",\n  \"description\": \"A member answered one part of a proposal, signed by their key: approved it, sent it back or dropped it, having read the proposal's changes up to the number it names. Any member with access answers any part. A yes names each unit of the part it makes or changes with the claims the unit makes hold, and the plan changes once every part has a yes, in one change. A send back returns the proposal to the planner, and each part that the planner leaves as it was keeps its yes.\",\n  \"x-permission\": \"rollway.answer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"proposal\", \"owner\", \"answer\", \"changes\", \"units\", \"notes\", \"signature\", \"at\"],\n  \"properties\": {\n    \"proposal\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"owner\": {\n      \"description\": \"The owner of the part it answers, by their id, or null for the part of no owner. The owner names the part, and never who may answer it.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"answer\": { \"$ref\": \"shared.schema.json#/$defs/answer\" },\n    \"changes\": {\n      \"description\": \"The number of the last change the member read, or 0 for none.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"units\": {\n      \"description\": \"Each unit of the part that the yes makes or changes, with the claims it makes hold; empty for a send back or a drop.\",\n      \"type\": \"array\",\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/answered_unit\" }\n    },\n    \"notes\": {\n      \"description\": \"The member's notes, empty where they wrote none.\",\n      \"$ref\": \"shared.schema.json#/$defs/words\"\n    },\n    \"signature\": { \"$ref\": \"shared.schema.json#/$defs/signature\" },\n    \"at\": { \"description\": \"When it was answered.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"proposal\": \"5d2c8e1f0a9b4c3d7e6f1a2b3c4d5e6f\",\n      \"owner\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n      \"answer\": \"approved\",\n      \"changes\": 0,\n      \"units\": [\n        {\n          \"unit\": \"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\",\n          \"claims\": [\"a-member-signs-every-act-with-a-passkey@0c1d2e3f4a5b\"]\n        }\n      ],\n      \"notes\": \"\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAg16wvpfZPiDdJrhQ0z4G+i2L5PM\\nwS+ytCyYqpetFtXPYAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEAeDCpxRbpPC7xQE8Wewf3a27xEMOFSf5gAfkThWAwuALrWdqFy66nVPexzIB\\nsnZjkl8iH7D2lfAeZJK7pqNwMB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T09:30:00Z\"\n    },\n    {\n      \"proposal\": \"5d2c8e1f0a9b4c3d7e6f1a2b3c4d5e6f\",\n      \"owner\": \"mbr-7e2a9c4b-1d6f-4b8e-a3c5-9f0d2e6b4a18\",\n      \"answer\": \"approved\",\n      \"changes\": 0,\n      \"units\": [\n        {\n          \"unit\": \"9f1e2d3c4b5a69788796a5b4c3d2e1f0\",\n          \"claims\": [\"a-member-signs-every-act-with-a-passkey@0c1d2e3f4a5b\"]\n        },\n        {\n          \"unit\": \"1a3c5e7b9d0f2a4c6e8b1d3f5a7c9e2b\",\n          \"claims\": [\"a-promotion-names-its-claims@6a7b8c9d0e1f\"]\n        }\n      ],\n      \"notes\": \"\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAg16wvpfZPiDdJrhQ0z4G+i2L5PM\\nwS+ytCyYqpetFtXPYAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEAeDCpxRbpPC7xQE8Wewf3a27xEMOFSf5gAfkThWAwuALrWdqFy66nVPexzIB\\nsnZjkl8iH7D2lfAeZJK7pqNwMB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T09:31:00Z\"\n    },\n    {\n      \"proposal\": \"e1f2a3b4c5d6e7f8091a2b3c4d5e6f70\",\n      \"owner\": null,\n      \"answer\": \"sent-back\",\n      \"changes\": 0,\n      \"units\": [],\n      \"notes\": \"Make it a unit of the parser's bolt.\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAg16wvpfZPiDdJrhQ0z4G+i2L5PM\\nwS+ytCyYqpetFtXPYAAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEAkUO4rDe4fgjnZk+8lHpNTPxdB+ygAPukhf30p3mbHNK17l387XRDE01R0TH\\nD59GTWV1tYuIxqPUJGcD++7WcG\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T09:32:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ProposalPartsSet",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A proposal's parts set\",\n  \"description\": \"Rollway set a proposal's parts, one for each owner of the intents its work comes from, as of one of its changes. Each unit is in the part of the owner of the intent it comes from, and a bolt that holds units of two parts is in each. A proposal of one owner's work has one part, and a reader takes a proposal's newest parts.\",\n  \"x-permission\": \"rollway.propose\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"proposal\", \"change\", \"parts\", \"at\"],\n  \"properties\": {\n    \"proposal\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"change\": {\n      \"description\": \"The number of the proposal's last change that the parts follow, or 0 for the proposal as made.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"parts\": {\n      \"description\": \"Each part, one for each owner.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/part\" }\n    },\n    \"at\": { \"description\": \"When Rollway set them.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"proposal\": \"5d2c8e1f0a9b4c3d7e6f1a2b3c4d5e6f\",\n      \"change\": 0,\n      \"parts\": [\n        {\n          \"owner\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n          \"intents\": [\"every-act-is-signed-with-a-passkey@4b6d8f0a2c1e\"],\n          \"bolts\": [\"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\"],\n          \"units\": [\"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\"]\n        },\n        {\n          \"owner\": \"mbr-7e2a9c4b-1d6f-4b8e-a3c5-9f0d2e6b4a18\",\n          \"intents\": [\"a-promotion-names-what-it-makes-hold@9e1c3a5f7b2d\"],\n          \"bolts\": [\"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\", \"2b4d6f8a0c1e3a5c7e9b1d3f5a7c9e0b\"],\n          \"units\": [\"9f1e2d3c4b5a69788796a5b4c3d2e1f0\", \"1a3c5e7b9d0f2a4c6e8b1d3f5a7c9e2b\"]\n        }\n      ],\n      \"at\": \"2026-12-14T09:00:00Z\"\n    },\n    {\n      \"proposal\": \"e1f2a3b4c5d6e7f8091a2b3c4d5e6f70\",\n      \"change\": 0,\n      \"parts\": [\n        {\n          \"owner\": null,\n          \"intents\": [],\n          \"bolts\": [],\n          \"units\": [\"6b8d0f2a4c6e8b1d3f5a7c9e0b2d4f6a\"]\n        }\n      ],\n      \"at\": \"2026-12-14T09:05:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};

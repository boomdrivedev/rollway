// Written by `weir schema gen` from version 4 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///Rollway set a bolt's owner, a member or none, when it made the bolt or a plan changed it. The bolt's units take that owner.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v4.BoltOwned")]
#[serde(deny_unknown_fields)]
pub struct BoltOwned {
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
impl ::livestore_schema::SchemaType for Branch {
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
impl ::livestore_schema::SchemaType for OwnerSource {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["drive", "intent", "plan"])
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
impl ::livestore_schema::SchemaType for Time {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 4,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 4's events share: the id Rollway gives each of its objects, a repository, a record of Boom's and a time, each as version 1's are, a branch and a member, each as version 2's are, and where a bolt's owner came from.\",\n  \"$defs\": {\n    \"id\": {\n      \"description\": \"The id Rollway gives a proposal, a bolt, a unit or an elaboration: 32 lowercase hexadecimal digits, made at random by the host that makes the object.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"repository\": {\n      \"description\": \"A repository, as flume's store names it: `owner/name` on its forge.\",\n      \"type\": \"string\",\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\"\n    },\n    \"record\": {\n      \"description\": \"A record of Boom's, a claim or an intent, as Boom cites it: its name in kebab case, `@` and its version, 12 lowercase hexadecimal digits. It never holds the record's words, which Boom keeps.\",\n      \"type\": \"string\",\n      \"maxLength\": 300,\n      \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*@[0-9a-f]{12}$\"\n    },\n    \"time\": {\n      \"description\": \"A moment, in RFC 3339 in UTC.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"branch\": {\n      \"description\": \"A branch, by its name in git.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 255\n    },\n    \"member\": {\n      \"description\": \"A member, by their id.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"owner_source\": {\n      \"description\": \"Where a bolt's owner came from: `drive`, the member the drive names for new bolts in the bolt's repository; `intent`, the owner of the intent the bolt comes from; `plan`, the member a proposal named or its answerer chose.\",\n      \"type\": \"string\",\n      \"enum\": [\"drive\", \"intent\", \"plan\"]\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "BoltOwned",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A bolt's owner set\",\n  \"description\": \"Rollway set a bolt's owner, a member or none, when it made the bolt or a plan changed it. The bolt's units take that owner.\",\n  \"x-permission\": \"rollway.plan\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"bolt\", \"repository\", \"branch\", \"owner\", \"from\", \"intent\", \"at\"],\n  \"properties\": {\n    \"bolt\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"repository\": {\n      \"description\": \"The bolt's repository.\",\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"branch\": {\n      \"description\": \"The bolt's branch, the one Rollway asks flume to run its units from.\",\n      \"$ref\": \"shared.schema.json#/$defs/branch\"\n    },\n    \"owner\": {\n      \"description\": \"The member who owns the bolt, by their id, or null for none.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"from\": { \"$ref\": \"shared.schema.json#/$defs/owner_source\" },\n    \"intent\": {\n      \"description\": \"The intent whose owner the bolt took, where `from` is `intent`, or null.\",\n      \"type\": [\"string\", \"null\"],\n      \"maxLength\": 300,\n      \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*@[0-9a-f]{12}$\"\n    },\n    \"at\": { \"description\": \"When Rollway set it.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"bolt\": \"7c9e0b2d4f6a8c1e3b5d7f9a0c2e4b6d\",\n      \"repository\": \"boomdrivedev/boomdrive-cloud\",\n      \"branch\": \"bolt/a-member-signs-with-a-passkey\",\n      \"owner\": \"mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40\",\n      \"from\": \"drive\",\n      \"intent\": null,\n      \"at\": \"2026-12-14T09:00:00Z\"\n    },\n    {\n      \"bolt\": \"7c9e0b2d4f6a8c1e3b5d7f9a0c2e4b6d\",\n      \"repository\": \"boomdrivedev/boomdrive-cloud\",\n      \"branch\": \"bolt/a-member-signs-with-a-passkey\",\n      \"owner\": null,\n      \"from\": \"plan\",\n      \"intent\": null,\n      \"at\": \"2026-12-14T10:00:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};

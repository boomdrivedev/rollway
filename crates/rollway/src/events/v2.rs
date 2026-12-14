// Written by `weir schema gen` from version 2 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///An approver approved one head of a manual bolt, signed with their passkey or security key. The bolt lands at that head alone.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v2.BoltApproved")]
#[serde(deny_unknown_fields)]
pub struct BoltApproved {
    ///The approver who signed it, by their member id.
    pub approver: Member,
    ///The artifact it lets through: the bolt's head commit, by its full id.
    pub artifact: Revision,
    ///When it was approved.
    pub at: Time,
    pub bolt: Id,
    pub signature: Signature,
}
///A member or an agent set a bolt's promotion policy, with no signature. The host that wrote the event gives who set it. A bolt with no such event takes its branch's policy.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v2.BoltPolicySet")]
#[serde(deny_unknown_fields)]
pub struct BoltPolicySet {
    ///When it was set.
    pub at: Time,
    pub bolt: Id,
    ///Who set it: a member's id, or the id of the place whose agent set it.
    pub by: ::std::string::String,
    pub policy: Policy,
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
///A bolt's promotion policy: `auto` lands it once its required checks pass, and `manual` also waits for an approval of its head.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Policy {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "manual")]
    Manual,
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
///The number of an event in flume's store of the drive, from 1: the event a unit's run was read from.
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
///An approver's act, signed: an armored SSH signature in the namespace `rollway`, by the approver's passkey itself in OpenSSH's `webauthn-sk` form or by a security key, each a key that the ledger holds for them, over the RFC 8785 canonical JSON of the event's arguments without `signature`.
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
///A unit in flight was dropped: the place that ran it was dropped. Read from the place's end in flume's store of the drive.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v2.UnitDropped")]
#[serde(deny_unknown_fields)]
pub struct UnitDropped {
    ///When it was dropped.
    pub at: Time,
    ///The place whose drop ended it.
    pub place: PlaceId,
    ///The number in flume's store of the drive of the place's end, its `v1.PlaceEnded` whose outcome is `dropped`, that the drop was read from.
    pub seq: Seq,
    pub unit: Id,
}
///A unit merged: sluice landed its change. Read from the place's end in flume's store of the drive.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v2.UnitMerged")]
#[serde(deny_unknown_fields)]
pub struct UnitMerged {
    ///When it merged.
    pub at: Time,
    ///The branch sluice landed it on.
    pub branch: Branch,
    ///The revision sluice landed it as.
    pub revision: Revision,
    ///The number in flume's store of the drive of the place's end, its `v1.PlaceEnded` whose outcome is `landed`, that the merge was read from.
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
#[event(name = "v2.UnitStarted")]
#[serde(deny_unknown_fields)]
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
impl ::livestore_schema::SchemaType for PlaceId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Policy {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["auto", "manual"])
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
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 2,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 2's events share: the id Rollway gives each of its objects, flume's place, a branch, a revision and a time, each as version 1's are, the number of the event of flume's store that a unit's run was read from, a bolt's promotion policy, a member, and an approver's signature.\",\n  \"$defs\": {\n    \"id\": {\n      \"description\": \"The id Rollway gives a proposal, a bolt, a unit or an elaboration: 32 lowercase hexadecimal digits, made at random by the host that makes the object.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"place_id\": {\n      \"description\": \"A place, by its id in flume's store: the 32 hexadecimal digits of its launch's trace.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"revision\": {\n      \"description\": \"A commit, by its full id as sluice names it: 40 hexadecimal digits for SHA-1, or 64 for SHA-256.\",\n      \"type\": \"string\",\n      \"pattern\": \"^([0-9a-f]{40}|[0-9a-f]{64})$\"\n    },\n    \"branch\": {\n      \"description\": \"A branch, by its name in git.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 255\n    },\n    \"time\": {\n      \"description\": \"A moment, in RFC 3339 in UTC.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"seq\": {\n      \"description\": \"The number of an event in flume's store of the drive, from 1: the event a unit's run was read from.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"policy\": {\n      \"description\": \"A bolt's promotion policy: `auto` lands it once its required checks pass, and `manual` also waits for an approval of its head.\",\n      \"type\": \"string\",\n      \"enum\": [\"auto\", \"manual\"]\n    },\n    \"member\": {\n      \"description\": \"A member, by their id.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"signature\": {\n      \"description\": \"An approver's act, signed: an armored SSH signature in the namespace `rollway`, by the approver's passkey itself in OpenSSH's `webauthn-sk` form or by a security key, each a key that the ledger holds for them, over the RFC 8785 canonical JSON of the event's arguments without `signature`.\",\n      \"type\": \"string\",\n      \"maxLength\": 4000,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n[A-Za-z0-9+/=\\n]+\\n-----END SSH SIGNATURE-----\\n?$\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "BoltApproved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A bolt approved\",\n  \"description\": \"An approver approved one head of a manual bolt, signed with their passkey or security key. The bolt lands at that head alone.\",\n  \"x-permission\": \"rollway.answer\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"bolt\", \"artifact\", \"approver\", \"at\", \"signature\"],\n  \"properties\": {\n    \"bolt\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"artifact\": {\n      \"description\": \"The artifact it lets through: the bolt's head commit, by its full id.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"approver\": {\n      \"description\": \"The approver who signed it, by their member id.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"at\": { \"description\": \"When it was approved.\", \"$ref\": \"shared.schema.json#/$defs/time\" },\n    \"signature\": { \"$ref\": \"shared.schema.json#/$defs/signature\" }\n  },\n  \"examples\": [\n    {\n      \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n      \"artifact\": \"77b0e3d9a1c2b3d4e5f6a7b8c9d0e1f2a3b4c5d6\",\n      \"approver\": \"member-7f3a\",\n      \"at\": \"2026-12-12T09:30:00Z\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgU1fJ0V/FtxgsIMmNSpD6BSrrmU\\nzk2sA51n7a+QFuR10AAAAHcm9sbHdheQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gtZWQy\\nNTUxOQAAAEASGz3J+U2eN67w+hDlkdlVvb5CUN8G3qxy1hjAJq6cTpDRT86vIKMSlgx7ae\\n+vXK8zG2aLQHl0j25L9jsFQegB\\n-----END SSH SIGNATURE-----\\n\"\n    }\n  ]\n}\n",
        ),
        (
            "BoltPolicySet",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A bolt's policy set\",\n  \"description\": \"A member or an agent set a bolt's promotion policy, with no signature. The host that wrote the event gives who set it. A bolt with no such event takes its branch's policy.\",\n  \"x-permission\": \"rollway.plan\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"bolt\", \"policy\", \"by\", \"at\"],\n  \"properties\": {\n    \"bolt\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"policy\": { \"$ref\": \"shared.schema.json#/$defs/policy\" },\n    \"by\": {\n      \"description\": \"Who set it: a member's id, or the id of the place whose agent set it.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"at\": { \"description\": \"When it was set.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n      \"policy\": \"manual\",\n      \"by\": \"member-7f3a\",\n      \"at\": \"2026-12-12T09:00:00Z\"\n    },\n    {\n      \"bolt\": \"8a1f3c5e7b9d2f4a6c8e0b1d3f5a7c9e\",\n      \"policy\": \"manual\",\n      \"by\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"at\": \"2026-12-12T09:05:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "UnitDropped",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A unit dropped\",\n  \"description\": \"A unit in flight was dropped: the place that ran it was dropped. Read from the place's end in flume's store of the drive.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"unit\", \"place\", \"at\", \"seq\"],\n  \"properties\": {\n    \"unit\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"place\": {\n      \"description\": \"The place whose drop ended it.\",\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"at\": { \"description\": \"When it was dropped.\", \"$ref\": \"shared.schema.json#/$defs/time\" },\n    \"seq\": {\n      \"description\": \"The number in flume's store of the drive of the place's end, its `v1.PlaceEnded` whose outcome is `dropped`, that the drop was read from.\",\n      \"$ref\": \"shared.schema.json#/$defs/seq\"\n    }\n  },\n  \"examples\": [\n    {\n      \"unit\": \"9f1e2d3c4b5a69788796a5b4c3d2e1f0\",\n      \"place\": \"4bf92f3577b34da6a3ce929d0e0e4736\",\n      \"at\": \"2026-12-11T11:00:00Z\",\n      \"seq\": 27\n    }\n  ]\n}\n",
        ),
        (
            "UnitMerged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A unit merged\",\n  \"description\": \"A unit merged: sluice landed its change. Read from the place's end in flume's store of the drive.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"unit\", \"branch\", \"revision\", \"at\", \"seq\"],\n  \"properties\": {\n    \"unit\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"branch\": {\n      \"description\": \"The branch sluice landed it on.\",\n      \"$ref\": \"shared.schema.json#/$defs/branch\"\n    },\n    \"revision\": {\n      \"description\": \"The revision sluice landed it as.\",\n      \"$ref\": \"shared.schema.json#/$defs/revision\"\n    },\n    \"at\": { \"description\": \"When it merged.\", \"$ref\": \"shared.schema.json#/$defs/time\" },\n    \"seq\": {\n      \"description\": \"The number in flume's store of the drive of the place's end, its `v1.PlaceEnded` whose outcome is `landed`, that the merge was read from.\",\n      \"$ref\": \"shared.schema.json#/$defs/seq\"\n    }\n  },\n  \"examples\": [\n    {\n      \"unit\": \"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\",\n      \"branch\": \"bolt/a-member-signs-with-a-passkey\",\n      \"revision\": \"77b0e3d9a1c2b3d4e5f6a7b8c9d0e1f2a3b4c5d6\",\n      \"at\": \"2026-12-11T10:00:00Z\",\n      \"seq\": 31\n    }\n  ]\n}\n",
        ),
        (
            "UnitStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A unit started\",\n  \"description\": \"A unit started in flume's place, from the branch Rollway named: read from the place's launch in flume's store of the drive.\",\n  \"x-permission\": \"rollway.run\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"unit\", \"place\", \"branch\", \"at\", \"seq\"],\n  \"properties\": {\n    \"unit\": { \"$ref\": \"shared.schema.json#/$defs/id\" },\n    \"place\": {\n      \"description\": \"flume's place that runs it.\",\n      \"$ref\": \"shared.schema.json#/$defs/place_id\"\n    },\n    \"branch\": { \"description\": \"The branch it starts from.\", \"$ref\": \"shared.schema.json#/$defs/branch\" },\n    \"at\": { \"description\": \"When it started.\", \"$ref\": \"shared.schema.json#/$defs/time\" },\n    \"seq\": {\n      \"description\": \"The number in flume's store of the drive of the place's launch, its `PlaceLaunched`, that the start was read from.\",\n      \"$ref\": \"shared.schema.json#/$defs/seq\"\n    }\n  },\n  \"examples\": [\n    {\n      \"unit\": \"c3e5a7b9d1f2a4c6e8b0d2f4a6c8e1b3\",\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"branch\": \"bolt/a-member-signs-with-a-passkey\",\n      \"at\": \"2026-12-10T13:00:00Z\",\n      \"seq\": 20\n    }\n  ]\n}\n",
        ),
    ],
};

// Written by `weir schema gen` from version 3 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///How many entries of Boom's store of the drive a planning run's brief was read after, from 0: the number of the newest entry it read. A repository's point is the greatest of the events of version 3 that name it, and the repository is due when Boom's list of what does not hold there changed at an entry after it.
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
///A planning run planned these repositories, from a brief read after the entries of Boom's store that `boom_point` counts. The run writes it with its result alone: in one commit with the proposal, the joined changes and the next elaborations that it writes, after them, or by itself where it proposes nothing, and never at its launch or on its failure.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.RepositoriesPlanned")]
#[serde(deny_unknown_fields)]
pub struct RepositoriesPlanned {
    ///When the run wrote it.
    pub at: Time,
    pub boom_point: BoomPoint,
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
impl ::livestore_schema::SchemaType for BoomPoint {
    fn schema() -> ::livestore_schema::ValueSchema {
        <i64 as ::livestore_schema::SchemaType>::schema()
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
    number: 3,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 3's events share: a repository and a time, each as version 1's are, and how many entries of Boom's store of the drive a planning run's brief was read after.\",\n  \"$defs\": {\n    \"repository\": {\n      \"description\": \"A repository, as flume's store names it: `owner/name` on its forge.\",\n      \"type\": \"string\",\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\"\n    },\n    \"time\": {\n      \"description\": \"A moment, in RFC 3339 in UTC.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"boom_point\": {\n      \"description\": \"How many entries of Boom's store of the drive a planning run's brief was read after, from 0: the number of the newest entry it read. A repository's point is the greatest of the events of version 3 that name it, and the repository is due when Boom's list of what does not hold there changed at an entry after it.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "RepositoriesPlanned",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"Repositories planned\",\n  \"description\": \"A planning run planned these repositories, from a brief read after the entries of Boom's store that `boom_point` counts. The run writes it with its result alone: in one commit with the proposal, the joined changes and the next elaborations that it writes, after them, or by itself where it proposes nothing, and never at its launch or on its failure.\",\n  \"x-permission\": \"rollway.propose\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repositories\", \"place\", \"boom_point\", \"at\"],\n  \"properties\": {\n    \"repositories\": {\n      \"description\": \"Each repository the run planned, whether it proposed work there or nothing.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": { \"$ref\": \"shared.schema.json#/$defs/repository\" }\n    },\n    \"place\": {\n      \"description\": \"The planning run's place, or null where its brief named none.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[0-9a-f]{32}$\"\n    },\n    \"boom_point\": { \"$ref\": \"shared.schema.json#/$defs/boom_point\" },\n    \"at\": { \"description\": \"When the run wrote it.\", \"$ref\": \"shared.schema.json#/$defs/time\" }\n  },\n  \"examples\": [\n    {\n      \"repositories\": [\"boomdrivedev/boomdrive-cloud\", \"boomdrivedev/timber\"],\n      \"place\": \"0af7651916cd43dd8448eb211c80319c\",\n      \"boom_point\": 4725,\n      \"at\": \"2026-12-10T09:00:00Z\"\n    },\n    {\n      \"repositories\": [\"boomdrivedev/flume\"],\n      \"place\": null,\n      \"boom_point\": 0,\n      \"at\": \"2026-12-10T09:05:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};

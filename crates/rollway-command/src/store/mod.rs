//! Rollway's store for each drive: the events of the plan and its
//! proposals, kept as the store `rollway_<drive>`
//! (rollway-is-the-familys-planning-tool-and-keeps-the-plan-alone,
//! a-store-of-a-drive-is-named-by-its-store-and-its-drive).
//!
//! `tables` holds the tables and the one reader of the standing from them,
//! `materialize` the store's LiveStore schema, whose materializers judge
//! each event in the store's order, `open` the store's opening for a
//! drive, `drive_store` the store as a command holds it for one read or one
//! write, and `acts` the signed acts of its log, each checked.

pub mod acts;
pub mod cloud;
pub mod drive_store;
pub mod materialize;
pub mod open;
pub mod tables;

pub use drive_store::DriveStore;

use std::collections::BTreeSet;
use std::sync::LazyLock;

use livestore_schema::{Event as _, SqlValue};
use serde_json::Value;
use weir_resident::check::{Fields, Spoken};
use weir_resident::store::OpenStore;

use crate::events::{self, v1, v2, v3, v4, v5};

/// The store's name: a drive's store is `rollway_<drive>`.
pub const STORE: &str = "rollway";

/// The versions of Rollway's store that Rollway speaks, each one of
/// [`events::VERSIONS`] that `marks.json` of the pinned published copy
/// marks stable: versions 1 and 2, version 4, which carries a bolt's owner,
/// and version 5, which carries a proposal's parts, each part's answer and
/// a bolt left with no owner
/// (each-tool-offers-only-schema-versions-the-cloud-speaks). Version 3, the
/// repositories that a planning run planned, is in the copy and its Rust,
/// and Rollway does not write it, so weir refuses a commit of it.
pub const SPOKEN: &[u32] = &[1, 2, 4, 5];

/// Each event that names its maker, by its generated name, with the field
/// that names it, as the cloud names them for Rollway's store: a bolt's hold
/// and its release, each by `by`. The cloud names no maker of version 2's
/// events, and a bolt's owner and each event of version 5, which Rollway
/// writes, name none (an-event-that-names-its-maker-is-pushed-by-its-maker).
pub const MAKERS: &[(&str, &str)] = &[(v1::BoltHeld::NAME, "by"), (v1::BoltReleased::NAME, "by")];

/// Rollway's store as the cloud speaks it, given beside its schema at each
/// opening, so that weir's commit refuses what the cloud's object would
/// refuse: the name of each event of [`SPOKEN`], the generated check, and [`MAKERS`]
/// (weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store).
pub fn spoken() -> Spoken {
    static NAMES: LazyLock<Vec<&str>> = LazyLock::new(|| {
        let of = |number: &u32| format!("v{number}.");
        let versions: Vec<String> = SPOKEN.iter().map(of).collect();
        let is_spoken = |name: &&str| versions.iter().any(|version| name.starts_with(version));
        events::NAMES.iter().copied().filter(is_spoken).collect()
    });
    Spoken {
        names: &NAMES,
        check: events::check,
        makers: MAKERS,
    }
}

/// A field of an event, as weir's check of a commit names one: the event's
/// name and a JSON Pointer into its arguments.
type Field = (&'static str, &'static str);

/// The published schemas of the versions that Rollway holds, which
/// [`fields`] reads.
const SCHEMAS: [weir_instance::Version<'static>; 5] =
    [v1::SCHEMA, v2::SCHEMA, v3::SCHEMA, v4::SCHEMA, v5::SCHEMA];

/// Each definition of the schemas that is an identifier's: a signature, the
/// id of a drive, a place, a launch or a planning object, a record of Boom, a
/// hash, a revision or a member.
const IDENTIFIERS: &[&str] = &[
    "act_signature",
    "drive",
    "entry",
    "id",
    "launch_id",
    "member",
    "part_hash",
    "place_id",
    "proposal_hash",
    "record",
    "revision",
    "signature",
    "work_hash",
];

/// Each field that holds an identifier with no definition of its own, as one
/// that can be null does.
const IDENTIFIER_FIELDS: &[&str] = &[
    "after",
    "bolt",
    "by",
    "head",
    "id",
    "intent",
    "launch",
    "member",
    "owner",
    "place",
    "revision",
    "signature",
    "signers_last_act",
];

/// Each definition that is a branch's or the name of a repository, a bolt or
/// a unit.
const NAMES: &[&str] = &["branch", "name", "repository"];

/// Each field that holds such a name with no definition of its own.
const NAME_FIELDS: &[&str] = &["branch"];

/// What Rollway says of its events' fields at each opening: which hold an
/// identifier, such as a signature, and which hold a name out of a
/// repository, so that weir's search for a secret and for a path of the
/// computer takes neither for one. Each other text, a unit's words, a bolt's
/// goal, a note or a reason, is refused where it holds one. No field may hold
/// a path, since the store can sync. The fields are read once from the
/// schemas, so an event that a version adds is among them.
pub fn fields() -> Fields {
    static HELD: LazyLock<Vec<Field>> = LazyLock::new(|| fields_of(IDENTIFIERS, IDENTIFIER_FIELDS));
    static NAMED: LazyLock<Vec<Field>> = LazyLock::new(|| fields_of(NAMES, NAME_FIELDS));
    Fields {
        identifiers: &HELD,
        repository_names: &NAMED,
        ..Fields::default()
    }
}

/// Each field, of each event of [`SCHEMAS`], whose definition is one of
/// `definitions`, or that is a text of no definition whose name is one of
/// `called`.
fn fields_of(definitions: &[&str], called: &[&str]) -> Vec<Field> {
    let read = |text: &str| serde_json::from_str::<Value>(text).expect("a schema is JSON");
    let mut fields = Vec::new();
    for version in SCHEMAS {
        let shared = version.shared.map(read).unwrap_or_default();
        for (event, file) in version.files {
            let of = format!("v{}.{event}", version.number);
            let name = events::NAMES.iter().find(|name| **name == of);
            let name = name.expect("a schema's event has its generated name");
            let mut search = Search {
                shared: &shared["$defs"],
                definitions,
                called,
                found: BTreeSet::new(),
            };
            search.read(&read(file), "");
            // Each is read once for the program's life.
            let found = search.found.into_iter();
            fields.extend(found.map(|at| (*name, &*at.leak())));
        }
    }
    fields
}

/// The search of one event's schema for the fields that [`fields_of`] gives.
struct Search<'a> {
    /// The definitions that the version's events share.
    shared: &'a Value,
    definitions: &'a [&'a str],
    called: &'a [&'a str],
    found: BTreeSet<String>,
}

impl Search<'_> {
    /// Reads `schema`, that of the field `at`.
    fn read(&mut self, schema: &Value, at: &str) {
        if let Some(named) = schema["$ref"].as_str() {
            let definition = named.rsplit('/').next().unwrap_or(named);
            if self.definitions.contains(&definition) {
                self.found.insert(at.to_owned());
            } else {
                let shared = self.shared;
                self.read(&shared[definition], at);
            }
            return;
        }
        let types = &schema["type"];
        let is_text = types == "string"
            || types
                .as_array()
                .is_some_and(|types| types.iter().any(|one| one == "string"));
        let name = at.rsplit('/').next().unwrap_or(at);
        if is_text && self.called.contains(&name) {
            self.found.insert(at.to_owned());
        }
        for (part, property) in schema["properties"].as_object().into_iter().flatten() {
            self.read(property, &format!("{at}/{part}"));
        }
        if schema["items"].is_object() {
            self.read(&schema["items"], &format!("{at}/*"));
        }
        for ways in ["anyOf", "oneOf", "allOf"] {
            for way in schema[ways].as_array().into_iter().flatten() {
                self.read(way, at);
            }
        }
    }
}

/// The rows that `sql` reads from the tables of the open store `store` with
/// `binds`, each as a JSON object: the query that the write and the read
/// give the reader of the standing.
pub fn query(store: &OpenStore, sql: &str, binds: &[SqlValue]) -> Result<Vec<Value>, String> {
    let tables = store
        .tables()
        .ok_or_else(|| format!("{} is shut", store.id()))?;
    tables
        .rows(sql, binds)
        .map(|rows| rows.into_iter().map(Value::Object).collect())
        .map_err(|error| format!("{} does not read its tables: {error}", store.id()))
}

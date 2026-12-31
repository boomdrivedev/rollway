//! Rollway's store for each drive: the events of the plan and its
//! proposals, kept as the store `rollway_<drive>`
//! (rollway-is-the-familys-planning-tool-and-keeps-the-plan-alone,
//! a-store-of-a-drive-is-named-by-its-store-and-its-drive).
//!
//! `tables` holds the tables and the one reader of the standing from them,
//! `materialize` the store's LiveStore schema, whose materializers judge
//! each event in the store's order, `open` the store's opening for a
//! drive, `drive_store` the store as a command holds it for one read or one
//! write, `held` what a read takes of a store, `led` the lines between
//! `rollway host`, which holds the store, and a command, `through` a command's
//! end of them, and `acts` the signed acts of its log, each checked.

pub mod acts;
pub mod cloud;
pub mod drive_store;
pub mod held;
pub mod led;
pub mod materialize;
pub mod open;
pub mod reach;
pub mod tables;
pub(crate) mod through;

pub use drive_store::DriveStore;

use std::collections::BTreeSet;
use std::sync::LazyLock;

use livestore_schema::{Event as _, SqlValue};
use serde_json::Value;
use weir_resident::check::{Fields, Spoken};

use crate::events::{self, v1};

/// The store's name: a drive's store is `rollway_<drive>`.
pub const STORE: &str = "rollway";

/// The versions of Rollway's store that Rollway speaks: its one version
/// (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).
pub const SPOKEN: &[u32] = events::VERSIONS;

/// Rollway's store as the cloud speaks it, given beside its schema at each
/// opening, so that weir's commit refuses what the cloud's object would
/// refuse: the name of each event, the generated builder of a checker, and no event that
/// names its maker: a host pushes none, and the cloud's own methods write a
/// retry that names its member
/// (weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store).
pub fn spoken() -> Spoken {
    Spoken {
        names: events::NAMES,
        checker: events::checker,
        makers: &[],
    }
}

/// A field of an event, as weir's check of a commit names one: the event's
/// name and a JSON Pointer into its arguments.
type Field = (&'static str, &'static str);

/// The published schema of the version that Rollway holds, which
/// [`fields`] reads.
const SCHEMAS: [weir_instance::Version<'static>; 1] = [v1::SCHEMA];

/// Each definition of the schemas that is an identifier's: a signature, the
/// id of a drive, a place, a launch or a planning object, a record of Boom, a
/// hash, a revision or a member.
const IDENTIFIERS: &[&str] = &[
    "act_signature",
    "approver_signature",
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

/// Each definition of words that a person or an agent wrote for others: a
/// unit's words, a bolt's goal and an answer's notes.
const WRITTEN: &[&str] = &["words"];

/// Each field that holds such words with no definition of its own: what a
/// proposal's reason names, and what an elaboration is about.
const WRITTEN_FIELDS: &[&str] = &["link", "subject"];

/// What Rollway says of its events' fields at each opening: which hold an
/// identifier, such as a signature, and which hold a name out of a
/// repository, so that weir's search for a secret and for a path of the
/// computer takes neither for one; and which hold words that somebody wrote
/// for others, where a path stands as it was written and a secret is refused
/// (each-stage-gets-the-brief-whole-as-its-caller-wrote-it). Each other text,
/// such as flume's words for an end, is refused where it holds either, since
/// the store can sync. The fields are read once from the schema, so an event
/// that it gains is among them.
pub fn fields() -> Fields {
    static HELD: LazyLock<Vec<Field>> = LazyLock::new(|| fields_of(IDENTIFIERS, IDENTIFIER_FIELDS));
    static NAMED: LazyLock<Vec<Field>> = LazyLock::new(|| fields_of(NAMES, NAME_FIELDS));
    static WROTE: LazyLock<Vec<Field>> = LazyLock::new(|| {
        let mut fields = fields_of(WRITTEN, WRITTEN_FIELDS);
        // Other events have a field `words` or `change` with no definition: flume
        // writes the words of an attempt's end and of a merge's status, and the
        // change of a proposal is no text. So these are named by their event.
        fields.push((v1::WorkRetryRequested::NAME, "/words"));
        // A unit's new words and what to change can name a path as its words do.
        fields.push((v1::WorkAttemptAmended::NAME, "/amendment/words"));
        fields.push((v1::WorkAttemptAmended::NAME, "/amendment/change"));
        fields
    });
    Fields {
        identifiers: &HELD,
        repository_names: &NAMED,
        written: &WROTE,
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

/// The rows that `sql` reads from the tables of `store` with `binds`, each as
/// a JSON object: the query that the write and the read give the reader of the
/// standing.
pub fn query(
    store: &(impl held::Held + ?Sized),
    sql: &str,
    binds: &[SqlValue],
) -> Result<Vec<Value>, String> {
    store.tables(sql, binds)
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use weir_resident::check::{check, Unfit};

    use super::*;

    /// Weir's answer to the event `name` that holds `text` alone, in its field
    /// `at`. It looks at the text before it holds the event to its schema.
    fn answered(name: &str, at: &str, text: &str) -> Result<(), Unfit> {
        let parts = at.trim_start_matches('/').rsplit('/');
        let args = parts.fold(json!(text), |within, part| match part {
            "*" => json!([within]),
            part => json!({ part: within }),
        });
        check(&spoken(), &fields(), None, "a", None, name, &args)
    }

    /// What a field of an identifier or a name holds is no secret to the rules'
    /// own look either, which the page and the cloud run before the store does.
    #[test]
    fn the_rules_take_no_identifier_for_a_secret() {
        let run = "aB3".repeat(14);
        let fields = fields();
        let held = fields.identifiers.iter().chain(fields.repository_names);
        let refused = held.filter(|(_, at)| {
            let parts = at.trim_start_matches('/').rsplit('/');
            let args = parts.fold(json!(run), |within, part| match part {
                "*" => json!([within]),
                part => json!({ part: within }),
            });
            rollway_rules::secret::first_in(&args).is_some()
        });
        let refused: BTreeSet<_> = refused
            .map(|(_, at)| at.rsplit('/').find(|part| *part != "*"))
            .collect();
        assert_eq!(refused, BTreeSet::new());
        let words = json!({ "words": run });
        assert!(rollway_rules::secret::first_in(&words).is_some());
    }

    /// A path stands in each field whose words somebody wrote, and in none
    /// that flume wrote; a secret stands in neither.
    #[test]
    fn where_a_path_stands() {
        let cases = [
            ("v1.ProposalMade", "/bolts/*/goal", true),
            ("v1.ProposalMade", "/units/*/words", true),
            ("v1.ProposalMade", "/reasons/*/link", true),
            ("v1.ProposalChanged", "/change/goal", true),
            ("v1.ProposalChanged", "/change/unit/words", true),
            ("v1.UnitAdded", "/unit/words", true),
            ("v1.ProposalAnswered", "/notes", true),
            ("v1.ProposalPartAnswered", "/notes", true),
            ("v1.ElaborationAnswered", "/notes", true),
            ("v1.ElaborationProposed", "/subject", true),
            ("v1.WorkRetryRequested", "/words", true),
            ("v1.WorkAttemptAmended", "/amendment/words", true),
            ("v1.WorkAttemptAmended", "/amendment/change", true),
            ("v1.WorkAttemptFinished", "/words", false),
            ("v1.BoltMergeStatusChanged", "/words", false),
        ];
        let secret = format!("Use ghp_{}", "a1B2".repeat(9));
        for (name, at, stands) in cases {
            let of_path = answered(name, at, "Fix /Users/ada/notes.md");
            let is_refused = matches!(of_path, Err(Unfit::Path { .. }));
            assert_eq!(is_refused, !stands, "{name} {at}: {of_path:?}");
            let of_secret = answered(name, at, &secret);
            assert!(
                matches!(of_secret, Err(Unfit::Secret { .. })),
                "{name} {at}: {of_secret:?}"
            );
        }
    }
}

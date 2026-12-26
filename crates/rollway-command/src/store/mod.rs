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
pub mod drive_store;
pub mod materialize;
pub mod open;
pub mod tables;

pub use drive_store::DriveStore;

use livestore_schema::{Event as _, SqlValue};
use serde_json::Value;
use weir_resident::check::Spoken;
use weir_resident::store::OpenStore;

use crate::events::{self, v1};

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
/// refuse: the versions of [`SPOKEN`], the generated check, and [`MAKERS`]
/// (weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store).
pub fn spoken() -> Spoken {
    Spoken {
        versions: SPOKEN,
        check: events::check,
        makers: MAKERS,
    }
}

/// The rows that `sql` reads from the tables of the open store `store`,
/// each as a JSON object, with `binds` written into the SQL as literals:
/// the query that the write and the read give the reader of the standing.
pub fn query(store: &OpenStore, sql: &str, binds: &[SqlValue]) -> Result<Vec<Value>, String> {
    let leader = store
        .leader()
        .ok_or_else(|| format!("{} is shut", store.id()))?;
    leader
        .query(&bound(sql, binds))
        .map(|rows| rows.into_iter().map(Value::Object).collect())
        .map_err(|error| format!("{} does not read its tables: {error}", store.id()))
}

/// `sql` with each `?` in turn replaced by its value of `binds` as an SQL
/// literal.
fn bound(sql: &str, binds: &[SqlValue]) -> String {
    let mut binds = binds.iter();
    let mut written = String::with_capacity(sql.len());
    for character in sql.chars() {
        match (character, binds.len()) {
            ('?', 1..) => written.push_str(&literal(binds.next().expect("a bind is left"))),
            (character, _) => written.push(character),
        }
    }
    written
}

/// `value` as an SQL literal.
fn literal(value: &SqlValue) -> String {
    match value {
        SqlValue::Null => "NULL".to_string(),
        SqlValue::Integer(number) => number.to_string(),
        SqlValue::Real(number) => number.to_string(),
        SqlValue::Text(text) => format!("'{}'", text.replace('\'', "''")),
        SqlValue::Blob(bytes) => {
            let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
            format!("X'{hex}'")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_bind_is_written_as_its_literal() {
        assert_eq!(
            bound(
                "select * from t where a = ? and b = ? and c = ? and d = ?",
                &[
                    SqlValue::Text("it's".into()),
                    SqlValue::Integer(4),
                    SqlValue::Null,
                    SqlValue::Blob(vec![0, 255]),
                ]
            ),
            "select * from t where a = 'it''s' and b = 4 and c = NULL and d = X'00ff'"
        );
        assert_eq!(bound("select 1", &[]), "select 1");
    }
}

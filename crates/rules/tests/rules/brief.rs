//! The brief of a unit's launch: each case of `tests/briefs/` is
//! `{ "standing", "unit", "drive" }`, a plan, the id of one of its units and
//! the drive of the launch, with `serves` where Boom gave the intents of the
//! unit's claims, and its snapshot under `snapshots/`,
//! `unit_brief`, holds the brief, or `error: ` and the words
//! (wrong-input-is-one-table-of-cases-for-each-input). The
//! WebAssembly module's `unit_brief` is held to the same snapshots in bun
//! (tests/wasm/cases.test.mjs).

use serde_json::Value;

#[test]
fn each_case_gives_the_brief_of_its_snapshot() {
    insta::glob!("../briefs", "*.json", |path| {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let unit = case["unit"].as_str().unwrap();
        let drive = case["drive"].as_str().unwrap();
        let serves = case.get("serves").map(Value::to_string);
        let standing = case["standing"].to_string();
        let given = rollway_rules::unit_brief_json(&standing, unit, drive, serves.as_deref());
        let given = given.unwrap_or_else(|words| format!("error: {words}"));
        insta::assert_snapshot!("unit_brief", given);
    });
}

/// A case of the table, to change.
fn sent_back_once() -> Value {
    let path = "tests/briefs/a-unit-whose-plan-was-sent-back-once.json";
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn brief_of(case: &Value) -> String {
    let unit = case["unit"].as_str().unwrap();
    rollway_rules::unit_brief_json(&case["standing"].to_string(), unit, "local", None).unwrap()
}

/// A unit's own words leave no room for its one note, so the brief says when
/// it was written and where it stands, and still launches. With no room for
/// that either, it is the brief of a unit with no note.
#[test]
fn a_note_that_no_brief_has_room_for() {
    let mut case = sent_back_once();
    let with = |case: &mut Value, length: usize| {
        case["standing"]["plan"]["units"][0]["words"] = "w".repeat(length).into();
        brief_of(case)
    };
    case["standing"]["written"]["notes"][0]["words"] = "n".repeat(8_000).into();
    let brief = with(&mut case, 28_000);
    assert!(brief.chars().count() <= 32_768);
    assert!(brief.contains("the oldest note, of 2026-12-20T09:00:00Z"));
    assert!(!brief.contains("nnn"));

    let long = with(&mut case, 40_000);
    case["standing"]["written"] = serde_json::json!({});
    assert_eq!(long, brief_of(&case));
}

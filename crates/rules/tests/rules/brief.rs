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

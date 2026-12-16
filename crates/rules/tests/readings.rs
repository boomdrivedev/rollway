//! The rules' table of the readings' cases: each case of `readings/` is a
//! standing, `{ "standing" }`, read by the JSON form of both readings, and
//! its two snapshots under `snapshots/`, `proposed` and `part_standings`,
//! hold each reading's text, or `error: ` and the words where the standing
//! cannot be read (wrong-input-is-one-table-of-cases-for-each-input). A
//! standing that is a string is given to the JSON form as it is, so that a
//! case can hold text that is no JSON, or text whose error names a line and
//! a column that the JSON of a parsed value would move. The WebAssembly
//! module's `proposed` and `part_standings` are held to the same snapshots
//! in bun (tests/wasm/cases.test.mjs).

use serde_json::Value;

/// The text that a case gives the JSON form for `value`: a string as it
/// is, and any other value as its JSON.
fn text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        value => value.to_string(),
    }
}

/// The answer that a snapshot holds: a reading's text, or `error: ` and
/// the words.
fn answer(reading: Result<String, String>) -> String {
    reading.unwrap_or_else(|words| format!("error: {words}"))
}

#[test]
fn each_case_reads_as_its_snapshots() {
    insta::glob!("readings/*.json", |path| {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let standing = text(&case["standing"]);
        insta::assert_snapshot!("proposed", answer(rollway_rules::proposed_json(&standing)));
        insta::assert_snapshot!(
            "part_standings",
            answer(rollway_rules::part_standings_json(&standing))
        );
    });
}

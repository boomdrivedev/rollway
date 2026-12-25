//! The rules' table of cases: each case of `tests/cases/` is a standing and an
//! act, `{ "standing", "act" }`, judged by the JSON form, and its snapshot
//! under `snapshots/` holds the verdict's text, or `error: ` and the words
//! where a text cannot be read
//! (wrong-input-is-one-table-of-cases-for-each-input). A standing or an
//! act that is a string is given to the JSON form as it is, so that a case
//! can hold text that is no JSON, or text whose error names a line and a
//! column that the JSON of a parsed value would move. The WebAssembly
//! module is held to the same snapshots in bun (tests/wasm/cases.test.mjs).

use serde_json::Value;

/// The text that a case gives the JSON form for `value`: a string as it
/// is, and any other value as its JSON.
fn text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        value => value.to_string(),
    }
}

#[test]
fn each_case_answers_as_its_snapshot() {
    insta::glob!("../cases", "*.json", |path| {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let answer = match rollway_rules::judge_json(&text(&case["standing"]), &text(&case["act"]))
        {
            Ok(verdict) => verdict,
            Err(words) => format!("error: {words}"),
        };
        insta::assert_snapshot!(answer);
    });
}

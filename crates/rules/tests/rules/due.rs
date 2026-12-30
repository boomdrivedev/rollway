//! What is due of a plan: each case of `tests/due/` is `{ "standing",
//! "places" }`, a plan and what is known of its bolts' places, with `amended`, the
//! amendments of ended tries, where there are any, and `newest`, the versions in
//! force, where the host gives them, and its snapshot under `snapshots/`, `due`, holds the text that the JSON form
//! gives, or `error: ` and the words
//! (wrong-input-is-one-table-of-cases-for-each-input). The WebAssembly
//! module's `due` is held to the same snapshots in bun
//! (tests/wasm/cases.test.mjs).

use serde_json::Value;

#[test]
fn each_case_is_due_as_its_snapshot() {
    insta::glob!("../due", "*.json", |path| {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let amended = case.get("amended").map(Value::to_string);
        let newest = case.get("newest").map(Value::to_string);
        let given = rollway_rules::due_json(
            &case["standing"].to_string(),
            &case["places"].to_string(),
            amended.as_deref(),
            newest.as_deref(),
        );
        let given = given.unwrap_or_else(|words| format!("error: {words}"));
        insta::assert_snapshot!("due", given);
    });
}

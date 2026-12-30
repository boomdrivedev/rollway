//! What is due of a plan: each case of `tests/due/` is `{ "standing",
//! "places" }`, a plan and what is known of its bolts' places, with `taken`, the
//! amendments that the places of ended tries took, where there are any, and its
//! snapshot under `snapshots/`, `due`, holds the text that the JSON form
//! gives, or `error: ` and the words
//! (wrong-input-is-one-table-of-cases-for-each-input). The WebAssembly
//! module's `due` is held to the same snapshots in bun
//! (tests/wasm/cases.test.mjs).

use serde_json::Value;

#[test]
fn each_case_is_due_as_its_snapshot() {
    insta::glob!("../due", "*.json", |path| {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let taken = case.get("taken").map(Value::to_string);
        let given = rollway_rules::due_json(
            &case["standing"].to_string(),
            &case["places"].to_string(),
            taken.as_deref(),
        );
        let given = given.unwrap_or_else(|words| format!("error: {words}"));
        insta::assert_snapshot!("due", given);
    });
}

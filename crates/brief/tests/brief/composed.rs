//! The composition's table of cases: each case of `tests/composed/` is what is
//! due, `{ "due" }`, and its snapshot under `snapshots/` holds the brief's
//! text as `compose` gives it, or `refused: ` and the refusal's words
//! (wrong-input-is-one-table-of-cases-for-each-input). What is due that is
//! a string is composed as it is, so that a case can hold text that is no
//! JSON. The WebAssembly module is held to the same snapshots in bun
//! (tests/wasm/cases.test.mjs).

use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    due: Value,
}

/// What a case gives: the brief's text, or `refused` and why.
fn answer(case: &Case) -> String {
    let text = match &case.due {
        Value::String(text) => text.clone(),
        due => due.to_string(),
    };
    rollway_brief::compose(&text).unwrap_or_else(|words| format!("refused: {words}"))
}

#[test]
fn each_case_answers_as_its_snapshot() {
    insta::glob!("../composed", "*.json", |path| {
        let case: Case = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        insta::assert_snapshot!(answer(&case));
    });
}

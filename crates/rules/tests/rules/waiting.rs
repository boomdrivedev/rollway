//! Which rules wait for a plan: each case of `tests/waiting/` is `{ "given",
//! "answer" }`, what a caller read of a drive and the answer to it. The
//! WebAssembly module of `rollway-brief`, whose `waiting` a cloud calls, is
//! held to the same cases in bun (crates/brief/tests/wasm/cases.test.mjs).

use rollway_rules::waiting::waiting_json;
use serde_json::{json, Value};

#[test]
fn each_case_gives_its_answer() {
    insta::glob!("../waiting", "*.json", |path| {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let given = waiting_json(&case["given"].to_string()).unwrap();
        let given: Value = serde_json::from_str(&given).unwrap();
        assert_eq!(given, case["answer"], "{}", path.display());
    });
}

/// An end of a run that nobody knows is refused, and never read as one that
/// took nothing.
#[test]
fn a_run_of_an_unknown_end() {
    let given = json!({
        "rules": [], "repositories": [], "units": [],
        "runs": [{"repository": "trial/greeter", "rules": [], "came_to": "lost"}],
    });
    let words = waiting_json(&given.to_string()).unwrap_err();
    assert!(words.contains("unknown variant `lost`"), "{words}");
}

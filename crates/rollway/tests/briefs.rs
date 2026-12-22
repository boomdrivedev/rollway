//! The brief's table of cases: each case of `briefs/` is a brief,
//! `{ "brief" }`, and its snapshot under `snapshots/` holds the brief that
//! it reads as, or the refusal's words
//! (wrong-input-is-one-table-of-cases-for-each-input). A brief that is a
//! string is read as it is, so that a case can hold text that is no JSON.

use rollway::planning::brief;
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    brief: Value,
}

/// What a case gives: the brief that it reads as, pretty, or `refused` and
/// why.
fn answer(case: &Case) -> String {
    let text = match &case.brief {
        Value::String(text) => text.clone(),
        brief => brief.to_string(),
    };
    match brief::read(&text) {
        Ok(brief) => serde_json::to_string_pretty(&brief).unwrap(),
        Err(words) => format!("refused: {words}"),
    }
}

#[test]
fn each_case_answers_as_its_snapshot() {
    insta::glob!("briefs/*.json", |path| {
        let case: Case = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        insta::assert_snapshot!(answer(&case));
    });
}

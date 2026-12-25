//! The draft's table of cases: each case of `tests/drafts/` is a standing, how
//! many events the store's log holds, a place and a draft,
//! `{ "standing", "count", "place", "draft" }`, and its snapshot under
//! `snapshots/` holds the arguments of the `v1.ProposalMade` that the draft
//! gives, with ids from a counter and a fixed moment, or the refusal's
//! words: the draft's, the schema's, or the rules' as they judge the act
//! against the standing
//! (wrong-input-is-one-table-of-cases-for-each-input). A draft that is a
//! string is given as it is, so that a case can hold text that is no JSON.
//! A case with no standing is read against an empty plan.

use rollway_command::draft::{self, Against};
use rollway_rules::{verdict, Act, Standing, Verdict};
use serde::Deserialize;
use serde_json::Value;

/// The moment that each case's proposal is made at.
const AT: &str = "2026-12-11T09:00:00Z";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    #[serde(default)]
    standing: Standing,
    count: u64,
    place: Option<String>,
    draft: Value,
}

/// What a case gives: the arguments of the proposal that the rules take,
/// pretty, or `refused` and why.
fn answer(case: &Case) -> String {
    let text = match &case.draft {
        Value::String(text) => text.clone(),
        draft => draft.to_string(),
    };
    let mut counter = 0u32;
    let mut ids = || {
        counter += 1;
        Ok(format!("{counter:032x}"))
    };
    let against = Against {
        standing: &case.standing,
        count: case.count,
        place: case.place.as_deref(),
        at: AT,
        ids: &mut ids,
    };
    let event = match draft::proposal(&text, against) {
        Ok(event) => event,
        Err(words) => return format!("refused: {words}"),
    };
    let act = Act::from_event(event.name(), event.args()).expect("a proposal made is an act");
    match verdict(&case.standing, &act) {
        Verdict::Taken(_) => serde_json::to_string_pretty(&event.args()).unwrap(),
        Verdict::Refused(refusal) => format!(
            "refused under {}: {}",
            serde_json::to_value(refusal.rule)
                .unwrap()
                .as_str()
                .unwrap(),
            refusal.words
        ),
    }
}

#[test]
fn each_case_answers_as_its_snapshot() {
    insta::glob!("../drafts", "*.json", |path| {
        let case: Case = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        insta::assert_snapshot!(answer(&case));
    });
}

//! Which rules wait for a plan: each case of `tests/waiting/` is `{ "given",
//! "answer" }`, what a caller read of a drive and the answer to it. The
//! WebAssembly module of `rollway-brief`, whose `waiting` a cloud calls, is
//! held to the same cases in bun (crates/brief/tests/wasm/cases.test.mjs).

use rollway_rules::waiting::{
    waiting, waiting_json, Accepted, Binds, Elaboration, Given, OfElaboration, VersionIs,
};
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

/// The signed rules of an elaboration start together or not at all: for each
/// way in which its three rules can stand, all of them start where none waits
/// for its answer, and none does while one waits.
#[test]
fn the_signed_rules_of_an_elaboration_start_together() {
    use VersionIs::{Accepted as Signed, Proposed, Rejected, Superseded, Withdrawn};
    let every = [Proposed, Signed, Rejected, Withdrawn, Superseded];
    for n in 0..every.len().pow(3) {
        let stands = [every[n % 5], every[n / 5 % 5], every[n / 25]];
        let names = ["a@000000000001", "b@000000000002", "c@000000000003"];
        let of = names.iter().zip(stands);
        let of_rules = of.clone().map(|(rule, is)| OfElaboration {
            rule: (*rule).to_owned(),
            is,
        });
        let signed = of.filter(|(_, is)| *is == Signed);
        let signed: Vec<&str> = signed.map(|(rule, _)| *rule).collect();
        let rules = signed.iter().map(|rule| Accepted {
            rule: (*rule).to_owned(),
            binds: Binds::WholeSystem,
            accepted_in: None,
            intents: Vec::new(),
            held_in: Vec::new(),
            judged: Vec::new(),
            older_than_broker: false,
        });
        let given = Given {
            rules: rules.collect(),
            repositories: vec!["trial/greeter".to_owned()],
            elaborations: vec![Elaboration {
                rules: of_rules.collect(),
            }],
            ..Given::default()
        };
        let start = waiting(&given).start;
        let start: Vec<&str> = start.iter().map(|one| one.rule.as_str()).collect();
        let due = if stands.contains(&Proposed) {
            Vec::new()
        } else {
            signed
        };
        assert_eq!(start, due, "{stands:?}");
    }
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

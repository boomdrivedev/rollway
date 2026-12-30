//! Which rules wait for a plan: each case of `tests/waiting/` is `{ "given",
//! "answer" }`, what a caller read of a drive and the answer to it. The
//! WebAssembly module of `rollway-brief`, whose `waiting` a cloud calls, is
//! held to the same cases in bun (crates/brief/tests/wasm/cases.test.mjs).

use proptest::collection::vec;
use proptest::prelude::*;
use rollway_rules::waiting::{waiting, waiting_json, Accepted, Answered, Binds, Given, Unanswered};
use serde_json::{json, Value};
use time::{Duration, OffsetDateTime};

const REPOSITORIES: [&str; 2] = ["trial/greeter", "trial/mailer"];

#[test]
fn each_case_gives_its_answer() {
    insta::glob!("../waiting", "*.json", |path| {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let given = waiting_json(&case["given"].to_string()).unwrap();
        let given: Value = serde_json::from_str(&given).unwrap();
        assert_eq!(given, case["answer"], "{}", path.display());
    });
}

/// Whatever members answered and when, and whatever still waits for an answer, a
/// rule with nothing else in its way starts now, or at the one time that the
/// answer names, a minute from now at the latest. All of them start together.
fn starts_within_a_minute(signed: &[u8], unanswered: &[bool]) -> Result<(), TestCaseError> {
    let asked_at = OffsetDateTime::from_unix_timestamp(1_798_448_400).unwrap();
    let binds = |n: usize| {
        if n % 3 == 2 {
            Binds::WholeSystem
        } else {
            Binds::Repositories(vec![REPOSITORIES[n % 3].to_owned()])
        }
    };
    let signed = signed.iter().enumerate();
    let signed = signed.map(|(n, ago)| Answered {
        rule: format!("signed-{n}@000000000001"),
        binds: binds(n),
        at: asked_at - Duration::seconds(i64::from(*ago)),
    });
    let answered: Vec<Answered> = signed.collect();
    let rules = answered.iter().map(|one| Accepted {
        rule: one.rule.clone(),
        binds: one.binds.clone(),
        accepted_in: None,
        supersedes: Vec::new(),
        intents: Vec::new(),
        held_in: Vec::new(),
        judged: Vec::new(),
        older_than_broker: false,
    });
    let waits = unanswered.iter().enumerate().filter(|(_, waits)| **waits);
    let waits = waits.map(|(n, _)| Unanswered {
        rule: format!("waits-{n}@000000000001"),
        binds: binds(n),
    });
    let mut given = Given {
        rules: rules.collect(),
        repositories: REPOSITORIES.map(str::to_owned).to_vec(),
        unanswered: waits.collect(),
        answered,
        asked_at: Some(asked_at),
        ..Given::default()
    };
    let mut answer = waiting(&given);
    if let Some(starts_at) = answer.starts_at {
        prop_assert!(!given.unanswered.is_empty());
        prop_assert!(answer.start.is_empty());
        prop_assert!(asked_at < starts_at && starts_at <= asked_at + Duration::MINUTE);
        given.asked_at = Some(starts_at);
        answer = waiting(&given);
    }
    prop_assert_eq!(answer.starts_at, None);
    prop_assert_eq!(answer.start.len(), answer.rules.len());
    Ok(())
}

proptest! {
    #[test]
    fn a_rule_starts_within_a_minute(
        signed in vec(0..=150_u8, 1..6),
        unanswered in vec(any::<bool>(), 0..4),
    ) {
        starts_within_a_minute(&signed, &unanswered)?;
    }
}

/// A time that is not RFC 3339 is refused, and never read as none.
#[test]
fn a_time_of_another_form() {
    let given = json!({
        "rules": [], "repositories": [], "units": [], "runs": [],
        "asked_at": 1_798_448_400,
    });
    assert!(waiting_json(&given.to_string()).is_err());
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

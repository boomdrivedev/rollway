//! The answers' table of cases: each case of `tests/answers/` is a brief, a
//! standing, the walk's questions, the answers and the settled answers or
//! none, `{ "brief", "standing", "questions", "answers", "settled" }`, and
//! its snapshot under `snapshots/` holds the acts that the run composes and
//! the amendments of its started units, none of which has one before,
//! with ids from a counter, a fixed moment and the questions' point as the
//! store's count, each as the store's log holds its event, or the clashes
//! (wrong-input-is-one-table-of-cases-for-each-input). Answers that are a
//! string are read as they are, so that a case can hold text that is no
//! JSON; answers or settled answers that are null or absent are not there.
//! A case with no standing is read against an empty plan.

use std::collections::{BTreeMap, BTreeSet};

use rollway_command::planning::acts::{self, Against, Amending, Failed};
use rollway_command::planning::answers::{self, Clash};
use rollway_command::planning::started;
use rollway_command::planning::walk::Questions;
use rollway_rules::signed::{Maker, ReadUpTo};
use rollway_rules::Standing;
use serde::Deserialize;
use serde_json::{json, Value};

/// The moment that each case's acts are made at.
const AT: &str = "2026-12-11T09:00:00Z";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    brief: Value,
    #[serde(default)]
    standing: Standing,
    questions: Questions,
    #[serde(default)]
    answers: Value,
    #[serde(default)]
    settled: Value,
}

/// The text of a file that `value` gives, or none for null.
fn text(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::String(text) => Some(text.clone()),
        value => Some(value.to_string()),
    }
}

/// The clashes, as their snapshot holds them.
fn clashed(clashes: &[Clash]) -> String {
    format!(
        "clashes: {}",
        serde_json::to_string_pretty(&json!(clashes)).unwrap()
    )
}

/// What a case gives: the acts, pretty, or the clashes.
fn answer(case: &Case) -> String {
    let brief = rollway_brief::read(&case.brief.to_string()).expect("each case's brief reads");
    let checked = match answers::checked(
        &brief,
        &case.questions,
        text(&case.answers).as_deref(),
        text(&case.settled).as_deref(),
        &case.standing,
        None,
        &BTreeSet::new(),
    ) {
        Ok(checked) => checked,
        Err(clashes) => return clashed(&clashes),
    };
    let mut counter = 0u32;
    let mut ids = || {
        counter += 1;
        Ok(format!("{counter:032x}"))
    };
    let maker = Maker {
        drive: "local".to_owned(),
        read_up_to: ReadUpTo {
            number: case.questions.point,
            head: "0".repeat(64),
        },
        signers_last_act: None,
    };
    let against = Against {
        standing: &case.standing,
        maker: &maker,
        at: AT,
        ids: &mut ids,
    };
    let started = started::started(
        &brief.drive,
        (&case.standing, &BTreeMap::new()),
        &[],
        &BTreeSet::new(),
    );
    let composed = acts::composed(&brief, &case.questions, &checked, against);
    let composed = composed.and_then(|composed| {
        let amending = Amending {
            started: &started,
            host: Ok(None),
            at: AT,
            ids: &mut ids,
        };
        let amendments = acts::amendments(&brief, &checked, amending)?;
        Ok(acts::with_amendments(composed.composed, &amendments))
    });
    match composed {
        Ok(composed) => {
            let events: Vec<Value> = composed
                .iter()
                .map(|act| json!({"name": act.event.name(), "args": act.event.args()}))
                .collect();
            serde_json::to_string_pretty(&events).unwrap()
        }
        Err(Failed::Clashes(clashes)) => clashed(&clashes),
        Err(Failed::Words(words)) => format!("failed: {words}"),
    }
}

#[test]
fn each_case_answers_as_its_snapshot() {
    insta::glob!("../answers", "*.json", |path| {
        let case: Case = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        insta::assert_snapshot!(answer(&case));
    });
}

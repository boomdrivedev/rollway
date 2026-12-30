//! The draft's table of cases: each case of `tests/drafts/` is a standing, how
//! many events the store's log holds, a place and a draft,
//! `{ "standing", "count", "place", "draft" }`, and where a proposal of the
//! standing waits, who made it and each of its changes, `waiting`. Its snapshot
//! under `snapshots/` holds the arguments of the `v1.ProposalMade` that the
//! draft gives, with ids from a counter and a fixed moment, or of a draft that
//! joins a waiting proposal each of its events; or the refusal's words: the
//! draft's, the schema's, or the rules' as they judge each event against the
//! standing (wrong-input-is-one-table-of-cases-for-each-input). A draft that is a
//! string is given as it is, so that a case can hold text that is no JSON.
//! A case with no standing is read against an empty plan.

use rollway_command::draft::{self, Against};
use rollway_command::store::tables::ProposalColumns;
use rollway_rules::joining::ChangeMaker;
use rollway_rules::signed::{Maker, ReadUpTo};
use rollway_rules::{Proposal, Standing};
use serde::Deserialize;
use serde_json::{json, Value};

/// The moment that each case's proposal is made at.
const AT: &str = "2026-12-11T09:00:00Z";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    #[serde(default)]
    standing: Standing,
    #[serde(default)]
    waiting: Vec<Waiting>,
    count: u64,
    place: Option<String>,
    draft: Value,
}

/// Who made a proposal of the standing and each of its changes, in their
/// order.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Waiting {
    proposal: String,
    place: Option<String>,
    #[serde(default)]
    changes: Vec<Made>,
}

/// Who made a change: a place or none, and whether a member signed it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Made {
    place: Option<String>,
    signed: bool,
}

impl Waiting {
    fn columns(&self) -> ProposalColumns {
        let makers = (1..).zip(&self.changes).map(|(number, made)| ChangeMaker {
            number,
            place: made.place.clone(),
            signed: made.signed,
        });
        ProposalColumns {
            proposal: self.proposal.clone(),
            place: self.place.clone(),
            makers: makers.collect(),
            ..ProposalColumns::default()
        }
    }
}

/// What a case gives: the arguments of the proposal that the rules take, or
/// each event where a proposal waits, pretty, or `refused` and why.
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
    let maker = Maker {
        drive: "local".to_owned(),
        read_up_to: ReadUpTo {
            number: case.count,
            head: "0".repeat(64),
        },
        signers_last_act: None,
    };
    let columns: Vec<ProposalColumns> = case.waiting.iter().map(Waiting::columns).collect();
    let against = Against {
        standing: &case.standing,
        maker: &maker,
        named: None,
        columns: &columns,
        place: case.place.as_deref(),
        at: AT,
        ids: &mut ids,
    };
    let resolved = match draft::resolved(&text, against) {
        Ok(resolved) => resolved,
        Err(words) => return format!("refused: {words}"),
    };
    if let Err(refusal) = resolved.after {
        return format!(
            "refused under {}: {}",
            serde_json::to_value(refusal.rule)
                .unwrap()
                .as_str()
                .unwrap(),
            refusal.words
        );
    }
    let events = resolved.events;
    if !case.standing.proposals.iter().any(Proposal::waits) {
        return serde_json::to_string_pretty(&events[0].args()).unwrap();
    }
    let events: Vec<Value> = events
        .iter()
        .map(|event| json!({"name": event.name(), "args": event.args()}))
        .collect();
    serde_json::to_string_pretty(&events).unwrap()
}

#[test]
fn each_case_answers_as_its_snapshot() {
    insta::glob!("../drafts", "*.json", |path| {
        let case: Case = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        insta::assert_snapshot!(answer(&case));
    });
}

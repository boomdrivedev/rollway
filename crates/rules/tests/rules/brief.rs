//! The brief of a unit's launch: each case of `tests/briefs/` is
//! `{ "standing", "unit", "drive" }`, a plan, the id of one of its units and
//! the drive of the launch, with `serves` where Boom gave the intents of the
//! unit's claims, and its snapshot under `snapshots/`,
//! `unit_brief`, holds the brief, or `error: ` and the words
//! (wrong-input-is-one-table-of-cases-for-each-input). The
//! WebAssembly module's `unit_brief` is held to the same snapshots in bun
//! (tests/wasm/cases.test.mjs).

use rollway_rules::{Standing, Written};
use serde_json::Value;

use crate::acts::{id, part_answered, takes, AT};
use crate::some_bolts::{
    approve, change, new_work, of_three, yes, HELP, LIST, PART, PLAN, SET, SHEET,
};

#[test]
fn each_case_gives_the_brief_of_its_snapshot() {
    insta::glob!("../briefs", "*.json", |path| {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let unit = case["unit"].as_str().unwrap();
        let drive = case["drive"].as_str().unwrap();
        let serves = case.get("serves").map(Value::to_string);
        let standing = case["standing"].to_string();
        let given = rollway_rules::unit_brief_json(&standing, unit, drive, serves.as_deref());
        let given = given.unwrap_or_else(|words| format!("error: {words}"));
        insta::assert_snapshot!("unit_brief", given);
    });
}

/// A case of the table, to change.
fn sent_back_once() -> Value {
    let path = "tests/briefs/a-unit-whose-plan-was-sent-back-once.json";
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn brief_of(case: &Value) -> String {
    let unit = case["unit"].as_str().unwrap();
    rollway_rules::unit_brief_json(&case["standing"].to_string(), unit, "local", None).unwrap()
}

/// A unit's own words leave no room for its one note, so the brief says when
/// it was written and where it stands, and still launches. With no room for
/// that either, it is the brief of a unit with no note.
#[test]
fn a_note_that_no_brief_has_room_for() {
    let mut case = sent_back_once();
    let with = |case: &mut Value, length: usize| {
        case["standing"]["plan"]["units"][0]["words"] = "w".repeat(length).into();
        brief_of(case)
    };
    case["standing"]["written"]["notes"][0]["words"] = "n".repeat(8_000).into();
    let brief = with(&mut case, 28_000);
    assert!(brief.chars().count() <= 32_768);
    assert!(brief.contains("the oldest note, of 2026-12-20T09:00:00Z"));
    assert!(!brief.contains("nnn"));

    let long = with(&mut case, 40_000);
    case["standing"]["written"] = serde_json::json!({});
    assert_eq!(long, brief_of(&case));
}

/// What people wrote, kept from `args`, the answer that left `standing`.
fn keep(written: &mut Written, standing: &mut Standing, args: Value) {
    takes(standing, PART, args.clone());
    written.keep(standing, PART, &args);
}

/// The words of each note that the brief of the unit `n` has.
fn notes(written: &Written, standing: &Standing, n: u8) -> Vec<String> {
    let unit = standing.plan.unit(&id(n)).unwrap();
    let notes = written.on_unit(standing, unit).into_iter();
    notes.map(|note| note.words.clone()).collect()
}

/// A yes for one bolt and its note are for the units that it named, and a send back
/// for those that waited then: none of them was work already.
#[test]
fn each_note_is_for_the_units_of_its_answer() {
    let (mut standing, mut written) = (of_three(), Written::default());
    let with = |mut args: Value, words: &str| {
        args["notes"] = words.into();
        args
    };
    let first = with(yes(&standing, None, &[LIST]), "The list first.");
    keep(&mut written, &mut standing, first);
    let back = part_answered(&standing, PLAN, None, "sent-back");
    keep(&mut written, &mut standing, with(back, "Shorter words."));
    let second = with(yes(&standing, None, &[SHEET]), "Then the sheet.");
    keep(&mut written, &mut standing, second);

    assert!(standing.proposals[0].waits());
    assert_eq!(notes(&written, &standing, 1), ["The list first."]);
    let of_sheet = ["Shorter words.", "Then the sheet."];
    assert_eq!(notes(&written, &standing, 3), of_sheet);

    // A text of an older build gives no units, and its note is for the whole part.
    for note in &mut written.notes {
        note.units = None;
    }
    assert_eq!(notes(&written, &standing, 1).len(), 3);
}

/// The intents of a unit that is work are those of its part, while the rest of its
/// proposal waits and a newer parts set does not name the unit. A unit that waits has
/// none.
#[test]
fn the_intents_of_a_unit_whose_proposal_waits() {
    const INTENT: &str = "each-page-is-read@0a1b2c3d4e5f";
    const OTHER: &str = "each-page-is-found@1a2b3c4d5e6f";
    let mut standing = of_three();
    let parts = |standing: &Standing, intent: &str, bolts: &[u8], units: &[u8]| {
        let change = standing.proposals[0].last_change();
        serde_json::json!({
            "proposal": id(PLAN), "change": change, "at": AT,
            "parts": [{
                "owner": null, "intents": [intent],
                "bolts": bolts.iter().map(|bolt| id(*bolt)).collect::<Vec<_>>(),
                "units": units.iter().map(|unit| id(*unit)).collect::<Vec<_>>(),
            }],
        })
    };
    let all = parts(&standing, INTENT, &[LIST, SHEET, HELP], &[1, 2, 3, 4, 5, 6]);
    takes(&mut standing, SET, all);
    approve(&mut standing, None, &[LIST]);
    assert_eq!(standing.intents_beside(&id(1)), [INTENT]);
    change(
        &mut standing,
        serde_json::json!({"act": "add", "unit": new_work(7, SHEET)}),
    );
    let left = parts(&standing, OTHER, &[SHEET, HELP], &[3, 4, 5, 6, 7]);
    takes(&mut standing, SET, left);
    assert_eq!(standing.intents_beside(&id(1)), [INTENT]);
    assert!(standing.intents_beside(&id(3)).is_empty());
}

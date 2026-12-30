//! Which amendments of an attempt are handed over, wait or are refused: each
//! case of `tests/amendments/` is `{ "given", "ledger" }`, what a caller read
//! of one attempt and the drive's ledger, and its snapshot under `snapshots/`,
//! `amendments`, holds the text that the JSON form gives, or `error: ` and the
//! words (wrong-input-is-one-table-of-cases-for-each-input). The WebAssembly
//! module's `amendments` is held to the same snapshots in bun
//! (tests/wasm/cases.test.mjs). So is its `rests_on` to the snapshots
//! `rests_on`, which hold what the text form gives for each case of
//! `tests/rests_on/`, `{ "given" }`. A refusal's snapshot holds no line and no
//! column, since the order of a text's fields differs between builds.
//!
//! The properties begin from generated good amendments of one attempt, each of
//! which follows the one before it (a-rule-over-every-input-is-one-property-test).

use std::collections::BTreeSet;
use std::path::PathBuf;

use proptest::prelude::*;
use rollway_rules::{amendments_json, rests_on_json};
use serde_json::{json, Value};
use weir_sign::soft::{Made, SoftKey};

/// The namespace that a person's signature in Boom is made in.
const BOOM: &str = "boom";
/// What the signature of other bytes in the table is over.
const OTHER_BYTES: &str = "other bytes";
/// The planning run of each good amendment.
const RUN: &str = "4bf92f3577b34da6a3ce929d0e0e4736";

/// The key of the member of the table's ledger, by 1, and one that the ledger
/// does not hold, by 2.
fn key(seed: u8) -> SoftKey {
    SoftKey::new(Made::Ed25519Sk, seed)
}

/// The text that a case gives for `value`: a string as it is, and any other
/// value as its JSON.
fn text(value: &Value) -> String {
    value.as_str().map_or(value.to_string(), str::to_owned)
}

/// The words of a refusal without the ` at line N column N` at their end. A build
/// that holds serde_json's `preserve_order`, which the tests of `rollway-brief` ask
/// for, writes a case's fields in another order than one that does not.
fn with_no_column(words: &str) -> &str {
    let is_number = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    match words.rsplit_once(" at line ") {
        Some((before, at)) => match at.split_once(" column ") {
            Some((line, column)) if is_number(line) && is_number(column) => before,
            _ => words,
        },
        None => words,
    }
}

#[test]
fn each_case_gives_its_answer() {
    insta::glob!("../amendments", "*.json", |path| {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let given = amendments_json(&text(&case["given"]), &text(&case["ledger"]));
        let given = given.unwrap_or_else(|words| format!("error: {}", with_no_column(&words)));
        insta::assert_snapshot!("amendments", given);
    });
}

#[test]
fn each_case_of_what_an_attempt_rests_on() {
    insta::glob!("../rests_on", "*.json", |path| {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let given = rests_on_json(&text(&case["given"]));
        let given = given.unwrap_or_else(|words| format!("error: {}", with_no_column(&words)));
        insta::assert_snapshot!("rests_on", given);
    });
}

/// Each signature of the table is made again by weir-sign's software keys, so
/// that no case holds one that nobody can make.
#[test]
fn each_signature_of_a_case_is_made_again() {
    let folder: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "amendments"]
        .iter()
        .collect();
    let mut again = 0;
    for file in std::fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        let case: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        for entry in case["given"]["accepts"].as_array().into_iter().flatten() {
            let Some(signature) = entry["signature"].as_str() else {
                continue;
            };
            let signed = entry["signed"].as_str().unwrap();
            let of = |bytes: &str| [1, 2].map(|seed| key(seed).sign(BOOM, bytes.as_bytes()));
            let made = [of(signed), of(OTHER_BYTES)].concat();
            assert!(made.iter().any(|made| made == signature), "{path:?}");
            again += 1;
        }
    }
    assert!(again > 0, "no case holds a signature");
}

/// The claim that the amendment numbered `n` changes, at its version `at`.
fn version(n: usize, at: usize) -> String {
    format!("claim-{n}@{:012x}", n * 16 + at)
}

fn amendment_id(n: usize) -> String {
    format!("{:032x}", 0xa0 + n)
}

/// The entry of Boom's log by which a person accepts `version`, signed by the
/// key of `seed`.
fn accept(version: &str, seed: u8) -> Value {
    let (name, at) = version.split_once('@').unwrap();
    let act = json!({
        "act": "accepted", "actor": {"person": "ada"},
        "versions": [{"name": name, "version": at}],
    });
    let signed = act.to_string();
    let signature = key(seed).sign(BOOM, signed.as_bytes());
    json!({"counted": true, "signed": signed, "signature": signature})
}

/// The records of an open attempt with `lines.len()` good amendments, each of
/// which follows the one before it. The amendment `n` changes a claim of its
/// own, over the `lines[n]` versions between the one that the unit rests on
/// and its newest. The place holds the first `taken` of them.
fn good(lines: &[usize], taken: usize) -> Value {
    let mut amendments = Vec::new();
    let (mut claims, mut versions, mut accepts) = (Vec::new(), Vec::new(), Vec::new());
    for (n, between) in lines.iter().enumerate() {
        let newest = between + 1;
        claims.push(version(n, 0));
        versions.extend((0..=newest).map(|at| {
            json!({
                "claim": version(n, at),
                "status": if at == newest { "accepted" } else { "superseded" },
                "base": at.checked_sub(1).map(|before| version(n, before)),
                "supersedes": null,
            })
        }));
        accepts.push(accept(&version(n, newest), 1));
        amendments.push(json!({
            "id": amendment_id(n),
            "follows": n.checked_sub(1).map(amendment_id),
            "made_by": RUN,
            "claims": [{"claim": version(n, newest), "replaces": version(n, 0)}],
            "words": "The new words.",
            "change": "What to change.",
        }));
    }
    let left = amendments.split_off(taken.min(amendments.len()));
    let left = left.into_iter();
    let left = left.map(|amendment| json!({"host": null, "amendment": amendment}));
    json!({
        "attempt": {"stands": "open", "claims": claims, "taken": amendments},
        "amendments": left.collect::<Vec<_>>(),
        "planning_runs": [{"place": RUN, "host": null}, {"place": "f".repeat(32), "host": null}],
        "versions": versions,
        "accepts": accepts,
    })
}

/// The ledger that holds the key of 1 for a member, and one of another.
fn ledger() -> Value {
    let held = |seed: u8| {
        json!({
            "member": format!("mbr-{seed}"),
            "key": key(seed).public_key().to_openssh().unwrap(),
            "registered": seed, "revoked": null,
        })
    };
    json!({"keys": [held(1), held(3)], "heads": [], "incomplete": null})
}

/// The answers to the records `given`, by `ledger`.
fn judged(given: &Value, ledger: &Value) -> Vec<Value> {
    let answers = amendments_json(&given.to_string(), &ledger.to_string()).unwrap();
    serde_json::from_str(&answers).unwrap()
}

/// The ids of those of `answers` that are handed over, in their order.
fn handed_over(answers: &[Value]) -> Vec<&str> {
    let handed = answers.iter();
    let handed = handed.filter(|answer| answer["answer"] == "hand_over");
    handed
        .filter_map(|one| one["amendment_id"].as_str())
        .collect()
}

/// Takes the one of `list` for which `is_it` holds out of it.
fn without(list: &mut Value, is_it: impl Fn(&Value) -> bool) {
    list.as_array_mut().unwrap().retain(|one| !is_it(one));
}

/// How many faults [`fault`] knows.
const FAULTS: usize = 17;

/// Gives the last amendment of `given`, whose claim is the one of `n` with
/// `between` versions between, one fault, or takes one record of it away.
fn fault(which: usize, (given, ledger): (&mut Value, &mut Value), n: usize, between: usize) {
    let newest = version(n, between + 1);
    let oldest = version(n, 0);
    let last = given["amendments"].as_array().unwrap().len() - 1;
    let of_newest = |one: &Value| one["claim"] == newest.as_str();
    let at = |given: &Value| {
        let versions = given["versions"].as_array().unwrap();
        versions.iter().position(of_newest).unwrap()
    };
    let is_accept = |one: &Value| one["signed"].as_str().unwrap().contains(&newest[..7]);
    match which {
        0 => given["attempt"]["stands"] = json!("landed"),
        1 => given["attempt"]["stands"] = json!("ended"),
        2 => given["attempt"]["stands"] = json!("no_place"),
        3 => given["amendments"][last]["amendment"]["made_by"] = Value::Null,
        4 => given["amendments"][last]["host"] = json!("hst-1"),
        5 => without(&mut given["planning_runs"], |run| run["place"] == RUN),
        6 => given["amendments"][last]["amendment"]["follows"] = json!("e".repeat(32)),
        7 => without(&mut given["attempt"]["claims"], |claim| {
            *claim == oldest.as_str()
        }),
        8 => without(&mut given["versions"], of_newest),
        9 => {
            let at = at(given);
            given["versions"][at]["status"] = json!("proposed");
        }
        10 => {
            let at = at(given);
            given["versions"][at]["status"] = json!("superseded");
        }
        11 => {
            let at = at(given);
            given["versions"][at]["base"] = Value::Null;
        }
        12 => without(&mut given["accepts"], is_accept),
        13..=15 => {
            let accepts = given["accepts"].as_array_mut().unwrap();
            let accept_at = accepts.iter().position(is_accept).unwrap();
            match which {
                13 => accepts[accept_at]["counted"] = json!(false),
                14 => accepts[accept_at]["signature"] = Value::Null,
                _ => accepts[accept_at] = accept(&newest, 2),
            }
        }
        _ => without(&mut ledger["keys"], |held| held["member"] == "mbr-1"),
    }
}

/// How many versions lie between those of each amendment of an attempt, and
/// how many of the amendments its place took.
fn lines() -> impl Strategy<Value = (Vec<usize>, usize)> {
    prop::collection::vec(0..3_usize, 1..5).prop_flat_map(|lines| {
        let count = lines.len();
        (Just(lines), 0..count)
    })
}

/// An amendment of a drawn attempt: its id among few, so that some come
/// twice, what it follows, the claim that it changes, and whether its accept
/// was read.
type Drawn = (usize, Option<usize>, usize, bool);

proptest! {
    #[test]
    fn one_fault_hands_nothing_over(
        (lines, taken) in lines(),
        which in 0..FAULTS,
    ) {
        let (mut given, mut ledger) = (good(&lines, taken), ledger());
        let all: Vec<String> = (taken..lines.len()).map(amendment_id).collect();
        let answers = judged(&given, &ledger);
        prop_assert_eq!(handed_over(&answers), all);
        let last = lines.len() - 1;
        fault(which, (&mut given, &mut ledger), last, lines[last]);
        let answers = judged(&given, &ledger);
        prop_assert!(!handed_over(&answers).contains(&amendment_id(last).as_str()));
        let words = &answers.last().unwrap()["words"];
        prop_assert!(words.as_str().is_some_and(|words| !words.is_empty()));
    }

    #[test]
    fn what_is_handed_over_is_one_line(
        drawn in prop::collection::vec(
            (0..6_usize, prop::option::of(0..6_usize), 0..4_usize, prop::bool::weighted(0.9)),
            1..10,
        ),
        taken in 0..2_usize,
    ) {
        let drawn: Vec<Drawn> = drawn;
        let mut given = good(&[0; 4], 4);
        let mut held = given["attempt"]["taken"].take();
        let all = held.as_array().unwrap().clone();
        held.as_array_mut().unwrap().truncate(taken);
        given["attempt"]["taken"] = held;
        for (_, _, claim, is_read) in &drawn {
            if !is_read {
                let name = format!("\"claim-{claim}\"");
                without(&mut given["accepts"], |one| {
                    one["signed"].as_str().unwrap().contains(&name)
                });
            }
        }
        given["amendments"] = drawn.iter().map(|(id, follows, claim, _)| {
            let mut amendment = all[*claim].clone();
            amendment["id"] = json!(amendment_id(*id));
            amendment["follows"] = json!(follows.map(amendment_id));
            json!({"host": null, "amendment": amendment})
        }).collect();

        let answers = judged(&given, &ledger());
        let ids: Vec<&str> = answers.iter().filter_map(|one| one["amendment_id"].as_str()).collect();
        prop_assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), ids.len());
        let mut last = taken.checked_sub(1).map(amendment_id);
        for id in handed_over(&answers) {
            let mut amendments = given["amendments"].as_array().unwrap().iter();
            let first = amendments.find(|one| one["amendment"]["id"] == id).unwrap();
            prop_assert_eq!(first["amendment"]["follows"].as_str(), last.as_deref());
            last = Some(id.to_owned());
        }
    }

    /// What an attempt rests on is what the judge's hand-overs and waits
    /// leave. Those are the ones that the judge hands over once nothing that
    /// it refused is there, and each record that it waited for is.
    #[test]
    fn what_an_attempt_rests_on_is_the_judges_line(
        drawn in prop::collection::vec(
            (
                0..8_usize,
                prop::option::weighted(0.3, prop::option::of(0..8_usize)),
                0..4_usize,
                prop::bool::weighted(0.8),
                prop::bool::weighted(0.8),
            ),
            1..10,
        ),
        taken in 0..3_usize,
        has_place in any::<bool>(),
    ) {
        let mut given = good(&[0; 4], 4);
        let all = given["attempt"]["taken"].as_array().unwrap().clone();
        given["attempt"]["taken"] = json!(all[..taken]);
        if !has_place {
            given["attempt"]["stands"] = json!("no_place");
        }
        // Most follow the one before them in the list, so that many count.
        let mut before = taken.checked_sub(1).map(amendment_id);
        let mut written = Vec::new();
        for (id, follows, claim, is_of_a_run, _) in &drawn {
            let id = amendment_id(*id);
            let mut amendment = all[*claim].clone();
            amendment["id"] = json!(id);
            amendment["follows"] = match follows {
                Some(follows) => json!(follows.map(amendment_id)),
                None => json!(before),
            };
            if !is_of_a_run {
                amendment["made_by"] = Value::Null;
            }
            before = Some(id);
            written.push(json!({"host": null, "amendment": amendment}));
        }
        given["amendments"] = json!(written);

        let mut in_time = given.clone();
        for (_, _, claim, _, is_read) in &drawn {
            if !is_read {
                let name = format!("\"claim-{claim}\"");
                without(&mut in_time["accepts"], |one| {
                    one["signed"].as_str().unwrap().contains(&name)
                });
            }
        }
        let answers = judged(&in_time, &ledger());
        let refused = answers.iter().filter(|answer| answer["answer"] == "refuse");
        let refused: Vec<Value> = refused.map(|answer| answer["amendment_id"].clone()).collect();

        let mut attempt = given["attempt"]["taken"].as_array().unwrap().clone();
        attempt.extend(written.iter().map(|one| one["amendment"].clone()));
        let rests_on = rests_on_json(&json!({
            "claims": given["attempt"]["claims"], "amendments": attempt, "refused": refused,
        }).to_string()).unwrap();
        let rests_on: Value = serde_json::from_str(&rests_on).unwrap();

        given["attempt"]["stands"] = json!("open");
        without(&mut given["amendments"], |one| refused.contains(&one["amendment"]["id"]));
        let left = judged(&given, &ledger());
        let left = handed_over(&left);
        let mut claims: BTreeSet<String> = (0..4).map(|n| version(n, 0)).collect();
        let mut last = Value::Null;
        for (n, amendment) in attempt.iter().enumerate() {
            let id = amendment["id"].as_str().unwrap();
            let is_first = attempt.iter().position(|one| one["id"] == id) == Some(n);
            if n < taken || is_first && left.contains(&id) {
                let pair = &amendment["claims"][0];
                claims.remove(pair["replaces"].as_str().unwrap());
                claims.insert(pair["claim"].as_str().unwrap().to_owned());
                last = amendment["id"].clone();
            }
        }
        let given: Vec<String> = serde_json::from_value(rests_on["claims"].clone()).unwrap();
        prop_assert_eq!(given.into_iter().collect::<BTreeSet<_>>(), claims);
        prop_assert_eq!(&rests_on["last"], &last);
    }

    #[test]
    fn the_same_records_give_the_same_answer(
        (lines, taken) in lines(),
        which in prop::option::of(0..FAULTS),
        turn in 1..7_usize,
        is_complete in any::<bool>(),
    ) {
        let (mut given, mut ledger) = (good(&lines, taken), ledger());
        let last = lines.len() - 1;
        if let Some(which) = which {
            fault(which, (&mut given, &mut ledger), last, lines[last]);
        }
        if !is_complete {
            ledger["incomplete"] = json!("the entry 9 does not read");
        }
        // Two accepts of one version, and two reads of one version, give the
        // same words too, whichever comes first.
        let newest = version(last, lines[last] + 1);
        given["accepts"].as_array_mut().unwrap().push(accept(&newest, 2));
        let again = json!({
            "claim": newest, "status": "withdrawn", "base": null, "supersedes": null,
        });
        given["versions"].as_array_mut().unwrap().push(again);
        let answers = amendments_json(&given.to_string(), &ledger.to_string()).unwrap();
        for list in ["planning_runs", "versions", "accepts"] {
            let list = given[list].as_array_mut().unwrap();
            let by = turn % list.len().max(1);
            list.rotate_left(by);
            list.reverse();
        }
        ledger["keys"].as_array_mut().unwrap().reverse();
        let turned = amendments_json(&given.to_string(), &ledger.to_string()).unwrap();
        prop_assert_eq!(answers, turned);
    }
}

//! Whom a proposal counts for: each yes in Boom's log is signed by a security
//! key that weir-sign makes in software, and read with the ledger that the
//! test gives.

use rollway_rules::owners_json;
use serde_json::{json, Value};
use weir_sign::soft::{Made, SoftKey};

const ADA: &str = "mbr-ada";
const SAM: &str = "mbr-sam";
/// The intent that the first part of the readings' case names.
const FIRST: &str = "every-act-is-signed-with-a-passkey";
/// The intent that the second part names.
const SECOND: &str = "a-promotion-names-what-it-makes-hold";

fn key_of(member: &str) -> SoftKey {
    SoftKey::new(Made::Ed25519Sk, if member == ADA { 1 } else { 2 })
}

/// The ledger that holds the key of each of `members`, Ada's revoked since.
fn ledger(members: &[&str]) -> Value {
    let keys = members.iter().map(|member| {
        json!({
            "member": member,
            "key": key_of(member).public_key().to_openssh().unwrap(),
            "registered": 1,
            "revoked": (*member == ADA).then_some(9),
        })
    });
    json!({"keys": keys.collect::<Vec<_>>(), "heads": [], "incomplete": null})
}

/// The entry of Boom's log of `act`, signed by the key of `member`.
fn signed(member: &str, act: &Value) -> Value {
    let text = act.to_string();
    let signature = key_of(member).sign("boom", text.as_bytes());
    json!({"number": 1, "counted": true, "signed": text, "signature": signature})
}

/// An agent's version of `intent`, which waits.
fn proposed(intent: &str) -> Value {
    let act = json!({
        "act": "intent_proposed", "actor": {"agent": {"provenance": "run-1"}},
        "intent": {"name": intent},
    });
    json!({"counted": true, "signed": act.to_string(), "signature": null})
}

/// The answer `answer` of `member` to a version of `intent`.
fn answered(member: &str, intent: &str, answer: &str) -> Value {
    let act = json!({
        "act": "intent_answered", "actor": {"person": "a-name"},
        "name": intent, "version": "4b6d8f0a2c1e", "answer": answer,
    });
    signed(member, &act)
}

/// The own version of `intent` that `member` signed.
fn own(member: &str, intent: &str) -> Value {
    let act = json!({
        "act": "intent_proposed", "actor": {"person": "a-name"}, "intent": {"name": intent},
    });
    signed(member, &act)
}

/// The standing of a waiting proposal of two parts, one for each intent.
fn two_parts() -> Value {
    let path = format!(
        "{}/tests/readings/a-yes-beside-a-part-that-waits.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let case: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    case["standing"].clone()
}

/// The same proposal with one part of no member, which names `intents`, as
/// an ask on any computer leaves it.
fn one_part(intents: &[&str]) -> Value {
    let mut standing = two_parts();
    let proposal = &mut standing["proposals"][0];
    let units: Vec<Value> = proposal["units"].as_array().unwrap().to_vec();
    let units: Vec<&Value> = units.iter().map(|unit| &unit["id"]).collect();
    let cited: Vec<String> = intents
        .iter()
        .map(|intent| format!("{intent}@4b6d8f0a2c1e"))
        .collect();
    let part = json!({
        "owner": null, "intents": cited, "units": units,
        "bolts": ["b0000000000000000000000000000009"],
    });
    proposal["parts"][0]["parts"] = json!([part]);
    proposal["answers"] = json!([]);
    standing
}

/// Whom the one proposal of `standing` counts for, by `log`, `claims` and
/// the ledger of `members`.
fn read(standing: &Value, log: &[Value], claims: &Value, members: &[&str]) -> Value {
    let answer = owners_json(
        &standing.to_string(),
        &json!(log).to_string(),
        &claims.to_string(),
        &ledger(members).to_string(),
    );
    let mut entries: Vec<Value> = serde_json::from_str(&answer.unwrap()).unwrap();
    assert_eq!(entries.len(), 1);
    entries.remove(0)
}

/// The first yes that put the intent in progress gives its owner: no agent's
/// version, no other answer, no entry that Boom does not count, and nobody's
/// later version.
#[test]
fn the_member_whose_yes_put_the_intent_in_progress() {
    let standing = one_part(&[FIRST]);
    let mut uncounted = answered(SAM, FIRST, "accept");
    uncounted["counted"] = json!(false);
    let accepted = [
        proposed(FIRST),
        answered(SAM, SECOND, "accept"),
        answered(SAM, FIRST, "reject"),
        uncounted,
        answered(ADA, FIRST, "accept"),
        own(SAM, FIRST),
    ];
    let members = [ADA, SAM];
    let entry = read(&standing, &accepted, &json!([]), &members);
    assert_eq!(entry["owner"], ADA);
    assert_eq!(entry["parts"][0]["part"], Value::Null);
    assert_eq!(entry["parts"][0]["owner"], ADA);
    let intent = json!({"intent": format!("{FIRST}@4b6d8f0a2c1e"), "owner": ADA});
    assert_eq!(entry["parts"][0]["intents"], json!([intent]));

    let made = [own(SAM, FIRST), answered(ADA, FIRST, "accept")];
    let entry = read(&standing, &made, &json!([]), &members);
    assert_eq!(entry["owner"], SAM);
}

/// No owner where the ledger holds the key for no member, where the
/// signature is of another text or in another namespace, and where Boom's
/// log holds no yes; and a later act of a known member does not stand in.
#[test]
fn a_yes_whose_member_is_not_known() {
    let standing = one_part(&[FIRST]);
    let mut changed = answered(ADA, FIRST, "accept");
    changed["signature"] = answered(ADA, SECOND, "accept")["signature"].clone();
    let mut elsewhere = answered(ADA, FIRST, "accept");
    let text = elsewhere["signed"].as_str().unwrap().to_owned();
    elsewhere["signature"] = json!(key_of(ADA).sign("rollway", text.as_bytes()));
    let accepted = || answered(ADA, FIRST, "accept");
    let cases: [(Vec<Value>, &[&str]); 4] = [
        (vec![accepted(), own(SAM, FIRST)], &[SAM]),
        (vec![changed], &[ADA]),
        (vec![elsewhere], &[ADA]),
        (vec![], &[ADA]),
    ];
    for (log, members) in cases {
        let entry = read(&standing, &log, &json!([]), members);
        assert_eq!(entry["owner"], Value::Null, "{log:?}");
        assert_eq!(entry["parts"][0]["owner"], Value::Null, "{log:?}");
    }
}

/// Two intents of two members: each of two parts has its own owner and the
/// proposal none, and one part that names both has none, with each intent's
/// owner beside it. Of one member, the proposal has that owner.
#[test]
fn a_plan_of_several_intents() {
    let log = [
        answered(ADA, FIRST, "accept"),
        answered(SAM, SECOND, "accept"),
    ];
    let members = [ADA, SAM];
    let entry = read(&two_parts(), &log, &json!([]), &members);
    assert_eq!(entry["owner"], Value::Null);
    assert_eq!(entry["parts"][0]["owner"], ADA);
    assert_eq!(entry["parts"][1]["owner"], SAM);

    let both = one_part(&[FIRST, SECOND]);
    let entry = read(&both, &log, &json!([]), &members);
    assert_eq!(entry["owner"], Value::Null);
    let part = &entry["parts"][0];
    assert_eq!(part["owner"], Value::Null);
    assert_eq!(part["intents"][0]["owner"], ADA);
    assert_eq!(part["intents"][1]["owner"], SAM);

    // One whose member is not known can be anybody's.
    let entry = read(&both, &log, &json!([]), &[ADA]);
    assert_eq!(entry["parts"][0]["owner"], Value::Null);

    let adas = [
        answered(ADA, FIRST, "accept"),
        answered(ADA, SECOND, "accept"),
    ];
    for standing in [two_parts(), both] {
        let entry = read(&standing, &adas, &json!([]), &members);
        assert_eq!(entry["owner"], ADA);
    }
}

/// A member's part keeps its member beside an intent of no known owner.
#[test]
fn a_members_part_with_an_intent_of_nobody() {
    let mut standing = one_part(&[FIRST, SECOND]);
    standing["proposals"][0]["parts"][0]["parts"][0]["owner"] = json!(ADA);
    let log = [answered(ADA, FIRST, "accept")];
    let entry = read(&standing, &log, &json!([]), &[ADA]);
    assert_eq!(entry["parts"][0]["part"], ADA);
    assert_eq!(entry["owner"], ADA);
}

/// A part that names no intent takes those of its units' claims.
#[test]
fn a_part_that_names_no_intent() {
    let standing = one_part(&[]);
    let claim = &standing["proposals"][0]["units"][0]["claims"][0];
    let claims = json!([{"claim": claim, "intents": [format!("{FIRST}@4b6d8f0a2c1e")]}]);
    let log = [answered(ADA, FIRST, "accept")];
    let entry = read(&standing, &log, &claims, &[ADA]);
    assert_eq!(entry["owner"], ADA);
    let entry = read(&standing, &log, &json!([]), &[ADA]);
    assert_eq!(entry["owner"], Value::Null);
}

/// An intent that a member handed on is of the member whom they named, at any
/// version and whoever put it in progress, and of nobody where they named none.
#[test]
fn an_intent_that_a_member_handed_on() {
    let made = [own(SAM, FIRST), own(SAM, SECOND)];
    let members = [ADA, SAM];
    let mut standing = one_part(&[FIRST]);
    for (owner, whose) in [(json!(ADA), json!(ADA)), (Value::Null, Value::Null)] {
        standing["intent_owners"] = json!([{"intent": FIRST, "owner": owner}]);
        let entry = read(&standing, &made, &json!([]), &members);
        assert_eq!(entry["owner"], whose);
    }
    standing["intent_owners"] = json!([{"intent": SECOND, "owner": ADA}]);
    let entry = read(&standing, &made, &json!([]), &members);
    assert_eq!(entry["owner"], SAM);
}

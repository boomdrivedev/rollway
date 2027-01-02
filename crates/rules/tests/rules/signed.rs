//! The signed acts of the form `rollway-act/1`, held to the examples of the
//! published schemas, `tests/signed/published.json`: a proposal of
//! `acme/site`, its parts, a member's change and their yes. Each hash of the
//! examples is true, and the cloud's tests make each again; each signature
//! and each `head` is of its form alone.

use rollway_rules::signed::{
    act_hash, check, elaboration_hash, made, part_hash, proposal_hash, signed_bytes,
};
use rollway_rules::signed::{Log, Maker, ReadUpTo};
use rollway_rules::{judge, Act, How, Plan, Rule, Settled, Standing};
use serde_json::{json, Value};

/// The examples' acts, in the store's order.
fn published() -> Value {
    serde_json::from_str(include_str!("../signed/published.json")).unwrap()
}

/// `standing` with each event of `events` taken.
fn with(mut standing: Standing, events: &[Value]) -> Standing {
    for event in events {
        let name = event["name"].as_str().unwrap();
        let act = Act::from_event(name, event["args"].clone()).unwrap();
        judge(&mut standing, &act).unwrap_or_else(|refusal| panic!("{name}: {}", refusal.words));
    }
    standing
}

/// The standing before the member's yes, the last of the examples, and that
/// yes.
fn before_the_yes() -> (Standing, Value) {
    let published = published();
    let (yes, before) = published["steps"].as_array().unwrap().split_last().unwrap();
    (with(Standing::default(), before), yes["args"].clone())
}

/// What the log gives of the yes: the change before it is the member's.
fn log(yes: &Value) -> Log {
    Log {
        drive: yes["drive"].as_str().unwrap().to_owned(),
        before: 39,
        head: yes["read_up_to"]["head"].as_str().map(str::to_owned),
        signers_last_act: yes["signers_last_act"].as_str().map(str::to_owned),
    }
}

/// Each published hash is the one that the rules make, and the rules take
/// each act that names it.
#[test]
fn the_published_hashes() {
    let published = published();
    let steps = published["steps"].as_array().unwrap();
    let as_made = with(Standing::default(), &steps[..2]);
    let (changed, yes) = before_the_yes();
    let id = yes["proposal"].as_str().unwrap();
    let change = &steps[2]["args"];
    assert_eq!(json!(proposal_hash(&as_made, id)), change["proposal_hash"]);
    assert_eq!(json!(proposal_hash(&changed, id)), yes["proposal_hash"]);
    let part = part_hash(&changed, id, yes["owner"].as_str());
    assert_eq!(json!(part), yes["part_hash"]);
    assert_eq!(yes["signers_last_act"], act_hash(change));
    let after = with(Standing::default(), steps);
    assert_eq!(after.plan.units.len(), 4);

    let sent_back = &published["of_no_owner"];
    assert_eq!(sent_back["signers_last_act"], act_hash(&yes));
    let of_no_owner = json!([
        {"name": "v1.ProposalMade", "args": {
            "proposal": sent_back["proposal"],
            "repositories": ["acme/site"],
            "point": 38,
            "bolts": [],
            "units": [{
                "does": "add",
                "id": "216da57d6bd58fe45f68dd972215660b",
                "repository": "acme/site",
                "bolt": null,
                "name": "fix-the-footer",
                "kind": "chore",
                "words": "Give the footer the shop's new address.",
                "points": 1,
                "claims": [],
                "waits": [],
            }],
            "no_work": [], "milestones": {"new": [], "places": []},
        }},
        {"name": "v1.ProposalPartAnswered", "args": sent_back},
    ]);
    with(Standing::default(), of_no_owner.as_array().unwrap());
}

/// The maker gives the published yes from its own fields and what its member
/// had read, and the check takes it.
#[test]
fn the_published_yes_made_again() {
    let (standing, yes) = before_the_yes();
    let maker = Maker {
        drive: yes["drive"].as_str().unwrap().to_owned(),
        read_up_to: ReadUpTo {
            number: 39,
            head: yes["read_up_to"]["head"].as_str().unwrap().to_owned(),
        },
        signers_last_act: yes["signers_last_act"].as_str().map(str::to_owned),
    };
    let own: serde_json::Map<String, Value> = [
        "proposal", "owner", "answer", "changes", "units", "notes", "at",
    ]
    .into_iter()
    .map(|field| (field.to_owned(), yes[field].clone()))
    .collect();
    let mut again = made(&standing, "ProposalPartAnswered", own.into(), &maker).unwrap();
    assert_eq!(signed_bytes(&again), signed_bytes(&yes));
    again["signature"] = yes["signature"].clone();
    assert_eq!(again, yes);
    check(&standing, "v1.ProposalPartAnswered", &yes, &log(&yes)).unwrap();
}

/// Each elaboration of the cloud's table has the digest that the table gives,
/// as it waits and once it is answered, and with its intents in the other
/// order it has another.
#[test]
fn the_hash_of_an_elaboration() {
    let table: Value = serde_json::from_str(include_str!("../starts/cases.json")).unwrap();
    let examples = table["elaborations"].as_array().unwrap();
    assert!(!examples.is_empty());
    for example in examples {
        let hash = |state: &str, turned: bool| {
            let mut elaboration = example["read"].clone();
            elaboration["state"] = json!(state);
            if turned {
                elaboration["intents"].as_array_mut().unwrap().reverse();
            }
            let standing = json!({
                "plan": {"bolts": [], "units": [], "lines": {}}, "proposals": [],
                "elaborations": [elaboration],
            });
            let id = example["read"]["elaboration"].as_str().unwrap();
            json!(elaboration_hash(
                &serde_json::from_value(standing).unwrap(),
                id
            ))
        };
        assert_eq!(hash("waiting", false), example["digest"]);
        assert_eq!(hash("sent-back", false), example["digest"]);
        assert_ne!(hash("waiting", true), example["digest"]);
    }
}

/// Each field that the form adds, changed alone, is refused in words that
/// name what does not hold.
#[test]
fn an_act_whose_field_was_changed() {
    let (standing, yes) = before_the_yes();
    let another = "0".repeat(64);
    let refused = |field: &str, to: Value| {
        let mut act = yes.clone();
        *act.pointer_mut(field).unwrap() = to;
        assert_ne!(signed_bytes(&act), signed_bytes(&yes), "{field}");
        check(&standing, "v1.ProposalPartAnswered", &act, &log(&yes)).unwrap_err()
    };
    for (field, to, words) in [
        (
            "/format",
            json!("rollway-act/2"),
            "of the form rollway-act/1",
        ),
        ("/act", json!("ProposalAnswered"), "no ProposalPartAnswered"),
        ("/drive", json!("local"), "signed for the drive \"local\""),
        ("/proposal", json!("e".repeat(32)), "no proposal"),
        ("/proposal_hash", json!(another), "is not as the maker"),
        ("/part_hash", json!(another), "is not as the maker"),
        ("/changes", json!(0), "is not as the maker"),
        ("/read_up_to/number", json!(40), "not this store's"),
        ("/read_up_to/head", json!(another), "not this store's"),
        (
            "/signers_last_act",
            json!(another),
            "its signer's act before it",
        ),
        (
            "/signers_last_act",
            Value::Null,
            "its signer's act before it",
        ),
    ] {
        let why = refused(field, to);
        assert!(why.contains(words), "{field}: {why}");
    }
}

/// A yes to a proposal that changed after its member read it is refused,
/// whichever part the change touched, and so is a change of one.
#[test]
fn a_yes_after_a_change() {
    let (mut standing, yes) = before_the_yes();
    let change = |standing: &Standing, hash: Value| {
        let next = standing.proposals[0].last_change() + 1;
        let args = json!({
            "proposal": yes["proposal"],
            "proposal_hash": hash,
            "number": next,
            "change": {"act": "points", "unit": "554bbe2532433dc4b4c79ab0d4fa6780", "points": 5},
        });
        Act::from_event("v1.ProposalChanged", args).unwrap()
    };
    let refusal = judge(&mut standing.clone(), &change(&standing, json!("0"))).unwrap_err();
    assert_eq!(refusal.rule, Rule::ProposalChangedSince);
    let hash = json!(proposal_hash(&standing, yes["proposal"].as_str().unwrap()));
    let taken = change(&standing, hash);
    judge(&mut standing, &taken).unwrap();
    let held = standing.clone();
    let act = Act::from_event("v1.ProposalPartAnswered", yes).unwrap();
    let refusal = judge(&mut standing, &act).unwrap_err();
    assert_eq!(refusal.rule, Rule::ProposalChangedSince);
    assert!(refusal.words.contains("read it again"), "{}", refusal.words);
    assert_eq!(standing, held);
}

/// An act on a proposal that lacks a hash, or how far its maker had read, is
/// no act that the rules read.
#[test]
fn an_act_that_lacks_a_field_of_its_form() {
    let (standing, yes) = before_the_yes();
    for field in ["proposal_hash", "part_hash", "read_up_to"] {
        let mut act = yes.clone();
        act.as_object_mut().unwrap().remove(field);
        let why = check(&standing, "v1.ProposalPartAnswered", &act, &log(&yes)).unwrap_err();
        assert!(why.contains(&format!("missing field `{field}`")), "{why}");
    }
}

/// A yes for one bolt changes no hash: neither that of the proposal, nor that of
/// the part that the bolt was in, nor that of another part, so the yes of the
/// member who read the proposal before it still names what stands.
#[test]
fn a_yes_for_one_bolt_changes_no_hash() {
    let (mut standing, yes) = before_the_yes();
    let id = yes["proposal"].as_str().unwrap();
    let last = standing.proposals[0].last_change();
    let parts = standing.parts(id, last).unwrap();
    let hashes = |standing: &Standing| {
        let of_parts = parts
            .iter()
            .map(|part| part_hash(standing, id, part.owner.as_deref()));
        let all: Vec<Option<String>> = of_parts.chain([proposal_hash(standing, id)]).collect();
        all
    };
    let before = hashes(&standing);
    assert!(before.iter().all(Option::is_some));

    let all = standing.proposed(id, last).unwrap();
    let bolt = all.bolts[0].bolt.clone();
    let units = all
        .units
        .iter()
        .filter(|unit| unit.bolt.as_ref() == Some(&bolt));
    let units: Vec<String> = units.map(|unit| unit.id.clone()).collect();
    assert!(!units.is_empty());
    standing.proposals[0].settled.push(Settled {
        changes: last,
        how: How::Work,
        owners: vec![yes["owner"].as_str().map(str::to_owned)],
        bolts: vec![bolt],
        units: units.clone(),
        found: Plan::default(),
    });
    let left = standing.proposed(id, last).unwrap().units;
    assert!(!left.iter().any(|unit| units.contains(&unit.id)));
    assert_eq!(hashes(&standing), before);
}

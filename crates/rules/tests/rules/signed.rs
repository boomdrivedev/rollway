//! The signed acts of the form `rollway-act/1`, held to the examples of the
//! published schemas, `tests/signed/published.json`: a proposal of
//! `acme/site`, its parts, a member's change and their yes. Each hash of the
//! examples is true, and the cloud's tests make each again; each signature
//! and each `head` is of its form alone.

use rollway_rules::signed::{act_hash, check, made, part_hash, proposal_hash, signed_bytes};
use rollway_rules::signed::{Log, Maker, ReadUpTo};
use rollway_rules::{judge, Act, Rule, Standing};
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
        }},
        {"name": "v5.ProposalPartAnswered", "args": sent_back},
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
    check(&standing, "v5.ProposalPartAnswered", &yes, &log(&yes)).unwrap();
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
        check(&standing, "v5.ProposalPartAnswered", &act, &log(&yes)).unwrap_err()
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

/// An answer to a proposal that changed after its member read it is refused,
/// whichever part the change touched, and so is a change of one.
#[test]
fn an_answer_after_a_change() {
    let (mut standing, yes) = before_the_yes();
    let change = |standing: &Standing, hash: Value| {
        let next = standing.proposals[0].last_change() + 1;
        let args = json!({
            "proposal": yes["proposal"],
            "proposal_hash": hash,
            "number": next,
            "change": {"act": "points", "unit": "554bbe2532433dc4b4c79ab0d4fa6780", "points": 5},
        });
        Act::from_event("v5.ProposalChanged", args).unwrap()
    };
    let refusal = judge(&mut standing.clone(), &change(&standing, json!("0"))).unwrap_err();
    assert_eq!(refusal.rule, Rule::ProposalChangedSince);
    let hash = json!(proposal_hash(&standing, yes["proposal"].as_str().unwrap()));
    let taken = change(&standing, hash);
    judge(&mut standing, &taken).unwrap();
    let held = standing.clone();
    let act = Act::from_event("v5.ProposalPartAnswered", yes).unwrap();
    let refusal = judge(&mut standing, &act).unwrap_err();
    assert_eq!(refusal.rule, Rule::ProposalChangedSince);
    assert!(refusal.words.contains("read it again"), "{}", refusal.words);
    assert_eq!(standing, held);
}

/// The five older events, which name no hash, leave the plan that the events
/// that Rollway writes leave.
#[test]
fn an_old_stores_events() {
    let published = published();
    let steps = published["steps"].as_array().unwrap();
    let bolt = &steps[0]["args"]["bolts"][0]["bolt"];
    let owner = json!({
        "bolt": bolt, "repository": "acme/site", "owner": "mbr-ada", "from": "intent",
        "intent": "a-shop-exports-its-orders@6b0d2f4a8c1e",
    });
    let left = json!({"bolt": bolt, "repository": "acme/site", "member": "mbr-ada"});
    let story = |changed: &str, answered: &str, set: &str, removed: &str| {
        let mut change = steps[2]["args"].clone();
        let mut yes = steps[3]["args"].clone();
        if changed.starts_with("v1") {
            for args in [&mut change, &mut yes] {
                args.as_object_mut().unwrap().remove("proposal_hash");
                args.as_object_mut().unwrap().remove("part_hash");
            }
        }
        with(
            Standing::default(),
            &[
                steps[0].clone(),
                steps[1].clone(),
                json!({"name": set, "args": owner}),
                json!({"name": changed, "args": change}),
                json!({"name": answered, "args": yes}),
                json!({"name": removed, "args": left}),
            ],
        )
    };
    assert_eq!(
        story(
            "v1.ProposalChanged",
            "v5.PartAnswered",
            "v4.BoltOwned",
            "v5.BoltUnowned"
        ),
        story(
            "v5.ProposalChanged",
            "v5.ProposalPartAnswered",
            "v5.BoltOwnerSet",
            "v5.BoltOwnerRemoved"
        ),
    );
    let whole = |name: &str, hash: Option<String>| {
        let mut yes = steps[3]["args"].clone();
        let fields = yes.as_object_mut().unwrap();
        fields.remove("part_hash");
        fields.remove("proposal_hash");
        fields.insert("changes".to_owned(), json!(0));
        fields.extend(hash.map(|hash| ("proposal_hash".to_owned(), json!(hash))));
        let made = with(Standing::default(), &steps[..1]);
        with(made, &[json!({"name": name, "args": yes})])
    };
    let as_made = steps[2]["args"]["proposal_hash"].as_str().unwrap();
    assert_eq!(
        whole("v1.ProposalAnswered", None),
        whole("v5.ProposalAnswered", Some(as_made.to_owned()))
    );
}

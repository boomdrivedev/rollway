//! What a yes starts, held byte for byte to `tests/starts/cases.json`, the
//! cloud's one table of examples, which the page, the drive and its broker
//! are held to as well.

use rollway_rules::starts::{Accepted, Started};
use rollway_rules::starts_json;
use serde_json::{json, Value};

/// The table's examples.
fn examples() -> Vec<Value> {
    let table: Value = serde_json::from_str(include_str!("../starts/cases.json")).unwrap();
    table["starts"].as_array().unwrap().clone()
}

/// The example of two intents and a question, and its digest.
fn two() -> (Started, String) {
    let example = examples().remove(1);
    let started = serde_json::from_value(example["started"].clone()).unwrap();
    (started, example["digest"].as_str().unwrap().to_owned())
}

#[test]
fn each_example_gives_its_text_and_its_digest() {
    let examples = examples();
    assert_eq!(examples.len(), 4);
    for example in examples {
        let started: Started = serde_json::from_value(example["started"].clone()).unwrap();
        assert_eq!(
            json!(started.text()),
            example["text"],
            "{}",
            example["case"]
        );
        assert_eq!(
            json!(started.digest()),
            example["digest"],
            "{}",
            example["case"]
        );

        let mut more = example["started"].clone();
        more["launch"] = json!("lch-1");
        let more: Started = serde_json::from_value(more).unwrap();
        assert_eq!(more, started, "no other key is read");
    }
}

#[test]
fn another_order_of_the_intents_is_another_digest() {
    let (mut started, digest) = two();
    started.intents.reverse();
    assert_ne!(started.digest(), digest);
}

/// A note is in the digest, and an empty one is as none.
#[test]
fn a_note_is_what_the_member_wrote() {
    let (mut started, digest) = two();
    started.note = "Tell the baker first.".into();
    assert_ne!(started.digest(), digest);
    started.note.clear();
    assert_eq!(started.digest(), digest);
}

/// One yes to two new intents is two accepts, and the start waits for the
/// second until it stands with the digest of the whole.
#[test]
fn a_start_waits_for_each_intents_accept() {
    let (started, digest) = two();
    let [first, second] = &started.intents[..] else {
        panic!("the example covers two intents");
    };
    let accept = |intent: &str, starts: Option<&str>| Accepted {
        intent: intent.to_owned(),
        starts: starts.map(str::to_owned),
    };
    let one = accept(first, Some(&digest));
    assert_eq!(started.waits_for(&[]), [first, second]);
    assert_eq!(started.waits_for(std::slice::from_ref(&one)), [second]);

    let other = "0".repeat(64);
    for not_yet in [
        accept(second, None),
        accept(second, Some(&other)),
        accept("checkout-in-under-a-minute@000000000000", Some(&digest)),
    ] {
        assert_eq!(started.waits_for(&[one.clone(), not_yet]), [second]);
    }
    let both = [accept(second, Some(&digest)), one];
    assert_eq!(started.waits_for(&both), Vec::<&str>::new());
}

#[test]
fn a_text_that_does_not_say_what_starts() {
    let started = examples().remove(1)["started"].clone();
    for (field, value, names) in [
        ("questions", None, "`questions` and `answers`"),
        ("answers", None, "`questions` and `answers`"),
        ("subject", None, "missing field `subject`"),
        ("intents", Some(json!([])), "names no intent"),
    ] {
        let mut lacks = started.clone();
        lacks.as_object_mut().unwrap().remove(field);
        if let Some(value) = value {
            lacks[field] = value;
        }
        let words = starts_json(&lacks.to_string(), "[]").unwrap_err();
        assert!(words.contains(names), "{field}: {words}");
    }
}

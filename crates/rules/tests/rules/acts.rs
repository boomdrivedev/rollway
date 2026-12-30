//! What the tests of a proposal's offers share: ids, a unit that a proposal
//! adds, and the acts on the proposal, each made as its maker read it.

use rollway_rules::signed::{made, part_hash, proposal_hash, Maker, ReadUpTo};
use rollway_rules::{judge, Act, Refusal, Standing};
use serde_json::{json, Value};

pub const HERE: &str = "acme/atlas";
pub const AT: &str = "2026-12-12T10:00:00Z";
pub const SAYS: &str = "each-page-says-what-it-is@0a1b2c3d4e5f";
pub const LOADS: &str = "each-page-loads-in-a-second@5e6f7a8b9c0d";

pub fn id(n: u8) -> String {
    format!("{n:032x}")
}

/// The unit `n`, in no bolt, which a proposal adds and which makes `claim`
/// hold.
pub fn adds(n: u8, claim: &str) -> Value {
    json!({
        "does": "add", "id": id(n), "repository": HERE, "bolt": null, "name": format!("unit-{n}"),
        "kind": "change", "words": "Do it.", "points": 3, "claims": [claim], "waits": [],
    })
}

/// Why `claim` needs no work in `repository`.
pub fn reason(repository: &str, claim: &str, why: &str) -> Value {
    json!({
        "repository": repository, "claim": claim, "why": why,
        "looked_at": {"revision": "a".repeat(40), "paths": ["src/page.ts"]},
    })
}

/// The proposal `n` of `units`, with `no_work`.
pub fn proposed(n: u8, units: &[Value], no_work: &[Value]) -> Value {
    json!({
        "proposal": id(n), "repositories": [HERE], "place": null, "point": 0, "reasons": [],
        "bolts": [], "units": units, "no_work": no_work,
        "milestones": {"new": [], "places": []}, "at": AT,
    })
}

pub fn takes(standing: &mut Standing, name: &str, args: Value) {
    let act = Act::from_event(name, args).unwrap();
    judge(standing, &act).unwrap_or_else(|refusal| panic!("{name}: {}", refusal.words));
}

pub fn refuses(standing: &Standing, name: &str, args: Value) -> Refusal {
    let act = Act::from_event(name, args).unwrap();
    judge(&mut standing.clone(), &act).unwrap_err()
}

/// The act `act` with its own fields `own`, as a member who read all of
/// `standing` makes it.
pub fn act(standing: &Standing, act: &str, own: Value) -> Value {
    let maker = Maker {
        drive: "local".to_owned(),
        read_up_to: ReadUpTo {
            number: 99,
            head: "0".repeat(64),
        },
        signers_last_act: None,
    };
    let mut args = made(standing, act, own, &maker).unwrap();
    args["at"] = json!(AT);
    args
}

/// The next change `change` of the proposal `n`.
pub fn changed(standing: &Standing, n: u8, change: Value) -> Value {
    let number = standing.proposal(&id(n)).unwrap().last_change() + 1;
    let own = json!({"proposal": id(n), "number": number, "change": change, "place": null});
    act(standing, "ProposalChanged", own)
}

/// The answer `answer` to the whole proposal `n`.
pub fn answered(standing: &Standing, n: u8, answer: &str) -> Value {
    let changes = standing.proposal(&id(n)).unwrap().last_change();
    let units = match answer {
        "approved" => standing.yes_units(&id(n), changes).unwrap(),
        _ => Vec::new(),
    };
    let own = json!({
        "proposal": id(n), "answer": answer, "changes": changes, "units": units, "notes": "",
    });
    act(standing, "ProposalAnswered", own)
}

/// The answer `answer` to the part of `owner` of the proposal `n`.
pub fn part_answered(standing: &Standing, n: u8, owner: Option<&str>, answer: &str) -> Value {
    let changes = standing.proposal(&id(n)).unwrap().last_change();
    let units = match answer {
        "approved" => standing.part_yes_units(&id(n), owner, changes).unwrap(),
        _ => Vec::new(),
    };
    let own = json!({
        "proposal": id(n), "owner": owner, "answer": answer, "changes": changes, "units": units,
        "notes": "",
    });
    act(standing, "ProposalPartAnswered", own)
}

/// The parts of the proposal `n` at its last change, each an owner with their
/// units.
pub fn parts_set(standing: &Standing, n: u8, parts: &[(&str, &[u8])]) -> Value {
    let change = standing.proposal(&id(n)).unwrap().last_change();
    let parts: Vec<Value> = parts
        .iter()
        .map(|(owner, units)| {
            let units: Vec<String> = units.iter().map(|unit| id(*unit)).collect();
            json!({"owner": owner, "intents": [], "bolts": [], "units": units})
        })
        .collect();
    json!({"proposal": id(n), "change": change, "parts": parts, "at": AT})
}

/// The hash of the proposal `n`, and that of the part of each of `owners`.
pub fn hashes(standing: &Standing, n: u8, owners: &[&str]) -> Vec<String> {
    let whole = proposal_hash(standing, &id(n));
    let parts = owners
        .iter()
        .map(|owner| part_hash(standing, &id(n), Some(owner)));
    [whole].into_iter().chain(parts).flatten().collect()
}

/// A target in words under the id of `n`, which `by` ends.
pub fn in_words(n: u8, by: &str) -> Value {
    json!({"type": "words", "id": id(n), "words": "The address is confirmed.", "by": by})
}

/// A target under the id of `n`, that the work of `claim` is on `channel`.
pub fn on_channel(n: u8, claim: &str, channel: &str) -> Value {
    json!({
        "type": "channel", "id": id(n), "claim": claim, "repository": HERE, "component": "site",
        "channel": channel,
    })
}

/// The change that makes the milestone `n` of `targets`, after `after`.
pub fn makes(n: u8, targets: &[Value], after: Option<u8>) -> Value {
    json!({
        "act": "make", "after": after.map(id),
        "milestone": {
            "milestone": id(n), "name": format!("milestone-{n}"), "says": "Each page is read.",
            "targets": targets,
        },
    })
}

/// A member's `changes` of the drive's milestones.
pub fn milestones(standing: &Standing, changes: &[Value]) -> Value {
    act(standing, "MilestonesChanged", json!({"changes": changes}))
}

/// The place that a proposal offers `claim` on `channel` in the milestone
/// `milestone`, as the target `target`.
pub fn place(claim: &str, channel: &str, milestone: u8, target: u8) -> Value {
    json!({
        "type": "channel", "claim": claim, "milestone": id(milestone), "target": id(target),
        "repository": HERE, "component": "site", "channel": channel,
    })
}

/// What a proposal offers: the new milestones `new`, and `places`.
pub fn offers(new: &[u8], places: &[Value]) -> Value {
    let new: Vec<Value> = new
        .iter()
        .map(|n| json!({"milestone": id(*n), "name": format!("milestone-{n}"), "says": "It is new."}))
        .collect();
    json!({"new": new, "places": places})
}

/// `made`, a proposal, with `milestones`.
pub fn offering(mut made: Value, milestones: Value) -> Value {
    made["milestones"] = milestones;
    made
}

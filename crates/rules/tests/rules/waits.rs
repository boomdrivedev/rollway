//! What a unit may wait for: a unit of its own bolt to merge, one in no bolt
//! where it is in none itself, of the same repository, one whose work has landed, or where the
//! work of a unit of another bolt runs
//! (a-unit-can-wait-for-where-another-units-work-runs). Each test is
//! over `base`, a unit that merged into the open bolt `the-first`, beside
//! `the-next`, an open bolt of the same repository with the unit `other`.

use rollway_rules::signed::proposal_hash;
use rollway_rules::{judge, turns, Act, Refusal, Rule, Standing, UnitState};
use serde_json::{json, Value};

const HERE: &str = "acme/atlas";
const ELSEWHERE: &str = "acme/globe";
const AT: &str = "2026-12-12T10:00:00Z";
const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";

const FIRST: u8 = 0xb1;
const NEXT: u8 = 0xb2;
const BASE: u8 = 0xc1;
const OTHER: u8 = 0xc2;
const WAITS: u8 = 0xc3;
const ALONE: u8 = 0xc4;

fn id(n: u8) -> String {
    format!("{n:032x}")
}

/// A wait for the unit `n` to merge.
fn merged(n: u8) -> Value {
    json!({"type": "merged", "unit": id(n)})
}

fn bolt(n: u8, name: &str) -> Value {
    json!({
        "bolt": id(n), "repository": HERE, "name": name, "goal": "A goal.",
        "state": "open",
    })
}

fn unit(n: u8, bolt: Option<u8>, name: &str, waits: &[u8]) -> Value {
    json!({
        "id": id(n), "repository": HERE, "bolt": bolt.map(id), "name": name,
        "kind": "change", "words": format!("Do {name}."), "points": 3, "claims": [],
        "waits": waits.iter().map(|wait| merged(*wait)).collect::<Vec<_>>(),
    })
}

fn in_state(mut unit: Value, state: &str) -> Value {
    unit["state"] = json!(state);
    unit
}

/// A unit of the repository in no bolt, in `state`.
fn alone(state: &str) -> Value {
    in_state(unit(ALONE, None, "chore", &[]), state)
}

/// The plan, with `more` beside its two units.
fn planned(more: &[Value]) -> Standing {
    let mut units = vec![
        in_state(unit(BASE, Some(FIRST), "base", &[]), "merged"),
        in_state(unit(OTHER, Some(NEXT), "other", &[]), "queued"),
    ];
    units.extend_from_slice(more);
    let standing = json!({
        "plan": {
            "bolts": [bolt(FIRST, "the-first"), bolt(NEXT, "the-next")],
            "units": units,
            "lines": {HERE: [id(FIRST), id(NEXT)]},
        },
        "proposals": [],
    });
    serde_json::from_value(standing).unwrap()
}

fn takes(standing: &mut Standing, name: &str, args: Value) {
    let act = Act::from_event(name, args).unwrap();
    judge(standing, &act).unwrap_or_else(|refusal| panic!("{name}: {}", refusal.words));
}

fn refuses(standing: &Standing, name: &str, args: Value) -> Refusal {
    let act = Act::from_event(name, args).unwrap();
    judge(&mut standing.clone(), &act).unwrap_err()
}

fn added(standing: &Standing, unit: Value) -> Value {
    let hash = standing.bolt_hash(unit["bolt"].as_str().unwrap());
    json!({"bolt_hash": hash, "unit": unit, "signature": "", "at": AT})
}

fn proposed(mut unit: Value) -> Value {
    unit["does"] = json!("add");
    json!({
        "proposal": id(0xa1), "repositories": [unit["repository"]], "place": PLACE, "point": 7,
        "reasons": [], "no_work": [], "milestones": {"new": [], "places": []}, "bolts": [], "units": [unit], "at": AT,
    })
}

fn closes(standing: &mut Standing, n: u8) {
    let args = json!({
        "bolt": id(n), "branch": "bolt/the-bolt", "revision": "a".repeat(40), "at": AT,
    });
    takes(standing, "v1.BoltClosed", args);
}

fn start(n: u8) -> Value {
    json!({"unit": id(n)})
}

/// The words that refuse a wait of `waits` on `base` while its bolt is open.
fn ways_on() -> String {
    format!(
        "unit {waits} (waits) waits for unit {} (base) of bolt {} (the-first), which has not landed: put unit {waits} (waits) into that bolt, or plan it once that bolt has landed",
        id(BASE),
        id(FIRST),
        waits = id(WAITS),
    )
}

/// A unit added, and one that a proposal adds, that waits for a merge into
/// another open bolt is refused with the unit, its bolt and the ways on.
/// Each of the ways is then taken.
#[test]
fn a_wait_on_a_merge_into_another_open_bolt() {
    let mut standing = planned(&[]);
    let waits = unit(WAITS, Some(NEXT), "waits", &[BASE]);
    for (name, args) in [
        ("v1.UnitAdded", added(&standing, waits.clone())),
        ("v1.ProposalMade", proposed(waits.clone())),
    ] {
        let refusal = refuses(&standing, name, args);
        assert_eq!(refusal.rule, Rule::WaitAcrossBolts, "{name}");
        assert_eq!(refusal.words, ways_on(), "{name}");
    }
    let in_first = unit(WAITS, Some(FIRST), "waits", &[BASE]);
    let in_first = added(&standing, in_first);
    takes(&mut standing.clone(), "v1.UnitAdded", in_first);
    closes(&mut standing, FIRST);
    let proposal = proposed(waits.clone());
    takes(&mut standing.clone(), "v1.ProposalMade", proposal);
    let waits = added(&standing, waits);
    takes(&mut standing, "v1.UnitAdded", waits);
    takes(&mut standing, "v1.UnitStarted", start(WAITS));
}

/// A unit of another repository cannot go into the bolt, so the refusal gives
/// the one way on.
#[test]
fn a_wait_on_an_open_bolt_of_another_repository() {
    let mut waits = unit(WAITS, None, "waits", &[BASE]);
    waits["repository"] = json!(ELSEWHERE);
    let refusal = refuses(&planned(&[]), "v1.ProposalMade", proposed(waits));
    assert_eq!(refusal.rule, Rule::WaitAcrossBolts);
    let way = format!("which has not landed: plan unit {} (waits) once", id(WAITS));
    assert!(refusal.words.contains(&way), "{}", refusal.words);
    assert!(!refusal.words.contains("put"), "{}", refusal.words);
}

/// A change to a waiting proposal that leaves such a wait is refused, one of
/// a unit's waits and one that moves the unit away from the merged one. No
/// offer comes, since a merged unit moves no more.
#[test]
fn a_change_that_leaves_a_wait_on_an_open_bolt() {
    let waits = |bolt, on: &[u8]| in_state(unit(WAITS, Some(bolt), "waits", on), "queued");
    let to_wait = json!({"act": "waits", "unit": id(WAITS), "waits": [merged(BASE)]});
    let to_move = json!({"act": "move", "unit": id(WAITS), "bolt": id(NEXT)});
    for (held, change) in [
        (waits(NEXT, &[]), to_wait),
        (waits(FIRST, &[BASE]), to_move),
    ] {
        let mut standing = planned(&[held]);
        let of_nothing = json!({
            "proposal": id(0xa1), "repositories": [HERE], "place": PLACE, "point": 7,
            "reasons": [], "no_work": [], "milestones": {"new": [], "places": []}, "bolts": [], "units": [], "at": AT,
        });
        takes(&mut standing, "v1.ProposalMade", of_nothing);
        let args = json!({
            "proposal": id(0xa1), "proposal_hash": proposal_hash(&standing, &id(0xa1)),
            "number": 1, "change": change, "place": null,
            "signature": "", "at": AT,
        });
        let refusal = refuses(&standing, "v1.ProposalChanged", args.clone());
        assert_eq!(refusal.rule, Rule::WaitAcrossBolts);
        assert_eq!(refusal.words, ways_on());
        assert_eq!(refusal.offer, []);
        closes(&mut standing, FIRST);
        takes(&mut standing, "v1.ProposalChanged", args);
    }
}

/// A unit in no bolt has landed once it merged, so a unit of a bolt and one of
/// another repository wait for it only then.
#[test]
fn a_wait_on_a_unit_in_no_bolt() {
    let in_bolt = unit(WAITS, Some(NEXT), "waits", &[ALONE]);
    let mut elsewhere = unit(WAITS, None, "waits", &[ALONE]);
    elsewhere["repository"] = json!(ELSEWHERE);
    for (waits, ways) in [
        (
            in_bolt,
            "which has not merged: put both into one bolt, or plan",
        ),
        (elsewhere, "which has not merged: plan"),
    ] {
        let waits = proposed(waits);
        let merged = &mut planned(&[alone("merged")]);
        takes(merged, "v1.ProposalMade", waits.clone());
        for state in ["queued", "started"] {
            let refusal = refuses(&planned(&[alone(state)]), "v1.ProposalMade", waits.clone());
            assert_eq!(refusal.rule, Rule::WaitAcrossBolts, "{state}");
            assert!(refusal.words.contains(ways), "{}", refusal.words);
        }
    }
}

/// A unit in no bolt waits for another of its repository that is queued or runs, and
/// its turn comes as that one merges, which is a landing. It waits for a unit
/// of a bolt only once that bolt has landed.
#[test]
fn a_unit_in_no_bolt_that_waits() {
    let waits = |on: u8| proposed(unit(WAITS, None, "waits", &[on]));
    for state in ["queued", "started"] {
        let standing = &mut planned(&[alone(state)]);
        takes(standing, "v1.ProposalMade", waits(ALONE));
    }

    let held = in_state(unit(WAITS, None, "waits", &[ALONE]), "queued");
    let mut standing = planned(&[alone("started"), held]);
    let refusal = refuses(&standing, "v1.UnitStarted", start(WAITS));
    assert_eq!(refusal.rule, Rule::WaitNotMerged);
    let merged = json!({
        "unit": id(ALONE), "branch": "main", "revision": "a".repeat(40), "at": AT,
    });
    takes(&mut standing, "v1.UnitMerged", merged);
    takes(&mut standing, "v1.UnitStarted", start(WAITS));

    let mut standing = planned(&[]);
    let refusal = refuses(&standing, "v1.ProposalMade", waits(BASE));
    assert_eq!(refusal.rule, Rule::WaitAcrossBolts);
    assert_eq!(refusal.words, ways_on());
    closes(&mut standing, FIRST);
    takes(&mut standing, "v1.ProposalMade", waits(BASE));
}

/// A standing that holds such a wait gives its unit no turn
/// until the bolt has landed, and none where the bolt was dropped.
#[test]
fn a_turn_comes_once_the_other_bolt_has_landed() {
    let waits = in_state(unit(WAITS, Some(NEXT), "waits", &[BASE]), "queued");
    let mut standing = planned(&[waits]);
    let turn = |standing: &Standing| -> Vec<String> {
        turns(standing).iter().map(|unit| unit.id.clone()).collect()
    };
    let refusal = refuses(&standing, "v1.UnitStarted", start(WAITS));
    assert_eq!(refusal.rule, Rule::WaitNotMerged);
    let why = "which merged into bolt";
    assert!(refusal.words.contains(why), "{}", refusal.words);
    assert_eq!(turn(&standing), [id(OTHER)]);

    let mut dropped = standing.clone();
    let first = dropped.plan.bolt_mut(&id(FIRST)).unwrap();
    first.state = rollway_rules::BoltState::Dropped;
    dropped.plan.dequeue(HERE, &id(FIRST));
    assert_eq!(turn(&dropped), [id(OTHER)]);

    closes(&mut standing, FIRST);
    assert_eq!(turn(&standing), [id(OTHER), id(WAITS)]);
}

/// A unit that has started goes on whatever it waited for: it merges, and its
/// bolt closes.
#[test]
fn a_started_unit_goes_on() {
    let waits = in_state(unit(WAITS, Some(NEXT), "waits", &[BASE]), "started");
    let mut standing = planned(&[waits]);
    let merged = json!({
        "unit": id(WAITS), "branch": "bolt/the-next", "revision": "a".repeat(40), "at": AT,
    });
    takes(&mut standing, "v1.UnitMerged", merged);
    let unit = standing.plan.unit(&id(WAITS)).unwrap();
    assert_eq!(unit.state, UnitState::Merged);
    closes(&mut standing, NEXT);
}

/// Waits in one order and the same in another are one unit, by its hash, and
/// each shape and each place is another.
#[test]
fn the_hash_of_waits_holds_them_whole_in_one_order() {
    let runs = |channel: &str| {
        json!({
            "type": "channel", "unit": id(BASE), "repository": HERE,
            "component": "atlas", "channel": channel,
        })
    };
    let hash = |waits: Value| {
        let mut held = in_state(unit(WAITS, Some(NEXT), "waits", &[]), "queued");
        held["waits"] = waits;
        planned(&[held]).unit_hash(&id(WAITS)).unwrap()
    };
    let one = hash(json!([runs("stable"), merged(BASE)]));
    assert_eq!(hash(json!([merged(BASE), runs("stable")])), one);
    assert_ne!(hash(json!([merged(BASE), runs("beta")])), one);
    assert_ne!(hash(json!([merged(BASE)])), one);
}

/// A move of a unit into the bolt of the one whose work it waits for to run
/// would leave a wait that no landing ends. A move of the other is taken, as
/// a member can still move the first, and the yes to it alone is refused.
#[test]
fn a_move_beside_a_unit_whose_work_must_run() {
    let mut held = in_state(unit(WAITS, Some(FIRST), "waits", &[]), "queued");
    held["waits"] = json!([{
        "type": "installation", "unit": id(OTHER), "repository": HERE,
        "component": "atlas", "installation": "production", "soak_seconds": 3600,
    }]);
    let mut standing = planned(&[held]);
    let of_nothing = json!({
        "proposal": id(0xa1), "repositories": [HERE], "place": PLACE, "point": 7,
        "reasons": [], "no_work": [], "milestones": {"new": [], "places": []}, "bolts": [], "units": [], "at": AT,
    });
    takes(&mut standing, "v1.ProposalMade", of_nothing);
    let moves = |moved: u8, to: u8| {
        json!({
            "proposal": id(0xa1), "proposal_hash": proposal_hash(&standing, &id(0xa1)),
            "number": 1, "change": {"act": "move", "unit": id(moved), "bolt": id(to)},
            "place": null, "signature": "", "at": AT,
        })
    };
    let refusal = refuses(&standing, "v1.ProposalChanged", moves(WAITS, NEXT));
    assert_eq!(refusal.rule, Rule::WaitWithinBolt, "{}", refusal.words);
    let other = moves(OTHER, FIRST);
    takes(&mut standing, "v1.ProposalChanged", other);
    let yes = json!({
        "proposal": id(0xa1), "proposal_hash": proposal_hash(&standing, &id(0xa1)),
        "answer": "approved", "changes": 1, "units": [{"unit": id(OTHER), "claims": []}],
        "notes": "", "signature": "", "at": AT,
    });
    let refusal = refuses(&standing, "v1.ProposalAnswered", yes);
    assert_eq!(refusal.rule, Rule::WaitWithinBolt, "{}", refusal.words);
}

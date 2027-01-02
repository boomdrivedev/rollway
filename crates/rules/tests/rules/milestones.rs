//! The drive's milestones: the acts that change them, end a target in words
//! and reach one, and what a proposal offers them
//! (a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once;
//! a-target-in-words-ends-by-the-word-of-the-member-it-names;
//! a-proposal-offers-each-claim-it-plans-a-place-in-a-milestone).

use std::collections::BTreeSet;

use rollway_rules::signed::{milestones_hash, part_hash, proposal_hash};
use rollway_rules::{judge, Act, MilestoneState, Rule, Standing};
use serde_json::{json, Value};

use crate::acts::{
    act, adds, answered, changed, hashes, id, in_words, makes, milestones, offering, offers,
    on_channel, part_answered, parts_set, place, proposed, refuses, takes, AT, LOADS, SAYS,
};

const PLAN: u8 = 0xa1;
const FIRST: u8 = 0xd1;
const NEXT: u8 = 0xd2;
const NEW: u8 = 0xd3;
const WORD: u8 = 0xe1;
const SPOT: u8 = 0xe2;
const MORE: u8 = 0xe3;
const ADA: &str = "mbr-ada";
const SAM: &str = "mbr-sam";

/// The drive with the milestone `FIRST`, whose targets are one in words and
/// one of `SAYS` on `stable`, and after it `NEXT`, of `LOADS` on `stable`.
fn drive() -> Standing {
    let mut standing = Standing::default();
    change(
        &mut standing,
        &[
            makes(
                FIRST,
                &[in_words(WORD, ADA), on_channel(SPOT, SAYS, "stable")],
                None,
            ),
            makes(NEXT, &[on_channel(SPOT, LOADS, "stable")], Some(FIRST)),
        ],
    );
    standing
}

fn change(standing: &mut Standing, changes: &[Value]) {
    let changes = milestones(standing, changes);
    takes(standing, "v1.MilestonesChanged", changes);
}

/// The rule that refuses `changes`.
fn refused(standing: &Standing, changes: &[Value]) -> Rule {
    let changes = milestones(standing, changes);
    refuses(standing, "v1.MilestonesChanged", changes).rule
}

fn on(what: &str, milestone: u8, more: Value) -> Value {
    let mut change = json!({"act": what, "milestone": id(milestone)});
    let fields = more.as_object().unwrap().clone();
    change.as_object_mut().unwrap().extend(fields);
    change
}

fn ended(standing: &Standing, milestone: u8, target: u8) -> Value {
    let own = json!({"milestone": id(milestone), "target": id(target), "words": ""});
    act(standing, "MilestoneTargetEnded", own)
}

fn reached(milestone: u8, targets: &[Value]) -> Value {
    json!({"milestone": id(milestone), "targets": targets, "at": AT})
}

fn reach_next(standing: &mut Standing) {
    let reached = reached(NEXT, &[on_channel(SPOT, LOADS, "stable")]);
    takes(standing, "v1.MilestoneReached", reached);
}

/// The ids of the milestones that are not dropped, in the drive's order.
fn order(standing: &Standing) -> Vec<String> {
    let held = standing.milestones.iter().filter(|held| !held.is_dropped());
    held.map(|held| held.milestone.clone()).collect()
}

fn targets(standing: &Standing, milestone: u8) -> Vec<String> {
    let held = standing.milestone(&id(milestone)).unwrap();
    let ids = held.targets.iter();
    ids.map(|target| target.id().to_owned()).collect()
}

/// The standing in which the proposal of `units` that offers `milestones`
/// waits on [`drive`].
fn offered(units: &[Value], milestones: Value) -> Standing {
    let mut standing = drive();
    let made = offering(proposed(PLAN, units, &[]), milestones);
    takes(&mut standing, "v1.ProposalMade", made);
    standing
}

/// Each case of `tests/milestones/` is `{ "standing", "met" }`, and its
/// snapshot under `snapshots/`, `milestones`, holds the text that the JSON form
/// gives, or `error: ` and the words
/// (wrong-input-is-one-table-of-cases-for-each-input). The WebAssembly module's
/// `milestones` is held to the same snapshots in bun
/// (tests/wasm/cases.test.mjs).
#[test]
fn each_case_reads_as_its_snapshot() {
    insta::glob!("../milestones", "*.json", |path| {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let (standing, met) = (case["standing"].to_string(), case["met"].to_string());
        let given = rollway_rules::milestones_json(&standing, &met);
        let given = given.unwrap_or_else(|words| format!("error: {words}"));
        insta::assert_snapshot!("milestones", given);
    });
}

/// The examples of the published schemas, each hash of which is the one that
/// the rules make, and each act of which the rules take.
#[test]
fn the_published_milestones() {
    let published = include_str!("../signed/milestones.json");
    let published: Value = serde_json::from_str(published).unwrap();
    let take = |standing: &mut Standing, event: &Value| {
        let name = event["name"].as_str().unwrap();
        takes(standing, name, event["args"].clone());
    };
    let mut standing = Standing::default();
    for event in published["milestones"].as_array().unwrap() {
        if let Some(named) = event["args"].get("milestones_hash") {
            assert_eq!(json!(milestones_hash(&standing)), *named);
        }
        take(&mut standing, event);
    }
    let states: Vec<MilestoneState> = standing.milestones.iter().map(|held| held.state).collect();
    assert!(states.contains(&MilestoneState::Reached) && states.contains(&MilestoneState::Dropped));

    let mut standing = drive();
    for event in published["proposal"].as_array().unwrap() {
        if let Some(named) = event["args"].get("proposal_hash") {
            let proposal = event["args"]["proposal"].as_str().unwrap();
            assert_eq!(json!(proposal_hash(&standing, proposal)), *named);
        }
        take(&mut standing, event);
    }

    let mut withdrawn = Standing::default();
    for event in published["withdrawal"].as_array().unwrap() {
        if let Some(named) = event["args"].get("proposal_hash") {
            let proposal = event["args"]["proposal"].as_str().unwrap();
            assert_eq!(json!(proposal_hash(&withdrawn, proposal)), *named);
        }
        take(&mut withdrawn, event);
    }

    for event in published["part"].as_array().unwrap() {
        if let Some(named) = event["args"].get("part_hash") {
            let proposal = event["args"]["proposal"].as_str().unwrap();
            let owner = event["args"]["owner"].as_str();
            assert_eq!(json!(part_hash(&standing, proposal, owner)), *named);
        }
        take(&mut standing, event);
    }
}

/// The changes of one act apply in their order, a dropped milestone leaves the
/// order, and its id is taken for good.
#[test]
fn the_changes_of_the_milestones() {
    let mut standing = drive();
    change(
        &mut standing,
        &[
            makes(NEW, &[in_words(WORD, SAM)], None),
            on("move", FIRST, json!({"after": id(NEXT)})),
            on(
                "describe",
                FIRST,
                json!({"name": "read", "says": "It is read."}),
            ),
            on("remove-target", FIRST, json!({"target": id(SPOT)})),
            on(
                "add-target",
                FIRST,
                json!({"target": on_channel(MORE, SAYS, "beta")}),
            ),
        ],
    );
    assert_eq!(order(&standing), [id(NEW), id(NEXT), id(FIRST)]);
    let first = standing.milestone(&id(FIRST)).unwrap();
    assert_eq!(
        (first.name.as_str(), first.says.as_str()),
        ("read", "It is read.")
    );
    assert_eq!(targets(&standing, FIRST), [id(WORD), id(MORE)]);

    change(&mut standing, &[on("drop", NEXT, json!({}))]);
    assert_eq!(order(&standing), [id(NEW), id(FIRST)]);
    let again = [makes(NEXT, &[in_words(WORD, SAM)], None)];
    assert_eq!(refused(&standing, &again), Rule::MilestoneExists);
}

/// A change that cannot stand is refused, and with it each change of its act.
#[test]
fn the_changes_that_are_refused() {
    let mut standing = drive();
    let none = json!({});
    for (change, rule) in [
        (makes(NEW, &[], None), Rule::MilestoneWithNoTarget),
        (
            makes(NEW, &[in_words(WORD, ADA), in_words(WORD, SAM)], None),
            Rule::TargetExists,
        ),
        (
            makes(NEW, &[in_words(WORD, ADA)], Some(MORE)),
            Rule::MilestoneUnknown,
        ),
        (on("drop", NEW, none.clone()), Rule::MilestoneUnknown),
        (
            on("move", FIRST, json!({"after": id(FIRST)})),
            Rule::LineAfterItself,
        ),
        (
            on("add-target", FIRST, json!({"target": in_words(SPOT, ADA)})),
            Rule::TargetExists,
        ),
        (
            on("remove-target", FIRST, json!({"target": id(MORE)})),
            Rule::TargetUnknown,
        ),
        (
            on("remove-target", NEXT, json!({"target": id(SPOT)})),
            Rule::MilestoneWithNoTarget,
        ),
    ] {
        assert_eq!(refused(&standing, &[change]), rule);
    }
    let late = milestones(&standing, &[on("drop", NEXT, none.clone())]);
    change(&mut standing, &[on("move", NEXT, json!({"after": null}))]);
    let refusal = refuses(&standing, "v1.MilestonesChanged", late);
    assert_eq!(refusal.rule, Rule::MilestonesChangedSince);

    reach_next(&mut standing);
    for change in [
        on("add-target", NEXT, json!({"target": in_words(MORE, ADA)})),
        on("remove-target", NEXT, json!({"target": id(SPOT)})),
    ] {
        assert_eq!(refused(&standing, &[change]), Rule::MilestoneReached);
    }
    change(&mut standing, &[on("drop", NEXT, none)]);
}

/// Only a target in words ends by a word, and it ends once. That changes no
/// hash, and leaves the milestone with one target less to meet.
#[test]
fn a_target_in_words_ends_once() {
    let mut standing = drive();
    let hash = milestones_hash(&standing);
    let met = BTreeSet::from([id(SPOT)]);
    let left = |standing: &Standing| standing.milestone_standings(&met)[0].left;
    assert_eq!(left(&standing), 1);
    for (target, rule) in [(SPOT, Rule::TargetUnknown), (MORE, Rule::TargetUnknown)] {
        let ended = ended(&standing, FIRST, target);
        assert_eq!(
            refuses(&standing, "v1.MilestoneTargetEnded", ended).rule,
            rule
        );
    }
    let word = ended(&standing, FIRST, WORD);
    takes(&mut standing, "v1.MilestoneTargetEnded", word.clone());
    assert_eq!(milestones_hash(&standing), hash);
    assert_eq!(left(&standing), 0);
    let refusal = refuses(&standing, "v1.MilestoneTargetEnded", word);
    assert_eq!(refusal.rule, Rule::TargetEnded);
}

/// A milestone is reached once, by exactly its own targets, a claim at any
/// version, and after each word that it waits for.
#[test]
fn a_milestone_is_reached_once() {
    let mut standing = drive();
    let newer = SAYS.replace("0a1b2c3d4e5f", "1a2b3c4d5e6f");
    let own = [in_words(WORD, ADA), on_channel(SPOT, &newer, "stable")];
    let refusal = refuses(&standing, "v1.MilestoneReached", reached(FIRST, &own));
    assert_eq!(refusal.rule, Rule::TargetNotMet);
    let word = ended(&standing, FIRST, WORD);
    takes(&mut standing, "v1.MilestoneTargetEnded", word);
    for other in [
        vec![own[0].clone()],
        vec![own[0].clone(), on_channel(MORE, SAYS, "stable")],
        vec![own[0].clone(), on_channel(SPOT, SAYS, "beta")],
        vec![own[0].clone(), on_channel(SPOT, LOADS, "stable")],
        vec![in_words(WORD, SAM), own[1].clone()],
    ] {
        let refusal = refuses(&standing, "v1.MilestoneReached", reached(FIRST, &other));
        assert_eq!(refusal.rule, Rule::TargetsDiffer);
    }
    takes(&mut standing, "v1.MilestoneReached", reached(FIRST, &own));
    let refusal = refuses(&standing, "v1.MilestoneReached", reached(FIRST, &own));
    assert_eq!(refusal.rule, Rule::MilestoneReached);
    assert_eq!(standing.milestone_standings(&BTreeSet::new())[0].left, 0);
}

/// The offers that a proposal cannot make, nor a change of it.
#[test]
fn the_offers_that_are_refused() {
    let at_first = place(SAYS, "beta", FIRST, MORE);
    for (offer, rule) in [
        (
            offers(&[], &[place(LOADS, "beta", FIRST, MORE)]),
            Rule::PlaceWithNoWork,
        ),
        (
            offers(&[], &[place(SAYS, "beta", NEW, MORE)]),
            Rule::MilestoneUnknown,
        ),
        (
            offers(&[], &[place(SAYS, "beta", FIRST, WORD)]),
            Rule::TargetExists,
        ),
        (
            offers(&[], &[at_first.clone(), place(SAYS, "main", FIRST, MORE)]),
            Rule::TargetExists,
        ),
        (offers(&[NEW], &[]), Rule::MilestoneWithNoTarget),
        (
            offers(&[FIRST], std::slice::from_ref(&at_first)),
            Rule::MilestoneExists,
        ),
        (
            offers(&[NEW, NEW], &[place(SAYS, "beta", NEW, MORE)]),
            Rule::NamedTwice,
        ),
    ] {
        let made = offering(proposed(PLAN, &[adds(1, SAYS)], &[]), offer.clone());
        let refusal = refuses(&drive(), "v1.ProposalMade", made);
        assert_eq!(refusal.rule, rule, "{}", refusal.words);
        let standing = offered(&[adds(1, SAYS)], offers(&[], &[]));
        let change = changed(
            &standing,
            PLAN,
            json!({"act": "milestones", "milestones": offer}),
        );
        let refusal = refuses(&standing, "v1.ProposalChanged", change);
        assert_eq!(refusal.rule, rule, "{}", refusal.words);
    }
    let made = proposed(PLAN, &[adds(1, SAYS)], &[]);
    let made = offering(made, offers(&[], std::slice::from_ref(&at_first)));
    let refusal = refuses(&Standing::default(), "v1.ProposalMade", made.clone());
    assert_eq!(refusal.rule, Rule::NoMilestoneOpen);
    let mut standing = drive();
    reach_next(&mut standing);
    let late = offering(made, offers(&[], &[place(SAYS, "beta", NEXT, MORE)]));
    let refusal = refuses(&standing, "v1.ProposalMade", late);
    assert_eq!(refusal.rule, Rule::MilestoneReached);
}

/// The yes gives each place to its milestone, a new one last, and none where
/// the milestone has a target that asks the same. Nothing stands before it.
#[test]
fn the_yes_sets_the_places() {
    let offer = offers(
        &[NEW],
        &[
            place(SAYS, "stable", FIRST, MORE),
            place(SAYS, "beta", FIRST, 0xe4),
            place(LOADS, "beta", NEW, MORE),
        ],
    );
    let mut standing = offered(&[adds(1, SAYS), adds(2, LOADS)], offer);
    assert_eq!(standing.milestones, drive().milestones);
    let yes = answered(&standing, PLAN, "approved");
    takes(&mut standing, "v1.ProposalAnswered", yes);
    assert_eq!(order(&standing), [id(FIRST), id(NEXT), id(NEW)]);
    assert_eq!(targets(&standing, FIRST), [id(WORD), id(SPOT), id(0xe4)]);
    assert_eq!(targets(&standing, NEW), [id(MORE)]);
}

/// A place in a milestone that was reached or dropped since the proposal was
/// made is left out by its yes, and the proposal says so before it and after.
#[test]
fn a_place_in_a_milestone_that_closed_is_left_out() {
    let left_out = |standing: &Standing| standing.proposed(&id(PLAN), 0).unwrap().left_out;
    let offer = offers(&[], &[place(SAYS, "beta", NEXT, MORE)]);
    let mut standing = offered(&[adds(1, SAYS)], offer.clone());
    assert!(left_out(&standing).is_empty());
    change(&mut standing, &[on("drop", NEXT, json!({}))]);
    assert_eq!(json!(left_out(&standing)), offer["places"]);
    let yes = answered(&standing, PLAN, "approved");
    takes(&mut standing, "v1.ProposalAnswered", yes);
    assert_eq!(targets(&standing, NEXT), [id(SPOT)]);
    assert_eq!(json!(left_out(&standing)), offer["places"]);
}

/// A claim whose last unit leaves the proposal loses its place, and a new
/// milestone that then has none goes with it.
#[test]
fn a_dropped_unit_takes_its_place_with_it() {
    let offer = offers(
        &[NEW],
        &[
            place(SAYS, "beta", FIRST, MORE),
            place(LOADS, "beta", NEW, MORE),
        ],
    );
    let units = [adds(1, SAYS), adds(2, SAYS), adds(3, LOADS)];
    let mut standing = offered(&units, offer);
    for (number, unit, places, new) in [(1, 1, 2, 1), (2, 3, 1, 0), (3, 2, 0, 0)] {
        let drop = changed(&standing, PLAN, json!({"act": "drop", "unit": id(unit)}));
        takes(&mut standing, "v1.ProposalChanged", drop);
        let held = standing.proposed(&id(PLAN), number).unwrap().milestones;
        assert_eq!((held.places.len(), held.new.len()), (places, new));
    }
}

/// A place is in the hash of each part that holds a unit of its claim, and of
/// no other; each yes sets the places of its own units' claims, and a part that was
/// dropped takes its places with it.
#[test]
fn the_places_of_a_part() {
    let offer = |channel: &str| {
        offers(
            &[],
            &[
                place(SAYS, channel, FIRST, MORE),
                place(LOADS, "beta", NEXT, MORE),
            ],
        )
    };
    let mut standing = offered(&[adds(1, SAYS), adds(2, LOADS)], offer("beta"));
    let parts = parts_set(&standing, PLAN, &[(ADA, &[1]), (SAM, &[2])]);
    takes(&mut standing, "v1.ProposalPartsSet", parts);
    let before = hashes(&standing, PLAN, &[ADA, SAM]);
    let change = json!({"act": "milestones", "milestones": offer("main")});
    let change = changed(&standing, PLAN, change);
    takes(&mut standing, "v1.ProposalChanged", change);
    let after = hashes(&standing, PLAN, &[ADA, SAM]);
    assert_ne!((&before[0], &before[1]), (&after[0], &after[1]));
    assert_eq!(before[2], after[2]);

    let yes = part_answered(&standing, PLAN, Some(ADA), "approved");
    takes(&mut standing, "v1.ProposalPartAnswered", yes);
    assert_eq!(targets(&standing, FIRST), [id(WORD), id(SPOT), id(MORE)]);
    assert_eq!(targets(&standing, NEXT), [id(SPOT)]);
    let drop = part_answered(&standing, PLAN, Some(SAM), "dropped");
    takes(&mut standing, "v1.ProposalPartAnswered", drop);
    assert_eq!(targets(&standing, FIRST), [id(WORD), id(SPOT), id(MORE)]);
    assert_eq!(targets(&standing, NEXT), [id(SPOT)]);
}

/// Each yes sets the places of its own units' claims. A new milestone that two bolts
/// have a place in stands after the first yes with the one's target alone, keeps its
/// place in the drive's order, and gets the other's at the second. What waits offers
/// neither the place nor the milestone that the first yes took.
#[test]
fn a_place_of_work_that_waits() {
    let places = [
        place(SAYS, "beta", NEW, MORE),
        place(LOADS, "beta", NEW, 0xe4),
    ];
    let units = [adds(1, SAYS), adds(2, LOADS)];
    let mut standing = offered(&units, offers(&[NEW], &places));
    let hash = proposal_hash(&standing, &id(PLAN));
    let order = |standing: &Standing| -> Vec<String> {
        let held = standing.milestones.iter();
        held.map(|held| held.milestone.clone()).collect()
    };
    let yes = |standing: &Standing, unit: u8| {
        let mut yes = part_answered(standing, PLAN, None, "approved");
        let units = yes["units"].as_array_mut().unwrap();
        units.retain(|named| named["unit"] == json!(id(unit)));
        yes
    };

    let first = yes(&standing, 1);
    let second_read_before = yes(&standing, 2);
    takes(&mut standing, "v1.ProposalPartAnswered", first);
    assert_eq!(targets(&standing, NEW), [id(MORE)]);
    assert_eq!(order(&standing), [id(FIRST), id(NEXT), id(NEW)]);
    let waits = standing.proposed(&id(PLAN), 0).unwrap().milestones;
    assert!(waits.new.is_empty());
    assert_eq!(json!(waits.places), json!([places[1]]));
    assert_eq!(proposal_hash(&standing, &id(PLAN)), hash);

    takes(&mut standing, "v1.ProposalPartAnswered", second_read_before);
    assert_eq!(targets(&standing, NEW), [id(MORE), id(0xe4)]);
    assert_eq!(order(&standing), [id(FIRST), id(NEXT), id(NEW)]);
}

/// The places of a claim are in one order in the proposal's hash, whatever the
/// order in which the proposal gives them.
#[test]
fn the_places_in_the_hash_of_a_proposal() {
    let (one, other) = (
        place(SAYS, "beta", FIRST, MORE),
        place(SAYS, "main", FIRST, 0xe4),
    );
    let hash =
        |places: &[Value]| hashes(&offered(&[adds(1, SAYS)], offers(&[], places)), PLAN, &[]);
    let both = hash(&[one.clone(), other.clone()]);
    assert_eq!(hash(&[other, one.clone()]), both);
    assert_ne!(hash(&[one]), both);
}

/// A yes gives the new milestones the order of the proposal's own list, so that
/// order is in both hashes: two of them the other way round are another
/// proposal and another part, and a yes over the first order is refused.
#[test]
fn the_new_milestones_in_the_hash_of_a_proposal() {
    const LAST: u8 = 0xd4;
    let made = |new: &[u8]| {
        let places = [
            place(SAYS, "beta", NEW, MORE),
            place(LOADS, "beta", LAST, MORE),
        ];
        let units = [adds(1, SAYS), adds(2, LOADS)];
        let mut standing = offered(&units, offers(new, &places));
        let parts = parts_set(&standing, PLAN, &[(ADA, &[1, 2])]);
        takes(&mut standing, "v1.ProposalPartsSet", parts);
        standing
    };
    let one = made(&[NEW, LAST]);
    let mut other = made(&[LAST, NEW]);
    let (first, second) = (hashes(&one, PLAN, &[ADA]), hashes(&other, PLAN, &[ADA]));
    assert_ne!(first[0], second[0]);
    assert_ne!(first[1], second[1]);

    let yes = part_answered(&one, PLAN, Some(ADA), "approved");
    let refused = refuses(&other, "v1.ProposalPartAnswered", yes);
    assert_eq!(refused.rule, Rule::ProposalChangedSince);
    let yes = part_answered(&other, PLAN, Some(ADA), "approved");
    takes(&mut other, "v1.ProposalPartAnswered", yes);
    assert_eq!(order(&other), [id(FIRST), id(NEXT), id(LAST), id(NEW)]);
}

/// A bolt that a member moved is marked as placed by them until a member gives
/// it back to the order; an agent's move leaves the mark.
#[test]
fn a_bolt_that_a_member_placed() {
    let bolt = |n: u8| {
        json!({
            "bolt": id(n), "repository": "acme/atlas", "name": format!("bolt-{n}"),
            "goal": "", "state": "open",
        })
    };
    let mut standing: Standing = serde_json::from_value(json!({
        "plan": {
            "bolts": [bolt(1), bolt(2)], "units": [], "lines": {"acme/atlas": [id(1), id(2)]},
        },
        "proposals": [],
    }))
    .unwrap();
    let line = |first: u8, second: u8| vec![id(first), id(second)];
    for (to, by_member, is_placed, stands) in [
        (json!({"at": "first"}), false, false, line(2, 1)),
        (
            json!({"at": "after", "bolt": id(1)}),
            true,
            true,
            line(1, 2),
        ),
        (json!({"at": "first"}), false, true, line(2, 1)),
        (json!({"at": "milestones"}), false, true, line(2, 1)),
        (json!({"at": "milestones"}), true, false, line(2, 1)),
    ] {
        let own = json!({"bolt": id(2), "to": to, "place": null});
        let mut moved = act(&standing, "BoltMoved", own);
        moved["signature"] = if by_member {
            json!("signed")
        } else {
            Value::Null
        };
        let moved = Act::from_event("v1.BoltMoved", moved).unwrap();
        judge(&mut standing, &moved).unwrap();
        let bolt = standing.plan.bolt(&id(2)).unwrap();
        assert_eq!(bolt.placed_by_member, is_placed);
        assert_eq!(standing.plan.lines["acme/atlas"], stands);
    }
}

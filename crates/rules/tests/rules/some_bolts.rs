//! A yes for some bolts of a waiting proposal: they become work while the rest waits
//! (a-proposal-takes-a-yes-for-each-owners-part).

use rollway_rules::act::WorkType;
use rollway_rules::signed::proposal_hash;
use rollway_rules::{
    judge, launch_id, turns, Act, NewWork, ProposalState, Rule, Standing, UnitState,
};
use serde_json::{json, Value};

use crate::acts::{act, adds, changed, id, part_answered, refuses, takes, AT, HERE, SAYS};

const PLAN: u8 = 0xa1;
const ADA: &str = "mbr-ada";
const SAM: &str = "mbr-sam";
const LIST: u8 = 0xb1;
const SHEET: u8 = 0xb2;
const HELP: u8 = 0xb3;
const MADE: &str = "v1.ProposalMade";
const SET: &str = "v1.ProposalPartsSet";
const PART: &str = "v1.ProposalPartAnswered";
const CHANGED: &str = "v1.ProposalChanged";
const STARTED: &str = "v1.WorkAttemptStarted";

/// An owner's part: its member, or none, with its units.
type PartOf<'a> = (Option<&'a str>, &'a [u8]);

/// The unit `n`, which a proposal adds to `bolt`, where it waits for where the work of
/// each unit of `waits` is on a channel.
fn unit(n: u8, bolt: u8, waits: &[u8]) -> Value {
    let waits = waits.iter().map(|on| {
        json!({
            "type": "channel", "unit": id(*on), "repository": HERE, "component": "site",
            "channel": "beta",
        })
    });
    let mut unit = adds(n, SAYS);
    unit["bolt"] = json!(id(bolt));
    unit["waits"] = waits.collect();
    unit
}

/// The proposal `n` of `units`, which makes the bolts `bolts`.
fn making(n: u8, bolts: &[u8], units: &[Value]) -> Value {
    let bolts = bolts.iter().map(|bolt| {
        json!({
            "bolt": id(*bolt), "repository": HERE, "name": format!("bolt-{bolt:x}"),
            "goal": "It holds.", "new": true,
        })
    });
    json!({
        "proposal": id(n), "repositories": [HERE], "place": null, "point": 0, "reasons": [],
        "bolts": bolts.collect::<Vec<_>>(), "units": units, "no_work": [],
        "milestones": {"new": [], "places": []}, "at": AT,
    })
}

/// A plan that holds nothing, in which new work starts.
fn empty() -> Standing {
    Standing {
        new_work: NewWork::Starts,
        ..Standing::default()
    }
}

/// The proposal [`PLAN`] of `units`, which makes three bolts and waits.
fn waiting(units: &[Value]) -> Standing {
    let mut standing = empty();
    takes(
        &mut standing,
        MADE,
        making(PLAN, &[LIST, SHEET, HELP], units),
    );
    standing
}

/// Two units in each of the three bolts.
fn of_three() -> Standing {
    let units = [
        (1, LIST),
        (2, LIST),
        (3, SHEET),
        (4, SHEET),
        (5, HELP),
        (6, HELP),
    ];
    waiting(&units.map(|(n, bolt)| unit(n, bolt, &[])))
}

/// Sets `parts` at the last change, each with the bolts that its units are in.
fn set(standing: &mut Standing, parts: &[PartOf]) {
    let change = standing.proposal(&id(PLAN)).unwrap().last_change();
    let held = standing.proposed(&id(PLAN), change).unwrap().units;
    let parts: Vec<Value> = parts
        .iter()
        .map(|(owner, units)| {
            let units: Vec<String> = units.iter().map(|unit| id(*unit)).collect();
            let of_part = held.iter().filter(|unit| units.contains(&unit.id));
            let mut bolts: Vec<&String> = of_part.filter_map(|unit| unit.bolt.as_ref()).collect();
            bolts.sort();
            bolts.dedup();
            json!({"owner": owner, "intents": [], "bolts": bolts, "units": units})
        })
        .collect();
    let args = json!({"proposal": id(PLAN), "change": change, "parts": parts, "at": AT});
    takes(standing, SET, args);
}

/// The yes of the part of `owner` for `bolts`, by one who read all of `standing`.
fn yes(standing: &Standing, owner: Option<&str>, bolts: &[u8]) -> Value {
    let changes = standing.proposal(&id(PLAN)).unwrap().last_change();
    let held = standing.proposed(&id(PLAN), changes).unwrap().units;
    let bolts: Vec<String> = bolts.iter().map(|bolt| id(*bolt)).collect();
    let is_named = |unit: &str| {
        let unit = held.iter().find(|held| held.id == unit).unwrap();
        unit.bolt.as_ref().is_some_and(|bolt| bolts.contains(bolt))
    };
    let mut units = standing.part_yes_units(&id(PLAN), owner, changes).unwrap();
    units.retain(|unit| is_named(&unit.unit));
    let own = json!({
        "proposal": id(PLAN), "owner": owner, "answer": "approved", "changes": changes,
        "units": units, "notes": "",
    });
    act(standing, "ProposalPartAnswered", own)
}

/// Takes the yes of the part of `owner` for `bolts`.
fn approve(standing: &mut Standing, owner: Option<&str>, bolts: &[u8]) {
    let yes = yes(standing, owner, bolts);
    takes(standing, PART, yes);
}

/// Takes the change `change` of the proposal.
fn change(standing: &mut Standing, change: Value) {
    let args = changed(standing, PLAN, change);
    takes(standing, CHANGED, args);
}

/// The ids of `units`.
fn ids(units: &[u8]) -> Vec<String> {
    units.iter().map(|unit| id(*unit)).collect()
}

/// The units of the plan, by their ids.
fn work(standing: &Standing) -> Vec<String> {
    let mut units: Vec<String> = standing
        .plan
        .units
        .iter()
        .map(|unit| unit.id.clone())
        .collect();
    units.sort();
    units
}

/// The units that wait in the proposal, by their ids.
fn left(standing: &Standing) -> Vec<String> {
    let last = standing.proposal(&id(PLAN)).unwrap().last_change();
    let held = standing.proposed(&id(PLAN), last).unwrap().units;
    held.into_iter().map(|unit| unit.id).collect()
}

/// The start of the unit `n`, its first, on `branch`.
fn start(n: u8, branch: &str) -> Value {
    json!({
        "work": {"type": "unit", "id": id(n)},
        "launch": launch_id("local", WorkType::Unit, &id(n), 1),
        "attempt": 1, "branch": branch, "at": AT,
    })
}

fn state(standing: &Standing) -> ProposalState {
    standing.proposal(&id(PLAN)).unwrap().state
}

/// Of three bolts a member approves one. It is work, and nothing of the other two is:
/// for each of their units the plan does not hold it, it has no turn, and a start of it
/// is refused. They wait as they were.
#[test]
fn one_bolt_of_three() {
    let mut standing = of_three();
    let before = standing.proposed(&id(PLAN), 0).unwrap();
    approve(&mut standing, None, &[LIST]);

    assert_eq!(work(&standing), ids(&[1, 2]));
    let mut in_turn = turns(&standing).into_iter().map(|unit| unit.id.clone());
    assert!(in_turn.all(|unit| ids(&[1, 2]).contains(&unit)));
    assert!(!turns(&standing).is_empty());
    for n in [3, 4, 5, 6] {
        assert!(standing.plan.unit(&id(n)).is_none());
        for branch in ["bolt/bolt-b2", "bolt/bolt-b3"] {
            let refusal = refuses(&standing, STARTED, start(n, branch));
            assert_eq!(refusal.rule, Rule::UnitUnknown, "{}", refusal.words);
        }
    }
    assert!(standing.plan.bolt(&id(SHEET)).is_none() && standing.plan.bolt(&id(HELP)).is_none());
    assert_eq!(state(&standing), ProposalState::Waiting);
    let after = standing.proposed(&id(PLAN), 0).unwrap();
    assert_eq!(after.units, before.units[2..]);
    assert_eq!(after.bolts, before.bolts[1..]);

    let another = making(0xa2, &[0xb9], &[unit(9, 0xb9, &[])]);
    assert_eq!(
        refuses(&standing, MADE, another).rule,
        Rule::RepositoryWaits
    );
}

/// A second yes makes a second bolt work, and the third ends the proposal, which frees
/// its repository.
#[test]
fn a_second_yes_and_the_last() {
    let mut standing = of_three();
    approve(&mut standing, None, &[LIST]);
    approve(&mut standing, None, &[HELP]);
    assert_eq!(work(&standing), ids(&[1, 2, 5, 6]));
    assert_eq!(left(&standing), ids(&[3, 4]));
    assert_eq!(state(&standing), ProposalState::Waiting);

    approve(&mut standing, None, &[SHEET]);
    assert_eq!(work(&standing), ids(&[1, 2, 3, 4, 5, 6]));
    assert_eq!(state(&standing), ProposalState::Approved);
    assert_eq!(standing.plan.lines[HERE], ids(&[LIST, HELP, SHEET]));
    let another = making(0xa2, &[0xb9], &[unit(9, 0xb9, &[])]);
    takes(&mut standing, MADE, another);
}

/// Two members who read the proposal before either answered: the second's yes counts for
/// the bolt that is not work yet, and one for the same bolt alone is refused.
#[test]
fn two_members_and_one_bolt() {
    let mut standing = of_three();
    let both = yes(&standing, None, &[LIST, SHEET]);
    let again = yes(&standing, None, &[LIST]);
    approve(&mut standing, None, &[LIST]);
    let refusal = refuses(&standing, PART, again);
    assert_eq!(refusal.rule, Rule::BoltAlreadyWork);
    takes(&mut standing, PART, both);
    assert_eq!(work(&standing), ids(&[1, 2, 3, 4]));
}

/// A bolt that waits for where the work of another owner's bolt is stays approved until
/// that one is, and then both are work.
#[test]
fn two_owners_bolts_in_order() {
    let mut standing = waiting(&[unit(1, LIST, &[]), unit(3, SHEET, &[1])]);
    set(&mut standing, &[(Some(ADA), &[1]), (Some(SAM), &[3])]);
    let plan = standing.plan.clone();
    approve(&mut standing, Some(SAM), &[SHEET]);
    assert_eq!(standing.plan, plan);
    approve(&mut standing, Some(ADA), &[LIST]);
    assert_eq!(work(&standing), ids(&[1, 3]));
    assert_eq!(state(&standing), ProposalState::Approved);
}

/// A bolt of two owners is work once both said yes, and the first yes makes work of its
/// own bolt alone.
#[test]
fn a_bolt_of_two_owners() {
    let units = [
        unit(1, LIST, &[]),
        unit(3, SHEET, &[]),
        unit(5, HELP, &[]),
        unit(6, HELP, &[]),
    ];
    let mut standing = waiting(&units);
    set(&mut standing, &[(Some(ADA), &[1, 5]), (Some(SAM), &[3, 6])]);
    approve(&mut standing, Some(ADA), &[LIST, HELP]);
    assert_eq!(work(&standing), ids(&[1]));
    approve(&mut standing, Some(SAM), &[HELP]);
    assert_eq!(work(&standing), ids(&[1, 5, 6]));
    assert_eq!(left(&standing), ids(&[3]));
}

/// A yes of a bolt that is in order with one that waits is refused where it leaves that
/// one out, and taken once it names both, or once the other is work.
#[test]
fn a_bolt_after_another() {
    let standing = waiting(&[unit(1, LIST, &[]), unit(3, SHEET, &[1]), unit(5, HELP, &[])]);
    let refusal = refuses(&standing, PART, yes(&standing, None, &[SHEET]));
    assert_eq!(refusal.rule, Rule::BoltLeftOut);
    assert!(refusal.words.contains(&id(LIST)), "{}", refusal.words);

    let mut both = standing.clone();
    approve(&mut both, None, &[LIST, SHEET]);
    let mut in_turn = standing;
    approve(&mut in_turn, None, &[LIST]);
    approve(&mut in_turn, None, &[SHEET]);
    for standing in [both, in_turn] {
        assert_eq!(work(&standing), ids(&[1, 3]));
    }
}

/// The open bolt [`LIST`] with its one unit 1, which the proposal moves to [`SHEET`],
/// and a new unit 2 for [`LIST`].
fn emptied_and_filled() -> Standing {
    let mut standing = empty();
    takes(
        &mut standing,
        MADE,
        making(0xa2, &[LIST], &[unit(1, LIST, &[])]),
    );
    let all = json!({
        "proposal": id(0xa2), "answer": "approved", "changes": 0, "notes": "",
        "units": standing.yes_units(&id(0xa2), 0).unwrap(),
    });
    let all = act(&standing, "ProposalAnswered", all);
    takes(&mut standing, "v1.ProposalAnswered", all);
    let mut moved = unit(1, SHEET, &[]);
    moved["does"] = json!("move");
    let units = [moved, unit(2, LIST, &[])];
    takes(&mut standing, MADE, making(PLAN, &[SHEET], &units));
    standing
}

/// An open bolt that one yes empties stays open while the proposal still has work for
/// it, and takes that work at a later yes.
#[test]
fn a_bolt_emptied_by_one_yes_and_filled_by_a_later_one() {
    let mut standing = emptied_and_filled();
    approve(&mut standing, None, &[SHEET]);
    assert!(standing.plan.bolt(&id(LIST)).unwrap().is_open());
    approve(&mut standing, None, &[LIST]);
    assert!(standing.plan.bolt(&id(LIST)).unwrap().is_open());
    let new = standing.plan.unit(&id(2)).unwrap();
    assert_eq!(new.bolt, Some(id(LIST)));
}

/// An open bolt that one yes empties is dropped once the work that was to come into it
/// is.
#[test]
fn a_bolt_emptied_by_one_yes_and_filled_by_none() {
    let mut standing = emptied_and_filled();
    approve(&mut standing, None, &[SHEET]);
    let drop = part_answered(&standing, PLAN, None, "dropped");
    takes(&mut standing, PART, drop);
    assert!(!standing.plan.bolt(&id(LIST)).unwrap().is_open());
    assert_eq!(state(&standing), ProposalState::Approved);
}

/// A yes that the plan refuses changes nothing: a unit that it moves has started.
#[test]
fn a_yes_that_the_plan_refuses() {
    let mut standing = emptied_and_filled();
    takes(&mut standing, STARTED, start(1, "bolt/bolt-b1"));
    let before = standing.clone();
    let args = yes(&standing, None, &[LIST, SHEET]);
    let refusal = judge(&mut standing, &Act::from_event(PART, args).unwrap()).unwrap_err();
    assert_eq!(refusal.rule, Rule::UnitNotQueued);
    assert_eq!(standing, before);
}

/// Work that joins the proposal for a bolt that is work already waits alone, and the
/// bolt's other units go on.
#[test]
fn a_unit_added_to_a_bolt_that_is_work() {
    let mut standing = of_three();
    approve(&mut standing, None, &[LIST]);
    takes(&mut standing, STARTED, start(1, "bolt/bolt-b1"));
    let mut more = unit(7, LIST, &[]);
    more.as_object_mut().unwrap().remove("does");
    change(&mut standing, json!({"act": "add", "unit": more}));
    assert_eq!(left(&standing), ids(&[3, 4, 5, 6, 7]));
    approve(&mut standing, None, &[LIST]);
    assert_eq!(work(&standing), ids(&[1, 2, 7]));
    assert_eq!(
        standing.plan.unit(&id(1)).unwrap().state,
        UnitState::Started
    );

    let points = json!({"act": "points", "unit": id(1), "points": 5});
    let refusal = refuses(&standing, CHANGED, changed(&standing, PLAN, points));
    assert_eq!(refusal.rule, Rule::UnitNotQueued);
}

/// No yes changes the hash of the proposal.
#[test]
fn the_hash_through_each_yes() {
    let mut standing = of_three();
    let hash = proposal_hash(&standing, &id(PLAN));
    for bolt in [LIST, SHEET, HELP] {
        approve(&mut standing, None, &[bolt]);
        assert_eq!(proposal_hash(&standing, &id(PLAN)), hash);
    }
}

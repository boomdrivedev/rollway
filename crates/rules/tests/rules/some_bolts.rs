//! A yes for some bolts of a waiting proposal: they become work while the rest waits
//! (a-proposal-takes-a-yes-for-each-owners-part).

use rollway_rules::act::{Answer, AnsweredUnit, WorkType};
use rollway_rules::signed::proposal_hash;
use rollway_rules::{
    judge, judge_at, launch_id, turns, Act, Given, NewWork, PartState, ProposalState, Rule,
    Standing, UnitState,
};
use serde_json::{json, Value};

use crate::acts::{
    act, adds, answered, changed, id, in_words, makes, milestones, offering, offers, part_answered,
    place, reason, refuses, takes, AT, HERE, LOADS, SAYS,
};

pub const PLAN: u8 = 0xa1;
const ADA: &str = "mbr-ada";
const SAM: &str = "mbr-sam";
pub const LIST: u8 = 0xb1;
pub const SHEET: u8 = 0xb2;
pub const HELP: u8 = 0xb3;
const FIRST: u8 = 0xd1;
const MADE: &str = "v1.ProposalMade";
pub const SET: &str = "v1.ProposalPartsSet";
pub const PART: &str = "v1.ProposalPartAnswered";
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
pub fn of_three() -> Standing {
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
pub fn yes(standing: &Standing, owner: Option<&str>, bolts: &[u8]) -> Value {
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
pub fn approve(standing: &mut Standing, owner: Option<&str>, bolts: &[u8]) {
    let yes = yes(standing, owner, bolts);
    takes(standing, PART, yes);
}

/// Takes the change `change` of the proposal.
pub fn change(standing: &mut Standing, change: Value) {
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

/// Ada's own bolt [`LIST`], Sam's own [`SHEET`], and [`HELP`] with a unit of each.
fn of_two_owners() -> Standing {
    let units = [(1, LIST), (3, SHEET), (5, HELP), (6, HELP)];
    let mut standing = waiting(&units.map(|(n, bolt)| unit(n, bolt, &[])));
    set(&mut standing, &[(Some(ADA), &[1, 5]), (Some(SAM), &[3, 6])]);
    standing
}

/// Where each part that waits stands.
fn states(standing: &Standing) -> Vec<PartState> {
    let last = standing.proposal(&id(PLAN)).unwrap().last_change();
    let parts = standing.part_standings(&id(PLAN), last).unwrap();
    parts.iter().map(|part| part.state).collect()
}

/// A bolt of two owners is work once both said yes, and the first yes makes work of its
/// own bolt alone.
#[test]
fn a_bolt_of_two_owners() {
    let mut standing = of_two_owners();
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

/// A plan with the open bolt [`LIST`], which has one unit, 1.
fn with_an_open_bolt() -> Standing {
    let mut standing = empty();
    let made = making(0xa2, &[LIST], &[unit(1, LIST, &[])]);
    takes(&mut standing, MADE, made);
    let yes = answered(&standing, 0xa2, "approved");
    takes(&mut standing, "v1.ProposalAnswered", yes);
    standing
}

/// The open bolt [`LIST`] with its one unit 1, which the proposal moves to [`SHEET`],
/// and a new unit 2 for [`LIST`].
fn emptied_and_filled() -> Standing {
    let mut standing = with_an_open_bolt();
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

/// A draft adds a unit to another bolt and sets the parts after a member read the
/// proposal: their yes counts, and the other bolt waits with the new unit.
#[test]
fn new_work_in_another_bolt() {
    let mut standing = of_three();
    let read = yes(&standing, None, &[LIST]);
    change(
        &mut standing,
        json!({"act": "add", "unit": new_work(7, SHEET)}),
    );
    set(&mut standing, &[(None, &[1, 2, 3, 4, 5, 6, 7])]);
    takes(&mut standing, PART, read);
    assert_eq!(work(&standing), ids(&[1, 2]));
    assert_eq!(left(&standing), ids(&[3, 4, 5, 6, 7]));
}

/// The unit `n` in `bolt`, as a change adds it.
pub fn new_work(n: u8, bolt: u8) -> Value {
    let mut unit = unit(n, bolt, &[]);
    unit.as_object_mut().unwrap().remove("does");
    unit
}

/// A yes is refused, naming the bolt, where its bolt is another than the one that its
/// member read, and one for another bolt that was read at the same time counts.
#[test]
fn a_bolt_that_changed_since_its_yes_was_read() {
    let offered = |target: u8| {
        offers(
            &[],
            &[
                place(SAYS, "beta", FIRST, target),
                place(LOADS, "beta", FIRST, 0xe9),
            ],
        )
    };
    let start = || {
        let mut standing = empty();
        let first = makes(FIRST, &[in_words(0xe1, ADA)], None);
        let first = milestones(&standing, &[first]);
        takes(&mut standing, "v1.MilestonesChanged", first);
        let mut other = unit(3, SHEET, &[]);
        other["claims"] = json!([LOADS]);
        let units = [unit(1, LIST, &[]), unit(2, LIST, &[]), other];
        let made = offering(making(PLAN, &[LIST, SHEET], &units), offered(0xe2));
        takes(&mut standing, MADE, made);
        standing
    };
    let each: [(&str, Value); 4] = [
        ("new work", json!({"act": "add", "unit": new_work(7, LIST)})),
        (
            "a name",
            json!({"act": "rename-bolt", "bolt": id(LIST), "name": "another"}),
        ),
        (
            "points",
            json!({"act": "points", "unit": id(2), "points": 8}),
        ),
        (
            "a place",
            json!({"act": "milestones", "milestones": offered(0xe3)}),
        ),
    ];
    for (what, came) in each {
        let mut standing = start();
        let read = yes(&standing, None, &[LIST]);
        let other = yes(&standing, None, &[SHEET]);
        change(&mut standing, came);
        let refusal = refuses(&standing, PART, read);
        assert_eq!(refusal.rule, Rule::ProposalChangedSince, "{what}");
        assert!(
            refusal.words.contains(&id(LIST)),
            "{what}: {}",
            refusal.words
        );
        takes(&mut standing, PART, other);
        assert_eq!(work(&standing), ids(&[3]), "{what}");
    }

    // A unit of the bolt is in another part, by a set at a later change.
    let mut standing = start();
    let read = yes(&standing, None, &[LIST]);
    change(
        &mut standing,
        json!({"act": "points", "unit": id(3), "points": 8}),
    );
    set(&mut standing, &[(Some(SAM), &[2]), (None, &[1, 3])]);
    let refusal = refuses(&standing, PART, read);
    assert_eq!(refusal.rule, Rule::ProposalChangedSince);
    assert!(refusal.words.contains(&id(LIST)), "{}", refusal.words);
}

/// A yes that stood for a bolt of two owners falls with a change to it, whoever's unit
/// the change is of.
#[test]
fn a_change_takes_away_a_yes_for_its_bolt() {
    let mut standing = of_two_owners();
    approve(&mut standing, Some(ADA), &[LIST, HELP]);
    assert_eq!(states(&standing), [PartState::Approved, PartState::Waiting]);
    change(
        &mut standing,
        json!({"act": "points", "unit": id(6), "points": 8}),
    );
    assert_eq!(states(&standing), [PartState::Waiting, PartState::Waiting]);
    approve(&mut standing, Some(SAM), &[HELP]);
    assert_eq!(work(&standing), ids(&[1]));
    approve(&mut standing, Some(ADA), &[HELP]);
    assert_eq!(work(&standing), ids(&[1, 5, 6]));
}

/// A yes that its member signed before another sent a part back is refused.
#[test]
fn a_yes_that_a_send_back_overtook() {
    let mut standing = of_three();
    let mut read = yes(&standing, None, &[LIST]);
    read["read_up_to"]["number"] = json!(4);
    let back = part_answered(&standing, PLAN, None, "sent-back");
    let back = Act::from_event(PART, back).unwrap();
    judge_at(&mut standing, &back, 5).unwrap();
    let refusal = refuses(&standing, PART, read.clone());
    assert_eq!(refusal.rule, Rule::ProposalChangedSince);
    read["read_up_to"]["number"] = json!(5);
    takes(&mut standing, PART, read);
    assert_eq!(work(&standing), ids(&[1, 2]));
}

/// The yes that would end the proposal must have read a changed reason, and a yes that
/// leaves some of it waiting need not.
#[test]
fn a_reason_that_the_last_yes_did_not_read() {
    let mut standing = of_three();
    let one = yes(&standing, None, &[LIST]);
    let all = yes(&standing, None, &[LIST, SHEET, HELP]);
    let why = reason(HERE, LOADS, "Each page is fast.");
    change(&mut standing, json!({"act": "no-work", "no_work": [why]}));
    let refusal = refuses(&standing, PART, all);
    assert_eq!(refusal.rule, Rule::ProposalChangedSince);
    takes(&mut standing, PART, one);
    assert!(standing.reasons_that_stand().next().is_none());
    approve(&mut standing, None, &[SHEET, HELP]);
    assert_eq!(standing.reasons_that_stand().count(), 1);
}

/// Takes the answer `answer` of the part of `owner`, a send back or a drop.
fn no(standing: &mut Standing, owner: Option<&str>, answer: &str) {
    let args = part_answered(standing, PLAN, owner, answer);
    takes(standing, PART, args);
}

/// A send back takes each yes that made no work and leaves what is work, and the bolt
/// takes new yeses at once.
#[test]
fn a_send_back_beside_work() {
    let mut standing = of_two_owners();
    approve(&mut standing, Some(ADA), &[LIST, HELP]);
    let plan = standing.plan.clone();
    no(&mut standing, Some(SAM), "sent-back");
    assert_eq!(standing.plan, plan);
    assert_eq!(states(&standing), [PartState::Waiting, PartState::SentBack]);
    takes(&mut standing, STARTED, start(1, "bolt/bolt-b1"));

    approve(&mut standing, Some(SAM), &[HELP]);
    assert_eq!(work(&standing), ids(&[1]));
    approve(&mut standing, Some(ADA), &[HELP]);
    assert_eq!(work(&standing), ids(&[1, 5, 6]));
}

/// A part that was sent back stays so while one of its bolts waits, though a yes for
/// another made that one work, and a yes for the rest ends that.
#[test]
fn one_bolt_approved_of_a_part_that_was_sent_back() {
    let mut standing = of_three();
    no(&mut standing, None, "sent-back");
    approve(&mut standing, None, &[LIST]);
    assert_eq!(work(&standing), ids(&[1, 2]));
    assert_eq!(states(&standing), [PartState::SentBack]);
    assert_eq!(standing.proposals[0].answers.len(), 2);
    approve(&mut standing, None, &[SHEET, HELP]);
    assert_eq!(state(&standing), ProposalState::Approved);
    assert_eq!(standing.proposals[0].answers.len(), 1);
}

/// A drop of what waits beside work ends the proposal approved, and the plan holds
/// nothing of what it dropped.
#[test]
fn the_rest_dropped() {
    let mut standing = of_three();
    approve(&mut standing, None, &[LIST]);
    let plan = standing.plan.clone();
    no(&mut standing, None, "dropped");
    assert_eq!(standing.plan, plan);
    assert_eq!(state(&standing), ProposalState::Approved);
    let parts = standing.part_standings(&id(PLAN), 0).unwrap();
    assert_eq!(parts[0].state, PartState::Approved);

    let mut each = of_three();
    no(&mut each, None, "dropped");
    assert_eq!(state(&each), ProposalState::Dropped);
}

/// A drop of a unit that is in two parts takes it out of both, and the other part's yes
/// for its bolt with it. A yes for another bolt of that part stays.
#[test]
fn a_drop_of_a_unit_in_two_parts() {
    let units = [(1, LIST), (2, LIST), (3, SHEET), (4, SHEET)];
    let mut standing = waiting(&units.map(|(n, bolt)| unit(n, bolt, &[])));
    let eve = Some("mbr-eve");
    let parts: [PartOf; 3] = [(Some(ADA), &[1, 2, 3]), (eve, &[4]), (Some(SAM), &[2])];
    set(&mut standing, &parts);
    approve(&mut standing, Some(ADA), &[LIST, SHEET]);
    let plan = standing.plan.clone();
    no(&mut standing, Some(SAM), "dropped");
    assert_eq!(standing.plan, plan);
    assert_eq!(left(&standing), ids(&[1, 3, 4]));
    assert_eq!(states(&standing), [PartState::Waiting, PartState::Waiting]);

    approve(&mut standing, eve, &[SHEET]);
    assert_eq!(work(&standing), ids(&[3, 4]));
    approve(&mut standing, Some(ADA), &[LIST]);
    assert_eq!(work(&standing), ids(&[1, 3, 4]));
}

/// A drop of the one part that a bolt still waited for makes the rest of it work.
#[test]
fn a_drop_that_leaves_an_approved_bolt() {
    let mut standing = of_two_owners();
    approve(&mut standing, Some(ADA), &[LIST, HELP]);
    no(&mut standing, Some(SAM), "dropped");
    assert_eq!(work(&standing), ids(&[1, 5]));
    assert!(standing.plan.bolt(&id(SHEET)).is_none());
    assert_eq!(state(&standing), ProposalState::Approved);
}

/// A drop of a unit that one which stays waits for is refused, and changes nothing.
#[test]
fn a_drop_of_what_another_bolt_waits_for() {
    let mut standing = waiting(&[unit(1, LIST, &[]), unit(3, SHEET, &[1])]);
    set(&mut standing, &[(Some(ADA), &[3]), (Some(SAM), &[1])]);
    let drop = part_answered(&standing, PLAN, Some(SAM), "dropped");
    let refusal = refuses(&standing, PART, drop);
    assert_eq!(refusal.rule, Rule::WaitUnknown);
    approve(&mut standing, Some(SAM), &[LIST]);
    no(&mut standing, Some(ADA), "dropped");
    assert_eq!(work(&standing), ids(&[1]));
}

/// The open bolts that the answer `answer` of the part of `owner` closes, by what the
/// rules say before it, and by what it does.
fn closes(
    standing: &Standing,
    (answer, owner): (Answer, Option<&str>),
    bolts: Option<&[u8]>,
) -> [Vec<String>; 2] {
    let args = match (answer, bolts) {
        (Answer::Approved, Some(bolts)) => yes(standing, owner, bolts),
        (Answer::Approved, None) => part_answered(standing, PLAN, owner, "approved"),
        (Answer::SentBack, _) => part_answered(standing, PLAN, owner, "sent-back"),
        (Answer::Dropped, _) => part_answered(standing, PLAN, owner, "dropped"),
    };
    let units: Vec<AnsweredUnit> = serde_json::from_value(args["units"].clone()).unwrap();
    let given = Given {
        answer,
        owner,
        units: bolts.map(|_| &units[..]),
    };
    let said = standing.closes(&id(PLAN), Some(&given));
    let mut after = standing.clone();
    takes(&mut after, PART, args);
    let open = standing.plan.bolts.iter().filter(|bolt| bolt.is_open());
    let closed = open.filter(|bolt| !after.plan.bolt(&bolt.bolt).unwrap().is_open());
    [
        said.into_iter().map(|closed| closed.bolt).collect(),
        closed.map(|bolt| bolt.bolt.clone()).collect(),
    ]
}

/// The first of two parts' yeses takes the last unit out of an open bolt and closes it,
/// and a yes that makes no work closes none.
#[test]
fn closes_the_bolt_that_one_of_two_parts_empties() {
    let mut standing = with_an_open_bolt();
    let mut drops = unit(1, LIST, &[]);
    drops["does"] = json!("drop");
    let units = [drops, unit(3, SHEET, &[]), unit(4, SHEET, &[])];
    takes(&mut standing, MADE, making(PLAN, &[SHEET], &units));
    set(&mut standing, &[(Some(ADA), &[1, 3]), (Some(SAM), &[4])]);
    let list = vec![id(LIST)];
    let adas = (Answer::Approved, Some(ADA));
    assert_eq!(closes(&standing, adas, None), [list.clone(), list]);
    let none = [Vec::<String>::new(), Vec::new()];
    for given in [
        (Answer::Approved, Some(SAM)),
        (Answer::SentBack, Some(ADA)),
        (Answer::Dropped, Some(ADA)),
    ] {
        assert_eq!(closes(&standing, given, None), none);
    }
}

/// A yes that takes the last unit out of an open bolt closes it not where the proposal
/// still puts work into it.
#[test]
fn closes_no_bolt_that_another_waiting_bolt_fills() {
    let standing = emptied_and_filled();
    let given = (Answer::Approved, None);
    let none = [Vec::<String>::new(), Vec::new()];
    assert_eq!(closes(&standing, given, Some(&[SHEET])), none);
    assert_eq!(closes(&standing, given, None), none);

    // Once that work is dropped, the drop closes the bolt.
    let mut left = standing;
    approve(&mut left, None, &[SHEET]);
    let list = vec![id(LIST)];
    let drop = (Answer::Dropped, None);
    assert_eq!(closes(&left, drop, None), [list.clone(), list]);
}

/// A yes that takes the last unit in work out of an open bolt with merged work says that
/// the bolt stays open for it, and says it not where the proposal still puts work into it.
#[test]
fn stays_for_merged_work_where_no_waiting_bolt_fills() {
    let open = || {
        let mut standing = empty();
        let units = [unit(1, LIST, &[]), unit(5, LIST, &[])];
        takes(&mut standing, MADE, making(0xa2, &[LIST], &units));
        let yes = answered(&standing, 0xa2, "approved");
        takes(&mut standing, "v1.ProposalAnswered", yes);
        takes(&mut standing, STARTED, start(5, "bolt/bolt-b1"));
        takes(&mut standing, "v1.UnitMerged", json!({"unit": id(5)}));
        standing
    };
    let mut moved = unit(1, SHEET, &[]);
    moved["does"] = json!("move");
    for (other, expected) in [
        (unit(2, LIST, &[]), vec![]),
        (unit(2, 0xb7, &[]), ids(&[LIST])),
    ] {
        let mut standing = open();
        let bolts: &[u8] = if expected.is_empty() {
            &[SHEET]
        } else {
            &[SHEET, 0xb7]
        };
        takes(
            &mut standing,
            MADE,
            making(PLAN, bolts, &[moved.clone(), other]),
        );
        let args = yes(&standing, None, &[SHEET]);
        let units: Vec<AnsweredUnit> = serde_json::from_value(args["units"].clone()).unwrap();
        let given = Given {
            answer: Answer::Approved,
            owner: None,
            units: Some(&units),
        };
        let stays = standing.stays_for_merged(&id(PLAN), Some(&given));
        let stays: Vec<String> = stays.into_iter().map(|bolt| bolt.bolt).collect();
        assert_eq!(stays, expected);
        takes(&mut standing, PART, args);
        assert!(standing.plan.bolt(&id(LIST)).unwrap().is_open());
    }
}

/// A row of the waiting bolts: the name, how many units, after which, and each part with
/// its units and whether it approved.
type Row<'a> = (
    &'a str,
    usize,
    &'a [&'a str],
    &'a [(Option<&'a str>, usize, bool)],
);

fn assert_rows(standing: &Standing, rows: &[Row]) {
    let held = standing.waiting_bolts(&id(PLAN)).unwrap().bolts;
    let bolts: Vec<&str> = held.iter().map(|bolt| bolt.name.as_str()).collect();
    let names: Vec<&str> = rows.iter().map(|row| row.0).collect();
    assert_eq!(bolts, names);
    for (bolt, (name, units, after, owners)) in held.iter().zip(rows) {
        assert_eq!(bolt.units.len(), *units, "{name}");
        assert_eq!(bolt.after, *after, "{name}");
        assert_eq!(bolt.takes_only(), *units > 0, "{name}");
        let held = bolt.owners.iter();
        let held: Vec<_> = held
            .map(|part| (part.owner.as_deref(), part.units.len(), part.approved))
            .collect();
        assert_eq!(held, *owners, "{name}");
    }
}

/// The bolts that wait, in the proposal's order: four of two owners,
/// one after another and one in both parts, a yes of one owner, and then what is work.
#[test]
fn waiting_bolts_of_two_owners() {
    const LAST: u8 = 0xb4;
    let units = [
        unit(1, LIST, &[]),
        unit(2, LIST, &[]),
        unit(3, LIST, &[]),
        unit(4, SHEET, &[1]),
        unit(5, SHEET, &[]),
        unit(6, HELP, &[]),
        unit(7, LAST, &[]),
        unit(8, LAST, &[]),
        adds(9, SAYS),
    ];
    let mut standing = empty();
    let made = making(PLAN, &[LIST, SHEET, HELP, LAST], &units);
    takes(&mut standing, MADE, made);
    let parts: [PartOf; 3] = [
        (Some(ADA), &[6, 7]),
        (Some(SAM), &[8]),
        (None, &[1, 2, 3, 4, 5, 9]),
    ];
    set(&mut standing, &parts);
    let rows = |adas: bool| -> [Row; 4] {
        let last: &[_] = if adas {
            &[(Some(ADA), 1, true), (Some(SAM), 1, false)]
        } else {
            &[(Some(ADA), 1, false), (Some(SAM), 1, false)]
        };
        [
            ("bolt-b1", 3, &[], &[(None, 3, false)]),
            ("bolt-b2", 2, &["bolt-b1"], &[(None, 2, false)]),
            ("bolt-b3", 1, &[], &[(Some(ADA), 1, false)]),
            ("bolt-b4", 2, &[], last),
        ]
    };
    assert_rows(&standing, &rows(false));
    let waiting = standing.waiting_bolts(&id(PLAN)).unwrap();
    assert_eq!(waiting.no_bolt[HERE], 1);
    assert!(waiting.work.is_empty());

    approve(&mut standing, Some(ADA), &[LAST]);
    assert_rows(&standing, &rows(true));
    approve(&mut standing, None, &[LIST]);
    let after = rows(true);
    let sheet: Row = ("bolt-b2", 2, &[], &[(None, 2, false)]);
    assert_rows(&standing, &[sheet, after[2], after[3]]);
    let work = standing.waiting_bolts(&id(PLAN)).unwrap().work;
    let work: Vec<&str> = work.iter().map(|bolt| bolt.name.as_str()).collect();
    assert_eq!(work, ["bolt-b1"]);
}

/// A bolt that only loses a unit has none for a yes to name.
#[test]
fn waiting_bolts_with_no_unit_to_name() {
    let mut standing = with_an_open_bolt();
    let mut drops = unit(1, LIST, &[]);
    drops["does"] = json!("drop");
    let units = [drops, unit(3, SHEET, &[])];
    takes(&mut standing, MADE, making(PLAN, &[SHEET], &units));
    let rows: [Row; 2] = [
        ("bolt-b2", 1, &[], &[(None, 1, false)]),
        ("bolt-b1", 0, &[], &[(None, 0, false)]),
    ];
    assert_rows(&standing, &rows);
}

/// The bolts of two repositories stand in the order in which the proposal names them.
#[test]
fn waiting_bolts_of_two_repositories() {
    const THERE: &str = "acme/zephyr";
    let of_there = |mut of: Value| {
        of["repository"] = json!(THERE);
        of
    };
    let mut made = making(
        PLAN,
        &[LIST, SHEET],
        &[unit(1, LIST, &[]), of_there(unit(3, SHEET, &[]))],
    );
    made["bolts"][1] = of_there(made["bolts"][1].clone());
    made["repositories"] = json!([THERE, HERE]);
    let mut standing = empty();
    takes(&mut standing, MADE, made);
    let bolts = standing.waiting_bolts(&id(PLAN)).unwrap().bolts;
    let bolts: Vec<(&str, &str)> = bolts
        .iter()
        .map(|bolt| (bolt.repository.as_str(), bolt.name.as_str()))
        .collect();
    assert_eq!(bolts, [(THERE, "bolt-b2"), (HERE, "bolt-b1")]);
}

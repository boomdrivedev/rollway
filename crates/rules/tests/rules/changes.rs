//! What a proposal changes of the plan, as the one reading gives it to
//! whoever shows it: the second example of the approved drawing, a bolt in
//! work that gets more, less and other work, before its yes and after it
//! (a-bolt-plans-change-is-computed-by-code). The readings' table holds the
//! same standing's whole text.

use rollway_rules::act::{AnswerProposal, ChangeProposal};
use rollway_rules::signed::proposal_hash;
use rollway_rules::{
    judge, Act, BoltChange, BoltIs, Change, Proposed, Replaced, Standing, UnitChange, UnitIs,
    UnitState,
};
use serde_json::Value;

/// The bolt in work that the proposal touches.
const GUIDE: &str = "b0000000000000000000000000000001";
/// A bolt that the proposal does not touch as it is made.
const GATE: &str = "b0000000000000000000000000000002";
/// The unit that the proposal changes, from 2 points to 3.
const LISTS: &str = "a0000000000000000000000000000001";
/// The unit that it drops.
const SIGN: &str = "a0000000000000000000000000000002";
/// Two units that it leaves as they are.
const OPENS: &str = "a0000000000000000000000000000003";
const PRINTS: &str = "a0000000000000000000000000000004";
/// The unit that it adds.
const PAGE: &str = "a0000000000000000000000000000007";
const PROPOSAL: &str = "e0000000000000000000000000000001";

/// The standing of the readings' case, whose proposal waits.
fn standing() -> Standing {
    let path = format!(
        "{}/tests/readings/a-bolt-in-work-gets-more-less-and-other-work.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let case: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    serde_json::from_value(case["standing"].clone()).unwrap()
}

/// `standing` with a second open bolt, which holds nothing.
fn with_a_gate(mut standing: Standing) -> Standing {
    let mut gate = standing.plan.bolts[0].clone();
    gate.bolt = GATE.to_owned();
    gate.name = "the-gate-is-open".to_owned();
    gate.goal = "The gate is open.".to_owned();
    standing.plan.enqueue(&gate);
    standing.plan.bolts.push(gate);
    standing
}

fn read(standing: &Standing) -> Proposed {
    let last = standing.proposal(PROPOSAL).unwrap().last_change();
    standing.proposed(PROPOSAL, last).unwrap()
}

/// Changes the proposal of `standing` by `changes`, each taken by the rules.
fn change(standing: &mut Standing, changes: impl IntoIterator<Item = Change>) {
    for (number, change) in (1..).zip(changes) {
        let act = Act::Change(ChangeProposal {
            by_member: false,
            proposal: PROPOSAL.to_owned(),
            number,
            change,
            proposal_hash: proposal_hash(standing, PROPOSAL).unwrap(),
        });
        judge(standing, &act).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    }
}

/// Answers the proposal of `standing` with a yes to all of it.
fn approve(standing: &mut Standing) {
    let changes = standing.proposal(PROPOSAL).unwrap().last_change();
    let yes = Act::Answer(AnswerProposal {
        proposal: PROPOSAL.to_owned(),
        answer: rollway_rules::act::Answer::Approved,
        changes,
        units: standing.yes_units(PROPOSAL, changes).unwrap(),
        proposal_hash: proposal_hash(standing, PROPOSAL).unwrap(),
    });
    judge(standing, &yes).unwrap_or_else(|refusal| panic!("{refusal:?}"));
}

fn unit<'a>(proposed: &'a Proposed, id: &str) -> &'a UnitChange {
    proposed.unit_change(id).unwrap()
}

fn bolt<'a>(proposed: &'a Proposed, id: &str) -> &'a BoltChange {
    let mut bolts = proposed.bolt_changes.iter();
    bolts.find(|bolt| bolt.bolt == id).unwrap()
}

/// The bolt is changed and gets 4 more points, 3 of the new unit and 1 that
/// the changed one gained, with nothing off for the dropped one; the changed
/// unit gives its words and points before; and the two units in work stay,
/// without the merged one and the one dropped before.
#[test]
fn a_bolt_in_work_gets_more_less_and_other_work() {
    let proposed = read(&standing());
    let [guide] = &proposed.bolt_changes[..] else {
        panic!("{:?}", proposed.bolt_changes);
    };
    assert_eq!(guide.is, BoltIs::Changed);
    assert_eq!(guide.more_points, Some(4));
    assert_eq!(guide.was.as_ref().unwrap().goal, guide.goal);
    let stays = guide.stays.as_ref().unwrap();
    let stays: Vec<_> = stays.iter().map(|unit| unit.id.as_str()).collect();
    assert_eq!(stays, [OPENS, PRINTS]);

    let lists = unit(&proposed, LISTS);
    assert_eq!(lists.is, UnitIs::Changed);
    let was = lists.was.as_ref().unwrap();
    assert_eq!(was.words, "The guide shows five plants, by name.");
    assert_eq!((was.points, was.bolt.as_deref()), (2, Some(GUIDE)));
    assert_eq!(lists.from, None);
    let page = unit(&proposed, PAGE);
    assert_eq!((page.is, &page.was), (UnitIs::New, &None));
    let sign = unit(&proposed, SIGN);
    assert_eq!(sign.is, UnitIs::Dropped);
    assert_eq!(sign.was.as_ref().unwrap().name, "a-sign-names-each-plant");
}

/// After the yes the reading is as it was before it, and stays so while the
/// plan goes on: a unit that stayed merges, another joins the bolt and the
/// changed one gets new words.
#[test]
fn a_yes_leaves_what_the_plan_changed_as_it_was() {
    let mut standing = standing();
    let before = read(&standing);
    approve(&mut standing);
    assert_eq!(read(&standing), before);

    let mut later = standing.plan.unit(PRINTS).unwrap().clone();
    later.id = "a0000000000000000000000000000008".to_owned();
    later.name = "a-later-unit".to_owned();
    standing.plan.units.push(later);
    standing.plan.unit_mut(OPENS).unwrap().state = UnitState::Merged;
    standing.plan.unit_mut(LISTS).unwrap().words = "Newer words.".to_owned();
    assert_eq!(read(&standing), before);
}

/// An answered proposal of a standing written before the rules kept what it
/// found: the reading says how no unit was, and never gives the plan of now as
/// the plan before, nor a part of the points as all of them.
#[test]
fn an_old_answered_proposal_says_nothing_of_before() {
    let mut standing = standing();
    approve(&mut standing);
    standing.proposals[0].found = None;
    let proposed = read(&standing);
    assert!(proposed.unit_changes.iter().all(|unit| unit.was.is_none()));
    let guide = bolt(&proposed, GUIDE);
    assert_eq!((guide.more_points, &guide.was), (None, &None));
    assert_eq!(guide.stays, None);
}

/// A unit moved to another bolt is changed, and gives the bolt that it came
/// from by its name before a new name; both bolts are changed. Its points count
/// in the bolt that it goes to, and the one that it left names that bolt. After
/// the yes it is the same.
#[test]
fn a_moved_unit_is_changed_and_says_where_it_came_from() {
    let mut standing = with_a_gate(standing());
    let moved = Change::Move {
        unit: PRINTS.to_owned(),
        bolt: Some(GATE.to_owned()),
    };
    let renamed = Change::RenameBolt {
        bolt: GUIDE.to_owned(),
        name: "the-garden-has-a-book".to_owned(),
    };
    change(&mut standing, [moved, renamed]);
    let proposed = read(&standing);
    let prints = unit(&proposed, PRINTS);
    assert_eq!(prints.is, UnitIs::Changed);
    let from = prints.from.as_ref().unwrap();
    assert_eq!(from.bolt.as_deref(), Some(GUIDE));
    assert_eq!(from.name.as_deref(), Some("the-garden-has-a-guide"));
    let (guide, gate) = (bolt(&proposed, GUIDE), bolt(&proposed, GATE));
    assert_eq!(guide.name, "the-garden-has-a-book");
    assert_eq!(guide.was.as_ref().unwrap().name, "the-garden-has-a-guide");
    assert_eq!(guide.stays.as_ref().unwrap().len(), 1);
    assert_eq!(guide.more_points, Some(4));
    let [to] = &guide.moves[..] else {
        panic!("{:?}", guide.moves);
    };
    assert_eq!(to.name.as_deref(), Some("the-gate-is-open"));
    assert_eq!(
        (to.bolt.as_deref(), &to.units[..]),
        (Some(GATE), &[PRINTS.to_owned()][..])
    );
    assert_eq!((gate.is, gate.more_points), (BoltIs::Changed, Some(1)));
    assert_eq!(gate.moves, []);
    approve(&mut standing);
    assert_eq!(read(&standing), proposed);
}

/// A bolt whose only touched unit moves away is there, changed; one that the
/// proposal names and does nothing to is only named.
#[test]
fn a_bolt_left_by_a_unit_is_changed_and_one_only_named_is_not() {
    let mut standing = with_a_gate(standing());
    standing.proposals[0].units.clear();
    let moved = Change::Move {
        unit: PRINTS.to_owned(),
        bolt: None,
    };
    let same = Change::RenameBolt {
        bolt: GATE.to_owned(),
        name: "the-gate-is-open".to_owned(),
    };
    change(&mut standing, [moved, same]);
    let proposed = read(&standing);
    let guide = bolt(&proposed, GUIDE);
    assert_eq!((guide.is, guide.more_points), (BoltIs::Changed, None));
    assert_eq!((&guide.moves[0].bolt, &guide.moves[0].name), (&None, &None));
    assert_eq!(bolt(&proposed, GATE).is, BoltIs::Named);
}

/// A bolt whose units are only dropped, or changed with no more points, gets
/// none: the reading gives no number, and never 0.
#[test]
fn a_bolt_that_gets_no_points_says_none() {
    let mut standing = standing();
    let units = &mut standing.proposals[0].units;
    units.retain(|unit| unit.id != PAGE);
    units.iter_mut().for_each(|unit| unit.points = 1);
    assert_eq!(bolt(&read(&standing), GUIDE).more_points, None);
}

/// Why a unit is dropped: nothing where nothing says it; the rule that
/// replaced its own by what Boom says; and with no word of Boom's, the newer
/// version of its rule that the proposal gives to a unit that it adds, and
/// never one that a unit held already.
#[test]
fn why_a_unit_is_dropped_is_said_only_where_code_can() {
    let mut standing = standing();
    let sign_rule = "a-sign-names-each-plant@333333333333";
    assert_eq!(unit(&read(&standing), SIGN).why, None);

    let by = |by: &str| Replaced {
        claim: sign_rule.to_owned(),
        by: by.to_owned(),
    };
    let told = [by("each-plant-has-a-page@444444444444")];
    let proposed = standing.proposed_with(PROPOSAL, 0, &told).unwrap();
    assert_eq!(unit(&proposed, SIGN).why.as_ref(), Some(&told[0]));
    assert_eq!(unit(&proposed, LISTS).why, None);

    let other = "a-sign-names-each-plant@666666666666";
    let units = &mut standing.proposals[0].units;
    let lists = units.iter_mut().find(|unit| unit.id == LISTS).unwrap();
    lists.claims.push(other.to_owned());
    assert_eq!(unit(&read(&standing), SIGN).why, Some(by(other)));
    let held = standing.plan.unit_mut(LISTS).unwrap();
    held.claims.push(other.to_owned());
    assert_eq!(unit(&read(&standing), SIGN).why, None);
}

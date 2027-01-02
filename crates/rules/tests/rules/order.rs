//! The one order of the work of all repositories: what a member approved
//! first starts first, and lands first, whatever its repository is named and
//! whenever it was drafted. One seat takes the first thing that is due.

use rollway_rules::{
    due, judge_at, turns, Act, BoltPlace, BoltStage, Due, InOrder, Standing, UnitState,
};
use serde_json::{json, Value};

use crate::acts::{self, id, AT};

/// Two repositories, the first of the alphabet and the last.
const FIRST: &str = "acme/atlas";
const LAST: &str = "acme/zephyr";

/// The unit `n` of `repository`, in the bolt `bolt` or in none.
fn unit(n: u8, repository: &str, bolt: Option<u8>) -> Value {
    json!({
        "does": "add", "id": id(n), "repository": repository, "bolt": bolt.map(id),
        "name": format!("unit-{n}"), "kind": "change", "words": "Do it.", "points": 3,
        "claims": [], "waits": [],
    })
}

/// The new bolt `n` of `repository`.
fn bolt(n: u8, repository: &str) -> Value {
    json!({
        "bolt": id(n), "repository": repository, "name": format!("bolt-{n}"),
        "goal": "A goal.", "new": true,
    })
}

/// A store's events so far, folded by their numbers.
#[derive(Default)]
struct Store {
    standing: Standing,
    number: u64,
}

impl Store {
    fn takes(&mut self, name: &str, args: Value) {
        self.number += 1;
        let act = Act::from_event(name, args).unwrap();
        judge_at(&mut self.standing, &act, self.number)
            .unwrap_or_else(|refusal| panic!("{name}: {}", refusal.words));
    }

    /// The proposal `n` of `bolts` and `units`, which waits.
    fn proposed(&mut self, n: u8, repositories: &[&str], bolts: &[Value], units: &[Value]) {
        let args = json!({
            "proposal": id(n), "repositories": repositories, "place": null, "point": 0,
            "reasons": [], "bolts": bolts, "units": units, "no_work": [],
            "milestones": {"new": [], "places": []}, "at": AT,
        });
        self.takes("v1.ProposalMade", args);
    }

    /// The yes to the proposal `n`.
    fn approved(&mut self, n: u8) {
        let own = json!({
            "proposal": id(n), "answer": "approved", "changes": 0,
            "units": self.standing.yes_units(&id(n), 0).unwrap(), "notes": "", "at": AT,
        });
        let yes = acts::act(&self.standing, "ProposalAnswered", own);
        self.takes("v1.ProposalAnswered", yes);
    }

    /// The yes to the part of no owner of the proposal `n` for `units` alone.
    fn approved_some(&mut self, n: u8, units: &[u8]) {
        let mut yes = acts::part_answered(&self.standing, n, None, "approved");
        let units: Vec<String> = units.iter().map(|unit| id(*unit)).collect();
        let named = yes["units"].as_array_mut().unwrap();
        named.retain(|named| units.iter().any(|unit| named["unit"] == *unit));
        self.takes("v1.ProposalPartAnswered", yes);
    }

    /// A member's move of the bolt `n` to the head of its line.
    fn moved_first(&mut self, n: u8) {
        let own = json!({"bolt": id(n), "to": {"at": "first"}, "place": null, "at": AT});
        let mut moved = acts::act(&self.standing, "BoltMoved", own);
        moved["signature"] = json!("signed");
        self.takes("v1.BoltMoved", moved);
    }

    /// The ids of the open bolts and of the units with no bolt, in order.
    fn order(&self) -> Vec<String> {
        let order = self.standing.in_order().into_iter();
        order
            .map(|each| match each {
                InOrder::Bolt(bolt) => bolt.bolt.clone(),
                InOrder::Unit(unit) => unit.id.clone(),
            })
            .collect()
    }

    fn turns(&self) -> Vec<String> {
        let turns = turns(&self.standing).into_iter();
        turns.map(|unit| unit.id.clone()).collect()
    }
}

fn ids(of: &[u8]) -> Vec<String> {
    of.iter().map(|n| id(*n)).collect()
}

/// A bolt of one unit in each of two repositories. The one of the
/// repository that the alphabet gives first was drafted first too, and
/// approved last.
fn two_repositories() -> Store {
    let mut store = Store::default();
    store.proposed(
        0xa1,
        &[FIRST],
        &[bolt(0xb1, FIRST)],
        &[unit(0xc1, FIRST, Some(0xb1))],
    );
    store.proposed(
        0xa2,
        &[LAST],
        &[bolt(0xb2, LAST)],
        &[unit(0xc2, LAST, Some(0xb2))],
    );
    store.approved(0xa2);
    store.approved(0xa1);
    store
}

fn standing_at(stage: BoltStage) -> [BoltPlace; 2] {
    [0xb1, 0xb2].map(|n| BoltPlace {
        bolt: id(n),
        stage,
        head_commit: None,
    })
}

#[test]
fn the_repository_approved_first_starts_first() {
    let store = two_repositories();
    assert_eq!(store.turns(), ids(&[0xc2, 0xc1]));
    let bolts = [Due::StartBolt(id(0xb2)), Due::StartBolt(id(0xb1))];
    assert_eq!(due(&store.standing, &[]), bolts);
    let units = [Due::StartUnit(id(0xc2)), Due::StartUnit(id(0xc1))];
    let places = standing_at(BoltStage::BranchCreated);
    assert_eq!(due(&store.standing, &places), units);
    let held = [FIRST, LAST].into();
    assert_eq!(store.standing.repositories_in_order(&held), [LAST, FIRST]);
}

#[test]
fn the_landing_approved_first_is_asked_for_first() {
    let mut store = two_repositories();
    for unit in &mut store.standing.plan.units {
        unit.state = UnitState::Merged;
    }
    let asks = [Due::RequestMerge(id(0xb2)), Due::RequestMerge(id(0xb1))];
    let places = standing_at(BoltStage::BranchCreated);
    assert_eq!(due(&store.standing, &places), asks);
}

/// A unit with no bolt stands by its own yes, between the bolts of its own
/// repository and of another.
#[test]
fn a_unit_with_no_bolt_stands_by_its_own_yes() {
    let mut store = Store::default();
    store.proposed(
        0xa1,
        &[FIRST],
        &[bolt(0xb1, FIRST)],
        &[unit(0xc1, FIRST, Some(0xb1))],
    );
    store.approved(0xa1);
    store.proposed(0xa2, &[LAST], &[], &[unit(0xc2, LAST, None)]);
    store.approved(0xa2);
    store.proposed(
        0xa3,
        &[FIRST],
        &[bolt(0xb3, FIRST)],
        &[unit(0xc3, FIRST, Some(0xb3))],
    );
    store.approved(0xa3);
    assert_eq!(store.order(), ids(&[0xb1, 0xc2, 0xb3]));
    assert_eq!(store.turns(), ids(&[0xc1, 0xc2, 0xc3]));
}

/// One yes over two repositories: the proposal's order of them stands, and
/// in each a bolt goes before a unit with none, as the line has it.
#[test]
fn one_yes_keeps_the_order_of_its_proposal() {
    let mut store = Store::default();
    store.proposed(
        0xa1,
        &[LAST, FIRST],
        &[bolt(0xb1, FIRST), bolt(0xb2, LAST)],
        &[
            unit(0xc1, FIRST, Some(0xb1)),
            unit(0xc2, LAST, Some(0xb2)),
            unit(0xc3, LAST, None),
        ],
    );
    store.approved(0xa1);
    assert_eq!(store.order(), ids(&[0xb2, 0xc3, 0xb1]));
}

/// A bolt that a member moved to the head of its line takes the place of the
/// one that stood there, and the bolt of the other repository keeps its own.
#[test]
fn a_moved_bolt_changes_nothing_for_another_repository() {
    let mut store = Store::default();
    for (n, repository) in [(1, FIRST), (2, LAST), (3, FIRST)] {
        let (proposal, made) = (0xa0 + n, 0xb0 + n);
        let units = [unit(0xc0 + n, repository, Some(made))];
        store.proposed(proposal, &[repository], &[bolt(made, repository)], &units);
        store.approved(proposal);
    }
    assert_eq!(store.order(), ids(&[0xb1, 0xb2, 0xb3]));
    store.moved_first(0xb3);
    assert_eq!(store.order(), ids(&[0xb3, 0xb2, 0xb1]));
}

/// Of a standing that holds no number, as one of an older build, the
/// repositories stand as the approved proposals name them, and what a yes that
/// is only tried out puts in comes after all that has a number.
#[test]
fn what_has_no_number_comes_last() {
    let mut store = two_repositories();
    for bolt in &mut store.standing.plan.bolts {
        if bolt.bolt == id(0xb2) {
            bolt.entered_event = 0;
        }
    }
    assert_eq!(store.order(), ids(&[0xb1, 0xb2]));
    for bolt in &mut store.standing.plan.bolts {
        bolt.entered_event = 0;
    }
    assert_eq!(store.order(), ids(&[0xb1, 0xb2]));
}

/// Two yeses of one proposal: what the first made work comes first, whatever the order
/// of the proposal, and a yes for both has the order in which the proposal names their
/// repositories, while a third bolt of it waits.
#[test]
fn two_yeses_of_one_proposal() {
    let waiting = || {
        let mut store = Store::default();
        store.proposed(
            0xa1,
            &[LAST, FIRST],
            &[bolt(0xb1, FIRST), bolt(0xb2, LAST), bolt(0xb3, LAST)],
            &[
                unit(1, FIRST, Some(0xb1)),
                unit(2, LAST, Some(0xb2)),
                unit(3, LAST, Some(0xb3)),
            ],
        );
        store
    };
    let mut in_turn = waiting();
    in_turn.approved_some(0xa1, &[1]);
    in_turn.approved_some(0xa1, &[2]);
    assert_eq!(in_turn.order(), [id(0xb1), id(0xb2)]);
    let mut at_once = waiting();
    at_once.approved_some(0xa1, &[1, 2]);
    assert_eq!(at_once.order(), [id(0xb2), id(0xb1)]);
}

//! What came into a waiting proposal since it was made: the mark of each
//! unit, and the units taken out, by who made each change.
//!
//! Each case of `tests/since/` is a standing and the signed changes,
//! `{ "standing", "signed" }`, read by the JSON form, and its snapshot under
//! `snapshots/` holds the text, or `error: ` and the words
//! (wrong-input-is-one-table-of-cases-for-each-input). A string is given as it
//! is, so that a case can hold text that is no JSON. The WebAssembly module's
//! `since_made` is held to the same snapshots in bun
//! (tests/wasm/cases.test.mjs).

use std::collections::BTreeMap;

use rollway_rules::act::{ChangeProposal, Propose};
use rollway_rules::signed::proposal_hash;
use rollway_rules::since::{since_made, Since, SinceMade};
use rollway_rules::{
    judge, Act, Change, Does, NewUnit, Offered, ProposedBolt, ProposedUnit, Standing, Unit,
    UnitState, Wait,
};
use serde_json::Value;

const ROLLWAY: &str = "boomdrivedev/rollway";
const PROPOSAL: &str = "e0000000000000000000000000000001";

/// The unit `name` in no bolt, whose id is `id`.
fn unit(id: &str, name: &str, waits: &[&str]) -> NewUnit {
    NewUnit {
        id: id.to_owned(),
        repository: ROLLWAY.to_owned(),
        bolt: None,
        name: name.to_owned(),
        kind: "flume/chore".to_owned(),
        words: format!("The words of {name}."),
        points: 3,
        claims: Vec::new(),
        waits: waits.iter().map(|wait| Wait::merged(*wait)).collect(),
    }
}

/// `unit` with other words.
fn reworded(unit: NewUnit) -> Change {
    Change::Add {
        unit: NewUnit {
            words: "Other words.".to_owned(),
            ..unit
        },
    }
}

fn drop(unit: &str) -> Change {
    Change::Drop {
        unit: unit.to_owned(),
    }
}

fn points(unit: &str, points: u32) -> Change {
    Change::Points {
        unit: unit.to_owned(),
        points,
    }
}

fn waits(unit: &str, waits: &[&str]) -> Change {
    Change::Waits {
        unit: unit.to_owned(),
        waits: waits.iter().map(|wait| Wait::merged(*wait)).collect(),
    }
}

/// What came into the proposal that adds `made` over a plan of the queued
/// units `queued`, after `changes`, each with whether a member signed it.
fn since(queued: &[NewUnit], made: &[NewUnit], changes: Vec<(bool, Change)>) -> Since {
    let mut standing = Standing::default();
    let queued = queued.iter();
    standing.plan.units = queued
        .map(|unit| Unit::made(unit, UnitState::Queued))
        .collect();
    let made = made.iter().map(|unit| ProposedUnit::of(unit, Does::Add));
    let propose = Act::Propose(Propose {
        proposal: PROPOSAL.to_owned(),
        repositories: vec![ROLLWAY.to_owned()],
        point: 0,
        no_work: Vec::new(),
        milestones: Offered::default(),
        bolts: Vec::new(),
        units: made.collect(),
    });
    judge(&mut standing, &propose).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let mut signed = Vec::new();
    for (number, (is_signed, change)) in (1..).zip(changes) {
        let act = Act::Change(ChangeProposal {
            proposal: PROPOSAL.to_owned(),
            proposal_hash: proposal_hash(&standing, PROPOSAL).unwrap(),
            number,
            change,
            by_member: is_signed,
        });
        judge(&mut standing, &act).unwrap_or_else(|refusal| panic!("{act:?}: {refusal:?}"));
        if is_signed {
            signed.push(number);
        }
    }
    since_made(&standing, PROPOSAL, &signed)
}

/// Each mark, by the unit's id.
fn marks(of: &[(&str, SinceMade)]) -> BTreeMap<String, SinceMade> {
    of.iter()
        .map(|(id, mark)| ((*id).to_owned(), *mark))
        .collect()
}

/// The ids of the units taken out.
fn gone(since: &Since) -> Vec<&str> {
    since
        .taken_out
        .iter()
        .map(|unit| unit.id.as_str())
        .collect()
}

/// A member's points give no mark, and take none away: neither from a unit
/// that a draft reworded nor from one that it added. A unit that a member
/// adds has no mark, and one that they drop is not named as taken out.
#[test]
fn each_mark_of_a_draft_and_a_member() {
    let made = ["a1", "a2", "a3", "a4"].map(|id| unit(id, &format!("unit-{id}"), &[]));
    let since = since(
        &[],
        &made,
        vec![
            (true, points("a1", 5)),
            (false, drop("a2")),
            (false, drop("a3")),
            (false, reworded(made[1].clone())),
            (
                false,
                Change::Add {
                    unit: unit("a5", "a-fifth", &[]),
                },
            ),
            (true, points("a2", 8)),
            (true, points("a5", 8)),
            (
                true,
                Change::Add {
                    unit: unit("a6", "a-members", &[]),
                },
            ),
            (true, drop("a4")),
        ],
    );
    let expected = [("a2", SinceMade::Changed), ("a5", SinceMade::Added)];
    assert_eq!(since.marks, marks(&expected));
    assert_eq!(gone(&since), ["a3"]);
}

#[test]
fn a_wait_taken_off_and_put_back_gives_no_mark() {
    let made = [unit("a1", "first", &[]), unit("a2", "second", &["a1"])];
    let since = since(
        &[],
        &made,
        vec![
            (false, waits("a2", &[])),
            (false, drop("a1")),
            (false, reworded(made[0].clone())),
            (false, waits("a2", &["a1"])),
        ],
    );
    assert_eq!(since.marks, marks(&[("a1", SinceMade::Changed)]));
    assert_eq!(gone(&since), Vec::<&str>::new());
}

/// A planning run writes a unit again under a new id. The one that the
/// proposal held as made is changed, and the one that came since is added.
#[test]
fn a_unit_added_again_under_a_new_id_is_changed() {
    let made = [unit("a1", "first", &[])];
    let since = since(
        &[],
        &made,
        vec![
            (
                false,
                Change::Add {
                    unit: unit("a2", "second", &[]),
                },
            ),
            (true, points("a1", 5)),
            (false, drop("a1")),
            (false, reworded(unit("c1", "first", &[]))),
            (false, drop("a2")),
            (false, reworded(unit("c2", "second", &[]))),
        ],
    );
    let expected = [("c1", SinceMade::Changed), ("c2", SinceMade::Added)];
    assert_eq!(since.marks, marks(&expected));
    assert_eq!(gone(&since), Vec::<&str>::new());
}

/// A unit of the plan is changed where an agent's change gives it other
/// points or drops it, and not where a member's does or where it stays as the
/// plan holds it.
#[test]
fn a_unit_of_the_plan_that_an_agent_changes() {
    let queued = ["a1", "a2", "a3", "a4"].map(|id| unit(id, &format!("unit-{id}"), &[]));
    let since = since(
        &queued,
        &[],
        vec![
            (false, points("a1", 5)),
            (false, drop("a2")),
            (false, points("a3", 3)),
            (true, points("a4", 5)),
        ],
    );
    let expected = [("a1", SinceMade::Changed), ("a2", SinceMade::Changed)];
    assert_eq!(since.marks, marks(&expected));
    assert_eq!(gone(&since), Vec::<&str>::new());
}

/// A unit that came since and was reworded, in the same run and in a later
/// one, is added. One that came and went in one run is not named.
#[test]
fn a_unit_that_came_and_was_reworded_is_added() {
    let came = unit("a2", "second", &[]);
    let since = since(
        &[],
        &[unit("a1", "first", &[])],
        vec![
            (false, Change::Add { unit: came.clone() }),
            (false, drop("a2")),
            (false, reworded(came.clone())),
            (
                false,
                Change::Add {
                    unit: unit("a3", "third", &[]),
                },
            ),
            (false, drop("a3")),
            (true, points("a1", 5)),
            (false, drop("a2")),
            (false, Change::Add { unit: came }),
        ],
    );
    assert_eq!(since.marks, marks(&[("a2", SinceMade::Added)]));
    assert_eq!(gone(&since), Vec::<&str>::new());
}

/// A unit that a draft takes out, gives again and takes out again, with a
/// member's change between each, is named once.
#[test]
fn a_unit_taken_out_twice_is_named_once() {
    let made = [unit("a1", "first", &[]), unit("a2", "second", &[])];
    let since = since(
        &[],
        &made,
        vec![
            (false, drop("a2")),
            (true, points("a1", 5)),
            (false, reworded(made[1].clone())),
            (true, points("a1", 8)),
            (false, drop("a2")),
        ],
    );
    assert_eq!(since.marks, marks(&[]));
    assert_eq!(gone(&since), ["a2"]);
    assert_eq!(since.taken_out[0].words, "Other words.");
}

/// Of three new bolts, the one whose one unit was taken out is named, and
/// neither the one that still holds a unit nor the one that never held any.
#[test]
fn a_new_bolt_that_taken_out_units_left_empty() {
    let bolt = |id: &str| ProposedBolt {
        bolt: id.to_owned(),
        repository: ROLLWAY.to_owned(),
        name: format!("bolt-{id}"),
        goal: format!("The goal of {id}."),
        new: true,
    };
    let unit_in = |id: &str, bolt: &str| {
        let unit = NewUnit {
            bolt: Some(bolt.to_owned()),
            ..unit(id, &format!("unit-{id}"), &[])
        };
        ProposedUnit::of(&unit, Does::Add)
    };
    let since = Since {
        taken_out: vec![unit_in("a1", "b1"), unit_in("a2", "b2")],
        ..Since::default()
    };
    let bolts = ["b1", "b2", "b3"].map(bolt);
    assert_eq!(since.emptied_bolts(&bolts, &[unit_in("a3", "b2")]), ["b1"]);
}

/// The text that a case gives the JSON form for `value`: a string as it is,
/// and any other value as its JSON.
fn text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        value => value.to_string(),
    }
}

#[test]
fn each_case_reads_as_its_snapshot() {
    insta::glob!("../since", "*.json", |path| {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let read = rollway_rules::since_made_json(&text(&case["standing"]), &text(&case["signed"]));
        insta::assert_snapshot!(read.unwrap_or_else(|words| format!("error: {words}")));
    });
}

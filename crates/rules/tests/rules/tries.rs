//! How the plan's work ends, and the answers that work which came back
//! waits for (a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged;
//! a-unit-that-came-back-is-tried-again-or-dropped): one test for each end,
//! by the rules alone, over a bolt of three units, of which `second` waits
//! for `first`, and `third` for `second`. The bolt's own launch ends and is
//! answered in the same way, by a member alone.

use std::collections::BTreeMap;

use rollway_rules::act::{Answer, Work, WorkType};
use rollway_rules::records::{
    canceled_launches, ended_unit, End, Fact, Launched, OfLaunch, Places, Record, Started, UnitEnd,
};
use rollway_rules::signed::{made, Maker, ReadUpTo};
use rollway_rules::{
    due, judge, launch_id, turns, unit_brief, Act, AmendedTry, BoltPlace, BoltStage, BoltState,
    Due, Given, GoesOn, Newest, Refusal, Rule, Standing, TryEnd, Unit, UnitState,
};
use serde_json::{json, Value};

const DRIVE: &str = "local";
const HEAD: &str = "4e1f0a29c0de4e1f0a29c0de4e1f0a29c0de4e1f";
const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";
const AT: &str = "2026-12-12T10:00:00Z";

fn id(n: u8) -> String {
    format!("{n:032x}")
}

const BOLT: u8 = 0xb1;
const FIRST: u8 = 0xc1;
const SECOND: u8 = 0xc2;
const THIRD: u8 = 0xc3;

/// A wait for the unit `n` to merge.
fn merged(n: u8) -> Value {
    json!({"type": "merged", "unit": id(n)})
}

/// The plan of the bolt with its three units, queued.
fn planned() -> Standing {
    let unit = |n: u8, name: &str, waits: &[u8]| {
        json!({
            "id": id(n), "repository": "acme/atlas", "bolt": id(BOLT), "name": name,
            "kind": "change", "words": format!("Do {name}."), "points": 3, "claims": [],
            "waits": waits.iter().map(|wait| merged(*wait)).collect::<Vec<_>>(), "state": "queued",
        })
    };
    let standing = json!({
        "plan": {
            "bolts": [{
                "bolt": id(BOLT), "repository": "acme/atlas", "name": "greeting",
                "goal": "A goal.", "state": "open",
            }],
            "units": [
                unit(FIRST, "first", &[]),
                unit(SECOND, "second", &[FIRST]),
                unit(THIRD, "third", &[SECOND]),
            ],
            "lines": {"acme/atlas": [id(BOLT)]},
        },
        "proposals": [],
    });
    serde_json::from_value(standing).unwrap()
}

fn unit(n: u8) -> Work {
    Work {
        id: id(n),
        kind: WorkType::Unit,
    }
}

fn takes(standing: &mut Standing, name: &str, args: Value) {
    let act = Act::from_event(name, args).unwrap();
    judge(standing, &act).unwrap_or_else(|refusal| panic!("{name}: {}", refusal.words));
}

/// The rule that refuses the event, which then changes nothing.
fn refuses(standing: &Standing, name: &str, args: Value) -> Rule {
    refusal(standing, name, args).rule
}

/// The refusal of the event, which then changes nothing.
fn refusal(standing: &Standing, name: &str, args: Value) -> Refusal {
    let mut after = standing.clone();
    let refusal = judge(&mut after, &Act::from_event(name, args).unwrap()).unwrap_err();
    assert_eq!(&after, standing);
    refusal
}

fn start(standing: &mut Standing, n: u8) {
    takes(standing, "v1.UnitStarted", json!({"unit": id(n)}));
}

/// The end `outcome` of the try number `attempt` of the unit `n`.
fn end(n: u8, attempt: usize, outcome: &str) -> Value {
    json!({
        "work": unit(n), "launch": launch_id(DRIVE, WorkType::Unit, &id(n), attempt),
        "outcome": outcome, "words": format!("It ended {outcome}."), "head": HEAD,
        "branch": null, "revision": null, "seq": 9, "at": AT,
    })
}

fn retry(n: u8, attempt: usize, words: Option<&str>) -> Value {
    json!({
        "work": unit(n), "launch": launch_id(DRIVE, WorkType::Unit, &id(n), attempt),
        "words": words, "member": null, "place": PLACE, "request_number": null, "at": AT,
    })
}

fn maker() -> Maker {
    Maker {
        drive: DRIVE.to_owned(),
        read_up_to: ReadUpTo {
            number: 0,
            head: "0".repeat(64),
        },
        signers_last_act: None,
    }
}

/// The removal of `work`, as the rules make it, which answers `launch`.
fn removal(standing: &Standing, work: &Work, launch: Option<String>) -> Value {
    let own = json!({"work": work, "launch": launch, "at": AT});
    made(standing, "WorkRemoved", own, &maker()).unwrap()
}

/// The plan with `first` ended by `outcome` in its first try.
fn ended(outcome: &str) -> Standing {
    let mut standing = planned();
    start(&mut standing, FIRST);
    takes(
        &mut standing,
        "v1.WorkAttemptFinished",
        end(FIRST, 1, outcome),
    );
    standing
}

fn states(standing: &Standing) -> Vec<UnitState> {
    standing.plan.units.iter().map(|unit| unit.state).collect()
}

/// What is due while the bolt's branch stands and nobody asked for its merge.
fn next(standing: &Standing) -> Vec<Due> {
    let place = BoltPlace {
        bolt: id(BOLT),
        stage: BoltStage::BranchCreated,
        head_commit: None,
    };
    due(standing, &[place])
}

/// How the end `outcome` of flume ends the unit that runs in its place.
fn read(outcome: &str, commit: Option<&str>) -> String {
    let standing = planned();
    let ran = Started {
        launch: None,
        place: Some(PLACE.to_owned()),
        branch: "bolt/greeting".to_owned(),
    };
    let started = BTreeMap::from([(id(FIRST), ran)]);
    let end = End {
        outcome: outcome.to_owned(),
        commit: commit.map(str::to_owned),
        ended_at: AT.to_owned(),
        reason: None,
        head: None,
    };
    let (unit, how) =
        ended_unit(&standing, &started, &[], &Places::default(), PLACE, &end).unwrap();
    assert_eq!(unit.name, "first");
    match how {
        UnitEnd::Merged { branch, commit } => format!("merged {commit} on {branch}"),
        how => format!("{how:?}"),
    }
}

/// `first` came back by `outcome`: it is not finished, nothing that waits
/// for it has its turn, its bolt stays open and is asked for no merge, and
/// no pass starts it again.
fn comes_back(outcome: &str, as_try: TryEnd) {
    let standing = ended(outcome);
    let queued = UnitState::Queued;
    assert_eq!(states(&standing), [UnitState::CameBack, queued, queued]);
    assert!(turns(&standing).is_empty());
    assert_eq!(next(&standing), []);
    let last = standing.came_back(&id(FIRST)).unwrap();
    assert_eq!(last.outcome, as_try);
    assert_eq!(last.words, Some(format!("It ended {outcome}.")));
    assert_eq!(last.head.as_deref(), Some(HEAD));
}

/// A bolt that landed all the same closes with the unit that came back in
/// it. No try of that unit has a branch to start from, and a member still
/// drops it.
#[test]
fn a_unit_that_came_back_in_a_bolt_that_landed() {
    let mut standing = ended("dropped");
    takes(&mut standing, "v1.BoltClosed", json!({"bolt": id(BOLT)}));
    assert_eq!(states(&standing)[0], UnitState::CameBack);
    let again = retry(FIRST, 1, None);
    assert_eq!(
        refuses(&standing, "v1.WorkRetryRequested", again),
        Rule::BoltNotOpen
    );
    let launch = launch_id(DRIVE, WorkType::Unit, &id(FIRST), 1);
    let whole = removal(&standing, &unit(FIRST), Some(launch));
    takes(&mut standing, "v1.WorkRemoved", whole);
    assert_eq!(states(&standing), [UnitState::Dropped; 3]);
    assert_eq!(standing.plan.bolts[0].state, BoltState::Closed);
}

#[test]
fn a_place_that_landed_merges_its_unit() {
    assert_eq!(
        read("landed", Some(HEAD)),
        format!("merged {HEAD} on bolt/greeting")
    );
    let standing = ended("landed");
    assert_eq!(states(&standing)[0], UnitState::Merged);
    assert_eq!(next(&standing), [Due::StartUnit(id(SECOND))]);
}

#[test]
fn a_place_with_nothing_left_to_do_merges_its_unit() {
    assert_eq!(read("done", None), "Done");
    let standing = ended("done");
    assert_eq!(states(&standing)[0], UnitState::Merged);
    assert_eq!(next(&standing), [Due::StartUnit(id(SECOND))]);
}

#[test]
fn a_place_that_was_dropped_brings_its_unit_back() {
    assert_eq!(read("dropped", None), "CameBack(Dropped)");
    comes_back("dropped", TryEnd::Dropped);
}

#[test]
fn a_place_that_was_refused_brings_its_unit_back() {
    assert_eq!(read("refused", None), "CameBack(Refused)");
    comes_back("refused", TryEnd::Refused);
}

#[test]
fn a_launch_that_was_canceled_brings_its_unit_back() {
    assert_eq!(read("canceled", None), "CameBack(Canceled)");
    comes_back("canceled", TryEnd::Canceled);
}

/// A launch that flume refused never started its unit, which comes back all
/// the same; one whose turn has not come had no launch.
#[test]
fn a_refused_launch_of_a_queued_unit() {
    let mut standing = planned();
    let event = "v1.WorkAttemptFinished";
    let early = end(SECOND, 1, "refused");
    assert_eq!(refuses(&standing, event, early), Rule::WaitNotMerged);
    takes(&mut standing, event, end(FIRST, 1, "refused"));
    assert_eq!(states(&standing)[0], UnitState::CameBack);
}

/// A retry queues the unit for another launch, whose brief says how the try
/// before ended and what the retry asks. It answers one end, once.
#[test]
fn a_unit_tried_again() {
    let mut standing = ended("dropped");
    let event = "v1.WorkRetryRequested";
    let another = retry(FIRST, 2, None);
    assert_eq!(refuses(&standing, event, another), Rule::LaunchNotLast);
    takes(&mut standing, event, retry(FIRST, 1, Some("Read the log.")));
    assert_eq!(next(&standing), [Due::StartUnit(id(FIRST))]);
    let brief = unit_brief(&standing, &standing.plan.units[0], "local", None);
    assert!(brief.contains("its place was dropped"), "{brief}");
    assert!(brief.ends_with("\n\n> Read the log."), "{brief}");
    for words in [PLACE, "Nobody approved them"] {
        assert!(brief.contains(words), "{brief}");
    }
    let twice = retry(FIRST, 1, None);
    assert_eq!(refuses(&standing, event, twice), Rule::UnitNotCameBack);

    start(&mut standing, FIRST);
    let event = "v1.WorkAttemptFinished";
    let first = end(FIRST, 1, "dropped");
    assert_eq!(refuses(&standing, event, first), Rule::LaunchNotLast);
    takes(&mut standing, event, end(FIRST, 2, "landed"));
    assert_eq!(states(&standing)[0], UnitState::Merged);
}

/// The place of an earlier try lands: its unit has merged, whether it waits
/// for an answer, waits for its next launch or runs in it.
#[test]
fn a_landing_of_an_earlier_try() {
    let back = ended("dropped");
    let mut queued = back.clone();
    takes(&mut queued, "v1.WorkRetryRequested", retry(FIRST, 1, None));
    let mut runs = queued.clone();
    start(&mut runs, FIRST);
    for mut standing in [back, queued, runs] {
        takes(&mut standing, "v1.UnitMerged", json!({"unit": id(FIRST)}));
        assert_eq!(states(&standing)[0], UnitState::Merged);
        let late = end(FIRST, 2, "dropped");
        let rule = refuses(&standing, "v1.WorkAttemptFinished", late);
        assert_eq!(rule, Rule::UnitNotStarted);
    }
}

/// A removal takes each queued unit that waits for the unit, through others
/// too, and is refused where it names others or where one changed since.
/// The bolt goes on where something of it merged.
#[test]
fn a_unit_dropped_with_what_waits_for_it() {
    let mut standing = ended("landed");
    start(&mut standing, SECOND);
    let event = "v1.WorkAttemptFinished";
    takes(&mut standing, event, end(SECOND, 1, "dropped"));
    assert_eq!(next(&standing), []);
    let launch = launch_id(DRIVE, WorkType::Unit, &id(SECOND), 1);
    let whole = removal(&standing, &unit(SECOND), Some(launch));
    assert_eq!(whole["dependents"], json!([id(THIRD)]));
    for (field, given, rule) in [
        ("dependents", json!([]), Rule::DependentsDiffer),
        ("work_hash", json!("0".repeat(64)), Rule::WorkChangedSince),
        ("launch", Value::Null, Rule::LaunchNotLast),
    ] {
        let mut other = whole.clone();
        other[field] = given;
        assert_eq!(refuses(&standing, "v1.WorkRemoved", other), rule, "{field}");
    }
    takes(&mut standing, "v1.WorkRemoved", whole);
    let dropped = UnitState::Dropped;
    assert_eq!(states(&standing), [UnitState::Merged, dropped, dropped]);
    assert_eq!(next(&standing), [Due::RequestMerge(id(BOLT))]);
}

/// A bolt that a removal leaves with nothing to do and nothing merged is
/// dropped too, and leaves its line.
#[test]
fn a_bolt_whose_units_were_all_dropped() {
    let mut standing = ended("dropped");
    let launch = launch_id(DRIVE, WorkType::Unit, &id(FIRST), 1);
    let whole = removal(&standing, &unit(FIRST), Some(launch));
    takes(&mut standing, "v1.WorkRemoved", whole);
    assert_eq!(states(&standing), [UnitState::Dropped; 3]);
    assert_eq!(standing.plan.bolts[0].state, BoltState::Dropped);
    assert!(standing.plan.lines.is_empty());
}

/// The plan once a yes to a later plan drops `units` and adds the unit
/// `added` to the bolt, where one is given: a whole yes, or, where it is
/// `by_part`, the yes to its one part.
fn dropped_by_a_plan(
    standing: Standing,
    units: &[u8],
    added: Option<u8>,
    by_part: bool,
) -> Standing {
    let dropped = units.iter().map(|n| touched("drop", *n, BOLT));
    let added = added.map(|n| touched("add", n, BOLT));
    by_a_plan(
        standing,
        &json!([]),
        dropped.chain(added).collect(),
        by_part,
    )
}

/// The unit `n` in `bolt`, as a proposal that `does` this to it gives it.
fn touched(does: &str, n: u8, bolt: u8) -> Value {
    json!({
        "does": does, "id": id(n), "repository": "acme/atlas", "bolt": id(bolt),
        "name": format!("unit-{n}"), "kind": "change", "words": "Do it.", "points": 3,
        "claims": [], "waits": [],
    })
}

/// The plan once a yes to a later plan of `bolts` and `units`, whole or by
/// its one part, is taken. What the rules say before it that it closes, and that
/// it leaves open for merged work alone, is what it then closes and leaves.
fn by_a_plan(mut standing: Standing, bolts: &Value, units: Vec<Value>, by_part: bool) -> Standing {
    let proposal = id(0xa1);
    takes(
        &mut standing,
        "v1.ProposalMade",
        json!({
            "proposal": proposal, "repositories": ["acme/atlas"], "place": null, "point": 0,
            "reasons": [{"why": "asked", "link": null}], "no_work": [], "milestones": {"new": [], "places": []}, "bolts": bolts, "units": units, "at": AT,
        }),
    );
    assert!(standing.plan.bolts[0].is_open());
    let mut own = json!({
        "proposal": proposal, "answer": "approved", "changes": 0,
        "units": standing.yes_units(&proposal, 0).unwrap(), "notes": "", "at": AT,
    });
    let act = if by_part {
        own["owner"] = Value::Null;
        "ProposalPartAnswered"
    } else {
        "ProposalAnswered"
    };
    let yes = made(&standing, act, own, &maker()).unwrap();
    let of_part = Given {
        answer: Answer::Approved,
        owner: None,
        units: None,
    };
    let said = [None, Some(&of_part)].map(|given| {
        let closes = standing.closes(&proposal, given).into_iter();
        closes.map(|closed| closed.bolt).collect::<Vec<String>>()
    });
    let stays = [None, Some(&of_part)].map(|given| {
        let stays = standing.stays_for_merged(&proposal, given).into_iter();
        stays.map(|stays| stays.bolt).collect::<Vec<String>>()
    });
    takes(&mut standing, &format!("v1.{act}"), yes);
    let of_bolt = |unit: &&Unit| unit.bolt == Some(id(BOLT)) && unit.state != UnitState::Dropped;
    let mut left = standing.plan.units.iter().filter(of_bolt).peekable();
    let is_kept = left.peek().is_some() && left.all(|unit| unit.state == UnitState::Merged);
    let kept: Vec<String> = is_kept.then(|| id(BOLT)).into_iter().collect();
    assert_eq!(stays, [kept.clone(), kept]);
    let closed = standing.plan.bolts[0].state == BoltState::Dropped;
    let closed: Vec<String> = closed.then(|| id(BOLT)).into_iter().collect();
    assert_eq!(said, [closed.clone(), closed]);
    standing
}

/// A bolt that a yes to a later plan leaves with nothing to do and nothing
/// merged is dropped at that yes, and nothing of it is due.
#[test]
fn a_bolt_whose_units_a_later_plan_dropped() {
    for by_part in [false, true] {
        let standing = dropped_by_a_plan(planned(), &[FIRST, SECOND, THIRD], None, by_part);
        assert_eq!(states(&standing), [UnitState::Dropped; 3]);
        assert_eq!(standing.plan.bolts[0].state, BoltState::Dropped);
        assert!(standing.plan.lines.is_empty());
        assert_eq!(next(&standing), []);
    }
}

/// A bolt stays open where a yes drops a unit of it and another is left to
/// do, has merged, or comes by the same yes.
#[test]
fn a_bolt_that_a_later_plan_drops_a_part_of() {
    let queued = dropped_by_a_plan(planned(), &[THIRD], None, false);
    let merged = dropped_by_a_plan(ended("landed"), &[SECOND, THIRD], None, false);
    let added = dropped_by_a_plan(planned(), &[FIRST, SECOND, THIRD], Some(0xc4), false);
    for standing in [&queued, &merged, &added] {
        assert_eq!(standing.plan.bolts[0].state, BoltState::Open);
        assert_eq!(standing.plan.lines["acme/atlas"], [id(BOLT)]);
    }
    assert_eq!(next(&merged), [Due::RequestMerge(id(BOLT))]);
}

/// The plan once a yes to a later plan moves `units` to a new bolt.
fn moved_by_a_plan(standing: Standing, units: &[u8], by_part: bool) -> Standing {
    let bolts = json!([{
        "bolt": id(OTHER), "repository": "acme/atlas", "name": "other",
        "goal": "The rest is done.", "new": true,
    }]);
    let moved = units.iter().map(|n| touched("move", *n, OTHER)).collect();
    by_a_plan(standing, &bolts, moved, by_part)
}

const OTHER: u8 = 0xb2;

/// A bolt whose last unit a yes moves to another bolt closes as dropped at
/// that yes, and only the other bolt stays in the line.
#[test]
fn a_bolt_whose_units_a_later_plan_moved() {
    for by_part in [false, true] {
        let standing = moved_by_a_plan(planned(), &[FIRST, SECOND, THIRD], by_part);
        assert_eq!(states(&standing), [UnitState::Queued; 3]);
        assert_eq!(standing.plan.bolts[0].state, BoltState::Dropped);
        assert_eq!(standing.plan.bolts[1].state, BoltState::Open);
        assert_eq!(standing.plan.lines["acme/atlas"], [id(OTHER)]);
    }
}

/// A bolt whose last units a yes moves to no bolt closes as dropped too, and
/// the units stay queued by themselves.
#[test]
fn a_bolt_whose_units_a_later_plan_moved_to_no_bolt() {
    for by_part in [false, true] {
        let alone = |n| {
            let mut unit = touched("move", n, BOLT);
            unit["bolt"] = Value::Null;
            unit
        };
        let moved = [FIRST, SECOND, THIRD].map(alone).to_vec();
        let standing = by_a_plan(planned(), &json!([]), moved, by_part);
        assert_eq!(states(&standing), [UnitState::Queued; 3]);
        assert!(standing.plan.units.iter().all(|unit| unit.bolt.is_none()));
        assert_eq!(standing.plan.bolts[0].state, BoltState::Dropped);
        assert!(standing.plan.lines.is_empty());
    }
}

/// A bolt stays open where a yes moves a unit out of it and another is left
/// to do or has merged.
#[test]
fn a_bolt_that_a_later_plan_moves_a_part_of() {
    let queued = moved_by_a_plan(planned(), &[THIRD], false);
    let merged = moved_by_a_plan(ended("landed"), &[SECOND, THIRD], false);
    for standing in [&queued, &merged] {
        assert_eq!(standing.plan.bolts[0].state, BoltState::Open);
        assert_eq!(standing.plan.lines["acme/atlas"], [id(BOLT), id(OTHER)]);
    }
    assert!(next(&merged).contains(&Due::RequestMerge(id(BOLT))));
}

/// A bolt dropped takes each queued unit of any other bolt that waits for one
/// of its units, a merged one too, and one that waits through another; a
/// removal that leaves one out is refused.
#[test]
fn a_bolt_dropped_with_units_of_other_bolts() {
    let mut standing = ended("landed");
    let waits = |n: u8, name: &str, wait: Value| {
        json!({
            "id": id(n), "repository": "acme/globe", "bolt": null, "name": name,
            "kind": "change", "words": format!("Do {name}."), "points": 1, "claims": [],
            "waits": [wait], "state": "queued",
        })
    };
    let runs = json!({
        "type": "channel", "unit": id(FIRST), "repository": "acme/atlas",
        "component": "atlas", "channel": "stable",
    });
    for unit in [
        waits(0xd1, "calls-it", runs),
        waits(0xd2, "shows-it", merged(0xd1)),
        waits(0xd3, "stands-alone", merged(0xd4)),
    ] {
        standing
            .plan
            .units
            .push(serde_json::from_value(unit).unwrap());
    }
    let whole = removal(&standing, &bolt(), None);
    let goes = [SECOND, THIRD, 0xd1, 0xd2].map(id);
    assert_eq!(whole["dependents"], json!(goes));
    let mut short = whole.clone();
    short["dependents"] = json!([id(SECOND), id(THIRD)]);
    assert_eq!(
        refuses(&standing, "v1.WorkRemoved", short),
        Rule::DependentsDiffer
    );
    takes(&mut standing, "v1.WorkRemoved", whole);
    let left = standing.plan.unit(&id(0xd3)).unwrap();
    assert_eq!(left.state, UnitState::Queued);
}

/// A removal closes each bolt that it leaves empty, of the bolt that it is of
/// or another, and names those that closed with it. A bolt stays open where a
/// unit of it is queued, runs, merged or came back.
#[test]
fn a_removal_that_empties_other_bolts() {
    let globe = |n: u8, name: &str, bolt: u8, waits: Value, state: &str| {
        json!({
            "id": id(n), "repository": "acme/globe", "bolt": id(bolt), "name": name,
            "kind": "change", "words": format!("Do {name}."), "points": 1, "claims": [],
            "waits": waits, "state": state,
        })
    };
    let runs = json!([{
        "type": "installation", "unit": id(FIRST), "repository": "acme/atlas",
        "component": "atlas", "installation": "production", "soak_seconds": null,
    }]);
    for left in [
        None,
        Some("queued"),
        Some("started"),
        Some("merged"),
        Some("came-back"),
    ] {
        for work in [bolt(), unit(FIRST)] {
            let mut standing = planned();
            standing.plan.bolts.push(
                serde_json::from_value(json!({
                    "bolt": id(OTHER), "repository": "acme/globe", "name": "other",
                    "goal": "The rest is done.", "state": "open",
                }))
                .unwrap(),
            );
            let line = vec![id(OTHER)];
            standing.plan.lines.insert("acme/globe".into(), line);
            let mut units = vec![globe(0xd1, "calls-it", OTHER, runs.clone(), "queued")];
            units.extend(left.map(|state| globe(0xd2, "stays", OTHER, json!([]), state)));
            for unit in units {
                standing
                    .plan
                    .units
                    .push(serde_json::from_value(unit).unwrap());
            }
            let before = standing.clone();
            let args = removal(&standing, &work, None);
            takes(&mut standing, "v1.WorkRemoved", args);
            let state = standing.plan.bolt(&id(OTHER)).unwrap().state;
            let closed = rollway_rules::closed_with(&before, &standing, &work);
            let closed: Vec<&str> = closed.iter().map(|bolt| bolt.bolt.as_str()).collect();
            let is_closed = closed.contains(&id(OTHER).as_str());
            assert_eq!(is_closed, left.is_none(), "{left:?}");
            assert_eq!(state == BoltState::Dropped, is_closed, "{left:?}");
            assert_eq!(standing.plan.lines.contains_key("acme/globe"), !is_closed);
            // The bolt that the removal is of is not one that closed with it.
            assert!(work.kind == WorkType::Unit || !closed.contains(&id(BOLT).as_str()));
        }
    }
}

/// A bolt dropped takes each unit of it that is queued or came back, and
/// none that merged; one with a unit that runs is not dropped.
#[test]
fn a_bolt_dropped() {
    let bolt = bolt();
    let mut standing = ended("landed");
    let whole = removal(&standing, &bolt, None);
    assert_eq!(whole["dependents"], json!([id(SECOND), id(THIRD)]));
    let mut runs = standing.clone();
    start(&mut runs, SECOND);
    let early = removal(&runs, &bolt, None);
    assert_eq!(refuses(&runs, "v1.WorkRemoved", early), Rule::BoltHasWork);
    takes(&mut standing, "v1.WorkRemoved", whole);
    let dropped = UnitState::Dropped;
    assert_eq!(states(&standing), [UnitState::Merged, dropped, dropped]);
    assert_eq!(standing.plan.bolts[0].state, BoltState::Dropped);
}

fn bolt() -> Work {
    Work {
        id: id(BOLT),
        kind: WorkType::Bolt,
    }
}

const ENDED: &str = "v1.WorkAttemptFinished";
const RETRY: &str = "v1.WorkRetryRequested";

/// The end `outcome` of the try number `attempt` of the bolt.
fn bolt_end(attempt: usize, outcome: &str) -> Value {
    let mut end = end(BOLT, attempt, outcome);
    end["work"] = json!(bolt());
    end["launch"] = json!(launch_id(DRIVE, WorkType::Bolt, &id(BOLT), attempt));
    end
}

/// A member's retry of the bolt that answers its try number `attempt`.
fn bolt_retry(attempt: usize) -> Value {
    json!({
        "work": bolt(), "launch": launch_id(DRIVE, WorkType::Bolt, &id(BOLT), attempt),
        "words": "The policy is mended.", "member": "mbr-ada", "place": null,
        "request_number": null, "at": AT,
    })
}

/// The plan whose bolt's first launch ended by `outcome`.
fn bolt_ended(outcome: &str) -> Standing {
    let mut standing = planned();
    takes(&mut standing, ENDED, bolt_end(1, outcome));
    standing
}

/// A bolt whose launch ended with nothing merged waits for an answer, and
/// its units wait on, queued. A retry has its place due again, and the next
/// end brings it back once more. A drop takes its units with it.
#[test]
fn a_bolt_that_came_back_is_tried_again_and_then_dropped() {
    for (outcome, as_try, words) in [
        ("refused", TryEnd::Refused, "its launch was refused"),
        ("dropped", TryEnd::Dropped, "its place was dropped"),
        ("canceled", TryEnd::Canceled, "its launch was canceled"),
    ] {
        let mut standing = bolt_ended(outcome);
        let last = standing.bolt_came_back(&id(BOLT)).unwrap();
        assert_eq!(last.outcome, as_try);
        assert_eq!(last.said(), format!("{words}: It ended {outcome}."));
        assert_eq!(states(&standing), [UnitState::Queued; 3]);
        assert!(turns(&standing).is_empty());
        assert_eq!(due(&standing, &[]), []);
        assert_eq!(next(&standing), []);

        takes(&mut standing, RETRY, bolt_retry(1));
        assert_eq!(standing.bolt_came_back(&id(BOLT)), None);
        let asked = standing.bolt_tries(&id(BOLT))[0].asked.as_deref();
        assert_eq!(asked, Some("The policy is mended."));
        let member = standing.bolt_tries(&id(BOLT))[0].asked_member.as_deref();
        assert_eq!(member, Some("mbr-ada"));
        assert_eq!(due(&standing, &[]), [Due::StartBolt(id(BOLT))]);
        assert_eq!(next(&standing), [Due::StartUnit(id(FIRST))]);

        takes(&mut standing, ENDED, bolt_end(2, outcome));
        assert_eq!(standing.bolt_tries(&id(BOLT)).len(), 2);
        let launch = launch_id(DRIVE, WorkType::Bolt, &id(BOLT), 2);
        let whole = removal(&standing, &bolt(), Some(launch));
        takes(&mut standing, "v1.WorkRemoved", whole);
        assert_eq!(states(&standing), [UnitState::Dropped; 3]);
        assert_eq!(standing.plan.bolts[0].state, BoltState::Dropped);
        assert_eq!(standing.bolt_came_back(&id(BOLT)), None);
    }
}

/// A retry of a bolt that did not come back is refused: one that never ended,
/// one that runs again, one whose launch landed and one that is closed. So is
/// a retry that names another launch than the last.
#[test]
fn a_retry_of_a_bolt_that_did_not_come_back() {
    let refused = |standing: &Standing| refuses(standing, RETRY, bolt_retry(1));
    assert_eq!(refused(&planned()), Rule::BoltNotCameBack);
    let mut runs = bolt_ended("refused");
    assert_eq!(refuses(&runs, RETRY, bolt_retry(2)), Rule::LaunchNotLast);
    takes(&mut runs, RETRY, bolt_retry(1));
    assert_eq!(refused(&runs), Rule::BoltNotCameBack);
    let late = bolt_end(1, "refused");
    assert_eq!(refuses(&runs, ENDED, late), Rule::LaunchNotLast);
    takes(&mut runs, ENDED, bolt_end(2, "landed"));
    assert_eq!(refused(&runs), Rule::BoltNotCameBack);
    takes(&mut runs, "v1.BoltClosed", json!({"bolt": id(BOLT)}));
    assert_eq!(refused(&runs), Rule::BoltNotOpen);
    // An end that comes after the close changes nothing.
    let closed = runs.clone();
    takes(&mut runs, ENDED, bolt_end(3, "dropped"));
    assert_eq!(runs, closed);
}

/// The place of an earlier try of a bolt that came back lands all the same,
/// so nobody is asked.
#[test]
fn a_bolt_that_came_back_and_landed() {
    let mut standing = bolt_ended("dropped");
    takes(&mut standing, ENDED, bolt_end(1, "landed"));
    assert_eq!(standing.bolt_came_back(&id(BOLT)), None);
}

/// No agent answers for a bolt.
#[test]
fn a_retry_of_a_bolt_from_a_place() {
    let standing = bolt_ended("refused");
    let mut asked = bolt_retry(1);
    asked["member"] = Value::Null;
    asked["place"] = json!(PLACE);
    assert_eq!(refuses(&standing, RETRY, asked), Rule::BoltRetryNotAMembers);
}

/// A retry that names a request to merge is of a launch that has not ended:
/// the rules take it from anyone while the bolt is open, and it answers no
/// try.
#[test]
fn a_retry_of_a_bolts_failed_merge() {
    for mut standing in [planned(), bolt_ended("dropped")] {
        let before = standing.clone();
        for place in [Value::Null, json!(PLACE)] {
            let mut asked = bolt_retry(1);
            asked["request_number"] = json!(1);
            asked["place"] = place;
            takes(&mut standing, RETRY, asked);
        }
        assert_eq!(standing, before);
    }
}

/// The ids of the first launches of the published examples.
#[test]
fn the_published_launch_ids() {
    let drive = "7c9e6679-7425-40de-944b-e07fc1f90ae7";
    for (kind, id, launch) in [
        (
            WorkType::Unit,
            "0da36c53606008af74355ed27a3d33a7",
            "lch-4aabd9c3fca053f6223cd91e69eecca9",
        ),
        (
            WorkType::Bolt,
            "a2fd697b8fc88845934e3ac225cbf08d",
            "lch-6791e0ed211b1408b6d9da87523872c6",
        ),
    ] {
        assert_eq!(launch_id(drive, kind, id, 1), launch);
    }
}

const STARTED: &str = "v1.WorkAttemptStarted";
const OF_BOLT: &str = "bolt/greeting";

/// The start of the try number `attempt` of the unit `n`, from `branch`.
fn start_of(n: u8, attempt: usize, branch: &str) -> Value {
    json!({
        "work": unit(n), "launch": launch_id(DRIVE, WorkType::Unit, &id(n), attempt),
        "attempt": attempt, "branch": branch, "at": AT,
    })
}

/// A start is of the unit's next try, by a launch that no try had, from the
/// branch that the unit starts from as the plan stands.
#[test]
fn a_start_names_its_launch_and_its_number() {
    let mut standing = planned();
    let first = start_of(FIRST, 1, OF_BOLT);
    let late = start_of(FIRST, 2, OF_BOLT);
    assert_eq!(refuses(&standing, STARTED, late), Rule::LaunchNotLast);
    let early = start_of(SECOND, 1, OF_BOLT);
    assert_eq!(refuses(&standing, STARTED, early), Rule::WaitNotMerged);
    let elsewhere = start_of(FIRST, 1, "bolt/farewell");
    assert_eq!(
        refuses(&standing, STARTED, elsewhere),
        Rule::WorkChangedSince
    );
    let removed = removal(&standing, &unit(FIRST), None);
    takes(&mut standing, STARTED, first.clone());
    assert_eq!(states(&standing)[0], UnitState::Started);
    assert_eq!(
        refuses(&standing, STARTED, first.clone()),
        Rule::UnitNotQueued
    );
    assert_eq!(
        refuses(&standing, "v1.WorkRemoved", removed),
        Rule::UnitNotQueued
    );

    takes(&mut standing, ENDED, end(FIRST, 1, "dropped"));
    takes(&mut standing, RETRY, retry(FIRST, 1, None));
    assert_eq!(
        refuses(&standing, STARTED, first.clone()),
        Rule::LaunchNotLast
    );
    let mut ended = start_of(FIRST, 2, OF_BOLT);
    ended["launch"] = first["launch"].clone();
    assert_eq!(refuses(&standing, STARTED, ended), Rule::LaunchNotLast);
    takes(&mut standing, STARTED, start_of(FIRST, 2, OF_BOLT));
    assert_eq!(states(&standing)[0], UnitState::Started);

    let mut chore = planned();
    chore.plan.units[0].bolt = None;
    let of_bolt = start_of(FIRST, 1, OF_BOLT);
    assert_eq!(refuses(&chore, STARTED, of_bolt), Rule::WorkChangedSince);
    takes(&mut chore, STARTED, start_of(FIRST, 1, "trunk"));
    assert_eq!(states(&chore)[0], UnitState::Started);
}

/// A unit that is tried again after a try that had an amendment waits for planning,
/// however the try ended: the rules refuse both forms of its start, and it has no
/// turn, until the plan names no version that the amendment replaced. An amendment
/// of another unit's try holds it back from nothing.
#[test]
fn a_unit_that_waits_for_planning_has_no_start() {
    const OLDER: &str = "a-greeting-names-its-reader@000000000000";
    const NEWER: &str = "a-greeting-names-its-reader@111111111111";
    let amended = |launch: String| {
        let amendment = json!({
            "id": id(0x61), "follows": null, "made_by": PLACE,
            "claims": [{"claim": NEWER, "replaces": OLDER}],
            "words": "The new words.", "change": "What to change.",
        });
        let amendment = serde_json::from_value(amendment).unwrap();
        AmendedTry { launch, amendment }
    };
    let launch = launch_id(DRIVE, WorkType::Unit, &id(FIRST), 1);
    let again = start_of(FIRST, 2, OF_BOLT);
    let has_turn = |standing: &Standing| turns(standing).iter().any(|unit| unit.id == id(FIRST));
    for outcome in ["dropped", "refused", "canceled"] {
        let mut standing = ended(outcome);
        standing.plan.units[0].claims = vec![OLDER.to_owned()];
        takes(&mut standing, RETRY, retry(FIRST, 1, None));
        assert!(has_turn(&standing), "{outcome}, with no amendment");

        let another = launch_id(DRIVE, WorkType::Unit, &id(SECOND), 1);
        assert!(has_turn(&standing.with_amended(&[amended(another)])));

        let mut waits = standing.with_amended(&[amended(launch.clone())]);
        assert!(!has_turn(&waits), "{outcome}");
        let rule = Rule::UnitWaitsForPlanning;
        assert_eq!(refuses(&waits, STARTED, again.clone()), rule);
        let by_unit = json!({"unit": id(FIRST)});
        assert_eq!(refuses(&waits, "v1.UnitStarted", by_unit), rule);

        waits.plan.units[0].claims = vec![NEWER.to_owned()];
        assert!(has_turn(&waits), "{outcome}, once planning answered");
        takes(&mut waits, STARTED, again.clone());
    }
}

const GREETING_1: &str = "a-greeting-names-its-reader@000000000000";
const GREETING_2: &str = "a-greeting-names-its-reader@111111111111";
const WELCOME_4: &str = "a-welcome-names-its-reader@444444444444";

/// The plan whose `first` names `claims`, with what `newest` gives as in force in
/// the place of each version.
fn on_rules(claims: &[&str], newest: &[(&str, Option<&str>)]) -> Standing {
    let mut standing = planned();
    standing.plan.units[0].claims = claims.iter().map(|&claim| claim.to_owned()).collect();
    let newest = newest.iter().map(|&(claim, in_force)| Newest {
        claim: claim.to_owned(),
        in_force: in_force.map(str::to_owned),
        deprecated: false,
    });
    standing.newest = Some(newest.collect());
    standing
}

/// Both forms of the first start of `first`.
fn starts_of_first() -> [(&'static str, Value); 2] {
    [
        ("v1.UnitStarted", json!({"unit": id(FIRST)})),
        (STARTED, start_of(FIRST, 1, OF_BOLT)),
    ]
}

/// A unit that was never tried waits for planning while a version of a rule that it
/// names was replaced, by the same rule or by one that superseded it. It starts
/// once the plan names the version in force, and where nothing took the place of
/// the one that it names.
#[test]
fn a_queued_unit_on_a_replaced_rule_has_no_start() {
    let newer = (GREETING_1, Some(GREETING_2));
    let of_another_name = (GREETING_1, Some(WELCOME_4));
    let in_force = (GREETING_2, Some(GREETING_2));
    let greeting = "rollway ask acme/atlas a-greeting-names-its-reader";
    let welcome = "rollway ask acme/atlas a-welcome-names-its-reader";
    for (named, claim, newest, next) in [
        (
            "a unit that never started",
            GREETING_1,
            newer,
            Some(greeting),
        ),
        ("planning has answered", GREETING_2, in_force, None),
        (
            "a rule of another name",
            GREETING_1,
            of_another_name,
            Some(welcome),
        ),
        ("no longer in force", GREETING_1, (GREETING_1, None), None),
    ] {
        let standing = on_rules(&[claim], &[newest]);
        let waits = next.is_some();
        let unit = &standing.plan.units[0];
        assert_eq!(standing.waits_for_planning(unit), waits, "{named}");
        let has_turn = turns(&standing).iter().any(|unit| unit.id == id(FIRST));
        assert_eq!(has_turn, !waits, "{named}");
        for (event, args) in starts_of_first() {
            if waits {
                let refused = refusal(&standing, event, args);
                assert_eq!(refused.rule, Rule::UnitWaitsForPlanning, "{named}");
                assert_eq!(refused.next.as_deref(), next, "{named}");
                assert!(refused.words.contains("a rule of it changed"), "{named}");
            } else {
                takes(&mut standing.clone(), event, args);
            }
        }
    }
}

/// A queued unit on a rule that a person took out of force with nothing in its place
/// has no start, tried before or not, and its drop alone takes it further, also where
/// another rule of it was replaced. The words say of each rule what became of it.
#[test]
fn a_queued_unit_on_a_rule_that_was_taken_out_has_no_start() {
    const TAKEN_OUT: &str =
        "a person took a-greeting-names-its-reader out of force with nothing in its place";
    let others = |rules: &[&str]| {
        let rules = rules.iter().map(|&rule| rule.to_owned()).collect();
        [("acme/atlas".to_owned(), rules)].into()
    };
    let welcome = "a-welcome-names-its-reader";
    let lost = format!("{TAKEN_OUT}, and no rule stands for acme/atlas in the place of {welcome}");
    for (named, claims, stands_for, why) in [
        ("alone", &[GREETING_1][..], others(&[]), TAKEN_OUT),
        (
            "beside one that was replaced",
            &[GREETING_1, WELCOME_4],
            others(&[welcome]),
            TAKEN_OUT,
        ),
        (
            "beside one with none in its place here",
            &[GREETING_1, WELCOME_4],
            others(&[]),
            &lost,
        ),
    ] {
        let newer = "a-welcome-names-its-reader@555555555555";
        let mut standing = on_rules(claims, &[(GREETING_1, None), (WELCOME_4, Some(newer))]);
        standing.newest.as_mut().unwrap()[0].deprecated = true;
        standing.stands_for = stands_for;
        assert!(
            standing.waits_for_planning(&standing.plan.units[0]),
            "{named}"
        );
        assert!(turns(&standing).iter().all(|unit| unit.id != id(FIRST)));
        for (event, args) in starts_of_first() {
            let refused = refusal(&standing, event, args);
            assert_eq!(refused.rule, Rule::UnitWaitsForPlanning, "{named}");
            let drop = "rollway drop --unit first";
            assert_eq!(refused.next.as_deref(), Some(drop), "{named}");
            assert!(refused.words.ends_with(why), "{named}: {}", refused.words);
        }
    }
}

/// What lets a unit go on that waits for planning: the ask for the rule in force in
/// the place of each version that was replaced, and the drop where one of them has none
/// that stands for the repository. What the host does not know tells nobody to drop work.
#[test]
fn what_lets_a_unit_that_waits_for_planning_go_on() {
    const GREETING: &str = "a-greeting-names-its-reader";
    const WELCOME: &str = "a-welcome-names-its-reader";
    const WELCOME_5: &str = "a-welcome-names-its-reader@555555555555";
    type Told<'a> = &'a [(&'a str, Option<&'a str>)];
    let ask = |rules: &str| GoesOn::Ask(format!("rollway ask acme/atlas {rules}"));
    let drop = |lost: &str| GoesOn::Drop {
        command: "rollway drop --unit first".to_owned(),
        lost: vec![lost.to_owned()],
        deprecated: Vec::new(),
    };
    let both = format!("{GREETING} {WELCOME}");
    let superseded: Told = &[(GREETING_1, Some(WELCOME_4))];
    let each_newer: Told = &[(GREETING_1, Some(GREETING_2)), (WELCOME_4, Some(WELCOME_5))];
    let (one, two) = (&[GREETING_1][..], &[GREETING_1, WELCOME_4][..]);
    for (named, claims, newest, stands, amended, expected) in [
        (
            "superseded",
            one,
            superseded,
            Some(&[WELCOME][..]),
            true,
            ask(WELCOME),
        ),
        (
            "not known what stands",
            one,
            superseded,
            None,
            true,
            ask(WELCOME),
        ),
        (
            "binds others alone",
            one,
            superseded,
            Some(&[GREETING][..]),
            true,
            drop(GREETING),
        ),
        (
            "never tried",
            one,
            superseded,
            Some(&[][..]),
            false,
            drop(GREETING),
        ),
        (
            "nothing in force",
            one,
            &[(GREETING_1, None)][..],
            None,
            true,
            drop(GREETING),
        ),
        (
            "not known what is in force",
            one,
            &[][..],
            None,
            true,
            ask(GREETING),
        ),
        (
            "two rules",
            two,
            each_newer,
            Some(&[GREETING, WELCOME][..]),
            true,
            ask(&both),
        ),
        (
            "one of two",
            two,
            each_newer,
            Some(&[GREETING][..]),
            true,
            drop(WELCOME),
        ),
    ] {
        let mut standing = ended("dropped");
        takes(&mut standing, RETRY, retry(FIRST, 1, None));
        let given = on_rules(claims, newest);
        standing.plan.units[0].claims = given.plan.units[0].claims.clone();
        standing.newest = given.newest;
        if let Some(rules) = stands {
            let rules = rules.iter().map(|&rule| rule.to_owned()).collect();
            standing.stands_for.insert("acme/atlas".to_owned(), rules);
        }
        if amended {
            let amendment = json!({
                "id": id(0x61), "follows": null, "made_by": PLACE,
                "claims": [{"claim": GREETING_2, "replaces": GREETING_1}],
                "words": "The new words.", "change": "What to change.",
            });
            let amendment = serde_json::from_value(amendment).unwrap();
            let launch = launch_id(DRIVE, WorkType::Unit, &id(FIRST), 1);
            standing.amended = vec![AmendedTry { launch, amendment }];
        }
        let unit = &standing.plan.units[0];
        assert!(standing.waits_for_planning(unit), "{named}");
        let goes_on = standing.goes_on(unit);
        assert_eq!(goes_on, expected, "{named}");
        let refused = refusal(&standing, STARTED, start_of(FIRST, 2, OF_BOLT));
        let (GoesOn::Ask(command) | GoesOn::Drop { command, .. }) = goes_on else {
            panic!("{named}: no proposal waits");
        };
        assert_eq!(refused.next, Some(command), "{named}");
    }
}

/// A start whose rule the host's list says nothing of is refused, by a rule of its
/// own and after each other check, in words that name each such version.
#[test]
fn a_start_whose_rule_nothing_told_of() {
    let refused = |standing: &Standing, named: &str| {
        starts_of_first().map(|(event, args)| {
            let refused = refusal(standing, event, args);
            assert_eq!(refused.rule, Rule::RuleNotKnown, "{named}");
            assert_eq!(refused.next, None, "{named}");
            refused.words
        })
    };
    let empty = on_rules(&[GREETING_1], &[]);
    for words in refused(&empty, "an empty list") {
        assert!(words.contains(GREETING_1), "{words}");
    }
    assert!(turns(&empty).is_empty());

    let told = (GREETING_1, Some(GREETING_1));
    for words in refused(&on_rules(&[GREETING_1, WELCOME_4], &[told]), "one of two") {
        assert!(words.contains(WELCOME_4), "{words}");
        assert!(!words.contains(GREETING_1), "{words}");
    }

    let mut no_list = on_rules(&[GREETING_1], &[]);
    no_list.newest = None;
    for standing in [on_rules(&[], &[]), no_list] {
        assert_eq!(turns(&standing)[0].id, id(FIRST));
        for (event, args) in starts_of_first() {
            takes(&mut standing.clone(), event, args);
        }
    }

    // Each other refusal comes first.
    let mut waits = empty.clone();
    waits.plan.units[1].claims = vec![GREETING_1.to_owned()];
    let by_unit = json!({"unit": id(SECOND)});
    let not_merged = Rule::WaitNotMerged;
    assert_eq!(refuses(&waits, "v1.UnitStarted", by_unit), not_merged);
    let of_second = start_of(SECOND, 1, OF_BOLT);
    assert_eq!(refuses(&waits, STARTED, of_second), not_merged);
    let elsewhere = start_of(FIRST, 1, "bolt/farewell");
    assert_eq!(refuses(&empty, STARTED, elsewhere), Rule::WorkChangedSince);
    let replaced = on_rules(&[GREETING_1, WELCOME_4], &[(GREETING_1, Some(GREETING_2))]);
    for (event, args) in starts_of_first() {
        assert_eq!(refuses(&replaced, event, args), Rule::UnitWaitsForPlanning);
    }
}

/// The start of the try number `attempt` of the bolt, from `branch`.
fn bolt_start(attempt: usize, branch: &str) -> Value {
    let mut start = start_of(BOLT, attempt, branch);
    start["work"] = json!(bolt());
    start["launch"] = json!(launch_id(DRIVE, WorkType::Bolt, &id(BOLT), attempt));
    start
}

/// A bolt's start is of its next try, by a launch that no try had, from no
/// bolt's branch, once for each try, and only while the bolt is open and waits
/// for no answer. It changes nothing but that the bolt has started.
#[test]
fn a_bolts_start_names_its_launch_and_its_number() {
    let mut standing = planned();
    let refused = |standing: &Standing, start| refuses(standing, STARTED, start);
    let text = serde_json::to_string(&standing).unwrap();
    assert!(!text.contains("started"), "{text}");
    assert_eq!(serde_json::from_str::<Standing>(&text).unwrap(), standing);

    assert_eq!(
        refused(&standing, bolt_start(2, "main")),
        Rule::LaunchNotLast
    );
    assert_eq!(
        refused(&standing, bolt_start(1, "bolt/another")),
        Rule::WorkChangedSince
    );
    let mut expected = standing.clone();
    expected.plan.bolts[0].started = true;
    let hash = standing.bolt_hash(&id(BOLT));
    takes(&mut standing, STARTED, bolt_start(1, "main"));
    assert_eq!(standing, expected);
    assert_eq!(standing.bolt_hash(&id(BOLT)), hash);
    for attempt in [1, 2] {
        assert_eq!(
            refused(&standing, bolt_start(attempt, "main")),
            Rule::LaunchNotLast
        );
    }

    // A landed end leaves it started, until its close.
    let mut landed = standing.clone();
    takes(&mut landed, ENDED, bolt_end(1, "landed"));
    assert_eq!(landed, standing);
    takes(&mut landed, "v1.BoltClosed", json!({"bolt": id(BOLT)}));
    assert!(!landed.plan.bolts[0].started);
    assert_eq!(refused(&landed, bolt_start(1, "main")), Rule::BoltNotOpen);

    let mut dropped = standing.clone();
    let whole = removal(&dropped, &bolt(), None);
    takes(&mut dropped, "v1.WorkRemoved", whole);
    assert!(!dropped.plan.bolts[0].started);
    assert_eq!(refused(&dropped, bolt_start(1, "main")), Rule::BoltNotOpen);

    // A bolt that came back waits for its answer first.
    takes(&mut standing, ENDED, bolt_end(1, "dropped"));
    assert!(!standing.plan.bolts[0].started);
    for attempt in [1, 2] {
        assert_eq!(
            refused(&standing, bolt_start(attempt, "main")),
            Rule::LaunchNotLast
        );
    }
    assert!(standing.bolt_came_back(&id(BOLT)).is_some());
    takes(&mut standing, RETRY, bolt_retry(1));
    assert_eq!(
        refused(&standing, bolt_start(1, "main")),
        Rule::LaunchNotLast
    );
    let mut ended = bolt_start(2, "main");
    ended["launch"] = bolt_start(1, "main")["launch"].clone();
    assert_eq!(refused(&standing, ended), Rule::LaunchNotLast);
    takes(&mut standing, STARTED, bolt_start(2, "main"));
    assert!(standing.plan.bolts[0].started);

    let mut unknown = bolt_start(1, "main");
    unknown["work"]["id"] = json!(id(0xb2));
    assert_eq!(refused(&standing, unknown), Rule::BoltNotOpen);
}

/// The record of a launch of `first` from the bolt's branch in the place
/// `place`, by the id `launch_id`.
fn launch_of(place: &str, launch_id: Option<&str>) -> Record {
    Record {
        number: 1,
        place: place.to_owned(),
        fact: Fact::Launch(Launched {
            name: "first".to_owned(),
            kind: "flume/change@5".to_owned(),
            repository: Some("acme/atlas".to_owned()),
            branch: None,
            base: OF_BOLT.to_owned(),
            launched_at: AT.to_owned(),
            priority: None,
            launch_id: launch_id.map(str::to_owned),
        }),
    }
}

/// A launch is of a kind at any version, with the source where the kind names
/// one, and of no other kind.
#[test]
fn a_kind_at_any_version() {
    let mut places = Places::default();
    places.take(&[launch_of(PLACE, None)]);
    for (kind, is_its) in [
        ("change", true),
        ("change@4", true),
        ("flume/change", true),
        ("flume/change@4", true),
        ("crew/change", false),
        ("fix", false),
        ("chang", false),
        ("flume", false),
    ] {
        let live: Vec<&str> = places.live_of(kind).map(|(place, _)| place).collect();
        let expected: &[&str] = if is_its { &[PLACE] } else { &[] };
        assert_eq!(live, expected, "{kind}");
    }
}

/// An end is a unit's by the id of the launch whose place it ends, or by the
/// place that a `v1.UnitStarted` names, and never by the unit's name, its
/// kind, its branch or a time. A landing of an earlier try merges its unit.
#[test]
fn a_record_is_a_units_by_its_launchs_id() {
    let mut standing = planned();
    takes(&mut standing, STARTED, start_of(FIRST, 1, OF_BOLT));
    let launch = |attempt| launch_id(DRIVE, WorkType::Unit, &id(FIRST), attempt);
    let ran = |launch: Option<String>, place: Option<&str>| Started {
        launch,
        place: place.map(str::to_owned),
        branch: OF_BOLT.to_owned(),
    };
    let by_launch = ran(Some(launch(2)), None);
    let by_place = ran(None, Some(PLACE));
    let earlier = [(id(FIRST), ran(Some(launch(1)), None))];
    let (own, first, other) = (launch(2), launch(1), launch(3));
    for (started, held, outcome, is_its) in [
        (&by_launch, Some(&own), "dropped", true),
        (&by_launch, None, "dropped", false),
        (&by_launch, Some(&other), "dropped", false),
        (&by_place, None, "dropped", true),
        (&by_launch, Some(&first), "landed", true),
        (&by_launch, Some(&first), "dropped", false),
    ] {
        let mut places = Places::default();
        places.take(&[launch_of(PLACE, held.map(String::as_str))]);
        assert_eq!(places.holds(&own), held == Some(&own));
        let started = BTreeMap::from([(id(FIRST), started.clone())]);
        let end = End {
            outcome: outcome.to_owned(),
            commit: Some(HEAD.to_owned()),
            ended_at: AT.to_owned(),
            reason: None,
            head: None,
        };
        let ended = ended_unit(&standing, &started, &earlier, &places, PLACE, &end);
        let unit = ended.map(|(unit, _)| unit.name.as_str());
        assert_eq!(unit, is_its.then_some("first"), "{held:?} {outcome}");
    }
}

/// The launch of a unit that ended `canceled` is given with where it stands in
/// flume's store, by its id alone, whether the unit is dropped or queued again,
/// and one that ended in another way is not.
#[test]
fn the_launches_that_were_canceled() {
    let mut back = ended("canceled");
    back.plan.units[1].waits.clear();
    start(&mut back, SECOND);
    let dropped_place = end(SECOND, 1, "dropped");
    takes(&mut back, "v1.WorkAttemptFinished", dropped_place);
    let launch = launch_id(DRIVE, WorkType::Unit, &id(FIRST), 1);
    let mut dropped = back.clone();
    let removed = removal(&back, &unit(FIRST), Some(launch.clone()));
    takes(&mut dropped, "v1.WorkRemoved", removed);
    let mut queued = back;
    takes(&mut queued, "v1.WorkRetryRequested", retry(FIRST, 1, None));

    let of_place = |outcome: &str, commit: Option<&str>| End {
        outcome: outcome.to_owned(),
        commit: commit.map(str::to_owned),
        ended_at: AT.to_owned(),
        reason: None,
        head: None,
    };
    let landed = of_place("landed", Some(HEAD));
    let gone = of_place("dropped", None);
    let own = || launch_of(PLACE, Some(&launch));
    let by_hand = || launch_of("by-hand", None);
    let ends = |end: &End| Record {
        number: 9,
        place: PLACE.to_owned(),
        fact: Fact::End(end.clone()),
    };
    let cases = [
        (vec![by_hand()], OfLaunch::NotHeld),
        (vec![by_hand(), own()], OfLaunch::Live(PLACE)),
        (
            vec![by_hand(), own(), ends(&landed)],
            OfLaunch::Landed {
                commit: HEAD,
                end: &landed,
            },
        ),
        (
            vec![by_hand(), own(), ends(&gone)],
            OfLaunch::CameBack {
                outcome: TryEnd::Dropped,
                number: 9,
                end: &gone,
            },
        ),
    ];
    for standing in [&dropped, &queued] {
        for (records, stands) in &cases {
            let mut places = Places::default();
            places.take(records);
            let given = canceled_launches(standing, &places);
            let [(unit, of, now)] = &given[..] else {
                panic!("{given:?}")
            };
            assert_eq!((unit.name.as_str(), *of), ("first", launch.as_str()));
            assert_eq!(now, stands);
        }
    }
}

/// Where a bolt's launch stands is said by its id alone, whatever became of a
/// place of the bolt's own repository, kind and name that another launch made.
#[test]
fn a_place_is_a_bolts_by_its_launchs_id() {
    let own = launch_id(DRIVE, WorkType::Bolt, &id(BOLT), 1);
    let launch = |number, place: &str, launch_id: Option<&str>| {
        let mut record = launch_of(place, launch_id);
        record.number = number;
        if let Fact::Launch(launch) = &mut record.fact {
            launch.name = "greeting".to_owned();
            launch.kind = "rollway/bolt@1".to_owned();
            launch.base = "main".to_owned();
        }
        record
    };
    let end = |outcome: &str, commit: Option<&str>| End {
        outcome: outcome.to_owned(),
        commit: commit.map(str::to_owned),
        ended_at: AT.to_owned(),
        reason: None,
        head: None,
    };
    let ended = |number, place: &str, end: &End| Record {
        number,
        place: place.to_owned(),
        fact: Fact::End(end.clone()),
    };
    let unread = |number, is_launch: bool| Record {
        number,
        place: PLACE.to_owned(),
        fact: Fact::Unread {
            launch_id: is_launch.then(|| own.clone()),
            is_launch,
            why: "it has no name".to_owned(),
        },
    };
    let landed = end("landed", Some(HEAD));
    let others = [
        launch(1, "by-hand", None),
        launch(2, "of-another", Some("lch-another")),
        launch(3, "live-by-hand", None),
        ended(4, "by-hand", &landed),
        ended(5, "of-another", &end("dropped", None)),
    ];
    let held = launch(6, PLACE, Some(&own));
    let stands = |records: &[Record], expected: OfLaunch| {
        // The other places stand before the launch's own, and after it.
        for places_of in [[&others, records], [records, &others]] {
            let mut places = Places::default();
            places_of.iter().for_each(|records| places.take(records));
            assert_eq!(places.of_launch(&own), expected);
        }
    };
    let other = |why: &str| OfLaunch::Other {
        number: 7,
        why: why.to_owned(),
    };

    stands(&[], OfLaunch::NotHeld);
    stands(std::slice::from_ref(&held), OfLaunch::Live(PLACE));
    let of_landed = || OfLaunch::Landed {
        commit: HEAD,
        end: &landed,
    };
    stands(&[held.clone(), ended(7, PLACE, &landed)], of_landed());
    let no_commit = end("landed", None);
    stands(
        &[held.clone(), ended(7, PLACE, &no_commit)],
        other("its place landed, and the end names no commit"),
    );
    for (outcome, as_try) in [
        ("dropped", TryEnd::Dropped),
        ("refused", TryEnd::Refused),
        ("canceled", TryEnd::Canceled),
    ] {
        let end = end(outcome, None);
        let came_back = OfLaunch::CameBack {
            outcome: as_try,
            number: 7,
            end: &end,
        };
        // The first end counts.
        let records = [
            held.clone(),
            ended(7, PLACE, &end),
            ended(8, PLACE, &landed),
        ];
        stands(&records, came_back);
    }
    for outcome in ["done", "vanished"] {
        stands(
            &[held.clone(), ended(7, PLACE, &end(outcome, None))],
            other(&format!(
                "its place ended {outcome}, which is no bolt's end"
            )),
        );
    }

    // A launch whose own record does not read has its place all the same.
    stands(&[unread(6, true)], OfLaunch::Live(PLACE));
    stands(&[unread(6, true), ended(7, PLACE, &landed)], of_landed());
    stands(
        &[held.clone(), unread(7, false)],
        other("flume's record of it does not read: it has no name"),
    );
    stands(
        &[held, unread(7, false), ended(8, PLACE, &landed)],
        of_landed(),
    );
}

/// A launch that made a place says so by the number and the time of its own
/// record, never by those of its end.
#[test]
fn a_launch_says_when_it_made_its_place() {
    let own = launch_id(DRIVE, WorkType::Bolt, &id(BOLT), 1);
    let held = Record {
        number: 6,
        ..launch_of(PLACE, Some(&own))
    };
    let ended = |outcome: &str| Record {
        number: 7,
        place: PLACE.to_owned(),
        fact: Fact::End(End {
            outcome: outcome.to_owned(),
            commit: Some(HEAD.to_owned()),
            ended_at: "2026-12-30T11:00:00Z".to_owned(),
            reason: None,
            head: None,
        }),
    };
    let unread = |is_launch: bool| Record {
        number: 6,
        place: PLACE.to_owned(),
        fact: Fact::Unread {
            launch_id: Some(own.clone()),
            is_launch,
            why: "it has no name".to_owned(),
        },
    };
    let says = |records: &[Record], expected: Result<Option<(i64, &str)>, &str>| {
        let mut places = Places::default();
        places.take(&[launch_of("by-hand", None)]);
        // A read that gives a record again changes nothing.
        for _ in 0..2 {
            places.take(records);
            let made = places.made(&own);
            assert_eq!(
                made.as_ref().map_err(String::as_str),
                expected.as_ref().map_err(|why| *why),
                "{records:?}"
            );
        }
    };

    says(&[], Ok(None));
    says(std::slice::from_ref(&held), Ok(Some((6, AT))));
    for outcome in ["landed", "dropped"] {
        says(&[held.clone(), ended(outcome)], Ok(Some((6, AT))));
    }
    says(&[held, ended("refused")], Ok(None));
    let why = "flume's record of its launch does not read: it has no name";
    says(&[unread(true)], Err(why));
    says(&[unread(true), ended("landed")], Err(why));
    says(&[unread(true), ended("refused")], Ok(None));
    says(
        &[unread(false)],
        Err("flume's store gives no record of its launch, only of its end"),
    );
}

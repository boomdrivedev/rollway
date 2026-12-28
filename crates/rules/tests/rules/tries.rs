//! How the plan's work ends, and the answers that work which came back
//! waits for (a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged;
//! a-unit-that-came-back-is-tried-again-or-dropped): one test for each end,
//! by the rules alone, over a bolt of three units, of which `second` waits
//! for `first`, and `third` for `second`.

use std::collections::BTreeMap;

use rollway_rules::act::{Work, WorkType};
use rollway_rules::records::{ended_unit, End, Started, UnitEnd};
use rollway_rules::signed::{made, Maker, ReadUpTo};
use rollway_rules::{
    due, judge, launch_id, turns, unit_brief, Act, BoltPlace, BoltStage, BoltState, Due, Rule,
    Standing, TryEnd, UnitState,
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

/// The plan of the bolt with its three units, queued.
fn planned() -> Standing {
    let unit = |n: u8, name: &str, waits: &[u8]| {
        json!({
            "id": id(n), "repository": "acme/atlas", "bolt": id(BOLT), "name": name,
            "kind": "change", "words": format!("Do {name}."), "points": 3, "claims": [],
            "waits": waits.iter().map(|wait| id(*wait)).collect::<Vec<_>>(), "state": "queued",
        })
    };
    let standing = json!({
        "plan": {
            "bolts": [{
                "bolt": id(BOLT), "repository": "acme/atlas", "name": "greeting",
                "goal": "A goal.", "state": "open", "held": false,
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
    let mut after = standing.clone();
    let refusal = judge(&mut after, &Act::from_event(name, args).unwrap()).unwrap_err();
    assert_eq!(&after, standing);
    refusal.rule
}

fn start(standing: &mut Standing, n: u8) {
    takes(standing, "v2.UnitStarted", json!({"unit": id(n)}));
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

/// The removal of `work`, as the rules make it, which answers `launch`.
fn removal(standing: &Standing, work: &Work, launch: Option<String>) -> Value {
    let maker = Maker {
        drive: DRIVE.to_owned(),
        read_up_to: ReadUpTo {
            number: 0,
            head: "0".repeat(64),
        },
        signers_last_act: None,
    };
    let own = json!({"work": work, "launch": launch, "at": AT});
    made(standing, "WorkRemoved", own, &maker).unwrap()
}

/// The plan with `first` ended by `outcome` in its first try.
fn ended(outcome: &str) -> Standing {
    let mut standing = planned();
    start(&mut standing, FIRST);
    takes(
        &mut standing,
        "v5.WorkAttemptFinished",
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
        place: PLACE.to_owned(),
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
    let (unit, how) = ended_unit(&standing, &started, &[], PLACE, &end).unwrap();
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
        refuses(&standing, "v5.WorkRetryRequested", again),
        Rule::BoltNotOpen
    );
    let launch = launch_id(DRIVE, WorkType::Unit, &id(FIRST), 1);
    let whole = removal(&standing, &unit(FIRST), Some(launch));
    takes(&mut standing, "v5.WorkRemoved", whole);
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
    let event = "v5.WorkAttemptFinished";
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
    let event = "v5.WorkRetryRequested";
    let another = retry(FIRST, 2, None);
    assert_eq!(refuses(&standing, event, another), Rule::LaunchNotLast);
    takes(&mut standing, event, retry(FIRST, 1, Some("Read the log.")));
    assert_eq!(next(&standing), [Due::StartUnit(id(FIRST))]);
    let brief = unit_brief(&standing, &standing.plan.units[0], "local", None);
    for words in ["its place was dropped", "Read the log."] {
        assert!(brief.contains(words), "{brief}");
    }
    let twice = retry(FIRST, 1, None);
    assert_eq!(refuses(&standing, event, twice), Rule::UnitNotCameBack);

    start(&mut standing, FIRST);
    let event = "v5.WorkAttemptFinished";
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
    takes(&mut queued, "v5.WorkRetryRequested", retry(FIRST, 1, None));
    let mut runs = queued.clone();
    start(&mut runs, FIRST);
    for mut standing in [back, queued, runs] {
        takes(&mut standing, "v2.UnitMerged", json!({"unit": id(FIRST)}));
        assert_eq!(states(&standing)[0], UnitState::Merged);
        let late = end(FIRST, 2, "dropped");
        let rule = refuses(&standing, "v5.WorkAttemptFinished", late);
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
    let event = "v5.WorkAttemptFinished";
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
        assert_eq!(refuses(&standing, "v5.WorkRemoved", other), rule, "{field}");
    }
    takes(&mut standing, "v5.WorkRemoved", whole);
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
    takes(&mut standing, "v5.WorkRemoved", whole);
    assert_eq!(states(&standing), [UnitState::Dropped; 3]);
    assert_eq!(standing.plan.bolts[0].state, BoltState::Dropped);
    assert!(standing.plan.lines.is_empty());
}

/// A bolt dropped takes each unit of it that is queued or came back, and
/// none that merged; one with a unit that runs is not dropped.
#[test]
fn a_bolt_dropped() {
    let bolt = Work {
        id: id(BOLT),
        kind: WorkType::Bolt,
    };
    let mut standing = ended("landed");
    let whole = removal(&standing, &bolt, None);
    assert_eq!(whole["dependents"], json!([id(SECOND), id(THIRD)]));
    let mut runs = standing.clone();
    start(&mut runs, SECOND);
    let early = removal(&runs, &bolt, None);
    assert_eq!(refuses(&runs, "v5.WorkRemoved", early), Rule::BoltHasWork);
    takes(&mut standing, "v5.WorkRemoved", whole);
    let dropped = UnitState::Dropped;
    assert_eq!(states(&standing), [UnitState::Merged, dropped, dropped]);
    assert_eq!(standing.plan.bolts[0].state, BoltState::Dropped);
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

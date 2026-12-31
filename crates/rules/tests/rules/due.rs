//! What is due of a plan: each case of `tests/due/` is `{ "standing",
//! "places" }`, a plan and what is known of its bolts' places, with `amended`, the
//! amendments of ended tries, where there are any, and `newest`, the versions in
//! force, where the host gives them, and its snapshot under `snapshots/`, `due`, holds the text that the JSON form
//! gives, or `error: ` and the words
//! (wrong-input-is-one-table-of-cases-for-each-input). The WebAssembly
//! module's `due` is held to the same snapshots in bun
//! (tests/wasm/cases.test.mjs).

use std::collections::BTreeSet;

use rollway_rules::act::WorkType;
use rollway_rules::{
    due, for_a_run, is_of_the_plan, launch_id, BoltPlace, BoltStage, Due, ForARun, NewWork,
    Standing,
};
use serde_json::{json, Value};
use time::OffsetDateTime;

#[test]
fn each_case_is_due_as_its_snapshot() {
    insta::glob!("../due", "*.json", |path| {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let amended = case.get("amended").map(Value::to_string);
        let newest = case.get("newest").map(Value::to_string);
        let given = rollway_rules::due_json(
            &case["standing"].to_string(),
            &case["places"].to_string(),
            amended.as_deref(),
            newest.as_deref(),
        );
        let given = given.unwrap_or_else(|words| format!("error: {words}"));
        insta::assert_snapshot!("due", given);
    });
}

const BOLT: &str = "b0000000000000000000000000000001";
const UNIT: &str = "a0000000000000000000000000000001";

/// A plan of one bolt, with `more` among its fields, and one unit of it in `state`.
fn planned(more: Value, state: &str) -> Standing {
    let mut bolt = json!({
        "bolt": BOLT, "repository": "acme/atlas", "name": "greeting", "goal": "Greet.",
        "state": "open",
    });
    let fields = bolt.as_object_mut().unwrap();
    fields.extend(more.as_object().unwrap().clone());
    let is_open = bolt["state"] == "open";
    let line = if is_open { vec![BOLT] } else { vec![] };
    let standing = json!({
        "plan": {
            "bolts": [bolt],
            "units": [{
                "id": UNIT, "repository": "acme/atlas", "bolt": BOLT, "name": "first",
                "kind": "change", "words": "Do first.", "points": 3, "claims": [], "waits": [],
                "state": state,
            }],
            "lines": {"acme/atlas": line},
        },
        "proposals": [],
    });
    serde_json::from_value(standing).unwrap()
}

/// The place of the bolt at `stage`, whose branch stands at `head`.
fn at(stage: BoltStage, head: Option<&str>) -> Vec<BoltPlace> {
    vec![BoltPlace {
        bolt: BOLT.to_owned(),
        stage,
        head_commit: head.map(str::to_owned),
    }]
}

fn approved(commit: &str) -> Value {
    json!({"policy": "manual", "approvals": [{"artifact": commit, "approver": "someone"}]})
}

fn with_a_launch_taken_back(mut standing: Standing) -> Standing {
    let ran = json!([{
        "launch": "lch-1", "outcome": "canceled", "words": null, "head": null, "asked": null,
    }]);
    let ran = serde_json::from_value(ran).unwrap();
    standing.tries.insert(UNIT.to_owned(), ran);
    standing
}

/// Each thing that a run would take further, alone in a plan.
#[test]
fn each_thing_that_is_due_is_for_a_run() {
    use BoltStage::{BranchCreated, MergeFailed, MergeRequested};
    let none = ForARun::default();
    let auto = || json!({});
    let made = || at(BranchCreated, None);
    let (merges, asked) = (1, 1);
    let cases = [
        (
            "a unit whose turn has come",
            planned(auto(), "queued"),
            made(),
            ForARun {
                with_turn: 1,
                ..none
            },
        ),
        (
            "a started unit",
            planned(auto(), "started"),
            made(),
            ForARun { started: 1, ..none },
        ),
        (
            "a bolt with no place",
            planned(json!({"policy": "manual"}), "merged"),
            Vec::new(),
            ForARun { places: 1, ..none },
        ),
        (
            "a merge to ask for",
            planned(auto(), "merged"),
            made(),
            ForARun { merges, ..none },
        ),
        (
            "a merge that an approval of the head lets through",
            planned(approved("c1"), "merged"),
            at(BranchCreated, Some("c1")),
            ForARun { merges, ..none },
        ),
        (
            "a merge that was asked for",
            planned(auto(), "merged"),
            at(MergeRequested, None),
            ForARun {
                merges,
                asked,
                ..none
            },
        ),
        (
            "a merge that the queue sent back",
            planned(auto(), "merged"),
            at(MergeFailed, None),
            ForARun {
                merges,
                asked,
                ..none
            },
        ),
        (
            "an ask to take back of a bolt that is manual now",
            planned(json!({"policy": "manual"}), "merged"),
            at(MergeRequested, None),
            ForARun { asked, ..none },
        ),
        (
            "a launch that a member took back",
            with_a_launch_taken_back(planned(json!({"state": "closed"}), "dropped")),
            Vec::new(),
            ForARun {
                taken_back: 1,
                ..none
            },
        ),
    ];
    for (what, standing, places, counts) in cases {
        let found = for_a_run(&standing, &places);
        assert_eq!(found, counts, "{what}");
        assert!(found.is_any(), "{what}");
    }
}

/// Each thing that waits for the person, and a plan that is done.
#[test]
fn what_waits_for_the_person_is_for_no_run() {
    use BoltStage::{BranchCreated, Dropped, MergeRequested};
    let mut waits_for_planning = planned(json!({}), "queued");
    waits_for_planning.plan.units[0].claims = vec!["a-rule@111111111111".to_owned()];
    let newest = json!([{"claim": "a-rule@111111111111", "in_force": "a-rule@222222222222"}]);
    waits_for_planning.newest = Some(serde_json::from_value(newest).unwrap());
    let cases = [
        (
            "a plan that is done",
            planned(json!({"state": "closed"}), "merged"),
            Vec::new(),
        ),
        (
            "a unit that came back",
            planned(json!({}), "came-back"),
            at(BranchCreated, None),
        ),
        (
            "a bolt that came back, with a unit that would have its turn",
            planned(json!({"came_back": true}), "queued"),
            Vec::new(),
        ),
        (
            "a bolt that came back once its units had ended",
            planned(json!({"came_back": true}), "merged"),
            at(MergeRequested, None),
        ),
        (
            "a manual bolt with no approval",
            planned(json!({"policy": "manual"}), "merged"),
            at(BranchCreated, Some("c1")),
        ),
        (
            "a manual bolt with an approval of an older head",
            planned(approved("c1"), "merged"),
            at(BranchCreated, Some("c2")),
        ),
        (
            "a unit that waits for planning",
            waits_for_planning,
            at(BranchCreated, None),
        ),
        (
            "a bolt whose units were dropped",
            planned(json!({}), "dropped"),
            at(Dropped, None),
        ),
    ];
    for (what, standing, places) in cases {
        let found = for_a_run(&standing, &places);
        assert_eq!(found, ForARun::default(), "{what}");
        assert!(!found.is_any(), "{what}");
    }
}

/// A record of flume's store is of the plan where its launch is one that a start in the
/// plan names, of a try that stands or of one that ended.
#[test]
fn a_record_is_of_the_plan_by_its_launch() {
    let of = |work, id, attempt| launch_id("local", work, id, attempt);
    let unit = |attempt| of(WorkType::Unit, UNIT, attempt);
    let bolt = |attempt| of(WorkType::Bolt, BOLT, attempt);
    let ended = |launch: String, outcome: &str| json!({"launch": launch, "outcome": outcome});
    let mut standing = planned(json!({}), "started");
    let tries = json!({UNIT: [ended(unit(1), "dropped"), ended(unit(2), "canceled")]});
    standing.tries = serde_json::from_value(tries).unwrap();
    let tries = json!({BOLT: [ended(bolt(1), "refused")]});
    standing.bolt_tries = serde_json::from_value(tries).unwrap();
    let launches = BTreeSet::from([unit(3), bolt(2)]);
    let another = "a0000000000000000000000000000002";
    for (what, record, is_of) in [
        ("the unit's launch", Some(unit(3)), true),
        ("an earlier try of the unit", Some(unit(1)), true),
        ("one that a member took back", Some(unit(2)), true),
        ("the bolt's launch", Some(bolt(2)), true),
        ("an earlier try of the bolt", Some(bolt(1)), true),
        ("a try that has not started", Some(unit(4)), false),
        ("another's", Some(of(WorkType::Unit, another, 1)), false),
        (
            "another drive's",
            Some(launch_id("d1", WorkType::Unit, UNIT, 3)),
            false,
        ),
        ("none", None, false),
    ] {
        let found = is_of_the_plan(&standing, &launches, record.as_deref());
        assert_eq!(found, is_of, "{what}");
    }
}

/// What is due of each plan, with and without a join of its drive to a cloud, and
/// what of it a run would take further: nothing new starts during the join, and what
/// has started goes on to its landing.
#[test]
fn new_work_alone_waits_for_a_join() {
    use BoltStage::{BranchCreated, MergeFailed, MergeRequested};
    const LATER: &str = "a0000000000000000000000000000002";
    let none = ForARun::default();
    let bolt = || BOLT.to_owned();
    let start_unit = |unit: &str| Due::StartUnit(unit.to_owned());
    let with_a_later = |mut standing: Standing| {
        let first = standing.plan.units[0].clone();
        standing.plan.units.push(rollway_rules::Unit {
            id: LATER.to_owned(),
            name: "second".to_owned(),
            state: rollway_rules::UnitState::Queued,
            ..first
        });
        standing
    };
    let chore = || {
        let mut standing = planned(json!({"state": "closed"}), "queued");
        standing.plan.units[0].bolt = None;
        standing
    };
    let started = || json!({"started": true});
    let turn = |with_turn| ForARun { with_turn, ..none };
    let places = |more: ForARun| ForARun { places: 1, ..more };
    let work = ForARun { started: 1, ..none };
    let merge = ForARun { merges: 1, ..none };
    let asked = ForARun { asked: 1, ..none };
    // What each plan is, its bolt's place, and what is due and counted without a join
    // and during one.
    let cases = [
        (
            "a queued unit whose turn has come",
            planned(started(), "queued"),
            at(BranchCreated, None),
            (vec![start_unit(UNIT)], turn(1)),
            (vec![], none),
        ),
        (
            "a queued unit in no bolt",
            chore(),
            vec![],
            (vec![start_unit(UNIT)], turn(1)),
            (vec![], none),
        ),
        (
            "a bolt with no place and nothing under way",
            planned(json!({}), "queued"),
            vec![],
            (vec![Due::StartBolt(bolt())], places(turn(1))),
            (vec![], none),
        ),
        (
            "a bolt with no place whose unit came back",
            planned(json!({}), "came-back"),
            vec![],
            (vec![Due::StartBolt(bolt())], places(none)),
            (vec![], none),
        ),
        (
            "a bolt that started and has no place",
            planned(started(), "queued"),
            vec![],
            (vec![Due::StartBolt(bolt())], places(turn(1))),
            (vec![Due::StartBolt(bolt())], places(none)),
        ),
        (
            "a bolt with no place and a unit started",
            planned(json!({}), "started"),
            vec![],
            (vec![Due::StartBolt(bolt())], places(work)),
            (vec![Due::StartBolt(bolt())], places(work)),
        ),
        (
            "a bolt with no place and a unit merged",
            planned(json!({}), "merged"),
            vec![],
            (vec![Due::StartBolt(bolt())], places(merge)),
            (vec![Due::StartBolt(bolt())], places(merge)),
        ),
        (
            "a bolt whose units have ended",
            planned(started(), "merged"),
            at(BranchCreated, None),
            (vec![Due::RequestMerge(bolt())], merge),
            (vec![Due::RequestMerge(bolt())], merge),
        ),
        (
            "a bolt whose merge is asked for, with a queued unit",
            with_a_later(planned(started(), "merged")),
            at(MergeRequested, None),
            (
                vec![Due::CancelMerge(bolt())],
                ForARun {
                    with_turn: 1,
                    ..asked
                },
            ),
            (vec![], asked),
        ),
        (
            "a bolt whose merge the queue sent back, with a queued unit",
            with_a_later(planned(started(), "merged")),
            at(MergeFailed, None),
            (
                vec![start_unit(LATER)],
                ForARun {
                    with_turn: 1,
                    ..asked
                },
            ),
            (vec![], asked),
        ),
    ];
    let held = [
        NewWork::Joining {
            since: OffsetDateTime::UNIX_EPOCH,
        },
        NewWork::Unknown {
            why: "the file does not read".to_owned(),
        },
    ];
    for (what, mut standing, places, without, during) in cases {
        let found = (due(&standing, &places), for_a_run(&standing, &places));
        assert_eq!(found, without, "{what}");
        for new_work in held.clone() {
            standing.new_work = new_work;
            let found = (due(&standing, &places), for_a_run(&standing, &places));
            assert_eq!(found, during, "{what}, {:?}", standing.new_work);
        }
    }
}

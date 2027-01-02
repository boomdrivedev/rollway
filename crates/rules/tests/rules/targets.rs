//! Whether a milestone's target is met, and why: each rule in the order in
//! which the first that fits decides
//! (a-milestones-state-is-worked-out-and-only-its-reaching-is-stored;
//! timber-answers-what-runs-where-and-rollways-rules-take-the-answer).

use std::collections::BTreeSet;

use proptest::prelude::*;
use rollway_rules::generate::{self, CLAIM, REPOSITORIES};
use rollway_rules::plan::intent_name;
use rollway_rules::{
    judge, Act, Milestone, MilestoneState, Runs, Standing, Stands, Step, Target, TargetState, Why,
};
use serde_json::{json, Value};

use crate::acts::{adds, id, in_words, on_channel, reason, HERE, LOADS, SAYS};

const THERE: &str = "acme/globe";
/// An older version of [`SAYS`].
const SAID: &str = "each-page-says-what-it-is@ffffffffffff";
const BOLT: u8 = 0xb1;
const SPOT: u8 = 0xe1;
const WORD: u8 = 0xe2;
const ADA: &str = "mbr-ada";

/// The unit `n` of the plan for `claim`, in `state`, in no bolt.
fn unit(n: u8, claim: &str, state: &str) -> Value {
    let mut unit = adds(n, claim);
    unit.as_object_mut().unwrap().remove("does");
    unit["state"] = json!(state);
    unit
}

/// `unit` with `fields` in the place of its own.
fn with(mut unit: Value, fields: Value) -> Value {
    let fields = fields.as_object().unwrap().clone();
    unit.as_object_mut().unwrap().extend(fields);
    unit
}

/// A proposal in `state` of `units`, with the reasons `no_work`.
fn proposal(state: &str, units: &[Value], no_work: &[Value]) -> Value {
    json!({
        "proposal": id(0xa1), "repositories": [HERE, THERE], "bolts": [], "units": units,
        "no_work": no_work, "changes": [], "state": state,
    })
}

/// The standing of `units`, the bolt [`BOLT`] in `bolt`, and `proposals`.
fn standing(units: &[Value], bolt: &str, proposals: &[Value]) -> Standing {
    let lines = match bolt {
        "open" => json!({HERE: [id(BOLT)]}),
        _ => json!({}),
    };
    let standing = json!({
        "plan": {
            "bolts": [{
                "bolt": id(BOLT), "repository": HERE, "name": "the-bolt", "goal": "A goal.",
                "state": bolt,
            }],
            "units": units,
            "lines": lines,
        },
        "proposals": proposals,
    });
    serde_json::from_value(standing).unwrap()
}

/// A milestone in `state` of `targets`.
fn milestone(state: MilestoneState, targets: &[Value]) -> Milestone {
    Milestone {
        milestone: id(0xd1),
        name: "pages".to_owned(),
        says: "Each page is read.".to_owned(),
        targets: serde_json::from_value(json!(targets)).unwrap(),
        state,
        ended: BTreeSet::new(),
    }
}

/// What Boom gives where the rules `names` stand for each of both repositories.
fn stands(names: &[&str]) -> Stands {
    let names: BTreeSet<String> = names.iter().map(|name| (*name).to_owned()).collect();
    let both = [HERE, THERE].iter();
    both.map(|repository| ((*repository).to_owned(), Ok(names.clone())))
        .collect()
}

fn holds() -> Runs {
    Runs::Holds {
        version: "0.3.0".to_owned(),
    }
}

fn is(state: TargetState, why: Why<'_>) -> Step<'_> {
    Step::Is { state, why }
}

/// A row: what it holds, the standing, what Boom gives, what the caller found
/// of the place, and what is next for a target of [`SAYS`].
type Row = (
    &'static str,
    Standing,
    Stands,
    Option<Runs>,
    Step<'static>,
);

/// Each rule from the third on, and what a unit, a proposal and a reason do to
/// a target of a claim.
#[test]
fn a_target_of_a_claim_is_in_the_state_of_the_first_rule_that_fits() {
    let merged = || unit(1, SAYS, "merged");
    let in_bolt = || with(unit(2, SAYS, "merged"), json!({"bolt": id(BOLT)}));
    let elsewhere =
        |claim: &str| with(unit(3, claim, "merged"), json!({"repository": THERE}));
    let plan = |units: &[Value]| standing(units, "open", &[]);
    let proposed = |claim: &str| proposal("waiting", &[adds(9, claim)], &[]);
    let no_work = || reason(THERE, SAYS, "It has no page.");
    let name = intent_name(SAYS);
    let (everywhere, nowhere) = (stands(&[name]), stands(&[]));
    let mut unread = nowhere.clone();
    unread.insert(THERE.to_owned(), Err("boom did not answer".to_owned()));
    let found = || Some(holds());
    let met = || {
        is(
            TargetState::Met,
            Why::Holds {
                version: "0.3.0".to_owned(),
            },
        )
    };
    let landed = |landed, of| is(TargetState::Left, Why::Landed { landed, of });
    let none = |other_versions| is(TargetState::NoWork, Why::NoWork { other_versions });
    let asks_planning = || {
        let repositories = vec![THERE];
        is(TargetState::NotKnown, Why::Planning { repositories })
    };
    let not_known = |why: &str| {
        let why = why.to_owned();
        is(TargetState::NotKnown, Why::NotKnown { why })
    };
    let waits = || is(TargetState::Left, Why::Proposal);

    let rows: Vec<Row> = vec![
        (
            "3: a waiting proposal adds work, though all that there is landed",
            standing(&[merged()], "open", &[proposed(SAYS)]),
            nowhere.clone(),
            found(),
            waits(),
        ),
        (
            "3: a waiting proposal on another version",
            standing(&[merged()], "open", &[proposed(SAID)]),
            nowhere.clone(),
            found(),
            waits(),
        ),
        (
            "4: no unit names the claim",
            plan(&[unit(1, LOADS, "merged")]),
            everywhere.clone(),
            found(),
            none(0),
        ),
        (
            "4: the one unit was dropped",
            plan(&[unit(1, SAYS, "dropped")]),
            nowhere.clone(),
            found(),
            none(0),
        ),
        (
            "4: a unit on another version alone",
            plan(&[unit(1, SAID, "merged")]),
            nowhere.clone(),
            found(),
            none(1),
        ),
        (
            "5: a unit is queued",
            plan(&[merged(), unit(2, SAYS, "queued")]),
            nowhere.clone(),
            found(),
            landed(1, 2),
        ),
        (
            "5: a unit merged into an open bolt",
            plan(&[merged(), in_bolt()]),
            nowhere.clone(),
            found(),
            landed(1, 2),
        ),
        (
            "6: another repository has no answer, and the claim stands there",
            plan(&[merged(), elsewhere(LOADS)]),
            everywhere.clone(),
            found(),
            asks_planning(),
        ),
        (
            "6: a unit of another repository names another version",
            plan(&[merged(), elsewhere(SAID)]),
            nowhere.clone(),
            found(),
            asks_planning(),
        ),
        (
            "6: a reason in a waiting proposal is no answer yet",
            standing(
                &[merged(), elsewhere(LOADS)],
                "open",
                &[proposal("waiting", &[], &[no_work()])],
            ),
            everywhere.clone(),
            found(),
            asks_planning(),
        ),
        (
            "6: a reason in an approved proposal is an answer",
            standing(
                &[merged(), elsewhere(LOADS)],
                "open",
                &[proposal("approved", &[], &[no_work()])],
            ),
            everywhere.clone(),
            found(),
            met(),
        ),
        (
            "7: Boom gives no answer for another repository",
            plan(&[merged(), elsewhere(LOADS)]),
            unread,
            found(),
            not_known("boom did not answer"),
        ),
        (
            "7: nobody can tell what the place holds",
            plan(&[merged()]),
            nowhere.clone(),
            Some(Runs::NotKnown {
                why: "timber gave no answer".to_owned(),
            }),
            not_known("timber gave no answer"),
        ),
        (
            "8: the place holds a unit with no bolt that merged",
            plan(&[merged()]),
            nowhere.clone(),
            found(),
            met(),
        ),
        (
            "8: the place holds a unit whose bolt landed, beside a dropped one",
            standing(&[in_bolt(), unit(4, SAYS, "dropped")], "closed", &[]),
            nowhere.clone(),
            found(),
            met(),
        ),
    ];
    let target: Target = serde_json::from_value(on_channel(SPOT, SAYS, "stable")).unwrap();
    for (row, standing, stands, runs, expected) in rows {
        let milestone = milestone(MilestoneState::Open, &[on_channel(SPOT, SAYS, "stable")]);
        let step = standing.target_step(&milestone, &target, &stands, runs.as_ref());
        assert_eq!(step, expected, "{row}");
    }
}

/// The first two rules: a reached milestone's target is met whatever the plan
/// says now, and a target in words is met by its member's word alone.
#[test]
fn a_target_of_a_reached_milestone_and_one_in_words() {
    let plan = standing(&[unit(1, SAYS, "queued")], "open", &[]);
    let (on_stable, words) = (on_channel(SPOT, SAYS, "stable"), in_words(WORD, ADA));
    let both = [on_stable, words];
    let step = |milestone: &Milestone, at: usize| {
        let target = milestone.targets[at].clone();
        let step = plan.target_step(milestone, &target, &Stands::new(), None);
        match step {
            Step::Is { state, why } => (state, format!("{why:?}")),
            step => panic!("{step:?}"),
        }
    };
    let reached = milestone(MilestoneState::Reached, &both);
    for at in [0, 1] {
        let expected = (TargetState::Met, format!("{:?}", Why::Reached));
        assert_eq!(step(&reached, at), expected);
    }
    let mut open = milestone(MilestoneState::Open, &both);
    let waits = format!("{:?}", Why::WaitsForWord { by: ADA });
    assert_eq!(step(&open, 1), (TargetState::Left, waits));
    open.ended.insert(id(WORD));
    let ended = (TargetState::Met, format!("{:?}", Why::Ended));
    assert_eq!(step(&open, 1), ended);
}

/// Boom is asked only once each unit landed, of each repository that has no
/// answer and no work on another version, and the place only after Boom.
#[test]
fn a_target_asks_for_nothing_that_the_plan_decides() {
    let there = with(unit(3, LOADS, "merged"), json!({"repository": THERE}));
    let target: Target = serde_json::from_value(on_channel(SPOT, SAYS, "stable")).unwrap();
    let open = milestone(MilestoneState::Open, &[on_channel(SPOT, SAYS, "stable")]);

    let queued = standing(&[unit(1, SAYS, "queued"), there.clone()], "open", &[]);
    let step = queued.target_step(&open, &target, &Stands::new(), None);
    assert_eq!(
        step,
        is(TargetState::Left, Why::Landed { landed: 0, of: 1 })
    );

    let landed = standing(&[unit(1, SAYS, "merged"), there], "open", &[]);
    let step = landed.target_step(&open, &target, &Stands::new(), Some(&holds()));
    let repositories = vec![THERE];
    assert_eq!(step, Step::AskBoom { repositories });
    let step = landed.target_step(&open, &target, &stands(&[]), None);
    let units = vec![&landed.plan.units[0]];
    assert_eq!(step, Step::AskPlace { units });
}

proptest! {
    /// Whatever Boom and the place answer, a target of a claim is met only
    /// where its milestone was reached, or where the caller said that the
    /// place holds the work and each unit that counts has landed.
    #[test]
    fn a_target_is_met_only_by_what_is_recorded(events in generate::sequences()) {
        let given: [Result<BTreeSet<String>, String>; 3] = [
            Ok(BTreeSet::new()),
            Ok(BTreeSet::from([intent_name(CLAIM).to_owned()])),
            Err("boom did not answer".to_owned()),
        ];
        let found = [
            None,
            Some(Runs::NotKnown { why: "timber gave no answer".to_owned() }),
            Some(holds()),
        ];
        let own = milestone(MilestoneState::Open, &[on_channel(SPOT, CLAIM, "stable")]);
        let mut standing = Standing::default();
        for event in &events {
            let act = Act::from_event(&event.name, event.args.clone()).unwrap();
            let _ = judge(&mut standing, &act);
            // One more than the drive has, so that each standing has one.
            for milestone in standing.milestones.iter().chain([&own]) {
                for target in &milestone.targets {
                    let Some(claim) = target.claim() else {
                        continue;
                    };
                    let units = standing.work_of(claim).units;
                    let have_landed = !units.is_empty()
                        && units.iter().all(|unit| standing.plan.has_landed(unit));
                    for answer in &given {
                        let stands: Stands = REPOSITORIES
                            .iter()
                            .map(|repository| ((*repository).to_owned(), answer.clone()))
                            .collect();
                        for runs in &found {
                            let step =
                                standing.target_step(milestone, target, &stands, runs.as_ref());
                            let is_met = matches!(step, Step::Is { state: TargetState::Met, .. });
                            let is_held = matches!(runs, Some(Runs::Holds { .. }));
                            let may_be = milestone.state == MilestoneState::Reached
                                || (is_held && have_landed);
                            prop_assert!(!is_met || may_be, "{target:?}: {step:?}");
                        }
                    }
                }
            }
        }
    }
}

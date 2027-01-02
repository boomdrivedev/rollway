//! Whether a milestone's target is met, and why: each rule in the order in
//! which the first that fits decides
//! (a-milestones-state-is-worked-out-and-only-its-reaching-is-stored;
//! timber-answers-what-runs-where-and-rollways-rules-take-the-answer).

use std::collections::{BTreeMap, BTreeSet};

use proptest::prelude::*;
use rollway_rules::amendments::put_on;
use rollway_rules::events::v1::UnitAmendment;
use rollway_rules::generate::{self, CLAIM, REPOSITORIES};
use rollway_rules::plan::intent_name;
use rollway_rules::{
    judge, Act, Amended, Milestone, MilestoneState, Runs, Standing, Stands, Step, Target,
    TargetState, Why,
};
use serde_json::{json, Value};

use crate::acts::{adds, id, in_words, on_channel, reason, HERE, LOADS, SAYS};

const THERE: &str = "acme/globe";
/// An older version of [`SAYS`].
const SAID: &str = "each-page-says-what-it-is@ffffffffffff";
/// A version of it that is neither.
const ANOTHER: &str = "each-page-says-what-it-is@eeeeeeeeeeee";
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

/// What is known where an amendment that stands puts the unit `n` on `claim`.
fn gives(n: u8, claim: &str) -> Amended {
    Amended {
        gives: BTreeMap::from([(id(n), BTreeSet::from([claim.to_owned()]))]),
        ..Amended::default()
    }
}

/// What is known where nobody can judge the amendment that puts the unit `n` on
/// `claim`.
fn not_judged(n: u8, claim: &str) -> Amended {
    let why = "the cloud judges its amendment".to_owned();
    Amended {
        not_judged: BTreeMap::from([(id(n), (BTreeSet::from([claim.to_owned()]), why))]),
        ..Amended::default()
    }
}

/// A row: what it holds, the standing, what the amendments say, what Boom
/// gives, what the caller found of the place, and what is next for a target of
/// [`SAYS`].
type Row = (
    &'static str,
    Standing,
    Amended,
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
    let elsewhere = |claim: &str| with(unit(3, claim, "merged"), json!({"repository": THERE}));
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
    let unjudged = || is(TargetState::NotKnown, Why::NotJudged);
    let as_planned = Amended::default;
    let withdrawn = || {
        let said = json!({"words": "Each claim holds.", "no_work": [no_work()]});
        with(proposal("withdrawn", &[], &[]), json!({"withdrawn": said}))
    };

    let rows: Vec<Row> = vec![
        (
            "3: a waiting proposal adds work, though all that there is landed",
            standing(&[merged()], "open", &[proposed(SAYS)]),
            as_planned(),
            nowhere.clone(),
            found(),
            waits(),
        ),
        (
            "3: a waiting proposal on another version",
            standing(&[merged()], "open", &[proposed(SAID)]),
            as_planned(),
            nowhere.clone(),
            found(),
            waits(),
        ),
        (
            "6: no unit names the claim",
            plan(&[unit(1, LOADS, "merged")]),
            as_planned(),
            everywhere.clone(),
            found(),
            none(0),
        ),
        (
            "6: the one unit was dropped",
            plan(&[unit(1, SAYS, "dropped")]),
            as_planned(),
            nowhere.clone(),
            found(),
            none(0),
        ),
        (
            "6: a unit on another version alone",
            plan(&[unit(1, SAID, "merged")]),
            as_planned(),
            nowhere.clone(),
            found(),
            none(1),
        ),
        (
            "4: a unit is queued",
            plan(&[merged(), unit(2, SAYS, "queued")]),
            as_planned(),
            nowhere.clone(),
            found(),
            landed(1, 2),
        ),
        (
            "4: a unit merged into an open bolt",
            plan(&[merged(), in_bolt()]),
            as_planned(),
            nowhere.clone(),
            found(),
            landed(1, 2),
        ),
        (
            "7: another repository has no answer, and the claim stands there",
            plan(&[merged(), elsewhere(LOADS)]),
            as_planned(),
            everywhere.clone(),
            found(),
            asks_planning(),
        ),
        (
            "7: a unit of another repository names another version",
            plan(&[merged(), elsewhere(SAID)]),
            as_planned(),
            nowhere.clone(),
            found(),
            asks_planning(),
        ),
        (
            "7: a reason in a waiting proposal is no answer yet",
            standing(
                &[merged(), elsewhere(LOADS)],
                "open",
                &[proposal("waiting", &[], &[no_work()])],
            ),
            as_planned(),
            everywhere.clone(),
            found(),
            asks_planning(),
        ),
        (
            "7: a reason in an approved proposal is an answer",
            standing(
                &[merged(), elsewhere(LOADS)],
                "open",
                &[proposal("approved", &[], &[no_work()])],
            ),
            as_planned(),
            everywhere.clone(),
            found(),
            met(),
        ),
        (
            "8: Boom gives no answer for another repository",
            plan(&[merged(), elsewhere(LOADS)]),
            as_planned(),
            unread,
            found(),
            not_known("boom did not answer"),
        ),
        (
            "8: nobody can tell what the place holds",
            plan(&[merged()]),
            as_planned(),
            nowhere.clone(),
            Some(Runs::NotKnown {
                why: "timber gave no answer".to_owned(),
            }),
            not_known("timber gave no answer"),
        ),
        (
            "9: the place holds a unit with no bolt that merged",
            plan(&[merged()]),
            as_planned(),
            nowhere.clone(),
            found(),
            met(),
        ),
        (
            "9: the place holds a unit whose bolt landed, beside a dropped one",
            standing(&[in_bolt(), unit(4, SAYS, "dropped")], "closed", &[]),
            as_planned(),
            nowhere.clone(),
            found(),
            met(),
        ),
        (
            "4: an amendment puts a unit at work on the version",
            plan(&[unit(1, SAID, "started")]),
            gives(1, SAYS),
            nowhere.clone(),
            found(),
            landed(0, 1),
        ),
        (
            "9: the same unit merged, and the place holds it",
            plan(&[unit(1, SAID, "merged")]),
            gives(1, SAYS),
            nowhere.clone(),
            found(),
            met(),
        ),
        (
            "9: a unit counts at its plan's version, though it was amended to a newer one",
            plan(&[merged()]),
            gives(1, ANOTHER),
            nowhere.clone(),
            found(),
            met(),
        ),
        (
            "5: nobody can judge what would have the one unit count",
            plan(&[unit(1, SAID, "merged")]),
            not_judged(1, SAYS),
            nowhere.clone(),
            found(),
            unjudged(),
        ),
        (
            "4: such a unit beside a queued one that counts",
            plan(&[unit(1, SAID, "merged"), unit(2, SAYS, "queued")]),
            not_judged(1, SAYS),
            nowhere.clone(),
            found(),
            landed(0, 1),
        ),
        (
            "5: such a unit beside a landed one that counts",
            plan(&[unit(1, SAID, "merged"), unit(2, SAYS, "merged")]),
            not_judged(1, SAYS),
            nowhere.clone(),
            found(),
            unjudged(),
        ),
        (
            "6: nobody can judge an amendment to a third version",
            plan(&[unit(1, SAID, "merged")]),
            not_judged(1, ANOTHER),
            nowhere.clone(),
            found(),
            none(1),
        ),
        (
            "7: a reason of a withdrawal that stands is an answer",
            standing(&[merged(), elsewhere(LOADS)], "open", &[withdrawn()]),
            as_planned(),
            everywhere.clone(),
            found(),
            met(),
        ),
    ];
    let target: Target = serde_json::from_value(on_channel(SPOT, SAYS, "stable")).unwrap();
    for (row, standing, amended, stands, runs, expected) in rows {
        let milestone = milestone(MilestoneState::Open, &[on_channel(SPOT, SAYS, "stable")]);
        let step = standing.target_step(&milestone, &target, &amended, &stands, runs.as_ref());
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
        let step = plan.target_step(
            milestone,
            &target,
            &Amended::default(),
            &Stands::new(),
            None,
        );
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
    let as_planned = Amended::default();

    let queued = standing(&[unit(1, SAYS, "queued"), there.clone()], "open", &[]);
    let step = queued.target_step(&open, &target, &as_planned, &Stands::new(), None);
    assert_eq!(
        step,
        is(TargetState::Left, Why::Landed { landed: 0, of: 1 })
    );

    let landed = standing(&[unit(1, SAYS, "merged"), there], "open", &[]);
    let step = landed.target_step(&open, &target, &as_planned, &Stands::new(), Some(&holds()));
    let repositories = vec![THERE];
    assert_eq!(step, Step::AskBoom { repositories });
    let step = landed.target_step(&open, &target, &as_planned, &stands(&[]), None);
    let units = vec![&landed.plan.units[0]];
    assert_eq!(step, Step::AskPlace { units });
}

/// What a target names and does not count: each unit whose work was dropped, by
/// itself or with its bolt, and the last reason that stands of each repository.
#[test]
fn a_target_names_what_was_dropped_and_why_a_repository_needs_no_work() {
    let in_bolt = with(unit(3, SAYS, "merged"), json!({"bolt": id(BOLT)}));
    let units = [
        unit(1, SAYS, "dropped"),
        unit(2, SAID, "dropped"),
        in_bolt,
        unit(4, LOADS, "merged"),
        unit(5, LOADS, "dropped"),
    ];
    let proposals = [
        proposal("approved", &[], &[reason(THERE, SAYS, "It has no page.")]),
        proposal("approved", &[], &[reason(HERE, SAYS, "Each page says it.")]),
        proposal(
            "approved",
            &[],
            &[reason(THERE, SAYS, "Its pages went away.")],
        ),
        proposal("approved", &[], &[reason(HERE, SAID, "An older reason.")]),
        proposal("waiting", &[], &[reason(THERE, SAYS, "Not answered yet.")]),
    ];
    let standing = standing(&units, "dropped", &proposals);
    let work = standing.work_of(SAYS, &gives(5, SAYS));
    let dropped: Vec<&str> = work.dropped.iter().map(|unit| unit.name.as_str()).collect();
    assert_eq!(dropped, ["unit-1", "unit-2", "unit-3", "unit-5"]);
    assert!(work.units.is_empty());
    assert!(work.not_judged.is_empty());
    assert_eq!(work.other_versions, 0);
    let reasons = work.no_work.iter();
    let mut reasons: Vec<(&str, &str)> = reasons
        .map(|reason| (reason.repository.as_str(), reason.why.as_str()))
        .collect();
    reasons.sort_unstable();
    let mut expected = [
        (HERE, "Each page says it."),
        (THERE, "Its pages went away."),
    ];
    expected.sort_unstable();
    assert_eq!(reasons, expected);
}

/// The versions that amendments give a unit for its targets: each of a chain,
/// and none of one that was refused or that follows such a one.
#[test]
fn a_target_takes_each_version_that_an_amendment_put_a_unit_on() {
    let amendment = |n: u8, follows: Option<u8>, claim: &str, replaces: &str| -> UnitAmendment {
        serde_json::from_value(json!({
            "id": id(n), "follows": follows.map(id), "claims": [{"claim": claim, "replaces": replaces}],
            "words": "Do it.", "change": "Nothing.", "made_by": null,
        }))
        .unwrap()
    };
    let chain = [
        amendment(1, None, SAYS, SAID),
        amendment(2, Some(1), ANOTHER, SAYS),
    ];
    let claims = [SAID.to_owned(), LOADS.to_owned()];
    let both = BTreeSet::from([SAYS.to_owned(), ANOTHER.to_owned()]);
    assert_eq!(put_on(&claims, &chain, &BTreeSet::new()), both);
    let refused = BTreeSet::from([id(1)]);
    assert_eq!(put_on(&claims, &chain, &refused), BTreeSet::new());
    assert_eq!(put_on(&claims, &[], &BTreeSet::new()), BTreeSet::new());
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
            let plan = standing.plan.units.iter();
            let each_is_amended = Amended {
                gives: plan
                    .map(|unit| (unit.id.clone(), BTreeSet::from([CLAIM.to_owned()])))
                    .collect(),
                ..Amended::default()
            };
            // One more than the drive has, so that each standing has one.
            for milestone in standing.milestones.iter().chain([&own]) {
                for target in &milestone.targets {
                    let Some(claim) = target.claim() else {
                        continue;
                    };
                    for amended in [&Amended::default(), &each_is_amended] {
                        let units = standing.work_of(claim, amended).units;
                        let have_landed = !units.is_empty()
                            && units.iter().all(|unit| standing.plan.has_landed(unit));
                        let asked = given.iter().flat_map(|answer| {
                            found.iter().map(move |runs| (answer, runs.as_ref()))
                        });
                        for (answer, runs) in asked {
                            let stands: Stands = REPOSITORIES
                                .iter()
                                .map(|repository| ((*repository).to_owned(), answer.clone()))
                                .collect();
                            let step =
                                standing.target_step(milestone, target, amended, &stands, runs);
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

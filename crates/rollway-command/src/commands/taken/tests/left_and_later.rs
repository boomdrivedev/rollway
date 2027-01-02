//! What a run's find leaves and what `waiting` calls later are one list: for
//! each state of a unit and of a proposal, and for each state of a rule's
//! intents, the two give one outcome. Each state is matched whole, so a new
//! one does not compile until it has its outcome here.

use std::collections::BTreeMap;
use std::sync::Arc;

use rollway_brief::{Brief, Claim, ClaimIntent, IntentState, Reason, Repository};
use rollway_rules::act::Answer as Answers;
use rollway_rules::waiting::Until;
use rollway_rules::{
    NewWork, Part, PartAnswer, PartsSet, Plan, Proposal, ProposalState, ProposedUnit, Try, TryEnd,
    Unit,
};

use weir_bounded::Halt;
use weir_resident::children::{Call, Ended, Run as Runs};

use super::*;
use crate::commands::amendments::asked_in;
use crate::commands::ask::{ask, Asked as ToAsk, Asking};
use crate::commands::Refused;
use crate::events::v1::WorkAttemptAmended;
use crate::planning::answers::moved;
use crate::planning::find::{self, Is as Sorted, Supersedes};
use crate::planning::open::OpenPlan;
use crate::planning::started;
use crate::planning::walk;

const NEWER: &str = "a-greeting-names-its-reader@111111111111";
const OLDER: &str = "a-greeting-names-its-reader@000000000000";
const OTHER: &str = "a-mail-goes-once@222222222222";

/// What becomes of a due rule: something names it already, a run can answer
/// it, or a run would leave it until something else is so.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Outcome {
    Taken,
    Answered,
    Left(Until),
}

/// Where the repository's proposal stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Proposes {
    None,
    Waits,
    PartSentBack,
}

const STATES: [UnitState; 5] = [
    UnitState::Queued,
    UnitState::Started,
    UnitState::CameBack,
    UnitState::Merged,
    UnitState::Dropped,
];
const PROPOSES: [Proposes; 3] = [Proposes::None, Proposes::Waits, Proposes::PartSentBack];

fn unit(n: u8, name: &str, rule: &str, state: UnitState) -> Unit {
    Unit {
        id: id(n),
        repository: ROLLWAY.to_owned(),
        bolt: None,
        name: name.to_owned(),
        kind: "chore".to_owned(),
        words: format!("The words of {name}."),
        points: 1,
        claims: vec![rule.to_owned()],
        waits: Vec::new(),
        state,
        waits_set: 0,
        entered_event: 0,
    }
}

fn proposed(does: Does, unit: Unit) -> ProposedUnit {
    ProposedUnit {
        does,
        id: unit.id,
        repository: unit.repository,
        bolt: unit.bolt,
        name: unit.name,
        kind: unit.kind,
        words: unit.words,
        points: unit.points,
        claims: unit.claims,
        waits: unit.waits,
    }
}

/// A plan of `units`, with a proposal that touches `touched` where one waits.
fn standing(units: Vec<Unit>, proposes: Proposes, touched: ProposedUnit) -> Standing {
    let mut standing = Standing {
        plan: Plan {
            units,
            ..Plan::default()
        },
        ..Standing::default()
    };
    if proposes == Proposes::None {
        return standing;
    }
    let proposal = id(0xa1);
    standing.proposals.push(Proposal {
        proposal: proposal.clone(),
        repositories: vec![ROLLWAY.to_owned()],
        bolts: Vec::new(),
        parts: vec![PartsSet {
            change: 0,
            parts: vec![Part {
                owner: None,
                intents: Vec::new(),
                bolts: Vec::new(),
                units: vec![touched.id.clone()],
            }],
        }],
        units: vec![touched],
        no_work: Vec::new(),
        milestones: Default::default(),
        left_out: Vec::new(),
        member_signed: false,
        withdrawn: None,
        changes: Vec::new(),
        state: rollway_rules::ProposalState::Waiting,
        answers: Vec::new(),
        must_read: 0,
        settled: Vec::new(),
        yeses: Vec::new(),
        last_no: 0,
        found: None,
    });
    if proposes == Proposes::PartSentBack {
        let part_hash = rollway_rules::signed::part_hash(&standing, &proposal, None).unwrap();
        standing.proposals[0].answers.push(PartAnswer {
            owner: None,
            answer: Answers::SentBack,
            changes: 0,
            part_hash,
        });
    }
    standing
}

/// The started units of `standing`, with the amendments `amended`, of which
/// none was refused.
fn at_work(standing: &Standing, amended: &[WorkAttemptAmended]) -> Vec<Started> {
    started::started(
        "local",
        (standing, &BTreeMap::new()),
        amended,
        &BTreeSet::new(),
    )
}

/// The amendment of the first attempt of the unit `0xc1` that puts [`NEWER`] in
/// the place of each version of `replaces`.
fn amended(replaces: &[&str]) -> WorkAttemptAmended {
    let pairs = replaces.iter();
    let pairs = pairs.map(|replaces| json!({"claim": NEWER, "replaces": replaces}));
    let amended = json!({
        "unit": id(0xc1), "host": null, "at": support::AT,
        "launch": rollway_rules::launch_id(
            "local", rollway_rules::act::WorkType::Unit, &id(0xc1), 1,
        ),
        "amendment": {
            "id": id(0x61), "follows": null, "made_by": support::PLACE,
            "claims": pairs.collect::<Vec<_>>(),
            "words": "The new words.", "change": "What to change.",
        },
    });
    serde_json::from_value(amended).unwrap()
}

/// `standing` with what [`NEWER`] took the place of, where it supersedes the claims
/// `superseded`, as Boom gives it of the units.
fn with_newest(standing: &Standing, superseded: &[&str]) -> Standing {
    let older = superseded.iter().map(|&one| one.to_owned()).collect();
    let supersedes = Supersedes::from([(NEWER.to_owned(), older)]);
    Standing {
        newest: Some(find::newest(&brief(), standing, &supersedes)),
        ..standing.clone()
    }
}

/// What `waiting` says of [`NEWER`] over `standing`.
fn by_waiting(standing: &Standing) -> Outcome {
    by_waiting_over(standing, &at_work(standing, &[]), &[])
}

/// The same where the started units stand as `started` gives them and the rule
/// supersedes the claims named `supersedes`.
fn by_waiting_over(standing: &Standing, started: &[Started], supersedes: &[&str]) -> Outcome {
    let standing = with_newest(standing, supersedes);
    let (units, a_proposal_waits) = units(&standing, ROLLWAY, started);
    let given = Given {
        rules: vec![Accepted {
            rule: NEWER.to_owned(),
            binds: Binds::WholeSystem,
            accepted_in: None,
            supersedes: supersedes.iter().map(|&name| name.to_owned()).collect(),
            intents: Vec::new(),
            held_in: Vec::new(),
            judged: Vec::new(),
            older_than_broker: false,
        }],
        repositories: vec![ROLLWAY.to_owned()],
        units,
        proposal_waits_in: a_proposal_waits
            .then(|| ROLLWAY.to_owned())
            .into_iter()
            .collect(),
        ..Given::default()
    };
    match waiting(&given).rules.remove(0).is {
        Is::Waits => Outcome::Answered,
        Is::Later { until } => Outcome::Left(until),
        Is::Planned => Outcome::Taken,
        is @ (Is::Planning | Is::NoWork | Is::Failed) => panic!("{is:?} with no run"),
    }
}

/// A brief of [`NEWER`], due in `ROLLWAY`.
fn brief() -> Brief {
    Brief {
        drive: "local".to_owned(),
        place: None,
        kinds: vec!["chore".to_owned()],
        repositories: vec![Repository {
            repository: ROLLWAY.to_owned(),
            owner: None,
            reasons: Vec::new(),
            claims: vec![claim(false, &[])],
            boom_point: None,
        }],
        intents: Vec::new(),
        refused_amendments: Vec::new(),
    }
}

/// What a run's find sorts and asks over `standing`, where the started units
/// stand as `started` gives them and the rule supersedes the claims `superseded`.
/// Boom is asked of that only where the find says so.
fn finds(
    standing: &Standing,
    started: &[Started],
    superseded: &[&str],
) -> (Vec<find::Due>, walk::Questions) {
    let again = find::asked_of_each(standing);
    let brief = brief();
    let standing = started::resting(&with_newest(standing, superseded), started);
    let plans = [OpenPlan::of(&standing, ROLLWAY, &[])];
    let older: Vec<String> = superseded.iter().map(|&one| one.to_owned()).collect();
    let asked = find::may_supersede(&brief, &plans).into_iter();
    let supersedes: Supersedes = asked.map(|rule| (rule.to_owned(), older.clone())).collect();
    let (due, unplanned) = find::due(&brief, &plans, (started, &again), &supersedes);
    assert_eq!(unplanned, []);
    let sorted = find::Sorted {
        due: &due,
        started,
        supersedes: &supersedes,
    };
    let packets = find::packets(&brief, &standing, 0, &[], &sorted);
    (due, packets)
}

/// What a run's find makes of [`NEWER`] over `standing`.
fn by_find(standing: &Standing) -> Outcome {
    let (due, packets) = finds(standing, &at_work(standing, &[]), &[]);
    let Some(one) = due.first() else {
        return Outcome::Taken;
    };
    let held = find::held(&due, &packets);
    match (one.is, held.first()) {
        (Sorted::New, None) => Outcome::Answered,
        (Sorted::Changed, None) if !packets.questions.is_empty() => Outcome::Answered,
        (Sorted::Changed, Some(held)) => Outcome::Left(held.until.clone().unwrap()),
        left => panic!("a rule left with no kind of later: {left:?}"),
    }
}

fn claim(held: bool, intents: &[IntentState]) -> Claim {
    let intents = intents.iter().map(|state| ClaimIntent {
        intent: "a-reader-is-greeted@5e6f7a8b9c0d".to_owned(),
        state: *state,
        owner: None,
    });
    Claim {
        claim: NEWER.to_owned(),
        statement: "A greeting names its reader.".to_owned(),
        held,
        intents: intents.collect(),
    }
}

/// A unit of the plan on an older version of the rule, in each state, with no
/// proposal, beside one that waits, and beside one with a part sent back.
#[test]
fn a_unit_in_each_state() {
    for state in STATES {
        for proposes in PROPOSES {
            let beside = proposed(Does::Add, unit(0xc9, "send", OTHER, UnitState::Queued));
            let standing = standing(vec![unit(0xc1, "greet", OLDER, state)], proposes, beside);
            let outcome = match (state, proposes) {
                (UnitState::Queued, Proposes::None) => Outcome::Answered,
                (UnitState::Queued, Proposes::Waits | Proposes::PartSentBack) => {
                    Outcome::Left(Until::AWaitingProposalHasEnded)
                }
                // Its amendment changes no plan, so no proposal is in its way.
                (UnitState::Started, _) => Outcome::Answered,
                (UnitState::CameBack, _) => Outcome::Left(Until::AStartedUnitHasEnded),
                (UnitState::Merged | UnitState::Dropped, _) => Outcome::Answered,
            };
            let at = format!("{state:?}, {proposes:?}");
            assert_eq!(by_waiting(&standing), outcome, "waiting: {at}");
            assert_eq!(by_find(&standing), outcome, "find: {at}");
        }
    }
}

/// A claim that a started unit is behind is not planned, though another unit
/// names it: at an older version, or at a claim that it supersedes. Once the
/// attempt has its amendment, it is.
#[test]
fn a_claim_that_a_started_unit_is_behind() {
    let at_work_on = |rule| unit(0xc1, "greet", rule, UnitState::Started);
    let beside = || unit(0xc2, "greet-again", NEWER, UnitState::Queued);
    let none = proposed(Does::Add, beside());
    let of = |units| standing(units, Proposes::None, none.clone());

    let behind = of(vec![at_work_on(OLDER), beside()]);
    assert_eq!(by_waiting(&behind), Outcome::Answered);
    let started = at_work(&behind, &[amended(&[OLDER])]);
    assert_eq!(by_waiting_over(&behind, &started, &[]), Outcome::Taken);

    let on_another = of(vec![at_work_on(OTHER), beside()]);
    let started = at_work(&on_another, &[]);
    let supersedes = |names| by_waiting_over(&on_another, &started, names);
    assert_eq!(supersedes(&[]), Outcome::Taken);
    assert_eq!(supersedes(&["a-mail-goes-once"]), Outcome::Answered);
}

/// A unit that is tried again after a try that had an amendment: a run is started
/// for the rule and its find asks of the unit, also where another unit names the
/// rule, but while a proposal waits. The question gives what the
/// amendment said. Once the plan has an answer, the unit waits for nothing, and
/// where the amendment was refused it waits as any queued one does whose rule was
/// replaced. It makes no difference how the try ended.
#[test]
fn a_unit_that_waits_for_planning() {
    let again = |claim, is_beside: bool, proposes, outcome, refused: &BTreeSet<String>| {
        let mut all = vec![unit(0xc1, "greet", claim, UnitState::Queued)];
        if is_beside {
            all.push(unit(0xc2, "greet-again", NEWER, UnitState::Queued));
        }
        let touched = proposed(Does::Add, unit(0xc9, "send", OTHER, UnitState::Queued));
        let mut standing = standing(all, proposes, touched);
        let written = [amended(&[OLDER])];
        let launch = written[0].launch.0.clone();
        let ended = Try {
            launch,
            outcome,
            words: None,
            head: None,
            asked: None,
            asked_member: None,
            asked_place: None,
        };
        standing.tries.insert(id(0xc1), vec![ended]);
        let known = standing.amended_tries(&written, refused);
        standing.with_amended(&known)
    };
    let none = BTreeSet::new();
    let dropped = TryEnd::Dropped;
    for is_beside in [false, true] {
        for proposes in PROPOSES {
            let at = format!("beside another: {is_beside}, {proposes:?}");
            let standing = again(OLDER, is_beside, proposes, dropped, &none);
            assert!(standing.waits_for_planning(&standing.plan.units[0]));
            let outcome = match proposes {
                Proposes::None => Outcome::Answered,
                Proposes::Waits | Proposes::PartSentBack => {
                    Outcome::Left(Until::AWaitingProposalHasEnded)
                }
            };
            assert_eq!(by_waiting(&standing), outcome, "waiting: {at}");
            assert_eq!(by_find(&standing), outcome, "find: {at}");
        }
        let standing = again(OLDER, is_beside, Proposes::None, dropped, &none);
        let (_, packets) = finds(&standing, &[], &[]);
        let [question] = &packets.questions[..] else {
            panic!("one question asks of the unit: {packets:?}");
        };
        assert!(!question.begun);
        let told = walk::AmendedBefore {
            claims: vec![NEWER.to_owned()],
            words: "The new words.".to_owned(),
            change: "What to change.".to_owned(),
        };
        assert_eq!(question.amended_before, [told]);

        let answered = again(NEWER, is_beside, Proposes::None, dropped, &none);
        assert!(!answered.waits_for_planning(&answered.plan.units[0]));
        assert_eq!(by_waiting(&answered), Outcome::Taken);
        assert_eq!(by_find(&answered), Outcome::Taken);
    }
    for outcome in [TryEnd::Dropped, TryEnd::Refused, TryEnd::Canceled] {
        let standing = again(OLDER, true, Proposes::None, outcome, &none);
        assert!(standing.waits_for_planning(&standing.plan.units[0]));
        assert_eq!(by_waiting(&standing), Outcome::Answered);
    }
    let refused = BTreeSet::from([amended(&[OLDER]).amendment.id]);
    let standing = again(OLDER, true, Proposes::None, dropped, &refused);
    assert!(!standing.waits_for_planning(&standing.plan.units[0]));
    assert_eq!(by_waiting(&standing), Outcome::Answered);
    assert_eq!(by_find(&standing), Outcome::Answered);
    let (_, packets) = finds(&standing, &[], &[]);
    assert_eq!(packets.questions.len(), 1);
    assert_eq!(packets.questions[0].amended_before, []);
}

/// A unit that came back on an older version, beside another unit that names the
/// rule: the rule is later until a member answered for the unit, for a run's find
/// as for what starts one.
#[test]
fn a_unit_that_came_back_beside_one_that_names_the_rule() {
    let back = unit(0xc1, "greet", OLDER, UnitState::CameBack);
    let beside = unit(0xc2, "greet-again", NEWER, UnitState::Queued);
    let none = proposed(Does::Add, beside.clone());
    let standing = standing(vec![back, beside], Proposes::None, none);
    let later = Outcome::Left(Until::AStartedUnitHasEnded);
    assert_eq!(by_waiting(&standing), later);
    assert_eq!(by_find(&standing), later);
}

/// However many runs found that a rule needs no work, an ask never says it of one
/// that a unit waits for planning on, nor of one that a unit which came back is
/// behind.
#[test]
fn a_rule_that_a_unit_is_behind_never_needs_no_work() {
    let states = [UnitIs::Started, UnitIs::WaitsForPlanning, UnitIs::CameBack];
    for state in states {
        for (runs, waits) in [(0, false), (1, false), (2, false), (3, false), (1, true)] {
            let run = Run {
                repository: ROLLWAY.to_owned(),
                rules: vec![NEWER.to_owned()],
                came_to: CameTo::FoundNothing,
                began_at: None,
            };
            let given = Given {
                rules: vec![accepted(NEWER, ROLLWAY, None, None)],
                repositories: vec![ROLLWAY.to_owned()],
                units: vec![Named {
                    repository: ROLLWAY.to_owned(),
                    rules: vec![OLDER.to_owned()],
                    state: Some(state),
                    older_than_broker: false,
                    since: None,
                }],
                proposal_waits_in: waits.then(|| ROLLWAY.to_owned()).into_iter().collect(),
                runs: vec![run; runs],
                ..Given::default()
            };
            let is = waiting(&given).rules.remove(0).is;
            let says_nothing = matches!(is, Is::Waits | Is::Later { .. });
            assert!(says_nothing, "{state:?}, {runs} runs: {is:?}");
        }
    }
}

/// What a unit of the table names of [`NEWER`], and how it stands.
#[derive(Clone, Copy, Debug)]
struct On {
    older: bool,
    newer: bool,
    /// How many claims that the rule supersedes.
    superseded: usize,
    state: UnitState,
    /// Whether another unit names the rule's new version.
    beside: bool,
}

/// Each unit by each set of versions that it can name of a rule and of what the
/// rule supersedes, started and queued, alone and beside a unit on the new
/// version. Each unit is asked of whenever one of its claims is behind the rule,
/// whatever else names the new version. The question names each claim that is
/// behind, and its one answer replaces them all: the next find asks nothing, and
/// nothing waits.
#[test]
fn every_unit_on_a_rule_is_answered_once() {
    use UnitState::{Queued, Started};
    let on = |older, newer, superseded, state, beside| On {
        older,
        newer,
        superseded,
        state,
        beside,
    };
    let mut cases = vec![
        (
            "a started unit on a superseded claim beside one on the rule".to_owned(),
            on(false, false, 1, Started, true),
        ),
        (
            "a started unit on the rule's old version and on a superseded claim".to_owned(),
            on(true, false, 1, Started, false),
        ),
    ];
    let both = [false, true];
    for older in both {
        for newer in both {
            for superseded in 0..=2 {
                for state in [Started, Queued] {
                    for beside in both {
                        let case = on(older, newer, superseded, state, beside);
                        cases.push((format!("{case:?}"), case));
                    }
                }
            }
        }
    }
    for (named, case) in cases {
        answered_once(&named, case);
    }
}

fn answered_once(named: &str, case: On) {
    const THIRD: &str = "a-letter-goes-once@333333333333";
    const UNRELATED: &str = "a-key-is-used@444444444444";
    // Boom gives another version of each than the unit names.
    const SUPERSEDES: [&str; 2] = [
        "a-mail-goes-once@999999999999",
        "a-letter-goes-once@999999999999",
    ];
    let mut behind = Vec::new();
    behind.extend(case.older.then_some(OLDER));
    behind.extend(&[OTHER, THIRD][..case.superseded]);
    let mut greet = unit(0xc1, "greet", UNRELATED, case.state);
    greet
        .claims
        .extend(behind.iter().map(|&one| one.to_owned()));
    greet.claims.extend(case.newer.then(|| NEWER.to_owned()));
    let mut units = vec![greet];
    if case.beside {
        units.push(unit(0xc2, "greet-again", NEWER, UnitState::Queued));
    }
    let none = proposed(Does::Add, units[0].clone());
    let mut standing = standing(units, Proposes::None, none);
    let mut started = at_work(&standing, &[]);

    let is_covered = case.newer || case.beside;
    let is_asked = !behind.is_empty();
    let (due, packets) = finds(&standing, &started, &SUPERSEDES);
    let waits = by_waiting_over(&standing, &started, &SUPERSEDES);
    assert_eq!(packets.questions.len(), usize::from(is_asked), "{named}");
    if !is_asked {
        // No unit has it: new work, which a session plans.
        let is = due.first().map(|due| due.is);
        let (new, outcome) = if is_covered {
            (None, Outcome::Taken)
        } else {
            (Some(Sorted::New), Outcome::Answered)
        };
        assert_eq!((is, waits), (new, outcome), "{named}");
        return;
    }
    assert_eq!(waits, Outcome::Answered, "{named}");
    let rules = &packets.questions[0].rules;
    let names: Vec<&str> = rules.iter().map(|rule| rule.names.as_str()).collect();
    assert_eq!(names, behind, "{named}");
    assert!(rules.iter().all(|rule| rule.claim == NEWER), "{named}");

    if case.state == UnitState::Started {
        started = at_work(&standing, &[amended(&names)]);
    } else {
        let claims = &standing.plan.units[0].claims;
        standing.plan.units[0].claims = moved(&brief(), ROLLWAY, claims, rules);
    }
    let (due, packets) = finds(&standing, &started, &SUPERSEDES);
    assert_eq!((due, packets.questions), (vec![], vec![]), "{named}");
    let waits = by_waiting_over(&standing, &started, &SUPERSEDES);
    assert_eq!(waits, Outcome::Taken, "{named}");
}

/// A unit that the proposal itself touches: one that it adds on an older
/// version, and a queued one of the plan that it changes to the rule's
/// version, moves or drops. The unit of the plan waits until a member answered for
/// the proposal, also where that puts it on the rule's version. A part sent back
/// starts its own run, which asks what becomes of each unit of the part, so the rule
/// is later for every other.
#[test]
fn a_unit_that_the_proposal_touches() {
    const LATER: Outcome = Outcome::Left(Until::AWaitingProposalHasEnded);
    let queued = |rule| unit(0xc1, "greet", rule, UnitState::Queued);
    for (does, rule, sent_back) in [
        (Does::Add, OLDER, Outcome::Answered),
        (Does::Change, NEWER, LATER),
        (Does::Move, OLDER, LATER),
        (Does::Drop, OLDER, LATER),
    ] {
        for (proposes, outcome, found) in [
            (Proposes::Waits, LATER, LATER),
            (Proposes::PartSentBack, sent_back, Outcome::Answered),
        ] {
            let of_plan = if does == Does::Add {
                Vec::new()
            } else {
                vec![queued(OLDER)]
            };
            let standing = standing(of_plan, proposes, proposed(does, queued(rule)));
            let at = format!("{does:?}, {proposes:?}");
            assert_eq!(by_waiting(&standing), outcome, "waiting: {at}");
            assert_eq!(by_find(&standing), found, "find: {at}");
        }
    }
}

/// A unit that names the rule and that a cancel for another rule ended: once
/// its proposal is approved, the rule waits again and the next find has it as
/// new work, though a run planned it before.
#[test]
fn the_other_rule_of_a_cancelled_unit() {
    let of_plan = unit(0xc1, "greet", NEWER, UnitState::Dropped);
    let cancelled = proposed(Does::Drop, of_plan.clone());
    let mut standing = standing(vec![of_plan], Proposes::Waits, cancelled);
    standing.proposals[0].state = ProposalState::Approved;
    let (units, a_proposal_waits) = units(&standing, ROLLWAY, &[]);
    assert_eq!(units[0].state, Some(UnitIs::DroppedByPlan));
    assert!(!a_proposal_waits);
    let given = Given {
        rules: vec![Accepted {
            rule: NEWER.to_owned(),
            binds: Binds::WholeSystem,
            accepted_in: None,
            supersedes: Vec::new(),
            intents: Vec::new(),
            held_in: Vec::new(),
            judged: Vec::new(),
            older_than_broker: false,
        }],
        repositories: vec![ROLLWAY.to_owned()],
        units,
        runs: vec![Run {
            repository: ROLLWAY.to_owned(),
            rules: vec![NEWER.to_owned()],
            came_to: CameTo::WrotePlan,
            began_at: None,
        }],
        ..Given::default()
    };
    assert_eq!(waiting(&given).rules[0].is, Is::Waits);
    assert_eq!(by_find(&standing), Outcome::Answered);
}

/// Each set of states of a rule's intents, for a rule that held before and one
/// that did not, as the terminal gives it: the walk leaves it unplanned exactly
/// where it is later until an intent is in progress. One from no intent, which
/// Boom's store does not say was judged, is later until a member asks, and the
/// run of that ask plans it.
#[test]
fn intents_in_each_state() {
    use IntentState::{Canceled, Done, InProgress, Proposed};
    let every = [Proposed, InProgress, Done, Canceled];
    for (held, set) in (0..32u8).map(|n| (n & 16 != 0, n)) {
        let of = every.iter().enumerate();
        let of = of.filter(|(at, _)| set & (1 << at) != 0);
        let states: Vec<IntentState> = of.map(|(_, state)| *state).collect();
        let claim = claim(held, &states);
        let given = Given {
            rules: vec![accepted(NEWER, ROLLWAY, Some(&claim), None)],
            repositories: vec![ROLLWAY.to_owned()],
            ..Given::default()
        };
        let is = if walk::unplanned(&claim).is_some() {
            Is::Later {
                until: Until::AnIntentIsInProgress,
            }
        } else if states.is_empty() && !held {
            Is::Later {
                until: Until::AMemberAsks,
            }
        } else {
            Is::Waits
        };
        assert_eq!(waiting(&given).rules[0].is, is, "{held}, {states:?}");
    }
}

/// The terminal gives a rule as the shared cases give it, which the browser's
/// module is held to, and so gets their answer.
#[test]
fn the_terminal_gives_a_rule_as_the_shared_cases_do() {
    use IntentState::{Done, InProgress};
    let cases = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules/tests/waiting");
    for (case, intents) in [
        ("a-rule-from-no-intent-that-was-not-judged", vec![]),
        (
            "a-rule-of-an-intent-in-progress-that-was-not-judged",
            vec![InProgress],
        ),
        (
            "a-rule-of-an-intent-that-is-done-and-that-was-not-judged",
            vec![Done],
        ),
    ] {
        let text = std::fs::read_to_string(cases.join(format!("{case}.json"))).unwrap();
        let case: Value = serde_json::from_str(&text).unwrap();
        let mut given: Given = serde_json::from_value(case["given"].clone()).unwrap();
        let rule = given.rules[0].rule.clone();
        let repository = given.repositories[0].clone();
        let of_terminal = accepted(&rule, &repository, Some(&claim(false, &intents)), None);
        assert_eq!(of_terminal, given.rules[0], "{intents:?}");
        given.rules = vec![of_terminal];
        let answer = serde_json::to_value(waiting(&given)).unwrap();
        assert_eq!(answer, case["answer"], "{intents:?}");
    }
}

/// A rule of which no intent is in progress, with a unit that waits for its plan: the
/// run of a member's ask asks of the unit, and any other run leaves the rule
/// unplanned. So it does where no unit waits for it.
#[test]
fn an_ask_answers_for_a_unit_with_no_intent_in_progress() {
    let written = [amended(&[OLDER])];
    let queued = unit(0xc1, "greet", OLDER, UnitState::Queued);
    let none = proposed(Does::Add, queued.clone());
    let mut again = standing(vec![queued], Proposes::None, none);
    let before = again.clone();
    let ended = Try {
        launch: written[0].launch.0.clone(),
        outcome: TryEnd::Dropped,
        words: None,
        head: None,
        asked: None,
        asked_member: None,
        asked_place: None,
    };
    again.tries.insert(id(0xc1), vec![ended]);
    let known = again.amended_tries(&written, &BTreeSet::new());
    let again = again.with_amended(&known);
    for (standing, why, is_asked) in [
        (&again, "asked", true),
        (&again, "not-holding", false),
        (&before, "asked", false),
    ] {
        let mut brief = brief();
        brief.repositories[0].claims = vec![claim(false, &[IntentState::Done])];
        brief.repositories[0].reasons = vec![Reason {
            why: why.to_owned(),
            link: None,
        }];
        let plans = [OpenPlan::of(standing, ROLLWAY, &[])];
        let own = BTreeSet::from([id(0xc1)]);
        let supersedes = Supersedes::new();
        let (due, unplanned) = find::due(&brief, &plans, (&[], &own), &supersedes);
        let sorted = find::Sorted {
            due: &due,
            started: &[],
            supersedes: &supersedes,
        };
        let packets = find::packets(&brief, standing, 0, &[], &sorted);
        assert_eq!(packets.questions.len(), usize::from(is_asked), "{why}");
        assert_eq!(unplanned.is_empty(), is_asked, "{why}");
        assert_eq!(packets.unplanned.is_empty(), is_asked, "{why}");
    }
}

/// The programs of an ask: `flume launch` gives a place whatever its arguments,
/// and the script answers every other call.
#[derive(Clone)]
struct Launches(Scripted);

impl Runs for Launches {
    fn output(&self, call: Call, halt: &Halt) -> std::io::Result<Ended> {
        let arguments = call.command().get_args();
        let arguments: Vec<&str> = arguments.map(|one| one.to_str().unwrap()).collect();
        if arguments.first() == Some(&"launch") {
            let place = json!({"launched": {"place": {
                "place": "/places/own", "store_id": id(0x71), "identity": "rollway/plan@9",
            }}});
            let said = Said::code(0).stdout(place.to_string());
            self.0.script("flume", &arguments, said);
        }
        self.0.output(call, halt)
    }
}

/// Programs over which a member asks for [`CLAIM`] in [`ROLLWAY`]: the rule's one
/// intent is done, and Boom has the versions `held`, the first of each name in force.
fn asks_for_a_done_rule(held: &[&str]) -> Launches {
    let programs = flume(None);
    let gives = |program: &str, arguments: &[&str], answer: Value| {
        let said = Said::code(0).stdout(answer.to_string());
        programs.script(program, arguments, said);
    };
    let (name, version) = CLAIM.split_once('@').unwrap();
    let remote = format!("github.com/{ROLLWAY}");
    let registers = json!({"repositories": [{"name": "rollway", "remote": remote}]});
    gives("boom", &["repo", "show", "--json"], registers);
    let stands = json!({"claims": [{
        "name": name, "kind": "decision", "version": version, "statement": "The rule's words.",
    }]});
    gives(
        "boom",
        &["query", "--repository", "rollway", "--json"],
        stands,
    );
    let whole = json!({
        "statement": "The rule's words.", "decided_in": 4725,
        "intents": [{
            "intent": "a-reader-is-greeted", "version": "5e6f7a8b9c0d",
            "subject": "A reader is greeted.", "state": "done",
        }],
    });
    gives("boom", &["show", CLAIM, "--json"], whole);
    let kinds = json!({"status": {"places": [], "repositories": [
        {"repository": FOLDER, "kinds": [{"kind": "flume/chore@2", "lands": true}]},
    ]}});
    let bound = ["status", "--binding", "--json", "--repository", FOLDER];
    gives("flume", &bound, kinds);
    support::holds_in_boom(&programs, held);
    let (code, none) = support::boom_shows(held, record_name(OTHER));
    let said = Said::code(code).stdout(none.to_string());
    programs.script("boom", &["show", record_name(OTHER), "--json"], said);
    Launches(programs)
}

/// An ask for a rule whose one intent is done, where a unit that never started is on
/// an older version of it: its run is launched, and the ask says nothing of the run
/// that planned the rule before. Where Boom gives no word of another rule of the
/// unit, the ask goes on and says so. Where it does not have the version that the
/// unit names, nothing is launched, and the words say what Boom does not give.
#[test]
fn an_ask_for_the_rule_of_a_queued_unit() {
    let name = record_name(CLAIM);
    let older = format!("{name}@000000000000");
    for (named, held, is_on_another, is_launched) in [
        ("both are read", vec![CLAIM, &older], false, true),
        ("another rule is not read", vec![CLAIM, &older], true, true),
        ("its version is not read", vec![CLAIM], false, false),
    ] {
        let older = older.clone();
        let programs = asks_for_a_done_rule(&held);
        kit::run(Setup::default(), move |kit| async move {
            let mut host = support::host(&kit, "");
            host.run = Box::new(programs.clone());
            let mut waits = support::no_bolt(&id(0xc1), "tidy");
            waits["claims"] = json!([older]);
            if is_on_another {
                waits["claims"] = json!([older, OTHER]);
            }
            let mut beside = support::no_bolt(&id(0xc2), "tidy-again");
            beside["claims"] = json!([CLAIM]);
            support::approved(&host, id(0xa1), &[], &[waits, beside]).await;
            let planned = json!({
                "repositories": [ROLLWAY], "place": null, "boom_point": 4725, "no_work": [], "at": support::AT,
            });
            support::write(&host, "v1.RepositoriesPlanned", planned).await;

            let read = asked_in(&host.store, &*host.run, ROLLWAY).await;
            let mut asking = Asking {
                drive: crate::drive::local(),
                run: Box::new(programs.clone()),
                ids: Box::new(|| Ok(id(0x70))),
                new_work: Arc::new(|_| NewWork::Starts),
                refused: Box::new(move |_| read.clone()),
            };
            let asked = ToAsk {
                repository: ROLLWAY.to_owned(),
                claims: vec![record_name(CLAIM).to_owned()],
                folder: Some(FOLDER.into()),
                ..ToAsk::default()
            };
            let outcome = ask(&mut asking, &asked);
            if !is_launched {
                let Err(Refused::Words(words)) = outcome else {
                    panic!("{named}: it is not refused");
                };
                assert!(words.contains("nothing was launched"), "{named}: {words}");
                let says = "it is not known whether a unit waits for the plan of one";
                assert!(words.contains(says), "{named}: {words}");
                assert!(
                    words.contains("gives no version 000000000000"),
                    "{named}: {words}"
                );
                return;
            }
            let Ok((mut answer, run)) = outcome else {
                panic!("{named}: nothing was launched");
            };
            told(&host, &mut answer, &run).await;
            assert_eq!(answer.json["already"], json!([]), "{named}");
            let text = answer.text();
            assert!(!text.contains("planned already in"), "{named}: {text}");
            let unread = &answer.json["already_unread"];
            if is_on_another {
                let why = format!("no claim has the name {}", record_name(OTHER));
                assert!(unread.as_str().unwrap().contains(&why), "{named}: {unread}");
            } else {
                assert_eq!(*unread, Value::Null, "{named}");
            }
        });
    }
}

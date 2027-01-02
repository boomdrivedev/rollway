//! The rules' properties, each over every standing that a sequence of
//! acts makes from an empty plan (a-rule-over-every-input-is-one-property-test):
//! a refused act names a rule and changes nothing, the plan keeps its shape
//! after each taken act, a refused move's or drop's offer, made in order,
//! is taken with the refused change after it, a part's answer closes the bolts
//! that the rules said before it, the next elaborations keep
//! their shape apart from the plan, a bolt set manual stays manual, each
//! owner names a bolt, a proposal ends just where nothing of it waits, no unit that
//! waits in one is in the plan, no answer changes its hash, the units
//! whose turn has come are the starts that the rules take outside bolts that
//! came back, and none has its turn while its drive joins a cloud. The crate's generator
//! (`generate`, which the store's property test takes too) gives each
//! sequence as the store's log holds its events, each picked against the
//! standing as it stands, and each is read here as the rules read it. An
//! example test beside each property shows a reader what it holds.

use std::collections::BTreeSet;

use proptest::prelude::*;
use rollway_rules::act::{
    AddUnit, Answer, AnswerElaboration, AnswerPart, AnswerProposal, ChangeProposal, MoveBolt,
    MoveTo, OnBolt, OnUnit, OwnBolt, Propose, ProposeElaboration, Read, SetParts, SetPolicy,
};
use rollway_rules::generate::{self, Event, Fresh, Seed, INTENTS, OWNERS, REPOSITORIES};
use rollway_rules::signed::{elaboration_hash, part_hash, proposal_hash};
use rollway_rules::{
    held_back, judge, turns, Act, AmendedTry, BoltState, Change, Does, Elaboration,
    ElaborationState, Given, How, NewWork, Newest, Offered, OwnerSource, Part, PartStanding,
    PartState, Policy, ProposalState, ProposedBolt, Refusal, Rule, Standing, Unit, UnitState,
};
use serde_json::json;
use time::OffsetDateTime;

/// The act of `event`, which every generated event is.
fn read(event: &Event) -> Act {
    Act::from_event(&event.name, event.args.clone())
        .unwrap_or_else(|unreadable| panic!("{event:?} does not read: {unreadable:?}"))
}

/// Why `standing`'s plan is out of shape, if it is: a unit in a bolt of
/// another repository, a unit that waits for itself, a queued unit that
/// waits for a unit that is not in its bolt and has not landed, but for a
/// unit in no bolt that waits for another of its repository, an open bolt
/// that is not once in its repository's line or a closed bolt in one, a bolt
/// that came back and is closed or has no try that merged nothing, one that
/// has started and came back or is not open, or a
/// repository in two waiting proposals.
fn out_of_shape(standing: &Standing) -> Option<String> {
    let plan = &standing.plan;
    for unit in &plan.units {
        if let Some(bolt) = &unit.bolt {
            match plan.bolt(bolt) {
                None => return Some(format!("unit {} is in no bolt {bolt}", unit.id)),
                Some(held) if held.repository != unit.repository => {
                    return Some(format!(
                        "unit {} is in a bolt of another repository",
                        unit.id
                    ));
                }
                Some(_) => {}
            }
        }
        if reaches(standing, &unit.id, &unit.id, &mut Vec::new()) {
            return Some(format!("unit {} waits for itself", unit.id));
        }
        if unit.state == UnitState::Queued {
            for wait in &unit.waits {
                let in_reach = plan
                    .unit(wait.unit())
                    .is_some_and(|waited| match &waited.bolt {
                        _ if !wait.is_merged() => unit.bolt.is_none() || waited.bolt != unit.bolt,
                        None => {
                            waited.state == UnitState::Merged
                                || (unit.bolt.is_none() && waited.repository == unit.repository)
                        }
                        Some(bolt) if unit.bolt.as_ref() == Some(bolt) => true,
                        Some(bolt) => {
                            let bolt = plan.bolt(bolt).unwrap();
                            waited.state == UnitState::Merged && bolt.state == BoltState::Closed
                        }
                    });
                if !in_reach {
                    return Some(format!("unit {} waits across bolts for {wait:?}", unit.id));
                }
            }
        }
    }
    for bolt in &plan.bolts {
        if bolt.came_back && standing.bolt_came_back(&bolt.bolt).is_none() {
            return Some(format!("bolt {} is back from no try", bolt.bolt));
        }
        if bolt.started && (bolt.came_back || !bolt.is_open()) {
            return Some(format!("bolt {} has started and has ended", bolt.bolt));
        }
        let places = plan
            .lines
            .values()
            .flatten()
            .filter(|id| **id == bolt.bolt)
            .count();
        let in_own = plan
            .lines
            .get(&bolt.repository)
            .is_some_and(|line| line.contains(&bolt.bolt));
        let holds = if bolt.is_open() {
            places == 1 && in_own
        } else {
            places == 0
        };
        if !holds {
            return Some(format!(
                "bolt {} stands {places} times in the lines",
                bolt.bolt
            ));
        }
    }
    for line in plan.lines.values() {
        for id in line {
            if plan.bolt(id).is_none() {
                return Some(format!("the line holds no bolt {id}"));
            }
        }
    }
    for repository in REPOSITORIES {
        let waiting = standing
            .proposals
            .iter()
            .filter(|proposal| proposal.waits() && proposal.covers(repository))
            .count();
        if waiting > 1 {
            return Some(format!("{repository} is in {waiting} waiting proposals"));
        }
    }
    None
}

/// Whether `target` is reached from the units that `from` waits for.
fn reaches(standing: &Standing, from: &str, target: &str, seen: &mut Vec<String>) -> bool {
    let Some(unit) = standing.plan.unit(from) else {
        return false;
    };
    for wait in &unit.waits {
        // Work runs somewhere only once its whole bolt has landed.
        let waited = standing.plan.unit(wait.unit());
        let bolt = waited.and_then(|waited| waited.bolt.as_ref());
        let bolt = bolt.filter(|_| !wait.is_merged());
        let beside = standing.plan.units.iter().filter(|unit| {
            unit.id == wait.unit()
                || (bolt.is_some()
                    && unit.bolt.as_ref() == bolt
                    && unit.state != UnitState::Dropped)
        });
        for waited in beside {
            if waited.id == target {
                return true;
            }
            if !seen.contains(&waited.id) {
                seen.push(waited.id.clone());
                if reaches(standing, &waited.id, target, seen) {
                    return true;
                }
            }
        }
    }
    false
}

/// Why the next elaborations of `after`, which `act` left from `before`,
/// are out of shape, if they are: an intent with two of one name that wait or
/// are open, one sent back or dropped that changed, one that is gone or waits
/// again, an elaboration's act that
/// changed the plan or the proposals, or an act on the plan or a proposal
/// that changed an elaboration.
fn elaborations_out_of_shape(before: &Standing, act: &Act, after: &Standing) -> Option<String> {
    for intent in INTENTS {
        let named = after.elaborations.iter().filter(|elaboration| {
            use ElaborationState::{Approved, Waiting};
            matches!(elaboration.state, Waiting | Approved) && elaboration.covers(intent)
        });
        let mut names = BTreeSet::new();
        if let Some(twice) = named.into_iter().find(|each| !names.insert(&each.subject)) {
            return Some(format!("{intent} has two named {:?}", twice.subject));
        }
    }
    for held in &before.elaborations {
        use ElaborationState::{Dropped, SentBack};
        let now = after.elaboration(&held.elaboration);
        let is_over = matches!(held.state, SentBack | Dropped);
        let waits_again = !held.waits() && now.is_some_and(Elaboration::waits);
        if now.is_none() || waits_again || (is_over && now != Some(held)) {
            return Some(format!(
                "elaboration {} left the state that its acts gave it",
                held.elaboration
            ));
        }
    }
    let on_elaboration = matches!(
        act,
        Act::ProposeElaboration(_)
            | Act::AnswerElaboration(_)
            | Act::StartElaboration(_)
            | Act::EndElaboration(_)
            | Act::RenameElaboration(_)
            | Act::JoinIntent(_)
            | Act::LeaveIntent(_)
            | Act::ReadSignals(_)
    );
    if on_elaboration && (after.plan != before.plan || after.proposals != before.proposals) {
        return Some("an elaboration's act changed the plan or the proposals".to_owned());
    }
    if !on_elaboration && after.elaborations != before.elaborations {
        return Some("an act on the plan or a proposal changed a next elaboration".to_owned());
    }
    None
}

/// The first owner of `standing` that names neither a bolt of the plan
/// nor a bolt that a proposal makes, as made or by a change, if one does.
fn owner_of_no_bolt(standing: &Standing) -> Option<String> {
    let made = |id: &str| {
        standing.proposals.iter().any(|proposal| {
            proposal
                .bolts
                .iter()
                .any(|bolt| bolt.new && bolt.bolt == id)
                || proposal.changes.iter().any(|numbered| {
                    matches!(&numbered.change, Change::NewBolt { bolt, .. } if bolt == id)
                })
        })
    };
    standing
        .owners
        .iter()
        .find(|owner| standing.plan.bolt(&owner.bolt).is_none() && !made(&owner.bolt))
        .map(|owner| owner.bolt.clone())
}

/// Why the proposal that `act` answered by a part did not end as it should have, where
/// it waited `before`: it ends just where nothing of it waits, approved where any of it
/// became work and else dropped, and each part that had work then has a yes or a drop.
fn ended_otherwise(before: &Standing, act: &Act, after: &Standing) -> Option<String> {
    let Act::AnswerPart(answer) = act else {
        return None;
    };
    let waited = before.proposal(&answer.proposal)?;
    let held = after.proposal(&answer.proposal)?;
    let last = held.last_change();
    let became_work = held.settled.iter().any(|settled| settled.how == How::Work);
    let state = if became_work {
        ProposalState::Approved
    } else {
        ProposalState::Dropped
    };
    if held.waits() {
        let left = after.proposed(&answer.proposal, last)?.units;
        let ends = left.is_empty() && answer.answer != Answer::SentBack;
        return ends.then(|| "it waits with no unit left".to_owned());
    }
    if held.state != state {
        return Some(format!("it is {:?}, not {state:?}", held.state));
    }
    // What waited before is work, or a part of no work that was dropped.
    let settled: BTreeSet<&String> = held.settled.iter().flat_map(|each| &each.units).collect();
    let units = before.proposed(&answer.proposal, last)?.units;
    if let Some(left) = units.iter().find(|unit| !settled.contains(&unit.id)) {
        return Some(format!("unit {} was neither approved nor dropped", left.id));
    }
    assert!(waited.waits());
    let parts = after.part_standings(&answer.proposal, last)?;
    let is_open =
        |part: &PartStanding| !matches!(part.state, PartState::Approved | PartState::Dropped);
    let open = parts.into_iter().find(is_open);
    open.map(|part| format!("the part of {:?} is {:?}", part.part.owner, part.state))
}

/// A unit that a proposal of `standing` still waits to add and that the plan holds or
/// gives its turn, by its id.
fn waits_and_is_work(standing: &Standing) -> Option<String> {
    let turns: Vec<&str> = turns(standing)
        .iter()
        .map(|unit| unit.id.as_str())
        .collect();
    let waiting = standing.proposals.iter().filter(|each| each.waits());
    let units = waiting.flat_map(|each| {
        let left = standing.proposed(&each.proposal, each.last_change());
        left.map_or_else(Vec::new, |left| left.units)
    });
    let mut new = units.filter(|unit| unit.does == Does::Add);
    let is_work = |unit: &str| standing.plan.unit(unit).is_some() || turns.contains(&unit);
    new.find(|unit| is_work(&unit.id)).map(|unit| unit.id)
}

/// What the judge gave for one act.
type Judged = Result<(), Refusal>;

/// Judges the act of each of `events` in turn from an empty plan, and calls
/// `each` with the standing before the act, the act, what the judge gave,
/// and the standing after it.
fn drive(events: &[Event], mut each: impl FnMut(&Standing, &Act, &Judged, &Standing)) {
    let mut standing = Standing::default();
    for event in events {
        let act = read(event);
        let before = standing.clone();
        let judged = judge(&mut standing, &act);
        each(&before, &act, &judged, &standing);
    }
}

/// The hash by which an act names the proposal `proposal` as it stands.
fn hash_of(standing: &Standing, proposal: &str) -> String {
    proposal_hash(standing, proposal).unwrap()
}

/// That the offer of `refusal` of `act`, made in order against `standing`,
/// is taken, and `act` after it.
fn offer_is_taken(standing: &Standing, act: &Act, refusal: &Refusal) -> Result<(), String> {
    let Act::Change(change) = act else {
        return Ok(());
    };
    if refusal.offer.is_empty() {
        return Ok(());
    }
    let mut trial = standing.clone();
    let mut number = change.number;
    for offered in &refusal.offer {
        let made = Act::Change(ChangeProposal {
            by_member: false,
            proposal: change.proposal.clone(),
            proposal_hash: hash_of(&trial, &change.proposal),
            number,
            change: offered.clone(),
        });
        judge(&mut trial, &made)
            .map_err(|refused| format!("{offered:?} is refused: {refused:?}"))?;
        number += 1;
    }
    // Its maker reads the proposal again, as the offers leave it.
    let again = Act::Change(ChangeProposal {
        by_member: false,
        number,
        proposal_hash: hash_of(&trial, &change.proposal),
        ..change.clone()
    });
    judge(&mut trial, &again)
        .map_err(|refused| format!("the change after the offer is refused: {refused:?}"))
}

/// Why the units that `turns` gives for `standing` are not its turns, if
/// they are not: one whose start the rules refuse or whose bolt is held or back,
/// one given twice, a repository's out of the order of its line and then of its
/// units with no bolt, where no yes has a number, or one left out whose start the rules take
/// outside such a bolt.
fn turns_out_of_shape(standing: &Standing) -> Option<String> {
    let plan = &standing.plan;
    let starts = |unit: &Unit| {
        let start = Act::StartUnit(OnUnit {
            unit: unit.id.clone(),
        });
        judge(&mut standing.clone(), &start).is_ok()
    };
    let waits = |unit: &Unit| {
        let bolt = unit.bolt.as_deref().and_then(|bolt| plan.bolt(bolt));
        bolt.is_some_and(|bolt| bolt.came_back)
    };
    let given = turns(standing);
    for unit in &plan.units {
        let times = given.iter().filter(|turn| turn.id == unit.id).count();
        let due = starts(unit) && !waits(unit);
        if times != usize::from(due) {
            return Some(format!(
                "unit {} is given {times} times, and its turn has come: {due}",
                unit.id
            ));
        }
    }
    let place = |unit: &&Unit| {
        let line = &plan.lines.get(&unit.repository);
        let at = unit.bolt.as_ref().map_or(usize::MAX, |bolt| {
            line.and_then(|line| line.iter().position(|id| id == bolt))
                .expect("a started unit's bolt is in its line")
        });
        let of = plan.units.iter().position(|each| each.id == unit.id);
        (at, of)
    };
    for repository in plan.units.iter().map(|unit| &unit.repository) {
        let of_it = given.iter().filter(|unit| unit.repository == *repository);
        if !of_it.is_sorted_by_key(place) {
            return Some(format!("the turns are out of order: {given:?}"));
        }
    }
    None
}

/// `standing` where each ended try of each unit had an amendment that replaced each
/// version which the unit names.
fn each_try_amended(standing: &Standing) -> Standing {
    let units = standing.plan.units.iter();
    let amended = units.flat_map(|unit| {
        let claims = unit.claims.iter();
        let claims =
            claims.map(|claim| json!({"claim": "a-newer@222222222222", "replaces": claim}));
        let amendment = json!({
            "id": "61".repeat(16), "follows": null, "made_by": null,
            "claims": claims.collect::<Vec<_>>(), "words": "New.", "change": "What.",
        });
        let tries = standing.tries(&unit.id).iter();
        tries.map(move |each| AmendedTry {
            launch: each.launch.clone(),
            amendment: serde_json::from_value(amendment.clone()).unwrap(),
        })
    });
    standing.with_amended(&amended.collect::<Vec<_>>())
}

const REPLACED: &str = "a-rule-that-was-replaced@000000000001";
const NOT_TOLD: &str = "a-rule-that-nothing-tells-of@000000000001";

/// `standing` with the versions in force, where of each three units of its plan one
/// names a replaced version, one a version of which the list says nothing, and one
/// what it named, which is in force.
fn told_in_part(standing: &Standing) -> Standing {
    let in_force = |claim: &str, in_force: &str| Newest {
        claim: claim.to_owned(),
        in_force: Some(in_force.to_owned()),
        deprecated: false,
    };
    let units = standing.plan.units.iter().flat_map(|unit| &unit.claims);
    let kept = units.map(|claim| in_force(claim, claim));
    let replaced = in_force(REPLACED, "a-rule-that-was-replaced@000000000002");
    let newest = kept.chain([replaced]).collect();
    let mut told = Standing {
        newest: Some(newest),
        ..standing.clone()
    };
    for (n, unit) in told.plan.units.iter_mut().enumerate() {
        match n % 3 {
            0 => unit.claims = vec![REPLACED.to_owned()],
            1 => unit.claims = vec![NOT_TOLD.to_owned()],
            _ => {}
        }
    }
    told
}

proptest! {
    /// After each act, the units whose turn has come are those whose start
    /// the rules take and whose bolt is neither held nor back, each once and in
    /// order, also where each ended try had an amendment that planning has not
    /// answered for: then no unit with such a try has its turn. Nor has one on a
    /// replaced version, or on one that the versions in force say nothing of, and no
    /// act changes that list.
    #[test]
    fn turns_are_the_starts_the_rules_take_outside_held_bolts(events in generate::sequences()) {
        drive(&events, |before, act, _, after| {
            if let Some(why) = turns_out_of_shape(after) {
                panic!("after {act:?}, {why}");
            }
            let amended = each_try_amended(after);
            if let Some(why) = turns_out_of_shape(&amended) {
                panic!("after {act:?}, with each ended try amended, {why}");
            }
            let mut given = turns(&amended).into_iter();
            assert!(given.all(|unit| unit.claims.is_empty() || after.tries(&unit.id).is_empty()));

            let mut told = told_in_part(before);
            let newest = told.newest.clone();
            // Whether the act is taken or refused, what follows holds.
            let _ = judge(&mut told, act);
            assert_eq!(told.newest, newest, "after {act:?}");
            if let Some(why) = turns_out_of_shape(&told) {
                panic!("after {act:?}, with the versions in force, {why}");
            }
            for unit in turns(&told) {
                let held = unit.claims.iter().any(|claim| claim == REPLACED || claim == NOT_TOLD);
                assert!(!held, "after {act:?}, {unit:?} has its turn");
            }
        });
    }

    /// While a drive joins a cloud, or while nobody knows whether it does, no unit
    /// has its turn, and those held back are the ones that have it else.
    #[test]
    fn new_work_that_may_not_start_is_held_back(events in generate::sequences()) {
        let held = [
            NewWork::Joining { since: OffsetDateTime::UNIX_EPOCH },
            NewWork::Unknown { why: "the file does not read".to_owned() },
        ];
        drive(&events, |_, act, _, after| {
            assert!(held_back(after).is_empty(), "after {act:?}");
            for new_work in &held {
                let joining = Standing { new_work: new_work.clone(), ..after.clone() };
                assert!(turns(&joining).is_empty(), "after {act:?}, {new_work:?}");
                assert_eq!(held_back(&joining), turns(after), "after {act:?}, {new_work:?}");
            }
        });
    }

    /// A refused act names a rule of the rules' list, and the standing is
    /// equal to the standing before it.
    #[test]
    fn a_refused_act_changes_nothing(events in generate::sequences()) {
        drive(&events, |before, _, judged, after| {
            if let Err(refusal) = judged {
                assert!(Rule::ALL.contains(&refusal.rule));
                assert_eq!(before, after);
            }
        });
    }

    /// After each act that the rules take, the plan and its proposals keep
    /// their shape.
    #[test]
    fn the_plan_keeps_its_shape(events in generate::sequences()) {
        drive(&events, |_, act, judged, after| {
            if judged.is_ok() {
                if let Some(why) = out_of_shape(after) {
                    panic!("{act:?} leaves the plan out of shape: {why}");
                }
            }
        });
    }

    /// After each act that the rules take, each intent has at most one next
    /// elaboration waiting, no answered one leaves its state, and an
    /// elaboration's act leaves the plan and the proposals as they stood.
    #[test]
    fn the_next_elaborations_keep_their_shape(events in generate::sequences()) {
        drive(&events, |before, act, judged, after| {
            if judged.is_ok() {
                if let Some(why) = elaborations_out_of_shape(before, act, after) {
                    panic!("{act:?} leaves the next elaborations out of shape: {why}");
                }
            }
        });
    }

    /// After each act that the rules take, each bolt that a taken act set
    /// manual is manual: no act sets a manual bolt back to auto
    /// (a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed).
    #[test]
    fn a_manual_bolt_stays_manual(events in generate::sequences()) {
        let mut manual: Vec<String> = Vec::new();
        drive(&events, |_, act, judged, after| {
            if judged.is_err() {
                return;
            }
            if let Act::SetPolicy(set) = act {
                if set.policy == Policy::Manual {
                    manual.push(set.bolt.clone());
                }
            }
            for bolt in &manual {
                let policy = after.plan.bolt(bolt).and_then(|held| held.policy);
                assert_eq!(policy, Some(Policy::Manual), "{act:?} leaves bolt {bolt} {policy:?}");
            }
        });
    }

    /// After each act that the rules take, each owner that the standing
    /// holds names a bolt of the plan or a bolt that a proposal makes.
    #[test]
    fn each_owner_names_a_bolt(events in generate::sequences()) {
        drive(&events, |_, act, judged, after| {
            if judged.is_ok() {
                if let Some(bolt) = owner_of_no_bolt(after) {
                    panic!("{act:?} leaves an owner of bolt {bolt}, which is no bolt");
                }
            }
        });
    }

    /// A part's answer ends its proposal just where nothing of it waits then, each
    /// part approved or dropped (a-proposal-takes-a-yes-for-each-owners-part).
    #[test]
    fn a_proposal_ends_only_on_each_parts_answer(events in generate::sequences()) {
        drive(&events, |before, act, judged, after| {
            if judged.is_ok() {
                if let Some(why) = ended_otherwise(before, act, after) {
                    panic!("after {act:?}: {why}");
                }
            }
        });
    }

    /// After each act, no unit that a waiting proposal still adds is in the plan or has
    /// its turn (a-proposal-takes-a-yes-for-each-owners-part).
    #[test]
    fn no_unit_that_waits_is_work(events in generate::sequences()) {
        drive(&events, |_, act, _, after| {
            let mut open = after.clone();
            open.new_work = NewWork::Starts;
            if let Some(unit) = waits_and_is_work(&open) {
                panic!("after {act:?} unit {unit} waits and is work");
            }
        });
    }

    /// No answer to a part changes the hash of its proposal, nor that of a part
    /// (a-signed-act-links-only-what-is-fixed-when-it-is-signed).
    #[test]
    fn no_answer_changes_a_hash(events in generate::sequences()) {
        drive(&events, |before, act, judged, after| {
            let Act::AnswerPart(answer) = act else {
                return;
            };
            if judged.is_err() {
                return;
            }
            let id = &answer.proposal;
            assert_eq!(proposal_hash(before, id), proposal_hash(after, id), "{act:?}");
            let last = before.proposal(id).unwrap().last_change();
            for part in before.parts(id, last).unwrap() {
                let owner = part.owner.as_deref();
                assert_eq!(part_hash(before, id, owner), part_hash(after, id, owner), "{act:?}");
            }
        });
    }

    /// Before each part's answer that read the last change and that the rules take,
    /// [`Standing::closes`] gives just the open bolts that the answer then drops.
    #[test]
    fn an_answer_closes_the_bolts_that_were_said(events in generate::sequences()) {
        drive(&events, |before, act, judged, after| {
            let Act::AnswerPart(answer) = act else {
                return;
            };
            let read_all = before.proposal(&answer.proposal)
                .is_some_and(|proposal| proposal.last_change() == answer.changes);
            if judged.is_err() || !read_all {
                return;
            }
            let given = Given {
                answer: answer.answer,
                owner: answer.owner.as_deref(),
                units: (answer.answer == Answer::Approved).then_some(&answer.units[..]),
            };
            let said = before.closes(&answer.proposal, Some(&given)).into_iter();
            let mut said: Vec<String> = said.map(|closed| closed.bolt).collect();
            said.sort();
            let open = before.plan.bolts.iter().filter(|bolt| bolt.is_open());
            let mut dropped: Vec<String> = open
                .filter(|bolt| !after.plan.bolt(&bolt.bolt).unwrap().is_open())
                .map(|bolt| bolt.bolt.clone())
                .collect();
            dropped.sort();
            assert_eq!(said, dropped, "{act:?}");
        });
    }

    /// A refused move's or drop's offer, made in order, is taken, and the
    /// refused change after it.
    #[test]
    fn an_offer_made_in_order_is_taken(events in generate::sequences()) {
        drive(&events, |before, act, judged, _| {
            if let Err(refusal) = judged {
                if let Err(why) = offer_is_taken(before, act, refusal) {
                    panic!("the offer of {act:?} is not taken: {why}");
                }
            }
        });
    }
}

/// A plan of one bolt of the first repository with two units, the second
/// of which waits for the first, made by a proposal and its yes, and the
/// ids of the two units.
fn two_units_in_a_bolt() -> (Standing, Vec<String>) {
    let mut fresh = Fresh::default();
    let seed = Seed {
        kind: 0,
        a: 0,
        b: 0,
        c: 1,
        d: 0b10,
    };
    let mut standing = Standing::default();
    let propose = read(&generate::event(&standing, &seed, &mut fresh));
    judge(&mut standing, &propose).unwrap();
    let proposal = standing.proposals[0].proposal.clone();
    let units = standing.yes_units(&proposal, 0).unwrap();
    let yes = Act::Answer(AnswerProposal {
        proposal_hash: hash_of(&standing, &proposal),
        proposal,
        answer: Answer::Approved,
        changes: 0,
        units: units.clone(),
    });
    judge(&mut standing, &yes).unwrap();
    (standing, units.into_iter().map(|unit| unit.unit).collect())
}

/// The first unit of an open bolt has its turn, and the second, which waits
/// for it, has none.
#[test]
fn a_unit_that_waits_has_no_turn() {
    let (standing, units) = two_units_in_a_bolt();
    let given: Vec<&str> = turns(&standing).iter().map(|unit| &*unit.id).collect();
    assert_eq!(given, units[..1]);
}

/// A move of a bolt and a unit added to it each name the bolt by the hash
/// that it had when their maker read it: refused once the bolt has another
/// goal, and taken by the hash that it has now.
#[test]
fn a_bolt_that_changed_since_it_was_read() {
    let (mut standing, units) = two_units_in_a_bolt();
    let bolt = standing.plan.bolts[0].bolt.clone();
    let mut added = standing.plan.unit(&units[0]).unwrap().clone();
    added.id = "f".repeat(32);
    added.name = "added".to_owned();
    let acts = |hash: &str| {
        let unit = serde_json::to_value(&added).unwrap();
        [
            Act::MoveBolt(MoveBolt {
                bolt: bolt.clone(),
                bolt_hash: hash.to_owned(),
                to: MoveTo::First,
                by_member: false,
            }),
            Act::AddUnit(AddUnit {
                bolt_hash: hash.to_owned(),
                unit: serde_json::from_value(unit).unwrap(),
            }),
        ]
    };
    let read = standing.bolt_hash(&bolt).unwrap();
    standing.plan.bolt_mut(&bolt).unwrap().goal = "Another goal.".to_owned();
    for act in &acts(&read) {
        let refusal = judge(&mut standing.clone(), act).unwrap_err();
        assert_eq!(refusal.rule, Rule::WorkChangedSince, "{}", refusal.words);
    }
    for act in &acts(&standing.bolt_hash(&bolt).unwrap()) {
        judge(&mut standing.clone(), act).unwrap();
    }
}

/// A bolt set manual refuses `auto` under its rule, and stays manual.
#[test]
fn a_manual_bolt_set_auto_stays_manual() {
    let (mut standing, _) = two_units_in_a_bolt();
    let bolt = standing.plan.bolts[0].bolt.clone();
    let set = |policy| {
        Act::SetPolicy(SetPolicy {
            bolt: bolt.clone(),
            policy,
        })
    };
    judge(&mut standing, &set(Policy::Manual)).unwrap();
    let refusal = judge(&mut standing, &set(Policy::Auto)).unwrap_err();
    assert_eq!(refusal.rule, Rule::BoltManual);
    assert_eq!(standing.plan.bolts[0].policy, Some(Policy::Manual));
}

/// A bolt's units started and merged in the order of their waits, and the
/// bolt closed, keep the plan in shape after each act.
#[test]
fn a_bolt_worked_and_closed_keeps_its_shape() {
    let (mut standing, units) = two_units_in_a_bolt();
    let bolt = standing.plan.bolts[0].bolt.clone();
    for unit in &units {
        for act in [
            Act::StartUnit(OnUnit { unit: unit.clone() }),
            Act::MergeUnit(OnUnit { unit: unit.clone() }),
        ] {
            judge(&mut standing, &act).unwrap();
            assert_eq!(out_of_shape(&standing), None);
        }
    }
    judge(&mut standing, &Act::CloseBolt(OnBolt { bolt })).unwrap();
    assert_eq!(out_of_shape(&standing), None);
    assert!(standing.plan.lines.is_empty());
}

/// A move of a unit away from the unit that it waits for is refused, and
/// offers to move that unit first; made in order, the offer and then the
/// move are taken.
#[test]
fn a_move_that_leaves_a_wait_behind_offers_its_wait() {
    let (mut standing, units) = two_units_in_a_bolt();
    let mut fresh = Fresh {
        proposals: 1,
        bolts: 1,
        units: 2,
        ..Fresh::default()
    };
    let propose = Act::Propose(Propose {
        proposal: fresh.proposal(),
        repositories: vec![REPOSITORIES[0].to_owned()],
        no_work: Vec::new(),
        milestones: Offered::default(),
        point: 0,
        bolts: vec![ProposedBolt {
            bolt: fresh.bolt(),
            repository: REPOSITORIES[0].to_owned(),
            name: "sign-bolt".to_owned(),
            goal: String::new(),
            new: true,
        }],
        units: Vec::new(),
    });
    judge(&mut standing, &propose).unwrap();
    let proposal = standing.proposals[1].clone();
    let target = proposal.bolts[0].bolt.clone();
    let moved = Act::Change(ChangeProposal {
        by_member: false,
        proposal: proposal.proposal.clone(),
        proposal_hash: hash_of(&standing, &proposal.proposal),
        number: 1,
        change: Change::Move {
            unit: units[1].clone(),
            bolt: Some(target.clone()),
        },
    });
    let refusal = judge(&mut standing, &moved).unwrap_err();
    assert_eq!(refusal.rule, Rule::WaitAcrossBolts);
    assert_eq!(
        refusal.offer,
        vec![Change::Move {
            unit: units[0].clone(),
            bolt: Some(target),
        }]
    );
    assert_eq!(offer_is_taken(&standing, &moved, &refusal), Ok(()));
}

/// A next elaboration of two intents, of which the second has one that
/// waits at another version: it is refused under `elaboration-name-taken`, the words
/// name that intent and the one that waits and say nothing of the first
/// intent, and the first intent alone is then taken.
#[test]
fn an_elaboration_of_two_intents_one_of_which_waits() {
    let mut standing = Standing::default();
    let mut fresh = Fresh::default();
    let mut propose = |intents: Vec<String>| {
        Act::ProposeElaboration(ProposeElaboration {
            elaboration: fresh.elaboration(),
            subject: "Which acts a member signs".to_owned(),
            intents,
            kind: "research".to_owned(),
            based_on: Vec::new(),
        })
    };
    let [first, second] = INTENTS.map(|intent| format!("{intent}@5e6f7a8b9c0d"));
    let older = format!("{}@0a1b2c3d4e5f", INTENTS[1]);
    judge(&mut standing, &propose(vec![older.clone()])).unwrap();
    let waiting = standing.elaborations[0].elaboration.clone();
    let before = standing.clone();

    let both = propose(vec![first.clone(), second.clone()]);
    let refusal = judge(&mut standing, &both).unwrap_err();
    assert_eq!(refusal.rule, Rule::ElaborationNameTaken);
    let words = &refusal.words;
    let named = format!("{second} has elaboration {waiting} of {older}");
    assert!(words.contains(&named), "{words}");
    assert!(!words.contains(&format!("{first} has")), "{words}");
    assert_eq!(standing, before);

    judge(&mut standing, &propose(vec![first])).unwrap();
    assert_eq!(standing.elaborations.len(), 2);
}

/// A next elaboration of two intents approved frees both: a second, of the
/// second intent at a newer version, is taken and waits, and the drop of the
/// approved one is refused, each leaving the next elaborations in shape.
#[test]
fn an_answered_elaboration_frees_its_intent_and_keeps_its_state() {
    let (mut standing, _) = two_units_in_a_bolt();
    let mut fresh = Fresh::default();
    let first = fresh.elaboration();
    let second = fresh.elaboration();
    let answers = |standing: &Standing, answer| {
        Act::AnswerElaboration(AnswerElaboration {
            elaboration: first.clone(),
            elaboration_hash: elaboration_hash(standing, &first).unwrap_or_default(),
            answer,
            starts: (answer == Answer::Approved).then(|| "5".repeat(64)),
            host: None,
            signals: Vec::new(),
            act: "a".repeat(64),
        })
    };
    let proposals = [
        Act::ProposeElaboration(ProposeElaboration {
            elaboration: first.clone(),
            subject: "Which acts a member signs".to_owned(),
            intents: INTENTS
                .map(|intent| format!("{intent}@5e6f7a8b9c0d"))
                .into(),
            kind: "research".to_owned(),
            based_on: Vec::new(),
        }),
        Act::ProposeElaboration(ProposeElaboration {
            elaboration: second.clone(),
            subject: "How a drive trusts an act".to_owned(),
            intents: vec![format!("{}@0a1b2c3d4e5f", INTENTS[1])],
            kind: "elaboration".to_owned(),
            based_on: Vec::new(),
        }),
    ];
    for act in &proposals {
        let before = standing.clone();
        judge(&mut standing, act).unwrap();
        assert_eq!(elaborations_out_of_shape(&before, act, &standing), None);
        if standing.elaborations.len() == 1 {
            let before = standing.clone();
            let yes = answers(&standing, Answer::Approved);
            judge(&mut standing, &yes).unwrap();
            assert_eq!(elaborations_out_of_shape(&before, &yes, &standing), None);
        }
    }
    let drop = answers(&standing, Answer::Dropped);
    let refusal = judge(&mut standing, &drop).unwrap_err();
    assert_eq!(refusal.rule, Rule::ElaborationNotWaiting);
    let states: Vec<ElaborationState> = standing
        .elaborations
        .iter()
        .map(|elaboration| elaboration.state)
        .collect();
    assert_eq!(
        states,
        [ElaborationState::Approved, ElaborationState::Waiting]
    );
}

/// The owner of a bolt that a waiting proposal makes names it while the
/// proposal waits and once the yes makes the bolt; the owner of a bolt
/// that no proposal makes is refused, and leaves the owners as they were.
#[test]
fn an_owner_names_its_bolt_before_and_after_the_yes() {
    let mut fresh = Fresh::default();
    let seed = Seed {
        kind: 0,
        a: 0,
        b: 0,
        c: 0,
        d: 0,
    };
    let mut standing = Standing::default();
    let propose = read(&generate::event(&standing, &seed, &mut fresh));
    judge(&mut standing, &propose).unwrap();
    let proposal = standing.proposals[0].clone();
    let bolt = proposal.bolts[0].bolt.clone();
    let own = |bolt: &str| {
        Act::OwnBolt(OwnBolt {
            bolt: bolt.to_owned(),
            repository: REPOSITORIES[0].to_owned(),
            owner: Some(OWNERS[0].to_owned()),
            from: OwnerSource::Intent,
            intent: Some(format!("{}@5e6f7a8b9c0d", INTENTS[0])),
        })
    };
    judge(&mut standing, &own(&bolt)).unwrap();
    assert_eq!(owner_of_no_bolt(&standing), None);
    let yes = Act::Answer(AnswerProposal {
        proposal: proposal.proposal.clone(),
        proposal_hash: hash_of(&standing, &proposal.proposal),
        answer: Answer::Approved,
        changes: 0,
        units: standing.yes_units(&proposal.proposal, 0).unwrap(),
    });
    judge(&mut standing, &yes).unwrap();
    assert!(standing.plan.bolt(&bolt).is_some());
    assert_eq!(owner_of_no_bolt(&standing), None);
    let before = standing.clone();
    let refusal = judge(&mut standing, &own(&"b".repeat(32))).unwrap_err();
    assert_eq!(refusal.rule, Rule::BoltNotOpen);
    assert_eq!(standing, before);
}

/// A proposal of two units in a new bolt, each in the part of one member:
/// the first part's yes leaves it waiting, a change to the first part's
/// unit undoes that yes, and the second part's yes then still leaves it
/// waiting; the first part's yes again ends it approved, with each part's
/// yes standing, and the plan holds both units.
#[test]
fn a_proposal_ends_on_the_yes_of_its_last_part() {
    let mut fresh = Fresh::default();
    let seed = Seed {
        kind: 0,
        a: 0,
        b: 0,
        c: 1,
        d: 0,
    };
    let mut standing = Standing::default();
    let propose = read(&generate::event(&standing, &seed, &mut fresh));
    judge(&mut standing, &propose).unwrap();
    let proposal = standing.proposals[0].clone();
    let bolt = proposal.bolts[0].bolt.clone();
    let (first, second) = (proposal.units[0].id.clone(), proposal.units[1].id.clone());
    let part = |owner: &str, unit: &str| Part {
        owner: Some(owner.to_owned()),
        intents: Vec::new(),
        bolts: vec![bolt.clone()],
        units: vec![unit.to_owned()],
    };
    let set = Act::SetParts(SetParts {
        proposal: proposal.proposal.clone(),
        change: 0,
        parts: vec![part(OWNERS[0], &first), part(OWNERS[1], &second)],
    });
    judge(&mut standing, &set).unwrap();
    let yes = |standing: &Standing, owner: &str, changes| {
        Act::AnswerPart(AnswerPart {
            proposal: proposal.proposal.clone(),
            proposal_hash: hash_of(standing, &proposal.proposal),
            part_hash: part_hash(standing, &proposal.proposal, Some(owner)).unwrap(),
            owner: Some(owner.to_owned()),
            answer: Answer::Approved,
            changes,
            units: standing
                .part_yes_units(&proposal.proposal, Some(owner), changes)
                .unwrap(),
            read_up_to: Read { number: 0 },
        })
    };
    let points = Act::Change(ChangeProposal {
        by_member: false,
        proposal: proposal.proposal.clone(),
        proposal_hash: hash_of(&standing, &proposal.proposal),
        number: 1,
        change: Change::Points {
            unit: first.clone(),
            points: 8,
        },
    });
    let first_yes = yes(&standing, OWNERS[0], 0);
    for act in [first_yes, points] {
        let before = standing.clone();
        judge(&mut standing, &act).unwrap();
        assert_eq!(ended_otherwise(&before, &act, &standing), None);
        assert!(standing.proposals[0].waits());
    }
    let second_yes = yes(&standing, OWNERS[1], 1);
    judge(&mut standing, &second_yes).unwrap();
    assert!(standing.proposals[0].waits());
    let again = yes(&standing, OWNERS[0], 1);
    let before = standing.clone();
    judge(&mut standing, &again).unwrap();
    assert_eq!(standing.proposals[0].state, ProposalState::Approved);
    assert_eq!(ended_otherwise(&before, &again, &standing), None);
    assert!(standing.plan.unit(&first).is_some() && standing.plan.unit(&second).is_some());
}

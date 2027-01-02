//! The judge: it takes the standing and one act, and takes the act whole
//! or refuses it with its rule and changes nothing
//! (rollways-rules-judge-each-act-against-the-plan-as-it-stands). This
//! file holds the acts on the plan and on a bolt's owner; `proposing` holds
//! the acts on a proposal, `parts` those on a proposal's parts, `milestones`
//! those on the drive's milestones, and `elaborations` those on an
//! elaboration.

use std::collections::BTreeSet;

use crate::act::{
    Act, AddUnit, Approve, MoveBolt, MoveTo, OwnBolt, SetPolicy, SetWaits, UnownBolt,
};
use crate::again::{is_answered, is_told};
use crate::answering;
use crate::elaborations;
use crate::milestones;
use crate::order;
use crate::parts;
use crate::plan::{
    on_scale, Approval, Bolt, BoltState, Owner, OwnerSource, Plan, Policy, Standing, Unit,
    UnitState, Wait,
};
use crate::proposing::{self, View};
use crate::tries;
use crate::verdict::{Refusal, Rule, Verdict};
use crate::withdrawing;

/// Judges `act` against `standing`. A taken act leaves `standing` as the
/// act leaves it, each list in the order of its ids; a refused act leaves
/// it as it was.
pub fn judge(standing: &mut Standing, act: &Act) -> Result<(), Refusal> {
    let mut next = standing.clone();
    take(&mut next, act, true)?;
    next.normalize();
    *standing = next;
    Ok(())
}

/// Judges `act`, the event numbered `number` in the store's order, as
/// [`judge`] does. The caller that folds a store's events gives each its
/// number, by which the rules refuse a yes that a parts set, a send back or a
/// drop overtook (a-proposal-takes-a-yes-for-each-owners-part), a proposal
/// that holds the waits which a unit had before a member set them, and an
/// answer to an elaboration that an event about it overtook. By the same
/// number the work that a yes puts in the plan has its place in the one order
/// of all repositories ([`Standing::in_order`]).
pub fn judge_at(standing: &mut Standing, act: &Act, number: u64) -> Result<(), Refusal> {
    let puts_in = matches!(act, Act::Answer(_) | Act::AnswerPart(_) | Act::AddUnit(_));
    let before = puts_in.then(|| order::ids(&standing.plan));
    judge(standing, act)?;
    if let Some(before) = before {
        order::numbered(&mut standing.plan, &before, number);
    }
    parts::numbered(standing, act, number);
    elaborations::numbered(standing, act, number);
    if let Act::SetWaits(set) = act {
        if let Some(unit) = standing.plan.unit_mut(&set.unit) {
            unit.waits_set = number;
        }
    }
    Ok(())
}

/// The verdict on `act` against `standing`.
pub fn verdict(standing: &Standing, act: &Act) -> Verdict {
    let mut next = standing.clone();
    match judge(&mut next, act) {
        Ok(()) => Verdict::Taken(Box::new(next)),
        Err(refusal) => Verdict::Refused(refusal),
    }
}

/// The verdict on `act`, the event numbered `number` in the store's order,
/// against `standing`, as [`judge_at`] judges it.
pub(crate) fn verdict_at(standing: &Standing, act: &Act, number: u64) -> Verdict {
    let mut next = standing.clone();
    match judge_at(&mut next, act, number) {
        Ok(()) => Verdict::Taken(Box::new(next)),
        Err(refusal) => Verdict::Refused(refusal),
    }
}

/// Takes `act` into `standing`, or refuses it. A refusal may leave
/// `standing` part changed, so `judge` takes each act on a copy. A refused
/// move or drop computes its offer only where `offering` holds.
pub(crate) fn take(standing: &mut Standing, act: &Act, offering: bool) -> Result<(), Refusal> {
    match act {
        Act::Propose(propose) => proposing::propose(standing, propose),
        Act::Change(change) => proposing::change(standing, change, offering),
        Act::Answer(answer) => proposing::answer(standing, answer),
        Act::Withdraw(withdraw) => withdrawing::withdraw(standing, withdraw),
        Act::AddUnit(add) => add_unit(standing, add),
        Act::SetWaits(set) => set_waits(standing, set),
        Act::MoveBolt(moved) => reorder(standing, moved),
        Act::CloseBolt(on) => close(&mut standing.plan, &on.bolt),
        Act::StartUnit(on) => {
            is_answered(standing, &on.unit)?;
            // Once it is started, the standing no longer says it of the unit.
            let told = is_told(standing, &on.unit);
            start_unit(&mut standing.plan, &on.unit)?;
            told
        }
        Act::StartTry(start) => tries::start(standing, start),
        Act::MergeUnit(on) => tries::merge(standing, &on.unit),
        Act::FinishTry(end) => tries::finish(standing, end),
        Act::Retry(retry) => tries::retry(standing, retry),
        Act::Remove(remove) => tries::remove(standing, remove),
        Act::ProposeElaboration(propose) => elaborations::propose(standing, propose),
        Act::AnswerElaboration(answer) => elaborations::answer(standing, answer),
        Act::StartElaboration(start) => elaborations::start(standing, start),
        Act::EndElaboration(end) => elaborations::end(standing, end),
        Act::RenameElaboration(rename) => elaborations::rename(standing, rename),
        Act::JoinIntent(join) => elaborations::join(standing, join),
        Act::LeaveIntent(leave) => elaborations::leave(standing, leave),
        Act::ReadSignals(read) => elaborations::read_signals(standing, read),
        Act::OwnIntent(own) => {
            crate::owners::hand_on(standing, own);
            Ok(())
        }
        Act::SetPolicy(set) => set_policy(&mut standing.plan, set),
        Act::Approve(approve) => approve_head(&mut standing.plan, approve),
        Act::OwnBolt(own) => own_bolt(standing, own),
        Act::SetParts(set) => parts::set_parts(standing, set),
        Act::AnswerPart(answer) => answering::answer_part(standing, answer),
        Act::UnownBolt(unown) => unown_bolt(standing, unown),
        Act::ChangeMilestones(change) => milestones::change(standing, change),
        Act::EndTarget(end) => milestones::end_target(standing, end),
        Act::ReachMilestone(reach) => milestones::reach(standing, reach),
    }
}

/// A bolt left with no owner because its owner left the Account, judged
/// as its owner set to none from `left` with no intent. The rules check no
/// member (a-member-who-leaves-leaves-their-open-work-unowned-on-one-card;
/// an-item-has-one-owner-or-none).
fn unown_bolt(standing: &mut Standing, unown: &UnownBolt) -> Result<(), Refusal> {
    own_bolt(
        standing,
        &OwnBolt {
            bolt: unown.bolt.clone(),
            repository: unown.repository.clone(),
            owner: None,
            from: OwnerSource::Left,
            intent: None,
        },
    )
}

/// An open bolt's promotion policy set, where the bolt is not manual and
/// the act changes its policy: a manual bolt keeps its policy, and `auto`
/// of an auto bolt is refused. A bolt that no act set takes its branch's
/// policy, which the rules do not hold, so either policy changes it
/// (a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed;
/// rollways-rules-set-a-bolts-policy-and-take-its-approvals-only-while-it-is-open).
fn set_policy(plan: &mut Plan, set: &SetPolicy) -> Result<(), Refusal> {
    let open = bolt_open(plan, &set.bolt)?;
    match (open.policy, set.policy) {
        (Some(Policy::Manual), _) => {
            return Err(Refusal::new(
                Rule::BoltManual,
                format!(
                    "{} is manual, and a manual bolt keeps its policy",
                    bolt_words(open)
                ),
            ));
        }
        (Some(Policy::Auto), Policy::Auto) => {
            return Err(Refusal::new(
                Rule::PolicyUnchanged,
                format!("{} is auto already", bolt_words(open)),
            ));
        }
        _ => {}
    }
    if let Some(open) = plan.bolt_mut(&set.bolt) {
        open.policy = Some(set.policy);
    }
    Ok(())
}

/// An approval of one head of an open bolt whose policy is manual or that
/// no act set, kept on the bolt in the order taken. [`crate::counted`] checks
/// its signature and its approver before it is judged here
/// (every-approval-is-signed-with-its-approvers-passkey;
/// rollways-rules-set-a-bolts-policy-and-take-its-approvals-only-while-it-is-open).
fn approve_head(plan: &mut Plan, approve: &Approve) -> Result<(), Refusal> {
    let open = bolt_open(plan, &approve.bolt)?;
    if open.policy == Some(Policy::Auto) {
        return Err(Refusal::new(
            Rule::BoltAuto,
            format!(
                "{} is auto, and an auto bolt lands with no approval",
                bolt_words(open)
            ),
        ));
    }
    if let Some(open) = plan.bolt_mut(&approve.bolt) {
        open.approvals.push(Approval {
            artifact: approve.artifact.clone(),
            approver: approve.approver.clone(),
        });
    }
    Ok(())
}

/// A bolt's owner set, a member or none, in place of any owner before,
/// where the bolt is an open bolt of the plan or a bolt that a waiting
/// proposal makes, and is of the act's repository. The rules check no
/// member, and the owner stays the bolt's once a yes makes it
/// (work-takes-the-owner-of-the-intent-it-comes-from;
/// an-item-has-one-owner-or-none).
fn own_bolt(standing: &mut Standing, own: &OwnBolt) -> Result<(), Refusal> {
    let (words, repository) = match standing.plan.bolt(&own.bolt) {
        Some(bolt) => {
            let bolt = bolt_open(&standing.plan, &bolt.bolt)?;
            (bolt_words(bolt), bolt.repository.clone())
        }
        None => {
            let Some(made) = made_by_waiting(standing, &own.bolt) else {
                return Err(Refusal::new(
                    Rule::BoltNotOpen,
                    format!(
                        "bolt {} is no bolt of the plan, and no waiting proposal makes it",
                        own.bolt
                    ),
                ));
            };
            made
        }
    };
    if repository != own.repository {
        return Err(Refusal::new(
            Rule::BoltOfAnotherRepository,
            format!(
                "the owner of {words} is set under {}, and the bolt is of {repository}",
                own.repository
            ),
        ));
    }
    standing.owners.retain(|owner| owner.bolt != own.bolt);
    standing.owners.push(Owner {
        bolt: own.bolt.clone(),
        owner: own.owner.clone(),
        from: own.from,
        intent: own.intent.clone(),
    });
    Ok(())
}

/// The bolt whose id is `id` that a waiting proposal makes, as made or by
/// a change, in words and with its repository.
fn made_by_waiting(standing: &Standing, id: &str) -> Option<(String, String)> {
    standing
        .proposals
        .iter()
        .filter(|proposal| proposal.waits())
        .find_map(|proposal| {
            let view = View::waiting(proposal, &standing.plan, proposal.last_change());
            view.bolts
                .into_iter()
                .find(|bolt| bolt.new && bolt.bolt == id)
                .map(|bolt| {
                    (
                        format!(
                            "bolt {} ({}), which proposal {} makes",
                            bolt.bolt, bolt.name, proposal.proposal
                        ),
                        bolt.repository,
                    )
                })
        })
}

/// A unit added to an open bolt of its repository. No proposal is asked
/// (an-open-bolt-takes-new-units-until-it-lands;
/// a-repository-is-in-at-most-one-waiting-proposal).
fn add_unit(standing: &mut Standing, add: &AddUnit) -> Result<(), Refusal> {
    let (plan, unit) = (&standing.plan, &add.unit);
    let named = format!("unit {} ({})", unit.id, unit.name);
    if let Some(existing) = plan.unit(&unit.id) {
        return Err(Refusal::new(
            Rule::UnitExists,
            format!("{named} names {}, a unit of the plan", unit_words(existing)),
        ));
    }
    let Some(bolt) = &unit.bolt else {
        return Err(Refusal::new(
            Rule::BoltNotOpen,
            format!("{named} is in no bolt: a unit is added to an open bolt, and a unit with no bolt comes in a proposal"),
        ));
    };
    let bolt = bolt_open(plan, bolt)?;
    tries::bolt_unchanged(bolt, &add.bolt_hash)?;
    if bolt.repository != unit.repository {
        return Err(Refusal::new(
            Rule::BoltOfAnotherRepository,
            format!(
                "{named} is of {}, and {} is of {}",
                unit.repository,
                bolt_words(bolt),
                bolt.repository
            ),
        ));
    }
    if !on_scale(unit.points) {
        return Err(off_scale(&named, unit.points));
    }
    if let Some(other) = plan.unit_in_work_named(&unit.repository, &unit.name, &unit.id) {
        return Err(name_taken(&named, &unit.repository, &unit_words(other)));
    }
    let made = Unit::made(unit, UnitState::Queued);
    waits_hold(plan, &made)?;
    standing.plan.units.push(made);
    Ok(())
}

/// What a queued unit waits for, set by a member in place of what it waited
/// for before, where no waiting proposal touches the unit
/// (a-unit-can-wait-for-where-another-units-work-runs).
fn set_waits(standing: &mut Standing, set: &SetWaits) -> Result<(), Refusal> {
    let unit = known_unit(&standing.plan, &set.unit)?;
    if unit.state != UnitState::Queued {
        return Err(not_queued(unit));
    }
    let mut waiting = standing.proposals.iter().filter(|each| each.waits());
    if let Some(proposal) = waiting.find(|proposal| {
        let view = View::waiting(proposal, &standing.plan, proposal.last_change());
        view.units.contains_key(&set.unit)
    }) {
        return Err(Refusal::new(
            Rule::UnitInProposal,
            format!(
                "proposal {} touches {} and waits for its answer: change what the unit waits for there",
                proposal.proposal,
                unit_words(unit)
            ),
        ));
    }
    tries::unit_unchanged(standing, &set.unit, &set.work_hash)?;
    let mut changed = unit.clone();
    changed.waits.clone_from(&set.waits);
    if let Some(held) = standing.plan.unit_mut(&set.unit) {
        *held = changed.clone();
    }
    waits_hold(&standing.plan, &changed)
}

/// An open bolt moved to the head of its repository's line, or after
/// another open bolt of that repository, where a member's move keeps it, or
/// given back by a member to the order that the milestones give. The last
/// leaves the line as it is: whoever reads the line works that order out
/// (a-bolt-stands-in-the-order-of-the-first-milestone-it-serves).
fn reorder(standing: &mut Standing, moved: &MoveBolt) -> Result<(), Refusal> {
    let plan = &standing.plan;
    let bolt = bolt_open(plan, &moved.bolt)?.clone();
    tries::bolt_unchanged(&bolt, &moved.bolt_hash)?;
    if moved.by_member {
        if let Some(held) = standing.plan.bolt_mut(&moved.bolt) {
            held.placed_by_member = moved.to != MoveTo::Milestones;
        }
    }
    let plan = &standing.plan;
    let place = match &moved.to {
        MoveTo::Milestones => return Ok(()),
        MoveTo::First => None,
        MoveTo::After { bolt: after } if *after == bolt.bolt => {
            return Err(Refusal::new(
                Rule::LineAfterItself,
                format!("{} is moved after itself", bolt_words(&bolt)),
            ));
        }
        MoveTo::After { bolt: after } => {
            let after = bolt_open(plan, after)?;
            if after.repository != bolt.repository {
                return Err(Refusal::new(
                    Rule::BoltOfAnotherRepository,
                    format!(
                        "{} is of {}, and {} is of {}",
                        bolt_words(&bolt),
                        bolt.repository,
                        bolt_words(after),
                        after.repository
                    ),
                ));
            }
            Some(after.bolt.clone())
        }
    };
    let line = standing
        .plan
        .lines
        .entry(bolt.repository.clone())
        .or_default();
    line.retain(|id| *id != bolt.bolt);
    let at = match place {
        None => 0,
        Some(after) => line
            .iter()
            .position(|id| *id == after)
            .map_or(line.len(), |at| at + 1),
    };
    line.insert(at, bolt.bolt);
    Ok(())
}

/// An open bolt closed, once none of its units runs. It
/// leaves its repository's line. A close says that the bolt has landed, so a
/// unit that is still queued or came back stays so in the closed bolt, where
/// nothing starts it, until a proposal moves the queued one or either is
/// dropped
/// (a-bolts-close-waits-on-no-review; a-landing-is-never-a-persons-act;
/// a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended).
fn close(plan: &mut Plan, bolt: &str) -> Result<(), Refusal> {
    let open = bolt_open(plan, bolt)?.clone();
    let mut work: Vec<&Unit> = plan
        .units
        .iter()
        .filter(|unit| unit.bolt.as_deref() == Some(bolt) && unit.state == UnitState::Started)
        .collect();
    work.sort_by(|a, b| a.id.cmp(&b.id));
    if let Some(unit) = work.first() {
        return Err(Refusal::new(
            Rule::BoltHasWork,
            format!(
                "{} holds {}, which is {}",
                bolt_words(&open),
                unit_words(unit),
                unit_state_words(unit.state)
            ),
        ));
    }
    plan.dequeue(&open.repository, bolt);
    if let Some(closed) = plan.bolt_mut(bolt) {
        closed.state = BoltState::Closed;
        closed.came_back = false;
        closed.started = false;
    }
    Ok(())
}

/// A queued unit started, where its bolt is open or it has no bolt, once
/// its base holds the work of each unit that it waits for.
pub(crate) fn start_unit(plan: &mut Plan, unit: &str) -> Result<(), Refusal> {
    let queued = known_unit(plan, unit)?;
    if queued.state != UnitState::Queued {
        return Err(not_queued(queued));
    }
    turn_has_come(plan, queued)?;
    if let Some(started) = plan.unit_mut(unit) {
        started.state = UnitState::Started;
    }
    Ok(())
}

/// That the bolt of `queued` is open, where it has one, and that its base
/// holds the work of each unit that it waits for to merge. The rules take no
/// such wait on a merge into another bolt, but a standing that an older build
/// wrote can hold one, and its unit starts only once that bolt has landed. No
/// rule reads yet where work runs, so a unit that waits for that goes on
/// waiting and says so.
pub(crate) fn turn_has_come(plan: &Plan, queued: &Unit) -> Result<(), Refusal> {
    if let Some(bolt) = &queued.bolt {
        bolt_open(plan, bolt)?;
    }
    for wait in &queued.waits {
        if let Some(place) = wait.place_words() {
            let waited = plan.unit(wait.unit()).map_or_else(
                || format!("unit {}, which is no unit of the plan", wait.unit()),
                |waited| {
                    format!(
                        "{} to run {place}, and nothing says yet that it does",
                        unit_words(waited)
                    )
                },
            );
            return Err(Refusal::new(
                Rule::WaitNotRunning,
                format!("{} waits for {waited}", unit_words(queued)),
            ));
        }
        let waited = match plan.unit(wait.unit()) {
            Some(waited) if plan.base_holds(queued, waited) => continue,
            Some(waited) if waited.state == UnitState::Merged => format!(
                "{}, which merged into {}, and that bolt has not landed",
                unit_words(waited),
                bolt_of(plan, waited)
            ),
            Some(waited) => format!(
                "{}, which is {}",
                unit_words(waited),
                unit_state_words(waited.state)
            ),
            None => format!("unit {}, which is no unit of the plan", wait.unit()),
        };
        return Err(Refusal::new(
            Rule::WaitNotMerged,
            format!("{} waits for {waited}", unit_words(queued)),
        ));
    }
    Ok(())
}

/// The open bolt of the plan whose id is `id`.
pub(crate) fn bolt_open<'a>(plan: &'a Plan, id: &str) -> Result<&'a Bolt, Refusal> {
    match plan.bolt(id) {
        None => Err(Refusal::new(
            Rule::BoltNotOpen,
            format!("bolt {id} is no bolt of the plan"),
        )),
        Some(bolt) if !bolt.is_open() => Err(Refusal::new(
            Rule::BoltNotOpen,
            format!("{} is {}", bolt_words(bolt), bolt_state_words(bolt.state)),
        )),
        Some(bolt) => Ok(bolt),
    }
}

/// The unit of the plan whose id is `id`.
pub(crate) fn known_unit<'a>(plan: &'a Plan, id: &str) -> Result<&'a Unit, Refusal> {
    plan.unit(id).ok_or_else(|| {
        Refusal::new(
            Rule::UnitUnknown,
            format!("unit {id} is no unit of the plan"),
        )
    })
}

/// That the waits of `unit`, as `plan` would hold it, hold: no two are equal,
/// each names a unit of `plan`, they make no circle, and each can end.
pub(crate) fn waits_hold(plan: &Plan, unit: &Unit) -> Result<(), Refusal> {
    waits_known(plan, unit)?;
    no_circle(plan, unit)?;
    waits_in_reach(plan, unit)
}

/// That no two waits of `unit` are equal, and that each names a unit of
/// `plan`.
pub(crate) fn waits_known(plan: &Plan, unit: &Unit) -> Result<(), Refusal> {
    for (at, wait) in unit.waits.iter().enumerate() {
        let waited = wait.unit();
        if unit.waits[..at].contains(wait) {
            return Err(Refusal::new(
                Rule::WaitTwice,
                format!("{} waits twice for unit {waited} alike", unit_words(unit)),
            ));
        }
        if plan.unit(waited).is_none() && waited != unit.id {
            return Err(Refusal::new(
                Rule::WaitUnknown,
                format!(
                    "{} waits for unit {waited}, which is no unit of the plan or the proposal",
                    unit_words(unit)
                ),
            ));
        }
    }
    Ok(())
}

/// That `unit`, as `plan` would hold it, does not reach a circle through what
/// it waits for. A wait for where a unit of its own bolt runs is one too, and
/// has a refusal of its own, which says the ways on.
pub(crate) fn no_circle(plan: &Plan, unit: &Unit) -> Result<(), Refusal> {
    runs_beyond_its_bolt(plan, unit)?;
    if circles(plan, unit) {
        return Err(Refusal::new(
            Rule::WaitsCircle,
            format!(
                "{} would wait for itself through the units that it waits for",
                unit_words(unit)
            ),
        ));
    }
    Ok(())
}

/// That no wait of `unit` is for where a unit of its own bolt runs, which it
/// cannot before the whole bolt has landed.
fn runs_beyond_its_bolt(plan: &Plan, unit: &Unit) -> Result<(), Refusal> {
    if unit.bolt.is_none() {
        return Ok(());
    }
    for wait in unit.waits.iter().filter(|wait| wait.unit() != unit.id) {
        let waited = plan.unit(wait.unit()).filter(|on| on.bolt == unit.bolt);
        if let (Some(waited), Some(place)) = (waited, wait.place_words()) {
            return Err(Refusal::new(
                Rule::WaitWithinBolt,
                format!(
                    "{} waits for {} of its own bolt to run {place}, which it cannot before the whole bolt has landed: wait for its merge, or put one of them into another bolt",
                    unit_words(unit),
                    unit_words(waited)
                ),
            ));
        }
    }
    Ok(())
}

/// That each wait of `unit` can end: one for a merge names a unit of `plan`
/// in the unit's own bolt, or one whose work has landed, and one for where
/// work runs names a unit that is in another bolt or in none, and that was not
/// dropped.
pub(crate) fn waits_in_reach(plan: &Plan, unit: &Unit) -> Result<(), Refusal> {
    runs_beyond_its_bolt(plan, unit)?;
    for wait in &unit.waits {
        let Some(waited) = plan.unit(wait.unit()) else {
            continue;
        };
        let can_end = match wait.place_words() {
            None => plan.may_wait(unit, waited),
            Some(_) => !never_lands(plan, waited),
        };
        if !can_end {
            return Err(across(plan, unit, waited));
        }
    }
    Ok(())
}

/// Whether the work of `unit` was dropped, by itself or with its bolt, so that
/// it lands nowhere.
pub(crate) fn never_lands(plan: &Plan, unit: &Unit) -> bool {
    let bolt = unit.bolt.as_ref().and_then(|bolt| plan.bolt(bolt));
    unit.state == UnitState::Dropped || bolt.is_some_and(|bolt| bolt.state == BoltState::Dropped)
}

/// Whether `unit`, as `plan` would hold it, reaches a circle through the
/// units that it waits for. Work runs somewhere only once its whole bolt has
/// landed, so a wait on where a unit's work runs is a wait on each unit of
/// that unit's bolt (a-unit-can-wait-for-where-another-units-work-runs).
pub(crate) fn circles(plan: &Plan, unit: &Unit) -> bool {
    fn on<'a>(plan: &'a Plan, wait: &'a Wait) -> Vec<&'a Unit> {
        let Some(waited) = plan.unit(wait.unit()) else {
            return Vec::new();
        };
        if wait.is_merged() || waited.bolt.is_none() {
            return vec![waited];
        }
        let of_its_bolt = plan.units.iter().filter(|unit| {
            unit.id == waited.id || unit.bolt == waited.bolt && unit.state != UnitState::Dropped
        });
        of_its_bolt.collect()
    }
    fn visit<'a>(
        plan: &'a Plan,
        waits: &'a [Wait],
        path: &mut Vec<&'a str>,
        done: &mut BTreeSet<&'a str>,
    ) -> bool {
        for waited in waits.iter().flat_map(|wait| on(plan, wait)) {
            if path.contains(&waited.id.as_str()) {
                return true;
            }
            if done.contains(waited.id.as_str()) {
                continue;
            }
            path.push(&waited.id);
            if visit(plan, &waited.waits, path, done) {
                return true;
            }
            path.pop();
            done.insert(&waited.id);
        }
        false
    }
    if unit.waits_for(&unit.id) {
        return true;
    }
    let mut path = vec![unit.id.as_str()];
    visit(plan, &unit.waits, &mut path, &mut BTreeSet::new())
}

/// The refusal of a wait of `unit` on `waited`, which is not in its bolt
/// and whose work has not landed, with the ways on.
fn across(plan: &Plan, unit: &Unit, waited: &Unit) -> Refusal {
    let (named, on) = (unit_words(unit), unit_words(waited));
    let one_repository = unit.repository == waited.repository;
    let bolt = waited.bolt.as_ref().map(|_| bolt_of(plan, waited));
    let state = waited.bolt.as_ref().and_then(|bolt| plan.bolt(bolt));
    let state = state.map(|bolt| bolt.state);
    let of = bolt.map_or_else(
        || ", a unit with no bolt".to_owned(),
        |bolt| format!(" of {bolt}"),
    );
    let why = if never_lands(plan, waited) {
        "which was dropped and never lands: take the wait out".to_owned()
    } else if state == Some(BoltState::Closed) {
        format!("which landed without it: plan {named} once that unit's work has landed")
    } else if waited.bolt.is_none() && one_repository {
        format!("which has not merged: put both into one bolt, or plan {named} once it has merged")
    } else if waited.bolt.is_none() {
        format!("which has not merged: plan {named} once it has merged")
    } else if one_repository {
        format!("which has not landed: put {named} into that bolt, or plan it once that bolt has landed")
    } else {
        format!("which has not landed: plan {named} once that bolt has landed")
    };
    Refusal::new(
        Rule::WaitAcrossBolts,
        format!("{named} waits for {on}{of}, {why}"),
    )
}

/// The bolt of `unit` in words, by its id alone where `plan` does not hold it.
fn bolt_of(plan: &Plan, unit: &Unit) -> String {
    let id = unit.bolt.as_deref().unwrap_or_default();
    plan.bolt(id)
        .map_or_else(|| format!("bolt {id}"), bolt_words)
}

/// The refusal of an act that needs a queued unit on `unit`.
pub(crate) fn not_queued(unit: &Unit) -> Refusal {
    Refusal::new(
        Rule::UnitNotQueued,
        format!(
            "{} is {}, not queued",
            unit_words(unit),
            unit_state_words(unit.state)
        ),
    )
}

/// The refusal of `points` off the scale for `named`.
pub(crate) fn off_scale(named: &str, points: u32) -> Refusal {
    Refusal::new(
        Rule::PointsOffScale,
        format!(
            "{named} has {points} points, which is no number of 1, 2, 3, 5, 8, 13, 21, 34, 55 and 89"
        ),
    )
}

/// The refusal of a name for `named` that `holder` of `repository` holds.
pub(crate) fn name_taken(named: &str, repository: &str, holder: &str) -> Refusal {
    Refusal::new(
        Rule::NameTaken,
        format!("{named} takes the name of {holder} of {repository}"),
    )
}

/// Where a bolt stands, in words.
fn bolt_state_words(state: BoltState) -> &'static str {
    match state {
        BoltState::Open => "open",
        BoltState::Closed => "closed",
        BoltState::Dropped => "dropped",
    }
}

/// A bolt by its id and its name.
pub(crate) fn bolt_words(bolt: &Bolt) -> String {
    format!("bolt {} ({})", bolt.bolt, bolt.name)
}

/// A unit by its id and its name.
pub(crate) fn unit_words(unit: &Unit) -> String {
    format!("unit {} ({})", unit.id, unit.name)
}

/// Where a unit stands, in words.
pub(crate) fn unit_state_words(state: UnitState) -> &'static str {
    match state {
        UnitState::Queued => "queued",
        UnitState::Started => "started",
        UnitState::CameBack => "back with nothing merged",
        UnitState::Merged => "merged",
        UnitState::Dropped => "dropped",
    }
}

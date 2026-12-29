//! The judge: it takes the standing and one act, and takes the act whole
//! or refuses it with its rule and changes nothing
//! (rollways-rules-judge-each-act-against-the-plan-as-it-stands). This
//! file holds the acts on the plan, on an intent's next elaboration and on
//! a bolt's owner; `proposing` holds the acts on a proposal, and `parts`
//! the acts on a proposal's parts.

use crate::act::{
    Act, Answer, AnswerElaboration, Approve, MoveBolt, OwnBolt, ProposeElaboration, SetPolicy,
    UnownBolt,
};
use crate::parts;
use crate::plan::{
    on_scale, Approval, Bolt, BoltState, Elaboration, ElaborationState, NewUnit, Owner,
    OwnerSource, Plan, Policy, Standing, Unit, UnitState,
};
use crate::proposing::{self, View};
use crate::tries;
use crate::verdict::{Refusal, Rule, Verdict};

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
/// drop overtook (a-proposal-takes-a-yes-for-each-owners-part).
pub fn judge_at(standing: &mut Standing, act: &Act, number: u64) -> Result<(), Refusal> {
    judge(standing, act)?;
    parts::numbered(standing, act, number);
    Ok(())
}

/// The verdict on `act` against `standing`.
pub fn verdict(standing: &Standing, act: &Act) -> Verdict {
    let mut next = standing.clone();
    match judge(&mut next, act) {
        Ok(()) => Verdict::Taken(next),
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
        Act::AddUnit(add) => add_unit(&mut standing.plan, &add.unit),
        Act::MoveBolt(moved) => reorder(&mut standing.plan, moved),
        Act::HoldBolt(on) => hold(&mut standing.plan, &on.bolt, true),
        Act::ReleaseBolt(on) => hold(&mut standing.plan, &on.bolt, false),
        Act::CloseBolt(on) => close(&mut standing.plan, &on.bolt),
        Act::StartUnit(on) => start_unit(&mut standing.plan, &on.unit),
        Act::MergeUnit(on) => tries::merge(standing, &on.unit),
        Act::DropUnit(on) => drop_unit(&mut standing.plan, &on.unit),
        Act::FinishTry(end) => tries::finish(standing, end),
        Act::Retry(retry) => tries::retry(standing, retry),
        Act::Remove(remove) => tries::remove(standing, remove),
        Act::ProposeElaboration(propose) => propose_elaboration(standing, propose),
        Act::AnswerElaboration(answer) => answer_elaboration(standing, answer),
        Act::SetPolicy(set) => set_policy(&mut standing.plan, set),
        Act::Approve(approve) => approve_head(&mut standing.plan, approve),
        Act::OwnBolt(own) => own_bolt(standing, own),
        Act::SetParts(set) => parts::set_parts(standing, set),
        Act::AnswerPart(answer) => parts::answer_part(standing, answer),
        Act::UnownBolt(unown) => unown_bolt(standing, unown),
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
            let view = View::of(proposal, &standing.plan, proposal.last_change());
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

/// An intent's next elaboration proposed, which then waits for a member's
/// yes, where its id is new and no next elaboration of any of its intents,
/// each matched by its name at any version, waits; the refusal names each
/// intent that has one. It touches neither the plan nor the proposals
/// (rollway-holds-an-intents-next-elaboration-for-a-members-yes;
/// an-intent-has-at-most-one-next-elaboration-waiting;
/// planning-objects-are-fixed-in-code).
fn propose_elaboration(
    standing: &mut Standing,
    propose: &ProposeElaboration,
) -> Result<(), Refusal> {
    let named = format!(
        "elaboration {} of {}",
        propose.elaboration,
        propose.intents.join(" and ")
    );
    if let Some(existing) = standing.elaboration(&propose.elaboration) {
        return Err(Refusal::new(
            Rule::ElaborationExists,
            format!(
                "{named} takes the id of {}, which is {}",
                elaboration_words(existing),
                elaboration_state_words(existing.state)
            ),
        ));
    }
    let waiting: Vec<String> = propose
        .intents
        .iter()
        .filter_map(|intent| {
            let waiting = standing.elaboration_waiting(intent)?;
            Some(format!("{intent} has {}", elaboration_words(waiting)))
        })
        .collect();
    if !waiting.is_empty() {
        return Err(Refusal::new(
            Rule::IntentWaits,
            format!(
                "{named} comes while {}, which waits for a member's answer",
                waiting.join(", and ")
            ),
        ));
    }
    standing.elaborations.push(Elaboration {
        elaboration: propose.elaboration.clone(),
        subject: propose.subject.clone(),
        intents: propose.intents.clone(),
        kind: propose.kind.clone(),
        state: ElaborationState::Waiting,
    });
    Ok(())
}

/// A member's answer to a waiting next elaboration, which leaves it
/// approved, sent back or dropped, and its intents free for a new one. It
/// touches neither the plan nor the proposals.
fn answer_elaboration(standing: &mut Standing, answer: &AnswerElaboration) -> Result<(), Refusal> {
    let Some(elaboration) = standing
        .elaborations
        .iter_mut()
        .find(|elaboration| elaboration.elaboration == answer.elaboration)
    else {
        return Err(Refusal::new(
            Rule::ElaborationUnknown,
            format!(
                "elaboration {} is no next elaboration that Rollway proposed",
                answer.elaboration
            ),
        ));
    };
    if !elaboration.waits() {
        return Err(Refusal::new(
            Rule::ElaborationNotWaiting,
            format!(
                "{} is {}, not waiting",
                elaboration_words(elaboration),
                elaboration_state_words(elaboration.state)
            ),
        ));
    }
    elaboration.state = match answer.answer {
        Answer::Approved => ElaborationState::Approved,
        Answer::SentBack => ElaborationState::SentBack,
        Answer::Dropped => ElaborationState::Dropped,
    };
    Ok(())
}

/// A next elaboration by its id and its intents.
fn elaboration_words(elaboration: &Elaboration) -> String {
    format!(
        "elaboration {} of {}",
        elaboration.elaboration,
        elaboration.intents.join(" and ")
    )
}

/// Where a next elaboration stands, in words.
fn elaboration_state_words(state: ElaborationState) -> &'static str {
    match state {
        ElaborationState::Waiting => "waiting",
        ElaborationState::Approved => "approved",
        ElaborationState::SentBack => "sent back",
        ElaborationState::Dropped => "dropped",
    }
}

/// A unit added to an open bolt of its repository. No proposal is asked
/// (an-open-bolt-takes-new-units-until-it-lands;
/// a-repository-is-in-at-most-one-waiting-proposal).
fn add_unit(plan: &mut Plan, unit: &NewUnit) -> Result<(), Refusal> {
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
    plan.units.push(made);
    Ok(())
}

/// An open bolt moved to the head of its repository's line, or after
/// another open bolt of that repository.
fn reorder(plan: &mut Plan, moved: &MoveBolt) -> Result<(), Refusal> {
    let bolt = bolt_open(plan, &moved.bolt)?.clone();
    let place = match &moved.after {
        None => None,
        Some(after) if *after == bolt.bolt => {
            return Err(Refusal::new(
                Rule::LineAfterItself,
                format!("{} is moved after itself", bolt_words(&bolt)),
            ));
        }
        Some(after) => {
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
    let line = plan.lines.entry(bolt.repository.clone()).or_default();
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

/// An open bolt held where `held`, or released.
fn hold(plan: &mut Plan, bolt: &str, held: bool) -> Result<(), Refusal> {
    let open = bolt_open(plan, bolt)?;
    if open.held == held {
        return Err(if held {
            Refusal::new(Rule::BoltHeld, format!("{} is held", bolt_words(open)))
        } else {
            Refusal::new(
                Rule::BoltNotHeld,
                format!("{} is not held", bolt_words(open)),
            )
        });
    }
    if let Some(open) = plan.bolt_mut(bolt) {
        open.held = held;
    }
    Ok(())
}

/// An open bolt that is not held closed, once none of its units runs. It
/// leaves its repository's line. A close says that the bolt has landed, so a
/// unit that is still queued or came back stays so in the closed bolt, where
/// nothing starts it, until a proposal moves the queued one or either is
/// dropped
/// (a-bolts-close-waits-on-no-review; a-landing-is-never-a-persons-act;
/// a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended).
fn close(plan: &mut Plan, bolt: &str) -> Result<(), Refusal> {
    let open = bolt_open(plan, bolt)?.clone();
    if open.held {
        return Err(Refusal::new(
            Rule::BoltHeld,
            format!("{} is held", bolt_words(&open)),
        ));
    }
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
        closed.held = false;
        closed.came_back = false;
    }
    Ok(())
}

/// A queued unit started, where its bolt is open or it has no bolt, once
/// its base holds the work of each unit that it waits for.
fn start_unit(plan: &mut Plan, unit: &str) -> Result<(), Refusal> {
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
/// holds the work of each unit that it waits for. The rules take no wait on
/// a merge into another bolt, but a standing that an older build wrote can
/// hold one, and its unit starts only once that bolt has landed.
pub(crate) fn turn_has_come(plan: &Plan, queued: &Unit) -> Result<(), Refusal> {
    if let Some(bolt) = &queued.bolt {
        bolt_open(plan, bolt)?;
    }
    for wait in &queued.waits {
        let waited = match plan.unit(wait) {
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
            None => format!("unit {wait}, which is no unit of the plan"),
        };
        return Err(Refusal::new(
            Rule::WaitNotMerged,
            format!("{} waits for {waited}", unit_words(queued)),
        ));
    }
    Ok(())
}

/// A started unit dropped at its place's drop, as an older store holds it.
fn drop_unit(plan: &mut Plan, unit: &str) -> Result<(), Refusal> {
    let started = known_unit(plan, unit)?;
    if started.state != UnitState::Started {
        return Err(tries::not_started(started));
    }
    if let Some(started) = plan.unit_mut(unit) {
        started.state = UnitState::Dropped;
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

/// That the waits of `unit`, as `plan` would hold it, hold: each names a
/// unit of `plan`, they make no circle, and each unit waited for is in
/// the unit's own bolt or its work has landed.
pub(crate) fn waits_hold(plan: &Plan, unit: &Unit) -> Result<(), Refusal> {
    for wait in &unit.waits {
        if plan.unit(wait).is_none() && *wait != unit.id {
            return Err(Refusal::new(
                Rule::WaitUnknown,
                format!(
                    "{} waits for unit {wait}, which is no unit of the plan or the proposal",
                    unit_words(unit)
                ),
            ));
        }
    }
    if circles(plan, unit) {
        return Err(Refusal::new(
            Rule::WaitsCircle,
            format!(
                "{} would wait for itself through the units that it waits for",
                unit_words(unit)
            ),
        ));
    }
    waits_in_reach(plan, unit)
}

/// That each unit of `plan` that `unit` waits for is in the unit's own bolt
/// or its work has landed.
pub(crate) fn waits_in_reach(plan: &Plan, unit: &Unit) -> Result<(), Refusal> {
    let mut waited = unit.waits.iter().filter_map(|wait| plan.unit(wait));
    match waited.find(|waited| !plan.may_wait(unit, waited)) {
        Some(waited) => Err(across(plan, unit, waited)),
        None => Ok(()),
    }
}

/// Whether `unit`, as `plan` would hold it, reaches a circle through the
/// units that it waits for.
pub(crate) fn circles(plan: &Plan, unit: &Unit) -> bool {
    fn visit<'a>(
        plan: &'a Plan,
        waits: &'a [String],
        path: &mut Vec<&'a str>,
        done: &mut Vec<&'a str>,
    ) -> bool {
        for wait in waits {
            if path.contains(&wait.as_str()) {
                return true;
            }
            if done.contains(&wait.as_str()) {
                continue;
            }
            let Some(waited) = plan.unit(wait) else {
                continue;
            };
            path.push(wait);
            if visit(plan, &waited.waits, path, done) {
                return true;
            }
            path.pop();
            done.push(wait);
        }
        false
    }
    let mut path = vec![unit.id.as_str()];
    visit(plan, &unit.waits, &mut path, &mut Vec::new())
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
    let is_dropped = waited.state == UnitState::Dropped || state == Some(BoltState::Dropped);
    let why = if is_dropped {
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

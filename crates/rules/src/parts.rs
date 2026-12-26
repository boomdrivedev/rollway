//! The acts on a proposal's parts: a parts set, which holds the proposal's
//! work at its last change, and a part's answer, whose newest one stands
//! while the part is as it read it, and which changes the plan at the
//! answer that leaves every part with a yes or a drop that stands
//! (a-proposal-takes-a-yes-for-each-owners-part;
//! a-unit-is-in-the-part-of-each-owner-of-its-intents;
//! a-parts-answer-stands-while-its-part-is-as-the-answer-read-it;
//! a-dropped-parts-work-stays-out-of-the-plan).

use std::collections::BTreeSet;

use crate::act::{Answer, AnswerPart, AnsweredUnit, SetParts};
use crate::plan::{Plan, Standing};
use crate::proposal::{
    Does, PartAnswer, PartStanding, PartState, PartsSet, Proposal, ProposalPart, ProposalState,
    ProposedBolt,
};
use crate::proposing::{check, not_waiting, read_change, units_agree, unknown, View};
use crate::signed::{part_unchanged, unchanged};
use crate::verdict::{Refusal, Rule};

/// The parts of `proposal` as its change `at` leaves it, over `plan`:
/// those of its newest parts set at or before `at`, each with its units
/// that the proposal then touches, and each unit that no part names in the
/// part of no owner. A part with no unit is no part.
fn parts_of(proposal: &Proposal, plan: &Plan, view: &View, at: u64) -> Vec<ProposalPart> {
    let set = proposal.parts.iter().rfind(|set| set.change <= at);
    let mut named: BTreeSet<&str> = BTreeSet::new();
    let mut parts: Vec<(Option<String>, Vec<String>, BTreeSet<String>)> = Vec::new();
    for part in set.map_or(&[][..], |set| &set.parts) {
        named.extend(part.units.iter().map(String::as_str));
        let units = part
            .units
            .iter()
            .filter(|unit| view.units.contains_key(*unit))
            .cloned()
            .collect();
        parts.push((part.owner.clone(), part.intents.clone(), units));
    }
    let unnamed: BTreeSet<String> = view
        .units
        .keys()
        .filter(|unit| !named.contains(unit.as_str()))
        .cloned()
        .collect();
    if !unnamed.is_empty() {
        match parts.iter_mut().find(|(owner, ..)| owner.is_none()) {
            Some((_, _, units)) => units.extend(unnamed),
            None => parts.push((None, Vec::new(), unnamed)),
        }
    }
    parts
        .into_iter()
        .filter(|(_, _, units)| !units.is_empty())
        .map(|(owner, intents, units)| {
            let units: Vec<_> = units
                .iter()
                .filter_map(|unit| view.units.get(unit))
                .cloned()
                .collect();
            let held: BTreeSet<&str> = units
                .iter()
                .filter_map(|unit| unit.bolt.as_deref())
                .collect();
            let bolts = held
                .into_iter()
                .filter_map(|bolt| bolt_of(view, plan, bolt))
                .collect();
            ProposalPart {
                owner,
                intents,
                bolts,
                units,
            }
        })
        .collect()
}

/// The bolt `id` as the proposal, as `view` holds it, makes or names it,
/// else as `plan` holds it.
fn bolt_of(view: &View, plan: &Plan, id: &str) -> Option<ProposedBolt> {
    view.bolts
        .iter()
        .find(|bolt| bolt.bolt == id)
        .cloned()
        .or_else(|| {
            plan.bolt(id).map(|open| ProposedBolt {
                bolt: open.bolt.clone(),
                repository: open.repository.clone(),
                name: open.name.clone(),
                goal: open.goal.clone(),
                new: false,
            })
        })
}

/// The parts of `proposal` as its change `at` leaves it.
fn parts_at(proposal: &Proposal, plan: &Plan, at: u64) -> Vec<ProposalPart> {
    parts_of(proposal, plan, &View::of(proposal, plan, at), at)
}

/// Whether `answer`, which read the part of its owner at its change,
/// stands at the change that left the part as `part`: the part's units
/// and bolts are as the answer read them.
fn stands(proposal: &Proposal, plan: &Plan, answer: &PartAnswer, part: &ProposalPart) -> bool {
    parts_at(proposal, plan, answer.changes)
        .iter()
        .find(|read| read.owner == answer.owner)
        .is_some_and(|read| read.units == part.units && read.bolts == part.bolts)
}

/// Where `part` of `proposal` stands at the change that left it as it is,
/// with its newest answer and whether that answer stands.
fn standing_of(proposal: &Proposal, plan: &Plan, part: ProposalPart) -> PartStanding {
    let answer = proposal.answer_of(part.owner.as_deref()).cloned();
    let stands = answer
        .as_ref()
        .is_some_and(|answer| stands(proposal, plan, answer, &part));
    let state = match &answer {
        Some(answer) if stands => match answer.answer {
            Answer::Approved => PartState::Approved,
            Answer::SentBack => PartState::SentBack,
            Answer::Dropped => PartState::Dropped,
        },
        _ => PartState::Waiting,
    };
    PartStanding {
        part,
        state,
        answer,
        stands,
    }
}

/// A part's owner in words: the part of a member, or the part of no
/// owner.
fn part_words(owner: Option<&str>) -> String {
    match owner {
        Some(member) => format!("the part of {member}"),
        None => "the part of no owner".to_owned(),
    }
}

impl Standing {
    /// The parts of the proposal `proposal` as its changes up to the one
    /// numbered `changes` leave it, in the order of its parts set, the
    /// part of no owner that no set names last. None where no proposal
    /// `proposal` is made.
    pub fn parts(&self, proposal: &str, changes: u64) -> Option<Vec<ProposalPart>> {
        let proposal = self.proposal(proposal)?;
        Some(parts_at(proposal, &self.plan, changes))
    }

    /// Each part of the proposal `proposal` as its change `changes` leaves
    /// it, with where it stands there, its newest answer and whether that
    /// answer stands. None where no proposal `proposal` is made.
    pub fn part_standings(&self, proposal: &str, changes: u64) -> Option<Vec<PartStanding>> {
        let proposal = self.proposal(proposal)?;
        Some(
            parts_at(proposal, &self.plan, changes)
                .into_iter()
                .map(|part| standing_of(proposal, &self.plan, part))
                .collect(),
        )
    }

    /// The units that a yes of the part of `owner` of the proposal
    /// `proposal`, which read its changes up to the one numbered `changes`,
    /// names: each unit of the part that the proposal then adds, changes or
    /// moves, with the claims that it gives it, in the order of their ids.
    /// None where no proposal `proposal` is made or it has no such part.
    pub fn part_yes_units(
        &self,
        proposal: &str,
        owner: Option<&str>,
        changes: u64,
    ) -> Option<Vec<AnsweredUnit>> {
        let parts = self.parts(proposal, changes)?;
        let part = parts
            .into_iter()
            .find(|part| part.owner.as_deref() == owner)?;
        Some(
            part.units
                .iter()
                .filter(|unit| unit.does != Does::Drop)
                .map(|unit| AnsweredUnit {
                    unit: unit.id.clone(),
                    claims: unit.claims.clone(),
                })
                .collect(),
        )
    }
}

/// A waiting proposal's parts set as of its last change, where each part
/// has its own owner, names each bolt and unit once and holds a unit, each
/// unit that the proposal touches is in a part, each unit that a part
/// names is one that it touches, and each part's bolts are those that its
/// units are in. A set at a change that a set has replaces it.
pub(crate) fn set_parts(standing: &mut Standing, set: &SetParts) -> Result<(), Refusal> {
    let Some(index) = standing
        .proposals
        .iter()
        .position(|proposal| proposal.proposal == set.proposal)
    else {
        return Err(unknown(&set.proposal));
    };
    let proposal = &standing.proposals[index];
    if !proposal.waits() {
        return Err(not_waiting(proposal));
    }
    let differ = |words: String| Err(Refusal::new(Rule::PartsDiffer, words));
    let last = proposal.last_change();
    if set.change != last {
        return differ(format!(
            "the parts of proposal {} are set as of change {}, and its last change is {last}",
            proposal.proposal, set.change
        ));
    }
    let at = format!("proposal {} at change {last}", proposal.proposal);
    let view = View::of(proposal, &standing.plan, last);
    let mut owners = BTreeSet::new();
    let mut named = BTreeSet::new();
    for part in &set.parts {
        let whose = part_words(part.owner.as_deref());
        if !owners.insert(part.owner.as_deref()) {
            return differ(format!("{at} has {whose} twice"));
        }
        if part.units.is_empty() {
            return differ(format!("{whose} of {at} holds no unit"));
        }
        let mut units = BTreeSet::new();
        for unit in &part.units {
            if !units.insert(unit.as_str()) {
                return differ(format!("{whose} of {at} names unit {unit} twice"));
            }
            if !view.units.contains_key(unit) {
                return differ(format!(
                    "{whose} of {at} names unit {unit}, which the proposal does not touch"
                ));
            }
            named.insert(unit.as_str());
        }
        let mut bolts = BTreeSet::new();
        for bolt in &part.bolts {
            if !bolts.insert(bolt.as_str()) {
                return differ(format!("{whose} of {at} names bolt {bolt} twice"));
            }
        }
        let held: BTreeSet<&str> = part
            .units
            .iter()
            .filter_map(|unit| view.units.get(unit)?.bolt.as_deref())
            .collect();
        if let Some(bolt) = bolts.difference(&held).next() {
            return differ(format!(
                "{whose} of {at} names bolt {bolt}, which none of its units is in"
            ));
        }
        if let Some(bolt) = held.difference(&bolts).next() {
            return differ(format!(
                "{whose} of {at} does not name bolt {bolt}, which one of its units is in"
            ));
        }
    }
    if let Some(unit) = view
        .units
        .values()
        .find(|unit| !named.contains(unit.id.as_str()))
    {
        return differ(format!(
            "unit {} ({}), which {at} touches, is in no part",
            unit.id, unit.name
        ));
    }
    let parts = &mut standing.proposals[index].parts;
    parts.retain(|each| each.change != set.change);
    parts.push(PartsSet {
        change: set.change,
        parts: set.parts.clone(),
    });
    Ok(())
}

/// A member's answer to one part of a waiting proposal, which replaces the
/// part's answer before it. A yes or a drop that leaves every part of the
/// proposal, as the change that it read leaves it, with a yes or a drop
/// that stands applies the proposal as that change leaves it without the
/// dropped parts' work, all or none, or ends it dropped where each part is
/// dropped. Any other answer changes no plan and checks none.
pub(crate) fn answer_part(standing: &mut Standing, answer: &AnswerPart) -> Result<(), Refusal> {
    let Some(index) = standing
        .proposals
        .iter()
        .position(|proposal| proposal.proposal == answer.proposal)
    else {
        return Err(unknown(&answer.proposal));
    };
    let proposal = &standing.proposals[index];
    if !proposal.waits() {
        return Err(not_waiting(proposal));
    }
    read_change(proposal, answer.changes)?;
    let named = answer.proposal_hash.as_deref();
    unchanged(standing, proposal, named, Some(answer.changes))?;
    let plan = &standing.plan;
    let view = View::of(proposal, plan, answer.changes);
    let parts = parts_of(proposal, plan, &view, answer.changes);
    let whose = part_words(answer.owner.as_deref());
    let at = format!(
        "{whose} of proposal {} at change {}",
        proposal.proposal, answer.changes
    );
    let Some(part) = parts.iter().find(|part| part.owner == answer.owner) else {
        let owners: Vec<String> = parts
            .iter()
            .map(|part| part_words(part.owner.as_deref()))
            .collect();
        return Err(Refusal::new(
            Rule::PartUnknown,
            format!(
                "proposal {} at change {} has no {}: its parts are {}",
                proposal.proposal,
                answer.changes,
                whose.trim_start_matches("the "),
                owners.join(" and ")
            ),
        ));
    };
    let named = answer.part_hash.as_deref();
    part_unchanged(standing, &answer.proposal, answer.owner.as_deref(), named)?;
    match answer.answer {
        Answer::Approved => {
            let staying: Vec<_> = part
                .units
                .iter()
                .filter(|unit| unit.does != Does::Drop)
                .collect();
            units_agree(&staying, &answer.units, &at)?;
        }
        Answer::SentBack | Answer::Dropped => {
            if let Some(unit) = answer.units.first() {
                return Err(Refusal::new(
                    Rule::AnswerUnitsDiffer,
                    format!(
                        "a send back or a drop of {at} names no unit, and the answer names unit {}",
                        unit.unit
                    ),
                ));
            }
        }
    }
    let mut next = proposal.clone();
    next.answers.retain(|each| each.owner != answer.owner);
    next.answers.push(PartAnswer {
        owner: answer.owner.clone(),
        answer: answer.answer,
        changes: answer.changes,
    });
    if answer.answer != Answer::SentBack {
        let standings: Vec<PartStanding> = parts
            .into_iter()
            .map(|part| standing_of(&next, plan, part))
            .collect();
        let ended = standings
            .iter()
            .all(|part| matches!(part.state, PartState::Approved | PartState::Dropped));
        if ended {
            let dropped: BTreeSet<&str> = standings
                .iter()
                .filter(|part| part.state == PartState::Dropped)
                .flat_map(|part| part.part.units.iter().map(|unit| unit.id.as_str()))
                .collect();
            if standings
                .iter()
                .all(|part| part.state == PartState::Dropped)
            {
                next.state = ProposalState::Dropped;
            } else {
                let kept = without(&view, &dropped);
                check(plan, &kept, &proposal.repositories)?;
                standing.plan = kept.leaves(plan);
                next.state = ProposalState::Approved;
            }
        }
    }
    standing.proposals[index] = next;
    Ok(())
}

/// The proposal as `view` holds it without each unit of `dropped`, and
/// without each bolt that it makes that then holds no unit that it adds
/// or moves into it.
fn without(view: &View, dropped: &BTreeSet<&str>) -> View {
    let mut kept = view.clone();
    kept.units
        .retain(|unit, _| !dropped.contains(unit.as_str()));
    let filled: BTreeSet<String> = kept
        .staying()
        .filter_map(|unit| unit.bolt.clone())
        .collect();
    kept.bolts
        .retain(|bolt| !bolt.new || filled.contains(&bolt.bolt));
    kept
}

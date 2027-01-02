//! The acts on a proposal's parts: a parts set, which holds the proposal's
//! work at its last change, and a part's answer, whose newest one stands
//! while the part is as it read it and no later no took it away, and which
//! changes the plan at the answer that leaves every part with a yes or a
//! drop that stands
//! (a-proposal-takes-a-yes-for-each-owners-part;
//! a-unit-is-in-the-part-of-each-owner-of-its-intents;
//! a-parts-answer-stands-while-its-part-is-as-the-answer-read-it;
//! a-dropped-parts-work-stays-out-of-the-plan).

use std::collections::{BTreeMap, BTreeSet};

use crate::act::{Act, Answer, AnswerPart, AnsweredUnit, Read, SetParts};
use crate::changes;
use crate::plan::{Plan, Standing};
use crate::proposal::{
    Does, Part, PartAnswer, PartStanding, PartState, PartsSet, Proposal, ProposalPart,
    ProposalState, ProposedBolt, ProposedUnit,
};
use crate::proposing::{
    apply, check, not_waiting, read_change, units_agree, unknown, Before, View,
};
use crate::signed::{
    counts_always, has_read_each_no, hash_of, part_hash, part_unchanged, proposal_hash, unchanged,
};
use crate::tries::{closed, ClosedBolt};
use crate::verdict::{Refusal, Rule};

/// The parts of `proposal` as its change `at` leaves it, in the reading `view`,
/// which finds a bolt that it does not hold in `before`: those of its newest parts
/// set at or before `at`, each with its units that the reading holds, and each unit
/// that no part names in the part of no owner. A part with no unit is no part.
fn parts_of(proposal: &Proposal, before: &Before<'_>, view: &View, at: u64) -> Vec<ProposalPart> {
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
                .filter_map(|bolt| bolt_of(view, before, bolt))
                .collect();
            let milestones = view.milestones.of_units(&units);
            ProposalPart {
                owner,
                intents,
                bolts,
                units,
                no_work: view.no_work.clone(),
                milestones,
            }
        })
        .collect()
}

/// The bolt `id` as the proposal, as `view` holds it, makes or names it,
/// else as `before` holds it.
fn bolt_of(view: &View, before: &Before<'_>, id: &str) -> Option<ProposedBolt> {
    view.bolts
        .iter()
        .find(|bolt| bolt.bolt == id)
        .cloned()
        .or_else(|| {
            before.bolt(id).map(|open| ProposedBolt {
                bolt: open.bolt.clone(),
                repository: open.repository.clone(),
                name: open.name.clone(),
                goal: open.goal.clone(),
                new: false,
            })
        })
}

/// The parts of `proposal` as its change `at` leaves it, each with what a reader of
/// the proposal is shown.
fn parts_at(proposal: &Proposal, plan: &Plan, at: u64) -> Vec<ProposalPart> {
    if !proposal.waits() {
        return whole_parts(proposal, plan, at);
    }
    let view = View::waiting(proposal, plan, at);
    parts_of(proposal, &Before::plan(plan), &view, at)
}

/// The parts of `proposal` as its change `at` leaves it, each with what its answers
/// settled, whose hashes no answer changes.
pub(crate) fn whole_parts(proposal: &Proposal, plan: &Plan, at: u64) -> Vec<ProposalPart> {
    let view = View::whole(proposal, plan, at);
    parts_of(proposal, &Before::whole(proposal, plan), &view, at)
}

/// Where `part` of `proposal` stands at the change that left it as it is,
/// with its newest answer and whether that answer stands: whether the part is
/// the one that the answer read, by its hash. A parts set takes no signature
/// and can replace the set that the answer read, so the part is never read
/// again from the sets.
fn standing_of(proposal: &Proposal, part: ProposalPart) -> PartStanding {
    let answer = proposal.answer_of(part.owner.as_deref()).cloned();
    let stands = answer
        .as_ref()
        .is_some_and(|answer| answer.part_hash == hash_of(&proposal.proposal, &part));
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
                .map(|part| standing_of(proposal, part))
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

    /// The open bolts that an answer to the waiting proposal
    /// `proposal`, as its last change leaves it, closes, since it leaves nothing
    /// of them to do and nothing of them merged; none where no such proposal
    /// waits.
    ///
    /// `answered` is the answer and the owner of its part. One that ends the
    /// proposal closes what the rules close at it. A yes to a part beside which
    /// others still wait changes no plan yet, and closes each bolt that its part
    /// takes a unit out of, where nothing is left of it once this part and those
    /// approved are applied, and no part that waits puts work in it. With none
    /// given, it is a yes to each part that is not dropped.
    pub fn closes(
        &self,
        proposal: &str,
        answered: Option<(Answer, Option<&str>)>,
    ) -> Vec<ClosedBolt> {
        let mut proposals = self.proposals.iter();
        let index = proposals.position(|each| each.proposal == proposal && each.waits());
        let Some(index) = index else {
            return Vec::new();
        };
        let held = &self.proposals[index];
        let last = held.last_change();
        if let Some((answer, owner)) = answered {
            let mut after = self.clone();
            let act = AnswerPart {
                proposal: proposal.to_owned(),
                proposal_hash: proposal_hash(self, proposal).unwrap_or_default(),
                part_hash: part_hash(self, proposal, owner).unwrap_or_default(),
                owner: owner.map(str::to_owned),
                answer,
                changes: last,
                units: match answer {
                    Answer::Approved => self.part_yes_units(proposal, owner, last),
                    Answer::SentBack | Answer::Dropped => None,
                }
                .unwrap_or_default(),
                read_up_to: Read { number: u64::MAX },
            };
            // One that the rules refuse leaves the proposal waiting, and closes
            // nothing by itself.
            let _ = answer_part(&mut after, &act);
            if answer != Answer::Approved || !after.proposals[index].waits() {
                return closed(self, &after);
            }
        }

        let view = View::waiting(held, &self.plan, last);
        let (mut taken, mut dropped, mut waiting) = (Vec::new(), Vec::new(), Vec::new());
        let mut own = BTreeSet::new();
        for part in self.part_standings(proposal, last).unwrap_or_default() {
            let is_answered =
                answered.is_some_and(|(_, owner)| part.part.owner.as_deref() == owner);
            let units = part.part.units;
            if is_answered {
                own.extend(units.iter().map(|unit| unit.id.clone()));
            }
            match part.state {
                _ if is_answered => taken.extend(units),
                PartState::Dropped => dropped.extend(units),
                PartState::Approved => taken.extend(units),
                PartState::Waiting | PartState::SentBack if answered.is_none() => {
                    taken.extend(units);
                }
                PartState::Waiting | PartState::SentBack => waiting.extend(units),
            }
        }
        let is_in = |units: &[ProposedUnit], id: &str| units.iter().any(|unit| unit.id == id);
        let units = view.units.keys().map(String::as_str);
        let out = units.filter(|id| is_in(&dropped, id) || !is_in(&taken, id));
        let kept = without(&view, &out.collect());
        let mut after = self.clone();
        apply(&mut after, index, &kept);
        let mut closed = closed(self, &after);
        if answered.is_some() {
            let mut of_part = kept;
            of_part.units.retain(|id, _| own.contains(id));
            let takes_from = of_part.takes_from(&self.plan);
            let gets_work = |bolt: &str| {
                let mut stays = waiting.iter().filter(|unit| unit.does != Does::Drop);
                stays.any(|unit| unit.bolt.as_deref() == Some(bolt))
            };
            closed.retain(|each| takes_from.contains(&each.bolt) && !gets_work(&each.bolt));
        }
        closed
    }
}

/// An intent that a unit comes from, by its version, and its owner or none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnedIntent {
    pub intent: String,
    pub owner: Option<String>,
}

/// What one owner's part gathers as [`parts_to_set`] walks the units: its
/// intents in the order it meets them, and the ids of its bolts and of its
/// units.
type Gathered = (Vec<String>, BTreeSet<String>, BTreeSet<String>);

/// The parts to set of the proposal `proposal` of `standing`, as its last
/// change leaves it: each unit that its newest parts set names keeps the parts
/// that the set gives it, and each other unit is in the part of each owner
/// of the intents that `intents_of` gives it, or in the part of no owner where
/// none of them has one. A part's intents are each intent of its units that has
/// the part's owner or no owner, each once, and its bolts each bolt that
/// one of its units is in. The parts are in the order of their owners'
/// ids, the part of no owner last, and each part's bolts and units in the
/// order of their ids (a-unit-is-in-the-part-of-each-owner-of-its-intents).
///
/// A unit that an answer settled keeps the parts that the newest set gives it too, so
/// that the hash of a part, and the intents of a unit that is work, stay what they
/// are; and where that set does not name it, no part does.
///
/// `again` gives, by the id of each unit that was dropped and added again
/// under another id, the id that it had, whose parts it keeps.
pub fn parts_to_set(
    standing: &Standing,
    proposal: &str,
    again: &BTreeMap<String, String>,
    intents_of: impl Fn(&ProposedUnit) -> Vec<OwnedIntent>,
) -> Vec<Part> {
    let Some(held) = standing.proposal(proposal) else {
        return Vec::new();
    };
    let (waiting, whole) = both(held, &standing.plan);
    let newest = held.parts.last().map_or(&[][..], |set| &set.parts[..]);
    let mut by_owner: BTreeMap<Option<String>, Gathered> = BTreeMap::new();
    let mut add = |owner: Option<String>, intents: Vec<String>, unit: &ProposedUnit| {
        let (held, bolts, units) = by_owner.entry(owner).or_default();
        for intent in intents {
            if !held.contains(&intent) {
                held.push(intent);
            }
        }
        units.insert(unit.id.clone());
        bolts.extend(unit.bolt.clone());
    };
    for unit in units_of_both(&waiting, &whole) {
        let kept: Vec<&Part> = newest
            .iter()
            .filter(|part| {
                let had = again.get(&unit.id);
                part.units.contains(&unit.id) || had.is_some_and(|had| part.units.contains(had))
            })
            .collect();
        if !kept.is_empty() {
            for part in kept {
                add(part.owner.clone(), part.intents.clone(), unit);
            }
            continue;
        }
        if !waiting.units.contains_key(&unit.id) {
            continue;
        }
        let intents = intents_of(unit);
        let mut owners: Vec<&str> = Vec::new();
        for owner in intents.iter().filter_map(|intent| intent.owner.as_deref()) {
            if !owners.contains(&owner) {
                owners.push(owner);
            }
        }
        let of = |owner: Option<&str>| -> Vec<String> {
            intents
                .iter()
                .filter(|intent| intent.owner.is_none() || intent.owner.as_deref() == owner)
                .map(|intent| intent.intent.clone())
                .collect()
        };
        if owners.is_empty() {
            add(None, of(None), unit);
        }
        for owner in owners {
            add(Some(owner.to_owned()), of(Some(owner)), unit);
        }
    }
    let mut parts: Vec<Part> = by_owner
        .into_iter()
        .map(|(owner, (intents, bolts, units))| Part {
            owner,
            intents,
            bolts: bolts.into_iter().collect(),
            units: units.into_iter().collect(),
        })
        .collect();
    parts.sort_by_key(|part| (part.owner.is_none(), part.owner.clone()));
    parts
}

/// What waits of `proposal` at its last change, and the whole of it there.
fn both(proposal: &Proposal, plan: &Plan) -> (View, View) {
    let last = proposal.last_change();
    let waiting = View::waiting(proposal, plan, last);
    (waiting, View::whole(proposal, plan, last))
}

/// Each unit that `waiting` or `whole` holds, once, in the order of their ids, as it
/// waits where it does.
fn units_of_both<'a>(waiting: &'a View, whole: &'a View) -> impl Iterator<Item = &'a ProposedUnit> {
    let mut units: BTreeMap<&str, &ProposedUnit> = BTreeMap::new();
    for (id, unit) in whole.units.iter().chain(&waiting.units) {
        units.insert(id, unit);
    }
    units.into_values()
}

/// A waiting proposal's parts set as of its last change, where each part
/// has its own owner, names each bolt and unit once and holds a unit, each
/// unit that waits is in a part, each unit that a part
/// names is one that the proposal touches, or touched before an answer settled it,
/// and each part's bolts are those that its
/// units are in. A set at a change that a set has replaces it.
///
/// One unit that waits can be in no part: one that became work and that a change
/// then drops, since a set that an older build wrote does not name it, as the
/// proposal held nothing of it there.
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
    let (waiting, whole) = both(proposal, &standing.plan);
    let touched: BTreeMap<&str, &ProposedUnit> = units_of_both(&waiting, &whole)
        .map(|unit| (unit.id.as_str(), unit))
        .collect();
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
            if !touched.contains_key(unit.as_str()) {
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
            .filter_map(|unit| touched.get(unit.as_str())?.bolt.as_deref())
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
    let mut waits = waiting.units.values();
    if let Some(unit) =
        waits.find(|unit| !named.contains(unit.id.as_str()) && whole.units.contains_key(&unit.id))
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

/// Keeps `number`, that of the taken `act` in the store's order, as the one
/// that a yes and a drop of a part must have read, where the act sets a
/// proposal's parts, sends a part back or drops one
/// (a-proposal-takes-a-yes-for-each-owners-part).
pub(crate) fn numbered(standing: &mut Standing, act: &Act, number: u64) {
    let id = match act {
        Act::SetParts(set) => &set.proposal,
        Act::AnswerPart(answer) if answer.answer != Answer::Approved => &answer.proposal,
        _ => return,
    };
    let mut proposals = standing.proposals.iter_mut();
    if let Some(proposal) = proposals.find(|proposal| proposal.proposal == *id) {
        proposal.must_read = number;
    }
}

/// A member's answer to one part of a waiting proposal, in place of the
/// part's answer before it. A yes and a drop are held to the proposal and to
/// the part by the hashes that they name, and must have read the proposal's
/// newest parts set, send back and drop. A send back is held to nothing of
/// the proposal, and counts where the proposal has no such part.
///
/// A send back takes away each yes, whoever gave it and whichever part it is
/// for: a yes that was taken back never stands again. A drop takes away each
/// yes that does not stand at that moment and each for a unit that it drops.
/// A yes or a drop that leaves every part of the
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
    let counts_always = counts_always(answer);
    let changes = if counts_always {
        proposal.last_change()
    } else {
        unchanged(
            standing,
            proposal,
            &answer.proposal_hash,
            Some(answer.changes),
        )?;
        has_read_each_no(proposal, answer)?;
        answer.changes
    };
    let plan = &standing.plan;
    let view = View::waiting(proposal, plan, changes);
    let parts = parts_of(proposal, &Before::plan(plan), &view, changes);
    let whose = part_words(answer.owner.as_deref());
    let at = format!(
        "{whose} of proposal {} at change {changes}",
        proposal.proposal
    );
    let part = parts.iter().find(|part| part.owner == answer.owner);
    if part.is_none() && !counts_always {
        let owners: Vec<String> = parts
            .iter()
            .map(|part| part_words(part.owner.as_deref()))
            .collect();
        return Err(Refusal::new(
            Rule::PartUnknown,
            format!(
                "proposal {} at change {changes} has no {}: its parts are {}",
                proposal.proposal,
                whose.trim_start_matches("the "),
                owners.join(" and ")
            ),
        ));
    }
    if !counts_always {
        let owner = answer.owner.as_deref();
        part_unchanged(standing, &answer.proposal, owner, &answer.part_hash)?;
    }
    let units = part.map_or(&[][..], |part| &part.units);
    match answer.answer {
        Answer::Approved => {
            let staying: Vec<_> = units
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
    let taken = PartAnswer {
        owner: answer.owner.clone(),
        answer: answer.answer,
        changes,
        part_hash: answer.part_hash.clone(),
    };
    let is_dropped = |unit: &ProposedUnit| units.iter().any(|dropped| dropped.id == unit.id);
    let stays_at_a_drop = |yes: &PartAnswer| {
        let mut others = parts.iter().filter(|part| part.owner == yes.owner);
        others.any(|part| {
            standing_of(proposal, part.clone()).stands && !part.units.iter().any(is_dropped)
        })
    };
    let mut next = proposal.clone();
    next.member_signed = true;
    next.take_answer(taken, |yes| match answer.answer {
        Answer::Approved => false,
        Answer::SentBack => true,
        Answer::Dropped => !stays_at_a_drop(yes),
    });
    let mut applies = None;
    if answer.answer != Answer::SentBack {
        let standings: Vec<PartStanding> = parts
            .into_iter()
            .map(|part| standing_of(&next, part))
            .collect();
        let ended = standings
            .iter()
            .all(|part| matches!(part.state, PartState::Approved | PartState::Dropped));
        if ended {
            let last = View::waiting(proposal, plan, proposal.last_change());
            next.found = Some(changes::found(&last, plan));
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
                applies = Some(kept);
            }
        }
    }
    standing.proposals[index] = next;
    if let Some(kept) = applies {
        apply(standing, index, &kept);
    }
    Ok(())
}

/// The proposal as `view` holds it without each unit of `dropped`, and
/// without each bolt that it makes that then holds no unit that it adds
/// or moves into it, and each place of a claim that no unit left names.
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
    kept.keep_places();
    kept
}

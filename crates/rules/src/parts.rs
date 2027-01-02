//! A proposal's parts: a parts set, which holds the proposal's work at its last
//! change, where each part stands, and what an answer to one closes
//! (a-proposal-takes-a-yes-for-each-owners-part;
//! a-unit-is-in-the-part-of-each-owner-of-its-intents). [`crate::answering`] takes the
//! answers.

use std::collections::{BTreeMap, BTreeSet};

use crate::act::{Act, Answer, AnswerPart, AnsweredUnit, Read, SetParts};
use crate::answering::{answer_part, emptied};
use crate::plan::{Plan, Standing};
use crate::proposal::{
    Does, Part, PartStanding, PartState, PartsSet, Proposal, ProposalPart, ProposedBolt,
    ProposedUnit,
};
use crate::proposing::{apply, not_waiting, unknown, Before, View};
use crate::shares::Reading;
use crate::signed::{hash_of, part_hash, proposal_hash};
use crate::tries::{closed, drop_empty, left_merged, ClosedBolt};
use crate::verdict::{Refusal, Rule};

/// The parts of `proposal` as its change `at` leaves it, in the reading `view`,
/// which finds a bolt that it does not hold in `before`: those of its newest parts
/// set at or before `at`, each with its units that the reading holds, and each unit
/// that no part names in the part of no owner. A part with no unit is no part.
pub(crate) fn parts_of(
    proposal: &Proposal,
    before: &Before<'_>,
    view: &View,
    at: u64,
) -> Vec<ProposalPart> {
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
pub(crate) fn bolt_of(view: &View, before: &Before<'_>, id: &str) -> Option<ProposedBolt> {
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

/// Where each part of `proposal`, which waits, stands in the reading `now` of it, with
/// its newest answer. A part is approved once each of its shares has a yes of its owner
/// that stands. Else it is sent back where its send back stands: the part is the one
/// that the answer read, by its hash. A parts set takes no signature and can replace the
/// set that the answer read, so the part is never read again from the sets.
fn standings(proposal: &Proposal, now: &Reading) -> Vec<PartStanding> {
    let yeses = now.yeses(proposal);
    let standing = now.standing(&yeses);
    let part_standing = |part: &ProposalPart| {
        let owner = &part.owner;
        let mut shares = now.shares_of(owner);
        let is_approved = shares.all(|share| standing.contains(&(share, owner)));
        let mut whole = now.whole_parts.iter();
        let whole = whole.find(|whole| whole.owner == *owner);
        let hash = whole.map(|whole| hash_of(&proposal.proposal, whole));
        let sent_back = proposal.answers.iter().find(|answer| {
            answer.owner == *owner
                && answer.answer == Answer::SentBack
                && Some(&answer.part_hash) == hash.as_ref()
        });
        let newest = proposal.answer_of(owner.as_deref());
        let (state, answer) = match sent_back {
            _ if is_approved => (PartState::Approved, newest),
            Some(sent_back) => (PartState::SentBack, Some(sent_back)),
            None => (PartState::Waiting, newest),
        };
        PartStanding {
            part: part.clone(),
            state,
            answer: answer.cloned(),
            stands: state != PartState::Waiting,
        }
    };
    now.parts.iter().map(part_standing).collect()
}

/// Where `part` of `proposal`, which ended, stands, with its newest answer: approved
/// where any of its work became work, and else dropped, also where the drop was of
/// another part that held the same units. In a standing that an older build wrote,
/// where nothing is settled, and of a proposal that no part's answer ended, its answer
/// says so where the part is the one that it read.
fn ended_standing(proposal: &Proposal, part: ProposalPart) -> PartStanding {
    let answer = proposal.answer_of(part.owner.as_deref()).cloned();
    let mut units = part.units.iter();
    let became_work = units.any(|unit| proposal.settled_as_work(&unit.id));
    let by_answer = || {
        let answer = answer.as_ref()?;
        let read_it = answer.part_hash == hash_of(&proposal.proposal, &part);
        read_it.then_some(match answer.answer {
            Answer::Approved => PartState::Approved,
            Answer::SentBack => PartState::SentBack,
            Answer::Dropped => PartState::Dropped,
        })
    };
    let state = if became_work {
        PartState::Approved
    } else if proposal.settled.is_empty() {
        by_answer().unwrap_or(PartState::Waiting)
    } else {
        PartState::Dropped
    };
    PartStanding {
        stands: state != PartState::Waiting && answer.is_some(),
        part,
        state,
        answer,
    }
}

/// A part's owner in words: the part of a member, or the part of no
/// owner.
pub(crate) fn part_words(owner: Option<&str>) -> String {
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
        if proposal.waits() {
            let now = Reading::of(proposal, &self.plan, changes);
            return Some(standings(proposal, &now));
        }
        let parts = whole_parts(proposal, &self.plan, changes).into_iter();
        Some(parts.map(|part| ended_standing(proposal, part)).collect())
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
    /// waits, or where the rules refuse the answer.
    ///
    /// The answer is `given`, as a member who read all of the store gives it, and is
    /// judged on a copy, so what a person reads before it is what it does. With none
    /// given, it is a yes to everything that waits.
    pub fn closes(&self, proposal: &str, given: Option<&Given<'_>>) -> Vec<ClosedBolt> {
        self.left_by(proposal, given, closed)
    }

    /// The open bolts that such an answer leaves with nothing to do and that
    /// stay open, since work that merged into them is on no main yet. `given`
    /// is as in [`Standing::closes`].
    pub fn stays_for_merged(&self, proposal: &str, given: Option<&Given<'_>>) -> Vec<ClosedBolt> {
        self.left_by(proposal, given, left_merged)
    }

    /// The bolts that `which` gives of the plan before and after an answer to
    /// the waiting proposal `proposal`.
    fn left_by(
        &self,
        proposal: &str,
        given: Option<&Given<'_>>,
        which: fn(&Standing, &Standing) -> Vec<ClosedBolt>,
    ) -> Vec<ClosedBolt> {
        let mut proposals = self.proposals.iter();
        let index = proposals.position(|each| each.proposal == proposal && each.waits());
        let Some(index) = index else {
            return Vec::new();
        };
        let held = &self.proposals[index];
        let last = held.last_change();
        let mut after = self.clone();
        let Some(given) = given else {
            apply(&mut after, index, &View::waiting(held, &self.plan, last));
            let emptied = emptied(held, &after.plan);
            drop_empty(&mut after, &emptied);
            return which(self, &after);
        };
        let units = match (given.answer, given.units) {
            (Answer::Approved, Some(units)) => units.to_vec(),
            (Answer::Approved, None) => self
                .part_yes_units(proposal, given.owner, last)
                .unwrap_or_default(),
            (Answer::SentBack | Answer::Dropped, _) => Vec::new(),
        };
        let act = AnswerPart {
            proposal: proposal.to_owned(),
            proposal_hash: proposal_hash(self, proposal).unwrap_or_default(),
            part_hash: part_hash(self, proposal, given.owner).unwrap_or_default(),
            owner: given.owner.map(str::to_owned),
            answer: given.answer,
            changes: last,
            units,
            read_up_to: Read { number: u64::MAX },
        };
        match answer_part(&mut after, &act) {
            Ok(()) => which(self, &after),
            Err(_) => Vec::new(),
        }
    }
}

/// An answer that a member is about to give to one part of a proposal.
#[derive(Clone, Copy, Debug)]
pub struct Given<'a> {
    pub answer: Answer,
    /// The owner of the part, or none for the part of no owner.
    pub owner: Option<&'a str>,
    /// The units that a yes for some bolts names, or none for one to the whole part.
    pub units: Option<&'a [AnsweredUnit]>,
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
/// that a drop of a part must have read, where the act sets a proposal's parts,
/// sends a part back or drops one, and as the one that a yes must have read, where
/// it sends a part back or drops one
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
        if matches!(act, Act::AnswerPart(_)) {
            proposal.last_no = number;
        }
    }
}

/// The proposal as `view` holds it without each unit of `dropped`, and
/// without each bolt that it makes that then holds no unit that it adds
/// or moves into it, and each place of a claim that no unit left names.
pub(crate) fn without(view: &View, dropped: &BTreeSet<&str>) -> View {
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

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::*;
    use crate::judge::judge;
    use crate::proposing::replays;
    use crate::signed::proposal_hash_at;

    fn id(n: usize) -> String {
        format!("{n:032x}")
    }

    /// A waiting proposal of `bolts` bolts with two units each, the second of each put
    /// in by a change.
    fn waiting(bolts: usize) -> Standing {
        let unit = |n: usize, bolt: usize| {
            json!({
                "id": id(n), "repository": "acme/site", "bolt": id(1000 + bolt),
                "name": format!("unit-{n}"), "kind": "chore", "words": "Do it.", "points": 1,
                "claims": [], "waits": [],
            })
        };
        let made = (0..bolts).map(|bolt| {
            let mut unit = unit(bolt, bolt);
            unit["does"] = json!("add");
            unit
        });
        let named = (0..bolts).map(|bolt| {
            json!({
                "bolt": id(1000 + bolt), "repository": "acme/site",
                "name": format!("bolt-{bolt}"), "goal": "It holds.", "new": true,
            })
        });
        let proposal = json!({
            "proposal": id(9000), "repositories": ["acme/site"], "place": null, "point": 0,
            "reasons": [], "bolts": named.collect::<Vec<Value>>(),
            "units": made.collect::<Vec<Value>>(), "no_work": [],
            "milestones": {"new": [], "places": []}, "at": "2026-12-12T10:00:00Z",
        });
        let mut standing = Standing::default();
        let act = Act::from_event("v1.ProposalMade", proposal).unwrap();
        judge(&mut standing, &act).unwrap();
        for bolt in 0..bolts {
            let change = json!({
                "proposal": id(9000), "proposal_hash": proposal_hash(&standing, &id(9000)),
                "number": bolt + 1, "change": {"act": "add", "unit": unit(500 + bolt, bolt)},
            });
            let act = Act::from_event("v1.ProposalChanged", change).unwrap();
            judge(&mut standing, &act).unwrap();
        }
        standing
    }

    /// How often a yes that reads the change `changes` and is for the first `named` bolts
    /// of `bolts` replays the proposal's changes.
    fn replays_of(bolts: usize, named: usize, changes: u64) -> usize {
        let mut standing = waiting(bolts);
        let units = standing.part_yes_units(&id(9000), None, changes).unwrap();
        let is_named = |unit: &AnsweredUnit| {
            let mut named = (0..named).flat_map(|bolt| [id(bolt), id(500 + bolt)]);
            named.any(|named| named == unit.unit)
        };
        let proposal = standing.proposal(&id(9000)).unwrap();
        let parts = whole_parts(proposal, &standing.plan, changes);
        let yes = AnswerPart {
            proposal: id(9000),
            proposal_hash: proposal_hash_at(&standing.plan, proposal, changes),
            part_hash: hash_of(&id(9000), &parts[0]),
            owner: None,
            answer: Answer::Approved,
            changes,
            units: units.into_iter().filter(is_named).collect(),
            read_up_to: Read { number: u64::MAX },
        };
        replays::of(|| answer_part(&mut standing, &yes).unwrap())
    }

    /// A yes reads the proposal's changes again as often for forty bolts as for four,
    /// whether it is for one bolt or for each, and whether it read the last change.
    #[test]
    fn a_yes_replays_as_often_for_forty_bolts() {
        let of_four = replays_of(4, 1, 4);
        assert!(of_four > 0);
        assert_eq!(replays_of(40, 1, 40), of_four);
        assert_eq!(replays_of(40, 39, 40), of_four);
        assert_eq!(replays_of(40, 1, 39), replays_of(4, 1, 3));
    }
}

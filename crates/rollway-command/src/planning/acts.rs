//! The acts that a planning run writes, composed by code from the checked
//! answers, the walk's next elaborations, the brief and the plan, and
//! judged in turn by Rollway's rules before any is written: a refusal is a
//! clash (a-planning-runs-code-writes-each-act-and-a-clash-reaches-the-larger-model).
//!
//! The run proposes once for the due repositories that no proposal waits
//! on (a-proposal-covers-one-or-more-repositories-and-each-bolt-belongs-to-one),
//! joins the new work of a repository that a proposal waits on to that
//! proposal (a-repository-is-in-at-most-one-waiting-proposal), and proposes
//! each due intent's next elaboration. Each new bolt takes its owner from
//! the brief, by code, in a `v5.BoltOwnerSet` after the act that proposes it
//! (a-planning-run-gives-each-new-bolt-its-owner-as-it-proposes-it;
//! work-takes-the-owner-of-the-intent-it-comes-from). Each unit of a
//! proposal takes its parts from the brief, by code, in a
//! `v5.ProposalPartsSet` after the acts that make the proposal or join work
//! to it (a-unit-is-in-the-part-of-each-owner-of-its-intents).

use std::collections::{BTreeMap, BTreeSet};

use livestore_schema::Event as _;
use rollway_brief::{Brief, ClaimIntent};
use rollway_rules::signed::{made as act_made, Maker};
use rollway_rules::{
    judge, with_missing, Act, Does, Part, Proposal, ProposedUnit, Standing, UnitState,
};
use serde_json::{json, Value};

use super::answers::{Checked, Clash, Kind, NewBolt, NewUnit, Placement, Wait, Work};
use super::walk::{self, Questions};
use crate::events::{v1, v5, Event};

/// What the acts are composed against: the standing that the run read,
/// how far the store's log went, the moment in RFC 3339, and the
/// source of ids.
pub struct Against<'a> {
    pub standing: &'a Standing,
    /// The drive and how far its store was read, which each change names,
    /// and whose number is the new proposal's point.
    pub maker: &'a Maker,
    pub at: &'a str,
    pub ids: &'a mut dyn FnMut() -> Result<String, String>,
}

/// An act composed, with the questions whose answers it rests on and the
/// write that it is in: the acts that make a proposal, or that join work
/// to one, with their bolts' owners and the proposal's parts set, are one
/// write, and each next elaboration a write of its own.
#[derive(Clone, Debug)]
pub struct Composed {
    pub event: Event,
    pub questions: Vec<u32>,
    pub write: usize,
}

/// Why no acts were composed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failed {
    /// The schema or the rules refused acts that the answers give, each a
    /// clash.
    Clashes(Vec<Clash>),
    /// The run could not compose them, in words.
    Words(String),
}

/// A new bolt's owner: the member or none, where it came from, and the
/// intent whose owner, a member or none, it took.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owner {
    pub member: Option<String>,
    pub from: &'static str,
    pub intent: Option<String>,
}

/// The owner of the new bolt named `bolt` of `work`: the member whom the
/// brief names for the repository's new bolts, from `drive`; else the one
/// owner of the intents that the claims of the bolt's units serve, read in
/// the order of the units, of each unit's claims and of each claim's
/// intents in the brief, from `intent`, naming the first intent that has
/// that owner, or the first of all where none of them has one; else none,
/// from `intent`
/// (a-planning-run-gives-each-new-bolt-its-owner-as-it-proposes-it;
/// an-item-has-one-owner-or-none).
pub fn owner(brief: &Brief, work: &Work, bolt: &str) -> Owner {
    let Some(given) = brief
        .repositories
        .iter()
        .find(|given| given.repository == work.repository)
    else {
        return Owner {
            member: None,
            from: "intent",
            intent: None,
        };
    };
    if let Some(member) = &given.owner {
        return Owner {
            member: Some(member.clone()),
            from: "drive",
            intent: None,
        };
    }
    let intents: Vec<&ClaimIntent> = work
        .units
        .iter()
        .filter(|unit| matches!(&unit.placement, Placement::New(name) if name == bolt))
        .flat_map(|unit| unit.claims.iter())
        .filter_map(|claim| given.claims.iter().find(|given| given.claim == *claim))
        .flat_map(|claim| claim.intents.iter())
        .collect();
    let mut owned = intents.iter().filter(|intent| intent.owner.is_some());
    let taken = match owned.next() {
        Some(first) if owned.all(|other| other.owner == first.owner) => Some(first),
        Some(_) => None,
        None => intents.first(),
    };
    Owner {
        member: taken.and_then(|intent| intent.owner.clone()),
        from: "intent",
        intent: taken.map(|intent| intent.intent.clone()),
    }
}

/// The `v5.BoltOwnerSet` that gives the new bolt `bolt` of `work`, by its id
/// `id`, its owner at `at`, on the branch of the bolt's place in flume,
/// `bolt/<name>`, with the bolt's questions.
fn owned(
    brief: &Brief,
    work: &Work,
    bolt: &NewBolt,
    id: Option<&String>,
    at: &str,
) -> Made<'static> {
    let owner = owner(brief, work, &bolt.name);
    Made::Event(
        v5::BoltOwnerSet::NAME,
        json!({
            "bolt": id,
            "repository": work.repository,
            "branch": format!("bolt/{}", bolt.name),
            "owner": owner.member,
            "from": owner.from,
            "intent": owner.intent,
            "at": at,
        }),
        bolt.questions.clone(),
    )
}

/// The intents that `brief` gives for the claims that `unit` names, in its
/// repository, in the order of the unit's claims and of the brief.
fn intents_of<'a>(brief: &'a Brief, unit: &ProposedUnit) -> Vec<&'a ClaimIntent> {
    let Some(given) = brief
        .repositories
        .iter()
        .find(|given| given.repository == unit.repository)
    else {
        return Vec::new();
    };
    unit.claims
        .iter()
        .filter_map(|claim| given.claims.iter().find(|given| given.claim == *claim))
        .flat_map(|claim| claim.intents.iter())
        .collect()
}

/// What one owner's part gathers as `parts` walks the units: its intents
/// in the order it meets them, and the ids of its bolts and of its units.
type Gathered = (Vec<String>, BTreeSet<String>, BTreeSet<String>);

/// The parts of the proposal `proposal` of `standing`, as its last change
/// leaves it: each unit that its newest parts set names keeps the parts
/// that the set gives it, and each other unit is in the part of each owner
/// of its intents in `brief`, or in the part of no owner where none of its
/// intents has one. A part's intents are each intent of its units that has
/// the part's owner or no owner, each once, and its bolts each bolt that
/// one of its units is in. The parts are in the order of their owners'
/// ids, the part of no owner last, and each part's bolts and units in the
/// order of their ids (a-unit-is-in-the-part-of-each-owner-of-its-intents).
///
/// `again` gives, by the id of each unit that the run dropped and added
/// again, the id that it had, whose parts it keeps.
pub fn parts(
    brief: &Brief,
    standing: &Standing,
    proposal: &str,
    again: &BTreeMap<String, String>,
) -> Vec<Part> {
    let (Some(held), Some(proposed)) = (
        standing.proposal(proposal),
        standing
            .proposal(proposal)
            .and_then(|held| standing.proposed(proposal, held.last_change())),
    ) else {
        return Vec::new();
    };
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
    for unit in &proposed.units {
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
        let intents = intents_of(brief, unit);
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

/// The `v5.ProposalPartsSet` of the proposal `proposal` of `trial` as its
/// last change leaves it, at `at`, or none where the trial holds no such
/// proposal or it touches no unit.
fn parts_set(
    brief: &Brief,
    trial: &Standing,
    proposal: &str,
    at: &str,
    again: &BTreeMap<String, String>,
) -> Option<Value> {
    let held = trial.proposal(proposal)?;
    let parts = parts(brief, trial, proposal, again);
    (!parts.is_empty()).then(|| {
        json!({
            "proposal": proposal,
            "change": held.last_change(),
            "parts": parts,
            "at": at,
        })
    })
}

/// An act to compose: an event whose arguments are given, or the parts
/// set of a proposal, whose arguments follow from the trial standing that
/// the acts before it leave.
enum Made<'a> {
    Event(&'a str, Value, Vec<u32>),
    /// A change of a proposal, by its own fields: it names the proposal by
    /// its hash as the acts before it leave the trial standing.
    Change(Value, Vec<u32>),
    /// With each unit added again, by its id, and the id that it had.
    Parts(String, Vec<u32>, BTreeMap<String, String>),
}

/// The acts to compose, each with the number of its write.
#[derive(Default)]
struct Making<'a> {
    made: Vec<(usize, Made<'a>)>,
    write: usize,
}

impl<'a> Making<'a> {
    /// Takes `made` into the write that is open.
    fn push(&mut self, made: Made<'a>) {
        self.made.push((self.write, made));
    }

    /// Ends the write that is open, so that the next act begins another.
    fn end(&mut self) {
        self.write += 1;
    }
}

/// The waiting proposal that covers `repository`.
fn waiting<'a>(standing: &'a Standing, repository: &str) -> Option<&'a Proposal> {
    standing
        .proposals
        .iter()
        .find(|proposal| proposal.waits() && proposal.covers(repository))
}

/// The ids that a repository's new bolts and units take, by name.
#[derive(Default)]
struct Ids {
    bolts: BTreeMap<String, String>,
    units: BTreeMap<String, String>,
}

impl Ids {
    /// The bolt's id that `placement` gives, or none for no bolt.
    fn bolt(&self, placement: &Placement) -> Value {
        match placement {
            Placement::NoBolt => Value::Null,
            Placement::New(name) => json!(self.bolts.get(name)),
            Placement::Open(id) => json!(id),
        }
    }

    /// The units' ids that `waits` give.
    fn waits(&self, waits: &[Wait]) -> Vec<String> {
        waits
            .iter()
            .map(|wait| match wait {
                Wait::New(name) => self.units.get(name).cloned().unwrap_or_default(),
                Wait::Plan(id) => id.clone(),
            })
            .collect()
    }

    /// `unit`, new, as version 1's `unit` gives it.
    fn unit(&self, repository: &str, unit: &NewUnit) -> Value {
        json!({
            "id": self.units.get(&unit.name),
            "repository": repository,
            "bolt": self.bolt(&unit.placement),
            "name": unit.name,
            "kind": unit.kind,
            "words": unit.words,
            "points": unit.points,
            "claims": unit.claims,
            "waits": self.waits(&unit.waits),
        })
    }
}

/// The ids of `work`'s new bolts, then of its new units, from `ids`.
fn given(work: &Work, ids: &mut dyn FnMut() -> Result<String, String>) -> Result<Ids, Failed> {
    let mut given = Ids::default();
    for bolt in &work.bolts {
        given
            .bolts
            .insert(bolt.name.clone(), ids().map_err(Failed::Words)?);
    }
    for unit in &work.units {
        given
            .units
            .insert(unit.name.clone(), ids().map_err(Failed::Words)?);
    }
    Ok(given)
}

/// Each question that `work`'s answers give.
fn questions_of(work: &Work) -> Vec<u32> {
    let mut questions: Vec<u32> = work
        .bolts
        .iter()
        .flat_map(|bolt| bolt.questions.iter().copied())
        .chain(
            work.units
                .iter()
                .flat_map(|unit| unit.questions.iter().copied()),
        )
        .chain(work.amended.iter().map(|(touched, _)| touched.question))
        .chain(work.split.iter().map(|touched| touched.question))
        .chain(work.cancelled.iter().map(|(touched, _)| touched.question))
        .collect();
    questions.sort_unstable();
    questions.dedup();
    questions
}

/// Composes the acts that `checked` and the walk `walked` of `brief` give
/// against `against`, and judges each in turn against a copy of its
/// standing: the acts, or every refusal as a clash. Each new bolt's
/// `v5.BoltOwnerSet` comes after the act that proposes the bolt: the
/// proposal's after it in the order of its bolts, and a joined bolt's after
/// its `new-bolt` change.
pub fn composed(
    brief: &Brief,
    walked: &Questions,
    checked: &Checked,
    against: Against<'_>,
) -> Result<Vec<Composed>, Failed> {
    let Against {
        standing,
        maker,
        at,
        ids,
    } = against;
    let place = brief.place.as_deref();
    let mut made = Making::default();

    // One proposal for the due repositories that no proposal waits on and
    // that the answers give work.
    let free: Vec<&Work> = checked
        .work
        .iter()
        .filter(|work| !work.is_empty() && waiting(standing, &work.repository).is_none())
        .collect();
    if !free.is_empty() {
        let mut given_ids = Vec::new();
        for work in &free {
            given_ids.push(given(work, ids)?);
        }
        let mut bolts = Vec::new();
        let mut named_open: Vec<&str> = Vec::new();
        let mut units = Vec::new();
        for (work, given_ids) in free.iter().zip(&given_ids) {
            let repository = work.repository.as_str();
            for bolt in &work.bolts {
                bolts.push(json!({
                    "bolt": given_ids.bolts.get(&bolt.name),
                    "repository": repository,
                    "name": bolt.name,
                    "goal": bolt.goal,
                    "new": true,
                }));
            }
            for unit in &work.units {
                if let Placement::Open(id) = &unit.placement {
                    if let Some(open) = standing.plan.bolt(id) {
                        if !named_open.contains(&id.as_str()) {
                            named_open.push(id);
                            bolts.push(json!({
                                "bolt": open.bolt,
                                "repository": open.repository,
                                "name": open.name,
                                "goal": open.goal,
                                "new": false,
                            }));
                        }
                    }
                }
            }
            for named in &work.named {
                let Some(unit) = standing.plan.unit(&named.unit) else {
                    continue;
                };
                let claims = [unit.claims.as_slice(), named.claims.as_slice()].concat();
                units.push(json!({
                    "does": "change",
                    "id": unit.id,
                    "repository": unit.repository,
                    "bolt": unit.bolt,
                    "name": unit.name,
                    "kind": unit.kind,
                    "words": with_missing(&named.missing, &unit.words),
                    "points": unit.points,
                    "claims": claims,
                    "waits": unit.waits,
                }));
            }
            for unit in &work.units {
                let mut added = given_ids.unit(repository, unit);
                added["does"] = json!("add");
                units.push(added);
            }
            let touched = work
                .amended
                .iter()
                .map(|(touched, words)| (touched, "change", Some(words)))
                .chain(work.split.iter().map(|touched| (touched, "drop", None)))
                .chain(
                    work.cancelled
                        .iter()
                        .map(|(touched, _)| (touched, "drop", None)),
                );
            for (touched, does, words) in touched {
                let Some(unit) = standing.plan.unit(&touched.unit) else {
                    continue;
                };
                let changed = does == "change";
                units.push(json!({
                    "does": does,
                    "id": unit.id,
                    "repository": unit.repository,
                    "bolt": unit.bolt,
                    "name": unit.name,
                    "kind": unit.kind,
                    "words": words.cloned().unwrap_or_else(|| unit.words.clone()),
                    "points": unit.points,
                    "claims": if changed { &touched.claims } else { &unit.claims },
                    "waits": unit.waits,
                }));
            }
        }
        // An event's reason is one of a few words, and only a signal's link
        // is free text.
        let lacks = free.iter().flat_map(|work| &work.lacks);
        let lacks = lacks.map(|lacks| json!({"why": "signal", "link": lacks}));
        let reasons: Vec<Value> = free
            .iter()
            .flat_map(|work| {
                brief
                    .repositories
                    .iter()
                    .filter(|given| given.repository == work.repository)
                    .flat_map(|given| given.reasons.iter())
            })
            .map(|reason| json!({"why": reason.why, "link": reason.link}))
            .chain(lacks)
            .collect();
        let repositories: Vec<&str> = free.iter().map(|work| work.repository.as_str()).collect();
        let proposal = ids().map_err(Failed::Words)?;
        let questions: Vec<u32> = free.iter().flat_map(|work| questions_of(work)).collect();
        made.push(Made::Event(
            v1::ProposalMade::NAME,
            json!({
                "proposal": proposal,
                "repositories": repositories,
                "place": place,
                "point": maker.read_up_to.number,
                "reasons": reasons,
                "bolts": bolts,
                "units": units,
                "at": at,
            }),
            questions.clone(),
        ));
        for (work, given_ids) in free.iter().zip(&given_ids) {
            for bolt in &work.bolts {
                made.push(owned(
                    brief,
                    work,
                    bolt,
                    given_ids.bolts.get(&bolt.name),
                    at,
                ));
            }
        }
        made.push(Made::Parts(proposal, questions, BTreeMap::new()));
        made.end();
    }

    // The new work of each due repository that a proposal waits on, joined
    // to it: the drop of each unit of a sent-back part whose claim the run
    // answers again, then each new bolt with its owner, then each unit,
    // numbered from one past its last change, and then the proposal's parts
    // set. A walk asks nothing of a queued unit of such a repository, so its
    // answers hold no keep, amend, split or cancel.
    let mut joined: Vec<(&Proposal, Vec<&Work>)> = Vec::new();
    for work in &checked.work {
        let Some(proposal) = waiting(standing, &work.repository) else {
            continue;
        };
        if work.is_empty() && placed_again(standing, proposal, &[work]).is_empty() {
            continue;
        }
        match joined
            .iter_mut()
            .find(|(each, _)| each.proposal == proposal.proposal)
        {
            Some((_, works)) => works.push(work),
            None => joined.push((proposal, vec![work])),
        }
    }
    for (proposal, works) in joined {
        let mut number = proposal.last_change() + 1;
        let mut questions = Vec::new();
        let mut again = BTreeMap::new();
        for (unit, asked) in placed_again(standing, proposal, &works) {
            made.push(Made::Change(
                json!({
                    "proposal": proposal.proposal,
                    "number": number,
                    "change": {"act": "drop", "unit": unit},
                    "place": place,
                    "at": at,
                }),
                asked,
            ));
            number += 1;
        }
        for work in works {
            joined_work(
                &mut made,
                brief,
                (standing, proposal),
                work,
                &mut number,
                ids,
                (place, at),
                &mut again,
            )?;
            questions.extend(questions_of(work));
        }
        made.push(Made::Parts(proposal.proposal.clone(), questions, again));
        made.end();
    }

    // Each due intent's next elaboration.
    for due in &walked.elaborations {
        made.push(Made::Event(
            v1::ElaborationProposed::NAME,
            json!({
                "elaboration": ids().map_err(Failed::Words)?,
                "intent": due.intent,
                "kind": due.kind,
                "place": place,
                "at": at,
            }),
            Vec::new(),
        ));
        made.end();
    }

    let mut clashes = Vec::new();
    let mut composed = Vec::new();
    let mut trial = standing.clone();
    for (write, made) in made.made {
        let (name, args, questions) = match made {
            Made::Event(name, args, questions) => (name, args, questions),
            Made::Change(own, questions) => {
                let args =
                    act_made(&trial, "ProposalChanged", own, maker).map_err(Failed::Words)?;
                (v5::ProposalChanged::NAME, args, questions)
            }
            Made::Parts(proposal, questions, again) => {
                match parts_set(brief, &trial, &proposal, at, &again) {
                    Some(args) => (v5::ProposalPartsSet::NAME, args, questions),
                    None => continue,
                }
            }
        };
        let refused = |rule: Option<String>, words: String| Clash {
            clash: Kind::Refused,
            questions: questions.clone(),
            act: Some(name.to_owned()),
            rule,
            words,
        };
        let event = match Event::write(name, args) {
            Ok(event) => event,
            Err(why) => {
                clashes.push(refused(None, format!("the schema refuses {name}: {why}")));
                continue;
            }
        };
        match Act::from_event(event.name(), event.args()) {
            Err(unreadable) => {
                clashes.push(refused(None, format!("{name} is no act: {unreadable:?}")));
            }
            Ok(act) => match judge(&mut trial, &act) {
                Err(refusal) => clashes.push(refused(Some(rule_word(&refusal)), refusal.words)),
                Ok(()) => composed.push(Composed {
                    event,
                    questions,
                    write,
                }),
            },
        }
    }
    if clashes.is_empty() {
        Ok(composed)
    } else {
        Err(Failed::Clashes(clashes))
    }
}

/// Each unit that `proposal` adds in a part whose send back stands and
/// that names a claim that `works` answer again, by a unit that places it, a
/// unit that is said to make it hold or a reason why it needs no work: by
/// its id, with the questions of the units that place its claims, each unit
/// that waits on another of them before it, so that each drop is taken
/// (a-planning-run-places-a-sent-back-parts-new-units-again).
fn placed_again(
    standing: &Standing,
    proposal: &Proposal,
    works: &[&Work],
) -> Vec<(String, Vec<u32>)> {
    let mut answered: Vec<(&String, &[u32])> = Vec::new();
    for work in works {
        for unit in &work.units {
            let claims = unit.claims.iter();
            answered.extend(claims.map(|claim| (claim, unit.questions.as_slice())));
        }
        let named = work.named.iter().flat_map(|named| &named.claims);
        answered.extend(named.chain(&work.none).map(|claim| (claim, &[][..])));
    }
    let mut dropped: Vec<(ProposedUnit, Vec<u32>)> = Vec::new();
    for part in walk::sent_back(standing, &proposal.proposal, &[]) {
        for unit in part.units {
            if dropped.iter().any(|(held, _)| held.id == unit.id) {
                continue;
            }
            let mut again = answered
                .iter()
                .filter(|(claim, _)| unit.claims.contains(claim))
                .peekable();
            if again.peek().is_none() {
                continue;
            }
            let mut asked: Vec<u32> = again
                .flat_map(|(_, questions)| questions.iter().copied())
                .collect();
            asked.sort_unstable();
            asked.dedup();
            dropped.push((unit, asked));
        }
    }
    dropped.sort_by(|a, b| a.0.id.cmp(&b.0.id));
    let mut ordered = Vec::new();
    while !dropped.is_empty() {
        let free = dropped
            .iter()
            .position(|(unit, _)| {
                !dropped
                    .iter()
                    .any(|(other, _)| other.waits.contains(&unit.id))
            })
            .unwrap_or(0);
        let (unit, asked) = dropped.remove(free);
        ordered.push((unit.id, asked));
    }
    ordered
}

/// The changes that join `work`, work of a repository that the proposal
/// waits on, to it, numbered from `number` on: each new bolt with its
/// owner from `brief`, then each unit, each that another waits for before
/// it. `here` is the run's place and the moment.
///
/// No change names a rule on a unit of a proposal or gives it other words,
/// so a unit that the session names is dropped and added again under a new id, which
/// `again` takes with the old one. Each change is judged as it is taken, so
/// a wait on such a unit is taken off first and put back last.
#[allow(clippy::too_many_arguments)]
fn joined_work<'a>(
    made: &mut Making<'a>,
    brief: &Brief,
    (standing, proposal): (&Standing, &Proposal),
    work: &'a Work,
    number: &mut u64,
    ids: &mut dyn FnMut() -> Result<String, String>,
    here: (Option<&str>, &str),
    again: &mut BTreeMap<String, String>,
) -> Result<(), Failed> {
    let (place, at) = here;
    let given_ids = given(work, ids)?;
    let repository = work.repository.as_str();
    let mut join = |made: &mut Making<'a>, change: Value, questions: Vec<u32>| {
        made.push(Made::Change(
            json!({
                "proposal": proposal.proposal,
                "number": *number,
                "change": change,
                "place": place,
                "at": at,
            }),
            questions,
        ));
        *number += 1;
    };
    for bolt in &work.bolts {
        let id = given_ids.bolts.get(&bolt.name);
        let change = json!({
            "act": "new-bolt",
            "bolt": id,
            "repository": repository,
            "name": bolt.name,
            "goal": bolt.goal,
        });
        join(made, change, bolt.questions.clone());
        made.push(owned(brief, work, bolt, id, at));
    }

    let held = units(standing, proposal, repository);
    // The units that come again, by the id that each had.
    let mut new_ids: BTreeMap<String, String> = BTreeMap::new();
    for named in &work.named {
        new_ids.insert(named.unit.clone(), ids().map_err(Failed::Words)?);
    }
    let now = |id: &String| new_ids.get(id).unwrap_or(id).clone();
    let waits = |waits: &[String]| waits.iter().map(now).collect::<Vec<_>>();
    let (coming, staying): (Vec<_>, Vec<_>) =
        held.iter().partition(|unit| new_ids.contains_key(&unit.id));
    let waiting = staying
        .iter()
        .filter(|unit| waits(&unit.waits) != unit.waits);
    let waiting: Vec<&ProposedUnit> = waiting.copied().collect();
    for unit in &waiting {
        let kept = unit.waits.iter().filter(|id| !new_ids.contains_key(*id));
        let kept: Vec<&String> = kept.collect();
        let change = json!({"act": "waits", "unit": unit.id, "waits": kept});
        join(made, change, Vec::new());
    }
    // One that waits goes before the one that it waits for.
    let mut going = ordered(coming.clone(), |unit, other| unit.waits.contains(&other.id));
    going.reverse();
    for unit in going {
        join(made, json!({"act": "drop", "unit": unit.id}), Vec::new());
    }
    let mut added: Vec<(Value, Vec<u32>)> = Vec::new();
    for unit in &work.units {
        let mut value = given_ids.unit(repository, unit);
        value["waits"] = json!(waits(&given_ids.waits(&unit.waits)));
        added.push((value, unit.questions.clone()));
    }
    for unit in coming {
        let named = || work.named.iter().filter(|named| named.unit == unit.id);
        let lacks: Vec<String> = named().flat_map(|named| named.missing.clone()).collect();
        let named: Vec<&String> = named().flat_map(|named| &named.claims).collect();
        let id = now(&unit.id);
        again.insert(id.clone(), unit.id.clone());
        added.push((
            json!({
                "id": id,
                "repository": repository,
                "bolt": unit.bolt,
                "name": unit.name,
                "kind": unit.kind,
                "words": with_missing(&lacks, &unit.words),
                "points": unit.points,
                "claims": unit.claims.iter().chain(named).collect::<Vec<_>>(),
                "waits": waits(&unit.waits),
            }),
            Vec::new(),
        ));
    }
    let waits_for = |(unit, _): &(Value, Vec<u32>), (other, _): &(Value, Vec<u32>)| {
        let mut waits = unit["waits"].as_array().into_iter().flatten();
        waits.any(|wait| *wait == other["id"])
    };
    for (unit, questions) in ordered(added, waits_for) {
        join(made, json!({"act": "add", "unit": unit}), questions);
    }
    for unit in waiting {
        let change = json!({"act": "waits", "unit": unit.id, "waits": waits(&unit.waits)});
        join(made, change, Vec::new());
    }
    Ok(())
}

/// The units of `repository` that `proposal` or a change of it can touch,
/// as its last change leaves them: each that it touches and does not drop,
/// but those of a part that was sent back, and each queued unit of the plan.
fn units(standing: &Standing, proposal: &Proposal, repository: &str) -> Vec<ProposedUnit> {
    let proposed = standing.proposed(&proposal.proposal, proposal.last_change());
    let touched = proposed.map_or_else(Vec::new, |proposed| proposed.units);
    let back: BTreeSet<String> = walk::sent_back(standing, &proposal.proposal, &[])
        .into_iter()
        .flat_map(|part| part.units.into_iter().map(|unit| unit.id))
        .collect();
    let in_plan = standing.plan.units.iter().filter(|unit| {
        let is_touched = touched.iter().any(|held| held.id == unit.id);
        unit.state == UnitState::Queued && !is_touched
    });
    let in_plan = in_plan.map(|unit| ProposedUnit {
        does: Does::Change,
        id: unit.id.clone(),
        repository: unit.repository.clone(),
        bolt: unit.bolt.clone(),
        name: unit.name.clone(),
        kind: unit.kind.clone(),
        words: unit.words.clone(),
        points: unit.points,
        claims: unit.claims.clone(),
        waits: unit.waits.clone(),
    });
    let held = touched
        .iter()
        .filter(|unit| unit.does != Does::Drop && !back.contains(&unit.id));
    held.cloned()
        .chain(in_plan)
        .filter(|unit| unit.repository == repository)
        .collect()
}

/// `items` in their order, but each after every one that it `waits_for`.
/// Where some wait in a circle, they stay in their order, for the rules to
/// refuse.
fn ordered<T>(mut items: Vec<T>, waits_for: impl Fn(&T, &T) -> bool) -> Vec<T> {
    let mut ordered = Vec::new();
    while !items.is_empty() {
        let is_free = |at: usize| {
            let mut others = items.iter().enumerate();
            others.all(|(other, item)| other == at || !waits_for(&items[at], item))
        };
        let at = (0..items.len()).find(|at| is_free(*at)).unwrap_or(0);
        ordered.push(items.remove(at));
    }
    ordered
}

/// The rule of `refusal`, as one kebab-case word.
pub fn rule_word(refusal: &rollway_rules::Refusal) -> String {
    match serde_json::to_value(refusal.rule) {
        Ok(Value::String(rule)) => rule,
        other => format!("{other:?}"),
    }
}

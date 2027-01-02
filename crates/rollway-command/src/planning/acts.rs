//! The acts that a planning run writes, composed by code from the checked
//! answers, the walk's next elaborations, the brief and the plan, and
//! judged in turn by Rollway's rules before any is written: a refusal is a
//! clash (a-planning-runs-code-writes-each-act-and-a-clash-reaches-the-larger-model).
//!
//! The run proposes once for the due repositories that no proposal waits
//! on (a-proposal-covers-one-or-more-repositories-and-each-bolt-belongs-to-one),
//! joins the new work of a repository that a proposal waits on to that
//! proposal (a-repository-is-in-at-most-one-waiting-proposal), and proposes
//! each due intent's next elaboration, but one whose name another that waits
//! or is open has, which it leaves out and says
//! (rollway-takes-each-elaboration-of-an-intent-with-its-own-answer). Each new bolt takes its owner from
//! the brief, by code, in a `v1.BoltOwnerSet` after the act that proposes it
//! (a-planning-run-gives-each-new-bolt-its-owner-as-it-proposes-it;
//! work-takes-the-owner-of-the-intent-it-comes-from). Each unit of a
//! proposal takes its parts from the brief, by code, in a
//! `v1.ProposalPartsSet` after the acts that make the proposal or join work
//! to it (a-unit-is-in-the-part-of-each-owner-of-its-intents).

use std::collections::BTreeMap;

use livestore_schema::Event as _;
use rollway_brief::{Brief, ClaimIntent};
use rollway_rules::signed::{made as act_made, Maker};
use rollway_rules::{
    judge, parts_to_set, with_missing, Act, Does, ElaborationState, OwnedIntent, Part, Proposal,
    ProposedUnit, Refusal, Rule, Standing, UnitState,
};
use serde_json::{json, Value};

use super::answers::{
    Checked, Clash, Kind, Moved, NewBolt, NewUnit, Placement, ToAmend, Wait, Work,
};
use super::reasons::{Amended, Replaces};
use super::started::Started;
use super::walk::{self, Questions};
use crate::events::{v1, Event};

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

/// What a run writes: its acts, and one line for each elaboration that has
/// the name of a due one and waits or is open, so that no other is proposed.
#[derive(Clone, Debug, Default)]
pub struct Acts {
    pub composed: Vec<Composed>,
    pub already_there: Vec<String>,
}

/// Whether `refusal` refuses the event named `event` only since an
/// elaboration that waits or is open has its name: then it is left out, and
/// the run goes on.
pub fn is_already_there(event: &str, refusal: &Refusal) -> bool {
    event == v1::ElaborationProposed::NAME && refusal.rule == Rule::ElaborationNameTaken
}

/// The elaboration of `standing` for which the rules refused the one that
/// `args` proposes, by `refusal`, in one line; or the refusal's own words,
/// where `standing` holds it no more.
pub fn already_there(standing: &Standing, args: &Value, refusal: &Refusal) -> String {
    let intents = args["intents"].as_array().into_iter().flatten();
    let intents: Vec<&str> = intents.filter_map(Value::as_str).collect();
    let held = standing.elaborations.iter().find_map(|held| {
        let is = match held.state {
            ElaborationState::Waiting => "waits",
            ElaborationState::Approved => "is open",
            _ => return None,
        };
        let has_the_name = args["subject"] == held.subject.as_str();
        let covers = intents.iter().any(|intent| held.covers(intent));
        (has_the_name && covers).then_some((held, is))
    });
    match held {
        Some((held, is)) => format!(
            "no second elaboration is proposed by the name {:?}: {} of {} {is} already",
            held.subject,
            held.elaboration,
            held.intents.join(" and "),
        ),
        None => format!("no elaboration is proposed: {}", refusal.words),
    }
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
/// owner of the intents that the claims of the bolt's units serve, the new
/// ones and then those that move to it, read in the order of the units, of
/// each unit's claims and of each claim's intents in the brief, from `intent`, naming the first intent that has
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
    let is_here = |placement: &Placement| matches!(placement, Placement::New(name) if name == bolt);
    let moved = work.moved.iter().filter(|one| is_here(&one.to));
    let moved = moved.flat_map(|one| {
        let amended = work.amended.iter();
        amended.filter(move |(touched, _)| touched.unit == one.unit)
    });
    let intents: Vec<&ClaimIntent> = work
        .units
        .iter()
        .filter(|unit| is_here(&unit.placement))
        .flat_map(|unit| unit.claims.iter())
        .chain(moved.flat_map(|(touched, _)| touched.claims.iter()))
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

/// The `v1.BoltOwnerSet` that gives the new bolt `bolt` of `work`, by its id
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
        v1::BoltOwnerSet::NAME,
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

/// The parts of the proposal `proposal` of `standing`, as its last change
/// leaves it, by [`parts_to_set`]: a unit that its newest parts set does not
/// name is in the part of each owner of its intents in `brief`
/// (a-unit-is-in-the-part-of-each-owner-of-its-intents).
///
/// `again` gives, by the id of each unit that the run dropped and added
/// again, the id that it had, whose parts it keeps.
pub fn parts(
    brief: &Brief,
    standing: &Standing,
    proposal: &str,
    again: &BTreeMap<String, String>,
) -> Vec<Part> {
    parts_to_set(standing, proposal, again, |unit| {
        let intents = intents_of(brief, unit).into_iter();
        let owned = intents.map(|intent| OwnedIntent {
            intent: intent.intent.clone(),
            owner: intent.owner.clone(),
        });
        owned.collect()
    })
}

/// The `v1.ProposalPartsSet` of the proposal `proposal` of `trial` as its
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

    /// `waits` as the plan holds them, each for a unit's merge.
    fn waits(&self, waits: &[Wait]) -> Vec<rollway_rules::Wait> {
        waits
            .iter()
            .map(|wait| match wait {
                Wait::New(name) => self.units.get(name).cloned().unwrap_or_default(),
                Wait::Plan(id) => id.clone(),
            })
            .map(rollway_rules::Wait::merged)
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
/// `v1.BoltOwnerSet` comes after the act that proposes the bolt: the
/// proposal's after it in the order of its bolts, and a joined bolt's after
/// its `new-bolt` change. A next elaboration whose name is taken is no clash:
/// it is left out, and the acts say which one has the name.
pub fn composed(
    brief: &Brief,
    walked: &Questions,
    checked: &Checked,
    against: Against<'_>,
) -> Result<Acts, Failed> {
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
        let apart = free.iter().flat_map(|work| {
            let ended = work.cancelled.iter().map(|(touched, _)| touched);
            let ended: Vec<&String> = ended.chain(&work.split).map(|one| &one.unit).collect();
            let units = standing.plan.units.iter().filter(|unit| {
                unit.state == UnitState::Queued
                    && unit.repository == work.repository
                    && !ended.contains(&&unit.id)
            });
            let units: Vec<ProposedUnit> = units.map(walk::of_plan).collect();
            left_apart(standing, work, &units, v1::ProposalMade::NAME)
        });
        let apart: Vec<Clash> = apart.collect();
        if !apart.is_empty() {
            return Err(Failed::Clashes(apart));
        }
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
            let placements = work.units.iter().map(|unit| &unit.placement);
            for placement in placements.chain(work.moved.iter().map(|one| &one.to)) {
                if let Placement::Open(id) = placement {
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
                let to = move_of(work, &unit.id);
                units.push(json!({
                    "does": if to.is_some() { "move" } else { does },
                    "id": unit.id,
                    "repository": unit.repository,
                    "bolt": to.map_or_else(|| json!(unit.bolt), |one| given_ids.bolt(&one.to)),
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
        let lacks = free
            .iter()
            .flat_map(|work| work.lacks.iter().chain(&work.answered));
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
                "no_work": [],
                "milestones": {"new": [], "places": []},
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
    // to it, numbered from one past its last change, and then the proposal's
    // parts set. A walk asks of a queued unit of such a repository only where a
    // sent-back part touches it, so each keep, amend, split and cancel is of
    // such a unit.
    let mut joined: Vec<(&Proposal, Vec<&Work>)> = Vec::new();
    for work in &checked.work {
        let Some(proposal) = waiting(standing, &work.repository) else {
            continue;
        };
        if work.is_empty()
            && placed_again(standing, proposal, work).is_empty()
            && replaced(standing, proposal, work, &Ids::default()).is_empty()
        {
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
        // The cancel of a unit that the part drops already changes nothing.
        if number > proposal.last_change() + 1 {
            made.push(Made::Parts(proposal.proposal.clone(), questions, again));
            made.end();
        }
    }

    // Each due intent's next elaboration.
    for due in &walked.elaborations {
        made.push(Made::Event(
            v1::ElaborationProposed::NAME,
            json!({
                "elaboration": ids().map_err(Failed::Words)?,
                "subject": due.subject,
                "intents": due.intents,
                "kind": due.kind,
                "based_on": [],
                "place": place,
                "at": at,
            }),
            Vec::new(),
        ));
        made.end();
    }

    let mut clashes = Vec::new();
    let mut composed = Vec::new();
    let mut there: Vec<String> = Vec::new();
    let mut trial = standing.clone();
    for (write, made) in made.made {
        let (name, args, questions) = match made {
            Made::Event(name, args, questions) => (name, args, questions),
            Made::Change(own, questions) => {
                let args =
                    act_made(&trial, "ProposalChanged", own, maker).map_err(Failed::Words)?;
                (v1::ProposalChanged::NAME, args, questions)
            }
            Made::Parts(proposal, questions, again) => {
                match parts_set(brief, &trial, &proposal, at, &again) {
                    Some(args) => (v1::ProposalPartsSet::NAME, args, questions),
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
                Err(refusal) if is_already_there(name, &refusal) => {
                    let line = already_there(&trial, &event.args(), &refusal);
                    if !there.contains(&line) {
                        there.push(line);
                    }
                }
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
        Ok(Acts {
            composed,
            already_there: there,
        })
    } else {
        Err(Failed::Clashes(clashes))
    }
}

/// What the amendments are composed from, beside the answers.
pub struct Amending<'a> {
    /// The started units, as the run read them now.
    pub started: &'a [Started],
    /// This computer's id on a drive with the cloud, none on another, or why it
    /// is not known.
    pub host: Result<Option<String>, String>,
    pub at: &'a str,
    pub ids: &'a mut dyn FnMut() -> Result<String, String>,
}

/// An amendment of a started unit, composed.
#[derive(Clone, Debug)]
pub struct Amendment {
    pub event: Event,
    pub question: u32,
    /// What the run says of it.
    pub says: Amended,
}

/// The one amendment of each started unit that `checked` keeps or amends, by
/// `amending`. The rules read none as an act of the plan, so none is judged
/// here: the drive's judge does it before the unit's agent gets one
/// (a-changed-claim-reaches-work-in-flight-as-an-amendment). A run that knows
/// no place, or no id of its computer where the drive has a cloud, composes
/// none, since the judge refuses an amendment that does not say who made it.
pub fn amendments(
    brief: &Brief,
    checked: &Checked,
    amending: Amending<'_>,
) -> Result<Vec<Amendment>, Failed> {
    let Amending {
        started,
        host,
        at,
        ids,
    } = amending;
    let all = checked.work.iter();
    let all: Vec<(&Work, &ToAmend)> = all
        .flat_map(|work| work.to_amend.iter().map(move |one| (work, one)))
        .collect();
    if all.is_empty() {
        return Ok(Vec::new());
    }
    let no = |why: &str| Failed::Words(format!("no started unit is amended: {why}"));
    let place = brief.place.as_ref();
    let place = place.ok_or_else(|| no("neither the brief nor Flume names the run's place"))?;
    let host = host.map_err(|why| no(&why))?;
    let (mut amendments, mut clashes) = (Vec::new(), Vec::new());
    for (work, one) in all {
        let mut units = started.iter();
        let is_it = |unit: &&Started| unit.unit == one.unit && unit.launch == one.launch;
        let unit = units.find(is_it).ok_or_else(|| {
            let name = &one.name;
            no(&format!("the attempt of {name} that was asked of is over"))
        })?;
        let claims = one.rules.iter().map(|rule| Replaces {
            claim: rule.claim.clone(),
            replaces: rule.names.clone(),
        });
        let claims: Vec<Replaces> = claims.collect();
        let says = Amended {
            repository: work.repository.clone(),
            unit: one.name.clone(),
            is_kept: one.words.is_none(),
            words: one.words.as_ref().unwrap_or(&unit.words).clone(),
            change: match (&one.change, &one.words) {
                (Some(change), _) => change.clone(),
                (None, Some(_)) => format!(
                    "The unit's new words hold now, since it rests on newer rules: {}. Make the work hold them.",
                    in_place(&claims)
                ),
                (None, None) => format!(
                    "Nothing: the work and its words stay as they are. They make the newer rules hold: {}.",
                    in_place(&claims)
                ),
            },
            claims,
        };
        let args = json!({
            "unit": one.unit,
            "launch": one.launch,
            "host": host,
            "amendment": {
                "id": ids().map_err(Failed::Words)?,
                "follows": unit.last,
                "made_by": place,
                "claims": says.claims,
                "words": says.words,
                "change": says.change,
            },
            "at": at,
        });
        let name = v1::WorkAttemptAmended::NAME;
        match Event::write(name, args) {
            Ok(event) => amendments.push(Amendment {
                event,
                question: one.question,
                says,
            }),
            Err(why) => clashes.push(Clash {
                clash: Kind::Refused,
                questions: vec![one.question],
                act: Some(name.to_owned()),
                rule: None,
                words: format!("the schema refuses {name}: {why}"),
            }),
        }
    }
    if clashes.is_empty() {
        Ok(amendments)
    } else {
        Err(Failed::Clashes(clashes))
    }
}

/// Each rule of `claims` with both of its versions, in words.
fn in_place(claims: &[Replaces]) -> String {
    let each = claims.iter();
    let each = each.map(|one| format!("{} in the place of {}", one.claim, one.replaces));
    each.collect::<Vec<_>>().join(", and ")
}

/// `composed` with `amendments` as one write of their own, after what the run
/// proposes and before its next elaborations.
pub fn with_amendments(mut composed: Vec<Composed>, amendments: &[Amendment]) -> Vec<Composed> {
    let is_elaboration = |act: &Composed| act.event.name() == v1::ElaborationProposed::NAME;
    let at = composed.iter().position(is_elaboration);
    let at = at.unwrap_or(composed.len());
    let write = composed.iter().map(|act| act.write + 1).max();
    let write = write.unwrap_or_default();
    let amendments = amendments.iter().map(|one| Composed {
        event: one.event.clone(),
        questions: vec![one.question],
        write,
    });
    let amendments: Vec<Composed> = amendments.collect();
    composed.splice(at..at, amendments);
    composed
}

/// Each unit that `proposal` adds in a part whose send back stands and
/// that names a claim that `work` answers again, by a unit that places it, a
/// unit that is said to make it hold, an answer about a unit of the plan or a
/// reason why it needs no work: with the questions of those answers
/// (a-proposal-takes-a-yes-for-each-owners-part).
fn placed_again(
    standing: &Standing,
    proposal: &Proposal,
    work: &Work,
) -> Vec<(ProposedUnit, Vec<u32>)> {
    let mut answered: Vec<(&String, Vec<u32>)> = Vec::new();
    for unit in &work.units {
        let claims = unit.claims.iter();
        answered.extend(claims.map(|claim| (claim, unit.questions.clone())));
    }
    let named = work.named.iter().flat_map(|named| &named.claims);
    answered.extend(named.chain(&work.none).map(|claim| (claim, Vec::new())));
    // An answer about a unit of the plan answers the claims that it gives it.
    let touched = work.amended.iter().map(|(touched, _)| touched);
    let cancelled = work.cancelled.iter().map(|(touched, _)| touched);
    for touched in touched.chain(&work.split).chain(cancelled) {
        let held = standing.plan.unit(&touched.unit);
        let had = held.map_or(&[][..], |held| &held.claims);
        let given = touched.claims.iter().filter(|claim| !had.contains(claim));
        answered.extend(given.map(|claim| (claim, vec![touched.question])));
    }
    for one in &work.to_amend {
        let given = one.rules.iter().map(|rule| &rule.claim);
        answered.extend(given.map(|claim| (claim, vec![one.question])));
    }
    let mut dropped: Vec<(ProposedUnit, Vec<u32>)> = Vec::new();
    for part in walk::sent_back(standing, &proposal.proposal, &[]) {
        for unit in part.units {
            let is_held = dropped.iter().any(|(held, _)| held.id == unit.id);
            if is_held || unit.repository != work.repository {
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
    dropped
}

/// What a run makes of a queued unit of the plan that a sent-back part
/// changes, moves or drops, in place of what the part made of it.
struct Replaced {
    /// The unit as the part has it.
    was: ProposedUnit,
    /// The unit as the run leaves it, or none where the run ends it.
    to: Option<ProposedUnit>,
    questions: Vec<u32>,
}

impl Replaced {
    /// Whether a change of its fields alone gives the unit as the run leaves
    /// it. No change gives a unit other claims or words, or takes a drop back.
    fn keeps_its_id(&self) -> bool {
        self.to.as_ref().is_some_and(|to| {
            let was = &self.was;
            let is_same = was.claims == to.claims && was.words == to.words;
            was.does != Does::Drop && is_same && !same_fields(was, to)
        })
    }
}

/// Whether `one` and `other` agree in each field that a change can give.
fn same_fields(one: &ProposedUnit, other: &ProposedUnit) -> bool {
    one.bolt == other.bolt
        && one.name == other.name
        && one.kind == other.kind
        && one.points == other.points
        && one.waits == other.waits
}

/// Each queued unit of the plan that a sent-back part of `proposal` changes,
/// moves or drops and of which `work` says what becomes, itself or by an
/// answer to a claim that the part gave it. It starts from the unit as the plan
/// holds it, and goes into the bolt that an answer moves it to, a new one by its
/// id of `ids`.
fn replaced(standing: &Standing, proposal: &Proposal, work: &Work, ids: &Ids) -> Vec<Replaced> {
    let back = walk::sent_back(standing, &proposal.proposal, &[]);
    let again = walk::stands_again(standing, &back);
    let claims = work.units.iter().flat_map(|unit| &unit.claims);
    let named = work.named.iter().flat_map(|named| &named.claims);
    let answered: Vec<&String> = claims.chain(named).chain(&work.none).collect();
    let mut replaced: Vec<Replaced> = Vec::new();
    for was in back.into_iter().flat_map(|part| part.touched) {
        let is_held = replaced.iter().any(|held| held.was.id == was.id);
        if is_held || !again.contains(&was.id) || was.repository != work.repository {
            continue;
        }
        let Some(held) = standing.plan.unit(&was.id) else {
            continue;
        };
        let cancelled = work.cancelled.iter().map(|(touched, _)| touched);
        let mut ended = work.split.iter().chain(cancelled);
        if let Some(ended) = ended.find(|touched| touched.unit == was.id) {
            replaced.push(Replaced {
                was,
                to: None,
                questions: vec![ended.question],
            });
            continue;
        }
        let mut to = walk::of_plan(held);
        let mut questions = Vec::new();
        let mut amended = work.amended.iter();
        if let Some((touched, words)) = amended.find(|(touched, _)| touched.unit == was.id) {
            to.claims.clone_from(&touched.claims);
            to.words.clone_from(words);
            if let Some(one) = move_of(work, &was.id) {
                to.bolt = ids.bolt(&one.to).as_str().map(str::to_owned);
            }
            questions.push(touched.question);
        }
        let is_named = work.named.iter().any(|named| named.unit == was.id);
        let mut given = was.claims.iter();
        let is_answered =
            given.any(|claim| !held.claims.contains(claim) && answered.contains(&claim));
        if questions.is_empty() && !is_named && !is_answered {
            continue;
        }
        replaced.push(Replaced {
            was,
            to: Some(with_named(work, to)),
            questions,
        });
    }
    replaced
}

/// The move that `work` gives the unit `unit`, by its id.
fn move_of<'a>(work: &'a Work, unit: &str) -> Option<&'a Moved> {
    work.moved.iter().find(|one| one.unit == unit)
}

/// A unit as a run leaves it, for the check of its waits.
struct Left<'a> {
    name: &'a str,
    bolt: Placement,
    /// The question whose answer moves it.
    moved: Option<u32>,
}

/// A clash for each wait between two units that a move of `work` leaves in two
/// bolts, whichever of them moves, with the questions of both. `units` are the
/// queued units of the repository that the run leaves, by the ids that they
/// had, and `act` names the act that would leave them so. The rules take a
/// change that moves a unit away from one that waits for it, and refuse only
/// the yes, which would be too late for the run to settle.
fn left_apart(standing: &Standing, work: &Work, units: &[ProposedUnit], act: &str) -> Vec<Clash> {
    if work.moved.is_empty() {
        return Vec::new();
    }
    let in_bolt = |bolt: &Option<String>| {
        let bolt = bolt.clone();
        bolt.map_or(Placement::NoBolt, Placement::Open)
    };
    let left = |unit: &'_ ProposedUnit| {
        let to = move_of(work, &unit.id);
        let bolt = to.map_or_else(|| in_bolt(&unit.bolt), |one| one.to.clone());
        (bolt, to.map(|one| one.question))
    };
    let waited = |wait: &Wait| -> Option<Left<'_>> {
        match wait {
            Wait::New(name) => {
                let unit = work.units.iter().find(|unit| unit.name == *name)?;
                Some(Left {
                    name: &unit.name,
                    bolt: unit.placement.clone(),
                    moved: None,
                })
            }
            Wait::Plan(id) => {
                if let Some(unit) = units.iter().find(|unit| unit.id == *id) {
                    let (bolt, moved) = left(unit);
                    let name = &unit.name;
                    return Some(Left { name, bolt, moved });
                }
                // One whose work has landed holds nothing back, and one that
                // ends is refused as such. A merge into an open bolt gives
                // another bolt nothing.
                let plan = &standing.plan;
                let begun = plan.unit(id).filter(|unit| match unit.state {
                    UnitState::Started | UnitState::CameBack => true,
                    UnitState::Merged => !plan.has_landed(unit),
                    UnitState::Queued | UnitState::Dropped => false,
                });
                let unit = begun?;
                Some(Left {
                    name: &unit.name,
                    bolt: in_bolt(&unit.bolt),
                    moved: None,
                })
            }
        }
    };
    let staying = units.iter().map(|unit| {
        let (bolt, moved) = left(unit);
        let amended = work.amended.iter();
        let asked = amended.filter(|(touched, _)| touched.unit == unit.id);
        let asked: Vec<u32> = asked.map(|(touched, _)| touched.question).collect();
        // Only a wait for a merge holds two units to one bolt.
        let merges = unit.waits.iter().filter(|wait| wait.is_merged());
        let waits: Vec<Wait> = merges
            .map(|wait| Wait::Plan(wait.unit().to_owned()))
            .collect();
        let name = &unit.name;
        (Left { name, bolt, moved }, waits, asked)
    });
    let new = work.units.iter().map(|unit| {
        let left = Left {
            name: &unit.name,
            bolt: unit.placement.clone(),
            moved: None,
        };
        (left, unit.waits.clone(), unit.questions.clone())
    });
    let mut clashes = Vec::new();
    for (unit, waits, asked) in staying.chain(new) {
        for other in waits.iter().filter_map(waited) {
            let moves = unit.moved.into_iter().chain(other.moved);
            let mut questions: Vec<u32> = moves.collect();
            if questions.is_empty() || unit.bolt == other.bolt {
                continue;
            }
            questions.extend(&asked);
            let words = format!(
                "the unit {} waits for {}, and the answers do not leave the two in one bolt: outside its own bolt, a unit waits only for work that has landed, so move both or neither",
                unit.name, other.name
            );
            clashes.push(Clash {
                act: Some(act.to_owned()),
                rule: Some("wait-across-bolts".to_owned()),
                ..Clash::new(Kind::Refused, questions, words)
            });
        }
    }
    clashes
}

/// `unit` with each claim that the session of `work` names on it, and with
/// what the session says that it lacks.
fn with_named(work: &Work, mut unit: ProposedUnit) -> ProposedUnit {
    for named in work.named.iter().filter(|named| named.unit == unit.id) {
        for claim in &named.claims {
            if !unit.claims.contains(claim) {
                unit.claims.push(claim.clone());
            }
        }
        unit.words = with_missing(&named.missing, &unit.words);
    }
    unit
}

/// The changes that join `work`, work of a repository that the proposal
/// waits on, to it, numbered from `number` on: first the drop of each unit
/// that comes again or that the run ends, then each new bolt with its owner
/// from `brief`, then each unit, each that another waits for before it. `here`
/// is the run's place and the moment.
///
/// What the run makes of a unit of a sent-back part takes the place of what
/// the part made of it, and starts from the unit as the plan holds it.
///
/// No change names a rule on a unit of a proposal, gives it other words or
/// takes its drop back, so such a unit is dropped and added again under a new
/// id, which `again` takes with the old one. Each change is judged as it is
/// taken, so a wait on such a unit is taken off first and put back last.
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

    let placed = placed_again(standing, proposal, work);
    let replaced = replaced(standing, proposal, work, &given_ids);
    let is_planned_again = |id: &String| {
        placed.iter().any(|(unit, _)| unit.id == *id)
            || replaced.iter().any(|one| one.was.id == *id)
    };
    let mut held = units(standing, proposal, repository);
    held.retain(|unit| !is_planned_again(&unit.id));
    // The units that come again, by the id that each had.
    let mut new_ids: BTreeMap<String, String> = BTreeMap::new();
    for named in &work.named {
        if !is_planned_again(&named.unit) {
            new_ids.insert(named.unit.clone(), ids().map_err(Failed::Words)?);
        }
    }
    let (restored, others): (Vec<&Replaced>, Vec<&Replaced>) =
        replaced.iter().partition(|one| one.keeps_its_id());
    for one in others.iter().filter(|one| one.to.is_some()) {
        new_ids.insert(one.was.id.clone(), ids().map_err(Failed::Words)?);
    }
    let now = |id: &str| new_ids.get(id).map_or(id, String::as_str).to_owned();
    let waits = |waits: &[rollway_rules::Wait]| {
        let waits = waits.iter().map(|wait| wait.for_unit(now(wait.unit())));
        waits.collect::<Vec<_>>()
    };
    let (named, staying): (Vec<_>, Vec<_>) =
        held.iter().partition(|unit| new_ids.contains_key(&unit.id));

    // Each wait on a unit that comes again goes first, and each wait of a unit
    // that is put back and that could keep it from its bolt.
    let loosens = |one: &Replaced| {
        let to = one.to.as_ref();
        let differs =
            to.is_some_and(|to| one.was.bolt != to.bolt || one.was.waits != waits(&to.waits));
        !one.was.waits.is_empty() && differs
    };
    let waiting = staying
        .iter()
        .filter(|unit| waits(&unit.waits) != unit.waits);
    let waiting: Vec<&ProposedUnit> = waiting.copied().collect();
    for unit in &waiting {
        let kept = unit.waits.iter();
        let kept: Vec<_> = kept
            .filter(|wait| !new_ids.contains_key(wait.unit()))
            .collect();
        let change = json!({"act": "waits", "unit": unit.id, "waits": kept});
        join(made, change, Vec::new());
    }
    for one in restored.iter().filter(|one| loosens(one)) {
        let change = json!({"act": "waits", "unit": one.was.id, "waits": []});
        join(made, change, one.questions.clone());
    }
    // One that waits goes before the one that it waits for. A unit that the
    // part dropped is dropped already.
    let mut going: Vec<(&ProposedUnit, Vec<u32>)> = Vec::new();
    going.extend(placed.iter().map(|(unit, asked)| (unit, asked.clone())));
    let undropped = others.iter().filter(|one| one.was.does != Does::Drop);
    going.extend(undropped.map(|one| (&one.was, one.questions.clone())));
    going.extend(named.iter().map(|unit| (*unit, Vec::new())));
    going.sort_by(|(unit, _), (other, _)| other.id.cmp(&unit.id));
    let mut going = ordered(going, |(unit, _), (other, _)| {
        unit.waits.iter().any(|wait| wait.unit() == other.id)
    });
    going.reverse();
    for (unit, asked) in going {
        join(made, json!({"act": "drop", "unit": unit.id}), asked);
    }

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

    for one in &restored {
        let (was, Some(to)) = (&one.was, &one.to) else {
            continue;
        };
        let fields = [
            (was.bolt != to.bolt, json!({"act": "move", "bolt": to.bolt})),
            (
                was.name != to.name,
                json!({"act": "rename-unit", "name": to.name}),
            ),
            (was.kind != to.kind, json!({"act": "kind", "kind": to.kind})),
            (
                was.points != to.points,
                json!({"act": "points", "points": to.points}),
            ),
        ];
        for (differs, mut change) in fields {
            if differs {
                change["unit"] = json!(was.id);
                join(made, change, one.questions.clone());
            }
        }
    }

    let mut added: Vec<(Value, Vec<u32>)> = Vec::new();
    for unit in &work.units {
        let mut value = given_ids.unit(repository, unit);
        value["waits"] = json!(waits(&given_ids.waits(&unit.waits)));
        added.push((value, unit.questions.clone()));
    }
    let named = named.into_iter();
    let named = named.map(|unit| (with_named(work, unit.clone()), Vec::new()));
    let replacing = others.iter().filter_map(|one| {
        let to = one.to.clone()?;
        Some((to, one.questions.clone()))
    });
    for (unit, questions) in named.chain(replacing) {
        let id = now(&unit.id);
        again.insert(id.clone(), unit.id.clone());
        let value = json!({
            "id": id,
            "repository": repository,
            "bolt": unit.bolt,
            "name": unit.name,
            "kind": unit.kind,
            "words": unit.words,
            "points": unit.points,
            "claims": unit.claims,
            "waits": waits(&unit.waits),
        });
        added.push((value, questions));
    }

    // The rules take an added unit that waits for a dropped one, and would
    // refuse the yes.
    let proposed = standing.proposed(&proposal.proposal, proposal.last_change());
    let dropped = proposed.iter().flat_map(|proposed| &proposed.units);
    let dropped = dropped.filter(|unit| unit.does == Does::Drop);
    let ended = others.iter().filter(|one| one.to.is_none());
    let ended = ended.map(|one| &one.was).chain(dropped);
    let ended: Vec<&ProposedUnit> = ended
        .filter(|unit| !new_ids.contains_key(&unit.id))
        .collect();
    let put_back = restored.iter().filter_map(|one| {
        let to = one.to.as_ref()?;
        Some((
            json!({"name": to.name, "waits": waits(&to.waits)}),
            one.questions.clone(),
        ))
    });
    let left = replaced.iter().filter_map(|one| one.to.clone());
    let left: Vec<ProposedUnit> = held.iter().cloned().chain(left).collect();
    let mut clashes = left_apart(standing, work, &left, v1::ProposalChanged::NAME);
    for (unit, questions) in added.iter().cloned().chain(put_back) {
        let waits = unit["waits"].as_array().into_iter().flatten();
        for wait in waits {
            let Some(gone) = ended.iter().find(|gone| wait["unit"] == gone.id) else {
                continue;
            };
            let of_gone = others.iter().filter(|one| one.was.id == gone.id);
            let mut questions = questions.clone();
            questions.extend(of_gone.flat_map(|one| one.questions.iter().copied()));
            questions.sort_unstable();
            questions.dedup();
            clashes.push(Clash {
                clash: Kind::Refused,
                questions,
                act: Some(v1::ProposalChanged::NAME.to_owned()),
                rule: Some("unit-waited-for".to_owned()),
                words: format!(
                    "the unit {} stays and waits for {}, which the proposal drops",
                    unit["name"].as_str().unwrap_or_default(),
                    gone.name
                ),
            });
        }
    }
    if !clashes.is_empty() {
        return Err(Failed::Clashes(clashes));
    }

    let waits_for = |(unit, _): &(Value, Vec<u32>), (other, _): &(Value, Vec<u32>)| {
        let mut waits = unit["waits"].as_array().into_iter().flatten();
        waits.any(|wait| wait["unit"] == other["id"])
    };
    for (unit, questions) in ordered(added, waits_for) {
        join(made, json!({"act": "add", "unit": unit}), questions);
    }
    for unit in waiting {
        let change = json!({"act": "waits", "unit": unit.id, "waits": waits(&unit.waits)});
        join(made, change, Vec::new());
    }
    for one in restored {
        let needs = one.was.waits.is_empty() || loosens(one);
        let to = one.to.iter();
        for to in to.filter(|to| needs && !to.waits.is_empty()) {
            let change = json!({"act": "waits", "unit": to.id, "waits": waits(&to.waits)});
            join(made, change, one.questions.clone());
        }
    }
    Ok(())
}

/// The units of `repository` that `proposal` or a change of it can touch,
/// as its last change leaves them: each that it touches and does not drop, and
/// each queued unit of the plan.
fn units(standing: &Standing, proposal: &Proposal, repository: &str) -> Vec<ProposedUnit> {
    let proposed = standing.proposed(&proposal.proposal, proposal.last_change());
    let touched = proposed.map_or_else(Vec::new, |proposed| proposed.units);
    let in_plan = standing.plan.units.iter().filter(|unit| {
        let is_touched = touched.iter().any(|held| held.id == unit.id);
        unit.state == UnitState::Queued && !is_touched
    });
    let in_plan = in_plan.map(walk::of_plan);
    let held = touched.iter().filter(|unit| unit.does != Does::Drop);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::planning::walk::ChangedRule;

    const ROLLWAY: &str = "boomdrivedev/rollway";
    const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";
    const HOST: &str = "hst-21fe31dfa154a261626bf854046fd227";
    const LAUNCH: &str = "lch-7034704878bf24b504bbad616e392bb4";
    const AT: &str = "2026-12-11T09:00:00Z";
    /// Two rules, each at the version that is due and at the one that the unit
    /// rests on.
    const GREETS: (&str, &str) = ("a-greeting@222222222222", "a-greeting@111111111111");
    const MAILS: (&str, &str) = ("a-mail@444444444444", "a-letter@333333333333");

    fn brief(place: Option<&str>) -> Brief {
        let claim = |claim: &str| {
            json!({
                "claim": claim, "statement": "The words.", "held": false, "intents": [],
            })
        };
        let brief = json!({
            "drive": "local", "place": place, "kinds": ["change"], "intents": [],
            "repositories": [{
                "repository": ROLLWAY, "owner": null, "reasons": [],
                "claims": [claim(GREETS.0), claim(MAILS.0)],
            }],
        });
        rollway_brief::read(&brief.to_string()).unwrap()
    }

    /// The amendment of the unit `greet`, whose last one is `last`, by an answer
    /// that gives `words` and `change` for `rules`.
    fn composed(
        (words, change): (Option<&str>, Option<&str>),
        rules: &[(&str, &str)],
        last: Option<&str>,
        place: Option<&str>,
        host: Result<Option<String>, String>,
    ) -> Result<Vec<Amendment>, Failed> {
        let unit = "0".repeat(30) + "c1";
        let started = Started {
            unit: unit.clone(),
            repository: ROLLWAY.to_owned(),
            name: "greet".to_owned(),
            launch: LAUNCH.to_owned(),
            amended: last.iter().map(|&id| id.to_owned()).collect(),
            claims: rules.iter().map(|rule| rule.1.to_owned()).collect(),
            words: "The present words.".to_owned(),
            last: last.map(str::to_owned),
        };
        let rules = rules.iter().map(|(claim, names)| ChangedRule {
            names: (*names).to_owned(),
            claim: (*claim).to_owned(),
            statement: "The words.".to_owned(),
            differs: Vec::new(),
        });
        let to_amend = ToAmend {
            unit,
            name: "greet".to_owned(),
            launch: LAUNCH.to_owned(),
            rules: rules.collect(),
            words: words.map(str::to_owned),
            change: change.map(str::to_owned),
            question: 3,
        };
        let checked = Checked {
            work: vec![Work {
                repository: ROLLWAY.to_owned(),
                to_amend: vec![to_amend],
                ..Work::default()
            }],
        };
        let amending = Amending {
            started: &[started],
            host,
            at: AT,
            ids: &mut || Ok("0".repeat(30) + "e0"),
        };
        amendments(&brief(place), &checked, amending)
    }

    /// The one amendment of each answer about a started unit: a keep, which has
    /// the present words, an amend of two rules, one that says no change, one
    /// that follows another, and one of a computer on a drive with the cloud. A
    /// run with no place, and one whose computer has no id there, compose none.
    #[test]
    fn the_amendment_of_each_answer() {
        const EARLIER: &str = "6e1b9d3f5a7c4e2b8d0f6a1c3e5b7d92";
        const NEW: &str = "The new words.";
        const CHANGE: &str = "Greet by the first name.";
        const BOTH: &str = "a-greeting@222222222222 in the place of a-greeting@111111111111, and a-mail@444444444444 in the place of a-letter@333333333333";
        const ONE: &str = "a-greeting@222222222222 in the place of a-greeting@111111111111";
        let keeps = |rules| {
            format!("Nothing: the work and its words stay as they are. They make the newer rules hold: {rules}.")
        };
        let told = |rules| {
            format!("The unit's new words hold now, since it rests on newer rules: {rules}. Make the work hold them.")
        };
        let present = "The present words.";
        let one = &[GREETS][..];
        let both = &[GREETS, MAILS][..];
        for (named, answer, rules, last, host, words, change) in [
            ("a keep", (None, None), one, None, None, present, keeps(ONE)),
            (
                "two rules",
                (Some(NEW), Some(CHANGE)),
                both,
                None,
                None,
                NEW,
                CHANGE.to_owned(),
            ),
            (
                "a keep of two",
                (None, None),
                both,
                None,
                None,
                present,
                keeps(BOTH),
            ),
            (
                "no change",
                (Some(NEW), None),
                both,
                None,
                None,
                NEW,
                told(BOTH),
            ),
            (
                "one that follows",
                (Some(NEW), Some(CHANGE)),
                one,
                Some(EARLIER),
                None,
                NEW,
                CHANGE.to_owned(),
            ),
            (
                "the cloud",
                (Some(NEW), Some(CHANGE)),
                one,
                None,
                Some(HOST),
                NEW,
                CHANGE.to_owned(),
            ),
        ] {
            let of = Ok(host.map(str::to_owned));
            let made = composed(answer, rules, last, Some(PLACE), of).unwrap();
            assert_eq!(made.len(), 1, "{named}");
            assert_eq!(made[0].question, 3, "{named}");
            assert_eq!(made[0].event.name(), "v1.WorkAttemptAmended", "{named}");
            let pairs = rules.iter();
            let pairs = pairs.map(|(claim, names)| json!({"claim": claim, "replaces": names}));
            let expected = json!({
                "unit": "0".repeat(30) + "c1",
                "launch": LAUNCH,
                "host": host,
                "amendment": {
                    "id": "0".repeat(30) + "e0",
                    "follows": last,
                    "made_by": PLACE,
                    "claims": pairs.collect::<Vec<_>>(),
                    "words": words,
                    "change": change,
                },
                "at": AT,
            });
            assert_eq!(made[0].event.args(), expected, "{named}");
            assert_eq!(made[0].says.is_kept, answer.0.is_none(), "{named}");
        }

        for (place, host, says) in [
            (None, Ok(None), "names the run's place"),
            (Some(PLACE), Err("no id".to_owned()), "no id"),
        ] {
            let failed = composed((None, None), one, None, place, host);
            let Err(Failed::Words(why)) = failed else {
                panic!("{says}: {failed:?}");
            };
            assert!(why.contains(says), "{why}");
        }
    }
}

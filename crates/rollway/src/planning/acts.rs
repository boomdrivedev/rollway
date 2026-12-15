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
//! the brief, by code, in a `v4.BoltOwned` after the act that proposes it
//! (a-planning-run-gives-each-new-bolt-its-owner-as-it-proposes-it;
//! work-takes-the-owner-of-the-intent-it-comes-from).

use std::collections::BTreeMap;

use rollway_rules::{judge, Act, Proposal, Standing};
use serde_json::{json, Value};

use super::answers::{Checked, Clash, Kind, NewBolt, NewUnit, Placement, Wait, Work};
use super::brief::Brief;
use super::walk::Questions;
use crate::events::Event;

/// What the acts are composed against: the standing that the run read,
/// how many events the store's log held, the moment in RFC 3339, and the
/// source of ids.
pub struct Against<'a> {
    pub standing: &'a Standing,
    pub count: u64,
    pub at: &'a str,
    pub ids: &'a mut dyn FnMut() -> Result<String, String>,
}

/// An act composed, with the questions whose answers it rests on.
#[derive(Clone, Debug)]
pub struct Composed {
    pub event: Event,
    pub questions: Vec<u32>,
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
/// intent whose owner it took.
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
/// that owner; else none, from `intent`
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
    let owned: Vec<(&str, &str)> = work
        .units
        .iter()
        .filter(|unit| matches!(&unit.placement, Placement::New(name) if name == bolt))
        .flat_map(|unit| unit.claims.iter())
        .filter_map(|claim| given.claims.iter().find(|given| given.claim == *claim))
        .flat_map(|claim| claim.intents.iter())
        .filter_map(|intent| {
            intent
                .owner
                .as_deref()
                .map(|owner| (owner, intent.intent.as_str()))
        })
        .collect();
    match owned.first() {
        Some((member, intent)) if owned.iter().all(|(other, _)| other == member) => Owner {
            member: Some((*member).to_owned()),
            from: "intent",
            intent: Some((*intent).to_owned()),
        },
        _ => Owner {
            member: None,
            from: "intent",
            intent: None,
        },
    }
}

/// The `v4.BoltOwned` that gives the new bolt `bolt` of `work`, by its id
/// `id`, its owner at `at`, on the branch of the bolt's place in flume,
/// `bolt/<name>`, with the bolt's questions.
fn owned(
    brief: &Brief,
    work: &Work,
    bolt: &NewBolt,
    id: Option<&String>,
    at: &str,
) -> (&'static str, Value, Vec<u32>) {
    let owner = owner(brief, work, &bolt.name);
    (
        "v4.BoltOwned",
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
    /// The bolt's id that `placement` gives, or none for a chore.
    fn bolt(&self, placement: &Placement) -> Value {
        match placement {
            Placement::Chore => Value::Null,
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
        .chain(work.cancelled.iter().map(|touched| touched.question))
        .collect();
    questions.sort_unstable();
    questions.dedup();
    questions
}

/// Composes the acts that `checked` and the walk `walked` of `brief` give
/// against `against`, and judges each in turn against a copy of its
/// standing: the acts, or every refusal as a clash. Each new bolt's
/// `v4.BoltOwned` comes after the act that proposes the bolt: the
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
        count,
        at,
        ids,
    } = against;
    let place = brief.place.as_deref();
    let mut made: Vec<(&str, Value, Vec<u32>)> = Vec::new();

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
                let mut added = given_ids.unit(repository, unit);
                added["does"] = json!("add");
                units.push(added);
            }
            let touched = work
                .amended
                .iter()
                .map(|(touched, words)| (touched, "change", Some(words)))
                .chain(work.split.iter().map(|touched| (touched, "drop", None)))
                .chain(work.cancelled.iter().map(|touched| (touched, "drop", None)));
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
            .collect();
        let repositories: Vec<&str> = free.iter().map(|work| work.repository.as_str()).collect();
        let proposal = ids().map_err(Failed::Words)?;
        let questions = free.iter().flat_map(|work| questions_of(work)).collect();
        made.push((
            "v1.ProposalMade",
            json!({
                "proposal": proposal,
                "repositories": repositories,
                "place": place,
                "point": count,
                "reasons": reasons,
                "bolts": bolts,
                "units": units,
                "at": at,
            }),
            questions,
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
    }

    // The new work of each due repository that a proposal waits on, joined
    // to it: each new bolt with its owner, then each unit, numbered from one
    // past its last change. A walk asks nothing of a queued unit of such a
    // repository, so its answers hold no amend, split or cancel.
    let mut numbers: BTreeMap<String, u64> = BTreeMap::new();
    for work in &checked.work {
        let Some(proposal) = waiting(standing, &work.repository) else {
            continue;
        };
        if work.bolts.is_empty() && work.units.is_empty() {
            continue;
        }
        let given_ids = given(work, ids)?;
        let number = numbers
            .entry(proposal.proposal.clone())
            .or_insert_with(|| proposal.last_change() + 1);
        let repository = work.repository.as_str();
        let join = |change: Value, questions: Vec<u32>, number: &mut u64| {
            let changed = (
                "v1.ProposalChanged",
                json!({
                    "proposal": proposal.proposal,
                    "number": *number,
                    "change": change,
                    "place": place,
                    "signature": null,
                    "at": at,
                }),
                questions,
            );
            *number += 1;
            changed
        };
        for bolt in &work.bolts {
            let id = given_ids.bolts.get(&bolt.name);
            made.push(join(
                json!({
                    "act": "new-bolt",
                    "bolt": id,
                    "repository": repository,
                    "name": bolt.name,
                    "goal": bolt.goal,
                }),
                bolt.questions.clone(),
                number,
            ));
            made.push(owned(brief, work, bolt, id, at));
        }
        for unit in &work.units {
            made.push(join(
                json!({"act": "add", "unit": given_ids.unit(repository, unit)}),
                unit.questions.clone(),
                number,
            ));
        }
    }

    // Each due intent's next elaboration.
    for due in &walked.elaborations {
        made.push((
            "v1.ElaborationProposed",
            json!({
                "elaboration": ids().map_err(Failed::Words)?,
                "intent": due.intent,
                "kind": due.kind,
                "place": place,
                "at": at,
            }),
            Vec::new(),
        ));
    }

    let mut clashes = Vec::new();
    let mut composed = Vec::new();
    let mut trial = standing.clone();
    for (name, args, questions) in made {
        let refused = |rule: Option<String>, words: String| Clash {
            clash: Kind::Refused,
            questions: questions.clone(),
            act: Some(name.to_owned()),
            rule,
            words,
        };
        let event = match Event::read(name, args) {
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
                Ok(()) => composed.push(Composed { event, questions }),
            },
        }
    }
    if clashes.is_empty() {
        Ok(composed)
    } else {
        Err(Failed::Clashes(clashes))
    }
}

/// The rule of `refusal`, as one kebab-case word.
pub fn rule_word(refusal: &rollway_rules::Refusal) -> String {
    match serde_json::to_value(refusal.rule) {
        Ok(Value::String(rule)) => rule,
        other => format!("{other:?}"),
    }
}

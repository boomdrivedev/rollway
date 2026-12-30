//! An agent's draft of a proposal, which names each bolt and unit by its
//! name and never an id, resolved into the arguments of `v1.ProposalMade`
//! against the plan as the host's copy holds it
//! (an-agent-proposes-to-rollway-from-a-draft-that-names-bolts-and-units-by-name).
//!
//! Rollway gives each new bolt and unit its id. A unit's bolt names a bolt
//! of the draft in its repository, else an open bolt of the plan there,
//! which the proposal then names as not new; null puts it in no bolt. A wait
//! names a unit of the draft in its repository, else a queued or started
//! unit of the plan there: the draft's name comes first, as the rules
//! refuse a draft's name that a unit in work holds
//! (an-open-bolt-and-a-unit-in-work-have-their-own-name-in-their-repository).

use std::collections::{BTreeMap, BTreeSet};

use livestore_schema::Event as _;
use rollway_rules::{Plan, Standing};
use serde::{Deserialize, Deserializer};
use serde_json::error::Category;
use serde_json::{json, Value};

use crate::events::{v1, Event};

/// A draft, as an agent writes it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Draft {
    #[serde(default)]
    reasons: Vec<Reason>,
    bolts: Vec<NewBolt>,
    units: Vec<NewUnit>,
}

/// Why the proposal is due.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reason {
    why: String,
    #[serde(deserialize_with = "present")]
    link: Option<String>,
}

/// A new bolt.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewBolt {
    repository: String,
    name: String,
    goal: String,
}

/// A new unit, in a bolt by its name, or in no bolt.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NewUnit {
    repository: String,
    #[serde(deserialize_with = "present")]
    bolt: Option<String>,
    name: String,
    kind: String,
    words: String,
    points: u32,
    #[serde(default)]
    claims: Vec<String>,
    #[serde(default)]
    waits: Vec<String>,
}

/// Reads a field that may be null but must be there.
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    Option::deserialize(deserializer)
}

/// What a draft is resolved against: the standing at the head of the
/// host's copy, how many events its log holds, the place that proposes,
/// the moment in RFC 3339, and the source of ids.
pub struct Against<'a> {
    pub standing: &'a Standing,
    pub count: u64,
    pub place: Option<&'a str>,
    pub at: &'a str,
    pub ids: &'a mut dyn FnMut() -> Result<String, String>,
}

/// The `v1.ProposalMade` that the draft `text` gives against `against`:
/// read, resolved, and held to its version's schema. Refused in words
/// where the draft does not read or resolve, or where the schema refuses
/// it, in weir's words.
pub fn proposal(text: &str, against: Against<'_>) -> Result<Event, String> {
    let args = resolved(text, against)?;
    Event::write(v1::ProposalMade::NAME, args)
        .map_err(|refused| format!("the proposal is refused: {refused}"))
}

/// The arguments of `v1.ProposalMade` that the draft `text` gives against
/// `against`, or why it does not read or resolve. Each new bolt takes its
/// id first, in the draft's order, then each new unit, then the proposal.
pub fn resolved(text: &str, against: Against<'_>) -> Result<Value, String> {
    let draft: Draft = serde_json::from_str(text).map_err(|error| match error.classify() {
        Category::Data => format!("the draft does not read: {error}"),
        Category::Io | Category::Syntax | Category::Eof => {
            format!("the draft is not JSON: {error}")
        }
    })?;
    if let Some(place) = against.place {
        if !is_id(place) {
            return Err(format!(
                "the place {place:?} is not 32 lowercase hexadecimal digits"
            ));
        }
    }
    let mut repositories: Vec<&str> = Vec::new();
    let of_bolts = draft.bolts.iter().map(|bolt| &bolt.repository);
    for repository in of_bolts.chain(draft.units.iter().map(|unit| &unit.repository)) {
        if !repositories.contains(&repository.as_str()) {
            repositories.push(repository);
        }
    }
    if repositories.is_empty() {
        return Err("the draft names no repository: it gives no bolt and no unit".to_owned());
    }
    once(
        draft
            .bolts
            .iter()
            .map(|bolt| (&bolt.repository, &bolt.name)),
        "bolts",
    )?;
    once(
        draft
            .units
            .iter()
            .map(|unit| (&unit.repository, &unit.name)),
        "units",
    )?;

    let ids = against.ids;
    let mut bolts = Vec::new();
    let mut new_bolts: BTreeMap<(&str, &str), String> = BTreeMap::new();
    for bolt in &draft.bolts {
        let id = ids()?;
        new_bolts.insert((&bolt.repository, &bolt.name), id.clone());
        bolts.push(json!({
            "bolt": id,
            "repository": bolt.repository,
            "name": bolt.name,
            "goal": bolt.goal,
            "new": true,
        }));
    }
    let mut new_units: BTreeMap<(&str, &str), String> = BTreeMap::new();
    for unit in &draft.units {
        new_units.insert((&unit.repository, &unit.name), ids()?);
    }

    let plan = &against.standing.plan;
    let mut named_open = BTreeSet::new();
    let mut units = Vec::new();
    for unit in &draft.units {
        let repository = unit.repository.as_str();
        let bolt = match &unit.bolt {
            None => None,
            Some(name) => Some(match new_bolts.get(&(repository, name.as_str())) {
                Some(id) => id.clone(),
                None => {
                    let open = open_named(plan, repository, name).ok_or_else(|| {
                        format!(
                            "unit {} of {repository} is in the bolt {name}, which is no bolt of the draft and no open bolt of {repository}",
                            unit.name
                        )
                    })?;
                    if named_open.insert(open.bolt.clone()) {
                        bolts.push(json!({
                            "bolt": open.bolt,
                            "repository": open.repository,
                            "name": open.name,
                            "goal": open.goal,
                            "new": false,
                        }));
                    }
                    open.bolt.clone()
                }
            }),
        };
        let mut waits = Vec::new();
        for wait in &unit.waits {
            let id = match new_units.get(&(repository, wait.as_str())) {
                Some(id) => id.clone(),
                None => in_work(plan, repository, wait).ok_or_else(|| {
                    format!(
                        "unit {} of {repository} waits for {wait}, which is no unit of the draft and no queued or started unit of {repository}",
                        unit.name
                    )
                })?,
            };
            waits.push(json!({"type": "merged", "unit": id}));
        }
        units.push(json!({
            "does": "add",
            "id": new_units[&(repository, unit.name.as_str())],
            "repository": unit.repository,
            "bolt": bolt,
            "name": unit.name,
            "kind": unit.kind,
            "words": unit.words,
            "points": unit.points,
            "claims": unit.claims,
            "waits": waits,
        }));
    }
    let reasons: Vec<Value> = draft
        .reasons
        .iter()
        .map(|reason| json!({"why": reason.why, "link": reason.link}))
        .collect();
    Ok(json!({
        "proposal": ids()?,
        "repositories": repositories,
        "place": against.place,
        "point": against.count,
        "no_work": [],
        "milestones": {"new": [], "places": []},
        "reasons": reasons,
        "bolts": bolts,
        "units": units,
        "at": against.at,
    }))
}

/// Whether `text` is an id: 32 lowercase hexadecimal digits.
pub fn is_id(text: &str) -> bool {
    text.len() == 32 && text.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
}

/// That no two of `named`, each a repository and a name, are one, refused
/// naming the name, the repository and what they are.
fn once<'a>(
    named: impl Iterator<Item = (&'a String, &'a String)>,
    what: &str,
) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for (repository, name) in named {
        if !seen.insert((repository, name)) {
            return Err(format!(
                "the draft gives two {what} of {repository} named {name}"
            ));
        }
    }
    Ok(())
}

/// The open bolt of `repository` named `name`.
fn open_named<'a>(plan: &'a Plan, repository: &str, name: &str) -> Option<&'a rollway_rules::Bolt> {
    plan.bolts
        .iter()
        .find(|open| open.is_open() && open.repository == repository && open.name == name)
}

/// The id of the queued or started unit of `repository` named `name`.
fn in_work(plan: &Plan, repository: &str, name: &str) -> Option<String> {
    plan.units
        .iter()
        .find(|unit| unit.in_work() && unit.repository == repository && unit.name == name)
        .map(|unit| unit.id.clone())
}

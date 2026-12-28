//! `rollway status`: first what waits for a person, each unit that came back
//! with how its launch ended and each bolt whose place was dropped or whose
//! merge failed, with the commands that answer it
//! (a-unit-that-came-back-is-tried-again-or-dropped); then what runs, and
//! what is still to start. Rollway's store holds each end of a unit, and
//! flume says where a bolt's place stands, on a drive with no cloud.

use rollway_rules::UnitState;
use serde_json::{json, Value};

use super::idle::Idle;
use super::plan::{name_in, waits_words};
use super::{back, bolts, Answer, Host, Outcome, Refused};

/// What waits, runs and is still to start of the plan of the host's store.
pub async fn status(host: &mut Host) -> Outcome {
    let read = host
        .store
        .reading(|reading| Ok((reading.standing()?, reading.acts()?, reading.runs()?)));
    let (standing, acts, runs) = read.await.map_err(Refused::Words)?;
    let idle = Idle::of(host, &standing, &acts);
    if let Some(idle) = &idle {
        idle.tell(host);
    }
    let mut waiting: Vec<_> = back::units(host, &standing)
        .into_iter()
        .map(|(_, change)| change)
        .collect();
    if idle.is_some() {
        waiting.extend(bolts::waiting(host, &standing, &runs));
    }
    let mut text = String::new();
    let mut waits = Vec::new();
    for answer in waiting.iter().map(|change| change.answer()) {
        text.push_str(&answer.text);
        waits.push(answer.json);
    }
    if waits.is_empty() {
        text.push_str("nothing came back\n");
    }
    let run = idle.map_or(Value::Null, |idle| idle.json(host));
    let mut json = json!({"waiting": waits, "run": run});
    let plan = &standing.plan;
    for (key, word, state) in [
        ("started", "runs", UnitState::Started),
        ("queued", "queued", UnitState::Queued),
    ] {
        let units = plan.units.iter().filter(|unit| unit.state == state);
        let listed = units.map(|unit| {
            let waits = unit.waits.iter().filter(|id| {
                let waited = plan.unit(id);
                waited.is_none_or(|waited| waited.state != UnitState::Merged)
            });
            let waits: Vec<String> = waits.map(|id| name_in(plan, id)).collect();
            let line = format!("{word:<9} {}  {}", unit.name, waits_words(&waits));
            text.push_str(&format!("{}\n", line.trim_end()));
            json!({"unit": unit.id, "repository": unit.repository, "name": unit.name, "waits": waits})
        });
        json[key] = Value::Array(listed.collect());
    }
    Ok(Answer { text, json })
}

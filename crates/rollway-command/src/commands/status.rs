//! `rollway status`: first what waits for a person, each piece that came back
//! with how its launch ended and each bolt whose place was dropped or whose
//! merge failed, with the commands that answer it
//! (a-unit-that-came-back-is-tried-again-or-dropped); then what runs, and
//! what is still to start. Rollway's store holds each end of a piece, and
//! flume says where a bolt's place stands, on a drive with no cloud.

use rollway_rules::UnitState;
use serde_json::{json, Value};

use super::plan::{name_in, stands_still, waits_words};
use super::{back, bolts, Answer, Host, Outcome, Refused};

/// What waits, runs and is still to start of the plan of the host's store.
pub async fn status(host: &mut Host) -> Outcome {
    let read = host.store.reading(|reading| {
        let runs = reading.runs()?;
        Ok((reading.standing()?, reading.acts()?, runs.entered))
    });
    let (standing, acts, entered) = read.await.map_err(Refused::Words)?;
    let mut waiting: Vec<_> = back::units(host, &standing).into_iter().collect();
    if host.store.syncing().is_none() {
        let bolts = bolts::waiting(host, &standing, &entered);
        waiting.extend(bolts.into_iter().map(|change| (String::new(), change)));
    }
    let mut text = String::new();
    let mut waits = Vec::new();
    for answer in waiting.iter().map(|(_, change)| change.answer()) {
        text.push_str(&answer.text);
        waits.push(answer.json);
    }
    if waits.is_empty() {
        text.push_str("nothing came back\n");
    }
    let (line, run) = stands_still(host, &standing, &acts);
    text.push_str(&line);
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

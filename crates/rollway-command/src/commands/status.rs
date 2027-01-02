//! `rollway status`: first what waits for a person, each unit and each bolt that
//! came back with how its launch ended, and each bolt whose merge failed, with
//! the commands that answer it
//! (a-unit-that-came-back-is-tried-again-or-dropped); then what runs, and
//! what is still to start; then the next open milestone
//! ([`super::milestones`]); then each amendment that no place took
//! ([`super::amendments`]). Rollway's store holds each end of a unit's launch
//! and of a bolt's, and flume says where a bolt's merge stands, on a drive with
//! no cloud. Before all of it stands that the drive is joining a cloud, where it is.

use rollway_rules::records::branch;
use rollway_rules::UnitState;
use serde_json::{json, Value};

use super::amendments::{self, Judged};
use super::bolts::Bolts;
use super::idle::Idle;
use super::plan::{name_in, new_work_json, waits_words};
use super::run::Clones;
use super::{back, bolts, milestones, Answer, Host, Outcome, Refused};
use crate::ledger::Told;
use crate::new_work;
use crate::pages;
use crate::sheet;

/// What waits, runs and is still to start of the plan of the host's store.
pub async fn status(host: &mut Host) -> Outcome {
    let read = host.store.reading(|reading| {
        let not_yet = reading.acts_not_yet(|_| true)?;
        let times = reading.milestone_times()?;
        let landed = (reading.merged()?, reading.merged_units()?, times);
        let read = (reading.standing()?, reading.runs()?, landed);
        Ok((read, not_yet))
    });
    let ((standing, runs, (merged, landed, times)), not_yet) =
        read.await.map_err(Refused::Words)?;
    let known = amendments::known(host, &standing).await?;
    let standing = &known.standing;
    let idle = Idle::of(host, standing);
    if let Some(idle) = &idle {
        idle.tell(host);
    }
    let back = back::units(host, standing).into_iter();
    let back = back.chain(back::bolts(host, standing));
    let mut waiting: Vec<_> = back.map(|(_, change)| change).collect();
    if idle.is_some() {
        waiting.extend(bolts::waiting(host, standing, &runs));
    }
    let joins = new_work::of_drive(&standing.new_work, host.now());
    let mut pages: Vec<_> = joins.iter().map(|words| pages::plain(words)).collect();
    let mut waits = Vec::new();
    // Each by its name, by which the lines below and the commands name it.
    let named = waiting.into_iter().map(|mut change| {
        change.shown.title.clear();
        change.answer()
    });
    for answer in named {
        pages.extend(answer.pages);
        waits.push(answer.json);
    }
    if waits.is_empty() {
        pages.push(pages::plain("nothing came back"));
    }
    let run = idle.map_or(Value::Null, |idle| idle.json());
    let mut json = json!({"waiting": waits, "run": run});
    json["new_work"] = new_work_json(host, standing);
    let plan = &standing.plan;
    for (key, word, state) in [
        ("started", "runs", UnitState::Started),
        ("queued", "queued", UnitState::Queued),
    ] {
        let units = match state {
            // What is next comes in the order in which it starts.
            UnitState::Queued => standing.units_in_order(),
            _ => plan.units.iter().collect(),
        };
        let units = units.into_iter().filter(|unit| unit.state == state);
        let listed = units.map(|unit| {
            let waits = unit.waits.iter().filter(|wait| {
                let waited = plan.unit(wait.unit());
                // A unit that has started waits for nothing.
                state == UnitState::Queued
                    && (!wait.is_merged()
                        || waited.is_none_or(|waited| !plan.base_holds(unit, waited)))
            });
            let waits = waits.map(|wait| wait.words(&name_in(plan, wait.unit())));
            let mut waits: Vec<String> = waits.collect();
            // Its bolt came back, so it waits for the bolt's answer first.
            let bolt = unit.bolt.as_ref();
            let bolt = bolt.filter(|bolt| standing.bolt_came_back(bolt).is_some());
            if let Some(bolt) = bolt.and_then(|bolt| plan.bolt(bolt)) {
                waits.insert(0, branch(&bolt.name));
            }
            let why = known.why_waits(host, unit);
            let for_planning = standing.waits_for_planning(unit);
            let for_join = known.waits_for_join(unit);
            let whom = if for_planning { "planning" } else { "boom" };
            // A join is nobody's answer, and a field of its own says it.
            let for_whom = why.as_ref().filter(|_| !for_join);
            let for_whom = for_whom.map(|_| whom.to_owned());
            let of_units = waits_words(&waits);
            // Last, since it ends with a command.
            let words = match why {
                Some(why) if waits.is_empty() => why,
                Some(why) => format!("{of_units}, and {why}"),
                None => of_units,
            };
            let line = format!("{word:<9} {}  {words}", unit.name);
            pages.push(pages::plain(line.trim_end()));
            waits.splice(0..0, for_whom);
            json!({
                "unit": unit.id,
                "repository": unit.repository,
                "name": unit.name,
                "waits": waits,
                "waits_for_planning": for_planning,
                "waits_for_join": for_join,
                "rules_unread": known.rules_unread(unit),
            })
        });
        json[key] = Value::Array(listed.collect());
    }
    // The milestone and the amendments below it read flume's records once.
    let (mut clones, mut bolts) = (Clones::default(), Bolts::default());
    let given = milestones::Given::new(standing, &merged, &landed, &times);
    json["milestone"] = Value::Null;
    let next = milestones::next(host, given, &mut clones, &mut bolts).await?;
    if let Some((line, milestone)) = next {
        pages.push(pages::plain(&line));
        json["milestone"] = milestone;
    }
    // The broker answers each amendment of a drive with the cloud, and Rollway
    // does not say what it did.
    json["amendments"] = Value::Null;
    if host.store.syncing().is_none() {
        let read = (&host.store, &*host.run);
        let look = amendments::looked(read, &mut clones, &mut bolts).await;
        let given = look.map_err(Refused::Words)?.given();
        for each in &given {
            let line = format!("{:<9} {}  {}", each.word(), each.unit.name, each.told());
            pages.push(pages::plain(&line));
        }
        json["amendments"] = Value::Array(given.iter().map(Judged::json).collect());
    }
    let told = Told {
        not_for_good: host.store.told_not_for_good(not_yet),
        ..Told::default()
    };
    let answer = Answer {
        pages,
        json,
        record: None,
    };
    Ok(sheet::with_ledger(answer, &told))
}

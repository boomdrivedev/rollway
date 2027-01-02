//! `rollway status`: first what waits for a person, each unit and each bolt that
//! came back with how its launch ended, and each bolt whose merge failed, with
//! the commands that answer it
//! (a-unit-that-came-back-is-tried-again-or-dropped); then each unit and each bolt that
//! has waited for over ten minutes, the longest first, with since when and for what
//! (each-wait-names-whom-or-what-it-waits-on), and each bolt that waits for an approval
//! for less than that or of whose merge nobody knows where it stands; then each started
//! unit as one that runs, one that waits or one not known, and what is still to start;
//! then the next open milestone ([`super::milestones`]); then each amendment that no
//! place took ([`super::amendments`]). Rollway's store holds each end of a unit's launch
//! and of a bolt's, and flume and sluice say where a started unit and a bolt's merge
//! stand, on a drive with no cloud ([`super::standing_now`]). Before all of it stands
//! that the drive is joining a cloud, where it is.

use rollway_rules::long_waits::{For, WaitsOn};
use rollway_rules::records::branch;
use rollway_rules::{Bolt, Plan, UnitState};
use serde_json::{json, Value};

use super::amendments::{self, Judged};
use super::bolts::Bolts;
use super::follow::What;
use super::for_what::{waits_for, with_command};
use super::idle::Idle;
use super::plan::glance::NOT_KNOWN;
use super::plan::{name_in, new_work_json, waits_words};
use super::run::Clones;
use super::standing_now::{self, long, Piece, Read, StandingNow};
use super::{back, milestones, Answer, Host, Now, Outcome, Refused};
use crate::flume;
use crate::ledger::Told;
use crate::new_work;
use crate::pages;
use crate::sheet;

/// The line of the work `name`, which begins with `word`.
fn line(word: &str, name: &str, words: &str) -> String {
    let line = format!("{word:<9} {name}  {words}");
    line.trim_end().to_owned()
}

/// The line of each unit and each bolt of `plan` that has waited for over ten minutes, the
/// longest first; then that of each ended bolt that waits for an approval for less than
/// that, and of each of which nobody knows where its merge stands.
fn waited(plan: &Plan, now: &StandingNow, clock: Now) -> Vec<String> {
    let long = long(plan, &now.waits, clock.at);
    let lines = long.iter();
    let lines = lines.map(|(piece, wait)| line("waited", &piece.name(), &waits_for(wait, clock)));
    let mut lines: Vec<String> = lines.collect();
    let is_long = |bolt: &Bolt| {
        let mut long = long.iter();
        long.any(|(piece, _)| matches!(piece, Piece::Bolt(each) if each.bolt == bolt.bolt))
    };
    for bolt in plan.bolts.iter().filter(|bolt| !is_long(bolt)) {
        let wait = now.waits.get(&bolt.bolt).filter(|wait| {
            let WaitsOn::Person { act, .. } = &wait.on else {
                return false;
            };
            *act == For::Approval
        });
        let name = branch(&bolt.name);
        if let Some(wait) = wait {
            lines.push(line("waits", &name, &waits_for(wait, clock)));
        } else if let Some(why) = now.not_known(&bolt.bolt) {
            lines.push(line(NOT_KNOWN, &name, &in_one_line(why)));
        }
    }
    lines
}

/// The first word of the line of the started unit `id` that does not run, with what it
/// waits for or flume's words of why that is not known; none of one that runs.
fn stands(now: &StandingNow, id: &str, clock: Now) -> Option<(&'static str, String)> {
    if let Some(wait) = now.waits.get(id) {
        let known = now.stands.get(id).and_then(|stands| stands.known.as_ref());
        let known = known.map(|known| format!("{known}, "));
        let what = with_command(&wait.on, clock);
        return Some(("waits", format!("{}{what}", known.unwrap_or_default())));
    }
    let why = now.not_known(id)?;
    Some((NOT_KNOWN, in_one_line(why)))
}

/// Flume's words `why`, as a person reads them, on one line.
fn in_one_line(why: &str) -> String {
    let why = flume::plainly(why);
    why.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What waits, runs and is still to start of the plan of the host's store.
pub async fn status(host: &mut Host) -> Outcome {
    let read = host.store.reading(|reading| {
        let not_yet = reading.acts_not_yet(|_| true)?;
        let milestones = (reading.merged()?, reading.milestone_times()?);
        let held = (reading.standing()?, Read::of(reading)?, milestones);
        Ok((held, not_yet))
    });
    let ((standing, held, (merged, times)), not_yet) = read.await.map_err(Refused::Words)?;
    let known = amendments::known(host, &standing).await?;
    let standing = &known.standing;
    let idle = Idle::of(host, standing);
    if let Some(idle) = &idle {
        idle.tell(host);
    }
    let back = back::units(host, standing).into_iter();
    let back = back.chain(back::bolts(host, standing));
    let mut waiting: Vec<_> = back.map(|(_, change)| change).collect();
    let now = standing_now::gathered(host, standing, &held);
    let merges = standing.plan.bolts.iter();
    let merges = merges.filter_map(|bolt| now.stands.get(&bolt.bolt));
    let said = merges.flat_map(|stands| &stands.said);
    let waits = said.filter(|change| matches!(change.change, What::Waits | What::NotRead));
    waiting.extend(waits.cloned());
    let joins = new_work::of_drive(&standing.new_work, host.now());
    let mut pages: Vec<_> = joins.iter().map(|words| pages::plain(words)).collect();
    let mut waits = Vec::new();
    // Each by its name, by which the lines below and the commands name it.
    let named = waiting.into_iter().map(|mut change| {
        change.shown.title.clear();
        change.answer()
    });
    for answer in named {
        // One of which flume refuses to say it has its own line below.
        if answer.json["change"] != json!(What::NotRead) {
            pages.extend(answer.pages);
        }
        waits.push(answer.json);
    }
    if waits.is_empty() {
        pages.push(pages::plain("nothing came back"));
    }
    let run = idle.map_or(Value::Null, |idle| idle.json());
    let mut json = json!({"waiting": waits, "run": run});
    json["new_work"] = new_work_json(host, standing);
    let plan = &standing.plan;
    let clock = host.now();
    json["long_waits"] = now.long_json(plan, clock.at);
    pages.extend(
        waited(plan, &now, clock)
            .iter()
            .map(|line| pages::plain(line)),
    );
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
            let started = match state {
                UnitState::Started => stands(&now, &unit.id, clock),
                _ => None,
            };
            let (word, words) = started.unwrap_or((word, words));
            pages.push(pages::plain(&line(word, &unit.name, &words)));
            waits.splice(0..0, for_whom);
            let mut json = json!({
                "unit": unit.id,
                "repository": unit.repository,
                "name": unit.name,
                "waits": waits,
                "waits_for_planning": for_planning,
                "waits_for_join": for_join,
                "rules_unread": known.rules_unread(unit),
            });
            now.tell(&unit.id, &mut json);
            json
        });
        json[key] = Value::Array(listed.collect());
    }
    // The milestone and the amendments below it read flume's records once.
    let (mut clones, mut bolts) = (Clones::default(), Bolts::default());
    let given = milestones::Given::new(standing, &merged, &held.landed, &times);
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

#[cfg(test)]
mod tests {
    use weir_bounded::Halt;
    use weir_resident::children::{Call, Ended, Run};
    use weir_resident::kit::{self, Setup};

    use super::*;
    use crate::commands::follow::world::{in_line, Step, World};
    use crate::commands::plan::plan;
    use crate::commands::standing_now::tests::{started, starts, waits};
    use crate::commands::support::{self, flat, id, no_bolt, plain};

    /// The lines of the status of `host` that begin with one of `words`, each with one
    /// space between two words.
    async fn lines(host: &mut Host, words: &[&str]) -> Vec<String> {
        let pages = status(host).await.unwrap().pages.into_iter();
        let lines = pages.map(|page| flat(&plain(&[page])));
        let lines = lines.filter(|line| words.iter().any(|word| line.starts_with(word)));
        lines.collect()
    }

    /// Two long waits, the longer first though its unit stands second in the plan.
    #[test]
    fn two_long_waits() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = started(&kit, &["bell", "oil"]).await;
            let now = host.now().at.unix_timestamp();
            {
                let mut state = world.0.lock().unwrap();
                state.for_room = vec!["chore--bell"];
                state.line = vec![in_line("chore--bell", now - 20 * 60, "host")];
            }
            world.goes("chore--oil", &[waits("answer", now - 3 * 3600, None)]);
            let lines = lines(&mut host, &["waited"]).await;
            let [oil, bell] = &lines[..] else {
                panic!("{lines:?}")
            };
            assert!(
                oil.starts_with("waited oil since 6:00 AM UTC, for your answer: flume retry"),
                "{oil}"
            );
            assert_eq!(
                bell,
                "waited bell since 8:40 AM UTC, for a free seat, 1 of 1 in line"
            );
        });
    }

    /// Of three started units one is at work, one waits for a seat for two minutes, and
    /// flume refuses to say where the third stands. None has waited long.
    #[test]
    fn started_units_that_do_not_run() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = started(&kit, &["lens", "bell", "rope"]).await;
            let now = host.now().at.unix_timestamp();
            {
                let mut state = world.0.lock().unwrap();
                state.for_room = vec!["chore--bell"];
                state.line = vec![in_line("chore--bell", now - 120, "host")];
            }
            world.goes("chore--rope", &[Step::Refuses("its journal does not read")]);
            let words = ["waited", "runs", "waits", "not known"];
            assert_eq!(
                lines(&mut host, &words).await,
                [
                    "runs lens",
                    "waits bell for a free seat, 1 of 1 in line",
                    "not known rope its journal does not read",
                ]
            );
        });
    }

    /// The plan and the status of one plan at one moment, with a unit that waits for a
    /// seat, one whose agent asks and one that is queued: both give the same long waits,
    /// each started unit has the same wait in both, and the status asks flume for no place
    /// more often than the plan does.
    #[test]
    fn the_same_waits_as_the_plan() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = started(&kit, &["bell", "oil"]).await;
            let now = host.now().at.unix_timestamp();
            {
                let mut state = world.0.lock().unwrap();
                state.for_room = vec!["chore--bell"];
                state.line = vec![in_line("chore--bell", now - 20 * 60, "host")];
            }
            world.goes("chore--oil", &[waits("answer", now - 3 * 3600, None)]);
            let more = [no_bolt(&id(0xc9), "wick")];
            support::approved(&host, id(0xa2), &[], &more).await;
            let asked = || world.calls("status").len() + world.calls("list").len();
            let before = asked();
            let planned = plan(&mut host, false).await.unwrap().json;
            let by_the_plan = asked() - before;
            let given = status(&mut host).await.unwrap().json;
            let by_the_status = asked() - before - by_the_plan;
            assert_eq!(given["long_waits"], planned["long_waits"]);
            let long = given["long_waits"].as_array().unwrap();
            let names: Vec<&Value> = long.iter().map(|wait| &wait["name"]).collect();
            // The first was approved on the day before.
            assert_eq!(names, ["wick", "oil", "bell"]);
            assert!(by_the_plan > 0);
            assert!(
                by_the_status <= by_the_plan,
                "{by_the_status} {by_the_plan}"
            );

            let units = planned["repositories"][0]["no_bolt"].as_array().unwrap();
            let of_status = ["started", "queued"].map(|key| given[key].as_array().unwrap());
            let of_status: Vec<&Value> = of_status.into_iter().flatten().collect();
            assert_eq!(of_status.len(), units.len());
            for unit in of_status {
                let planned = units
                    .iter()
                    .find(|each| each["id"] == unit["unit"])
                    .unwrap();
                assert!(unit["wait"].is_object(), "{unit}");
                assert_eq!(unit["wait"], planned["wait"]);
                assert_eq!(unit["not_known"], Value::Null);
            }
        });
    }

    /// A computer on which flume does not run: the status and the plan answer with exit 0,
    /// say of the started unit that it is not known, with flume's words in the JSON, and
    /// give the queued one whole.
    #[test]
    fn a_flume_that_does_not_run() {
        const WHY: &str = "flume is not on this computer";
        struct NoFlume(World);
        impl Run for NoFlume {
            fn output(&self, call: Call, halt: &Halt) -> std::io::Result<Ended> {
                if call.command().get_program() == "flume" {
                    return Err(std::io::Error::other(WHY));
                }
                self.0.output(call, halt)
            }
        }
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (tidy, lamp) = (id(0xc1), id(0xc2));
            let mut after = no_bolt(&lamp, "lamp");
            after["waits"] = json!([{"type": "merged", "unit": tidy}]);
            support::approved(&host, id(0xa1), &[], &[no_bolt(&tidy, "tidy"), after]).await;
            starts(&host, &tidy, "main").await;
            host.run = Box::new(NoFlume(World::default()));
            let given = status(&mut host).await;
            assert_eq!(crate::commands::printed(&given, true).exit, 0);
            let planned = plan(&mut host, false).await;
            assert_eq!(crate::commands::printed(&planned, true).exit, 0);
            let (given, planned) = (given.unwrap(), planned.unwrap());

            let text = given.text();
            let not_known = text.contains("not known tidy") && text.contains(WHY);
            assert!(not_known, "{text}");
            assert!(text.contains("queued lamp waits for tidy"), "{text}");
            let text = planned.text();
            assert!(text.contains("next tidy not known"), "{text}");
            assert!(text.contains("1 not known, 1 to come"), "{text}");

            let units = &planned.json["repositories"][0]["no_bolt"];
            for unit in [&given.json["started"][0], &units[0]] {
                let why = unit["not_known"].as_str().unwrap();
                assert!(why.contains(WHY), "{why}");
                assert_eq!(unit["wait"], Value::Null);
            }
            for unit in [&given.json["queued"][0], &units[1]] {
                assert_eq!(unit["wait"]["waits_on"]["kind"], "work", "{unit}");
                assert_eq!(unit["wait"]["waits_on"]["work"][0]["name"], "tidy");
                assert_eq!(unit["not_known"], Value::Null);
            }
        });
    }
}

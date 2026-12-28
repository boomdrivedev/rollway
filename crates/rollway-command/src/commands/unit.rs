//! `rollway show <unit>`: what a unit of the plan is part of, for the agent
//! that builds it and for a person: its outcome, the intents that it serves
//! with how to read each whole, its claims, its bolt with
//! the goal, the units beside it with their state, what merged before it
//! and what waits for it, what its place waits for or who holds it back, then the acts on it or on its bolt that the store
//! passed over
//! (each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows).

use rollway_rules::{BoltState, Plan, Standing, Unit, UnitState};
use serde_json::{json, Value};

use super::follow::{Change, What};
use super::plan::{asked, asks_and_hold, columns, name_in, state_words, under, unit_row};
use super::run::Clones;
use super::{names, Answer, Host, Refused, PLAN};
use crate::boom;
use crate::intents::{Intents, Purpose, Served};
use crate::ledger::Told;
use crate::passed;
use crate::sheet;
use crate::store::drive_store::{MergedUnit, Reading};
use crate::store::tables::PassedOver;

/// A unit that a word names, with what the store holds about it.
#[derive(Debug)]
pub(super) struct Found {
    unit: String,
    merges: Vec<MergedUnit>,
    over: Vec<PassedOver>,
    client: String,
    /// Whether an act on it or on its bolt counts, and not for good yet.
    is_not_for_good: bool,
}

/// The unit that `given` names, where `refused` says that it names no
/// proposal; else `refused`.
pub(super) fn or_unit(
    reading: &Reading<'_>,
    standing: &Standing,
    given: Option<&str>,
    refused: Refused,
) -> Result<Result<Found, Refused>, String> {
    let (Some(given), Refused::NotFound { next, .. }) = (given, &refused) else {
        return Ok(Err(refused));
    };
    Ok(match named(&standing.plan, given) {
        Ok(Some(unit)) => Ok(Found {
            is_not_for_good: {
                let acts = reading.acts_not_for_good()?;
                let ids = [Some(&unit.id), unit.bolt.as_ref()];
                let mut ids = ids.into_iter().flatten();
                ids.any(|id| acts.iter().any(|act| names(act, id)))
            },
            unit: unit.id.clone(),
            merges: reading.merged_units()?,
            over: reading.passed_over()?,
            client: reading.client().to_owned(),
        }),
        Ok(None) => Err(Refused::NotFound {
            words: format!("{given:?} names no proposal and no unit of the drive"),
            next: next.clone(),
        }),
        Err(several) => Err(several),
    })
}

/// The answer of `found`, a unit of `standing`, with the intents of its
/// claims as the host's `boom` gives them.
pub(super) fn shown(host: &Host, standing: &Standing, found: &Found) -> Answer {
    let plan = &standing.plan;
    let mut units = plan.units.iter();
    let unit = units.find(|unit| unit.id == found.unit);
    let unit = unit.expect("the store found it in this plan");
    let drive = host.store.drive();
    let mut intents = Intents::default();
    intents.ask(&*host.run, &unit.claims, drive.as_str());
    let purpose = intents.of_unit(standing, &unit.id, &unit.claims);
    let serves = Serves {
        purpose: &purpose,
        drive: drive.as_str(),
    };
    // With the cloud, a unit's place is on another host.
    let is_here = unit.state == UnitState::Started && host.store.syncing().is_none();
    let now = is_here.then(|| asked(&*host.run, unit, &mut Clones::default()));
    let told = Told {
        not_for_good: host.store.told_not_for_good(found.is_not_for_good),
        ..Told::default()
    };
    let drawn = drawn(
        plan,
        unit,
        &serves,
        now.flatten().as_ref(),
        &found.merges,
        &found.over,
        &found.client,
    );
    sheet::with_ledger(drawn, &told, host.width)
}

/// What a unit is for, and the drive on which its intents are read.
struct Serves<'a> {
    purpose: &'a Purpose,
    drive: &'a str,
}

impl Serves<'_> {
    /// The section's heading, and each intent by its words, its version, its
    /// state and the command that gives it whole.
    fn section(&self) -> (&'static str, String) {
        let heading = if self.purpose.of_its_part {
            "for, as its part of the plan names it"
        } else {
            "for"
        };
        let each = self.purpose.intents.iter().map(|intent| {
            let words = intent.words.iter();
            let words = words.map(|words| format!("  {}\n", sheet::shown(words.trim())));
            let whole = boom::intent_command(&intent.intent, self.drive);
            format!(
                "{}  {}\n  read it whole: {whole}\n",
                words.collect::<String>(),
                intent.cited()
            )
        });
        (heading, each.collect())
    }
}

/// The unit of `plan` that `given` names: by its id; else by its name, a
/// unit in work before one that ended, since a name is a unit's own only
/// while it is in work
/// (an-open-bolt-and-a-unit-in-work-have-their-own-name-in-their-repository);
/// else by a prefix of its id. Refused naming each where several are.
fn named<'a>(plan: &'a Plan, given: &str) -> Result<Option<&'a Unit>, Refused> {
    if let Some(unit) = plan.unit(given) {
        return Ok(Some(unit));
    }
    let of = |is: &dyn Fn(&Unit) -> bool| plan.units.iter().filter(|unit| is(unit)).collect();
    let ways: [Vec<&Unit>; 3] = [
        of(&|unit| unit.in_work() && unit.name == given),
        of(&|unit| unit.name == given),
        of(&|unit| !given.is_empty() && unit.id.starts_with(given)),
    ];
    let found = ways.into_iter().find(|units| !units.is_empty());
    match found.unwrap_or_default().as_slice() {
        [] => Ok(None),
        [one] => Ok(Some(one)),
        several => {
            let each: Vec<String> = several
                .iter()
                .map(|unit| format!("{} of {}", unit.id, unit.repository))
                .collect();
            Err(Refused::Ambiguous {
                words: format!(
                    "{given:?} names {} units, {}: give the id",
                    several.len(),
                    each.join(", ")
                ),
                next: vec![PLAN.to_owned()],
            })
        }
    }
}

/// The units beside `unit`: each other one of its bolt, or for a unit with
/// no bolt, each other such unit of its repository in work.
fn beside<'a>(plan: &'a Plan, unit: &Unit) -> Vec<&'a Unit> {
    let units = plan.units.iter();
    units
        .filter(|other| other.id != unit.id && unit.beside(other))
        .filter(|other| unit.bolt.is_some() || other.in_work())
        .collect()
}

/// Each unit of `merges`, the plan's merges in their order, that `unit`
/// builds on: one of its bolt, or one that it waited for, that merged before
/// `unit` did.
fn merged_before<'a>(
    plan: &'a Plan,
    unit: &Unit,
    merges: &'a [MergedUnit],
) -> Vec<(&'a Unit, &'a str)> {
    let earlier = merges.iter().take_while(|merge| merge.unit != unit.id);
    let named = earlier.filter_map(|merge| Some((plan.unit(&merge.unit)?, &*merge.revision)));
    named
        .filter(|(other, _)| {
            (unit.bolt.is_some() && unit.beside(other)) || unit.waits.contains(&other.id)
        })
        .collect()
}

/// The answer of `unit` of `plan`, which `serves` its intents, whose units merged as `merges`, the
/// newest last, with what its place waits for `now`, and the acts of `over` on the unit or on its bolt, as read
/// by the copy whose client id is `client`.
fn drawn(
    plan: &Plan,
    unit: &Unit,
    serves: &Serves<'_>,
    now: Option<&Change>,
    merges: &[MergedUnit],
    over: &[PassedOver],
    client: &str,
) -> Answer {
    let bolt = unit.bolt.as_deref().and_then(|id| plan.bolt(id));
    let beside = beside(plan, unit);
    let merged = merged_before(plan, unit, merges);
    let waiting: Vec<&Unit> = plan
        .units
        .iter()
        .filter(|other| other.waits.contains(&unit.id))
        .collect();

    let mut text = columns(&[unit_row(plan, unit)], "unit ");
    text.push_str(&format!("  id: {}\n", unit.id));
    text.push_str(&format!("  repository: {}\n", unit.repository));
    let mut section = |heading: &str, lines: String| {
        if !lines.is_empty() {
            text.push_str(&format!("\n{heading}\n{lines}"));
        }
    };
    if let Some(now) = now {
        let heading = match now.change {
            What::Held => "on hold",
            What::Waits => "waits for you",
            _ => "its place",
        };
        let mut lines = under(&now.answer().text, "  ");
        if let Some(hold) = &now.hold {
            let let_go = &hold.let_go;
            lines.push_str(&format!("  let it go, which starts the work: {let_go}\n"));
        }
        section(heading, lines);
    }
    let words: Vec<String> = unit.words.lines().map(|line| format!("  {line}")).collect();
    let words: Vec<&str> = words.iter().map(|line| line.trim_end()).collect();
    let rows = |units: &[&Unit]| units.iter().map(|unit| unit_row(plan, unit)).collect();
    let table = |rows: Vec<Vec<String>>| columns(&rows, "  ");
    section("outcome", lines(&words));
    let (heading, intents) = serves.section();
    section(heading, intents);
    let claims: Vec<String> = unit.claims.iter().map(|each| format!("  {each}")).collect();
    section("claims", lines(&claims));
    match bolt {
        Some(bolt) => {
            let state = match bolt.state {
                BoltState::Open if bolt.held => "open   held",
                BoltState::Open => "open",
                BoltState::Closed => "closed",
                BoltState::Dropped => "dropped",
            };
            let goal = format!("  goal: {}\n", bolt.goal);
            section(&format!("bolt {}   {state}", bolt.name), goal);
            section("beside it in the bolt", table(rows(&beside)));
        }
        None => {
            section("no bolt", "  it lands on its own\n".to_owned());
            section("beside it with no bolt", table(rows(&beside)));
        }
    }
    let landed = merged.iter().map(|(unit, revision)| {
        let short = revision.get(..7).unwrap_or(revision);
        vec![unit.name.clone(), short.to_owned()]
    });
    section("merged before it", table(landed.collect()));
    let after = waiting
        .iter()
        .map(|unit| vec![unit.name.clone(), state_words(unit.state).to_owned()]);
    section("waits for it", table(after.collect()));
    let on_it = |act: &&PassedOver| {
        act.unit.as_deref() == Some(&unit.id)
            || (act.bolt.is_some() && act.bolt == unit.bolt && act.unit.is_none())
    };
    let passed = passed::section(over.iter().filter(on_it), Some(plan), client);
    text.push_str(&passed.text);

    let listed = |units: &[&Unit]| -> Vec<Value> {
        let each = units.iter();
        each.map(|unit| short_json(plan, unit)).collect()
    };
    let mut shown = short_json(plan, unit);
    shown["repository"] = json!(unit.repository);
    shown["words"] = json!(unit.words);
    shown["claims"] = json!(unit.claims);
    (shown["asks"], shown["hold"]) = asks_and_hold(now.into_iter());
    let intents = serves.purpose.intents.iter();
    shown["intents"] = intents.map(Served::json).collect();
    Answer {
        text,
        json: json!({
            "unit": shown,
            "bolt": bolt.map(|bolt| json!({
                "bolt": bolt.bolt,
                "name": bolt.name,
                "goal": bolt.goal,
                "state": bolt.state,
                "held": bolt.held,
            })),
            "beside": listed(&beside),
            "merged_before": merged
                .iter()
                .map(|(unit, revision)| json!({
                    "id": unit.id,
                    "name": unit.name,
                    "commit": revision,
                }))
                .collect::<Vec<_>>(),
            "waits_for_it": listed(&waiting),
            "passed_over": passed.json,
        }),
    }
}

/// `lines`, each ended by a new line.
fn lines(lines: &[impl AsRef<str>]) -> String {
    let ended = lines.iter().map(|line| format!("{}\n", line.as_ref()));
    ended.collect()
}

/// `unit` of `plan` as JSON, with neither its words nor its claims.
fn short_json(plan: &Plan, unit: &Unit) -> Value {
    let waits = unit.waits.iter();
    let waits = waits.map(|id| json!({"id": id, "name": name_in(plan, id)}));
    json!({
        "id": unit.id,
        "name": unit.name,
        "kind": unit.kind,
        "points": unit.points,
        "state": unit.state,
        "waits": waits.collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use weir_resident::kit::{self, Setup};

    use super::super::run::tests::{bolt, plan, unit};
    use super::*;
    use crate::commands::show::show;
    use crate::commands::support::{
        self, approved, id, made_bolt, no_bolt, write, AT, CLAIM, PLACE, ROLLWAY,
    };

    /// The bolt `the-bolt` of `first`, merged, `second`, started, which
    /// waited for it, and `third`, which waits for `second`; the bolt
    /// `other`; and the units `tidy`, queued, and `swept`, merged.
    fn a_plan() -> Plan {
        let mut units = vec![
            unit(1, Some(1), "first", &[]),
            unit(2, Some(1), "second", &[1]),
            unit(3, Some(1), "third", &[2]),
            unit(4, Some(2), "elsewhere", &[]),
            unit(5, None, "tidy", &[]),
            unit(6, None, "swept", &[]),
        ];
        units[0].state = UnitState::Merged;
        units[1].state = UnitState::Started;
        units[5].state = UnitState::Merged;
        let bolts = vec![bolt(1, "the-bolt"), bolt(2, "other")];
        plan(bolts, units).standing.plan
    }

    /// What a unit of no intent is for.
    fn nothing() -> Serves<'static> {
        static NOTHING: Purpose = Purpose {
            intents: Vec::new(),
            of_its_part: false,
        };
        Serves {
            purpose: &NOTHING,
            drive: "local",
        }
    }

    fn merges(units: &[u8]) -> Vec<MergedUnit> {
        let merge = |n: &u8| MergedUnit {
            unit: id(0xc0 + n),
            revision: "a".repeat(40),
        };
        units.iter().map(merge).collect()
    }

    /// A started unit: its words, claims, bolt and goal, both units beside
    /// it, the one that merged and the one that waits, and nothing of
    /// another bolt.
    #[test]
    fn a_unit_of_a_bolt() {
        let plan = a_plan();
        let answer = drawn(
            &plan,
            &plan.units[1],
            &nothing(),
            None,
            &merges(&[6, 1]),
            &[],
            "",
        );
        assert_eq!(
            answer.text,
            format!(
                "unit second   change   3 pts   started   waits for first\n\
                 \x20 id: {}\n\
                 \x20 repository: {ROLLWAY}\n\
                 \n\
                 outcome\n\
                 \x20 The words of second.\n\
                 \n\
                 claims\n\
                 \x20 {CLAIM}\n\
                 \n\
                 bolt the-bolt   open\n\
                 \x20 goal: The goal of the-bolt.\n\
                 \n\
                 beside it in the bolt\n\
                 \x20 first   change   3 pts   merged\n\
                 \x20 third   change   3 pts   queued   waits for second\n\
                 \n\
                 merged before it\n\
                 \x20 first   aaaaaaa\n\
                 \n\
                 waits for it\n\
                 \x20 third   queued\n",
                id(0xc2)
            )
        );
        let json = answer.json;
        assert_eq!(json["unit"]["words"], "The words of second.");
        assert_eq!(json["unit"]["claims"], json!([CLAIM]));
        assert_eq!(json["bolt"]["goal"], "The goal of the-bolt.");
        assert_eq!(json["beside"][0]["state"], "merged");
        assert_eq!(json["beside"][1]["name"], "third");
        assert_eq!(json["merged_before"][0]["commit"], "a".repeat(40));
        assert_eq!(json["waits_for_it"][0]["id"], json!(id(0xc3)));
    }

    /// A unit that merged names none that merged after it, and a unit with
    /// no bolt names no unit that ended.
    #[test]
    fn a_merged_unit_and_a_unit_with_no_bolt() {
        let mut plan = a_plan();
        plan.units[1].state = UnitState::Merged;
        let answer = drawn(
            &plan,
            &plan.units[0],
            &nothing(),
            None,
            &merges(&[1, 2]),
            &[],
            "",
        );
        assert_eq!(answer.json["merged_before"], json!([]));
        assert!(!answer.text.contains("merged before it"), "{}", answer.text);

        let answer = drawn(
            &plan,
            &plan.units[4],
            &nothing(),
            None,
            &merges(&[6, 1]),
            &[],
            "",
        );
        assert_eq!(answer.json["bolt"], Value::Null);
        assert_eq!(answer.json["beside"], json!([]));
        assert_eq!(answer.json["merged_before"], json!([]));
    }

    /// The acts passed over on the unit, and on its bolt alone, and on no
    /// other unit of the bolt.
    #[test]
    fn the_acts_passed_over_on_the_unit_and_its_bolt() {
        let plan = a_plan();
        let act = |number, bolt: Option<u8>, unit: Option<u8>| PassedOver {
            number,
            bolt: bolt.map(|n| id(0xb0 + n)),
            unit: unit.map(|n| id(0xc0 + n)),
            ..PassedOver::default()
        };
        let over = [
            act(1, None, Some(2)),
            act(2, Some(1), None),
            act(3, Some(1), Some(3)),
            act(4, Some(2), None),
            act(5, None, None),
        ];
        let numbers = |unit: &Unit| -> Vec<i64> {
            let json = drawn(&plan, unit, &nothing(), None, &[], &over, "").json;
            let acts = json["passed_over"].as_array().unwrap().iter();
            acts.map(|act| act["number"].as_i64().unwrap()).collect()
        };
        assert_eq!(numbers(&plan.units[1]), [1, 2]);
        assert_eq!(numbers(&plan.units[4]), [0i64; 0]);
    }

    /// A unit by its id, by its name, the one in work first, and by a prefix
    /// of its id; none; and a name or a prefix that several share.
    #[test]
    fn the_unit_that_a_word_names() {
        let mut plan = a_plan();
        plan.units[0].name = "tidy".into();
        let given = |word: &str| named(&plan, word).map(|unit| unit.map(|unit| unit.id.clone()));
        assert_eq!(given(&id(0xc3)), Ok(Some(id(0xc3))));
        assert_eq!(given("tidy"), Ok(Some(id(0xc5))));
        assert_eq!(given("swept"), Ok(Some(id(0xc6))));
        assert_eq!(given("nothing"), Ok(None));
        assert_eq!(given(""), Ok(None));
        let shared = given(&id(0xc1)[..31]).unwrap_err();
        assert!(
            matches!(&shared, Refused::Ambiguous { words, .. } if words.contains(&id(0xc2))),
            "{shared:?}"
        );
    }

    /// `rollway show` over the store: a unit's name gives the unit, with the
    /// commit of the one that merged before it; the proposal's id still gives
    /// its sheet; and a word that names neither is refused saying so.
    #[test]
    fn show_gives_a_unit_or_a_proposal() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (bolt, first, second) = (id(0xb1), id(0xc1), id(0xc2));
            let units = [
                support::unit(&first, Some(&bolt), "first", &[]),
                support::unit(&second, Some(&bolt), "second", &[&first]),
                no_bolt(&id(0xc3), "tidy"),
            ];
            approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            let start = json!({
                "unit": first, "place": PLACE, "branch": "bolt/the-bolt", "at": AT, "seq": 20,
            });
            write(&host, "v2.UnitStarted", start).await;
            let merge = json!({
                "unit": first, "revision": "b".repeat(40), "branch": "bolt/the-bolt",
                "at": AT, "seq": 21,
            });
            write(&host, "v2.UnitMerged", merge).await;

            let unit = show(&mut host, Some("second"), false).await.unwrap();
            assert_eq!(unit.json["unit"]["id"], json!(second));
            assert_eq!(unit.json["merged_before"][0]["commit"], "b".repeat(40));
            let sheet = show(&mut host, Some(&id(0xa1)), false).await.unwrap();
            assert_eq!(sheet.json["proposal"], json!(id(0xa1)));
            let none = show(&mut host, Some("ffff"), false).await.unwrap_err();
            assert!(
                matches!(&none, Refused::NotFound { words, .. }
                    if words.contains("no proposal and no unit")),
                "{none:?}"
            );
        });
    }
}

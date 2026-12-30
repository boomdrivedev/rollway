//! Whether each unit of a proposal names a kind of work that lands, by what
//! flume says of the kind in the unit's repository. A unit that lands nothing
//! never merges, so its proposal is refused before anybody signs it
//! (a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged). A draft's
//! units are read before the draft is written ([`check`]). A change of a unit's
//! kind can be written where no flume is, so it is read before the yes
//! ([`check_yes`]).
//!
//! flume on this host can hold no clone of a repository, or no such kind,
//! where another host of the drive does. So a kind that flume doesn't say
//! this of is no refusal, and the answer names it with why.

use std::collections::BTreeMap;

use livestore_schema::Event as _;
use rollway_rules::act::AnsweredUnit;
use rollway_rules::proposal::Change;
use rollway_rules::Standing;
use serde_json::{json, Value};
use weir_terminal::{Weight, Words};

use super::run::Clones;
use super::{next_command, Host, Refused};
use crate::draft::Resolved;
use crate::events::v1;
use crate::flume::{self, HeldKind};
use crate::pages;
use crate::sheet::shown;

/// Why flume doesn't say of some kinds whether they land, a line for each.
#[must_use]
pub(super) struct Unread(Vec<String>);

impl Unread {
    /// Puts the lines, where there are any, in the JSON of an answer.
    pub(super) fn put(&self, json: &mut Value) {
        if !self.0.is_empty() {
            json["kinds_not_read"] = json!(self.0);
        }
    }
}

/// A unit by its repository and its name, with the kind that a proposal gives
/// it.
struct Named {
    repository: String,
    name: String,
    kind: String,
}

/// Each unit that `resolved` gives: those of a proposal that it makes, and
/// those that it adds to one that waits, a reworded one among them.
fn given(resolved: &Resolved) -> Vec<Named> {
    let mut units = Vec::new();
    for event in &resolved.events {
        let mut args = event.args();
        if event.name() == v1::ProposalMade::NAME {
            if let Value::Array(made) = args["units"].take() {
                units.extend(made);
            }
        } else if event.name() == v1::ProposalChanged::NAME && args["change"]["act"] == "add" {
            units.push(args["change"]["unit"].take());
        }
    }
    let text = |unit: &Value, key: &str| unit[key].as_str().unwrap_or_default().to_owned();
    let named = units.iter().map(|unit| Named {
        repository: text(unit, "repository"),
        name: text(unit, "name"),
        kind: text(unit, "kind"),
    });
    named.collect()
}

/// Each of `units`, those that a yes of the proposal `id` of `standing` makes
/// or changes, whose kind a change of the proposal set, with its newest kind.
fn changed(standing: &Standing, id: &str, units: &[AnsweredUnit]) -> Vec<Named> {
    let Some(proposal) = standing.proposal(id) else {
        return Vec::new();
    };
    let is_set = |unit: &str| {
        let mut changes = proposal.changes.iter();
        changes.any(|made| matches!(&made.change, Change::Kind { unit: of, .. } if of == unit))
    };
    let proposed = standing.proposed(id, proposal.last_change());
    let proposed = proposed.into_iter().flat_map(|proposed| proposed.units);
    proposed
        .filter(|unit| units.iter().any(|named| named.unit == unit.id) && is_set(&unit.id))
        .map(|unit| Named {
            repository: unit.repository,
            name: unit.name,
            kind: unit.kind,
        })
        .collect()
}

/// Refuses what a draft gives, `resolved`, where a unit of it names a kind that
/// lands nothing, naming each such unit, and warns of each kind that flume
/// doesn't say it of. It asks flume nothing where the rules refuse the draft.
pub(super) fn check(host: &Host, resolved: &Resolved) -> Result<Unread, Refused> {
    if resolved.after.is_err() {
        return Ok(Unread(Vec::new()));
    }
    read(host, &given(resolved), "give it a kind that lands")
}

/// Refuses a yes of the proposal `id` of `standing`, which makes or changes
/// `units`, where a change of the proposal gave one of them a kind that lands
/// nothing, and warns as [`check`] does. It asks flume nothing where no change
/// gave one of them a kind.
pub(super) fn check_yes(
    host: &Host,
    standing: &Standing,
    id: &str,
    units: &[AnsweredUnit],
) -> Result<Unread, Refused> {
    let back = next_command(host, &format!("rollway send-back {id}"));
    let todo = format!("send the proposal back with {back}, or give it a kind that lands");
    read(host, &changed(standing, id, units), &todo)
}

/// Refuses `units` where the kind of one lands nothing, naming each such unit
/// and `todo`, what a person does about it, and warns of each kind that flume
/// doesn't say it of.
fn read(host: &Host, units: &[Named], todo: &str) -> Result<Unread, Refused> {
    let mut clones = Clones::default();
    let mut held: BTreeMap<String, Result<Vec<HeldKind>, String>> = BTreeMap::new();
    let mut nothing = Vec::new();
    let mut unread: Vec<String> = Vec::new();
    for Named {
        repository,
        name,
        kind,
    } in units
    {
        let held = held.entry(repository.clone()).or_insert_with(|| {
            let folder = clones.folder(&*host.run, repository)?;
            flume::held_kinds(&*host.run, &folder)
        });
        let found = match held {
            Ok(held) => flume::kind_named(held, kind)
                .ok_or_else(|| format!("flume holds no kind {kind} for {repository}")),
            Err(why) => Err(why.clone()),
        };
        let why = match found {
            Ok(HeldKind {
                lands: Some(true), ..
            }) => continue,
            Ok(HeldKind {
                lands: Some(false),
                refused,
                ..
            }) => {
                let why = refused.as_ref().map(|why| format!(": {why}"));
                nothing.push(format!(
                    "unit {name} of {repository} is of the kind {kind}, which lands nothing there{}",
                    why.unwrap_or_default()
                ));
                continue;
            }
            Ok(HeldKind { refused, .. }) => refused
                .clone()
                .unwrap_or_else(|| "flume did not read it".to_owned()),
            Err(why) => why,
        };
        let line = format!("Not known whether the kind {kind} lands in {repository}: {why}");
        if !unread.contains(&line) {
            unread.push(line);
        }
    }
    if !nothing.is_empty() {
        return Err(Refused::InvalidInput(format!(
            "{}. A unit ends when its work lands, so {todo}",
            nothing.join("; ")
        )));
    }
    for line in &unread {
        (host.warn)(&pages::one(Words::new(Weight::Bold, shown(line))));
    }
    Ok(Unread(unread))
}

#[cfg(test)]
mod tests {
    use weir_resident::kit::{self, Kit, Scripted, Setup};

    use super::super::propose::propose;
    use super::super::support::{self, ROLLWAY};
    use super::*;

    /// A host with a draft of one unit of each of `kinds`, and a flume that
    /// gives `held` as the kinds of `ROLLWAY`.
    fn host(kit: &Kit, kinds: &[&str], held: &Value) -> (Host, Scripted) {
        let units: Vec<Value> = kinds
            .iter()
            .enumerate()
            .map(|(at, kind)| {
                json!({
                    "repository": ROLLWAY, "bolt": null, "name": format!("unit-{at}"),
                    "kind": kind, "words": "", "points": 1,
                })
            })
            .collect();
        let draft = json!({"bolts": [], "units": units}).to_string();
        let mut host = support::host(kit, &draft);
        let flume = support::flume_of_kinds(held);
        host.run = Box::new(flume.clone());
        (host, flume)
    }

    fn held() -> Value {
        json!([
            {"kind": "flume/change@1", "lands": false},
            {"kind": "flume/change@2", "lands": true},
            {"kind": "flume/research@1", "lands": false},
            {"kind": "flume/chore@1", "lands": true},
            {"kind": "repo/chore@1", "lands": false, "refused": "it only reports"},
            {"kind": "acme/polish@1", "refused": "no lock records it"},
        ])
    }

    /// Each kind that lands nothing, by each form of its name: refused naming
    /// the unit, the kind and the repository, with nothing written.
    #[test]
    fn a_kind_that_lands_nothing() {
        kit::run(Setup::default(), |kit| async move {
            for (kind, why) in [
                ("research", "lands nothing there"),
                ("flume/research", "lands nothing there"),
                ("chore", "lands nothing there: it only reports"),
            ] {
                let (mut host, _) = host(&kit, &["change", kind], &held());
                let Err(Refused::InvalidInput(words)) = propose(&mut host, None, None).await else {
                    panic!("{kind} is not refused");
                };
                let unit = format!("unit unit-1 of {ROLLWAY} is of the kind {kind}, which {why}");
                assert!(words.starts_with(&unit), "{words}");
            }
            assert_eq!(support::logged(&kit).await, Vec::<String>::new());
        });
    }

    /// Kinds that land: proposed with nothing said, flume asked once for the
    /// repository.
    #[test]
    fn kinds_that_land() {
        kit::run(Setup::default(), |kit| async move {
            let kinds = ["change", "flume/chore", "flume/change"];
            let (mut host, flume) = host(&kit, &kinds, &held());
            let warned = support::warned(&mut host);
            let answer = propose(&mut host, None, None).await.unwrap();
            assert_eq!(answer.json["kinds_not_read"], Value::Null);
            assert_eq!(*warned.borrow(), "");
            let asked = flume.calls();
            let asked = asked.iter().filter(|call| call.arguments[0] == "status");
            assert_eq!(asked.count(), 1);
        });
    }

    /// Kinds that flume says nothing of: proposed, and each named with why.
    #[test]
    fn a_kind_that_flume_does_not_know() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _) = host(&kit, &["polsh", "acme/polish"], &held());
            let warned = support::warned(&mut host);
            let answer = propose(&mut host, None, None).await.unwrap();
            let lines = [
                format!("Not known whether the kind polsh lands in {ROLLWAY}: flume holds no kind polsh for {ROLLWAY}"),
                format!("Not known whether the kind acme/polish lands in {ROLLWAY}: no lock records it"),
            ];
            assert_eq!(answer.json["kinds_not_read"], json!(lines));
            assert_eq!(*warned.borrow(), format!("{}\n", lines.join("\n")));
        });
    }

    /// Units for a repository whose proposal waits: one that joins and one that
    /// is reworded are refused where their kind lands nothing, with nothing
    /// written, and one of a kind that flume does not know joins, named with
    /// why.
    #[test]
    fn a_unit_that_joins_the_plan_that_waits() {
        kit::run(Setup::default(), |kit| async move {
            let joining = |kinds: &[&str]| {
                let (mut host, _) = host(&kit, kinds, &held());
                host.ids = Box::new(super::super::new_id);
                host
            };
            propose(&mut joining(&["change"]), None, None)
                .await
                .unwrap();
            let before = support::logged(&kit).await;
            for (kinds, name) in [
                (&["change", "research"][..], "unit-1"),
                (&["research"], "unit-0"),
            ] {
                let refused = propose(&mut joining(kinds), None, None).await;
                let Err(Refused::InvalidInput(words)) = refused else {
                    panic!("{name} is not refused");
                };
                let unit = format!("unit {name} of {ROLLWAY} is of the kind research, which lands");
                assert!(words.starts_with(&unit), "{words}");
                assert_eq!(support::logged(&kit).await, before);
            }

            let mut host = joining(&["change", "polsh"]);
            let warned = support::warned(&mut host);
            let answer = propose(&mut host, None, None).await.unwrap();
            assert_eq!(answer.json["proposals"][0]["added"], 1);
            let line = format!("Not known whether the kind polsh lands in {ROLLWAY}: flume holds no kind polsh for {ROLLWAY}");
            assert_eq!(answer.json["kinds_not_read"], json!([line]));
            assert_eq!(*warned.borrow(), format!("{line}\n"));
        });
    }
}

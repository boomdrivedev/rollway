//! `rollway plan`: the drive's plan at a glance for a person ([`glance`]),
//! and whole for a program as JSON: each repository's line of open bolts,
//! each with its owner and its units, the units with no bolt, and the bolts
//! that merged last, as the host's copy holds them, then each act on no
//! proposal that the store passed over. A unit takes its bolt's owner, and
//! Rollway records no owner of a unit with no bolt
//! (work-takes-the-owner-of-the-intent-it-comes-from;
//! an-item-has-one-owner-or-none). Each bolt has its promotion policy,
//! `auto`, `manual` or its branch's, and the artifact of its newest
//! approval with each approver of that artifact: the head that an approval
//! names is the one that lands
//! (a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed;
//! an-approval-lets-through-only-the-artifact-it-names;
//! each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows).
//!
//! Each unit and each bolt has what it waits for and since when, and those that
//! have waited for over ten minutes stand together, the longest first
//! (each-wait-names-whom-or-what-it-waits-on). The store gives a part of these
//! waits. On a drive with no cloud, flume and sluice give the others, with where
//! each started unit and the merge of each bolt whose units have ended stand, or
//! that this is not known ([`super::standing_now`]). A place that a role
//! holds back asks nothing, and the plan says who holds it, until when and why.
//! flume's record of a
//! unit's launch gives the priority that the unit was launched with. Where
//! approved work is left there and nothing runs it, that is the first of what
//! waits for the person ([`super::idle`]).

use std::collections::{BTreeMap, BTreeSet};

use rollway_rules::records::{Places, Started};
use rollway_rules::{Bolt, OwnerSource, Part, Plan, Policy, Standing, Unit, UnitState, Wait};
use serde_json::{json, Value};
use weir_resident::children::Run;

use self::glance::{Given, Glance};
use super::amendments::{self, Known};
use super::follow::{Change, What, SLOW_WORK};
use super::idle::Idle;
use super::run::LANDED;
use super::standing_now::{self, Read, StandingNow};
use super::{next_command, Answer, Host, Outcome, Refused};
use crate::flume;
use crate::new_work;
use crate::passed;
use crate::store::drive_store::MergedBolt;
use crate::store::tables::{ApprovalColumns, PassedOver};

pub(super) mod glance;

/// How many of the bolts of a repository that merged the plan's JSON gives, the
/// newest.
const MERGED: usize = 5;

/// The plan of the host's store. For a person it is one page: how much is
/// done, what waits for them, and each repository's units ([`glance`]), or
/// the done units alone where `is_done`. Its JSON gives each repository with
/// an open bolt, a unit with no bolt in work or a merged bolt, the one whose open
/// work was approved first before the others; its open bolts in the
/// order of its line, each with its policy, its approved artifact and its
/// units; its queued and started units with no bolt; and then each act on no
/// proposal that the store passed over, in the store's order.
pub async fn plan(host: &mut Host, is_done: bool) -> Outcome {
    let (standing, approvals, merged, held, starts, client) = host
        .store
        .reading(|reading| {
            Ok((
                reading.standing()?,
                reading.approvals()?,
                reading.merged()?,
                Read::of(reading)?,
                reading.starts()?,
                reading.client().to_owned(),
            ))
        })
        .await
        .map_err(Refused::Words)?;
    let known = amendments::known(host, &standing).await?;
    let standing = &known.standing;
    let idle = Idle::of(host, standing);
    let has_no_cloud = idle.is_some();
    let now = standing_now::gathered(host, standing, &held);
    let (stands, over) = (&now.stands, &held.over);
    let glance = Glance::of(&Given {
        standing,
        merged: &merged,
        landed: &held.landed,
        stands,
        waits: &now.waits,
        now: host.now(),
        over,
        is_slow: now.is_slow,
        idle: idle.as_ref().and_then(|idle| idle.words(host)),
        held_back: idle.as_ref().and_then(|idle| idle.held_back(host)),
        joins: new_work::of_drive(&standing.new_work, host.now()),
        is_cloud: host.store.syncing().is_some(),
        on_drive: &|command| next_command(host, command),
    });
    let page = if is_done {
        glance.done_page()
    } else {
        glance.page(&host.look)
    };
    let mut json = as_json(&known, &approvals, &merged, &now, over, &client);
    json["long_waits"] = now.long_json(&standing.plan, host.now().at);
    if now.is_slow {
        json["slow"] = json!(SLOW_WORK);
    }
    let drive = has_no_cloud.then(|| host.store.drive().as_str());
    prioritized(&mut json, &*host.run, drive, &starts);
    json["run"] = idle.map_or(Value::Null, |idle| idle.json());
    json["new_work"] = new_work_json(host, standing);
    Ok(Answer::new(page, json))
}

/// Whether new work may start in the drive of `host`, whose plan is `standing`, as JSON:
/// null on a drive with the cloud, whose broker starts its work.
pub(super) fn new_work_json(host: &Host, standing: &Standing) -> Value {
    match host.store.syncing() {
        Some(_) => Value::Null,
        None => new_work::json(&standing.new_work),
    }
}

/// Gives each unit of the plan `plan`, an answer's JSON, as `priority` the
/// one that it was launched with, by its start in `starts`, or null where it
/// has none. flume's store is read from its start, since a start names no
/// number there. Where it does not read, each unit that
/// was launched says why as `priority_unread`. `drive` is none on a drive
/// with the cloud, whose launches this host's flume need not hold.
fn prioritized(
    plan: &mut Value,
    run: &dyn Run,
    drive: Option<&str>,
    starts: &BTreeMap<String, Started>,
) {
    let mut units: Vec<&mut Value> = Vec::new();
    for repository in plan["repositories"].as_array_mut().into_iter().flatten() {
        let Some(repository) = repository.as_object_mut() else {
            continue;
        };
        for (key, held) in repository {
            let held = held.as_array_mut().into_iter().flatten();
            match key.as_str() {
                "bolts" | "merged" => units.extend(
                    held.filter_map(|bolt| bolt.get_mut("units")?.as_array_mut())
                        .flatten(),
                ),
                "no_bolt" => units.extend(held),
                _ => {}
            }
        }
    }
    let start = |unit: &Value| starts.get(unit["id"].as_str()?);
    let is_any = units.iter().any(|unit| start(unit).is_some());
    let read = drive.filter(|_| is_any).map(|drive| {
        let mut places = Places::default();
        places.take(&flume::launches(run, drive, 0)?.records);
        Ok::<Places, String>(places)
    });
    for unit in units {
        let started = start(unit);
        unit["priority"] = Value::Null;
        match (&read, started) {
            (Some(Ok(places)), Some(started)) => {
                unit["priority"] = json!(places.priority_of(started));
            }
            (Some(Err(why)), Some(_)) => unit["priority_unread"] = json!(why),
            _ => {}
        }
    }
}

/// `said` of a unit as the two fields of its JSON: what its agent `asks`,
/// and the `hold` on it or null, which is no question.
pub(super) fn asks_and_hold<'a>(said: impl Iterator<Item = &'a Change>) -> (Value, Value) {
    let (held, asks): (Vec<_>, Vec<_>) = said.partition(|change| change.change == What::Held);
    (json!(asks), json!(held.first()))
}

/// The owner of the bolt `bolt` that `standing` holds, as JSON: the
/// member, or null for none, where it came from and its intent; null where
/// Rollway recorded no owner of the bolt.
pub(crate) fn owner_json(standing: &Standing, bolt: &str) -> Value {
    standing.owner(bolt).map_or(Value::Null, |owner| {
        json!({
            "member": owner.owner,
            "from": owner.from,
            "intent": owner.intent,
        })
    })
}

/// The owner of the bolt `bolt` of `repository` that `standing` holds, in
/// words, as the line under the bolt gives it.
pub(crate) fn owner_words(standing: &Standing, bolt: &str, repository: &str) -> String {
    let Some(owner) = standing.owner(bolt) else {
        return "owner: Rollway recorded none".to_owned();
    };
    let intent = owner.intent.as_deref().unwrap_or("its intent");
    let serves = |part: &Part| !part.intents.is_empty() && part.bolts.iter().any(|id| id == bolt);
    let mut sets = standing.proposals.iter().flat_map(|each| &each.parts);
    match (&owner.owner, owner.from) {
        (Some(member), OwnerSource::Drive) => {
            format!("owner: {member}, the drive's member for {repository}")
        }
        (Some(member), OwnerSource::Intent) => format!("owner: {member}, the owner of {intent}"),
        (Some(member), OwnerSource::Plan) => format!("owner: {member}, named by the plan"),
        (None, OwnerSource::Drive) => {
            format!("owner: none, as the drive's choice for {repository}")
        }
        (None, OwnerSource::Intent) if owner.intent.is_some() => {
            format!("owner: none, as {intent} names none")
        }
        (None, OwnerSource::Intent) if sets.any(|set| set.parts.iter().any(serves)) => {
            "owner: none, as its intents have no one owner".to_owned()
        }
        (None, OwnerSource::Intent) => "owner: none, as its work comes from no intent".to_owned(),
        (None, OwnerSource::Plan) => "owner: none, as the plan named none".to_owned(),
        (_, OwnerSource::Left) => "owner: none, as its owner left the account".to_owned(),
    }
}

/// The plan of `known` as JSON, with each bolt's owner and its approvals
/// of `approvals`, each bolt that merged by `merged`, what flume says of an
/// open bolt's merge and of a unit, and what each waits for, by `now`, and the acts of `over` on no
/// proposal, as read by the copy whose client id is `client`.
fn as_json(
    known: &Known,
    approvals: &[ApprovalColumns],
    merged: &[MergedBolt],
    now: &StandingNow,
    over: &[PassedOver],
    client: &str,
) -> Value {
    let standing = &known.standing;
    let plan = &standing.plan;
    let unit_json = |unit: &Unit, owner: &Value, said: &[Change]| {
        let mut json = unit_json(plan, unit, owner, said);
        json["waits_for_planning"] = json!(standing.waits_for_planning(unit));
        json["waits_for_join"] = json!(known.waits_for_join(unit));
        json["rules_unread"] = json!(known.rules_unread(unit));
        now.tell(&unit.id, &mut json);
        json
    };
    let mut repositories: BTreeSet<&str> = plan
        .lines
        .iter()
        .filter(|(_, line)| !line.is_empty())
        .map(|(repository, _)| repository.as_str())
        .collect();
    repositories.extend(
        with_no_bolt(plan, None)
            .into_iter()
            .map(|unit| unit.repository.as_str()),
    );
    let merged_of = |repository: &str| {
        let newest = merged.iter().rev();
        let named = newest.filter_map(|merge| Some((plan.bolt(&merge.bolt)?, merge)));
        let named = named.filter(|(bolt, _)| bolt.repository == repository);
        let named = named.map(|(bolt, merge)| (bolt, merge, left_in(plan, &bolt.bolt)));
        named
            .enumerate()
            .filter(|(at, (_, _, left))| *at < MERGED || !left.is_empty())
            .map(|(_, merged)| merged)
            .collect::<Vec<_>>()
    };
    let bolts = merged.iter().filter_map(|merge| plan.bolt(&merge.bolt));
    repositories.extend(bolts.map(|bolt| bolt.repository.as_str()));
    let changes_of = |id: &str| now.stands.get(id).map_or(&[][..], |stands| &stands.said);
    let said_of = |id: &str| -> Vec<Value> {
        let said = changes_of(id).iter();
        said.map(|change| json!(change)).collect()
    };
    let mut listed = Vec::new();
    for repository in standing.repositories_in_order(&repositories) {
        let mut bolts = Vec::new();
        for bolt in line(plan, repository) {
            let units = units_of(plan, &bolt.bolt);
            let approved = approved(approvals, &bolt.bolt);
            let owner = owner_json(standing, &bolt.bolt);
            let mut json = json!({
                "bolt": bolt.bolt,
                "name": bolt.name,
                "goal": bolt.goal,
                "policy": bolt.policy,
                "approved": approved.map(|(artifact, of)| json!({
                    "artifact": artifact,
                    "approvers": of
                        .iter()
                        .map(|each| json!({"approver": each.approver, "at": each.at}))
                        .collect::<Vec<_>>(),
                })),
                "owner": owner,
                "merge": said_of(&bolt.bolt),
                "units": units
                    .iter()
                    .map(|unit| unit_json(unit, &owner, changes_of(&unit.id)))
                    .collect::<Vec<_>>(),
            });
            now.tell(&bolt.bolt, &mut json);
            bolts.push(json);
        }
        let no_bolt = with_no_bolt(plan, Some(repository));
        let merged = merged_of(repository);
        listed.push(json!({
            "repository": repository,
            "bolts": bolts,
            "merged": merged
                .iter()
                .map(|(bolt, merge, left)| json!({
                    "bolt": bolt.bolt,
                    "name": bolt.name,
                    "goal": bolt.goal,
                    "branch": merge.branch,
                    "commit": merge.revision,
                    "at": merge.at,
                    "units": left
                        .iter()
                        .map(|unit| {
                            let mut unit =
                                unit_json(unit, &owner_json(standing, &bolt.bolt), changes_of(&unit.id));
                            unit["why"] = json!(LANDED);
                            unit
                        })
                        .collect::<Vec<_>>(),
                }))
                .collect::<Vec<_>>(),
            "no_bolt": no_bolt
                .iter()
                .map(|unit| unit_json(unit, &Value::Null, changes_of(&unit.id)))
                .collect::<Vec<_>>(),
        }));
    }
    let section = passed::section(
        over.iter().filter(|act| !passed::on_a_proposal(act)),
        Some(plan),
        client,
    );
    json!({ "repositories": listed, "passed_over": section.json })
}

/// A bolt's promotion policy, in words: `auto`, `manual`, or its branch's
/// where no act set one.
pub(super) fn policy_words(bolt: &Bolt) -> &'static str {
    match bolt.policy {
        Some(Policy::Auto) => "auto",
        Some(Policy::Manual) => "manual",
        None => "the branch's policy",
    }
}

/// The artifact of the newest approval of `bolt`, with each approval of
/// that artifact in the store's order; none where no approval names the
/// bolt.
pub(super) fn approved<'a>(
    approvals: &'a [ApprovalColumns],
    bolt: &str,
) -> Option<(String, Vec<&'a ApprovalColumns>)> {
    let of: Vec<&ApprovalColumns> = approvals.iter().filter(|each| each.bolt == bolt).collect();
    let newest = of.iter().max_by_key(|each| each.number)?.artifact.clone();
    let mut named: Vec<&ApprovalColumns> = of
        .into_iter()
        .filter(|each| each.artifact == newest)
        .collect();
    named.sort_by_key(|each| each.number);
    Some((newest, named))
}

/// The open bolts of `repository`, in the order of its line.
fn line<'a>(plan: &'a Plan, repository: &str) -> Vec<&'a rollway_rules::Bolt> {
    plan.lines
        .get(repository)
        .map(|line| line.iter().filter_map(|id| plan.bolt(id)).collect())
        .unwrap_or_default()
}

/// The units of the bolt `bolt`, in the plan's order.
fn units_of<'a>(plan: &'a Plan, bolt: &str) -> Vec<&'a Unit> {
    plan.units
        .iter()
        .filter(|unit| unit.bolt.as_deref() == Some(bolt))
        .collect()
}

/// The queued units that the merged bolt `bolt` landed without.
fn left_in<'a>(plan: &'a Plan, bolt: &str) -> Vec<&'a Unit> {
    let mut units = units_of(plan, bolt);
    units.retain(|unit| unit.state == UnitState::Queued);
    units
}

/// The units in work with no bolt of `repository`, or of every
/// repository, in the plan's order.
fn with_no_bolt<'a>(plan: &'a Plan, repository: Option<&str>) -> Vec<&'a Unit> {
    plan.units
        .iter()
        .filter(|unit| {
            unit.bolt.is_none()
                && unit.in_work()
                && repository.is_none_or(|repository| unit.repository == repository)
        })
        .collect()
}

/// A unit's state, in words.
pub(crate) fn state_words(state: UnitState) -> &'static str {
    match state {
        UnitState::Queued => "queued",
        UnitState::Started => "started",
        UnitState::CameBack => "came back",
        UnitState::Merged => "merged",
        UnitState::Dropped => "dropped",
    }
}

/// The waits of a unit, in words: `waits for` and their names; none where
/// it waits for none.
pub(crate) fn waits_words(names: &[String]) -> String {
    if names.is_empty() {
        String::new()
    } else {
        format!("waits for {}", names.join(", "))
    }
}

/// The name of the unit whose id is `id`, as `plan` holds it, else its id.
pub(crate) fn name_in(plan: &Plan, id: &str) -> String {
    plan.unit(id)
        .map_or_else(|| id.to_owned(), |unit| unit.name.clone())
}

/// `wait` as JSON: the id and the `name` of the unit that it waits for, and
/// `on`, where the unit's work must run, only where it names that.
pub(crate) fn wait_json(wait: &Wait, name: &str) -> Value {
    let mut value = json!({"id": wait.unit(), "name": name});
    if let Some(place) = wait.place_words() {
        value["on"] = json!(place);
    }
    value
}

/// A unit of `plan` as JSON, each unit that it waits for by its id and its
/// name, with `owner`, its bolt's, or null where it has no bolt, and what was
/// `said` of it: `asks`, what its agent waits for from a person, and `hold`.
fn unit_json(plan: &Plan, unit: &Unit, owner: &Value, said: &[Change]) -> Value {
    let (asks, hold) = asks_and_hold(said.iter());
    let waits: Vec<Value> = unit
        .waits
        .iter()
        .map(|wait| wait_json(wait, &name_in(plan, wait.unit())))
        .collect();
    json!({
        "id": unit.id,
        "name": unit.name,
        "kind": unit.kind,
        "words": unit.words,
        "points": unit.points,
        "state": state_words(unit.state),
        "claims": unit.claims,
        "waits": waits,
        "asks": asks,
        "hold": hold,
        "owner": owner,
    })
}

#[cfg(test)]
mod tests {
    use rollway_rules::act::WorkType;
    use rollway_rules::{launch_id, NewWork};
    use serde_json::json;
    use weir_resident::kit::{self, Setup};

    use super::*;
    use crate::background::Lines;
    use crate::commands::follow::world::{in_line, works, Step, World, FIX};
    use crate::commands::follow::{Change, Hold, What};
    use crate::commands::record::{Asks, Works};
    use crate::commands::run::scripts::{launch_of_bolt, starts_bolt};
    use crate::commands::show::show;
    use crate::commands::status::status;
    use crate::commands::support::{self, id, made_bolt, no_bolt, unit, AT, OTHER, ROLLWAY};
    use crate::commands::{moment, printed};
    use crate::resident::note::Note;

    /// A member, by their id.
    const ADA: &str = "mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40";
    /// An intent, by its version.
    const INTENT: &str = "rollways-work-has-one-owner@3c1d9e0a7b52";

    /// Work of a repository that the alphabet gives last, approved before
    /// earlier drafted work of another: read back from the store, the plan
    /// gives its repository first, and the status its unit.
    #[test]
    fn the_repository_approved_first_stands_first() {
        const FLUME: &str = "boomdrivedev/flume";
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (drafted_first, approved_first) = (id(0xa1), id(0xa2));
            let mut theirs = no_bolt(&id(0xc1), "of-flume");
            theirs["repository"] = json!(FLUME);
            support::made(&host, &drafted_first, &[], &[theirs]).await;
            let ours = no_bolt(&id(0xc2), "of-rollway");
            support::approved(&host, approved_first, &[], &[ours]).await;
            let yes = support::yes_of(&host, &drafted_first, &support::a_key()).await;
            support::write(&host, "v1.ProposalAnswered", yes).await;

            let (standing, _) = host.store.read().await.unwrap();
            let units = standing.plan.units.iter();
            let entered: Vec<u64> = units.map(|unit| unit.entered_event).collect();
            assert_eq!(entered, [4, 3]);
            let answer = plan(&mut host, false).await.unwrap();
            let listed = answer.json["repositories"].as_array().unwrap().iter();
            let listed: Vec<&Value> = listed.map(|each| &each["repository"]).collect();
            assert_eq!(listed, [ROLLWAY, FLUME]);
            let text = answer.text();
            assert!(
                text.contains("rollway next of rollway next flume next of flume next"),
                "{text}"
            );
            let status = crate::commands::status::status(&mut host).await.unwrap();
            let queued = status.json["queued"].as_array().unwrap().iter();
            let queued: Vec<&Value> = queued.map(|each| &each["name"]).collect();
            assert_eq!(queued, ["of-rollway", "of-flume"]);
        });
    }

    /// The arguments of `v1.BoltOwnerSet` of the bolt `bolt` named `name` of
    /// `ROLLWAY`: `owner`, from `from`, naming `intent`.
    fn bolt_owned(
        bolt: &str,
        name: &str,
        owner: Option<&str>,
        from: &str,
        intent: Option<&str>,
    ) -> Value {
        json!({
            "bolt": bolt,
            "repository": ROLLWAY,
            "branch": format!("bolt/{name}"),
            "owner": owner,
            "from": from,
            "intent": intent,
            "at": AT,
        })
    }

    /// The plan of three queued units, on a drive that joins a cloud: `tidy`, which waits
    /// for nothing else, `next`, which waits for it, and `ruled`, a rule of which changed.
    async fn three_queued(kit: &kit::Kit) -> Host {
        let mut host = support::host(kit, "");
        let world = World::default();
        let (rule, _) = support::CLAIM.split_once('@').unwrap();
        world.0.lock().unwrap().in_force = vec![format!("{rule}@222222222222")];
        host.run = Box::new(world);
        let mut units = [
            no_bolt(&id(0xc1), "tidy"),
            unit(&id(0xc2), None, "next", &[&id(0xc1)]),
            no_bolt(&id(0xc3), "ruled"),
        ];
        for unit in &mut units[..2] {
            unit["claims"] = json!([]);
        }
        units[2]["claims"] = json!([support::CLAIM]);
        support::approved(&host, id(0xa1), &[], &units).await;
        support::new_work(&mut host, support::joining());
        host
    }

    /// Of three queued units the one with its turn waits for the join, and each other
    /// says what it waits for first. Nothing of them waits for a run.
    #[test]
    fn one_unit_of_three_waits_for_a_join() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = three_queued(&kit).await;
            let says = "This drive is joining a cloud since 8:15 AM UTC. \
                        What has started goes on, and nothing new starts here.";
            let shown = plan(&mut host, false).await.unwrap();
            let text = shown.text();
            let first = format!("Your plan 3 to come {says}");
            assert!(text.starts_with(&first), "{text}");
            for line in [
                "tidy waits for this drive to join a cloud",
                "next after tidy",
                "ruled waits for planning: a rule of it changed",
            ] {
                assert!(text.contains(line), "{line}: {text}");
            }
            assert_eq!(text.matches("join a cloud").count(), 1, "{text}");
            assert!(!text.contains("Nothing runs on this drive"), "{text}");
            assert!(!text.contains("waits on you"), "{text}");
            assert_eq!(shown.json["run"]["with_turn"], 0);
            let units = shown.json["repositories"][0]["no_bolt"].as_array();
            let units = units.unwrap().iter();
            let waits: Vec<_> = units.map(|unit| &unit["waits_for_join"]).collect();
            assert_eq!(waits, [&json!(true), &json!(false), &json!(false)]);

            let done = plan(&mut host, true).await.unwrap().text();
            assert!(done.contains(says), "{done}");
        });
    }

    /// Each of the four answers in the JSON of the plan and of the status, and the line
    /// of each.
    #[test]
    fn the_answer_by_which_a_unit_waits_for_a_join() {
        let of = |starts: bool, since: Value, why: Value| json!({"starts": starts, "joining_since_at": since, "why": why});
        let cases = [
            (NewWork::Starts, of(true, json!(null), json!(null)), None),
            (
                support::joining_since(support::JOINED_BEFORE),
                of(false, json!(support::JOINED_BEFORE), json!(null)),
                Some("This drive is joining a cloud since 8:15 AM UTC on 10 December. "),
            ),
            (
                support::not_known(),
                of(false, json!(null), json!("host.toml does not read")),
                Some("What has started goes on, and nothing new starts here: it is not known"),
            ),
        ];
        kit::run(Setup::default(), move |kit| async move {
            let mut host = support::host(&kit, "");
            for (new_work, expected, line) in cases {
                let is_held = new_work != NewWork::Starts;
                support::new_work(&mut host, new_work);
                for shown in [
                    plan(&mut host, false).await.unwrap(),
                    status(&mut host).await.unwrap(),
                ] {
                    assert_eq!(shown.json["new_work"], expected);
                    let text = shown.text();
                    assert_eq!(text.contains("joining a cloud"), is_held, "{text}");
                    assert!(line.is_none_or(|line| text.contains(line)), "{text}");
                }
            }
            support::with_a_silent_cloud(&kit, &mut host);
            support::new_work(&mut host, support::joining());
            for shown in [
                plan(&mut host, false).await.unwrap(),
                status(&mut host).await.unwrap(),
            ] {
                assert_eq!(shown.json.get("new_work"), Some(&json!(null)));
                assert!(!shown.text().contains("joining a cloud"));
            }
        });
    }

    /// The repository's line holds the open bolts A and B in that order,
    /// though B's id comes first, A owned by a member as the drive's
    /// member for the repository, and a unit of it with no bolt is queued:
    /// the JSON gives A with its owner, then B with no owner recorded, each
    /// with its units, and the unit under the repository's units with no
    /// bolt; and the text gives each unit by its title, those that have their
    /// turn first.
    #[test]
    fn two_open_bolts_and_a_unit_with_no_bolt() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (a, b) = (id(0xbb), id(0xba));
            let (first, second, third, task) = (id(0xc1), id(0xc2), id(0xc3), id(0xc4));
            support::approved(
                &host,
                id(0xa1),
                &[made_bolt(&a, "bolt-a"), made_bolt(&b, "bolt-b")],
                &[
                    unit(&first, Some(&a), "first", &[]),
                    unit(&second, Some(&a), "second", &[&first]),
                    unit(&third, Some(&b), "third", &[]),
                    no_bolt(&task, "tidy-up"),
                ],
            )
            .await;
            let moved = json!({
                "bolt": a,
                "to": {"at": "first"},
                "place": null,
                "signature": support::SIGNATURE,
                "at": AT,
            });
            support::write(&host, "v1.BoltMoved", moved).await;
            let owned = bolt_owned(&a, "bolt-a", Some(ADA), "drive", None);
            support::write(&host, "v1.BoltOwnerSet", owned).await;

            let answer = plan(&mut host, false).await.unwrap();
            assert_eq!(
                answer.text(),
                "Your plan 4 to come waits for you 1 waits on you \
                 Nothing runs on this drive, and 3 units wait for it rollway host \
                 Waits for over ten minutes \
                 next first since 9:00 AM UTC on 10 December, for a run \
                 next second since 9:00 AM UTC on 10 December, for first \
                 next third since 9:00 AM UTC on 10 December, for a run \
                 next tidy up since 9:00 AM UTC on 10 December, for a run \
                 rollway next first next next third next next tidy up next \
                 next second after first One unit: rollway show <name>"
            );
            let repository = &answer.json["repositories"][0];
            assert_eq!(repository["bolts"][0]["name"], "bolt-a");
            assert_eq!(
                repository["bolts"][0]["owner"],
                json!({"member": ADA, "from": "drive", "intent": null})
            );
            assert_eq!(repository["bolts"][1]["name"], "bolt-b");
            assert_eq!(repository["bolts"][1]["owner"], Value::Null);
            assert_eq!(repository["no_bolt"][0]["name"], "tidy-up");
            assert_eq!(repository["no_bolt"][0]["owner"], Value::Null);
        });
    }

    /// `rollway --json plan` of a plan with one open bolt, with no policy,
    /// no approval and no owner that Rollway recorded, exits 0, and standard
    /// output holds one JSON value that names the bolt, its `policy`,
    /// `approved` and `owner` null, and no owner for its unit.
    #[test]
    fn the_plan_as_json() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (bolt, first) = (id(0xb1), id(0xc1));
            support::approved(
                &host,
                id(0xa1),
                &[made_bolt(&bolt, "the-bolt")],
                &[unit(&first, Some(&bolt), "first", &[])],
            )
            .await;
            let printed = printed(&plan(&mut host, false).await, true);
            assert_eq!(printed.exit, 0);
            assert_eq!(printed.stderr, "");
            let value: Value = serde_json::from_str(&printed.stdout()).unwrap();
            let wait = json!({"waits_on": {"kind": "run"}, "since_at": AT});
            assert_eq!(
                value,
                json!({"repositories": [{
                    "repository": ROLLWAY,
                    "bolts": [{
                        "bolt": bolt,
                        "name": "the-bolt",
                        "goal": "The goal of the-bolt.",
                        "policy": null,
                        "approved": null,
                        "owner": null,
                        "merge": [],
                        "wait": null,
                        "not_known": null,
                            "units": [{
                            "id": first,
                            "name": "first",
                            "kind": "change",
                            "words": "The words of first.",
                            "points": 3,
                            "state": "queued",
                            "claims": [support::CLAIM],
                            "waits": [],
                            "waits_for_planning": false,
                            "waits_for_join": false,
                            "rules_unread": null,
                            "asks": [],
                            "hold": null,
                            "owner": null,
                            "wait": wait,
                            "not_known": null,
                            "priority": null,
                        }],
                    }],
                    "merged": [],
                        "no_bolt": [],
                }], "long_waits": [{
                    "work": "unit",
                    "id": first,
                    "repository": ROLLWAY,
                    "name": "first",
                    "title": "first",
                    "waits_on": {"kind": "run"},
                    "since_at": AT,
                }], "passed_over": [], "run": idle([1, 0, 0]), "new_work": starts()})
            );
        });
    }

    /// The open bolt `the-bolt` set manual by a member here, then by the member
    /// `m2` on another host's copy, as a sync leaves it: the text gives,
    /// after the repositories, the bolt by its goal with the rule's words and
    /// no id; and the JSON's `passed_over` gives the second policy's number,
    /// its event, `m2`, the other copy's client id, `bolt-manual` and its
    /// words, marked as no act of this host.
    #[test]
    fn a_policy_passed_over_that_another_host_took() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let bolt = id(0xb1);
            support::approved(
                &host,
                id(0xa1),
                &[made_bolt(&bolt, "the-bolt")],
                &[unit(&id(0xc1), Some(&bolt), "first", &[])],
            )
            .await;
            let policy = |by: &str| json!({"bolt": bolt, "policy": "manual", "by": by, "at": AT});
            support::write(&host, "v1.BoltPolicySet", policy("m1")).await;
            support::commit_on(&kit, OTHER, "v1.BoltPolicySet", policy("m2")).await;

            let answer = plan(&mut host, false).await.unwrap();
            let words =
                format!("bolt {bolt} (the-bolt) is manual, and a manual bolt keeps its policy");
            let over = "Passed over The goal of the-bolt: bolt the-bolt is manual, \
                        and a manual bolt keeps its policy \
                        Who took each, and where: rollway --json plan";
            assert!(answer.text().contains(over), "{}", answer.text());
            assert!(!answer.text().contains(&bolt), "{}", answer.text());
            let printed = printed(&plan(&mut host, false).await, true);
            assert_eq!(printed.exit, 0);
            let value: Value = serde_json::from_str(&printed.stdout()).unwrap();
            assert_eq!(
                value["passed_over"],
                json!([{
                    "number": 4,
                    "event": "v1.BoltPolicySet",
                    "proposal": null,
                    "bolt": bolt,
                    "unit": null,
                    "place": null,
                    "member": "m2",
                    "key": null,
                    "client": OTHER,
                    "this_host": false,
                    "rule": "bolt-manual",
                    "words": words,
                }])
            );
        });
    }

    /// The store passed over a policy of an open bolt and a proposal made for
    /// a repository that a waiting proposal covers: the plan gives the policy
    /// among its acts passed over, naming the bolt by its goal, and nothing
    /// of the proposal.
    #[test]
    fn a_policy_and_a_proposal_passed_over() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let bolt = id(0xb1);
            support::approved(
                &host,
                id(0xa1),
                &[made_bolt(&bolt, "the-bolt")],
                &[unit(&id(0xc1), Some(&bolt), "first", &[])],
            )
            .await;
            let waits = id(0xa2);
            support::made(&host, &waits, &[made_bolt(&id(0xb2), "the-next-bolt")], &[]).await;
            let never = support::proposal_made(&id(0xa3), &[made_bolt(&id(0xb3), "another")], &[]);
            support::commit(&kit, "v1.ProposalMade", never).await;
            let policy = |by: &str| json!({"bolt": bolt, "policy": "manual", "by": by, "at": AT});
            support::write(&host, "v1.BoltPolicySet", policy("m1")).await;
            support::commit_on(&kit, OTHER, "v1.BoltPolicySet", policy("m2")).await;

            let answer = plan(&mut host, false).await.unwrap();
            let over = answer.json["passed_over"].as_array().unwrap();
            assert_eq!(over.len(), 1, "{over:?}");
            assert_eq!(over[0]["event"], "v1.BoltPolicySet");
            assert_eq!(over[0]["number"], 6);
            let end = "Passed over The goal of the-bolt: bolt the-bolt is manual, \
                       and a manual bolt keeps its policy \
                       Who took each, and where: rollway --json plan \
                       One unit: rollway show <name>";
            assert!(answer.text().ends_with(end), "{}", answer.text());
            for no in ["v1.ProposalMade", "another", &id(0xa3)] {
                assert!(!answer.text().contains(no), "{no}: {}", answer.text());
            }
        });
    }

    /// A plan read, as text and with `--json`, from a store that passed
    /// over no event: the text gives no act passed over, and the JSON's
    /// `passed_over` is empty.
    #[test]
    fn no_act_passed_over() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let bolt = id(0xb1);
            support::approved(
                &host,
                id(0xa1),
                &[made_bolt(&bolt, "the-bolt")],
                &[unit(&id(0xc1), Some(&bolt), "first", &[])],
            )
            .await;
            let answer = plan(&mut host, false).await.unwrap();
            assert!(!answer.text().contains("Passed over"), "{}", answer.text());
            let printed = printed(&plan(&mut host, false).await, true);
            let value: Value = serde_json::from_str(&printed.stdout()).unwrap();
            assert_eq!(value["passed_over"], json!([]));
        });
    }

    /// The open bolt A is manual and approved at one head by `member-7f3a`,
    /// then at the same head by `member-91c2`, and the open bolt B has no
    /// policy: the JSON gives A's `policy` `manual` and `approved` with the full artifact and both approvers,
    /// and B's `policy` and `approved` null.
    #[test]
    fn a_manual_bolt_approved_at_its_head() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (a, b) = (id(0xb1), id(0xb2));
            let head = "4e1f0a29c0de4e1f0a29c0de4e1f0a29c0de4e1f";
            support::approved(
                &host,
                id(0xa1),
                &[made_bolt(&a, "bolt-a"), made_bolt(&b, "bolt-b")],
                &[
                    unit(&id(0xc1), Some(&a), "first", &[]),
                    unit(&id(0xc2), Some(&b), "second", &[]),
                ],
            )
            .await;
            support::write(
                &host,
                "v1.BoltPolicySet",
                json!({"bolt": a, "policy": "manual", "by": "member-7f3a", "at": AT}),
            )
            .await;
            let times = ["2026-12-12T09:30:00Z", "2026-12-12T09:40:00Z"];
            for (approver, at) in ["member-7f3a", "member-91c2"].into_iter().zip(times) {
                support::write(
                    &host,
                    "v1.BoltApproved",
                    json!({
                        "bolt": a,
                        "artifact": head,
                        "approver": approver,
                        "at": at,
                        "signature": support::SIGNATURE,
                    }),
                )
                .await;
            }

            let printed = printed(&plan(&mut host, false).await, true);
            let value: Value = serde_json::from_str(&printed.stdout()).unwrap();
            let bolts = &value["repositories"][0]["bolts"];
            assert_eq!(bolts[0]["policy"], "manual");
            assert_eq!(
                bolts[0]["approved"],
                json!({
                    "artifact": head,
                    "approvers": [
                        {"approver": "member-7f3a", "at": times[0]},
                        {"approver": "member-91c2", "at": times[1]},
                    ],
                })
            );
            assert_eq!(bolts[1]["policy"], Value::Null);
            assert_eq!(bolts[1]["approved"], Value::Null);
        });
    }

    /// `rollway --json plan`, where an open bolt's owner is a member from
    /// `intent`, naming the intent: the bolt gives the member, `intent` and
    /// the intent as its owner, and each of its units the same owner.
    #[test]
    fn a_bolt_that_a_member_owns() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (bolt, first, second) = (id(0xb1), id(0xc1), id(0xc2));
            support::approved(
                &host,
                id(0xa1),
                &[made_bolt(&bolt, "the-bolt")],
                &[
                    unit(&first, Some(&bolt), "first", &[]),
                    unit(&second, Some(&bolt), "second", &[]),
                ],
            )
            .await;
            let owned = bolt_owned(&bolt, "the-bolt", Some(ADA), "intent", Some(INTENT));
            support::write(&host, "v1.BoltOwnerSet", owned).await;

            let printed = printed(&plan(&mut host, false).await, true);
            assert_eq!(printed.exit, 0, "{printed:?}");
            let value: Value = serde_json::from_str(&printed.stdout()).unwrap();
            let owner = json!({"member": ADA, "from": "intent", "intent": INTENT});
            let drawn = &value["repositories"][0]["bolts"][0];
            assert_eq!(drawn["owner"], owner);
            let units = drawn["units"].as_array().unwrap();
            assert_eq!(units.len(), 2);
            for unit in units {
                assert_eq!(unit["owner"], owner, "{unit}");
            }
        });
    }

    /// One open bolt has no owner, from the drive, and the standing holds no
    /// owner of another: `rollway show` of a unit of the first gives no owner,
    /// as the drive's choice for its repository, and of the second that
    /// Rollway recorded none; and the plan's text gives neither.
    #[test]
    fn a_bolt_with_no_owner_and_a_bolt_with_none_recorded() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (a, b) = (id(0xb1), id(0xb2));
            support::approved(
                &host,
                id(0xa1),
                &[made_bolt(&a, "bolt-a"), made_bolt(&b, "bolt-b")],
                &[
                    unit(&id(0xc1), Some(&a), "first", &[]),
                    unit(&id(0xc2), Some(&b), "second", &[]),
                ],
            )
            .await;
            let owned = bolt_owned(&a, "bolt-a", None, "drive", None);
            support::write(&host, "v1.BoltOwnerSet", owned).await;

            let answer = plan(&mut host, false).await.unwrap();
            for (unit, owner) in [
                (
                    "first",
                    format!("owner: none, as the drive's choice for {ROLLWAY}"),
                ),
                ("second", "owner: Rollway recorded none".to_owned()),
            ] {
                let shown = show(&mut host, Some(unit), false).await.unwrap();
                assert!(shown.text().contains(&owner), "{}", shown.text());
            }
            assert!(!answer.text().contains("owner"), "{}", answer.text());
            let bolts = &answer.json["repositories"][0]["bolts"];
            assert_eq!(
                bolts[0]["owner"],
                json!({"member": null, "from": "drive", "intent": null})
            );
            assert_eq!(bolts[1]["owner"], Value::Null);
        });
    }

    /// `rollway show` of a unit, then `rollway --json plan`, where its bolt's
    /// owner, a member from `intent`, left the account, so that a
    /// `v1.BoltOwnerRemoved` left it with no owner: the text gives the bolt no
    /// owner, as its owner left the account, and the JSON gives its owner's
    /// `member` null and `from` `left`.
    #[test]
    fn a_bolt_whose_owner_left() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let bolt = id(0xb1);
            support::approved(
                &host,
                id(0xa1),
                &[made_bolt(&bolt, "the-bolt")],
                &[unit(&id(0xc1), Some(&bolt), "first", &[])],
            )
            .await;
            let owned = bolt_owned(&bolt, "the-bolt", Some(ADA), "intent", Some(INTENT));
            support::write(&host, "v1.BoltOwnerSet", owned).await;
            let unowned = json!({
                "bolt": bolt,
                "repository": ROLLWAY,
                "branch": "bolt/the-bolt",
                "member": ADA,
                "entry": format!("sha256:{}", "4d".repeat(32)),
                "units": [{"unit": id(0xc1), "name": "first"}],
                "at": support::AT,
            });
            support::write(&host, "v1.BoltOwnerRemoved", unowned).await;

            let shown = show(&mut host, Some("first"), false).await.unwrap();
            let owner = "owner: none, as its owner left the account";
            assert!(shown.text().contains(owner), "{}", shown.text());
            let printed = printed(&plan(&mut host, false).await, true);
            assert_eq!(printed.exit, 0, "{printed:?}");
            let value: Value = serde_json::from_str(&printed.stdout()).unwrap();
            let owner = json!({"member": null, "from": "left", "intent": null});
            let drawn = &value["repositories"][0]["bolts"][0];
            assert_eq!(drawn["owner"], owner);
            assert_eq!(drawn["units"][0]["owner"], owner);
        });
    }

    #[test]
    fn an_empty_plan() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let answer = plan(&mut host, false).await.unwrap();
            assert_eq!(answer.text(), "Your plan Nothing is left to do.");
            let run = idle([0, 0, 0]);
            let plan = json!({
                "repositories": [], "long_waits": [], "passed_over": [], "run": run,
                "new_work": starts(),
            });
            assert_eq!(answer.json, plan);
        });
    }

    /// That nothing runs, where the plan of `host` gives it as the first of
    /// what waits for the person, and the plan's `run`. The plan warns of
    /// nothing beside its page.
    async fn first(host: &mut Host) -> (String, Value) {
        let warned = support::warned(host);
        let answer = plan(host, false).await.unwrap();
        assert_eq!(warned.take(), "");
        let text = answer.text();
        let first = text.split_once(" on you ").map_or("", |(_, first)| first);
        let said = first.split_once(" rollway host");
        let said = said.filter(|_| first.starts_with("Nothing runs"));
        let said = said.map_or("", |(said, _)| said).to_owned();
        (said, answer.json["run"].clone())
    }

    /// The `new_work` of a plan whose drive joins no cloud.
    fn starts() -> Value {
        json!({"starts": true, "joining_since_at": null, "why": null})
    }

    /// The `run` of a plan that nothing runs, of `left`: how many units have
    /// their turn, how many have started, and how many bolts are to merge.
    fn idle(left: [usize; 3]) -> Value {
        let is_left = left.iter().sum::<usize>() > 0;
        let next: &[&str] = if is_left { &["rollway host"] } else { &[] };
        json!({
            "at_work": false, "since_at": null, "with_turn": left[0], "started": left[1],
            "merges": left[2], "next": next, "resident": null,
        })
    }

    /// That nothing ever ran, and that `waits` for it.
    fn nothing(waits: &str) -> String {
        format!("Nothing runs on this drive, and {waits} for it")
    }

    /// Units that have their turn, with no run at work, with one, and on a
    /// drive with the cloud.
    #[test]
    fn nothing_runs_the_plan_of_queued_units() {
        for (count, words) in [(3, "3 units wait"), (1, "1 unit waits")] {
            kit::run(Setup::default(), move |kit| async move {
                let mut host = support::host(&kit, "");
                let units: Vec<Value> = (0..count)
                    .map(|n| no_bolt(&id(0xc1 + n), &format!("tidy-{n}")))
                    .collect();
                support::approved(&host, id(0xa1), &[], &units).await;
                let count = usize::from(count);
                assert_eq!(
                    first(&mut host).await,
                    (nothing(words), idle([count, 0, 0]))
                );

                let held = host.store.run().unwrap().take().await.unwrap();
                let run = json!({
                    "at_work": true, "since_at": null, "with_turn": count, "started": 0,
                    "merges": 0, "next": [], "resident": null,
                });
                assert_eq!(first(&mut host).await, (String::new(), run));
                drop(held);
                support::last_ran(&host, "2026-12-11T08:51:00Z");
                let (said, run) = first(&mut host).await;
                let since = "Nothing runs on this drive since 8:51 AM UTC, and ";
                assert_eq!(
                    said,
                    nothing(words).replace("Nothing runs on this drive, and ", since)
                );
                assert_eq!(run["since_at"], "2026-12-11T08:51:00Z");

                support::with_a_silent_cloud(&kit, &mut host);
                assert_eq!(first(&mut host).await, (String::new(), Value::Null));
            });
        }
    }

    /// Approved work with no run is not among what waits for the person where the
    /// resident goes on with it.
    #[test]
    fn the_plan_while_the_resident_runs() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            support::approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let nothing = "Nothing runs on this drive, and 1 unit waits for it";
            for is_kept in [false, true] {
                let _resident = match is_kept {
                    true => Some(support::resident(&host).await),
                    false => None,
                };
                let answer = plan(&mut host, false).await.unwrap();
                let text = answer.text();
                assert_eq!(text.contains(nothing), !is_kept, "{text}");
                assert_eq!(text.contains("rollway host"), !is_kept, "{text}");
                let next: &[&str] = if is_kept { &[] } else { &["rollway host"] };
                assert_eq!(answer.json["run"]["next"], json!(next));
            }
        });
    }

    /// The plan says below its counts why the resident starts no run, in both looks,
    /// with no command and not among what waits for the person.
    #[test]
    fn the_plan_of_a_drive_whose_run_ends_soon() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            support::approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let at = |hour, minute| {
                let day = time::Date::from_calendar_date(2026, time::Month::December, 11);
                day.unwrap().with_hms(hour, minute, 0).unwrap().assume_utc()
            };
            let note = Note::of(at(8, 51), "git is not there", Some(at(9, 1)));
            Note::keep(&host.store.run().unwrap(), Some(&note)).unwrap();
            let _resident = support::resident(&host).await;
            let words = "Rollway's run ends at once since 8:51 AM UTC: git is not there. \
                         The next try is at 9:01 AM UTC.";
            for is_done in [false, true] {
                let answer = plan(&mut host, is_done).await.unwrap();
                let plain = support::plain(&answer.pages);
                let begins = support::flat(&format!("Your plan 1 to come {words}"));
                assert!(support::flat(&plain).starts_with(&begins), "{plain}");
                assert!(!plain.contains("waits on you"), "{plain}");
                assert!(!plain.contains("rollway run"), "{plain}");
                let color = support::tagged(&answer.pages, 96);
                assert!(
                    support::flat(&color).contains(&support::flat(words)),
                    "{color}"
                );
                let resident = json!({
                    "since_at": "2026-12-11T08:51:00Z",
                    "why": "git is not there",
                    "next_at": "2026-12-11T09:01:00Z",
                });
                assert_eq!(answer.json["run"]["resident"], resident);
                assert_eq!(answer.json["run"]["next"], json!([]));
            }
        });
    }

    /// A started unit, then its bolt's merge that is to come: of a manual
    /// bolt only once an approval of it verifies. An open bolt whose merge
    /// is not due gives no line.
    #[test]
    fn nothing_runs_the_plan_that_has_begun() {
        let one = || (nothing("1 unit waits"), idle([0, 1, 0]));
        let merge = || (nothing("1 bolt waits"), idle([0, 0, 1]));
        let none = || (String::new(), idle([0, 0, 0]));
        for is_manual in [false, true] {
            kit::run(Setup::default(), move |kit| async move {
                let mut host = support::host(&kit, "");
                host.run = Box::new(World::default());
                let (bolt, only) = (id(0xb1), id(0xc1));
                let units = [unit(&only, Some(&bolt), "first", &[])];
                support::approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
                let started = json!({
                    "unit": only, "place": support::PLACE, "branch": "bolt/the-bolt", "at": AT, "seq": 20,
                });
                support::write(&host, "v1.UnitStarted", started).await;
                assert_eq!(first(&mut host).await, one());

                if is_manual {
                    let by = "member-7f3a";
                    let policy = json!({"bolt": bolt, "policy": "manual", "by": by, "at": AT});
                    support::write(&host, "v1.BoltPolicySet", policy).await;
                }
                let head = "a".repeat(40);
                let merged = json!({
                    "unit": only, "branch": "bolt/the-bolt", "revision": head, "at": AT, "seq": 21,
                });
                support::write(&host, "v1.UnitMerged", merged).await;
                if !is_manual {
                    assert_eq!(first(&mut host).await, merge());
                    return;
                }
                assert_eq!(first(&mut host).await, none());
                let mut yes = json!({
                    "bolt": bolt, "artifact": head, "approver": "member-91c2", "at": AT,
                });
                // The key is another member's.
                let another = support::approval_of(&host, yes.clone(), &support::a_key()).await;
                support::commit(&kit, "v1.BoltApproved", another).await;
                assert_eq!(first(&mut host).await, none());
                yes["approver"] = json!("mbr-ada");
                let yes = support::approval_of(&host, yes, &support::a_key()).await;
                support::write(&host, "v1.BoltApproved", yes).await;
                assert_eq!(first(&mut host).await, merge());
            });
        }
    }

    /// A bolt that came back once its unit had merged waits for a member's answer
    /// and for no run.
    #[test]
    fn nothing_runs_a_bolt_that_came_back() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            host.run = Box::new(World::default());
            let (bolt, only) = (id(0xb1), id(0xc1));
            let units = [unit(&only, Some(&bolt), "first", &[])];
            support::approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            starts_bolt(&host, 1, 1).await;
            support::merges(&host, &only).await;
            let merge = (nothing("1 bolt waits"), idle([0, 0, 1]));
            assert_eq!(first(&mut host).await, merge);
            let ended = json!({
                "work": {"type": "bolt", "id": bolt}, "launch": launch_of_bolt(1, 1),
                "outcome": "dropped", "words": null, "branch": null, "revision": null,
                "head": null, "seq": 22, "at": AT,
            });
            support::write(&host, "v1.WorkAttemptFinished", ended).await;
            let none = (String::new(), idle([0, 0, 0]));
            assert_eq!(first(&mut host).await, none);
        });
    }

    /// A unit whose approval does not count: a run would not start it, so the
    /// plan gives no line, and still asks for the answer.
    #[test]
    fn nothing_runs_the_plan_that_a_run_would_not_start() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let forged = id(0xa2);
            support::made(&host, &forged, &[], &[no_bolt(&id(0xc2), "tidy")]).await;
            let mut yes = support::yes_of(&host, &forged, &support::a_key()).await;
            yes["notes"] = json!("Another's.");
            support::commit(&kit, "v1.ProposalAnswered", yes).await;
            let none = (String::new(), idle([0, 0, 0]));
            assert_eq!(first(&mut host).await, none);
            assert_eq!(
                plan(&mut host, false).await.unwrap().text(),
                "Your plan waits for you 1 waits on you Build this unit? rollway approve"
            );
        });
    }

    /// Each unit gives the priority that it was launched with: one with a
    /// number, one with none, and one that no launch started. flume's
    /// store is read from its start. Where flume does not answer, the
    /// launched unit says why.
    #[test]
    fn the_priority_of_each_launch() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let world = World::default();
            host.run = Box::new(world.clone());
            let bolt = id(0xb1);
            let (first, second) = (id(0xc1), id(0xc2));
            let units = [
                unit(&first, Some(&bolt), "first", &[]),
                unit(&second, Some(&bolt), "second", &[&first]),
            ];
            support::approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            host.priority = Some(5);
            crate::commands::run::run(&mut host, None).await.unwrap();
            host.priority = None;
            let tidy = [no_bolt(&id(0xc3), "tidy")];
            support::approved(&host, id(0xa2), &[], &tidy).await;
            crate::commands::run::run(&mut host, None).await.unwrap();

            let answer = plan(&mut host, false).await.unwrap();
            let repository = &answer.json["repositories"][0];
            let units = &repository["bolts"][0]["units"];
            assert_eq!(units[0]["priority"], 5, "{units}");
            assert_eq!(units[1]["priority"], Value::Null);
            assert_eq!(repository["no_bolt"][0]["name"], "tidy");
            assert_eq!(repository["no_bolt"][0]["priority"], Value::Null);
            let read = world.calls("launches").pop().unwrap();
            assert_eq!(read[read.len() - 2..], ["--after", "0"]);

            let reads = world.calls("launches").len();
            world.0.lock().unwrap().slow = Some(reads + 1);
            let answer = plan(&mut host, false).await.unwrap();
            let units = &answer.json["repositories"][0]["bolts"][0]["units"];
            assert_eq!(units[0]["priority"], Value::Null);
            assert_eq!(units[0]["priority_unread"], "the store is held");
            assert_eq!(units[1].get("priority_unread"), None);
        });
    }

    /// A unit's priority is that of the launch that its start names, beside a
    /// launch by hand of its name, or that of the place of an older start. One
    /// whose launch flume does not hold has none.
    #[test]
    fn the_priority_of_a_unit_started_by_its_launch() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let world = World::default();
            host.run = Box::new(world.clone());
            let units = [
                no_bolt(&id(0xc1), "by-launch"),
                no_bolt(&id(0xc2), "by-place"),
                no_bolt(&id(0xc3), "unasked"),
            ];
            support::approved(&host, id(0xa1), &[], &units).await;
            let launch = |n: u8| launch_id("local", WorkType::Unit, &id(n), 1);
            for n in [0xc1, 0xc3] {
                let start = json!({
                    "work": {"type": "unit", "id": id(n)},
                    "launch": launch(n), "attempt": 1, "branch": "main", "at": AT,
                });
                support::write(&host, "v1.WorkAttemptStarted", start).await;
            }
            let start = json!({
                "unit": id(0xc2), "place": support::PLACE, "branch": "main", "at": AT, "seq": 2,
            });
            support::write(&host, "v1.UnitStarted", start).await;
            let held = |number: i64, place: &str, name: &str, launch: Value, priority: i64| {
                json!({"number": number, "place": place, "launch": {
                    "name": name, "kind": "flume/chore@5", "repository": ROLLWAY,
                    "base": "main", "launched_at": AT, "priority": priority,
                    "launch_id": launch,
                }})
            };
            world.0.lock().unwrap().records = vec![
                held(1, &id(0xf1), "by-launch", json!(launch(0xc1)), 5),
                held(2, support::PLACE, "by-place", Value::Null, 7),
                held(3, &id(0xf3), "by-launch", Value::Null, 9),
            ];
            let answer = plan(&mut host, false).await.unwrap();
            let units = answer.json["repositories"][0]["no_bolt"]
                .as_array()
                .unwrap();
            let given = units
                .iter()
                .map(|unit| (unit["name"].as_str().unwrap(), &unit["priority"]));
            let given: BTreeMap<&str, &Value> = given.collect();
            let expected = [
                ("by-launch", json!(5)),
                ("by-place", json!(7)),
                ("unasked", Value::Null),
            ];
            assert_eq!(
                given,
                expected
                    .iter()
                    .map(|(name, given)| (*name, given))
                    .collect()
            );
        });
    }

    /// The question of a live fix of a bolt whose merge was sent back.
    #[test]
    fn a_fix_whose_agent_asks() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let world = World::default();
            host.run = Box::new(world.clone());
            let (bolt, first) = (id(0xb1), id(0xc1));
            let units = [unit(&first, Some(&bolt), "first", &[])];
            support::approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            let started = json!({
                "unit": first, "place": support::PLACE, "branch": "bolt/the-bolt", "at": AT, "seq": 20,
            });
            support::write(&host, "v1.UnitStarted", started).await;
            let merged = json!({
                "unit": first, "branch": "bolt/the-bolt", "revision": "a".repeat(40), "at": AT, "seq": 21,
            });
            support::write(&host, "v1.UnitMerged", merged).await;
            crate::flume::submit(&world, "/clones/rollway".as_ref(), "bolt--the-bolt").unwrap();
            let fixes = json!([{"name": "the-bolt-1", "place": FIX, "ended": "live"}]);
            world.goes("bolt--the-bolt", &[Step::Is(json!({"fixes": fixes}))]);
            let asks = json!({"waiting_on": {
                "act": "retry", "stage": "code", "why": "answer", "words": "Which color?",
            }});
            world.goes(FIX, &[Step::Is(asks)]);
            let answer = plan(&mut host, false).await.unwrap();
            let line = "An agent asks a question rollway show first";
            assert!(answer.text().contains(line), "{}", answer.text());
            let line = "waits for you The goal of the-bolt asks you";
            assert!(answer.text().contains(line), "{}", answer.text());
            let merge = &answer.json["repositories"][0]["bolts"][0]["merge"];
            let merge = merge.as_array().unwrap().iter();
            let asked = merge.filter_map(|each| each["command"].as_str());
            let line = format!("flume retry {FIX} --stage code");
            let asked: Vec<&str> = asked.collect();
            assert!(
                asked.iter().any(|each| each.starts_with(&line)),
                "{asked:?}"
            );
        });
    }

    /// The question of a started unit's agent, in a bolt and in none, with
    /// the command that answers it. Where flume is slow the plan says that
    /// once, and nothing reads as lost; and once a place's one line is slow,
    /// flume is asked for no other.
    #[test]
    fn a_unit_whose_agent_asks() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let world = World::default();
            host.run = Box::new(world.clone());
            let (bolt, first, tidy) = (id(0xb1), id(0xc1), id(0xc2));
            let units = [
                unit(&first, Some(&bolt), "first", &[]),
                no_bolt(&tidy, "tidy"),
            ];
            support::approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            for (unit, branch) in [(&first, "bolt/the-bolt"), (&tidy, "main")] {
                let started = json!({
                    "unit": unit, "place": support::PLACE, "branch": branch, "at": AT, "seq": 20,
                });
                support::write(&host, "v1.UnitStarted", started).await;
            }
            let asks = Step::Is(json!({"waiting_on": {
                "act": "retry", "stage": "code", "why": "answer", "words": "Which color?",
            }}));
            world.goes("change--first", std::slice::from_ref(&asks));
            world.goes("chore--tidy", &[asks]);
            let answer = plan(&mut host, false).await.unwrap();
            let asked = "An agent asks a question rollway show first \
                         An agent asks a question rollway show tidy";
            assert!(answer.text().contains(asked), "{}", answer.text());
            let repository = &answer.json["repositories"][0];
            for unit in [
                &repository["bolts"][0]["units"][0],
                &repository["no_bolt"][0],
            ] {
                assert_eq!(unit["asks"][0]["words"], "Which color?");
                let command = unit["asks"][0]["command"].as_str().unwrap();
                assert!(command.starts_with("flume retry "), "{command}");
            }

            // One whose words alone are late is said to wait, and the next one
            // is asked for.
            world.0.lock().unwrap().takes = Some(std::time::Duration::from_secs(60));
            world.0.lock().unwrap().line_takes = None;
            let answer = plan(&mut host, false).await.unwrap();
            let text = answer.text();
            assert_eq!(text.matches(SLOW_WORK).count(), 1, "{text}");
            for name in ["first", "tidy"] {
                let line = format!("An agent asks a question rollway show {name}");
                assert!(text.contains(&line), "{text}");
            }
            let repository = &answer.json["repositories"][0];
            for (unit, place) in [
                (&repository["bolts"][0]["units"][0], "change--first"),
                (&repository["no_bolt"][0], "chore--tidy"),
            ] {
                let asks = &unit["asks"][0];
                let words = asks["words"].as_str().unwrap();
                assert!(words.ends_with("whose words flume gives here"), "{words}");
                let command = asks["command"].as_str().unwrap();
                let status = format!("flume status {place}");
                assert!(command.starts_with(&status), "{command}");
            }
            world.0.lock().unwrap().takes = None;

            world.goes("change--first", &[Step::Slow]);
            let before = world.calls("status").len();
            let answer = plan(&mut host, false).await.unwrap();
            assert_eq!(world.calls("status").len(), before + 1);
            let unit = &answer.json["repositories"][0]["bolts"][0]["units"][0];
            assert_eq!(unit["asks"], json!([]));
            assert_eq!(answer.json["slow"], SLOW_WORK);
            let text = answer.text();
            assert_eq!(text.matches(SLOW_WORK).count(), 1, "{text}");
            let not_known = "next first not known next tidy not known";
            assert!(text.contains(not_known), "{text}");
            for lost in ["not recorded", "not read", "does not say"] {
                assert!(!text.contains(lost), "{lost}: {text}");
            }
        });
    }

    /// The moment at which a restart cut a stage off, and that stage as flume
    /// then gives it.
    const CUT_AT: i64 = 1_798_648_953;
    const CUT_OFF: Step = Step::CutOff {
        stage: "main.apply#1/1",
        since: CUT_AT,
        by: Some("computer_stopped"),
    };

    /// A unit whose stage a restart cut off, by `rollway plan` and `rollway
    /// show`: at work while a follow has flume start it again, whatever that said
    /// of an earlier question, and else waiting for the person, also beside a
    /// single pass, which starts nothing again.
    #[test]
    fn a_unit_that_a_restart_cut_off() {
        let said = |change: What, seconds: i64| {
            let mut said = Change::of(support::ROLLWAY, "tidy", change).with_words("Its words.");
            let at = time::OffsetDateTime::from_unix_timestamp(CUT_AT + seconds).unwrap();
            said.shown.at = Some(moment(at));
            said.answer().record.unwrap().line()
        };
        let over = || json!({"done": false, "next": []});
        for (case, is_held, line, is_slow, goes_on) in [
            ("a follow that said nothing yet", true, None, false, true),
            ("no run", false, None, false, false),
            ("a single pass", true, Some(over()), false, false),
            (
                "a follow that left it to the person",
                true,
                Some(said(What::Waits, 60)),
                false,
                false,
            ),
            (
                "a follow that said an earlier wait",
                true,
                Some(said(What::Waits, -60)),
                false,
                true,
            ),
            (
                "flume's line alone, after what the follow said",
                true,
                Some(said(What::GoesOn, 2)),
                true,
                true,
            ),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let mut host = support::host(&kit, "");
                let world = World::default();
                host.run = Box::new(world.clone());
                let tidy = id(0xc1);
                support::approved(&host, id(0xa1), &[], &[no_bolt(&tidy, "tidy")]).await;
                let started = json!({
                    "unit": tidy, "place": support::PLACE, "branch": "main", "at": AT, "seq": 20,
                });
                support::write(&host, "v1.UnitStarted", started).await;
                world.goes("chore--tidy", &[CUT_OFF]);
                let folder = host.store.run().unwrap();
                let lock = folder.take().await.unwrap().unwrap();
                let lock = is_held.then_some(lock);
                let mut lines = Lines::of(&folder);
                lines.opens(&Works::default());
                if let Some(line) = line {
                    lines.write(&line);
                }
                if is_slow {
                    world.0.lock().unwrap().takes = Some(std::time::Duration::from_secs(60));
                }

                let answer = plan(&mut host, false).await.unwrap();
                let text = answer.text();
                let asks = &answer.json["repositories"][0]["no_bolt"][0]["asks"];
                let shown = show(&mut host, Some("tidy"), false).await.unwrap();
                let shown_text = shown.text();
                let stops = "An agent does not go on rollway show tidy";
                let retry = "flume retry chore--tidy --stage main.apply#1/1";
                assert_eq!(text.contains(stops), !goes_on, "{case}: {text}");
                assert_eq!(shown_text.contains(retry), !goes_on, "{case}: {shown_text}");
                assert_eq!(shown.json["unit"]["asks"], *asks, "{case}");
                if goes_on {
                    assert!(text.contains("tidy at work"), "{case}: {text}");
                    assert_eq!(*asks, json!([]), "{case}");
                } else {
                    let command = asks[0]["command"].as_str().unwrap();
                    assert!(command.starts_with(retry), "{case}: {command}");
                }
                drop(lock);
            });
        }
    }

    /// The live fix of a bolt that was sent back, whose stage a restart cut off
    /// while a follow is at work: `rollway status` gives nothing that waits, and
    /// the plan says that an agent mends the bolt.
    #[test]
    fn a_fix_that_a_restart_cut_off() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let world = World::default();
            host.run = Box::new(world.clone());
            let (bolt, first) = (id(0xb1), id(0xc1));
            let units = [unit(&first, Some(&bolt), "first", &[])];
            support::approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            let started = json!({
                "unit": first, "place": support::PLACE, "branch": "bolt/the-bolt", "at": AT, "seq": 20,
            });
            support::write(&host, "v1.UnitStarted", started).await;
            let merged = json!({
                "unit": first, "branch": "bolt/the-bolt", "revision": "a".repeat(40), "at": AT, "seq": 21,
            });
            support::write(&host, "v1.UnitMerged", merged).await;
            let mended = json!({
                "submission": {"read": {"found": {"submission": {
                    "id": "3", "state": {"failed": {"words": "#3 failed on main."}},
                }}}},
                "fixes": [{"name": "the-bolt-1", "place": FIX, "ended": "live"}],
            });
            world.0.lock().unwrap().asked.push("bolt--the-bolt".into());
            world.goes("bolt--the-bolt", &[Step::Is(mended)]);
            world.goes(FIX, &[CUT_OFF]);
            let folder = host.store.run().unwrap();
            let lock = folder.take().await.unwrap().unwrap();
            Lines::of(&folder).opens(&Works::default());

            let answer = status(&mut host).await.unwrap();
            assert_eq!(answer.json["waiting"], json!([]));
            let text = answer.text();
            assert!(text.contains("nothing came back"), "{text}");
            assert!(!text.contains("flume retry"), "{text}");
            let text = plan(&mut host, false).await.unwrap().text();
            let line = "The goal of the-bolt came back, and an agent mends it";
            assert!(text.contains(line), "{text}");
            assert!(!text.contains("does not go on"), "{text}");

            // With no run at work it waits for the person.
            drop(lock);
            let answer = status(&mut host).await.unwrap();
            let command = answer.json["waiting"][0]["command"].as_str().unwrap();
            let retry = format!("flume retry {FIX} --stage main.apply#1/1");
            assert!(command.starts_with(&retry), "{command}");
        });
    }

    /// A slow flume beside what the drive's run found before: a unit whose
    /// agent asked, one that is held and a bolt whose merge came back show
    /// that with since when it is known, and no command that answers it. One
    /// of which the run said nothing is at work. Where flume gives the line of
    /// a stopped one alone, that state stands.
    #[test]
    fn a_slow_flume_shows_what_was_last_known() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let world = World::default();
            host.run = Box::new(world.clone());
            let names = ["asks", "held", "works"];
            let ids = [id(0xc1), id(0xc2), id(0xc3)];
            let units: Vec<Value> = ids
                .iter()
                .zip(names)
                .map(|(id, name)| no_bolt(id, name))
                .collect();
            support::approved(&host, id(0xa1), &[], &units).await;
            for unit in &ids {
                let started = json!({
                    "unit": unit, "place": support::PLACE, "branch": "main", "at": AT, "seq": 20,
                });
                support::write(&host, "v1.UnitStarted", started).await;
            }
            let of = |unit: &str, change: What, words: &str| {
                let mut said = Change::of(support::ROLLWAY, unit, change).with_words(words);
                said.shown.at = Some("2026-12-26T21:41:50Z".into());
                said
            };
            let mut asks = of("asks", What::Waits, "Which color?");
            asks.command = Some("flume retry chore--asks".into());
            asks.shown.asks = Some(Asks::You);
            let mut held = of("held", What::Held, "Not before Monday.");
            held.hold = Some(Hold {
                by: Some("example/planner".into()),
                until: "it is started".into(),
                ..Hold::default()
            });
            let folder = host.store.run().unwrap();
            drop(folder.take().await.unwrap());
            let mut lines = Lines::of(&folder);
            for change in [asks, held] {
                lines.write(&change.answer().record.unwrap().line());
            }

            world.goes("chore--asks", &[Step::Slow]);
            let answer = plan(&mut host, false).await.unwrap();
            assert_eq!(world.calls("status").len(), 1);
            let text = answer.text();
            assert_eq!(text.matches(SLOW_WORK).count(), 1, "{text}");
            let known = "known since 9:41 PM UTC on 26 December";
            for line in [
                "An agent asks a question rollway show asks".to_owned(),
                format!("asks asks you, {known}"),
                format!("held held, by example/planner, until it is started, {known}"),
                "works not known".to_owned(),
            ] {
                assert!(text.contains(&line), "{line}: {text}");
            }
            let units = &answer.json["repositories"][0]["no_bolt"];
            let asked = &units[0]["asks"][0];
            assert_eq!(asked["words"], "Which color?");
            assert_eq!(asked["known_since_at"], "2026-12-26T21:41:50Z");
            let command = asked["command"].as_str().unwrap();
            assert!(command.starts_with("flume status chore--asks"), "{command}");
            assert_eq!(units[1]["hold"]["words"], "Not before Monday.");
            assert_eq!(units[2]["asks"], json!([]));

            // The world gives a line of a state that no question names.
            let stopped =
                json!({"waiting_on": {"act": "retry", "stage": "code", "why": "stopped"}});
            for name in ["asks", "held"] {
                world.goes(&format!("chore--{name}"), &[works(1)]);
            }
            world.goes("chore--works", &[Step::Is(stopped)]);
            world.0.lock().unwrap().takes = Some(std::time::Duration::from_secs(60));
            let answer = plan(&mut host, false).await.unwrap();
            let text = answer.text();
            assert!(
                text.contains("An agent does not go on rollway show works"),
                "{text}"
            );
            assert!(text.contains("asks at work"), "{text}");
        });
    }

    /// A slow flume beside a unit whose agent stopped and one whose merge
    /// came back, as a run found them: each reads by that, and neither as a
    /// question. So does the stopped one where flume answers in time.
    #[test]
    fn a_unit_that_stopped_asks_no_question() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let world = World::default();
            host.run = Box::new(world.clone());
            let units = [no_bolt(&id(0xc1), "halts"), no_bolt(&id(0xc2), "returns")];
            support::approved(&host, id(0xa1), &[], &units).await;
            for unit in [id(0xc1), id(0xc2)] {
                let started = json!({
                    "unit": unit, "place": support::PLACE, "branch": "main", "at": AT, "seq": 20,
                });
                support::write(&host, "v1.UnitStarted", started).await;
            }
            let of = |unit: &str, change: What, words: &str| {
                let mut said = Change::of(support::ROLLWAY, unit, change).with_words(words);
                said.shown.at = Some("2026-12-26T21:41:50Z".into());
                said
            };
            let folder = host.store.run().unwrap();
            drop(folder.take().await.unwrap());
            let mut lines = Lines::of(&folder);
            for change in [
                of("halts", What::Waits, "its agent was stopped"),
                of("returns", What::SentBack, "#3 failed on main."),
                of("returns", What::Waits, "past its fixes"),
            ] {
                lines.write(&change.answer().record.unwrap().line());
            }
            let stopped = json!({"waiting_on": {
                "act": "retry", "stage": "code", "why": "stopped", "words": "its agent was stopped",
            }});
            let known = ", known since 9:41 PM UTC on 26 December";
            for (step, known) in [(Step::Slow, known), (Step::Is(stopped), "")] {
                world.goes("chore--halts", &[step]);
                world.goes("chore--returns", &[Step::Slow]);
                let text = plan(&mut host, false).await.unwrap().text();
                for line in [
                    "An agent does not go on rollway show halts".to_owned(),
                    format!("halts does not go on{known}"),
                    "A merge came back rollway show returns".to_owned(),
                    "returns came back, known since 9:41 PM UTC on 26 December".to_owned(),
                ] {
                    assert!(text.contains(&line), "{line}: {text}");
                }
                assert!(!text.contains("asks"), "{text}");
            }
        });
    }

    /// A fix of a bolt whose agent stopped, as a run found it while flume is
    /// slow, and as flume answers in time: the bolt's line and `rollway show`
    /// say that the agent does not go on, and neither says that it asks.
    #[test]
    fn a_fix_that_stopped_asks_no_question() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let world = World::default();
            host.run = Box::new(world.clone());
            let (bolt, first) = (id(0xb1), id(0xc1));
            let units = [unit(&first, Some(&bolt), "first", &[])];
            support::approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            let started = json!({
                "unit": first, "place": support::PLACE, "branch": "bolt/the-bolt", "at": AT, "seq": 20,
            });
            support::write(&host, "v1.UnitStarted", started).await;
            let merged = json!({
                "unit": first, "branch": "bolt/the-bolt", "revision": "a".repeat(40), "at": AT, "seq": 21,
            });
            support::write(&host, "v1.UnitMerged", merged).await;

            let mut stopped = Change::of(support::ROLLWAY, "fix/the-bolt-1", What::Waits)
                .with_words("its agent was stopped");
            stopped.shown.at = Some("2026-12-26T21:41:50Z".into());
            stopped.shown.title = "The goal of the-bolt".into();
            let folder = host.store.run().unwrap();
            drop(folder.take().await.unwrap());
            Lines::of(&folder).write(&stopped.answer().record.unwrap().line());

            let mended = json!({
                "submission": {"read": {"found": {"submission": {
                    "id": "3", "state": {"failed": {"words": "#3 failed on main."}},
                }}}},
                "fixes": [{"name": "the-bolt-1", "place": FIX, "ended": "live"}],
            });
            let waits = json!({"waiting_on": {
                "act": "retry", "stage": "fix", "why": "stopped", "words": "its agent was stopped",
            }});
            world.0.lock().unwrap().asked.push("bolt--the-bolt".into());
            world.goes(FIX, &[Step::Is(waits)]);
            let known = ", known since 9:41 PM UTC on 26 December";
            for (step, known) in [(Step::Slow, known), (Step::Is(mended), "")] {
                world.goes("bolt--the-bolt", &[step]);
                let text = plan(&mut host, false).await.unwrap().text();
                for line in [
                    "An agent does not go on rollway show first".to_owned(),
                    format!("The goal of the-bolt does not go on{known}"),
                ] {
                    assert!(text.contains(&line), "{line}: {text}");
                }
                assert!(!text.contains("asks"), "{text}");
                let shown = show(&mut host, Some("first"), false).await.unwrap().text();
                let line = format!("The agent of a fix does not go on{known}");
                assert!(shown.contains(&line), "{line}: {shown}");
                assert!(!shown.contains("asks"), "{shown}");
            }
        });
    }

    /// A unit that waited 20 minutes for a seat, one that waited 2 and one at work, all
    /// started: the JSON gives the wait of the first two, and the first alone as long.
    #[test]
    fn each_wait_as_json() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let world = World::default();
            host.run = Box::new(world.clone());
            let names = ["long", "short", "works"];
            let units: Vec<Value> = (0xc1..)
                .zip(names)
                .map(|(n, name)| no_bolt(&id(n), name))
                .collect();
            support::approved(&host, id(0xa1), &[], &units).await;
            for name in names {
                world.goes(&format!("chore--{name}"), &[works(1)]);
            }
            crate::commands::run::run(&mut host, None).await.unwrap();
            let now = host.now().at;
            let ago = |minutes: i64| now - time::Duration::minutes(minutes);
            {
                let mut state = world.0.lock().unwrap();
                state.for_room = vec!["chore--long", "chore--short"];
                state.line = vec![
                    in_line("chore--long", ago(20).unix_timestamp(), "host"),
                    in_line("chore--short", ago(2).unix_timestamp(), "host"),
                ];
            }
            let json = plan(&mut host, false).await.unwrap().json;
            let wait = |place: usize, minutes: i64| {
                json!({
                    "waits_on": {
                        "kind": "room", "room": "host", "place_in_line": place, "in_line": 2,
                    },
                    "since_at": crate::commands::moment(ago(minutes)),
                })
            };
            let given = &json["repositories"][0]["no_bolt"];
            for (at, expected) in [(0, wait(1, 20)), (1, wait(2, 2)), (2, Value::Null)] {
                assert_eq!(given[at]["wait"], expected, "{}", names[at]);
                assert_eq!(given[at]["not_known"], Value::Null, "{}", names[at]);
            }
            let mut long = wait(1, 20);
            for (key, value) in [
                ("work", "unit"),
                ("id", &id(0xc1)),
                ("repository", support::ROLLWAY),
                ("name", "long"),
                ("title", "long"),
            ] {
                long[key] = json!(value);
            }
            assert_eq!(json["long_waits"], json!([long]));
        });
    }

    /// `--done` changes nothing of the JSON, where a unit is done and one is
    /// left, and gives another page.
    #[test]
    fn done_changes_no_json() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (bolt, first) = (id(0xb1), id(0xc1));
            let units = [
                unit(&first, Some(&bolt), "first", &[]),
                unit(&id(0xc2), Some(&bolt), "second", &[&first]),
            ];
            support::approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            let started = json!({
                "unit": first, "place": support::PLACE, "branch": "bolt/the-bolt", "at": AT, "seq": 20,
            });
            support::write(&host, "v1.UnitStarted", started).await;
            let merged = json!({
                "unit": first, "branch": "bolt/the-bolt", "revision": "a".repeat(40), "at": AT, "seq": 21,
            });
            support::write(&host, "v1.UnitMerged", merged).await;
            let plan_of = plan(&mut host, false).await.unwrap();
            let done = plan(&mut host, true).await.unwrap();
            assert_eq!(plan_of.json, done.json);
            assert_eq!(
                done.text(),
                "Your plan 1 done, 1 to come rollway 1 done done first in its bolt"
            );
            assert_ne!(plan_of.text(), done.text());
        });
    }

    /// A unit whose agent works at the stage `propose`: the text gives its
    /// title and that it is at work, and neither the stage, an id, its claim,
    /// its place nor its branch.
    #[test]
    fn the_plan_names_no_id_and_no_stage() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let world = World::default();
            host.run = Box::new(world.clone());
            let (bolt, first) = (id(0xb1), id(0xc1));
            let mut greets = unit(&first, Some(&bolt), "greeting", &[]);
            greets["words"] = json!("A greeting says your name\n\nIt reads the name.");
            let made = [made_bolt(&bolt, "the-bolt")];
            support::approved(&host, id(0xa1), &made, &[greets]).await;
            let started = json!({
                "unit": first, "place": support::PLACE, "branch": "bolt/the-bolt", "at": AT, "seq": 20,
            });
            support::write(&host, "v1.UnitStarted", started).await;
            let works = Step::Is(json!({
                "current": "propose",
                "stages": [{"name": "propose", "state": "begun", "starts": 1}],
                "agent": {"program": "claude", "started": "yes"},
            }));
            world.goes("change--greeting", &[works]);
            let text = plan(&mut host, false).await.unwrap().text();
            assert!(
                text.contains("at work A greeting says your name at work"),
                "{text}"
            );
            for no in [
                "propose",
                &first,
                &bolt,
                support::CLAIM,
                support::PLACE,
                "bolt/",
                "greeting ",
            ] {
                assert!(!text.replace("A greeting", "").contains(no), "{no}: {text}");
            }
        });
    }

    /// A started unit that somebody holds back beside one whose agent asks:
    /// the plan's text and JSON, and `rollway show`, give the hold as a hold,
    /// among no asks and with no command that answers it, and the question as
    /// a question. The unit's own read names the command that lets the hold
    /// go, and that it starts the work.
    #[test]
    fn a_held_unit_beside_one_that_asks() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let world = World::default();
            host.run = Box::new(world.clone());
            let units = [no_bolt(&id(0xc1), "tidy"), no_bolt(&id(0xc2), "sweep")];
            support::approved(&host, id(0xa1), &[], &units).await;
            for unit in [id(0xc1), id(0xc2)] {
                let started = json!({
                    "unit": unit, "place": support::PLACE, "branch": "main", "at": AT, "seq": 20,
                });
                support::write(&host, "v1.UnitStarted", started).await;
            }
            let asks = json!({
                "act": "retry", "stage": "code", "why": "answer", "words": "Which color?",
            });
            let held = json!({
                "waiting_on": asks,
                "holds": [{
                    "on": "waiting", "by": "example/planner", "since": 1_798_321_310,
                    "words": "Not before Monday.",
                }],
            });
            world.goes("chore--tidy", &[Step::Is(held)]);
            world.goes("chore--sweep", &[Step::Is(json!({"waiting_on": asks}))]);

            let answer = plan(&mut host, false).await.unwrap();
            let text = answer.text();
            let hold = "held, by example/planner, since 9:41 PM UTC on 26 December, \
                        until its question is answered";
            let line = format!("next tidy {hold} Not before Monday.");
            assert!(text.contains(&line), "{text}");
            // Beside the question, that nothing runs is the one thing that waits.
            let waits = "waits for you 2 wait on you \
                         Nothing runs on this drive, and 2 units wait for it rollway host \
                         An agent asks a question rollway show sweep rollway";
            assert!(text.contains(waits), "{text}");
            assert!(!text.contains("rollway show tidy"), "{text}");
            let units = &answer.json["repositories"][0]["no_bolt"];
            assert_eq!(units[0]["asks"], json!([]));
            assert_eq!(units[0]["hold"]["change"], "held");
            assert_eq!(units[0]["hold"]["command"], Value::Null);
            assert_eq!(units[0]["hold"]["words"], "Not before Monday.");
            assert_eq!(units[0]["hold"]["hold"]["by"], "example/planner");
            assert_eq!(units[0]["hold"]["hold"]["since_at"], "2026-12-26T21:41:50Z");
            assert_eq!(units[0]["hold"]["hold"]["before"], "Which color?");
            assert_eq!(units[1]["asks"][0]["words"], "Which color?");
            assert_eq!(units[1]["hold"], Value::Null);

            let shown = show(&mut host, Some("tidy"), false).await.unwrap();
            let lines = format!(
                "next It is {hold} Not before Monday. before the hold: Which color? \
                 let it go, which starts the work: flume retry chore--tidy --stage code"
            );
            let text = shown.text();
            assert!(text.contains(&lines), "{text}");
            assert_eq!(shown.json["unit"]["asks"], json!([]));
            assert_eq!(shown.json["unit"]["hold"], units[0]["hold"]);

            let shown = show(&mut host, Some("sweep"), false).await.unwrap();
            let lines = "waits for you Its agent asks Which color? Answer it: flume retry";
            assert!(shown.text().contains(lines), "{}", shown.text());
            assert_eq!(shown.json["unit"]["hold"], Value::Null);
        });
    }
}

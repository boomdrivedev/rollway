//! `rollway plan`: each repository's line of open bolts, each with its
//! owner and its units, the units with no bolt, and the bolts that merged last, as the
//! host's copy holds them, then each act on no proposal that the store passed over. A
//! unit takes its bolt's owner, and Rollway records no owner of a
//! unit with no bolt
//! (work-takes-the-owner-of-the-intent-it-comes-from;
//! an-item-has-one-owner-or-none). Each bolt has its promotion policy,
//! `auto`, `manual` or its branch's, and the artifact of its newest
//! approval with each approver of that artifact: the head that an approval
//! names is the one that lands
//! (a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed;
//! an-approval-lets-through-only-the-artifact-it-names;
//! each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows).
//!
//! On a drive with no cloud, flume says where the merge of a bolt whose units
//! have ended stands, since Rollway's store holds its end alone, and what
//! the agent of each started unit waits for from a person. flume's record of a
//! unit's launch gives the priority that the unit was launched with. Where approved
//! work is left there and nothing runs it, the plan says so first
//! ([`super::idle`]).

use std::collections::{BTreeMap, BTreeSet};

use rollway_rules::records::Fact;
use rollway_rules::{
    Bolt, OwnerSource, Part, Plan, Policy, ProposalState, Standing, Unit, UnitState,
};
use serde_json::{json, Value};
use weir_resident::children::Run;

use super::bolts::{self, Unanswered};
use super::follow::{Change, Followed, What, SLOW_WORK};
use super::idle::Idle;
use super::run::{Clones, LANDED};
use super::{Answer, Host, Outcome, Refused};
use crate::flume;
use crate::passed;
use crate::store::drive_store::MergedBolt;
use crate::store::tables::{ApprovalColumns, PassedOver};

/// How many of the bolts of a repository that merged the plan shows, the
/// newest.
const MERGED: usize = 5;

/// The plan of the host's store: each repository with an open bolt, a
/// unit with no bolt in work or a merged bolt, in the order in which the
/// approved proposals name them, then by name; its open bolts in
/// the order of its line, each with its policy, its approved artifact and its units; and its
/// queued and started units with no bolt; then each act on no proposal that the store
/// passed over, in the store's order.
///
/// It says first where approved work is left and nothing runs it, on a drive
/// with no cloud.
pub async fn plan(host: &mut Host) -> Outcome {
    let (standing, acts, approvals, merged, merge_asks, over, starts, client) = host
        .store
        .reading(|reading| {
            Ok((
                reading.standing()?,
                reading.acts()?,
                reading.approvals()?,
                reading.merged()?,
                reading.merge_asks()?,
                reading.passed_over()?,
                reading.starts()?,
                reading.client().to_owned(),
            ))
        })
        .await
        .map_err(Refused::Words)?;
    let idle = Idle::of(host, &standing, &acts);
    if let Some(idle) = &idle {
        idle.tell(host);
    }
    let mut unanswered = Unanswered::default();
    let has_no_cloud = idle.is_some();
    let said = match idle {
        Some(_) => {
            let mut clones = Clones::default();
            let mut said =
                bolts::merges(host, &standing, &merge_asks, &mut clones, &mut unanswered);
            let units = asks(&*host.run, &standing, &mut clones, &mut unanswered);
            said.extend(units);
            said
        }
        None => BTreeMap::new(),
    };
    let mut answer = drawn(&standing, &approvals, &merged, &said, &over, &client);
    if unanswered.line || unanswered.status {
        answer.text.insert_str(0, &format!("{SLOW_WORK}\n"));
        answer.json["slow"] = json!(SLOW_WORK);
    }
    let drive = has_no_cloud.then(|| host.store.drive().as_str());
    prioritized(&mut answer.json, &*host.run, drive, &starts);
    answer.json["run"] = idle.map_or(Value::Null, |idle| idle.json(host));
    Ok(answer)
}

/// Gives each unit of the plan `plan`, an answer's JSON, as `priority` the
/// one that it was launched with, by its start in `starts`, or null where it
/// has none. flume's store is read from the first of those launches on alone,
/// since a read of the whole is dear. Where it does not read, each unit that
/// was launched says why as `priority_unread`. `drive` is none on a drive
/// with the cloud, whose launches this host's flume need not hold.
fn prioritized(
    plan: &mut Value,
    run: &dyn Run,
    drive: Option<&str>,
    starts: &BTreeMap<String, (String, i64)>,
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
    let first = units.iter().filter_map(|unit| start(unit)).map(|of| of.1);
    let read = drive.zip(first.min()).map(|(drive, first)| {
        let records = flume::launches(run, drive, first - 1)?.records.into_iter();
        let launches = records.filter_map(|record| match record.fact {
            Fact::Launch(launch) => Some((record.place, launch.priority)),
            _ => None,
        });
        Ok::<BTreeMap<String, Option<i64>>, String>(launches.collect())
    });
    for unit in units {
        let place = start(unit).map(|(place, _)| place);
        unit["priority"] = Value::Null;
        match (&read, place) {
            (Some(Ok(launches)), Some(place)) => {
                unit["priority"] = json!(launches.get(place).copied().flatten());
            }
            (Some(Err(why)), Some(_)) => unit["priority_unread"] = json!(why),
            _ => {}
        }
    }
}

/// What the agent of each started unit of `standing` waits for from a
/// person, or why flume refuses to say it, by the unit's id. A run's places
/// belong to the drive, so no window is told of it. Once a place's one line
/// gets no answer in time, which `unanswered` says, no other is asked for.
fn asks(
    run: &dyn Run,
    standing: &Standing,
    clones: &mut Clones,
    unanswered: &mut Unanswered,
) -> BTreeMap<String, Vec<Change>> {
    let units = standing.plan.units.iter();
    let mut asks = BTreeMap::new();
    for unit in units.filter(|unit| unit.state == UnitState::Started) {
        if unanswered.line {
            break;
        }
        let asked = match clones.folder(run, &unit.repository) {
            Ok(folder) => bolts::asked(
                run,
                &Followed {
                    repository: unit.repository.clone(),
                    name: unit.name.clone(),
                    place: flume::place_name(&unit.kind, &unit.name),
                    id: None,
                    folder,
                    given: None,
                },
                unanswered,
            ),
            Err(why) if flume::is_slow(&why) => {
                unanswered.line = true;
                None
            }
            Err(why) => {
                let change = Change::of(&unit.repository, &unit.name, What::NotRead);
                Some(change.with_words(why))
            }
        };
        asks.extend(asked.map(|asked| (unit.id.clone(), vec![asked])));
    }
    asks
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
        return "owner: not recorded".to_owned();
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

/// The answer that draws the plan of `standing`, with each bolt's owner
/// and its approvals of `approvals`, each bolt that merged by `merged`, what
/// flume says of an open bolt's merge and of a unit by `said`, and the acts of `over` on
/// no proposal, as read by the copy whose client id is `client`.
pub fn drawn(
    standing: &Standing,
    approvals: &[ApprovalColumns],
    merged: &[MergedBolt],
    said: &BTreeMap<String, Vec<Change>>,
    over: &[PassedOver],
    client: &str,
) -> Answer {
    let plan = &standing.plan;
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
    let mut ordered: Vec<&str> = Vec::new();
    let approved_first = standing
        .proposals
        .iter()
        .filter(|proposal| proposal.state == ProposalState::Approved)
        .flat_map(|proposal| proposal.repositories.iter().map(String::as_str));
    for repository in approved_first.chain(repositories.iter().copied()) {
        if repositories.contains(repository) && !ordered.contains(&repository) {
            ordered.push(repository);
        }
    }
    let said_of = |id: &str| -> Vec<Answer> {
        let said = said.get(id).into_iter().flatten();
        said.map(Change::answer).collect()
    };
    let mut text = String::new();
    let mut listed = Vec::new();
    for repository in ordered {
        text.push_str(&format!("{repository}\n"));
        let mut bolts = Vec::new();
        for bolt in line(plan, repository) {
            let units = units_of(plan, &bolt.bolt);
            let held = if bolt.held { "   held" } else { "" };
            let policy = policy_words(bolt);
            let approved = approved(approvals, &bolt.bolt);
            let approved_words = approved
                .as_ref()
                .map_or_else(String::new, |(artifact, of)| {
                    let approvers: Vec<&str> =
                        of.iter().map(|each| each.approver.as_str()).collect();
                    format!(
                        "   approved at {} by {}",
                        &artifact[..artifact.len().min(7)],
                        approvers.join(", ")
                    )
                });
            text.push_str(&format!(
                "  bolt {}   open{held}   {policy}{approved_words}\n",
                bolt.name
            ));
            text.push_str(&format!("    goal: {}\n", bolt.goal));
            text.push_str(&format!(
                "    {}\n",
                owner_words(standing, &bolt.bolt, &bolt.repository)
            ));
            let rows: Vec<Vec<String>> = units.iter().map(|unit| unit_row(plan, unit)).collect();
            text.push_str(&columns(&rows, "    "));
            let asked = units.iter().flat_map(|unit| said_of(&unit.id));
            let merge = said_of(&bolt.bolt);
            for change in asked.chain(merge.clone()) {
                text.push_str(&format!("    {}", change.text));
            }
            let owner = owner_json(standing, &bolt.bolt);
            bolts.push(json!({
                "bolt": bolt.bolt,
                "name": bolt.name,
                "goal": bolt.goal,
                "held": bolt.held,
                "policy": bolt.policy,
                "approved": approved.map(|(artifact, of)| json!({
                    "artifact": artifact,
                    "approvers": of
                        .iter()
                        .map(|each| json!({"approver": each.approver, "at": each.at}))
                        .collect::<Vec<_>>(),
                })),
                "owner": owner,
                "merge": merge.into_iter().map(|change| change.json).collect::<Vec<_>>(),
                "units": units
                    .iter()
                    .map(|unit| unit_json(plan, unit, &owner, said_of(&unit.id)))
                    .collect::<Vec<_>>(),
            }));
        }
        let no_bolt = with_no_bolt(plan, Some(repository));
        if !no_bolt.is_empty() {
            text.push_str("  no bolt\n");
            let rows: Vec<Vec<String>> = no_bolt.iter().map(|unit| unit_row(plan, unit)).collect();
            text.push_str(&columns(&rows, "    "));
            for change in no_bolt.iter().flat_map(|unit| said_of(&unit.id)) {
                text.push_str(&format!("    {}", change.text));
            }
        }
        let merged = merged_of(repository);
        for (bolt, merge, left) in &merged {
            let short = merge.revision.get(..7).unwrap_or(&merge.revision);
            text.push_str(&format!(
                "  bolt {}   merged   {short} on {}\n",
                bolt.name, merge.branch
            ));
            let rows: Vec<Vec<String>> = left.iter().map(|unit| unit_row(plan, unit)).collect();
            text.push_str(&columns(&rows, "    "));
            for unit in left {
                text.push_str(&format!("    {}: {LANDED}\n", unit.name));
            }
        }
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
                                unit_json(plan, unit, &owner_json(standing, &bolt.bolt), said_of(&unit.id));
                            unit["why"] = json!(LANDED);
                            unit
                        })
                        .collect::<Vec<_>>(),
                }))
                .collect::<Vec<_>>(),
            "no_bolt": no_bolt
                .iter()
                .map(|unit| unit_json(plan, unit, &Value::Null, said_of(&unit.id)))
                .collect::<Vec<_>>(),
        }));
    }
    if listed.is_empty() {
        text.push_str("the plan holds no open bolt and no unit in work\n");
    }
    let section = passed::section(
        over.iter().filter(|act| !passed::on_a_proposal(act)),
        Some(plan),
        client,
    );
    text.push_str(&section.text);
    Answer {
        text,
        json: json!({ "repositories": listed, "passed_over": section.json }),
    }
}

/// A bolt's promotion policy, in words: `auto`, `manual`, or its branch's
/// where no act set one.
fn policy_words(bolt: &Bolt) -> &'static str {
    match bolt.policy {
        Some(Policy::Auto) => "auto",
        Some(Policy::Manual) => "manual",
        None => "the branch's policy",
    }
}

/// The artifact of the newest approval of `bolt`, with each approval of
/// that artifact in the store's order; none where no approval names the
/// bolt.
fn approved<'a>(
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

/// The queued and started units with no bolt of `repository`, or of every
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
        UnitState::Merged => "merged",
        UnitState::Dropped => "dropped",
    }
}

/// A unit's points, in words.
pub(crate) fn points_words(points: u32) -> String {
    if points == 1 {
        "1 pt".to_owned()
    } else {
        format!("{points} pts")
    }
}

/// The name of the unit whose id is `id`, as `plan` holds it, else its id.
pub(crate) fn name_in(plan: &Plan, id: &str) -> String {
    plan.unit(id)
        .map_or_else(|| id.to_owned(), |unit| unit.name.clone())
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

/// The row of a unit of `plan`: its name, its kind, its points, its state
/// and the units that it waits for.
pub(crate) fn unit_row(plan: &Plan, unit: &Unit) -> Vec<String> {
    let waits: Vec<String> = unit.waits.iter().map(|id| name_in(plan, id)).collect();
    vec![
        unit.name.clone(),
        unit.kind.clone(),
        points_words(unit.points),
        state_words(unit.state).to_owned(),
        waits_words(&waits),
    ]
}

/// A unit of `plan` as JSON, each unit that it waits for by its id and its
/// name, with `owner`, its bolt's, or null where it has no bolt, and `asks`,
/// what its agent waits for from a person.
fn unit_json(plan: &Plan, unit: &Unit, owner: &Value, asks: Vec<Answer>) -> Value {
    let waits: Vec<Value> = unit
        .waits
        .iter()
        .map(|id| json!({"id": id, "name": name_in(plan, id)}))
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
        "asks": asks.into_iter().map(|change| change.json).collect::<Vec<_>>(),
        "owner": owner,
    })
}

/// `rows` as lines under `indent`, each column but a row's last padded to
/// the widest of its column, three spaces apart, and the empty cells at a
/// row's end left out.
pub(crate) fn columns(rows: &[Vec<String>], indent: &str) -> String {
    let count = rows.iter().map(Vec::len).max().unwrap_or_default();
    let widths: Vec<usize> = (0..count)
        .map(|at| {
            rows.iter()
                .filter_map(|row| row.get(at))
                .map(|cell| cell.chars().count())
                .max()
                .unwrap_or_default()
        })
        .collect();
    let mut text = String::new();
    for row in rows {
        let last = row.iter().rposition(|cell| !cell.is_empty()).unwrap_or(0);
        let mut line = indent.to_owned();
        for (at, cell) in row.iter().enumerate().take(last + 1) {
            if at > 0 {
                line.push_str("   ");
            }
            if at == last {
                line.push_str(cell);
            } else {
                line.push_str(&format!("{cell:<width$}", width = widths[at]));
            }
        }
        text.push_str(line.trim_end());
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use weir_resident::kit::{self, Setup};

    use super::*;
    use crate::commands::follow::world::{Step, World, FIX};
    use crate::commands::printed;
    use crate::commands::support::{self, id, made_bolt, no_bolt, unit, AT, OTHER, ROLLWAY};

    /// A member, by their id.
    const ADA: &str = "mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40";
    /// An intent, by its version.
    const INTENT: &str = "rollways-work-has-one-owner@3c1d9e0a7b52";

    /// The arguments of `v4.BoltOwned` of the bolt `bolt` named `name` of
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

    /// The repository's line holds the open bolts A and B in that order, B
    /// held, though B's id comes first, A owned by a member as the drive's
    /// member for the repository, and a unit of it with no bolt is queued:
    /// the plan gives A with its owner, then B marked held with no owner
    /// recorded, each under its branch's policy and with its units, and the
    /// unit under the repository's units with no bolt.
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
                "after": null,
                "place": null,
                "signature": support::SIGNATURE,
                "at": AT,
            });
            support::write(&host, "v1.BoltMoved", moved).await;
            let hold = json!({"bolt": b, "by": "member-7f3a", "at": AT});
            support::write(&host, "v1.BoltHeld", hold).await;
            let owned = bolt_owned(&a, "bolt-a", Some(ADA), "drive", None);
            support::write(&host, "v4.BoltOwned", owned).await;

            let answer = plan(&mut host).await.unwrap();
            assert_eq!(
                answer.text,
                format!(
                    "{ROLLWAY}\n\
                     \x20 bolt bolt-a   open   the branch's policy\n\
                     \x20   goal: The goal of bolt-a.\n\
                     \x20   owner: {ADA}, the drive's member for {ROLLWAY}\n\
                     \x20   first    change   3 pts   queued\n\
                     \x20   second   change   3 pts   queued   waits for first\n\
                     \x20 bolt bolt-b   open   held   the branch's policy\n\
                     \x20   goal: The goal of bolt-b.\n\
                     \x20   owner: not recorded\n\
                     \x20   third   change   3 pts   queued\n\
                     \x20 no bolt\n\
                     \x20   tidy-up   {kind}   1 pt   queued\n",
                    kind = "chore"
                )
            );
            let repository = &answer.json["repositories"][0];
            assert_eq!(repository["bolts"][0]["name"], "bolt-a");
            assert_eq!(
                repository["bolts"][0]["owner"],
                json!({"member": ADA, "from": "drive", "intent": null})
            );
            assert_eq!(repository["bolts"][1]["name"], "bolt-b");
            assert_eq!(repository["bolts"][1]["held"], true);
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
            let printed = printed(&plan(&mut host).await, true);
            assert_eq!(printed.exit, 0);
            assert_eq!(printed.stderr, "");
            let value: Value = serde_json::from_str(&printed.stdout).unwrap();
            assert_eq!(
                value,
                json!({"repositories": [{
                    "repository": ROLLWAY,
                    "bolts": [{
                        "bolt": bolt,
                        "name": "the-bolt",
                        "goal": "The goal of the-bolt.",
                        "held": false,
                        "policy": null,
                        "approved": null,
                        "owner": null,
                        "merge": [],
                            "units": [{
                            "id": first,
                            "name": "first",
                            "kind": "change",
                            "words": "The words of first.",
                            "points": 3,
                            "state": "queued",
                            "claims": [support::CLAIM],
                            "waits": [],
                            "asks": [],
                            "owner": null,
                            "priority": null,
                        }],
                    }],
                    "merged": [],
                        "no_bolt": [],
                }], "passed_over": [], "run": idle([1, 0, 0])})
            );
        });
    }

    /// The open bolt `the-bolt` held by a member here, then by the member
    /// `m2` on another host's copy, as a sync leaves it: the text gives,
    /// after the repositories, the second hold's number, its event, the
    /// bolt by its name, `m2`, the other copy's client id, `bolt-held` and
    /// its words; and the JSON's `passed_over` gives the same, marked as no
    /// act of this host.
    #[test]
    fn a_hold_passed_over_that_another_host_took() {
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
            let hold = |by: &str| json!({"bolt": bolt, "by": by, "at": AT});
            support::write(&host, "v1.BoltHeld", hold("m1")).await;
            support::commit_on(&kit, OTHER, "v1.BoltHeld", hold("m2")).await;

            let answer = plan(&mut host).await.unwrap();
            let words = format!("bolt {bolt} (the-bolt) is held");
            assert_eq!(
                answer.text,
                format!(
                    "{ROLLWAY}\n\
                     \x20 bolt the-bolt   open   held   the branch's policy\n\
                     \x20   goal: The goal of the-bolt.\n\
                     \x20   owner: not recorded\n\
                     \x20   first   change   3 pts   queued\n\
                     \n\
                     passed over\n\
                     \x20 4   v1.BoltHeld   bolt the-bolt   by member m2   on host {OTHER}\n\
                     \x20     bolt-held: {words}\n"
                )
            );
            let printed = printed(&plan(&mut host).await, true);
            assert_eq!(printed.exit, 0);
            let value: Value = serde_json::from_str(&printed.stdout).unwrap();
            assert_eq!(
                value["passed_over"],
                json!([{
                    "number": 4,
                    "event": "v1.BoltHeld",
                    "proposal": null,
                    "bolt": bolt,
                    "unit": null,
                    "place": null,
                    "member": "m2",
                    "key": null,
                    "client": OTHER,
                    "this_host": false,
                    "rule": "bolt-held",
                    "words": words,
                }])
            );
        });
    }

    /// The store passed over a hold of an open bolt and a proposal made for
    /// a repository that a waiting proposal covers: the plan gives the hold
    /// among its acts passed over, naming the bolt by its name, and nothing
    /// of the proposal.
    #[test]
    fn a_hold_and_a_proposal_passed_over() {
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
            let hold = |by: &str| json!({"bolt": bolt, "by": by, "at": AT});
            support::write(&host, "v1.BoltHeld", hold("m1")).await;
            support::commit_on(&kit, OTHER, "v1.BoltHeld", hold("m2")).await;

            let answer = plan(&mut host).await.unwrap();
            let over = answer.json["passed_over"].as_array().unwrap();
            assert_eq!(over.len(), 1, "{over:?}");
            assert_eq!(over[0]["event"], "v1.BoltHeld");
            assert_eq!(over[0]["number"], 6);
            assert!(
                answer.text.ends_with(&format!(
                    "\npassed over\n  6   v1.BoltHeld   bolt the-bolt   by member m2   on host {OTHER}\n      bolt-held: bolt {bolt} (the-bolt) is held\n"
                )),
                "{}",
                answer.text
            );
            assert!(!answer.text.contains("v1.ProposalMade"), "{}", answer.text);
            assert!(!answer.text.contains(&id(0xa3)), "{}", answer.text);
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
            let answer = plan(&mut host).await.unwrap();
            assert!(!answer.text.contains("passed over"), "{}", answer.text);
            assert!(answer.text.ends_with("queued\n"), "{}", answer.text);
            let printed = printed(&plan(&mut host).await, true);
            let value: Value = serde_json::from_str(&printed.stdout).unwrap();
            assert_eq!(value["passed_over"], json!([]));
        });
    }

    /// The open bolt A is manual and approved at one head by `member-7f3a`,
    /// then at the same head by `member-91c2`, and the open bolt B has no
    /// policy: the text gives A manual, approved at the head's short id by
    /// both, and B under its branch's policy; the JSON gives A's `policy`
    /// `manual` and `approved` with the full artifact and both approvers,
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
                "v2.BoltPolicySet",
                json!({"bolt": a, "policy": "manual", "by": "member-7f3a", "at": AT}),
            )
            .await;
            let times = ["2026-12-12T09:30:00Z", "2026-12-12T09:40:00Z"];
            for (approver, at) in ["member-7f3a", "member-91c2"].into_iter().zip(times) {
                support::write(
                    &host,
                    "v2.BoltApproved",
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

            let answer = plan(&mut host).await.unwrap();
            let lines: Vec<&str> = answer
                .text
                .lines()
                .filter(|line| line.starts_with("  bolt "))
                .collect();
            assert_eq!(
                lines,
                [
                    "  bolt bolt-a   open   manual   approved at 4e1f0a2 by member-7f3a, member-91c2",
                    "  bolt bolt-b   open   the branch's policy",
                ]
            );
            let printed = printed(&plan(&mut host).await, true);
            let value: Value = serde_json::from_str(&printed.stdout).unwrap();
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
            support::write(&host, "v4.BoltOwned", owned).await;

            let printed = printed(&plan(&mut host).await, true);
            assert_eq!(printed.exit, 0, "{printed:?}");
            let value: Value = serde_json::from_str(&printed.stdout).unwrap();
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

    /// `rollway plan`, where one open bolt has no owner, from the drive,
    /// and the standing holds no owner of another: the first gives no
    /// owner, as the drive's choice for its repository, and the second that
    /// Rollway recorded no owner for it.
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
            support::write(&host, "v4.BoltOwned", owned).await;

            let answer = plan(&mut host).await.unwrap();
            assert_eq!(
                answer.text,
                format!(
                    "{ROLLWAY}\n\
                     \x20 bolt bolt-a   open   the branch's policy\n\
                     \x20   goal: The goal of bolt-a.\n\
                     \x20   owner: none, as the drive's choice for {ROLLWAY}\n\
                     \x20   first   change   3 pts   queued\n\
                     \x20 bolt bolt-b   open   the branch's policy\n\
                     \x20   goal: The goal of bolt-b.\n\
                     \x20   owner: not recorded\n\
                     \x20   second   change   3 pts   queued\n"
                )
            );
            let bolts = &answer.json["repositories"][0]["bolts"];
            assert_eq!(
                bolts[0]["owner"],
                json!({"member": null, "from": "drive", "intent": null})
            );
            assert_eq!(bolts[1]["owner"], Value::Null);
        });
    }

    /// `rollway plan`, then `rollway --json plan`, where an open bolt's
    /// owner, a member from `intent`, left the account, so that a
    /// `v5.BoltUnowned` left it with no owner: the text gives the bolt no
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
            support::write(&host, "v4.BoltOwned", owned).await;
            let unowned = json!({
                "bolt": bolt,
                "repository": ROLLWAY,
                "branch": "bolt/the-bolt",
                "member": ADA,
                "entry": format!("sha256:{}", "4d".repeat(32)),
                "units": [{"unit": id(0xc1), "name": "first"}],
                "at": support::AT,
            });
            support::write(&host, "v5.BoltUnowned", unowned).await;

            let answer = plan(&mut host).await.unwrap();
            assert!(
                answer
                    .text
                    .contains("    owner: none, as its owner left the account\n"),
                "{}",
                answer.text
            );
            let printed = printed(&plan(&mut host).await, true);
            assert_eq!(printed.exit, 0, "{printed:?}");
            let value: Value = serde_json::from_str(&printed.stdout).unwrap();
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
            let answer = plan(&mut host).await.unwrap();
            assert_eq!(
                answer.text,
                "the plan holds no open bolt and no unit in work\n"
            );
            let plan = json!({"repositories": [], "passed_over": [], "run": idle([0, 0, 0])});
            assert_eq!(answer.json, plan);
        });
    }

    /// What the plan of `host` tells a person first, and its `run`.
    async fn first(host: &mut Host) -> (String, Value) {
        let warned = support::warned(host);
        let answer = plan(host).await.unwrap();
        (warned.take(), answer.json["run"].clone())
    }

    /// The `run` of a plan that nothing runs, of `left`: how many units have
    /// their turn, how many have started, and how many bolts are to merge.
    fn idle(left: [usize; 3]) -> Value {
        let is_left = left.iter().sum::<usize>() > 0;
        let next: &[&str] = if is_left {
            &["rollway run --follow"]
        } else {
            &[]
        };
        json!({
            "at_work": false, "since_at": null, "with_turn": left[0], "started": left[1],
            "merges": left[2], "next": next,
        })
    }

    /// That nothing ever ran, and that `waits` for it.
    fn nothing(waits: &str) -> String {
        format!("Nothing runs on this drive, and {waits} for it. Start it: rollway run --follow\n")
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
                    "merges": 0, "next": [],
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

                support::with_the_cloud(&kit, &mut host);
                assert_eq!(first(&mut host).await, (String::new(), Value::Null));
            });
        }
    }

    /// A started unit, then its bolt's merge that is to come: of a manual
    /// bolt only once an approval of it verifies. An open bolt whose merge
    /// is not due gives no line, and neither does a held one.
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
                    "unit": only, "place": support::PLACE, "branch": "bolt/the-bolt", "at": AT,
                });
                support::write(&host, "v1.UnitStarted", started).await;
                assert_eq!(first(&mut host).await, one());

                if is_manual {
                    let by = "member-7f3a";
                    let policy = json!({"bolt": bolt, "policy": "manual", "by": by, "at": AT});
                    support::write(&host, "v2.BoltPolicySet", policy).await;
                }
                let head = "a".repeat(40);
                let merged = json!({
                    "unit": only, "branch": "bolt/the-bolt", "revision": head, "at": AT,
                });
                support::write(&host, "v1.UnitMerged", merged).await;
                if !is_manual {
                    assert_eq!(first(&mut host).await, merge());
                    let hold = json!({"bolt": bolt, "by": "member-7f3a", "at": AT});
                    support::write(&host, "v1.BoltHeld", hold).await;
                    assert_eq!(first(&mut host).await, none());
                    return;
                }
                assert_eq!(first(&mut host).await, none());
                let mut yes = json!({
                    "bolt": bolt, "artifact": head, "approver": "member-91c2", "at": AT,
                    "signature": support::SIGNATURE,
                });
                support::write(&host, "v2.BoltApproved", yes.clone()).await;
                assert_eq!(first(&mut host).await, none());
                yes["approver"] = json!("member-7f3a");
                yes.as_object_mut().unwrap().remove("signature");
                let yes = support::signed_by(&support::a_key(), yes);
                support::write(&host, "v2.BoltApproved", yes).await;
                assert_eq!(first(&mut host).await, merge());
            });
        }
    }

    /// A unit whose approval does not verify and one of a held bolt: a run
    /// would start neither, so the plan gives no line.
    #[test]
    fn nothing_runs_the_plan_that_a_run_would_not_start() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let bolt = id(0xb1);
            let units = [unit(&id(0xc1), Some(&bolt), "first", &[])];
            support::approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            let hold = json!({"bolt": bolt, "by": "member-7f3a", "at": AT});
            support::write(&host, "v1.BoltHeld", hold).await;
            let forged = id(0xa2);
            support::made(&host, &forged, &[], &[no_bolt(&id(0xc2), "tidy")]).await;
            let yes = json!({
                "proposal": forged, "answer": "approved", "changes": 0,
                "units": [{"unit": id(0xc2), "claims": []}], "notes": "",
                "signature": support::SIGNATURE, "at": AT,
            });
            support::write(&host, "v1.ProposalAnswered", yes).await;
            let none = (String::new(), idle([0, 0, 0]));
            assert_eq!(first(&mut host).await, none);
        });
    }

    /// Each unit gives the priority that it was launched with: one with a
    /// number, one with none, and one that no launch started. flume is read
    /// from the first of the launches on. Where flume does not answer, the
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

            let answer = plan(&mut host).await.unwrap();
            let repository = &answer.json["repositories"][0];
            let units = &repository["bolts"][0]["units"];
            assert_eq!(units[0]["priority"], 5, "{units}");
            assert_eq!(units[1]["priority"], Value::Null);
            assert_eq!(repository["no_bolt"][0]["name"], "tidy");
            assert_eq!(repository["no_bolt"][0]["priority"], Value::Null);
            // The bolt's place is flume's first launch, and `first` its second.
            let read = world.calls("launches").pop().unwrap();
            assert_eq!(read[read.len() - 2..], ["--after", "1"]);

            let reads = world.calls("launches").len();
            world.0.lock().unwrap().slow = Some(reads + 1);
            let answer = plan(&mut host).await.unwrap();
            let units = &answer.json["repositories"][0]["bolts"][0]["units"];
            assert_eq!(units[0]["priority"], Value::Null);
            assert_eq!(units[0]["priority_unread"], "the store is held");
            assert_eq!(units[1].get("priority_unread"), None);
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
                "unit": first, "place": support::PLACE, "branch": "bolt/the-bolt", "at": AT,
            });
            support::write(&host, "v1.UnitStarted", started).await;
            let merged = json!({
                "unit": first, "branch": "bolt/the-bolt", "revision": "a".repeat(40), "at": AT,
            });
            support::write(&host, "v1.UnitMerged", merged).await;
            flume::submit(&world, "/clones/rollway".as_ref(), "bolt--the-bolt").unwrap();
            let fixes = json!([{"name": "the-bolt-1", "place": FIX, "ended": "live"}]);
            world.goes("bolt--the-bolt", &[Step::Is(json!({"fixes": fixes}))]);
            let asks = json!({"waiting_on": {
                "act": "retry", "stage": "code", "why": "answer", "words": "Which color?",
            }});
            world.goes(FIX, &[Step::Is(asks)]);
            let answer = plan(&mut host).await.unwrap();
            let line = format!("at code  Which color?: flume retry {FIX} --stage code");
            assert!(answer.text.contains(&line), "{}", answer.text);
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
                    "unit": unit, "place": support::PLACE, "branch": branch, "at": AT,
                });
                support::write(&host, "v1.UnitStarted", started).await;
            }
            let asks = Step::Is(json!({"waiting_on": {
                "act": "retry", "stage": "code", "why": "answer", "words": "Which color?",
            }}));
            world.goes("change--first", std::slice::from_ref(&asks));
            world.goes("chore--tidy", &[asks]);
            let answer = plan(&mut host).await.unwrap();
            for (kind, name) in [("change", "first"), ("chore", "tidy")] {
                let line =
                    format!("at code  Which color?: flume retry {kind}--{name} --stage code");
                assert!(answer.text.contains(&line), "{}", answer.text);
            }
            let repository = &answer.json["repositories"][0];
            for unit in [
                &repository["bolts"][0]["units"][0],
                &repository["no_bolt"][0],
            ] {
                assert_eq!(unit["asks"][0]["words"], "Which color?");
            }

            // One whose words alone are late is said to wait, and the next one
            // is asked for.
            world.0.lock().unwrap().takes = Some(std::time::Duration::from_secs(60));
            world.0.lock().unwrap().line_takes = None;
            let answer = plan(&mut host).await.unwrap();
            let lines: Vec<&str> = answer.text.lines().collect();
            assert_eq!(lines.iter().filter(|line| **line == SLOW_WORK).count(), 1);
            for name in ["change--first", "chore--tidy"] {
                let line = format!("whose words flume gives here: flume status {name}");
                assert!(answer.text.contains(&line), "{}", answer.text);
            }
            assert!(!answer.text.contains("still going"), "{}", answer.text);
            world.0.lock().unwrap().takes = None;

            world.goes("change--first", &[Step::Slow]);
            let before = world.calls("status").len();
            let answer = plan(&mut host).await.unwrap();
            assert_eq!(world.calls("status").len(), before + 1);
            let unit = &answer.json["repositories"][0]["bolts"][0]["units"][0];
            assert_eq!(unit["asks"], json!([]));
            assert_eq!(answer.json["slow"], SLOW_WORK);
            assert_eq!(answer.text.matches(SLOW_WORK).count(), 1);
            for lost in ["not recorded change", "not read", "still going"] {
                assert!(!answer.text.contains(lost), "{lost}: {}", answer.text);
            }
        });
    }
}

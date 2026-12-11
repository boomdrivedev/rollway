//! `rollway plan`: each repository's line of open bolts, with their units,
//! and its chores, as the host's copy holds them, then each act on a bolt
//! or a unit that the store passed over
//! (each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows).

use std::collections::BTreeSet;

use rollway_rules::{Plan, Unit, UnitState};
use serde_json::{json, Value};

use super::{Answer, Host, Outcome, Refused};
use crate::passed;
use crate::store::tables::PassedOver;

/// The plan of the host's store: each repository with an open bolt or a
/// chore in work, by its name; its open bolts in the order of its line,
/// each with its units; and its queued and started chores; then each act on
/// a bolt or a unit that the store passed over, in the store's order.
pub async fn plan(host: &mut Host) -> Outcome {
    let (standing, over, client) = host
        .store
        .reading(|reading| {
            Ok((
                reading.standing()?,
                reading.passed_over()?,
                reading.client().to_owned(),
            ))
        })
        .await
        .map_err(Refused::Words)?;
    Ok(drawn(&standing.plan, &over, &client))
}

/// The answer that draws `plan`, with the acts of `over` on a bolt or a
/// unit, as read by the copy whose client id is `client`.
pub fn drawn(plan: &Plan, over: &[PassedOver], client: &str) -> Answer {
    let mut repositories: BTreeSet<&str> = plan
        .lines
        .iter()
        .filter(|(_, line)| !line.is_empty())
        .map(|(repository, _)| repository.as_str())
        .collect();
    repositories.extend(
        chores(plan, None)
            .into_iter()
            .map(|unit| unit.repository.as_str()),
    );
    let mut text = String::new();
    let mut listed = Vec::new();
    for repository in repositories {
        text.push_str(&format!("{repository}\n"));
        let mut bolts = Vec::new();
        for bolt in line(plan, repository) {
            let units = units_of(plan, &bolt.bolt);
            let held = if bolt.held { "   held" } else { "" };
            text.push_str(&format!("  bolt {}   open{held}\n", bolt.name));
            text.push_str(&format!("    goal: {}\n", bolt.goal));
            let rows: Vec<Vec<String>> = units.iter().map(|unit| unit_row(plan, unit)).collect();
            text.push_str(&columns(&rows, "    "));
            bolts.push(json!({
                "bolt": bolt.bolt,
                "name": bolt.name,
                "goal": bolt.goal,
                "held": bolt.held,
                "units": units.iter().map(|unit| unit_json(plan, unit)).collect::<Vec<_>>(),
            }));
        }
        let chores = chores(plan, Some(repository));
        if !chores.is_empty() {
            text.push_str("  chores\n");
            let rows: Vec<Vec<String>> = chores.iter().map(|unit| unit_row(plan, unit)).collect();
            text.push_str(&columns(&rows, "    "));
        }
        listed.push(json!({
            "repository": repository,
            "bolts": bolts,
            "chores": chores.iter().map(|unit| unit_json(plan, unit)).collect::<Vec<_>>(),
        }));
    }
    if listed.is_empty() {
        text.push_str("the plan holds no open bolt and no chore in work\n");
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

/// The open bolts of `repository`, in the order of its line.
fn line<'a>(plan: &'a Plan, repository: &str) -> Vec<&'a rollway_rules::Bolt> {
    plan.lines
        .get(repository)
        .map(|line| line.iter().filter_map(|id| plan.bolt(id)).collect())
        .unwrap_or_default()
}

/// The units of the bolt `bolt`, by name.
fn units_of<'a>(plan: &'a Plan, bolt: &str) -> Vec<&'a Unit> {
    let mut units: Vec<&Unit> = plan
        .units
        .iter()
        .filter(|unit| unit.bolt.as_deref() == Some(bolt))
        .collect();
    units.sort_by(|a, b| (&a.name, &a.id).cmp(&(&b.name, &b.id)));
    units
}

/// The queued and started chores of `repository`, or of every repository,
/// by name.
fn chores<'a>(plan: &'a Plan, repository: Option<&str>) -> Vec<&'a Unit> {
    let mut chores: Vec<&Unit> = plan
        .units
        .iter()
        .filter(|unit| {
            unit.bolt.is_none()
                && unit.in_work()
                && repository.is_none_or(|repository| unit.repository == repository)
        })
        .collect();
    chores.sort_by(|a, b| (&a.name, &a.id).cmp(&(&b.name, &b.id)));
    chores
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
fn unit_row(plan: &Plan, unit: &Unit) -> Vec<String> {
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
/// name.
fn unit_json(plan: &Plan, unit: &Unit) -> Value {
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
    use crate::commands::printed;
    use crate::commands::support::{self, chore, id, made_bolt, unit, AT, OTHER, ROLLWAY};

    /// The repository's line holds the open bolts A and B in that order, B
    /// held, though B's id comes first, and a chore of the repository is
    /// queued: the plan gives A, then B marked held, each with its units,
    /// and the chore under the repository's chores.
    #[test]
    fn two_open_bolts_and_a_chore() {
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
                    chore(&task, "tidy-up"),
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

            let answer = plan(&mut host).await.unwrap();
            assert_eq!(
                answer.text,
                format!(
                    "{ROLLWAY}\n\
                     \x20 bolt bolt-a   open\n\
                     \x20   goal: The goal of bolt-a.\n\
                     \x20   first    change   3 pts   queued\n\
                     \x20   second   change   3 pts   queued   waits for first\n\
                     \x20 bolt bolt-b   open   held\n\
                     \x20   goal: The goal of bolt-b.\n\
                     \x20   third   change   3 pts   queued\n\
                     \x20 chores\n\
                     \x20   tidy-up   chore   1 pt   queued\n"
                )
            );
            let repository = &answer.json["repositories"][0];
            assert_eq!(repository["bolts"][0]["name"], "bolt-a");
            assert_eq!(repository["bolts"][1]["name"], "bolt-b");
            assert_eq!(repository["bolts"][1]["held"], true);
            assert_eq!(repository["chores"][0]["name"], "tidy-up");
        });
    }

    /// `rollway --json plan` of a plan with one open bolt exits 0, and
    /// standard output holds one JSON value that names the bolt.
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
                        "units": [{
                            "id": first,
                            "name": "first",
                            "kind": "change",
                            "words": "The words of first.",
                            "points": 3,
                            "state": "queued",
                            "claims": [support::CLAIM],
                            "waits": [],
                        }],
                    }],
                    "chores": [],
                }], "passed_over": []})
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
                     \x20 bolt the-bolt   open   held\n\
                     \x20   goal: The goal of the-bolt.\n\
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

    #[test]
    fn an_empty_plan() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let answer = plan(&mut host).await.unwrap();
            assert_eq!(
                answer.text,
                "the plan holds no open bolt and no chore in work\n"
            );
            assert_eq!(answer.json, json!({"repositories": [], "passed_over": []}));
        });
    }
}

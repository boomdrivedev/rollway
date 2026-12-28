//! Which claims of an ask were planned already, or need no work, by the one
//! function that a cloud asks too ([`rollway_rules::waiting`]). An ask says
//! it and launches its run all the same: a member may ask again.
//!
//! The plan and its proposals come from Rollway's store, where the drive has
//! one, and the planning runs from the places that flume holds on this host,
//! each with the files that its run left. A run of another host that planned
//! every due rule of the repository left the entry of Boom to which it did in
//! Rollway's store, also where it found nothing to build.

use rollway_rules::waiting::{
    waiting, Accepted, Binds, CameTo, Given, Is, Named, PlannedTo, Run, Stands,
};
use rollway_rules::UnitState;
use serde_json::json;

use super::ask::{ended, planned, Ended, KIND};
use super::follow::Followed;
use super::planning::Proposed;
use super::{Answer, Host};
use crate::boom;
use crate::flume::{self, Listed};
use crate::planning::commit::{self, FOUND, PROPOSED};
use crate::planning::find::Found;
use crate::planning::open::OpenPlan;

/// Adds to `answer`, that of an ask which launched `run`, each of its claims
/// that was planned already, that needs no work, or that another run plans
/// now. What does not read is said too, and refuses nothing: the run is
/// launched.
pub async fn told(host: &Host, answer: &mut Answer, run: &Followed) {
    let claims = run.given.as_ref().map_or(&[][..], |given| &given.claims);
    let mut unread = Vec::new();
    let (units, planned_to) = held(host, &run.repository).await.unwrap_or_else(|why| {
        unread.push(why);
        (Vec::new(), None)
    });
    let runs = runs(host, run, claims).unwrap_or_else(|why| {
        unread.push(why);
        Vec::new()
    });
    let mut rules = Vec::new();
    for claim in claims {
        // Boom is asked only where a run planned to an entry of its store.
        let accepted_in = match planned_to {
            Some(_) => boom::accepted_in(&*host.run, claim, host.store.drive().as_str()),
            None => Ok(None),
        };
        rules.push(Accepted {
            rule: claim.clone(),
            binds: Binds::Repositories(vec![run.repository.clone()]),
            accepted_in: accepted_in.unwrap_or_else(|why| {
                unread.push(why);
                None
            }),
            // An ask launches its run whatever stands in the rule's way, and
            // refuses a rule with no intent in progress itself.
            intents: Vec::new(),
            held_in: Vec::new(),
        });
    }
    let planned = planned_to.map(|boom_point| PlannedTo {
        repository: run.repository.clone(),
        boom_point,
    });
    let stands = waiting(&Given {
        rules,
        repositories: vec![run.repository.clone()],
        units: vec![Named {
            repository: run.repository.clone(),
            rules: units,
            state: None,
        }],
        runs,
        planned: planned.into_iter().collect(),
    });
    let mut already: Vec<&Stands> = Vec::new();
    for stands in &stands.rules {
        let Stands {
            rule, repository, ..
        } = stands;
        let words = match stands.is {
            Is::Planned => format!("{rule} is planned already in {repository}\n"),
            Is::NoWork => {
                format!("an earlier planning run found that {rule} needs no work in {repository}\n")
            }
            Is::Planning => format!("another planning run plans {rule} in {repository} now\n"),
            // The ask is the member's press that each of them waits for.
            Is::Waits | Is::Failed | Is::Later { .. } => continue,
        };
        answer.text.push_str(&words);
        already.push(stands);
    }
    answer.json["already"] = json!(already);
    if !unread.is_empty() {
        let why = unread.join("; ");
        answer.text.push_str(&format!(
            "it is not known whether each claim was planned already: {why}\n"
        ));
        answer.json["already_unread"] = json!(why);
    }
}

/// The rules that the units of `repository` name: those of the plan but the
/// dropped ones, and those of the proposal that waits but the ones that a
/// member sent back; and the entry of Boom's store to which a run planned
/// every due rule of it, or none. A drive with no store has neither, and none
/// is made.
async fn held(host: &Host, repository: &str) -> Result<(Vec<String>, Option<u64>), String> {
    if !host.store.is_there() {
        return Ok((Vec::new(), None));
    }
    let (standing, answers, planned_to) = host
        .store
        .reading(|reading| {
            Ok((
                reading.standing()?,
                reading.part_answers()?,
                reading.planned_to(repository)?,
            ))
        })
        .await?;
    let open = OpenPlan::of(&standing, repository, &answers);
    let planned = standing.plan.units.iter();
    let planned =
        planned.filter(|unit| unit.repository == repository && unit.state != UnitState::Dropped);
    let proposed = open.units.iter().filter(|held| held.covers());
    let units = planned.chain(proposed.map(|held| &held.unit));
    let rules = units.flat_map(|unit| unit.claims.clone()).collect();
    Ok((rules, planned_to))
}

/// Each planning run of the host's drive on this host, but `own`, that was
/// given one of `claims` in the repository of `own`, with those claims.
fn runs(host: &Host, own: &Followed, claims: &[String]) -> Result<Vec<Run>, String> {
    let kind = flume::place_name(KIND, "");
    let mut runs = Vec::new();
    for listed in flume::list(&*host.run)? {
        if !listed.name.starts_with(&kind) || listed.name == own.place {
            continue;
        }
        let given = given(host, &listed, &own.repository);
        let given = given.into_iter().filter(|rule| claims.contains(rule));
        let given: Vec<String> = given.collect();
        if !given.is_empty() {
            runs.extend(came_to(host, &listed, &own.repository, given)?);
        }
    }
    Ok(runs)
}

/// The rules that the planning run in `listed` was given to plan in
/// `repository`, by what its find left; none where it left nothing that
/// reads or is another drive's.
fn given(host: &Host, listed: &Listed, repository: &str) -> Vec<String> {
    let found = commit::read(listed.place.as_ref(), FOUND).ok().flatten();
    let found = found.and_then(|text| serde_json::from_str::<Found>(&text).ok());
    let found = found.filter(|found| found.drive == host.store.drive().as_str());
    let due = found.into_iter().flat_map(|found| found.due);
    due.filter(|due| due.repository == repository)
        .map(|due| due.rule)
        .collect()
}

/// What the run in `listed` came to for `rules` of `repository`. It can find
/// that one needs no work and write a plan for another, and is then given
/// once for each.
fn came_to(
    host: &Host,
    listed: &Listed,
    repository: &str,
    rules: Vec<String>,
) -> Result<Vec<Run>, String> {
    let run = |rules: Vec<String>, came_to| Run {
        repository: repository.to_owned(),
        rules,
        came_to,
    };
    let place = flume::status(&*host.run, &listed.repository, &listed.place)?;
    match ended(place.as_ref()) {
        Ended::No => return Ok(vec![run(rules, CameTo::GoesOn)]),
        Ended::Failed(_) => return Ok(vec![run(rules, CameTo::Failed)]),
        Ended::Over(_) => {}
    }
    let folder = listed.place.as_ref();
    let left = planned(folder).unwrap_or_default();
    let needs_none = |rule: &String| {
        let mut none = left.nothing_to_build().iter();
        none.any(|none| none.repository == repository && none.rule == *rule)
    };
    let (none, others): (Vec<String>, Vec<String>) = rules.into_iter().partition(needs_none);
    let proposed = commit::read(folder, PROPOSED).ok().flatten();
    let proposed = proposed.and_then(|text| serde_json::from_str::<Proposed>(&text).ok());
    let has_written =
        proposed.is_some_and(|made| made.proposal.is_some() || !made.changes.is_empty());
    let wrote = if has_written {
        CameTo::WrotePlan
    } else {
        CameTo::Failed
    };
    Ok(vec![run(none, CameTo::FoundNothing), run(others, wrote)])
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use serde_json::Value;
    use weir_resident::kit::{self, Answer as Said, Kit, Scripted, Setup};

    use super::*;
    use crate::commands::follow::Given as Asked;
    use crate::commands::support::{self, id, no_bolt, CLAIM, ROLLWAY};
    use crate::drive::local;
    use crate::store::open;

    const FOLDER: &str = "/clones/rollway";

    /// The run of an ask that names [`CLAIM`].
    fn asked() -> Followed {
        Followed {
            repository: ROLLWAY.to_owned(),
            place: "plan--ask-2".to_owned(),
            name: "planning".to_owned(),
            id: None,
            folder: FOLDER.into(),
            given: Some(Asked {
                plans: true,
                claims: vec![CLAIM.to_owned()],
            }),
            drop_command: None,
        }
    }

    /// The place of an earlier run that was given [`CLAIM`], with the files
    /// `files` beside what its find left.
    fn left(kit: &Kit, files: &[(&str, Value)]) -> String {
        let place = kit.state().join("place");
        let folder = place.join(commit::FOLDER);
        std::fs::create_dir_all(&folder).unwrap();
        let found = json!({
            "drive": "local", "point": 0, "marked": [], "changed": [], "held": [],
            "elaborations": [], "unplanned": [],
            "due": [{"repository": ROLLWAY, "rule": CLAIM, "is": "new", "on": []}],
        });
        for (file, value) in [&[(FOUND, found)], files].concat() {
            std::fs::write(folder.join(file), value.to_string()).unwrap();
        }
        place.display().to_string()
    }

    /// A flume that holds the ask's own place and that of the earlier run
    /// `earlier`, which stands as `status` gives.
    fn flume(earlier: Option<(&str, Value)>) -> Scripted {
        let flume = Scripted::default();
        let says = |arguments: &[&str], answer: Value| {
            flume.script("flume", arguments, Said::code(0).stdout(answer.to_string()));
        };
        let listed =
            |place: &str, name: &str| json!({"place": place, "repository": FOLDER, "name": name});
        let mut places = vec![listed("/places/own", "plan--ask-2")];
        if let Some((place, status)) = earlier {
            places.push(listed(place, "plan--ask-1"));
            says(
                &["status", place, "--json", "--repository", FOLDER],
                json!({"status": {"places": [status]}}),
            );
        }
        says(&["list", "--json"], json!({"list": {"places": places}}));
        flume
    }

    /// What an ask adds to its answer on `host`.
    async fn added(host: &Host) -> Answer {
        let mut answer = Answer {
            text: String::new(),
            json: json!({}),
        };
        told(host, &mut answer, &asked()).await;
        answer
    }

    /// A drive with no store and no earlier run: the ask adds no words, and
    /// makes no store.
    #[test]
    fn a_new_claim() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            host.run = Box::new(flume(None));
            let answer = added(&host).await;
            assert_eq!(answer.text, "");
            assert_eq!(answer.json, json!({"already": []}));
            for folder in [kit.data(), kit.state()] {
                assert!(!open::folder(folder, &local()).exists());
            }
        });
    }

    #[test]
    fn a_claim_that_a_waiting_unit_names() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            host.run = Box::new(flume(None));
            let mut unit = no_bolt(&id(0xc1), "tidy");
            unit["claims"] = json!([CLAIM]);
            support::made(&host, &id(0xa1), &[], &[unit]).await;
            let answer = added(&host).await;
            assert_eq!(
                answer.text,
                format!("{CLAIM} is planned already in {ROLLWAY}\n")
            );
            assert_eq!(answer.json["already"][0]["is"], "planned");
        });
    }

    /// A run of another host planned every due rule of the repository to an
    /// entry of Boom: a claim accepted at it is planned already, and one
    /// accepted after it is not.
    #[test]
    fn a_claim_that_a_run_of_another_host_planned() {
        for (accepted_in, is_planned) in [(4725, true), (4726, false)] {
            kit::run(Setup::default(), move |kit| async move {
                let mut host = support::host(&kit, "");
                let planned = json!({
                    "repositories": [ROLLWAY], "place": null, "boom_point": 4725, "at": support::AT,
                });
                support::write(&host, "v3.RepositoriesPlanned", planned).await;
                let programs = flume(None);
                let shown = json!({"decided_in": accepted_in}).to_string();
                let shows = ["show", CLAIM, "--json"];
                programs.script("boom", &shows, Said::code(0).stdout(shown));
                host.run = Box::new(programs);
                let words = if is_planned {
                    format!("{CLAIM} is planned already in {ROLLWAY}\n")
                } else {
                    String::new()
                };
                assert_eq!(added(&host).await.text, words);
            });
        }
    }

    /// An earlier run of this host by what it came to: it found nothing to
    /// build, it wrote a plan, it goes on, and it failed, of which the ask
    /// says nothing.
    #[test]
    fn a_claim_of_an_earlier_run() {
        let over = json!({"statechart": {"over": true}});
        let none = json!({"new": null, "held": [], "nothing_to_build": [{
            "repository": ROLLWAY, "rule": CLAIM, "intents": [], "why": "It holds.",
        }]});
        let wrote = json!({"proposal": id(0xa1), "changes": [], "elaborations": []});
        let retry = json!({"waiting_on": {"act": "retry", "why": "failed"}});
        let cases = [
            (
                vec![("planned.json", none)],
                over.clone(),
                format!("an earlier planning run found that {CLAIM} needs no work in {ROLLWAY}\n"),
            ),
            (
                vec![(PROPOSED, wrote)],
                over,
                format!("{CLAIM} is planned already in {ROLLWAY}\n"),
            ),
            (
                vec![],
                json!({}),
                format!("another planning run plans {CLAIM} in {ROLLWAY} now\n"),
            ),
            (vec![], retry, String::new()),
        ];
        for (files, status, words) in cases {
            kit::run(Setup::default(), |kit| async move {
                let place = left(&kit, &files);
                assert!(Path::new(&place).exists());
                let mut host = support::host(&kit, "");
                host.run = Box::new(flume(Some((&place, status))));
                assert_eq!(added(&host).await.text, words);
            });
        }
    }

    /// A flume that does not run: the ask says that it is not known, and is
    /// not refused.
    #[test]
    fn a_flume_that_does_not_answer() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            host.run = Box::new(Scripted::default());
            let answer = added(&host).await;
            assert!(
                answer.text.starts_with("it is not known"),
                "{}",
                answer.text
            );
            assert!(answer.json["already_unread"].is_string());
        });
    }
}

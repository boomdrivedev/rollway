//! Which claims of an ask were planned already, or need no work, by the one
//! function that a cloud asks too ([`rollway_rules::waiting`]). An ask says
//! it and launches its run all the same: a member may ask again.
//!
//! The plan and its proposals come from Rollway's store, where the drive has
//! one, and the planning runs from the places that flume holds on this host,
//! each with the files that its run left. A run of another host that planned
//! every due rule of the repository left the entry of Boom to which it did in
//! Rollway's store, also where it found nothing to build.

use std::collections::BTreeSet;

use rollway_brief::{Claim, IntentState};
use rollway_rules::waiting::{
    can_be_superseded, waiting, Accepted, Binds, CameTo, Given, IntentIs, Is, JudgedIn, Named,
    PlannedTo, Run, Stands, UnitIs,
};
use rollway_rules::{Change, Does, Standing, UnitState};
use serde_json::json;

use super::amendments::with_newest_in;
use super::ask::{ended, planned, Ended, KIND};
use super::follow::Followed;
use super::planning::Proposed;
use super::{Answer, Host};
use crate::boom;
use crate::flume::{self, Listed};
use crate::pages;
use crate::planning::commit::{self, FOUND, PROPOSED};
use crate::planning::find::Found;
use crate::planning::started::{self, Started};
use crate::planning::walk::{record_name, sent_back};

/// Adds to `answer`, that of an ask which launched `run`, each of its claims
/// that was planned already, that needs no work or that another run plans
/// now. What does not read is said too, and refuses nothing: the run is
/// launched.
pub async fn told(host: &Host, answer: &mut Answer, run: &Followed) {
    let claims = run.given.as_ref().map_or(&[][..], |given| &given.claims);
    let mut unread = Vec::new();
    // The ask's answer holds the brief that it launched, with what Boom says of
    // each claim's intents and each amendment that was refused.
    let brief = rollway_brief::read(&answer.json["brief"].to_string()).ok();
    let refused = brief.iter().flat_map(|brief| &brief.refused_amendments);
    let refused = refused.cloned().collect();
    let held = held(host, &run.repository, &refused).await;
    let ((units, a_proposal_waits), planned_to, not_in_force) = held.unwrap_or_else(|why| {
        unread.push(why);
        ((Vec::new(), false), None, None)
    });
    unread.extend(not_in_force);
    let rests_on = units.iter().filter(|unit| {
        let in_work = [
            UnitIs::Queued,
            UnitIs::WaitsForPlanning,
            UnitIs::Started,
            UnitIs::CameBack,
        ];
        unit.state.is_some_and(|state| in_work.contains(&state))
    });
    let rests_on: Vec<Vec<String>> = rests_on.map(|unit| unit.rules.clone()).collect();
    let runs = runs(host, run, claims).unwrap_or_else(|why| {
        unread.push(why);
        Vec::new()
    });
    let briefed = brief.iter().flat_map(|brief| &brief.repositories);
    let briefed: Vec<&Claim> = briefed
        .filter(|due| due.repository == run.repository)
        .flat_map(|due| &due.claims)
        .collect();
    let mut rules = Vec::new();
    for claim in claims {
        // Boom is asked only where a run planned to an entry of its store.
        let accepted_in = match planned_to {
            Some(_) => boom::accepted_in(&*host.run, claim, host.store.drive().as_str()),
            None => Ok(None),
        };
        let accepted_in = accepted_in.unwrap_or_else(|why| {
            unread.push(why);
            None
        });
        let of_brief = briefed.iter().find(|one| one.claim == *claim);
        let mut accepted = accepted(claim, &run.repository, of_brief.copied(), accepted_in);
        // Asked where the find asks it too: a claim of another name that a unit in
        // work names can be the older one, whatever else is named.
        let mut in_work = rests_on.iter();
        if in_work.any(|rules| can_be_superseded(claim, rules)) {
            match boom::superseded(&*host.run, claim, host.store.drive().as_str()) {
                Ok(older) => {
                    let names = older.iter().map(|older| record_name(older).to_owned());
                    accepted.supersedes = names.collect();
                }
                Err(why) => unread.push(why),
            }
        }
        rules.push(accepted);
    }
    let planned = planned_to.map(|boom_point| PlannedTo {
        repository: run.repository.clone(),
        boom_point,
    });
    let stands = waiting(&Given {
        rules,
        repositories: vec![run.repository.clone()],
        units,
        proposal_waits_in: a_proposal_waits
            .then(|| run.repository.clone())
            .into_iter()
            .collect(),
        runs,
        planned: planned.into_iter().collect(),
        // An ask waits for no other rule's answer.
        ..Given::default()
    });
    let mut already: Vec<&Stands> = Vec::new();
    for stands in &stands.rules {
        let Stands {
            rule, repository, ..
        } = stands;
        let words = match &stands.is {
            Is::Planned => format!("{rule} is planned already in {repository}"),
            Is::NoWork => {
                format!("an earlier planning run found that {rule} needs no work in {repository}")
            }
            Is::Planning => format!("another planning run plans {rule} in {repository} now"),
            // The ask is the member's own start, which no rule waits before,
            // and it launches its run whatever stands in a rule's way.
            Is::Waits | Is::Failed | Is::Later { .. } => continue,
        };
        answer.then(pages::plain(&words));
        already.push(stands);
    }
    answer.json["already"] = json!(already);
    if !unread.is_empty() {
        let why = unread.join("; ");
        answer.then(pages::plain(&format!(
            "it is not known whether each claim was planned already: {why}"
        )));
        answer.json["already_unread"] = json!(why);
    }
}

/// The rule `rule` as [`waiting`] is given it for `repository`: the states of
/// its intents as `claim`, the brief's, gives them, and how Boom's store on this
/// computer says that it was judged. With no `claim` its intents are not known,
/// so neither is given. A terminal has no broker, and an ask is the member's own
/// start, so nothing is given as older than one.
fn accepted(
    rule: &str,
    repository: &str,
    claim: Option<&Claim>,
    accepted_in: Option<u64>,
) -> Accepted {
    let intents = claim.iter().flat_map(|claim| &claim.intents);
    let intents = intents.map(|intent| match intent.state {
        IntentState::Proposed => IntentIs::Proposed,
        IntentState::InProgress => IntentIs::InProgress,
        IntentState::Done => IntentIs::Done,
        IntentState::Canceled => IntentIs::Canceled,
    });
    let has_held = claim.is_some_and(|claim| claim.held);
    let judged = claim.map(|_| JudgedIn {
        repository: repository.to_owned(),
        is: boom::JUDGED,
    });
    Accepted {
        rule: rule.to_owned(),
        binds: Binds::Repositories(vec![repository.to_owned()]),
        accepted_in,
        supersedes: Vec::new(),
        intents: intents.collect(),
        held_in: has_held
            .then(|| repository.to_owned())
            .into_iter()
            .collect(),
        judged: judged.into_iter().collect(),
        older_than_broker: false,
    }
}

/// What [`units`] gives of a repository, the entry of Boom's store to which a run
/// planned every due rule of it, or none, and why Boom does not say of each queued
/// unit whether it waits for planning.
type Read = ((Vec<Named>, bool), Option<u64>, Option<String>);

/// What the store and Boom give of `repository`. A drive with no store has none of
/// it, and none is made. `refused` are the amendments that were refused, as the
/// ask's brief names them.
async fn held(host: &Host, repository: &str, refused: &BTreeSet<String>) -> Result<Read, String> {
    if !host.store.is_there() {
        return Ok(((Vec::new(), false), None, None));
    }
    let ((standing, starts), amended, planned_to) = host
        .store
        .reading(|reading| {
            let planned_to = reading.planned_to(repository)?;
            let plan = (reading.standing()?, reading.starts()?);
            Ok((plan, reading.amendments()?, planned_to))
        })
        .await?;
    let drive = host.store.drive().as_str();
    let started = started::started(drive, (&standing, &starts), &amended, refused);
    let standing = standing.with_amended(&standing.amended_tries(&amended, refused));
    let (standing, unread) = with_newest_in(&*host.run, standing, repository, drive);
    let units = units(&standing, repository, &started);
    Ok((units, planned_to, unread))
}

/// What [`waiting`] is given of the units of `repository` in `standing`, and
/// whether a proposal waits there: each unit of the plan as the plan holds it,
/// but one of `started` as its attempt leaves it, and one that waits for planning
/// before it starts as that, each that the waiting proposal adds or changes as the
/// proposal leaves it, and each that a proposal added and that is in neither, as
/// dropped. One that a yes dropped from the plan is told apart, also while the rest
/// of its proposal waits, since the rules that it named lost their work with it.
fn units(standing: &Standing, repository: &str, started: &[Started]) -> (Vec<Named>, bool) {
    let named = |rules: &[String], state| Named {
        repository: repository.to_owned(),
        rules: rules.to_vec(),
        state: Some(state),
        older_than_broker: false,
        // An ask launches its run however many runs there were.
        since: None,
    };
    let of_plan = || {
        let units = standing.plan.units.iter();
        units.filter(|unit| unit.repository == repository)
    };
    let proposals = standing.proposals.iter();
    let dropped_by_plan: BTreeSet<String> = proposals
        .filter_map(|proposal| standing.dropped_by_yes(&proposal.proposal))
        .flatten()
        .collect();
    let mut ids: BTreeSet<&str> = of_plan().map(|unit| unit.id.as_str()).collect();
    let mut units: Vec<Named> = of_plan()
        .map(|unit| {
            let state = match unit.state {
                UnitState::Queued if standing.waits_for_planning(unit) => UnitIs::WaitsForPlanning,
                UnitState::Queued => UnitIs::Queued,
                UnitState::Started => UnitIs::Started,
                UnitState::CameBack => UnitIs::CameBack,
                UnitState::Merged => UnitIs::Merged,
                UnitState::Dropped if dropped_by_plan.contains(&unit.id) => UnitIs::DroppedByPlan,
                UnitState::Dropped => UnitIs::Dropped,
            };
            let mut started = started.iter();
            let now = started.find(|one| one.unit == unit.id);
            named(now.map_or(&unit.claims, |now| &now.claims), state)
        })
        .collect();
    let mut proposals = standing.proposals.iter();
    let waits = proposals.find(|proposal| proposal.waits() && proposal.covers(repository));
    let left = waits
        .and_then(|proposal| standing.proposed(&proposal.proposal, proposal.last_change()))
        .map_or_else(Vec::new, |proposed| proposed.units);
    let back = waits.map_or_else(Vec::new, |proposal| {
        sent_back(standing, &proposal.proposal, &[])
    });
    let is_back = |id: &str| {
        let mut touched = back
            .iter()
            .flat_map(|part| part.units.iter().chain(&part.touched));
        touched.any(|unit| unit.id == id)
    };
    for unit in left.iter().filter(|unit| unit.repository == repository) {
        if unit.does == Does::Drop {
            continue;
        }
        ids.insert(&unit.id);
        let state = if is_back(&unit.id) {
            UnitIs::SentBack
        } else {
            UnitIs::Queued
        };
        units.push(named(&unit.claims, state));
    }
    for proposal in &standing.proposals {
        let made = proposal.units.iter().filter(|unit| unit.does == Does::Add);
        let made = made.map(|unit| (&unit.id, &unit.repository, &unit.claims));
        let joined = proposal
            .changes
            .iter()
            .filter_map(|made| match &made.change {
                Change::Add { unit } => Some((&unit.id, &unit.repository, &unit.claims)),
                _ => None,
            });
        for (id, of, claims) in made.chain(joined) {
            if of == repository && !ids.contains(id.as_str()) {
                units.push(named(claims, UnitIs::Dropped));
            }
        }
    }
    (units, waits.is_some())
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
/// `repository`, by what its find left, but those that it left for later, at the
/// find or at its end; none where it left nothing that reads or is another
/// drive's.
fn given(host: &Host, listed: &Listed, repository: &str) -> Vec<String> {
    let found = commit::read(listed.place.as_ref(), FOUND).ok().flatten();
    let found = found.and_then(|text| serde_json::from_str::<Found>(&text).ok());
    let found = found.filter(|found| found.drive == host.store.drive().as_str());
    let Some(found) = found else {
        return Vec::new();
    };
    let planned = planned(listed.place.as_ref()).unwrap_or_default();
    let is_held = |rule: &str| {
        let mut held = found.held.iter();
        let mut left = planned.left.iter();
        held.any(|held| held.repository == repository && held.rule == rule)
            || left.any(|left| {
                left.repository == repository && left.rules.iter().any(|one| one == rule)
            })
    };
    let due = found.due.iter();
    due.filter(|due| due.repository == repository && !is_held(&due.rule))
        .map(|due| due.rule.clone())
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
        began_at: None,
    };
    let place = flume::status(&*host.run, &listed.repository, &listed.place)?;
    match ended(place.as_ref()) {
        Ended::No => return Ok(vec![run(rules, CameTo::GoesOn)]),
        Ended::Failed(_) => return Ok(vec![run(rules, CameTo::Failed)]),
        Ended::Over(_) => {}
    }
    let folder = listed.place.as_ref();
    let left = planned(folder).unwrap_or_default();
    let needs_none = |rule: &String| left.needs_none(repository, rule);
    let (none, others): (Vec<String>, Vec<String>) = rules.into_iter().partition(needs_none);
    let proposed = commit::read(folder, PROPOSED).ok().flatten();
    let proposed = proposed.and_then(|text| serde_json::from_str::<Proposed>(&text).ok());
    let has_written = proposed.is_some_and(|made| {
        made.proposal.is_some() || !made.changes.is_empty() || !made.amendments.is_empty()
    });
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

    /// What a run can leave, held against what `waiting` calls later.
    mod left_and_later;

    const FOLDER: &str = "/clones/rollway";

    /// The run of an ask that names [`CLAIM`].
    fn asked() -> Followed {
        Followed {
            repository: ROLLWAY.to_owned(),
            place: "plan--ask-2".to_owned(),
            name: "planning".to_owned(),
            title: String::new(),
            heading: None,
            id: None,
            folder: FOLDER.into(),
            given: Some(Asked {
                plans: true,
                claims: vec![CLAIM.to_owned()],
            }),
            drop_command: None,
        }
    }

    /// What the find of an earlier run left, to which [`CLAIM`] `is` due.
    fn found(is: &str) -> Value {
        json!({
            "drive": "local", "point": 0, "marked": [], "changed": [], "held": [],
            "elaborations": [], "unplanned": [],
            "due": [{"repository": ROLLWAY, "rule": CLAIM, "is": is, "on": []}],
        })
    }

    /// The place of an earlier run that was given [`CLAIM`], with the files
    /// `files` beside what its find left.
    fn left(kit: &Kit, files: &[(&str, Value)]) -> String {
        let place = kit.state().join("place");
        let folder = place.join(commit::FOLDER);
        std::fs::create_dir_all(&folder).unwrap();
        for (file, value) in [&[(FOUND, found("new"))], files].concat() {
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
        let mut answer = Answer::new(weir_terminal::Page::new(), json!({}));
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
            assert_eq!(answer.text(), "");
            assert_eq!(answer.json, json!({"already": []}));
            for folder in [kit.data(), kit.state()] {
                assert!(!open::folder(folder, &local()).exists());
            }
        });
    }

    /// The ask says nothing of a claim that a started unit is behind, by the
    /// claim that it supersedes, though a run planned to the entry that accepted
    /// it, and also where a queued unit or the started unit itself names it. Where
    /// Boom does not say what it supersedes, that is said.
    #[test]
    fn a_claim_that_supersedes_the_one_of_a_started_unit() {
        const OLDER: &str = "an-older-rule@111111111111";
        let cases = [true, false].into_iter().flat_map(|boom_says| {
            let named = [(false, false), (true, false), (false, true)];
            named.map(|(beside, by_itself)| (boom_says, beside, by_itself))
        });
        for (boom_says, is_named, names_both) in cases {
            kit::run(Setup::default(), move |kit| async move {
                let mut host = support::host(&kit, "");
                let mut unit = no_bolt(&id(0xc1), "tidy");
                unit["claims"] = if names_both {
                    json!([CLAIM, OLDER])
                } else {
                    json!([OLDER])
                };
                let mut beside = no_bolt(&id(0xc2), "tidy-again");
                beside["claims"] = json!([CLAIM]);
                let units = if is_named {
                    vec![unit, beside]
                } else {
                    vec![unit]
                };
                support::approved(&host, id(0xa1), &[], &units).await;
                let started = json!({
                    "unit": id(0xc1), "place": support::PLACE, "branch": "main",
                    "at": support::AT, "seq": 1,
                });
                support::write(&host, "v1.UnitStarted", started).await;
                let planned = json!({
                    "repositories": [ROLLWAY], "place": null, "boom_point": 4725, "no_work": [], "at": support::AT,
                });
                support::write(&host, "v1.RepositoriesPlanned", planned).await;
                let programs = flume(None);
                let (older, at) = OLDER.split_once('@').unwrap();
                let whole = json!({
                    "decided_in": 4725, "supersedes": [{"claim": older, "version": at}],
                });
                let (name, at) = CLAIM.split_once('@').unwrap();
                let versions = json!({
                    "accepted": at, "versions": [{"version": at, "status": "accepted", "base": null}],
                    "superseded_by": [],
                });
                let says = |asked: &str, answer: &Value| {
                    let said = Said::code(0).stdout(answer.to_string());
                    programs.script("boom", &["show", asked, "--json"], said);
                };
                says(CLAIM, &whole);
                if boom_says {
                    says(name, &versions);
                }
                host.run = Box::new(programs);
                let answer = added(&host).await;
                if boom_says {
                    assert_eq!(answer.text(), "");
                    assert_eq!(answer.json, json!({"already": []}));
                } else {
                    assert!(answer.json["already_unread"].is_string());
                }
            });
        }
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
                answer.text(),
                format!("{CLAIM} is planned already in {ROLLWAY}")
            );
            assert_eq!(answer.json["already"][0]["is"], "planned");
        });
    }

    /// A yes for one bolt drops a unit from the plan while another bolt waits: the
    /// dropped unit is told as dropped by the plan, and the one that waits as queued.
    #[test]
    fn a_unit_that_a_yes_for_one_bolt_dropped() {
        kit::run(Setup::default(), |kit| async move {
            let host = support::host(&kit, "");
            let (open, new) = (id(0xb1), id(0xb2));
            let of_open = [0xc1, 0xc2]
                .map(|unit| support::unit(&id(unit), Some(&open), &format!("unit-{unit:x}"), &[]));
            support::approved(
                &host,
                id(0xa1),
                &[support::made_bolt(&open, "open")],
                &of_open,
            )
            .await;
            let mut dropped = of_open[0].clone();
            dropped["does"] = json!("drop");
            let mut changed = of_open[1].clone();
            changed["does"] = json!("change");
            changed["points"] = json!(5);
            let waits = support::unit(&id(0xc3), Some(&new), "unit-c3", &[]);
            let bolts = [support::made_bolt(&new, "new")];
            support::made(&host, &id(0xa2), &bolts, &[dropped, changed, waits]).await;
            let states = |standing: &Standing| {
                let (units, a_proposal_waits) = units(standing, ROLLWAY, &[]);
                assert!(a_proposal_waits);
                let states = units.into_iter().map(|unit| unit.state.unwrap());
                states.collect::<Vec<UnitIs>>()
            };
            let (before, _) = host.store.read().await.unwrap();
            assert!(!states(&before).contains(&UnitIs::DroppedByPlan));

            support::approved_only(&host, &id(0xa2), None, &[&open]).await;
            let (after, _) = host.store.read().await.unwrap();
            let queued = UnitIs::Queued;
            assert_eq!(states(&after), [UnitIs::DroppedByPlan, queued, queued]);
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
                    "repositories": [ROLLWAY], "place": null, "boom_point": 4725, "no_work": [], "at": support::AT,
                });
                support::write(&host, "v1.RepositoriesPlanned", planned).await;
                let programs = flume(None);
                let shown = json!({"decided_in": accepted_in}).to_string();
                let shows = ["show", CLAIM, "--json"];
                programs.script("boom", &shows, Said::code(0).stdout(shown));
                host.run = Box::new(programs);
                let words = if is_planned {
                    format!("{CLAIM} is planned already in {ROLLWAY}")
                } else {
                    String::new()
                };
                assert_eq!(added(&host).await.text(), words);
            });
        }
    }

    /// An earlier run of this host by what it came to: it found nothing to
    /// build, it wrote a plan in which no unit names the claim, it goes on, it failed or left the claim for
    /// later, of which the ask says nothing, and it found that a started unit
    /// makes the claim hold.
    #[test]
    fn a_claim_of_an_earlier_run() {
        let over = json!({"statechart": {"over": true}});
        let none = json!({"new": null, "held": [], "nothing_to_build": [{
            "repository": ROLLWAY, "rule": CLAIM, "intents": [], "why": "It holds.",
        }]});
        let wrote = json!({"proposal": id(0xa1), "changes": [], "elaborations": []});
        let wrote_others = wrote.clone();
        let made = json!({"new": null, "held": [], "made_already": [{
            "repository": ROLLWAY, "rule": CLAIM,
        }]});
        let mut held = found("changed");
        held["held"] = json!([{
            "repository": ROLLWAY, "rule": CLAIM, "unit": "tidy", "why": "It has started.",
        }]);
        let retry = json!({"waiting_on": {"act": "retry", "why": "failed"}});
        let cases = [
            (
                vec![("planned.json", none)],
                over.clone(),
                format!("an earlier planning run found that {CLAIM} needs no work in {ROLLWAY}"),
            ),
            (
                vec![(PROPOSED, wrote.clone())],
                over.clone(),
                format!("an earlier planning run found that {CLAIM} needs no work in {ROLLWAY}"),
            ),
            (
                vec![],
                json!({}),
                format!("another planning run plans {CLAIM} in {ROLLWAY} now"),
            ),
            (vec![], retry, String::new()),
            // A unit that has started makes it hold, beside a plan for others.
            (
                vec![("planned.json", made), (PROPOSED, wrote)],
                over.clone(),
                format!("an earlier planning run found that {CLAIM} needs no work in {ROLLWAY}"),
            ),
            // The run left it for later, beside a plan for others.
            (
                vec![(PROPOSED, wrote_others), (FOUND, held)],
                over,
                String::new(),
            ),
        ];
        for (files, status, words) in cases {
            kit::run(Setup::default(), |kit| async move {
                let place = left(&kit, &files);
                assert!(Path::new(&place).exists());
                let mut host = support::host(&kit, "");
                host.run = Box::new(flume(Some((&place, status))));
                assert_eq!(added(&host).await.text(), words);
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
                answer.text().starts_with("it is not known"),
                "{}",
                answer.text()
            );
            assert!(answer.json["already_unread"].is_string());
        });
    }
}

//! Which accepted rules wait for a plan, in which repositories, and whether
//! a planning run may start for them now
//! (planning-plans-each-repository-from-what-does-not-hold-there;
//! an-accept-of-an-elaborations-findings-asks-for-work). It reads what its
//! caller gives, and calls nothing, so the command line and a cloud do what
//! one function says.
//!
//! The crate `rollway-brief` compiles this one file too, for the module that
//! a cloud takes for the brief. So it names nothing else of the rules' crate,
//! and nothing of the signed acts.

use serde::{Deserialize, Serialize};

/// What the caller read of a drive.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Given {
    /// Each accepted rule, at its accepted version alone.
    pub rules: Vec<Accepted>,
    /// The drive's repositories, each as `<owner>/<name>`.
    pub repositories: Vec<String>,
    /// The rules that the units of the plan and of each waiting proposal
    /// name, by repository.
    pub units: Vec<Named>,
    /// Each planning run of the drive, in the order in which they started,
    /// whoever started them.
    pub runs: Vec<Run>,
    /// Each repository of each `v3.RepositoriesPlanned` of the drive.
    #[serde(default)]
    pub planned: Vec<PlannedTo>,
}

/// A repository whose every due rule a planning run planned.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedTo {
    pub repository: String,
    /// The number of the newest entry of Boom's store that the run's brief
    /// was read after.
    pub boom_point: u64,
}

/// An accepted rule, `<name>@<version>`, with what it binds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Accepted {
    pub rule: String,
    pub binds: Binds,
    /// The number of the entry of Boom's store that accepted this version, or
    /// none where the caller does not know it: no [`PlannedTo`] then takes
    /// the rule.
    #[serde(default)]
    pub accepted_in: Option<u64>,
}

/// The repositories that a rule binds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Binds {
    /// Each repository of the drive.
    WholeSystem,
    /// Those that it names. One that is not the drive's waits for no plan of
    /// the drive.
    Repositories(Vec<String>),
}

/// The rules that units of one repository name, each `<name>@<version>`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Named {
    pub repository: String,
    pub rules: Vec<String>,
}

/// A planning run of one repository. A run of several is given once for
/// each. Any other field, as who started it, is not read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    pub repository: String,
    /// The rules that it was given to plan, each `<name>@<version>`.
    pub rules: Vec<String>,
    pub came_to: CameTo,
}

/// What a planning run came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CameTo {
    GoesOn,
    WrotePlan,
    FoundNothing,
    Failed,
    Dropped,
}

/// Where the accepted rules of a drive stand.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waiting {
    /// Whether a planning run goes on. A drive has one at a time, so nothing
    /// starts until it ends.
    pub goes_on: bool,
    /// What a run is started for now: each rule that waits, or none while a
    /// run goes on.
    pub start: Vec<InRepository>,
    /// Each rule in each repository that it binds, in the order of the
    /// rules and then of the drive's repositories.
    pub rules: Vec<Stands>,
}

/// A rule in one repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InRepository {
    pub rule: String,
    pub repository: String,
}

/// Where a rule stands in one repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stands {
    pub rule: String,
    pub repository: String,
    pub is: Is,
}

/// How a rule stands in a repository, at its version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Is {
    /// No unit names it and no run took it, so a plan is due.
    Waits,
    /// A run that goes on has it.
    Planning,
    /// A unit names it, a run that wrote a plan had it, or a run that planned
    /// every due rule of the repository read Boom at or after its accept.
    Planned,
    /// A run found that it needs no work.
    NoWork,
    /// A run that had it failed or was dropped, and none took it. Only a
    /// member starts the next.
    Failed,
}

/// Where each accepted rule of `given` stands, and what a run is started for
/// now.
///
/// A unit or a run takes a rule at the version that it names and in its own
/// repository alone, so a newer version waits again. A run that failed or
/// was dropped took nothing, and nothing starts again by itself after it.
/// A run that planned every due rule of a repository took each that was
/// accepted at or before the entry of Boom that its brief was read after.
pub fn waiting(given: &Given) -> Waiting {
    let mut rules: Vec<Stands> = Vec::new();
    for accepted in &given.rules {
        for repository in &given.repositories {
            let is_bound = match &accepted.binds {
                Binds::WholeSystem => true,
                Binds::Repositories(named) => named.contains(repository),
            };
            let is_given = rules
                .iter()
                .any(|held| held.rule == accepted.rule && held.repository == *repository);
            if is_bound && !is_given {
                rules.push(Stands {
                    rule: accepted.rule.clone(),
                    repository: repository.clone(),
                    is: stands(given, accepted, repository),
                });
            }
        }
    }
    let goes_on = given.runs.iter().any(|run| run.came_to == CameTo::GoesOn);
    let start = rules
        .iter()
        .filter(|stands| !goes_on && stands.is == Is::Waits)
        .map(|stands| InRepository {
            rule: stands.rule.clone(),
            repository: stands.repository.clone(),
        })
        .collect();
    Waiting {
        goes_on,
        start,
        rules,
    }
}

/// How `accepted` stands in `repository`. Of the runs that took it, the last
/// says how.
fn stands(given: &Given, accepted: &Accepted, repository: &str) -> Is {
    let names = |rules: &[String]| rules.contains(&accepted.rule);
    let mut units = given.units.iter();
    if units.any(|unit| unit.repository == repository && names(&unit.rules)) {
        return Is::Planned;
    }
    let mut is = Is::Waits;
    for run in &given.runs {
        if run.repository != repository || !names(&run.rules) {
            continue;
        }
        is = match (run.came_to, is) {
            (CameTo::GoesOn, _) => return Is::Planning,
            (CameTo::WrotePlan, _) => Is::Planned,
            (CameTo::FoundNothing, _) => Is::NoWork,
            (CameTo::Failed | CameTo::Dropped, Is::Waits) => Is::Failed,
            (CameTo::Failed | CameTo::Dropped, taken) => taken,
        };
    }
    let is_planned = accepted.accepted_in.is_some_and(|entry| {
        let mut planned = given.planned.iter();
        planned.any(|to| to.repository == repository && entry <= to.boom_point)
    });
    match is {
        Is::Waits | Is::Failed if is_planned => Is::Planned,
        is => is,
    }
}

/// [`waiting`] in JSON text: takes the text of a [`Given`] and gives that of
/// a [`Waiting`], or the words that say why the text cannot be read.
pub fn waiting_json(given: &str) -> Result<String, String> {
    let given: Given = serde_json::from_str(given)
        .map_err(|error| format!("what is given of the drive's rules does not read: {error}"))?;
    // It holds only strings, lists and truth values, which serde_json always
    // writes.
    Ok(serde_json::to_string(&waiting(&given)).expect("an answer is always written as JSON"))
}

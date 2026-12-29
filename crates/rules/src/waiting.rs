//! Which accepted rules wait for a plan, in which repositories, and whether
//! a planning run may start for them now
//! (planning-plans-each-repository-from-what-does-not-hold-there;
//! an-accept-of-an-elaborations-findings-asks-for-work;
//! an-intents-state-steers-what-planning-plans). It reads what its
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
    /// name, by repository, or by unit where their state is given: then each
    /// unit of the plan as the plan holds it, and beside it each unit that a
    /// proposal adds or changes, as the proposal leaves it.
    pub units: Vec<Named>,
    /// Each repository of which a proposal waits. One of which a part was
    /// sent back waits still, until it is approved, dropped or sent back
    /// whole. A caller that gives none has no rule that is later for it.
    #[serde(default)]
    pub proposal_waits_in: Vec<String>,
    /// Each planning run of the drive, in the order in which they started,
    /// whoever started them.
    pub runs: Vec<Run>,
    /// Each repository of each `v3.RepositoriesPlanned` of the drive.
    #[serde(default)]
    pub planned: Vec<PlannedTo>,
    /// Each elaboration that a rule of `rules` came from. A caller that gives
    /// none has no rule that is later for the others of its elaboration.
    #[serde(default)]
    pub elaborations: Vec<Elaboration>,
}

/// The rules that one elaboration proposed. They are planned together, so
/// the signed ones start nothing while one of them waits for its answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Elaboration {
    pub rules: Vec<OfElaboration>,
}

/// A rule that an elaboration proposed, `<name>@<version>`, and how that
/// version stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfElaboration {
    pub rule: String,
    pub is: VersionIs,
}

/// How a version of a rule stands, in Boom's words. A proposed one waits for
/// its answer, and no other does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VersionIs {
    Proposed,
    Accepted,
    Rejected,
    Withdrawn,
    Superseded,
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
    /// The state of each intent that the rule came from, none for a rule from
    /// no intent, or where the caller does not know them: it then gives no
    /// `judged` either.
    #[serde(default)]
    pub intents: Vec<IntentIs>,
    /// The repositories in which the rule held before and no longer holds.
    /// There it is planned whatever the state of its intents.
    #[serde(default)]
    pub held_in: Vec<String>,
    /// How Boom judged the rule at this version, by repository. In one that it
    /// does not name, the rule is taken as one that does not hold.
    #[serde(default)]
    pub judged: Vec<JudgedIn>,
    /// Whether its yes is older than the drive's broker. Somebody may have
    /// built it by hand since, so nothing starts for it by itself. A caller
    /// with no broker does not say it.
    #[serde(default)]
    pub older_than_broker: bool,
}

/// How a rule was judged in one repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JudgedIn {
    pub repository: String,
    pub is: Judged,
}

/// Whether a rule was judged in a repository, and what the judgment says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Judged {
    DoesNotHold,
    Holds,
    /// Nobody read the repository for it, which does not say that it does not
    /// hold there.
    NotJudged,
}

/// Where an intent stands in Boom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum IntentIs {
    Proposed,
    InProgress,
    Done,
    Canceled,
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

/// The rules that units of one repository name, each `<name>@<version>`: of
/// one unit where `state` is given, else of any number of them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Named {
    pub repository: String,
    pub rules: Vec<String>,
    /// Where the unit stands, or none where the caller does not say it: the
    /// units then take the rules that they name, and keep none for later.
    #[serde(default)]
    pub state: Option<UnitIs>,
    /// Whether the send back of a unit that is [`UnitIs::SentBack`] is older
    /// than the drive's broker, and so starts no run by itself. Of any other
    /// unit it is not read.
    #[serde(default)]
    pub older_than_broker: bool,
}

/// Where a unit stands, in the words of Rollway's plan. A unit that a
/// waiting proposal adds or changes is queued, as the proposal leaves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UnitIs {
    Queued,
    Started,
    CameBack,
    Merged,
    /// Also one that a proposal added and that never came into the plan.
    Dropped,
    /// An approved proposal dropped it from the plan, as a cancel does. A rule
    /// that it named and that nothing took since waits again.
    DroppedByPlan,
    /// A waiting proposal adds or changes it in a part whose send back
    /// stands: the send back starts the run that plans it again, unless it is
    /// older than the drive's broker.
    SentBack,
}

/// A planning run of one repository. A run of several is given once for
/// each. Any other field, as who started it, is not read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    pub repository: String,
    /// The rules that it was given to plan, each `<name>@<version>`, but
    /// those that it is known to have left for later. One that wrote a plan
    /// and found that a rule of them needs no work is given once for each.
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
    #[serde(flatten)]
    pub is: Is,
}

/// How a rule stands in a repository, at its version: the field `is`, with
/// `until` beside it for a rule that is later.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "is", rename_all = "kebab-case")]
pub enum Is {
    /// No unit names it and no run took it, so a plan is due.
    Waits,
    /// A run that goes on has it.
    Planning,
    /// A unit names it, or a run that planned every due rule of the repository
    /// read Boom at or after its accept.
    Planned,
    /// It was judged to hold, or a run found that it needs no work, or wrote a
    /// plan in which no unit names it.
    NoWork,
    /// A run that had it failed or was dropped, and none took it. Only a
    /// member starts the next.
    Failed,
    /// Nothing took it and no run could plan it now, so nothing starts.
    Later { until: Until },
}

/// What a rule that is later waits for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Until {
    /// It came from intents, none of them is in progress, and it did not hold
    /// before.
    AnIntentIsInProgress,
    /// A unit that has started names another version of it, and no plan
    /// changes such a unit.
    AStartedUnitHasEnded,
    /// A proposal waits in the repository, and either a queued unit of the
    /// plan or of the proposal names another version of it, or a part that
    /// was sent back names it.
    AWaitingProposalHasEnded,
    /// Nothing starts for it by itself, and a member's ask plans it. Its yes is
    /// older than the drive's broker, or so is the send back of each part that
    /// names it. Or it came from no intent and was not judged in the
    /// repository, so nothing says that it needs work there.
    AMemberAsks,
    /// Rules of the same elaboration, each `<name>@<version>`, still wait for
    /// their answer. A yes or a no to the last of them ends the wait, and a
    /// member's ask plans the rule before that.
    TheRestOfItsElaborationIsAnswered(Vec<String>),
}

/// Where each accepted rule of `given` stands, and what a run is started for
/// now.
///
/// A unit or a run takes a rule at the version that it names and in its own
/// repository alone, so a newer version waits again. A run that failed or
/// was dropped took nothing, and nothing starts again by itself after it.
/// A run that planned every due rule of a repository took each that was
/// accepted at or before the entry of Boom that its brief was read after. So
/// a caller gives a brief that entry for a repository only where no rule here
/// is [`Is::Later`] in it: the rule would never wait again.
///
/// A rule that nothing took is later while no intent of it is in progress, or
/// while a unit that has started names another version of it, or a queued one
/// while a proposal waits in the repository. So is one that a part sent back
/// names, which keeps no run of that send back from starting.
///
/// A rule of an elaboration of which another rule still waits for its answer is
/// later too, so that the signed ones start together once the last is
/// answered. A run that failed, and a part sent back, wait for no such answer.
///
/// A rule whose yes is older than the drive's broker is later until a member
/// asks, also with an intent in progress, since somebody may have built it by
/// hand. A newer rule of its elaboration starts without it. A part whose send
/// back is older than the broker starts no run by itself, so its rules are
/// later until a member asks too, unless a newer send back names them
/// (a-drives-broker-starts-by-itself-only-work-whose-yes-is-newer-than-the-broker).
///
/// A rule from no intent is planned where it does not hold. Where it was not
/// judged, nothing says so, and it is later until a member asks. A rule with an
/// intent in progress waits whether it was judged or not, and one that was
/// judged to hold needs no work.
///
/// A rule whose every unit is gone, one of them by an approved plan, lost its
/// work with that unit, so neither the run that planned it nor an entry of
/// Boom takes it any more. It waits again, until a unit names it or a run
/// finds that it needs no work
/// (a-planning-run-gives-each-due-claim-work-or-says-why-it-needs-none;
/// a-member-shapes-a-waiting-proposal-before-answering-it).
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
    let units = given.units.iter();
    let units: Vec<&Named> = units
        .filter(|unit| unit.repository == repository && names(&unit.rules))
        .collect();
    let named: Vec<Option<UnitIs>> = units.iter().map(|unit| unit.state).collect();
    let is_gone = |state: &Option<UnitIs>| {
        let gone = [UnitIs::Dropped, UnitIs::DroppedByPlan, UnitIs::SentBack];
        state.is_some_and(|state| gone.contains(&state))
    };
    if !named.iter().all(is_gone) {
        return Is::Planned;
    }
    let lost_its_unit = named.contains(&Some(UnitIs::DroppedByPlan));
    let mut is = Is::Waits;
    for run in &given.runs {
        if run.repository != repository || !names(&run.rules) {
            continue;
        }
        is = match (run.came_to, is) {
            (CameTo::GoesOn, _) => return Is::Planning,
            // No unit has it: the plan changed while the run went on, or the
            // run ended the unit that had it.
            (CameTo::WrotePlan, _) if named.is_empty() => Is::NoWork,
            (CameTo::WrotePlan, _) if lost_its_unit => Is::Waits,
            (CameTo::WrotePlan, _) => Is::Planned,
            (CameTo::FoundNothing, _) => Is::NoWork,
            (CameTo::Failed | CameTo::Dropped, Is::Waits) => Is::Failed,
            (CameTo::Failed | CameTo::Dropped, taken) => taken,
        };
    }
    let mut back = units
        .iter()
        .filter(|unit| unit.state == Some(UnitIs::SentBack))
        .peekable();
    if back.peek().is_some() {
        let until = if back.all(|unit| unit.older_than_broker) {
            Until::AMemberAsks
        } else {
            Until::AWaitingProposalHasEnded
        };
        return Is::Later { until };
    }
    let is_planned = accepted.accepted_in.is_some_and(|entry| {
        let mut planned = given.planned.iter();
        planned.any(|to| to.repository == repository && entry <= to.boom_point)
    });
    match is {
        Is::Waits | Is::Failed if is_planned && !lost_its_unit => Is::Planned,
        Is::Waits | Is::Failed if judged(accepted, repository) == Some(Judged::Holds) => Is::NoWork,
        Is::Waits | Is::Failed => match later(given, accepted, repository) {
            Some(until) => Is::Later { until },
            // A run that failed had an ask already, and says more than what
            // an ask passes over.
            None if is == Is::Waits => match before_an_ask(given, accepted, repository) {
                Some(until) => Is::Later { until },
                None => is,
            },
            None => is,
        },
        is => is,
    }
}

/// How `accepted` was judged in `repository`, or none where the caller does not
/// say.
fn judged(accepted: &Accepted, repository: &str) -> Option<Judged> {
    let mut judged = accepted.judged.iter();
    let found = judged.find(|judged| judged.repository == repository);
    found.map(|judged| judged.is)
}

/// What `accepted` waits for in `repository` before a run starts for it by
/// itself, though a member's ask could plan it now, or none.
fn before_an_ask(given: &Given, accepted: &Accepted, repository: &str) -> Option<Until> {
    // The last answer of its elaboration would start nothing for it either.
    if accepted.older_than_broker {
        return Some(Until::AMemberAsks);
    }
    let unanswered = unanswered_beside(given, &accepted.rule);
    if !unanswered.is_empty() {
        return Some(Until::TheRestOfItsElaborationIsAnswered(unanswered));
    }
    needs_an_ask(accepted, repository).then_some(Until::AMemberAsks)
}

/// Each other rule of an elaboration of `rule` that still waits for its
/// answer, once, in the order in which the caller gives them.
fn unanswered_beside(given: &Given, rule: &str) -> Vec<String> {
    let mut unanswered: Vec<String> = Vec::new();
    for elaboration in &given.elaborations {
        if !elaboration.rules.iter().any(|one| one.rule == rule) {
            continue;
        }
        for one in &elaboration.rules {
            let waits = one.is == VersionIs::Proposed && one.rule != rule;
            if waits && !unanswered.contains(&one.rule) {
                unanswered.push(one.rule.clone());
            }
        }
    }
    unanswered
}

/// Whether nothing but a member's ask says that `accepted` needs work in
/// `repository`: it came from no intent, was not judged there and is not known
/// to have held there before.
fn needs_an_ask(accepted: &Accepted, repository: &str) -> bool {
    accepted.intents.is_empty()
        && !accepted.held_in.iter().any(|held| held == repository)
        && judged(accepted, repository) == Some(Judged::NotJudged)
}

/// What `accepted`, which nothing took in `repository`, waits for before a
/// run could plan it there, or none where one can now.
fn later(given: &Given, accepted: &Accepted, repository: &str) -> Option<Until> {
    let intents = &accepted.intents;
    let has_held = accepted.held_in.iter().any(|held| held == repository);
    if !intents.is_empty() && !intents.contains(&IntentIs::InProgress) && !has_held {
        return Some(Until::AnIntentIsInProgress);
    }
    let is_other = |named: &String| *named != accepted.rule && name(named) == name(&accepted.rule);
    let units = given.units.iter();
    let states: Vec<UnitIs> = units
        .filter(|unit| unit.repository == repository && unit.rules.iter().any(is_other))
        .filter_map(|unit| unit.state)
        .collect();
    // A unit that came back waits for a member's answer, and no plan changes
    // it until then.
    if states.contains(&UnitIs::Started) || states.contains(&UnitIs::CameBack) {
        return Some(Until::AStartedUnitHasEnded);
    }
    let mut waits_in = given.proposal_waits_in.iter();
    let a_proposal_waits = waits_in.any(|held| held == repository);
    (a_proposal_waits && states.contains(&UnitIs::Queued))
        .then_some(Until::AWaitingProposalHasEnded)
}

/// The name of `rule`, `<name>@<version>`.
fn name(rule: &str) -> &str {
    rule.split_once('@').map_or(rule, |(name, _)| name)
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

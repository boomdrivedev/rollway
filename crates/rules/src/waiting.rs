//! Which accepted rules wait for a plan, in which repositories, and whether
//! a planning run may start for them now
//! (planning-plans-each-repository-from-what-does-not-hold-there;
//! an-accept-of-an-elaborations-findings-asks-for-work;
//! an-intents-state-steers-what-planning-plans;
//! planning-waits-for-more-answers-a-minute-at-most). It reads what its
//! caller gives, the present time too, and calls nothing, so the command line
//! and a cloud do what one function says.
//!
//! The crate `rollway-brief` compiles this one file too, for the module that
//! a cloud takes for the brief. So it names nothing else of the rules' crate,
//! and nothing of the signed acts.

use serde::{Deserialize, Serialize};
use time::{Duration, OffsetDateTime, UtcOffset};

/// How long after the last answer among related rules a ready rule is held back
/// at the latest, while one of them still waits for its answer.
const LONGEST_HOLD: Duration = Duration::MINUTE;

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
    /// Each repository of each `v1.RepositoriesPlanned` of the drive.
    #[serde(default)]
    pub planned: Vec<PlannedTo>,
    /// Each elaboration that a rule of `rules` came from. Its rules are related
    /// whatever repositories they cover.
    #[serde(default)]
    pub elaborations: Vec<Elaboration>,
    /// Each version of a rule that waits for a member's answer now. One that was
    /// sent back, withdrawn or replaced waits for none, and is not given.
    #[serde(default)]
    pub unanswered: Vec<Unanswered>,
    /// The answers that members gave. One older than a minute changes nothing,
    /// so a caller can leave it out.
    #[serde(default)]
    pub answered: Vec<Answered>,
    /// The present time by the caller's clock. A caller that does not give it
    /// has no rule that is held back for an answer.
    #[serde(default, with = "time::serde::rfc3339::option")]
    pub asked_at: Option<OffsetDateTime>,
}

/// A rule, `<name>@<version>`, that waits for a member's answer, with what it
/// binds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unanswered {
    pub rule: String,
    pub binds: Binds,
}

/// A member's answer to a rule, `<name>@<version>`, with what the rule binds: an
/// accept, a send back or a drop.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answered {
    pub rule: String,
    pub binds: Binds,
    /// The time in the signed answer itself. One ahead of
    /// [`Given::asked_at`] counts as that time.
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
}

/// The rules that one elaboration proposed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Elaboration {
    pub rules: Vec<OfElaboration>,
}

impl Elaboration {
    fn proposed(&self, rule: &str) -> bool {
        self.rules.iter().any(|one| one.rule == rule)
    }
}

/// A rule that an elaboration proposed, `<name>@<version>`. Any other field, as
/// how that version stands, is not read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfElaboration {
    pub rule: String,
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
    /// The name of each claim that the rule took the place of, by any version
    /// of either. A unit that names one, at any version, counts as one on
    /// another version of the rule. A caller that does not know them gives
    /// none.
    #[serde(default)]
    pub supersedes: Vec<String>,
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

impl Binds {
    fn covers(&self, repository: &str) -> bool {
        match self {
            Self::WholeSystem => true,
            Self::Repositories(named) => named.iter().any(|one| one == repository),
        }
    }
}

/// The rules that units of one repository name, each `<name>@<version>`: of
/// one unit where `state` is given, else of any number of them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Named {
    pub repository: String,
    /// Of a unit that is [`UnitIs::Started`], what its present attempt rests
    /// on: the claims of its plan as its amendments leave them, but those that
    /// were refused, by the rules' `rests_on`.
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
    /// Since when a unit that is [`UnitIs::Started`] works, or since when one that
    /// is [`UnitIs::WaitsForPlanning`] was tried again: no run that began before
    /// it answered for it. None where the caller does not say it, and for a unit
    /// that was never tried: each run then counts for it.
    #[serde(
        default,
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    pub since: Option<OffsetDateTime>,
}

/// Where a unit stands, in the words of Rollway's plan. A unit that a
/// waiting proposal adds or changes is queued, as the proposal leaves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UnitIs {
    Queued,
    /// It is queued, tried before or not, and starts only once planning has answered
    /// for it: a rule that it names was replaced, or an ended try of it had an
    /// amendment. It is the plan's `waits_for_planning`.
    WaitsForPlanning,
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
    /// When it began, or none where the caller does not say it: it then counts
    /// for each unit.
    #[serde(
        default,
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    pub began_at: Option<OffsetDateTime>,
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
    /// run goes on or while each of them is held back.
    pub start: Vec<InRepository>,
    /// When a run is started where nothing else changes: the first end of what
    /// holds the rules back. None where nothing is held back.
    #[serde(
        default,
        with = "time::serde::rfc3339::option",
        skip_serializing_if = "Option::is_none"
    )]
    pub starts_at: Option<OffsetDateTime>,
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
    /// What holds back a rule that waits, or none where a run is started for it
    /// now or goes on. A run that starts for anything else takes the rule all
    /// the same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<Held>,
}

/// Why no run is started yet for a rule that waits: more answers can come.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Held {
    /// Each related rule that waits for its answer, `<name>@<version>`. The
    /// answer to the last of them ends the hold too.
    pub by: Vec<String>,
    /// One minute after the last answer among the related rules.
    #[serde(with = "time::serde::rfc3339")]
    pub ends_at: OffsetDateTime,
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
    /// A unit that came back names another version of it, and waits for a
    /// member's answer: no plan changes it until then.
    AStartedUnitHasEnded,
    /// A proposal waits in the repository, and either a queued unit of the
    /// plan or of the proposal names another version of it, or a part that
    /// was sent back names it.
    AWaitingProposalHasEnded,
    /// Nothing starts for it by itself, and a member's ask plans it. Its yes is
    /// older than the drive's broker, or so is the send back of each part that
    /// names it. Or it came from no intent and was not judged in the
    /// repository, so nothing says that it needs work there. Or two runs took
    /// it, and a unit that is started or waits for planning rests on another
    /// version of it still.
    AMemberAsks,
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
/// while a unit that came back names another version of it, or a queued one
/// while a proposal waits in the repository. So is one that a part sent back
/// names, which keeps no run of that send back from starting.
///
/// A started unit is behind a rule where it rests on another version of it, or
/// on a claim that the rule supersedes. Its agent needs an amendment, which
/// waits for no yes, so the rule waits whatever took it before: a unit that
/// names it, a run, or an entry of Boom to which the repository was planned.
/// No proposal keeps it back. It is later only while no intent of it is in
/// progress, while a part sent back names it, or where it needs a member's ask
/// as any other. Once two runs took it, it needs one too: an accept that no
/// check of the amendments passes would start runs without end
/// (a-changed-claim-reaches-work-in-flight-as-an-amendment).
///
/// So is a unit that waits for planning before it starts, whose rule waits in the
/// same way. Of one that is tried again, the run that wrote the amendment took the
/// rule, and answered for the try that ended. Of one that was never tried, a run or
/// another unit can have taken the rule, and neither answered for it. A plan changes that unit, so while a proposal waits in
/// the repository the rule is later, unless a started unit is behind it too.
///
/// A unit that came back keeps the rule for later, also where a run or another unit
/// took the rule: no plan changes that unit before a member answers for it.
///
/// A rule that waits is held back while a related rule waits for its answer, and
/// until one minute after the last answer among them at the latest. A related
/// rule covers a repository in which the rule waits, or came of the same
/// elaboration. Once one rule is not held back, a run starts, and it takes each
/// rule that waits. So does a run that a part sent back or a member's ask
/// starts, which waits for no minute
/// (planning-waits-for-more-answers-a-minute-at-most).
///
/// A rule whose yes is older than the drive's broker is later until a member
/// asks, also with an intent in progress, since somebody may have built it by
/// hand. A newer rule beside it starts without it. A part whose send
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
            let is_given = rules
                .iter()
                .any(|held| held.rule == accepted.rule && held.repository == *repository);
            if accepted.binds.covers(repository) && !is_given {
                rules.push(Stands {
                    rule: accepted.rule.clone(),
                    repository: repository.clone(),
                    is: stands(given, accepted, repository),
                    held: None,
                });
            }
        }
    }
    let goes_on = given.runs.iter().any(|run| run.came_to == CameTo::GoesOn);
    let starts_at = if goes_on {
        None
    } else {
        hold(given, &mut rules)
    };
    let start = rules
        .iter()
        .filter(|stands| !goes_on && starts_at.is_none() && stands.is == Is::Waits)
        .map(|stands| InRepository {
            rule: stands.rule.clone(),
            repository: stands.repository.clone(),
        })
        .collect();
    Waiting {
        goes_on,
        start,
        starts_at,
        rules,
    }
}

/// Says of each rule of `rules` that waits what holds it back, and gives the
/// first end of that. Where one of them is not held back, a run starts and takes
/// them all, so none is.
fn hold(given: &Given, rules: &mut [Stands]) -> Option<OffsetDateTime> {
    let is_due = |stands: &&Stands| stands.is == Is::Waits;
    let mut held = Vec::new();
    for stands in rules.iter().filter(is_due) {
        let of_rule = rules.iter().filter(is_due);
        let of_rule = of_rule.filter(|one| one.rule == stands.rule);
        let waits_in: Vec<&str> = of_rule.map(|one| one.repository.as_str()).collect();
        held.push(held_back(given, &stands.rule, &waits_in)?);
    }
    let starts_at = held.iter().map(|held| held.ends_at).min();
    let due = rules.iter_mut().filter(|stands| stands.is == Is::Waits);
    for (stands, held) in due.zip(held) {
        stands.held = Some(held);
    }
    starts_at
}

/// What holds back `rule`, which waits in the repositories `waits_in`, or none
/// where a run can start for it now.
fn held_back(given: &Given, rule: &str, waits_in: &[&str]) -> Option<Held> {
    let asked_at = given.asked_at?;
    let is_related = |other: &str, binds: &Binds| {
        let mut elaborations = given.elaborations.iter();
        other == rule
            || waits_in.iter().any(|repository| binds.covers(repository))
            || elaborations.any(|one| one.proposed(rule) && one.proposed(other))
    };
    let mut by: Vec<String> = Vec::new();
    for one in &given.unanswered {
        if one.rule != rule && is_related(&one.rule, &one.binds) && !by.contains(&one.rule) {
            by.push(one.rule.clone());
        }
    }
    if by.is_empty() {
        return None;
    }
    let answered = given.answered.iter();
    let answered = answered.filter(|one| is_related(&one.rule, &one.binds));
    let last = answered.map(|one| one.at.min(asked_at)).max()?;
    let ends_at = last.saturating_add(LONGEST_HOLD);
    // At the end of the last year that a time can name, UTC can have none.
    let ends_at = ends_at.checked_to_offset(UtcOffset::UTC).unwrap_or(ends_at);
    (asked_at < ends_at).then_some(Held { by, ends_at })
}

/// How `accepted` stands in `repository`. Of the runs that took it, the last
/// says how.
fn stands(given: &Given, accepted: &Accepted, repository: &str) -> Is {
    let names = |rules: &[String]| rules.contains(&accepted.rule);
    if is_behind(given, accepted, repository) {
        return stands_with_one_behind(given, accepted, repository);
    }
    if others(given, accepted, repository).contains(&UnitIs::CameBack) {
        return stands_with_one_back(given, accepted, repository);
    }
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
    if let Some(until) = sent_back(&units) {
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
            None if is == Is::Waits && needs_an_ask(accepted, repository) => Is::Later {
                until: Until::AMemberAsks,
            },
            None => is,
        },
        is => is,
    }
}

/// What a rule waits for that a part sent back names, by the `units` that name
/// it, or none where no such part does.
fn sent_back(units: &[&Named]) -> Option<Until> {
    let mut back = units
        .iter()
        .filter(|unit| unit.state == Some(UnitIs::SentBack))
        .peekable();
    back.peek()?;
    Some(if back.all(|unit| unit.older_than_broker) {
        Until::AMemberAsks
    } else {
        Until::AWaitingProposalHasEnded
    })
}

/// Whether a unit of `repository` is behind `accepted` that planning answers for
/// whatever took the rule before: a started one, or one that waits for it.
fn is_behind(given: &Given, accepted: &Accepted, repository: &str) -> bool {
    units_behind(given, accepted, repository).any(answers_by_itself)
}

/// Whether planning answers for `unit` once more after each new version of a rule
/// that it is behind.
fn answers_by_itself(unit: &Named) -> bool {
    let states = [UnitIs::Started, UnitIs::WaitsForPlanning];
    unit.state.is_some_and(|state| states.contains(&state))
}

/// How `accepted` stands in `repository`, where a unit is behind it that came back,
/// and none that planning can answer for now. The unit waits for a member's answer,
/// and no plan changes it until then. So whatever took the rule before, a run that
/// amended its ended try or a unit that names the rule, the rule is later: a unit
/// that is tried again can wait for planning then.
fn stands_with_one_back(given: &Given, accepted: &Accepted, repository: &str) -> Is {
    let names = |rules: &[String]| rules.contains(&accepted.rule);
    let mut runs = given.runs.iter();
    if runs.any(|run| {
        run.repository == repository && names(&run.rules) && run.came_to == CameTo::GoesOn
    }) {
        return Is::Planning;
    }
    let units = given.units.iter();
    let units = units.filter(|unit| unit.repository == repository && names(&unit.rules));
    let until = sent_back(&units.collect::<Vec<_>>());
    let until = until.unwrap_or(if needs_an_intent(accepted, repository) {
        Until::AnIntentIsInProgress
    } else {
        Until::AStartedUnitHasEnded
    });
    Is::Later { until }
}

/// How many runs answer by themselves for a unit that is behind a rule: the
/// first, and one more where its amendment was refused. Only those that began since
/// the newest such unit did are counted.
const RUNS_BY_THEMSELVES: usize = 2;

/// How `accepted` stands in `repository`, where a unit is behind it that
/// planning answers for whatever took the rule before.
fn stands_with_one_behind(given: &Given, accepted: &Accepted, repository: &str) -> Is {
    let names = |rules: &[String]| rules.contains(&accepted.rule);
    let runs = || {
        let runs = given.runs.iter();
        runs.filter(|run| run.repository == repository && names(&run.rules))
    };
    let came_to: Vec<CameTo> = runs().map(|run| run.came_to).collect();
    if came_to.contains(&CameTo::GoesOn) {
        return Is::Planning;
    }
    if matches!(came_to.last(), Some(CameTo::Failed | CameTo::Dropped)) {
        return Is::Failed;
    }
    let units = given.units.iter();
    let units: Vec<&Named> = units
        .filter(|unit| unit.repository == repository && names(&unit.rules))
        .collect();
    if let Some(until) = sent_back(&units) {
        return Is::Later { until };
    }
    if needs_an_intent(accepted, repository) {
        return Is::Later {
            until: Until::AnIntentIsInProgress,
        };
    }
    let states = others(given, accepted, repository);
    if a_proposal_waits(given, repository) && !states.contains(&UnitIs::Started) {
        return Is::Later {
            until: Until::AWaitingProposalHasEnded,
        };
    }
    // A run that began before the newest of these units did had nothing to say of
    // it, so each such unit gets its own runs.
    let units = units_behind(given, accepted, repository);
    let newest = units.filter(|unit| answers_by_itself(unit));
    let newest = newest.filter_map(|unit| unit.since).max();
    let is_since = |run: &&Run| {
        let known = run.began_at.zip(newest);
        known.is_none_or(|(began_at, since)| began_at >= since)
    };
    let took = runs().filter(is_since);
    let took = took.filter(|run| matches!(run.came_to, CameTo::WrotePlan | CameTo::FoundNothing));
    if took.count() >= RUNS_BY_THEMSELVES || needs_an_ask(accepted, repository) {
        return Is::Later {
            until: Until::AMemberAsks,
        };
    }
    Is::Waits
}

/// How `accepted` was judged in `repository`, or none where the caller does not
/// say.
fn judged(accepted: &Accepted, repository: &str) -> Option<Judged> {
    let mut judged = accepted.judged.iter();
    let found = judged.find(|judged| judged.repository == repository);
    found.map(|judged| judged.is)
}

/// Whether only a member's ask starts a run for `accepted` in `repository`: its
/// yes is older than the drive's broker, or nothing else says that it needs work
/// there, since it came from no intent, was not judged there and is not known to
/// have held there before.
fn needs_an_ask(accepted: &Accepted, repository: &str) -> bool {
    accepted.older_than_broker
        || accepted.intents.is_empty()
            && !accepted.held_in.iter().any(|held| held == repository)
            && judged(accepted, repository) == Some(Judged::NotJudged)
}

/// Whether `accepted` came from intents of which none is in progress, and is
/// not known to have held in `repository` before.
fn needs_an_intent(accepted: &Accepted, repository: &str) -> bool {
    let intents = &accepted.intents;
    let has_held = accepted.held_in.iter().any(|held| held == repository);
    !intents.is_empty() && !intents.contains(&IntentIs::InProgress) && !has_held
}

/// Each claim of `cited`, those that a unit names, that is behind `rule`,
/// `<name>@<version>`: another version of it, or any version of a claim of
/// `supersedes`, each by its name, with a version or without. What else the unit
/// names changes nothing. A planning run asks of these, one answer replaces them
/// all, and a unit is behind the rule while there is one
/// (a-changed-claim-reaches-work-in-flight-as-an-amendment).
pub fn behind<'a>(rule: &str, supersedes: &[String], cited: &'a [String]) -> Vec<&'a String> {
    let is_superseded = |one: &str| supersedes.iter().any(|older| name(older) == name(one));
    let is_behind = |one: &&String| *one != rule && (name(one) == name(rule) || is_superseded(one));
    cited.iter().filter(is_behind).collect()
}

/// Whether a unit that names `cited` can be behind `rule` by a claim of another
/// name, so that a caller has to know what the rule superseded: whether one would
/// be [`behind`] it, had the rule superseded each of them.
pub fn can_be_superseded(rule: &str, cited: &[String]) -> bool {
    let behind = behind(rule, cited, cited);
    behind.iter().any(|one| name(one) != name(rule))
}

/// Each unit of `repository` that names another version of `accepted`, or a claim
/// that it supersedes.
fn units_behind<'a>(
    given: &'a Given,
    accepted: &'a Accepted,
    repository: &'a str,
) -> impl Iterator<Item = &'a Named> {
    let units = given.units.iter();
    let units = units.filter(move |unit| unit.repository == repository);
    units.filter(|unit| !behind(&accepted.rule, &accepted.supersedes, &unit.rules).is_empty())
}

/// The state of each of [`units_behind`].
fn others(given: &Given, accepted: &Accepted, repository: &str) -> Vec<UnitIs> {
    let units = units_behind(given, accepted, repository);
    units.filter_map(|unit| unit.state).collect()
}

/// What `accepted`, which nothing took in `repository`, waits for before a
/// run could plan it there, or none where one can now. No unit is behind it
/// that is started, came back or waits for planning.
fn later(given: &Given, accepted: &Accepted, repository: &str) -> Option<Until> {
    if needs_an_intent(accepted, repository) {
        return Some(Until::AnIntentIsInProgress);
    }
    let states = others(given, accepted, repository);
    (a_proposal_waits(given, repository) && states.contains(&UnitIs::Queued))
        .then_some(Until::AWaitingProposalHasEnded)
}

/// Whether a proposal waits in `repository`.
fn a_proposal_waits(given: &Given, repository: &str) -> bool {
    let mut waits_in = given.proposal_waits_in.iter();
    waits_in.any(|held| held == repository)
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
    // It holds only strings, lists, truth values and times of the years that
    // RFC 3339 names, which serde_json always writes.
    Ok(serde_json::to_string(&waiting(&given)).expect("an answer is always written as JSON"))
}

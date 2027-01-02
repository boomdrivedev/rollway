//! Rollway's commands. Each is a function that takes what it reads from
//! the host, a [`Host`], so that a unit test runs it on weir-resident's kit
//! with a fixed clock, fixed ids and a signer in software, and starts no
//! process (logic-is-tested-as-units-and-few-tests-run-the-binary). Each
//! gives an [`Answer`], printed on standard output as pages in the family's
//! look for a person or as JSON with `--json`, with exit 0; or it is [`Refused`], writes
//! nothing, and prints why on standard error, or as
//! `{"error": {"kind", "message", "next"}}` on standard output with
//! `--json`, the one form of the family's tools
//! (every-tool-prints-an-error-in-one-json-form), with exit 1. A planning
//! run whose answers clash commits the clashes, prints an error too, and
//! exits 3, so that the run reaches its larger model. Each other exit of a
//! planning run's command takes the run to its next stage.

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};

use rollway_rules::secret::{self, Found};
use rollway_rules::{Bolt, Change, NewWork, Refusal, Rule, Standing};
use serde::Deserialize as _;
use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::{OffsetDateTime, UtcOffset};
use weir_resident::children::Run;
use weir_resident::store::DriveId;
use weir_terminal::{Look, Page};

use crate::new_work::{AskNewWork, Now};
use crate::not_judged;
use crate::pages;
use crate::resident;
use crate::sign::Keys;
use crate::store::drive_store::{Cause, WriteError};
use crate::store::DriveStore;
use crate::timber::Ask;

pub(crate) mod amendments;
pub mod answer;
pub mod approval;
pub mod ask;
pub mod back;
mod bolts;
#[cfg(test)]
mod both_ways;
pub mod follow;
mod for_what;
mod idle;
mod known;
mod lands;
#[cfg(test)]
mod made_up;
pub mod milestone;
pub mod milestones;
mod only;
mod places;
pub mod plan;
mod planned;
pub mod planning;
pub mod policy;
pub mod proposals;
pub mod propose;
pub mod record;
pub mod run;
pub mod show;
pub mod signing;
mod standing_now;
pub mod start;
mod starts;
pub mod status;
#[cfg(test)]
pub(crate) mod support;
pub mod taken;
pub mod unit;
pub mod watch;

pub(crate) use idle::when;

/// Whether a resident answers, once it is awaited.
pub type Wakes = Pin<Box<dyn Future<Output = bool>>>;

/// What a command reads from the host beside its arguments.
pub struct Host {
    /// The drive's store.
    pub store: DriveStore,
    /// Standard input, read whole.
    pub stdin: Box<dyn FnMut() -> std::io::Result<String>>,
    /// The variables that a command reads.
    pub vars: Vars,
    /// The clock: the moment now, in UTC.
    pub clock: Box<dyn Fn() -> OffsetDateTime>,
    /// The offset of the host's time of day, read once at the program's
    /// start, or none where the host gives none.
    pub offset: Option<UtcOffset>,
    /// The source of the ids that Rollway gives.
    pub ids: Box<dyn FnMut() -> Result<String, String>>,
    /// The signer of a member's answer, for the key that a command names.
    pub keys: Box<dyn Keys>,
    /// timber, which names the key that signs where a command names none
    /// (rollway-signs-with-the-key-that-timber-names).
    pub timber: Box<dyn Ask>,
    /// The one call through which a command runs a program of the host
    /// (each-process-a-tool-starts-goes-through-weir-residents-child-call).
    pub run: Box<dyn Run>,
    /// What says whether new work may start in a drive with no cloud, which
    /// [`Host::new_work`] alone asks.
    pub new_work: AskNewWork,
    /// Says, once awaited, whether a resident answers that starts the drive's run,
    /// after it started one where the command may: [`DriveStore::wakes`].
    pub wakes: Box<dyn Fn() -> Wakes>,
    /// The priority that each launch of the command's run gives flume, or
    /// none where the person named none.
    pub priority: Option<i64>,
    /// Tells a person one page at once, before the command's answer: that
    /// something is wrong with the drive. It says nothing with `--json`.
    pub warn: Box<dyn Fn(&Page)>,
    /// The look of what the command prints, by which a sheet finds what two
    /// lines hold.
    pub look: Look,
    /// The look of what a key's holder reads before their key signs, which
    /// goes to the standard error.
    pub tells: Look,
}

impl Host {
    /// Whether new work may start in the drive of the store, asked now.
    pub(crate) fn new_work(&self) -> NewWork {
        self.asks_new_work()(self.store.drive())
    }

    /// What says it of the store's drive. The broker of a drive with the cloud starts
    /// its work, so nothing is asked there.
    pub(crate) fn asks_new_work(&self) -> AskNewWork {
        match self.store.syncing() {
            Some(_) => Arc::new(|_| NewWork::Starts),
            None => self.new_work.clone(),
        }
    }

    /// The moment that a person reads.
    pub(crate) fn now(&self) -> Now {
        Now {
            at: (self.clock)(),
            offset: self.offset,
        }
    }
}

/// The plain look of what goes to no terminal, or to one that may be a file:
/// the look takes the widest that it lays out.
pub fn plain_look() -> Look {
    Look::plain(usize::MAX)
}

/// The variables that a command reads, each none where it is unset or
/// empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Vars {
    /// `HOME`.
    pub home: Option<PathBuf>,
    /// `XDG_CONFIG_HOME`.
    pub xdg_config_home: Option<PathBuf>,
}

impl Vars {
    /// The variables of this process.
    pub fn of_process() -> Vars {
        let var = |name: &str| {
            std::env::var_os(name)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        };
        Vars {
            home: var("HOME"),
            xdg_config_home: var("XDG_CONFIG_HOME"),
        }
    }
}

/// A command's answer: its pages for a person, one below the other, and its
/// JSON for a program.
#[derive(Clone, Debug)]
pub struct Answer {
    pub pages: Vec<Page>,
    pub json: Value,
    /// The record that it is of a run, which a terminal with color draws in
    /// the place of the pages, or none of another answer.
    pub record: Option<Box<follow::Change>>,
}

impl Answer {
    pub fn new(page: Page, json: Value) -> Answer {
        Answer {
            pages: vec![page],
            json,
            record: None,
        }
    }

    /// Puts `page` above the others.
    pub(crate) fn first(&mut self, page: Page) {
        self.pages.insert(0, page);
    }

    /// Puts `page` below the others.
    pub(crate) fn then(&mut self, page: Page) {
        self.pages.push(page);
    }
}

/// Why a command did nothing. Each is an error of its own kind, which says
/// what its caller does next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Rollway's rules refused the act, with its rule, its words and the
    /// changes that it offers: the kind `refused`.
    Rules(Refusal),
    /// Something that the command was given does not read, or is not of its
    /// form, in words: the kind `invalid_input`.
    InvalidInput(String),
    /// What the command was given to keep holds what looks like a key or a
    /// password, at this place: the kind `invalid_input`, with the place as
    /// `secret` and no part of the value
    /// (no-tool-repeats-a-secret-or-a-private-name).
    Secret(Found),
    /// Nothing has the name or the id that the command was given: the kind
    /// `not_found`, with the commands that show what there is.
    NotFound { words: String, next: Vec<String> },
    /// Several have the name that the command was given, or a choice
    /// between several is missing: the kind `ambiguous`, with the commands
    /// that show them.
    Ambiguous { words: String, next: Vec<String> },
    /// The command could not do what it was asked for any other reason, in
    /// words: the kind `failed`.
    Words(String),
    /// A planning run's answers clash: it committed the clashes, which
    /// its words name, for the larger model: the kind `conflict`.
    Clashes { words: String, json: Value },
    /// A planning run's command committed what it found or refused, and its
    /// exit says which stage runs next.
    Goes {
        words: String,
        json: Value,
        exit: u8,
    },
}

/// Refuses `words`, which somebody gave a command to keep as `field`, where
/// they hold what looks like a key or a password. Each command that takes such
/// words calls it before anything else, since a later answer can repeat them.
pub(crate) fn no_secret(field: &str, words: &str) -> Result<(), Refused> {
    match secret::first_in_words(field, words) {
        Some(found) => Err(Refused::Secret(found)),
        None => Ok(()),
    }
}

impl From<Refusal> for Refused {
    fn from(refusal: Refusal) -> Refused {
        Refused::Rules(refusal)
    }
}

impl From<WriteError> for Refused {
    fn from(error: WriteError) -> Refused {
        match error {
            WriteError::Refused { refusal, .. } => Refused::Rules(refusal),
            WriteError::Failed(words) => Refused::Words(words),
        }
    }
}

/// What a command gives.
pub type Outcome = Result<Answer, Refused>;

/// `outcome` as the command that used `store` gives it, with what its reader
/// must know of what it read: see [`with_not_judged`] and [`as_last_read`].
pub(crate) fn as_read(store: &DriveStore, outcome: Outcome) -> Outcome {
    as_last_read(store, with_not_judged(store, outcome))
}

/// `outcome` as the command that used `store` gives it: where the store holds
/// an act that nothing can judge, an answer's first line names it with why,
/// and its JSON has `not_judged`. A refusal says that itself, where it is for
/// that.
fn with_not_judged(store: &DriveStore, outcome: Outcome) -> Outcome {
    let acts = store.not_judged();
    let Some(line) = not_judged::line(&acts) else {
        return outcome;
    };
    outcome.map(|mut answer| {
        answer.first(pages::plain(&line));
        if let Some(members) = answer.json.as_object_mut() {
            members.insert("not_judged".to_owned(), not_judged::json(&acts));
        }
        answer
    })
}

/// `outcome` as the command that used `store` gives it: where the host's copy
/// did not catch up with the cloud, its first line says so, with since when
/// and how old that is, and its JSON has `as_last_read`; and a refusal says it after its words,
/// since what it did not find can be in the cloud
/// (a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up).
fn as_last_read(store: &DriveStore, outcome: Outcome) -> Outcome {
    let Some(behind) = store.behind() else {
        return outcome;
    };
    let last = behind.since.as_ref().map_or_else(
        || "This host has never read all that the cloud holds".to_owned(),
        |since| {
            let old = OffsetDateTime::parse(since, &Rfc3339)
                .map(|since| format!(", {} ago", follow::length(since, now())))
                .unwrap_or_default();
            format!("It last held all that the cloud holds at {since}{old}")
        },
    );
    let why = match &behind.cause {
        Cause::NoKey(told) => told.clone(),
        Cause::Unreached => "the cloud can't be reached now".to_owned(),
        Cause::Within(within) => format!(
            "this host's copy of the plan did not catch up with the cloud within {} seconds",
            within.as_secs()
        ),
    };
    let line = format!("As last read: {why}. {last}.");
    let mut refused = match outcome {
        Ok(mut answer) => {
            answer.first(pages::plain(&line));
            if let Some(members) = answer.json.as_object_mut() {
                let read = json!({"since": behind.since, "why": behind.why});
                members.insert("as_last_read".to_owned(), read);
            }
            return Ok(answer);
        }
        Err(refused) => refused,
    };
    match &mut refused {
        Refused::Rules(Refusal { words, .. })
        | Refused::InvalidInput(words)
        | Refused::NotFound { words, .. }
        | Refused::Ambiguous { words, .. }
        | Refused::Words(words) => words.push_str(&format!(". {line}")),
        // A planning run's own, whose store is read from its source alone.
        _ => {}
    }
    Err(refused)
}

/// What a command prints, and its exit.
#[derive(Clone, Debug)]
pub struct Printed {
    pub stdout: Stdout,
    pub stderr: String,
    pub exit: u8,
}

/// What a command prints on standard output.
#[derive(Clone, Debug)]
pub enum Stdout {
    /// JSON, which goes there as it is: a page would break it.
    Json(String),
    /// Pages, which the screen lays out.
    Pages(Vec<Page>),
}

/// What `outcome` prints, as JSON where `json` holds, for a command that
/// named no drive: see [`printed_on`].
pub fn printed(outcome: &Outcome, json: bool) -> Printed {
    printed_on(outcome, json, None)
}

/// What `outcome` prints, as JSON where `json` holds: an answer on
/// standard output with exit 0; and an error on standard error, or on
/// standard output as the JSON of [`error`], with exit 3 where a planning
/// run's answers clash and 1 for any other. An error's text is a page in the
/// plain look, so a file that takes the errors holds no code. `named` is
/// the drive that the command named, which each command of Rollway's that helps
/// then names by its id.
pub fn printed_on(outcome: &Outcome, json: bool, named: Option<&DriveId>) -> Printed {
    let refused = match outcome {
        Ok(answer) => {
            return Printed {
                stdout: if json {
                    Stdout::Json(pretty(&answer.json))
                } else {
                    Stdout::Pages(answer.pages.clone())
                },
                stderr: String::new(),
                exit: 0,
            }
        }
        Err(Refused::Goes {
            words,
            json: value,
            exit,
        }) => {
            let answer = Answer::new(pages::plain(words), value.clone());
            return Printed {
                exit: *exit,
                ..printed_on(&Ok(answer), json, named)
            };
        }
        Err(refused) => refused,
    };
    let exit = match refused {
        Refused::Clashes { .. } => 3,
        _ => 1,
    };
    if json {
        Printed {
            stdout: Stdout::Json(pretty(&json!({"error": error(refused, named)}))),
            stderr: String::new(),
            exit,
        }
    } else {
        Printed {
            stdout: Stdout::Pages(Vec::new()),
            stderr: pages::plain(&text(refused)).render(&plain_look()),
            exit,
        }
    }
}

/// `refused` as text for a person, which names no command that helps.
fn text(refused: &Refused) -> String {
    match refused {
        Refused::Rules(refusal) => {
            let mut text = format!(
                "rollway: refused under {}: {}\n",
                word(refusal.rule),
                refusal.words
            );
            if !refusal.offer.is_empty() {
                text.push_str("it offers these changes, in this order:\n");
                for change in &refusal.offer {
                    text.push_str(&format!("  {}\n", json!(change)));
                }
            }
            text
        }
        Refused::InvalidInput(words)
        | Refused::NotFound { words, .. }
        | Refused::Ambiguous { words, .. }
        | Refused::Words(words) => format!("rollway: refused: {words}\n"),
        Refused::Secret(found) => format!("rollway: refused: {}\n", found.words()),
        Refused::Clashes { words, .. } | Refused::Goes { words, .. } => words.clone(),
    }
}

/// `refused` as the object `error` of the family's one form
/// (every-tool-prints-an-error-in-one-json-form): its `kind`, its `message`
/// and `next`, the commands that help, each naming the drive `named` where it
/// is Rollway's. The rules' refusal has its `rule` and its `offer` beside
/// them, clashing answers have what the run committed, and a refusal for a
/// secret has its place as `secret`, in the shape that the rules' module gives.
fn error(refused: &Refused, named: Option<&DriveId>) -> Value {
    let (kind, message, next) = match refused {
        Refused::Rules(refusal) => {
            let helps = || helping(refusal.rule).map(str::to_owned);
            let next = refusal.next.clone().or_else(helps);
            (
                "refused",
                refusal.words.as_str(),
                next.into_iter().collect(),
            )
        }
        Refused::InvalidInput(words) => ("invalid_input", words.as_str(), Vec::new()),
        Refused::Secret(_) => ("invalid_input", secret::WORDS, Vec::new()),
        Refused::NotFound { words, next } => ("not_found", words.as_str(), next.clone()),
        Refused::Ambiguous { words, next } => ("ambiguous", words.as_str(), next.clone()),
        Refused::Words(words) => ("failed", words.as_str(), Vec::new()),
        Refused::Clashes { words, .. } => {
            let text = words.strip_prefix("rollway: ").unwrap_or(words);
            (
                "conflict",
                text.strip_suffix('\n').unwrap_or(text),
                Vec::new(),
            )
        }
        Refused::Goes { words, .. } => ("failed", words.trim(), Vec::new()),
    };
    let next: Vec<String> = next
        .into_iter()
        .map(|command| command_on(named, &command))
        .collect();
    let mut error = json!({"kind": kind, "message": message, "next": next});
    match refused {
        Refused::Rules(refusal) => {
            error["rule"] = json!(refusal.rule);
            error["offer"] = json!(refusal.offer);
        }
        Refused::Secret(found) => error["secret"] = found.json(),
        Refused::Clashes { json, .. } => {
            for (member, value) in json.as_object().into_iter().flatten() {
                error[member.as_str()] = value.clone();
            }
        }
        _ => {}
    }
    error
}

/// The last value of `outcome`, whose command named the drive `named` or none,
/// as `--json` prints it.
pub(crate) fn last_value(outcome: &Outcome, named: Option<&DriveId>) -> Value {
    match outcome {
        Ok(answer) => answer.json.clone(),
        Err(refused) => json!({"error": error(refused, named)}),
    }
}

/// Why `outcome` is refused, on one line with its end, or nothing where it is not:
/// what a run says to the resident that started it.
pub(crate) fn refusal_line(outcome: &Outcome) -> String {
    let value = last_value(outcome, None);
    let words = value["error"]["message"].as_str().unwrap_or_default();
    let words: Vec<&str> = words.split_whitespace().collect();
    if words.is_empty() {
        String::new()
    } else {
        format!("{}\n", words.join(" "))
    }
}

/// The refusal of a run whose `error` object is `error`: the rules', or in
/// words.
fn refused_of(error: &Value) -> Refused {
    let words = error["message"].as_str().unwrap_or_default().to_owned();
    let rule = Rule::deserialize(&error["rule"]);
    let offer = Vec::<Change>::deserialize(&error["offer"]);
    let next = error["next"][0].as_str().map(str::to_owned);
    match (rule, offer) {
        (Ok(rule), Ok(offer)) => Refused::Rules(Refusal {
            rule,
            words,
            offer,
            next,
        }),
        _ => Refused::Words(words),
    }
}

/// `rule` as its one word.
fn word(rule: Rule) -> String {
    json!(rule).as_str().unwrap_or_default().to_owned()
}

/// `command`, naming the drive `named` by its id where one is given and it is
/// a command of Rollway's that names none yet, as one that a run's last value
/// gave does. Another program's names its drive itself.
pub(crate) fn command_on(named: Option<&DriveId>, command: &str) -> String {
    let names_none = command.starts_with("rollway ") && !command.contains(" --drive ");
    match named {
        Some(drive) if names_none => format!("{command} --drive {}", drive.as_str()),
        _ => command.to_owned(),
    }
}

/// Whether `act`, the arguments of a signed act, names `id` anywhere.
pub(crate) fn names(act: &Value, id: &str) -> bool {
    match act {
        Value::String(text) => text == id,
        Value::Array(items) => items.iter().any(|item| names(item, id)),
        Value::Object(members) => members.values().any(|member| names(member, id)),
        _ => false,
    }
}

/// The command that shows the proposals that wait.
const WAITING: &str = "rollway proposals";

/// The command that shows every proposal, the answered ones too.
const PROPOSALS: &str = "rollway proposals --all";

/// The command that runs what is left of the plan, and shows it.
const FOLLOW: &str = "rollway run --follow";

/// The command that starts what waits for a run: the resident, which goes on with each
/// drive of the computer and so takes no `--drive`.
const RESIDENT: &str = "rollway host";

/// The command that makes one pass over the plan.
const RUN: &str = "rollway run";

/// The command that shows the plan.
pub(crate) const PLAN: &str = "rollway plan";

/// The command that shows what waits for a person, and what runs.
const STATUS: &str = "rollway status";

/// The command that shows what a refusal under `rule` is about, or none
/// where the draft alone is wrong or no command shows it. A refusal that names a
/// command of its own ([`Refusal::next`]) gives that one instead: a unit that waits
/// for planning names its ask, where no proposal waits. The match has no
/// wildcard, so that a new rule says what helps before it builds.
fn helping(rule: Rule) -> Option<&'static str> {
    match rule {
        Rule::RepositoryWaits | Rule::UnitInProposal | Rule::UnitWaitsForPlanning => Some(WAITING),
        Rule::ProposalExists
        | Rule::ProposalUnknown
        | Rule::ProposalNotWaiting
        | Rule::RepositoryNotCovered
        | Rule::ChangeOutOfOrder
        | Rule::ChangeUnknown
        | Rule::ProposalChangedSince
        | Rule::AnswerUnitsDiffer
        | Rule::BoltLeftOut
        | Rule::PartsDiffer
        | Rule::PartUnknown
        | Rule::ProposalHasParts
        | Rule::ProposalSignedByMember
        | Rule::ClaimWithNoReason
        | Rule::PlaceWithNoWork => Some(PROPOSALS),
        Rule::BoltExists
        | Rule::BoltNotOpen
        | Rule::BoltOfAnotherRepository
        | Rule::BoltHasWork
        | Rule::BoltManual
        | Rule::BoltAuto
        | Rule::PolicyUnchanged
        | Rule::UnitExists
        | Rule::UnitUnknown
        | Rule::UnitNotQueued
        | Rule::UnitNotStarted
        | Rule::WorkChangedSince
        | Rule::DependentsDiffer
        | Rule::UnitOfAnotherRepository
        | Rule::UnitWaitedFor
        | Rule::NameTaken
        | Rule::WaitUnknown
        | Rule::WaitAcrossBolts
        | Rule::WaitTwice
        | Rule::WaitWithinBolt
        | Rule::WaitNotMerged
        | Rule::WaitNotRunning
        | Rule::WaitsSetSince
        | Rule::BoltAlreadyWork => Some(PLAN),
        Rule::UnitNotCameBack
        | Rule::BoltNotCameBack
        | Rule::BoltRetryNotAMembers
        | Rule::LaunchNotLast
        // The status gives Boom's own words.
        | Rule::RuleNotKnown => Some(STATUS),
        Rule::NamedTwice
        | Rule::LineAfterItself
        | Rule::PointsOffScale
        | Rule::WaitsCircle
        | Rule::ElaborationExists
        | Rule::ElaborationUnknown
        | Rule::ElaborationNotWaiting
        | Rule::ElaborationNotOpened
        | Rule::ElaborationClosed
        | Rule::ElaborationNameTaken
        | Rule::IntentCovered
        | Rule::IntentNotCovered
        | Rule::IntentLast
        | Rule::ElaborationChangedSince
        | Rule::MilestoneExists
        | Rule::MilestoneUnknown
        | Rule::MilestoneReached
        | Rule::MilestonesChangedSince
        | Rule::MilestoneWithNoTarget
        | Rule::TargetExists
        | Rule::TargetUnknown
        | Rule::TargetEnded
        | Rule::TargetsDiffer
        | Rule::TargetNotMet
        | Rule::NoMilestoneOpen
        | Rule::ActNotCounted
        | Rule::ActNotJudged
        | Rule::Unreadable => None,
    }
}

/// `value` as pretty JSON, ending in a new line.
fn pretty(value: &Value) -> String {
    let mut text = serde_json::to_string_pretty(value).expect("an answer's JSON is always written");
    text.push('\n');
    text
}

/// `command`, a command of Rollway's, for a person to run next: it reaches
/// the drive of `host`, which it names unless the folder or the default gives
/// it.
pub(crate) fn next_command(host: &Host, command: &str) -> String {
    command_on(host.store.named(), command)
}

/// Whether the computer's resident `rollway host` runs, and so goes on with the drive
/// of `host` where no cloud leads it: each drive that a command takes is one that a
/// `host.toml` lists.
fn is_kept(host: &Host) -> bool {
    host.store.state().is_some_and(resident::lock::is_running)
}

/// How the approved work of the drive of `host` goes on: `otherwise` with the command
/// that starts the resident, and while one runs that it goes on by itself, with the
/// command that shows it.
fn goes_on(host: &Host, otherwise: &str) -> String {
    if is_kept(host) {
        let follow = next_command(host, FOLLOW);
        format!("Rollway goes on with it by itself. See it: {follow}")
    } else {
        format!("{otherwise}{RESIDENT}")
    }
}

/// The id of the proposal that `given` names, as [`named`] reads it, or,
/// where it is none, of the one that waits: refused naming each where
/// several wait, and where none does, with the command that asks for one on
/// the drive `drive`, where the command named it.
pub fn one_waiting(
    standing: &Standing,
    given: Option<&str>,
    never: &[String],
    drive: Option<&DriveId>,
) -> Result<String, Refused> {
    if let Some(given) = given {
        return named(standing, given, never);
    }
    let waiting = standing.proposals.iter().filter(|each| each.waits());
    let waiting: Vec<&str> = waiting.map(|each| each.proposal.as_str()).collect();
    match waiting.as_slice() {
        [one] => Ok((*one).to_owned()),
        [] => Err(Refused::NotFound {
            words: format!(
                "no proposal waits: `{}` asks for one",
                command_on(drive, "rollway ask")
            ),
            next: vec![PROPOSALS.to_owned()],
        }),
        several => Err(Refused::Ambiguous {
            words: format!(
                "{} proposals wait, {}: name one",
                several.len(),
                several.join(", ")
            ),
            next: vec![WAITING.to_owned()],
        }),
    }
}

/// The id of the proposal of the drive that `given` names: its id, or a
/// prefix of the id that names one proposal of the drive. The proposals of
/// the drive are those of `standing` and those of `never`, the proposals
/// that the store never took, which `rollway show` gives and every other
/// command gives as none
/// (each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows).
/// Refused naming the prefix and each proposal that it names where it
/// names none or several.
pub fn named(standing: &Standing, given: &str, never: &[String]) -> Result<String, Refused> {
    if standing.proposal(given).is_some() || never.iter().any(|id| id == given) {
        return Ok(given.to_owned());
    }
    let mut named: Vec<&str> = standing
        .proposals
        .iter()
        .map(|proposal| proposal.proposal.as_str())
        .chain(never.iter().map(String::as_str))
        .filter(|id| !given.is_empty() && id.starts_with(given))
        .collect();
    named.sort_unstable();
    named.dedup();
    match named.as_slice() {
        [one] => Ok((*one).to_owned()),
        [] => Err(Refused::NotFound {
            words: format!("{given:?} names no proposal of the drive"),
            next: vec![PROPOSALS.to_owned()],
        }),
        several => Err(Refused::Ambiguous {
            words: format!(
                "{given:?} names {} proposals, {}: give more of the id",
                several.len(),
                several.join(", ")
            ),
            next: vec![PROPOSALS.to_owned()],
        }),
    }
}

/// The bolt of `standing` that `given` names: the bolt of the plan whose id
/// it is, else the open bolt whose name it is, of `repository` where one is
/// given. A bolt's name is its own only among the open bolts of its
/// repository
/// (an-open-bolt-and-a-unit-in-work-have-their-own-name-in-their-repository).
/// Refused naming `given` where it names no bolt, and naming each
/// repository where open bolts of several share the name and no
/// repository is given.
pub fn bolt_named(
    standing: &Standing,
    given: &str,
    repository: Option<&str>,
) -> Result<Bolt, Refused> {
    let of = |bolt: &Bolt| repository.is_none_or(|repository| bolt.repository == repository);
    if let Some(bolt) = standing.plan.bolt(given) {
        return if of(bolt) {
            Ok(bolt.clone())
        } else {
            Err(Refused::NotFound {
                words: format!(
                    "bolt {given} ({}) is of {}, not of {}",
                    bolt.name,
                    bolt.repository,
                    repository.unwrap_or_default()
                ),
                next: vec![PLAN.to_owned()],
            })
        };
    }
    let named: Vec<&Bolt> = standing
        .plan
        .bolts
        .iter()
        .filter(|bolt| bolt.is_open() && bolt.name == given && of(bolt))
        .collect();
    match named.as_slice() {
        [one] => Ok((*one).clone()),
        [] => Err(Refused::NotFound {
            words: match repository {
                Some(repository) => {
                    format!("{given:?} names no bolt of the plan and no open bolt of {repository}")
                }
                None => format!("{given:?} names no bolt of the plan and no open bolt"),
            },
            next: vec![PLAN.to_owned()],
        }),
        several => {
            let mut repositories: Vec<&str> = several
                .iter()
                .map(|bolt| bolt.repository.as_str())
                .collect();
            repositories.sort_unstable();
            Err(Refused::Ambiguous {
                words: format!(
                    "{given:?} names an open bolt of each of {}: give --repository",
                    repositories.join(" and ")
                ),
                next: vec![PLAN.to_owned()],
            })
        }
    }
}

/// The host's clock: the moment now in UTC, to the second.
pub fn now() -> OffsetDateTime {
    let now = OffsetDateTime::now_utc();
    now.replace_nanosecond(0).unwrap_or(now)
}

/// `at` in RFC 3339 in UTC, as an event's `at` gives it.
pub fn moment(at: OffsetDateTime) -> String {
    at.to_offset(UtcOffset::UTC)
        .format(&Rfc3339)
        .expect("a moment in UTC is always written in RFC 3339")
}

/// The answer of a command whose signed act, which `act` names, waits on the
/// host's copy: that it waits, since the cloud can still put another event
/// before it by which it doesn't count, and `next`, the command that shows
/// how things stand. It calls no such act signed.
fn waits_for_cloud(act: &str, next: String, mut json: Value) -> Answer {
    json["waits_for_cloud"] = json!(true);
    json["next"] = json!([next]);
    let mut page = pages::plain(&format!(
        "{act} waits to reach the cloud, which can still pass it over, so nothing starts or changes yet."
    ));
    page.push(pages::command("See how things stand: ", &next));
    Answer::new(page, json)
}

/// The time of day of `at` on a clock at `offset`, as `3:51 PM`, or in UTC,
/// which it then says.
fn time_of_day(at: OffsetDateTime, offset: Option<UtcOffset>) -> String {
    let at = at.to_offset(offset.unwrap_or(UtcOffset::UTC));
    let (hour, minute) = (at.hour(), at.minute());
    let half = if hour < 12 { "AM" } else { "PM" };
    let utc = if offset.is_none() { " UTC" } else { "" };
    format!("{}:{minute:02} {half}{utc}", (hour + 11) % 12 + 1)
}

/// The host's source of ids: 32 lowercase hexadecimal digits, as version
/// 1's `id` gives them, of the moment in milliseconds and ten random bytes.
/// Each id that a process makes sorts after the one before it, so what the
/// rules hold by id stands in the order in which it was made.
pub fn new_id() -> Result<String, String> {
    static LAST: Mutex<u128> = Mutex::new(0);
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes[6..])
        .map_err(|error| format!("no random bytes for an id: {error}"))?;
    let random = u128::from_be_bytes(bytes);
    let millis = now().unix_timestamp_nanos().unsigned_abs() / 1_000_000;
    let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
    let made = (millis << 80) | random;
    *last = if made > *last {
        made
    } else {
        *last + 1 + (random >> 16)
    };
    Ok(format!("{:032x}", *last))
}

/// The last 8 digits of `id`, which tell a name from another of the same
/// minute: an id's last digits are random, and its first are its moment.
fn last_digits(id: &str) -> &str {
    &id[id.len().saturating_sub(8)..]
}

#[cfg(test)]
mod tests {
    use weir_resident::kit::{self, Setup};

    use super::support::{self, id, kind, made_bolt, unit, ROLLWAY};
    use super::*;
    use crate::drive::{DriveFrom, Taken};

    fn refusal() -> Refused {
        Refused::Rules(Refusal {
            rule: Rule::WaitAcrossBolts,
            words: "unit 01 (a) waits for unit 02 (b) of bolt 0b (c), which has not landed: put unit 01 (a) into that bolt, or plan it once that bolt has landed"
                .into(),
            offer: vec![Change::Move {
                unit: "02".into(),
                bolt: Some("0a".into()),
            }],
            next: None,
        })
    }

    /// A rules' refusal with an offer, printed as text: why and each
    /// change that it offers on standard error, nothing on standard output,
    /// and exit 1.
    #[test]
    fn a_refusal_printed_as_text() {
        let printed = printed(&Err(refusal()), false);
        assert_eq!(printed.exit, 1);
        assert_eq!(printed.stdout(), "");
        assert_eq!(
            printed.stderr,
            " rollway: refused under wait-across-bolts: unit 01 (a) waits for unit 02 (b) of bolt 0b (c),\n \
             which has not landed: put unit 01 (a) into that bolt, or plan it once that bolt has landed\n \
             it offers these changes, in this order:\n   \
             {\"act\":\"move\",\"unit\":\"02\",\"bolt\":\"0a\"}\n"
        );
    }

    /// The same refusal printed as JSON: an `error` of kind `refused` with
    /// its words, the command that helps, its rule and its offer on standard
    /// output, nothing on standard error, and exit 1.
    #[test]
    fn a_refusal_printed_as_json() {
        let printed = printed(&Err(refusal()), true);
        assert_eq!(printed.exit, 1);
        assert_eq!(printed.stderr, "");
        let value: Value = serde_json::from_str(&printed.stdout()).unwrap();
        assert_eq!(
            value,
            json!({"error": {
                "kind": "refused",
                "message": "unit 01 (a) waits for unit 02 (b) of bolt 0b (c), which has not landed: put unit 01 (a) into that bolt, or plan it once that bolt has landed",
                "next": ["rollway plan"],
                "rule": "wait-across-bolts",
                "offer": [{"act": "move", "unit": "02", "bolt": "0a"}],
            }})
        );
    }

    /// A refusal in words is of kind `failed`, and has no rule and no offer,
    /// both ways.
    #[test]
    fn a_refusal_in_words() {
        let refused = Err(Refused::Words("the store does not open".into()));
        let text = printed(&refused, false);
        assert_eq!(
            (text.stdout().as_str(), text.stderr.as_str(), text.exit),
            ("", " rollway: refused: the store does not open\n", 1)
        );
        let as_json = printed(&refused, true);
        assert_eq!(as_json.exit, 1);
        let value: Value = serde_json::from_str(&as_json.stdout()).unwrap();
        assert_eq!(
            value,
            json!({"error": {"kind": "failed", "message": "the store does not open", "next": []}})
        );
    }

    /// Each kind of error but `conflict`, by what a command refuses, with
    /// its text, which names no command that helps, and its JSON, of which
    /// the rules' refusal alone has a rule and an offer, and that for a secret
    /// alone its place.
    #[test]
    fn each_error_has_its_kind() {
        for (refused, stderr, error) in [
            (
                Refused::Rules(Refusal::new(Rule::RepositoryWaits, "0a waits")),
                "rollway: refused under repository-waits: 0a waits\n",
                json!({
                    "kind": "refused",
                    "message": "0a waits",
                    "next": ["rollway proposals"],
                    "rule": "repository-waits",
                    "offer": [],
                }),
            ),
            (
                Refused::InvalidInput("the draft is not JSON".into()),
                "rollway: refused: the draft is not JSON\n",
                json!({"kind": "invalid_input", "message": "the draft is not JSON", "next": []}),
            ),
            (
                Refused::Secret(secret::first_in_words("/notes", &support::with_a_secret()).unwrap()),
                "rollway: refused: This looks like a key or a password, so it isn't kept. Take it out and send\n again. It is in `/notes`, on line 1: a token with a known opening\n",
                json!({
                    "kind": "invalid_input",
                    "message": "This looks like a key or a password, so it isn't kept. Take it out and send again.",
                    "next": [],
                    "secret": {
                        "field": "/notes",
                        "line": 1,
                        "from": 14,
                        "to": 54,
                        "form": "a token with a known opening",
                    },
                }),
            ),
            (
                Refused::NotFound {
                    words: "no bolt a".into(),
                    next: vec!["rollway plan".into()],
                },
                "rollway: refused: no bolt a\n",
                json!({"kind": "not_found", "message": "no bolt a", "next": ["rollway plan"]}),
            ),
            (
                Refused::Ambiguous {
                    words: "two bolts a".into(),
                    next: vec!["rollway plan".into()],
                },
                "rollway: refused: two bolts a\n",
                json!({"kind": "ambiguous", "message": "two bolts a", "next": ["rollway plan"]}),
            ),
            (
                Refused::Words("no store".into()),
                "rollway: refused: no store\n",
                json!({"kind": "failed", "message": "no store", "next": []}),
            ),
        ] {
            let outcome = Err(refused);
            let text = printed(&outcome, false);
            assert_eq!(
                (text.stdout().as_str(), text.stderr.as_str(), text.exit),
                ("", format!(" {stderr}").as_str(), 1)
            );
            let as_json = printed(&outcome, true);
            assert_eq!((as_json.stderr.as_str(), as_json.exit), ("", 1));
            let value: Value = serde_json::from_str(&as_json.stdout()).unwrap();
            assert_eq!(value, json!({"error": error}));
        }
    }

    /// Each of the rules, by its word, under the one command that helps
    /// with it where the refusal names none of its own, or under none.
    #[test]
    fn the_commands_that_help_with_each_rule() {
        let table: [(Option<&str>, &[&str]); 5] = [
            (
                Some("rollway status"),
                &[
                    "unit-not-came-back",
                    "bolt-not-came-back",
                    "bolt-retry-not-a-members",
                    "launch-not-last",
                    "rule-not-known",
                ],
            ),
            (
                Some("rollway proposals"),
                &[
                    "repository-waits",
                    "unit-waits-for-planning",
                    "unit-in-proposal",
                ],
            ),
            (
                Some("rollway proposals --all"),
                &[
                    "proposal-exists",
                    "proposal-unknown",
                    "proposal-not-waiting",
                    "repository-not-covered",
                    "change-out-of-order",
                    "change-unknown",
                    "proposal-changed-since",
                    "answer-units-differ",
                    "bolt-left-out",
                    "parts-differ",
                    "part-unknown",
                    "proposal-has-parts",
                    "proposal-signed-by-member",
                    "claim-with-no-reason",
                    "place-with-no-work",
                ],
            ),
            (
                Some("rollway plan"),
                &[
                    "bolt-exists",
                    "bolt-not-open",
                    "bolt-of-another-repository",
                    "bolt-has-work",
                    "bolt-manual",
                    "bolt-auto",
                    "bolt-already-work",
                    "policy-unchanged",
                    "unit-exists",
                    "unit-unknown",
                    "unit-not-queued",
                    "unit-not-started",
                    "work-changed-since",
                    "dependents-differ",
                    "unit-of-another-repository",
                    "unit-waited-for",
                    "name-taken",
                    "wait-unknown",
                    "wait-across-bolts",
                    "wait-not-merged",
                    "wait-twice",
                    "wait-within-bolt",
                    "wait-not-running",
                    "waits-set-since",
                ],
            ),
            (
                None,
                &[
                    "named-twice",
                    "line-after-itself",
                    "points-off-scale",
                    "waits-circle",
                    "elaboration-exists",
                    "elaboration-unknown",
                    "elaboration-not-waiting",
                    "elaboration-not-opened",
                    "elaboration-closed",
                    "elaboration-name-taken",
                    "intent-covered",
                    "intent-not-covered",
                    "intent-last",
                    "elaboration-changed-since",
                    "act-not-counted",
                    "act-not-judged",
                    "unreadable",
                    "milestone-exists",
                    "milestone-unknown",
                    "milestone-reached",
                    "milestones-changed-since",
                    "milestone-with-no-target",
                    "target-exists",
                    "target-unknown",
                    "target-ended",
                    "targets-differ",
                    "target-not-met",
                    "no-milestone-open",
                ],
            ),
        ];
        for rule in Rule::ALL {
            let word = word(rule);
            let commands: Vec<Option<&str>> = table
                .iter()
                .filter(|(_, rules)| rules.contains(&word.as_str()))
                .map(|(command, _)| *command)
                .collect();
            assert_eq!(commands, [helping(rule)], "{word}");
        }
    }

    /// A named drive, `d1` or `local`, which is named like any other: each
    /// command of Rollway's that helps names it, and one of Boom's stays as it
    /// is; with none named, each stays as it is.
    #[test]
    fn the_commands_that_help_name_the_drive() {
        let boom = "boom repo show --drive d1";
        let refused = Err(Refused::NotFound {
            words: "it is not there".into(),
            next: vec!["rollway proposals --all".into(), boom.into()],
        });
        let next = |named: Option<&str>| {
            let named = named.map(|drive| DriveId::new(drive).unwrap());
            let printed = printed_on(&refused, true, named.as_ref());
            let value: Value = serde_json::from_str(&printed.stdout()).unwrap();
            value["error"]["next"].clone()
        };
        for drive in ["d1", "local"] {
            let named = format!("rollway proposals --all --drive {drive}");
            assert_eq!(next(Some(drive)), json!([named, boom]));
        }
        assert_eq!(next(None), json!(["rollway proposals --all", boom]));
    }

    /// A command that is printed to run next names the drive that `--drive` or
    /// the variable gave, `local` like any other, and none that the folder's
    /// repository or the default gave. So does a run's last value.
    #[test]
    fn a_printed_command_names_a_named_drive() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            for (from, is_named) in [
                (DriveFrom::Named, true),
                (DriveFrom::Variable, true),
                (DriveFrom::Repository, false),
                (DriveFrom::Default, false),
            ] {
                for id in ["d1", "local"] {
                    let drive = DriveId::new(id).unwrap();
                    let named = Taken { drive, from }.named().cloned();
                    host.store = host.store.clone().naming(named);
                    let expected = if is_named {
                        format!("{FOLLOW} --drive {id}")
                    } else {
                        FOLLOW.to_owned()
                    };
                    assert_eq!(next_command(&host, FOLLOW), expected, "{from:?}");
                    let refused = Err(Refused::NotFound {
                        words: "it is not there".into(),
                        next: vec![FOLLOW.into()],
                    });
                    let last = last_value(&refused, host.store.named());
                    assert_eq!(last["error"]["next"], json!([expected]), "{from:?}");
                }
            }
        });
    }

    /// A refusal of the rules that gives a command of its own names the drive
    /// in it once, also where a follow prints it again from a run's last value.
    #[test]
    fn a_refusals_own_command_names_the_drive_once() {
        let ask = "rollway ask example/crew a-newer-rule";
        let d1 = DriveId::new("d1").unwrap();
        for (named, expected) in [
            (Some(&d1), format!("{ask} --drive d1")),
            (None, ask.to_owned()),
        ] {
            let refused = Refused::Rules(Refusal {
                rule: Rule::UnitWaitsForPlanning,
                words: "the unit waits for planning".into(),
                offer: Vec::new(),
                next: Some(ask.into()),
            });
            let first = last_value(&Err(refused), named);
            assert_eq!(first["error"]["next"], json!([expected]));
            let again = last_value(&Err(refused_of(&first["error"])), named);
            assert_eq!(again["error"]["next"], json!([expected]));
        }
    }

    /// An approval and a sheet where no proposal waits: the words name the
    /// command that asks for one, on `d1` where the command named it, and with
    /// no option where it named none.
    #[test]
    fn no_proposal_waits_on_a_named_drive() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            for (named, ask) in [
                (Some("d1"), "`rollway ask --drive d1` asks for one"),
                (None, "`rollway ask` asks for one"),
            ] {
                let named = named.map(|drive| DriveId::new(drive).unwrap());
                host.store = host.store.clone().naming(named);
                let approve = answer::ToAnswer::of(answer::Answering::Approve, None);
                let approved = answer::answer(&mut host, &approve).await.map(|_| ());
                let shown = show::show(&mut host, None, false).await.map(|_| ());
                for outcome in [approved, shown] {
                    match outcome {
                        Err(Refused::NotFound { words, .. }) => {
                            assert!(words.contains(ask), "{words}");
                        }
                        other => panic!("{ask}: {other:?}"),
                    }
                }
            }
        });
    }

    /// An answer is its text, or its JSON, on standard output, with exit 0.
    #[test]
    fn an_answer_printed_both_ways() {
        let page = pages::plain("the plan holds no bolt");
        let answer = Ok(Answer::new(page, json!({"repositories": []})));
        let text = printed(&answer, false);
        assert_eq!(
            (text.stdout().as_str(), text.stderr.as_str(), text.exit),
            (" the plan holds no bolt\n", "", 0)
        );
        let as_json = printed(&answer, true);
        assert_eq!(as_json.exit, 0);
        assert_eq!(as_json.stdout(), "{\n  \"repositories\": []\n}\n");
    }

    /// A proposal and a bolt named by what nothing has and by what several
    /// have, a bolt of another repository than the one given among them:
    /// each of its kind, with the command that shows the proposals or the
    /// plan.
    #[test]
    fn a_name_of_none_and_of_several() {
        const FLUME: &str = "boomdrivedev/flume";
        kit::run(Setup::default(), |kit| async move {
            let host = support::host(&kit, "");
            let (first, second) = (id(0xa1), id(0xa2));
            let (ours, theirs) = (id(0xb1), id(0xb2));
            let mut their_bolt = made_bolt(&theirs, "the-bolt");
            their_bolt["repository"] = json!(FLUME);
            let mut their_unit = unit(&id(0xc2), Some(&theirs), "the-unit", &[]);
            their_unit["repository"] = json!(FLUME);
            support::approved(
                &host,
                first.clone(),
                &[made_bolt(&ours, "the-bolt"), their_bolt],
                &[unit(&id(0xc1), Some(&ours), "the-unit", &[]), their_unit],
            )
            .await;
            support::made(&host, &second, &[made_bolt(&id(0xb3), "next")], &[]).await;
            let (standing, _) = host.store.read().await.unwrap();

            let proposals = json!(["rollway proposals --all"]);
            for (given, expected) in [
                ("ffff", "not_found"),
                ("", "not_found"),
                (&first[..31], "ambiguous"),
            ] {
                assert_eq!(
                    kind(named(&standing, given, &[])),
                    (expected.to_owned(), proposals.clone()),
                    "{given}"
                );
            }
            let plan = json!(["rollway plan"]);
            for (given, repository, expected) in [
                ("no-bolt", None, "not_found"),
                ("next", Some(ROLLWAY), "not_found"),
                (ours.as_str(), Some(FLUME), "not_found"),
                ("the-bolt", None, "ambiguous"),
            ] {
                assert_eq!(
                    kind(bolt_named(&standing, given, repository)),
                    (expected.to_owned(), plan.clone()),
                    "{given}"
                );
            }
        });
    }

    #[test]
    fn a_time_of_day() {
        let at = OffsetDateTime::from_unix_timestamp(1_796_115_600).unwrap();
        let hours = |hours| UtcOffset::from_hms(hours, 0, 0).ok();
        for (offset, expected) in [
            (None, "9:00 AM UTC"),
            (hours(-9), "12:00 AM"),
            (hours(3), "12:00 PM"),
            (UtcOffset::from_hms(5, 45, 0).ok(), "2:45 PM"),
        ] {
            assert_eq!(time_of_day(at, offset), expected);
        }
    }

    #[test]
    fn a_moment_and_an_id() {
        let at = OffsetDateTime::from_unix_timestamp(1_796_115_600).unwrap();
        assert_eq!(moment(at), "2026-12-01T09:00:00Z");
        let id = new_id().unwrap();
        assert_eq!(id.len(), 32);
        assert!(
            id.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')),
            "{id}"
        );
        let mut made = vec![id];
        made.extend((0..1000).map(|_| new_id().unwrap()));
        assert!(made.is_sorted_by(|a, b| a < b), "{made:?}");
    }
}

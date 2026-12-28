//! What Rollway asks flume, and the reading of flume's answers: the launches
//! and ends of a drive's store past a number, the folder of a repository's
//! clone, the kinds that can run there, the launch of a place and the end of
//! one, and a place's status:
//! its stages, the head of its branch, its tasks, what its agent does, and
//! the hold or the role that its next move waits for.
//! Each is the program `flume` of the
//! `PATH` with `--json`, run through weir-resident's seam [`Run`]
//! (each-process-a-tool-starts-goes-through-weir-residents-child-call), and
//! flume's store is read through flume alone
//! (a-reader-keeps-its-own-position).
//!
//! Each call ends at its limit, so that a flume that hangs holds no pass for
//! good (a-call-that-can-wait-never-holds-a-queue): a read or a done at the
//! family's limit for a try, a launch at [`LAUNCH_FOR`], the ask for a bolt's merge
//! at [`SUBMIT_FOR`], and a follow's read of a place, which holds nothing else
//! back, at [`STATUS_FOR`]. A place is asked for by its one line ([`line`])
//! first, which costs flume a tenth of its whole status. [`is_slow`] knows the words of a read that got no
//! answer within its limit. A launch that is stopped can leave a place that no
//! answer names. The pass reads flume's store again after its launches, so it
//! finds that place there.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use rollway_rules::records::{Fact, Record};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_bounded::{Halt, Stopped, TRY_FOR};
use weir_resident::children::{Call, Ended, Run};

use crate::programs;

/// The program.
pub const FLUME: &str = "flume";

/// The most that a launch may take. A launch readies its place before it
/// answers, and flume ends that setup at 55 minutes, so an hour ends only a
/// launch of a flume that hangs.
pub const LAUNCH_FOR: Duration = Duration::from_secs(60 * 60);

/// The most that the ask for a bolt's merge may take. It runs no setup, and
/// flume waits up to 60 seconds for each line of the merge queue's answer.
pub const SUBMIT_FOR: Duration = Duration::from_secs(5 * 60);

/// The most that a read of one place may take where nothing waits for it: on
/// a busy host flume's whole status of a place takes more than the family's
/// limit for a try.
pub const STATUS_FOR: Duration = Duration::from_secs(5 * 60);

/// The launches and ends of one read, in the order of flume's store.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Records {
    /// The number of the last event read, launch or end or not.
    pub last: i64,
    #[serde(rename = "launches", deserialize_with = "each_record")]
    pub records: Vec<Record>,
}

/// Each record of a read. flume's store holds the places of the whole drive,
/// so one that does not read is [`Fact::Unread`] and spoils no other, and one
/// with no number or no place is no record.
fn each_record<'de, D: Deserializer<'de>>(given: D) -> Result<Vec<Record>, D::Error> {
    let given = Vec::<Value>::deserialize(given)?;
    let records = given.into_iter().filter_map(|value| {
        let (number, place) = (
            value["number"].as_i64()?,
            value["place"].as_str()?.to_owned(),
        );
        let name = value["launch"]["name"].as_str().map(str::to_owned);
        let read = serde_json::from_value(value);
        Some(read.unwrap_or_else(|error| Record {
            number,
            place,
            fact: Fact::Unread {
                name,
                why: error.to_string(),
            },
        }))
    });
    Ok(records.collect())
}

/// What a launch asks of flume.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Launch {
    pub drive: String,
    /// The folder of the repository's clone.
    pub repository: PathBuf,
    /// The kind, whose version flume picks where it names none.
    pub kind: String,
    pub name: String,
    /// The branch to start from, or none for the repository's default
    /// branch.
    pub base: Option<String>,
    pub brief: String,
    /// The recipient of the place's ends, or none for the one that flume
    /// finds.
    pub recipient: Option<String>,
    /// How early flume gives the place an agent, the higher number first,
    /// or none for flume's own.
    pub priority: Option<i64>,
}

/// The recipient that Rollway names where flume finds nobody to answer a
/// launch: Rollway itself waits for the place's end and says it.
pub const RECIPIENT: &str = "rollway";

/// Whether flume refused a launch in `words` because it finds nobody to
/// answer it. It then made nothing.
pub fn finds_no_recipient(words: &str) -> bool {
    words.contains("finds no one to answer it") || words.contains("names no recipient")
}

/// flume's own line where it refused a launch in `words` because of the
/// launch's priority: a number that it does not take, or a flume that takes
/// none. It then made nothing. The quote tells the option from a place's
/// name that holds the word.
pub fn refuses_priority(words: &str) -> Option<String> {
    let line = words.lines().find(|line| line.contains("'--priority"))?;
    let (_, line) = line.split_once("error: ").unwrap_or(("", line));
    Some(line.trim().to_owned())
}

/// The reads of flume, each of which has a limit, as their calls name them.
const READS: [&str; 5] = [LAUNCHES, CLONE, STATUS, LINE, LIST];
const LAUNCHES: &str = "flume launches";
const CLONE: &str = "flume clone";
const STATUS: &str = "flume status";
const LINE: &str = "flume status --line";
const LIST: &str = "flume list";

/// What flume runs on, as the words of a call that was stopped name it.
const HOST: &str = "the host";

/// Whether `words` hold those of a read of flume that got no answer within
/// its limit, so that the same read can be answered later. What flume
/// refuses in words of its own is an answer.
pub fn is_slow(words: &str) -> bool {
    stops().any(|stop| words.contains(&stop))
}

/// The words of each read that was stopped at a limit of its.
fn stops() -> impl Iterator<Item = String> {
    let of = |read: &'static str| {
        [TRY_FOR, STATUS_FOR].map(|limit| weir_bounded::stopped(read, HOST, limit))
    };
    READS.into_iter().flat_map(of)
}

/// `words` as a person reads them: that flume is slow, in the place of the
/// words of a read that got no answer within its limit.
pub fn plainly(words: &str) -> String {
    stops().fold(words.to_owned(), |words, stop| {
        words.replace(&stop, "Flume is slow to answer")
    })
}

/// The kinds of Rollway's own plugin that it launches.
const KINDS: [&str; 2] = ["rollway/plan@3", "rollway/bolt@1"];

/// The command that locks the kind that flume refused a launch of in
/// `words`, because neither the repository nor the host locks it, and with
/// a kind of Rollway's own the others too, so that a person locks once; none
/// for another refusal. flume then made nothing.
pub fn unlocked(words: &str) -> Option<String> {
    let (before, _) = words.split_once(" is recorded in no lock")?;
    let refused = before.rsplit(' ').next()?;
    let name = |kind: &str| kind.split('@').next().map(str::to_owned);
    if !KINDS.iter().any(|kind| name(kind) == name(refused)) {
        return Some(format!("flume kinds lock --host {refused}"));
    }
    let kinds = KINDS.map(|kind| {
        if name(kind) == name(refused) {
            refused
        } else {
            kind
        }
    });
    Some(format!("flume kinds lock --host {}", kinds.join(" ")))
}

/// A place that flume made for a launch.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Made {
    /// Its location.
    pub place: String,
    /// Its id in flume's store, or none from a flume that names none.
    #[serde(default)]
    pub store_id: Option<String>,
    /// Why flume refused the launch's priority, where it made the place
    /// without one.
    #[serde(skip)]
    pub no_priority: Option<String>,
}

/// A place as `flume status` gives it, of which Rollway reads what a person
/// follows. Whatever else it holds, or lacks, changes nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Place {
    pub store_id: Option<String>,
    /// Its location, the folder of its tree.
    #[serde(deserialize_with = "or_none")]
    pub place: Option<PathBuf>,
    /// The head of its branch.
    #[serde(deserialize_with = "or_none")]
    pub head: Option<String>,
    /// The branch that it was cut from.
    #[serde(deserialize_with = "or_none")]
    pub base: Option<String>,
    /// The session of the stage that the place started last.
    pub current: Option<String>,
    pub stages: Vec<Stage>,
    pub agent: Option<Agent>,
    /// The tasks of its change, or none.
    #[serde(deserialize_with = "or_none")]
    pub tasks: Vec<Task>,
    pub submission: Option<Submission>,
    /// The move that the place waits on its caller for.
    pub waiting_on: Option<Waiting>,
    /// The run of a kind with a statechart.
    pub statechart: Option<Chart>,
    /// The fixes that flume launched for a base place, each live or ended.
    pub fixes: Vec<Fix>,
    /// What holds the place back, whichever move it is on.
    #[serde(deserialize_with = "or_none")]
    pub holds: Vec<Held>,
    /// The checks that sluice says failed the submission. flume gives none of
    /// them, so a read adds them.
    #[serde(skip)]
    pub failed: Option<FailedChecks>,
}

/// A hold as flume records it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Held {
    /// `waiting`, `stage` or `submission`.
    on: String,
    /// The stage that it is on.
    #[serde(deserialize_with = "or_none")]
    stage: Option<String>,
    /// Who put it, `<stream>/<role>`.
    #[serde(deserialize_with = "or_none")]
    by: Option<String>,
    #[serde(deserialize_with = "or_none")]
    words: Option<String>,
}

/// The hold that covers a place's next move, as a person reads it. What
/// flume does not give is none
/// (a-figure-a-tool-cannot-measure-is-absent-with-its-reason).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hold {
    /// The role that put it.
    pub who: Option<String>,
    /// What ends it, as `it is started`.
    pub until: String,
    /// Why, whole.
    pub reason: Option<String>,
    /// The question that it holds back.
    pub question: Option<String>,
}

impl Hold {
    /// The hold in one line, with no reason.
    pub fn line(&self) -> String {
        let who = self.who.iter().map(|who| format!(", by {who}"));
        let until = Some(&self.until).filter(|until| !until.is_empty());
        let until = until.map(|until| format!(", until {until}"));
        let parts: String = who.chain(until).collect();
        format!("on hold{parts}")
    }
}

/// `role`, `<stream>/<role>`, with no stream; none of an empty one.
fn role(role: &str) -> Option<String> {
    let role = role.rsplit('/').next()?.trim();
    (!role.is_empty()).then(|| role.to_owned())
}

/// `words` with no character that a terminal obeys, or none where nothing is
/// left.
fn clean(words: &str) -> Option<String> {
    let words = words.replace('\t', " ");
    let kept = words.chars().filter(|c| !c.is_control() || *c == '\n');
    let kept: String = kept.collect();
    let kept = kept.trim();
    (!kept.is_empty()).then(|| kept.to_owned())
}

/// The checks that failed one submission.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FailedChecks {
    /// The submission's number in the merge queue.
    pub submission: String,
    pub checks: Vec<FailedCheck>,
}

/// A check that failed a submission.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FailedCheck {
    pub check: String,
    /// Why, where sluice gives it.
    pub why: Option<String>,
}

/// A place's one line, the short form of its status. It names neither the
/// place's id nor the head of its branch, its agent's program, its submission
/// nor what it asks, which the whole status alone gives.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Line {
    #[serde(deserialize_with = "or_none")]
    pub stage: Option<String>,
    /// Which run of its stage it is at.
    run: Value,
    /// Its tasks, `<done>/<all>`.
    #[serde(deserialize_with = "or_none")]
    tasks: Option<String>,
    /// What it does, in flume's words, such as `working`.
    pub state: String,
}

impl Line {
    /// Whether the place goes on by itself, so that its whole status holds no
    /// words for a person. A state that Rollway does not know counts as one
    /// that can wait for a person.
    pub fn goes_on(&self) -> bool {
        matches!(self.state.as_str(), "working" | "waiting for room")
    }

    /// Whether the place waits for a person, its caller or the end of a
    /// hold, by its state alone.
    pub fn waits(&self) -> bool {
        self.is_held() || self.state.starts_with("waiting on ")
    }

    /// Whether the place is on hold. The line does not say who holds it, nor
    /// until when.
    pub fn is_held(&self) -> bool {
        self.state == "held"
    }

    /// Whether `other` differs at most in the tasks that are done, which the
    /// line gives whole.
    pub fn is_at_the_same(&self, other: &Line) -> bool {
        (&self.stage, &self.run, &self.state) == (&other.stage, &other.run, &other.state)
    }

    /// The tasks, or none where the line gives none.
    pub fn tasks(&self) -> Option<Vec<Task>> {
        let (done, all) = self.tasks.as_deref()?.split_once('/')?;
        let (done, all): (usize, usize) = (done.parse().ok()?, all.parse().ok()?);
        Some((0..all).map(|at| Task { ticked: at < done }).collect())
    }
}

/// A field that Rollway shows and does nothing by: one of another form is as
/// one that flume does not give.
pub(crate) fn or_none<'de, D: Deserializer<'de>, T: DeserializeOwned + Default>(
    given: D,
) -> Result<T, D::Error> {
    let given = Value::deserialize(given)?;
    Ok(serde_json::from_value(given).unwrap_or_default())
}

/// A moment that flume gives as a number of seconds or in RFC 3339, or none
/// for any other form.
fn moment<'de, D: Deserializer<'de>>(given: D) -> Result<Option<OffsetDateTime>, D::Error> {
    let given = Value::deserialize(given)?;
    Ok(match given.as_str() {
        Some(text) => OffsetDateTime::parse(text, &Rfc3339).ok(),
        None => given
            .as_i64()
            .and_then(|seconds| OffsetDateTime::from_unix_timestamp(seconds).ok()),
    })
}

/// A task of a place's change.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Task {
    pub ticked: bool,
}

/// A fix that flume launched by itself for a base place whose merge failed
/// or conflicts.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Fix {
    pub name: String,
    /// Its location, which flume's commands take as they do a name.
    pub place: String,
    /// `live`, `landed`, `dropped` or `refused`.
    pub ended: String,
}

impl Place {
    /// Whether the merge of what the base place holds now is to be asked
    /// for: nobody asked, which flume says itself, also where a fix has
    /// landed since the merge queue sent the last request back, and no fix
    /// is live, whose landing changes what is asked for.
    pub fn is_unsubmitted(&self) -> bool {
        let is_live = |fix: &Fix| fix.ended == "live";
        let waits = self.waiting_on.as_ref();
        waits.is_some_and(Waiting::is_for_a_request) && !self.fixes.iter().any(is_live)
    }

    /// The hold that covers the place's next move, or none. One on a later
    /// stage or on the submission covers no question that the place asks now.
    pub fn hold(&self) -> Option<Hold> {
        let waiting = self.waiting_on.as_ref()?;
        let on = |on: &str| self.holds.iter().find(|held| held.on == on);
        let is_question = waiting.is_question();
        let question = waiting.words.as_deref().filter(|_| is_question);
        if let Some(held) = on("waiting") {
            let until = if is_question {
                "its question is answered"
            } else {
                "it is started again"
            };
            return Some(held.until(until, None, question.and_then(clean)));
        }
        if waiting.why != "on_hold" {
            return None;
        }
        let words = waiting.words.as_deref();
        let (held, until) = match &waiting.stage {
            Some(stage) => {
                let is_of_it = |held: &&Held| {
                    let of = held.stage.as_deref().map(stage_name);
                    held.on == "stage" && of == Some(stage_name(stage))
                };
                (self.holds.iter().find(is_of_it), "it is started")
            }
            None => (on("submission"), "it is sent to the merge queue"),
        };
        let unnamed = Held::default();
        Some(held.unwrap_or(&unnamed).until(until, words, None))
    }

    /// The role that the agent of the place asks its question, or none where
    /// it asks nothing or names nobody.
    pub fn addressee(&self) -> Option<String> {
        let waiting = self.waiting_on.as_ref()?;
        let asked = waiting.stage.as_deref().filter(|_| waiting.why == "answer");
        let asked = stage_name(asked?);
        let mut stages = self.stages.iter().rev();
        let stage = stages.find(|stage| stage_name(&stage.name) == asked && stage.end.is_some())?;
        role(stage.end.as_ref()?.addressee.as_deref()?)
    }

    /// When the agent of the current stage began, or none where flume does
    /// not give it, as for a kind with no statechart.
    pub fn began(&self) -> Option<OffsetDateTime> {
        let (stage, _) = self.current.as_deref()?.split_once('#')?;
        let run = format!("{stage}.run");
        let mut regions = self.statechart.as_ref()?.regions.iter();
        let region = regions.find(|each| each.region == run && each.state == "working")?;
        region.since
    }
}

impl Held {
    /// This hold, which ends once `until`, with `words` as the reason where it
    /// has none, and the `question` that it holds back.
    fn until(&self, until: &str, words: Option<&str>, question: Option<String>) -> Hold {
        Hold {
            who: self.by.as_deref().and_then(role),
            until: until.to_owned(),
            reason: self.words.as_deref().or(words).and_then(clean),
            question,
        }
    }
}

/// A stage's own name in its session's, `<region>.<stage>#<entry>/<session>`.
pub fn stage_name(session: &str) -> &str {
    let stage = session.split_once('#').map_or(session, |(stage, _)| stage);
    stage.rsplit('.').next().unwrap_or(stage)
}

/// A stage of a place.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Stage {
    /// Its name, or its session's, `<region>.<stage>#<entry>/<session>`.
    pub name: String,
    pub state: String,
    /// How many times it started.
    pub starts: u32,
    pub end: Option<StageEnd>,
}

/// A stage's end.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct StageEnd {
    /// The head of the place's branch at the end.
    #[serde(deserialize_with = "or_none")]
    pub head: Option<String>,
    /// What a command stage's run ran to.
    pub ran: Option<Ran>,
    /// Whom the agent asks its question, `<stream>/<role>`.
    #[serde(deserialize_with = "or_none")]
    pub addressee: Option<String>,
}

/// What a command stage's run ran to.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Ran {
    /// The file that holds all that it printed.
    pub output: PathBuf,
}

/// The agent of a place's current stage.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Agent {
    pub program: String,
    /// `yes` once it said that it started.
    pub started: Value,
    /// The line that starts it, where no terminal of flume's opens it, so
    /// that a person runs it.
    pub printed: Option<String>,
    /// What it does, in one word of flume's, such as `waiting`.
    #[serde(deserialize_with = "or_none")]
    pub state: String,
    /// `yes` while something that it started runs.
    #[serde(deserialize_with = "or_none")]
    pub own_work: String,
    /// What it started that runs.
    #[serde(deserialize_with = "or_none")]
    pub own_tasks: Vec<OwnTask>,
}

impl Agent {
    /// Whether it waits for something that it started.
    pub fn waits_for_its_own(&self) -> bool {
        self.state == "waiting" && self.own_work == "yes"
    }
}

/// Something that an agent started and that runs.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct OwnTask {
    #[serde(deserialize_with = "or_none")]
    pub description: Option<String>,
    #[serde(deserialize_with = "moment")]
    pub since: Option<OffsetDateTime>,
}

/// A place's submission to the merge queue.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Submission {
    /// `none`, or what the merge queue holds, under `found`.
    read: Value,
    /// How many times flume submitted the place.
    pub submits: i64,
    /// The last outcome that flume's own store holds of it, or null.
    verdict: Value,
}

/// Where a submission stands in the merge queue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Queued {
    UnderTest,
    /// It failed or it conflicts, in the merge queue's words.
    Failed(String),
    Other,
}

impl Submission {
    /// Whether flume's store shows that the last submission was withdrawn.
    /// flume takes a launch on the place's branch from then on.
    pub fn is_withdrawn(&self) -> bool {
        self.verdict == "withdrawn"
    }

    /// The branch that the submission lands on, or none where the merge
    /// queue holds none.
    pub fn target(&self) -> Option<&str> {
        self.read.pointer("/found/submission/target")?.as_str()
    }

    /// The submission's id in the merge queue and where it stands, or none
    /// where the merge queue holds none.
    pub fn queued(&self) -> Option<(&str, Queued)> {
        let held = self.read.pointer("/found/submission")?;
        let state = &held["state"];
        let words = ["failed", "conflict"]
            .iter()
            .find_map(|word| state[word]["words"].as_str());
        let queued = match (words, state.as_str()) {
            (Some(words), _) => Queued::Failed(words.to_owned()),
            (None, Some("under_test")) => Queued::UnderTest,
            _ => Queued::Other,
        };
        Some((held["id"].as_str()?, queued))
    }
}

/// The move that a place waits on its caller for.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Waiting {
    /// `retry`, `done`, `answer` for a dialog, or `decide`.
    pub act: String,
    /// The stage that a retry names, or none for the submission.
    pub stage: Option<String>,
    /// Why, in one word of flume's.
    pub why: String,
    pub words: Option<String>,
}

impl Waiting {
    /// Whether the place waits for an answer to its question.
    pub fn is_question(&self) -> bool {
        self.why == "answer" || matches!(self.act.as_str(), "answer" | "decide")
    }

    /// Whether a base place waits for the ask for its merge.
    pub fn is_for_a_request(&self) -> bool {
        self.why == "unsubmitted"
    }
}

/// The run of a statechart.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Chart {
    /// Whether each region reached its end.
    pub over: bool,
    #[serde(deserialize_with = "or_none")]
    pub regions: Vec<Region>,
}

/// A region of a statechart, `<region>.<stage>.run` for a stage's own.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Region {
    pub region: String,
    pub state: String,
    /// When it came to its state.
    #[serde(deserialize_with = "moment")]
    pub since: Option<OffsetDateTime>,
}

/// The launches and ends of `drive`'s store past the number `after`.
pub fn launches(run: &dyn Run, drive: &str, after: i64) -> Result<Records, String> {
    #[derive(Deserialize)]
    struct Answer {
        launches: Records,
    }
    let mut command = Command::new(FLUME);
    command
        .args(["launches", "--json", "--drive", drive, "--after"])
        .arg(after.to_string());
    let answer = asked(run, Call::new(LAUNCHES, command, TRY_FOR))?;
    read::<Answer>(LAUNCHES, answer).map(|answer| answer.launches)
}

/// The folder of the host's clone of `repository`, `<owner>/<name>`, or none
/// where flume knows none (a-rule-two-tools-apply-has-one-owner).
pub fn clone(run: &dyn Run, repository: &str) -> Result<Option<PathBuf>, String> {
    #[derive(Deserialize)]
    struct Answer {
        clone: Found,
    }
    #[derive(Deserialize)]
    struct Found {
        folder: Option<PathBuf>,
    }
    let mut command = Command::new(FLUME);
    command.args(["clone", "--json", repository]);
    let answer = asked(run, Call::new(CLONE, command, TRY_FOR))?;
    read::<Answer>(CLONE, answer).map(|answer| answer.clone.folder)
}

/// The place that a launch of `kind` and `name` makes, as flume's commands
/// name it in its repository: the kind with no source and no version.
pub fn place_name(kind: &str, name: &str) -> String {
    let kind = kind.split_once('@').map_or(kind, |(kind, _)| kind);
    let kind = kind.rsplit('/').next().unwrap_or(kind);
    format!("{kind}--{name}")
}

/// The place `place`, `<kind>--<name>`, of the repository in `folder`, read
/// alone, since a read of every place is dear; none where flume holds none.
pub fn status(run: &dyn Run, folder: &Path, place: &str) -> Result<Option<Place>, String> {
    status_within(run, &Halt::default(), TRY_FOR, folder, place)
}

/// The same within `limit` and until its caller's `halt`.
pub fn status_within(
    run: &dyn Run,
    halt: &Halt,
    limit: Duration,
    folder: &Path,
    place: &str,
) -> Result<Option<Place>, String> {
    #[derive(Deserialize)]
    struct Answer {
        status: Status,
    }
    #[derive(Deserialize)]
    struct Status {
        places: Vec<Place>,
    }
    let mut command = Command::new(FLUME);
    command
        .args(["status", place, "--json", "--repository"])
        .arg(folder);
    let answer = match asked_until(run, Call::new(STATUS, command, limit), halt) {
        // flume names what it does not hold in words alone.
        Err(words) if words.starts_with("no place ") => return Ok(None),
        answer => answer?,
    };
    read::<Answer>(STATUS, answer).map(|answer| answer.status.places.into_iter().next())
}

/// The one line of the place `place`, `<kind>--<name>`, of the repository in
/// `folder`, within `limit` and until its caller's `halt`; none where flume
/// holds none.
pub fn line(
    run: &dyn Run,
    halt: &Halt,
    limit: Duration,
    folder: &Path,
    place: &str,
) -> Result<Option<Line>, String> {
    #[derive(Deserialize)]
    struct Answer {
        lines: Lines,
    }
    #[derive(Deserialize)]
    struct Lines {
        lines: Vec<Line>,
    }
    let mut command = Command::new(FLUME);
    command
        .args(["status", place, "--line", "--json", "--repository"])
        .arg(folder);
    let answer = match asked_until(run, Call::new(LINE, command, limit), halt) {
        Err(words) if words.starts_with("no place ") => return Ok(None),
        answer => answer?,
    };
    read::<Answer>(LINE, answer).map(|answer| answer.lines.lines.into_iter().next())
}

/// The newest version of a kind that flume holds for a repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kind {
    /// Its source and its name, `<source>/<name>`.
    pub name: String,
    pub version: u32,
    /// Why flume would not run it there and land its branch, in flume's
    /// words, or none where it would.
    pub refused: Option<String>,
}

/// The kinds that flume holds for the repository in `folder`, each at its
/// newest version, in the order that flume gives them.
pub fn kinds(run: &dyn Run, folder: &Path) -> Result<Vec<Kind>, String> {
    #[derive(Deserialize)]
    struct Answer {
        status: Status,
    }
    #[derive(Deserialize)]
    struct Status {
        repositories: Vec<Bound>,
    }
    #[derive(Deserialize)]
    struct Bound {
        kinds: Vec<Lands>,
    }
    #[derive(Deserialize)]
    struct Lands {
        kind: String,
        #[serde(default)]
        lands: Option<bool>,
        #[serde(default)]
        refused: Option<String>,
    }
    let mut command = Command::new(FLUME);
    command
        .args(["status", "--binding", "--json", "--repository"])
        .arg(folder);
    let answer = asked(run, Call::new(STATUS, command, TRY_FOR))?;
    let answer = read::<Answer>(STATUS, answer)?;
    let mut newest: Vec<Kind> = Vec::new();
    for held in answer
        .status
        .repositories
        .into_iter()
        .flat_map(|one| one.kinds)
    {
        let Some((name, version)) = held.kind.split_once('@') else {
            continue;
        };
        let Ok(version) = version.parse::<u32>() else {
            continue;
        };
        let refused = held.refused.or_else(|| match held.lands {
            Some(true) => None,
            Some(false) => Some("it does not land".to_owned()),
            None => Some("flume did not read whether it lands".to_owned()),
        });
        let kind = Kind {
            name: name.to_owned(),
            version,
            refused,
        };
        match newest.iter_mut().find(|one| one.name == kind.name) {
            Some(one) if one.version < version => *one = kind,
            Some(_) => {}
            None => newest.push(kind),
        }
    }
    Ok(newest)
}

/// A place that `flume list` gives: every place on the host but those that
/// landed or were dropped, whichever folder it was launched from.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Listed {
    /// Its location.
    pub place: String,
    /// The folder of its repository.
    pub repository: PathBuf,
    /// Its name, `<kind>--<name>`.
    pub name: String,
}

/// The places on the host.
pub fn list(run: &dyn Run) -> Result<Vec<Listed>, String> {
    #[derive(Deserialize)]
    struct Answer {
        list: Places,
    }
    #[derive(Deserialize)]
    struct Places {
        places: Vec<Listed>,
    }
    let mut command = Command::new(FLUME);
    command.args(["list", "--json"]);
    let answer = asked(run, Call::new(LIST, command, TRY_FOR))?;
    read::<Answer>(LIST, answer).map(|answer| answer.list.places)
}

/// Declares done the work of the place `place`, whose kind does not land, of
/// the repository in `folder`. flume takes it of a place that is over too.
pub fn done(run: &dyn Run, folder: &Path, place: &str) -> Result<(), String> {
    let mut command = Command::new(FLUME);
    command
        .args(["done", place, "--json", "--repository"])
        .arg(folder);
    asked(run, Call::new("flume done", command, TRY_FOR)).map(|_| ())
}

/// Asks flume to submit the base place `place` of the repository in
/// `folder`, so that the merge queue lands its branch.
pub fn submit(run: &dyn Run, folder: &Path, place: &str) -> Result<(), String> {
    let mut command = Command::new(FLUME);
    command
        .args(["retry", place, "--submission", "--json", "--repository"])
        .arg(folder);
    asked(run, Call::new("flume retry", command, SUBMIT_FOR)).map(|_| ())
}

/// Asks flume for `launch`, and gives the place that it launched. Where the
/// launch names no recipient and flume finds none, it names [`RECIPIENT`].
/// Where flume refuses the launch's priority, it asks without one, and the
/// answer says why. Where flume took the launch and its answer does not read, the words say
/// so, since the place then stands.
pub fn launch(run: &dyn Run, launch: &Launch) -> Result<Made, String> {
    let mut launch = launch.clone();
    let mut no_priority = None;
    loop {
        let words = match launched(run, &launch) {
            Ok(made) => {
                return Ok(Made {
                    no_priority,
                    ..made
                })
            }
            Err(words) => words,
        };
        if launch.recipient.is_none() && finds_no_recipient(&words) {
            launch.recipient = Some(RECIPIENT.to_owned());
            continue;
        }
        no_priority = launch.priority.and_then(|_| refuses_priority(&words));
        if no_priority.is_none() {
            return Err(words);
        }
        launch.priority = None;
    }
}

/// Asks flume once for `launch`.
fn launched(run: &dyn Run, launch: &Launch) -> Result<Made, String> {
    let mut command = Command::new(FLUME);
    command
        .args(["launch", "--json", "--drive", &launch.drive])
        .arg("--repository")
        .arg::<&Path>(&launch.repository)
        .args(["--kind", &launch.kind, "--name", &launch.name]);
    if let Some(base) = &launch.base {
        command.args(["--base", base]);
    }
    // In one argument, so that a brief that begins with a hyphen is no
    // option.
    if !launch.brief.is_empty() {
        command.arg(format!("--brief={}", launch.brief));
    }
    if let Some(recipient) = &launch.recipient {
        command.args(["--recipient", recipient]);
    }
    if let Some(priority) = launch.priority {
        command.args(["--priority", &priority.to_string()]);
    }
    let answer = asked(run, Call::new("flume launch", command, LAUNCH_FOR))?;
    serde_json::from_value(answer["launched"]["place"].clone())
        .map_err(|_| format!("flume launched the place, and its answer does not name it: {answer}"))
}

/// The JSON that the program of `call`, flume or the merge queue, answers it
/// with, or why there is none: it did not run or did not end within the call's limit, or it refused, in its own
/// words.
pub(crate) fn asked(run: &dyn Run, call: Call) -> Result<Value, String> {
    asked_until(run, call, &Halt::default())
}

/// The same, where the caller's `halt` ends the call too.
pub(crate) fn asked_until(run: &dyn Run, call: Call, halt: &Halt) -> Result<Value, String> {
    let (what, limit) = (call.what().to_owned(), call.limit());
    let ended = run
        .output(call, halt)
        .map_err(|error| format!("{what} did not run: {error}"))?;
    match ended.stopped {
        Some(Stopped::AtLimit) => return Err(weir_bounded::stopped(&what, HOST, limit)),
        Some(Stopped::Halted) => return Err(weir_bounded::halted(&what, HOST)),
        None => {}
    }
    let answer = serde_json::from_slice::<Value>(&ended.stdout);
    if ended.status.is_some_and(|status| status.success()) {
        return answer.map_err(|error| format!("{what}'s answer is no JSON: {error}"));
    }
    Err(refusal(&what, &ended, answer.ok()))
}

/// flume's words for its refusal of the call `what`: the reason of its
/// JSON, in each form that [`programs::reason`] reads, else its answer
/// where that has none, else what it printed on standard error, else
/// how it exited.
fn refusal(what: &str, ended: &Ended, answer: Option<Value>) -> String {
    if let Some(answer) = answer {
        return programs::reason(&answer).map_or_else(|| answer.to_string(), str::to_owned);
    }
    let errors = String::from_utf8_lossy(&ended.stderr);
    match (errors.trim(), ended.status) {
        ("", Some(status)) => format!("{what} said nothing, and ended with {status}"),
        ("", None) => format!("{what} said nothing"),
        (words, _) => words.to_owned(),
    }
}

/// The answer of `what` read as `T`, each field that Rollway does not read
/// passed over.
fn read<T: serde::de::DeserializeOwned>(what: &str, answer: Value) -> Result<T, String> {
    serde_json::from_value(answer)
        .map_err(|error| format!("{what}'s answer does not read: {error}"))
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use rollway_rules::records::{End, Launched};
    use serde_json::json;
    use weir_resident::kit::{Answer, Scripted};

    use super::*;

    const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";

    /// A `Run` that gives `answer` to each call.
    fn answering(answer: Answer) -> impl Run {
        struct Any(Answer);
        impl Run for Any {
            fn output(&self, call: Call, halt: &Halt) -> std::io::Result<Ended> {
                let script = Scripted::default();
                let arguments: Vec<String> = call
                    .command()
                    .get_args()
                    .map(|argument| argument.to_string_lossy().into_owned())
                    .collect();
                let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
                script.script(FLUME, &arguments, self.0.clone());
                script.output(call, halt)
            }
        }
        Any(answer)
    }

    fn a_launch() -> Launch {
        Launch {
            drive: "d1".into(),
            repository: "/clones/rollway".into(),
            kind: "change".into(),
            name: "the-unit".into(),
            base: Some("bolt/the-bolt".into()),
            brief: "--The words.".into(),
            recipient: Some("boomdrive/planner".into()),
            priority: Some(-3),
        }
    }

    /// The arguments of each call, as flume's command line takes them: a
    /// launch with every field, and one with no base, no recipient and no
    /// priority.
    #[test]
    fn the_arguments_of_each_call() {
        let script = Scripted::default();
        // Nothing is scripted, so each call fails once it is kept.
        launches(&script, "d1", 31).unwrap_err();
        clone(&script, "boomdrivedev/rollway").unwrap_err();
        launch(&script, &a_launch()).unwrap_err();
        let plain = Launch {
            base: None,
            recipient: None,
            priority: None,
            ..a_launch()
        };
        launch(&script, &plain).unwrap_err();
        let calls = script.calls();
        assert!(calls.iter().all(|call| call.program == "flume"));
        assert!(calls.iter().all(|call| call.input.is_none()));
        let arguments: Vec<Vec<&str>> = calls
            .iter()
            .map(|call| call.arguments.iter().map(String::as_str).collect())
            .collect();
        let start = [
            "launch",
            "--json",
            "--drive",
            "d1",
            "--repository",
            "/clones/rollway",
            "--kind",
            "change",
            "--name",
            "the-unit",
        ];
        let whole = [
            "--base",
            "bolt/the-bolt",
            "--brief=--The words.",
            "--recipient",
            "boomdrive/planner",
            "--priority",
            "-3",
        ];
        assert_eq!(
            arguments,
            [
                vec!["launches", "--json", "--drive", "d1", "--after", "31"],
                vec!["clone", "--json", "boomdrivedev/rollway"],
                [&start[..], &whole].concat(),
                [&start[..], &["--brief=--The words."]].concat(),
            ]
        );
    }

    /// flume's answer of a launch and an end, each with its number and its
    /// place, and the number of the last event read.
    #[test]
    fn launches_and_ends_read() {
        let commit = "a".repeat(40);
        let answer = json!({"launches": {
            "drive": "d1",
            "after": 19,
            "launches": [
                {"number": 20, "place": PLACE, "launch": {
                    "name": "the-unit",
                    "kind": "flume/change@5",
                    "repository": "boomdrivedev/rollway",
                    "branch": "change/the-unit",
                    "base": "bolt/the-bolt",
                    "launched_at": "2026-12-12T10:00:00Z",
                    "stream": null,
                    "priority": 5,
                }},
                {"number": 31, "place": PLACE, "end": {
                    "outcome": "landed",
                    "commit": commit,
                    "ended_at": "2026-12-12T11:00:00Z",
                }},
            ],
            "last": 33,
        }});
        let run = answering(Answer::code(0).stdout(answer.to_string()));
        assert_eq!(
            launches(&run, "d1", 19),
            Ok(Records {
                last: 33,
                records: vec![
                    Record {
                        number: 20,
                        place: PLACE.into(),
                        fact: Fact::Launch(Launched {
                            name: "the-unit".into(),
                            kind: "flume/change@5".into(),
                            repository: Some("boomdrivedev/rollway".into()),
                            base: "bolt/the-bolt".into(),
                            launched_at: "2026-12-12T10:00:00Z".into(),
                            priority: Some(5),
                        }),
                    },
                    Record {
                        number: 31,
                        place: PLACE.into(),
                        fact: Fact::End(End {
                            outcome: "landed".into(),
                            commit: Some(commit),
                            ended_at: "2026-12-12T11:00:00Z".into(),
                        }),
                    },
                ],
            })
        );
        let run = answering(Answer::code(0).stdout(r#"{"launches": {"last": 3}}"#));
        let why = launches(&run, "d1", 0).unwrap_err();
        assert!(
            why.contains("flume launches's answer does not read"),
            "{why}"
        );
    }

    #[test]
    fn a_clone_with_a_folder_and_with_none() {
        let answer = |folder: Value| {
            let answer = json!({"clone": {
                "repository": "boomdrivedev/rollway",
                "folder": folder,
                "fetched": null,
                "copies": null,
            }});
            answering(Answer::code(0).stdout(answer.to_string()))
        };
        assert_eq!(
            clone(&answer(json!("/clones/rollway")), "boomdrivedev/rollway"),
            Ok(Some(PathBuf::from("/clones/rollway")))
        );
        assert_eq!(
            clone(&answer(Value::Null), "boomdrivedev/rollway"),
            Ok(None)
        );
    }

    /// A launch taken gives its place's id; one whose answer names no place
    /// says that flume launched it.
    #[test]
    fn a_launch_taken() {
        let answer = json!({"launched": {"place": {"place": PLACE, "store_id": "flume_d1"}}});
        let run = answering(Answer::code(0).stdout(answer.to_string()));
        let made = Made {
            place: PLACE.to_owned(),
            store_id: Some("flume_d1".to_owned()),
            no_priority: None,
        };
        assert_eq!(launch(&run, &a_launch()), Ok(made));
        let run = answering(Answer::code(0).stdout("{}"));
        let why = launch(&run, &a_launch()).unwrap_err();
        assert!(why.starts_with("flume launched the place"), "{why}");
    }

    /// The words of a refusal of the priority, by a flume that does not take
    /// the number and by one that takes none; a refusal that names a place
    /// whose name holds the word is none.
    #[test]
    fn a_refusal_of_the_priority() {
        let refused = [
            "invalid value '-3' for '--priority <PRIORITY>': it is too low",
            "unexpected argument '--priority' found",
        ];
        for line in refused {
            let words = format!("error: {line}\n\nFor more information, try '--help'.");
            assert_eq!(refuses_priority(&words).as_deref(), Some(line));
        }
        let place = "the place change--priority-in-the-line is live";
        assert_eq!(refuses_priority(place), None);
    }

    /// A refusal is flume's reason alone, in the one form and in today's; in
    /// JSON with no reason, the whole of it; with no JSON, its standard error; with
    /// neither, how it ended; and a program that does not run says so.
    #[test]
    fn flumes_refusal_in_its_words() {
        let reason = "the base bolt/the-bolt does not stand";
        let refused = json!({"refused": {"refusal": {"reason": reason}}}).to_string();
        let said = |answer: Answer| launch(&answering(answer), &a_launch()).unwrap_err();
        assert_eq!(said(Answer::code(1).stdout(refused)), reason);
        let error = json!({"error": {
            "kind": "not_found",
            "message": reason,
            "next": ["flume status --json"],
        }});
        assert_eq!(said(Answer::code(1).stdout(error.to_string())), reason);
        let formless = json!({"error": {"kind": "failed"}}).to_string();
        assert_eq!(said(Answer::code(1).stdout(formless.clone())), formless);
        assert_eq!(
            said(Answer::code(2).stderr("error: unexpected argument\n")),
            "error: unexpected argument"
        );
        let silent = said(Answer::code(3));
        assert!(silent.contains("exit status: 3"), "{silent}");
        let absent = launch(&Scripted::default(), &a_launch()).unwrap_err();
        assert!(absent.starts_with("flume launch did not run: "), "{absent}");
    }

    /// What an agent does, as flume's status gives it: each field; none of
    /// them; each moment in RFC 3339; and each field of another form, which
    /// reads as one that is not there.
    #[test]
    fn a_status_with_what_an_agent_does() {
        let at = |given: Value| -> Place {
            let answer = json!({"status": {"places": [given]}});
            let run = answering(Answer::code(0).stdout(answer.to_string()));
            let place = status(&run, "/clones/rollway".as_ref(), "change--the-unit");
            place.unwrap().unwrap()
        };
        let given = |since: Value| {
            json!({
                "head": "b".repeat(40),
                "base": "bolt/the-bolt",
                "current": "main.apply#1/1",
                "stages": [
                    {"name": "main.propose#1/1", "state": "delivered", "starts": 1,
                     "end": {"head": "a".repeat(40), "ran": null}},
                    {"name": "main.apply#1/1", "state": "begun", "starts": 1, "end": null},
                ],
                "tasks": [
                    {"text": "1.1", "ticked": true, "group": 0},
                    {"text": "1.2", "ticked": false, "group": 0},
                ],
                "agent": {
                    "program": "claude", "started": "yes", "state": "waiting", "own_work": "yes",
                    "own_tasks": [
                        {"id": "1", "description": "run the suite", "since": since},
                        {"id": "2", "description": null, "since": since},
                    ],
                },
                "statechart": {"over": false, "regions": [
                    {"region": "main", "state": "apply", "since": 5, "final": false},
                    {"region": "main.apply.run", "state": "working", "since": since},
                ]},
            })
        };
        let since = OffsetDateTime::from_unix_timestamp(1_798_321_310).unwrap();
        for form in [json!(1_798_321_310), json!(since.format(&Rfc3339).unwrap())] {
            let place = at(given(form));
            assert_eq!(place.head, Some("b".repeat(40)));
            assert_eq!(place.base.as_deref(), Some("bolt/the-bolt"));
            let end = place.stages[0].end.as_ref().unwrap();
            assert_eq!(end.head, Some("a".repeat(40)));
            let ticked: Vec<bool> = place.tasks.iter().map(|task| task.ticked).collect();
            assert_eq!(ticked, [true, false]);
            assert_eq!(place.began(), Some(since));
            let agent = place.agent.unwrap();
            assert!(agent.waits_for_its_own());
            let own = |description: Option<&str>| OwnTask {
                description: description.map(str::to_owned),
                since: Some(since),
            };
            assert_eq!(agent.own_tasks, [own(Some("run the suite")), own(None)]);
        }

        assert_eq!(at(json!({})), Place::default());
        let place = at(json!({
            "head": 7, "base": {}, "tasks": "none", "current": "main.apply#1/1",
            "stages": [{"name": "main.apply#1/1", "state": "begun", "starts": 1, "end": {"head": 7}}],
            "agent": {"program": "claude", "state": {}, "own_work": null, "own_tasks": 2},
            "statechart": {"over": false, "regions": [
                {"region": "main.apply.run", "state": "working", "since": "a while"},
            ]},
        }));
        assert_eq!((place.head.as_ref(), place.base.as_ref()), (None, None));
        assert_eq!((place.tasks.len(), place.began()), (0, None));
        assert_eq!(place.stages[0].end, Some(StageEnd::default()));
        let agent = place.agent.unwrap();
        assert_eq!(agent.program, "claude");
        assert!(!agent.waits_for_its_own() && agent.own_tasks.is_empty());
    }

    /// A place's one line, as flume gives it: its tasks, whether it goes on by
    /// itself, and what it shares with a later one; and none of a place that
    /// flume does not hold.
    #[test]
    fn the_line_of_a_place() {
        let at = |stage: Value, tasks: Value, state: &str| -> Line {
            let answer = json!({"lines": {"lines": [{
                "name": "change--the-unit", "kind": "change@13", "stage": stage, "run": 1,
                "tasks": tasks, "state": state, "full": "whole", "short": "short",
            }]}});
            let run = answering(Answer::code(0).stdout(answer.to_string()));
            let halt = Halt::default();
            let line = line(
                &run,
                &halt,
                TRY_FOR,
                "/clones/rollway".as_ref(),
                "change--the-unit",
            );
            line.unwrap().unwrap()
        };
        let works = at(json!("main.apply"), json!("1/3"), "working");
        let ticked: Vec<bool> = works
            .tasks()
            .unwrap()
            .iter()
            .map(|task| task.ticked)
            .collect();
        assert_eq!(ticked, [true, false, false]);
        assert!(works.goes_on() && !works.waits());
        assert!(works.is_at_the_same(&at(json!("main.apply"), json!("2/3"), "working")));
        assert!(!works.is_at_the_same(&at(json!("main.verify"), json!("1/3"), "working")));
        let asks = at(json!("main.apply"), Value::Null, "waiting on an answer");
        assert!(asks.waits() && !asks.goes_on() && !asks.is_at_the_same(&works));
        assert_eq!(asks.tasks(), None);
        assert!(!at(Value::Null, Value::Null, "eclipsed").goes_on());

        let none = json!({"refused": {"refusal": {"reason": "no place change--x stands"}}});
        let run = answering(Answer::code(1).stdout(none.to_string()));
        let folder = "/clones/rollway".as_ref();
        assert_eq!(
            line(&run, &Halt::default(), TRY_FOR, folder, "change--x"),
            Ok(None)
        );
    }

    /// The hold that covers a place's next move: who put it, until when, why,
    /// and the question that it holds back.
    #[test]
    fn the_hold_of_a_place() {
        let hold = |given: Value| -> Option<Hold> {
            let place: Place = serde_json::from_value(given).unwrap();
            place.hold()
        };
        let question = json!({
            "act": "retry", "stage": "main.apply#1/1", "why": "answer", "words": "Which color?",
        });
        let is = |line: &str, reason: Option<&str>, asked: Option<&str>| {
            Some((
                line.to_owned(),
                reason.map(str::to_owned),
                asked.map(str::to_owned),
            ))
        };
        for (at, (given, expected)) in [
            (
                json!({
                    "holds": [{"on": "waiting", "since": 1, "by": "example/planner", "words": "It waits for the \u{1b}[31mnew page.\nThen it goes on."}],
                    "waiting_on": question,
                }),
                is(
                    "on hold, by planner, until its question is answered",
                    Some("It waits for the [31mnew page.\nThen it goes on."),
                    Some("Which color?"),
                ),
            ),
            (
                json!({
                    "holds": [{"on": "waiting", "by": "planner"}],
                    "waiting_on": {"act": "retry", "stage": "apply", "why": "stopped", "words": "It stopped."},
                }),
                is("on hold, by planner, until it is started again", None, None),
            ),
            (
                json!({
                    "holds": [
                        {"on": "submission", "by": "example/ops"},
                        {"on": "stage", "stage": "apply", "by": "example/planner", "words": "Not before the page."},
                    ],
                    "waiting_on": {"act": "retry", "stage": "apply", "why": "on_hold", "words": "it is on hold"},
                }),
                is(
                    "on hold, by planner, until it is started",
                    Some("Not before the page."),
                    None,
                ),
            ),
            // No hold covers the question that the place asks now.
            (
                json!({
                    "holds": [{"on": "submission", "by": "example/planner"}],
                    "waiting_on": question,
                }),
                None,
            ),
            (
                json!({
                    "holds": [{"on": "submission", "since": 1}],
                    "waiting_on": {"act": "retry", "why": "on_hold"},
                }),
                is("on hold, until it is sent to the merge queue", None, None),
            ),
            (
                json!({
                    "waiting_on": {"act": "retry", "stage": "apply", "why": "on_hold", "words": "Not yet."},
                }),
                is("on hold, until it is started", Some("Not yet."), None),
            ),
            (json!({"holds": [{"on": "waiting", "by": "a/b"}]}), None),
        ]
        .into_iter()
        .enumerate()
        {
            let found = hold(given).map(|hold| (hold.line(), hold.reason, hold.question));
            assert_eq!(found, expected, "case {at}");
        }
        let held = Line {
            state: "held".into(),
            ..Line::default()
        };
        assert!(held.waits() && !held.goes_on());
    }

    /// Whom an agent asks: the role alone, and nobody where it names none or
    /// where the place waits for another move.
    #[test]
    fn the_role_that_a_question_is_for() {
        for (why, addressee, expected) in [
            ("answer", json!("example/design"), Some("design")),
            ("answer", json!(null), None),
            ("stopped", json!("example/design"), None),
        ] {
            let place: Place = serde_json::from_value(json!({
                "stages": [{"name": "main.apply#1/1", "state": "stopped", "end": {"addressee": addressee}}],
                "waiting_on": {"act": "retry", "stage": "apply", "why": why, "words": "Which color?"},
            }))
            .unwrap();
            assert_eq!(place.addressee().as_deref(), expected, "{why}");
        }
    }

    /// The words of each read of flume that was stopped at its limit, alone
    /// and inside other words, and no words of flume's own, nor those of
    /// another program that was stopped.
    #[test]
    fn words_of_a_slow_flume() {
        for (read, limit) in READS
            .iter()
            .flat_map(|read| [(read, TRY_FOR), (read, STATUS_FOR)])
        {
            let words = weir_bounded::stopped(read, "the host", limit);
            assert!(is_slow(&words), "{words}");
            let within = format!("flume launched it, and its start is not recorded: {words}");
            assert!(is_slow(&within), "{within}");
            assert_eq!(
                plainly(&within),
                "flume launched it, and its start is not recorded: Flume is slow to answer"
            );
        }
        for words in [
            "the store is held".to_owned(),
            "flume status did not answer: the store was still going after 30s".to_owned(),
            weir_bounded::stopped("git log", "the host", TRY_FOR),
        ] {
            assert!(!is_slow(&words), "{words}");
        }
    }

    /// Each read has the family's limit, the launch an hour and the ask for a
    /// merge five minutes; and a read and a launch that are stopped at their
    /// limits each name the call and its limit.
    #[test]
    fn the_limit_of_each_call() {
        #[derive(Default)]
        struct Stopping(Mutex<Vec<Duration>>);
        impl Run for Stopping {
            fn output(&self, call: Call, _: &Halt) -> std::io::Result<Ended> {
                self.0.lock().unwrap().push(call.limit());
                Ok(Ended {
                    status: None,
                    stopped: Some(Stopped::AtLimit),
                    stdout: Vec::new(),
                    stderr: Vec::new(),
                    stdout_cut: false,
                    stderr_cut: false,
                })
            }
        }
        let run = Stopping::default();
        let why = launches(&run, "d1", 0).unwrap_err();
        assert!(
            why.contains("flume launches") && why.contains("30s"),
            "{why}"
        );
        clone(&run, "boomdrivedev/rollway").unwrap_err();
        status(&run, Path::new("/clones/rollway"), "bolt--the-bolt").unwrap_err();
        let why = launch(&run, &a_launch()).unwrap_err();
        assert!(
            why.contains("flume launch ") && why.contains("3600s"),
            "{why}"
        );
        submit(&run, Path::new("/clones/rollway"), "bolt--the-bolt").unwrap_err();
        list(&run).unwrap_err();
        done(&run, Path::new("/clones/rollway"), "plan--ask-1").unwrap_err();
        let (hour, minutes) = (Duration::from_secs(3600), Duration::from_secs(300));
        assert_eq!(
            *run.0.lock().unwrap(),
            [TRY_FOR, TRY_FOR, TRY_FOR, hour, minutes, TRY_FOR, TRY_FOR]
        );
    }
}

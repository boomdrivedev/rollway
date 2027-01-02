//! What Rollway asks flume, and the reading of flume's answers: the launches
//! and ends of a drive's store past a number, the folder of a repository's
//! clone, the kinds that can run there, the launch of a place and the end of
//! one, the hand-over of an amendment, the retry of a stage by the key of the
//! question that its loss asked, and a place's status:
//! its stages, the head of its branch, its tasks, what its agent does, and
//! the hold or the role that its next move waits for.
//! Each is the program `flume` of the
//! `PATH` with `--json`, run through weir-resident's seam [`Run`]
//! (each-process-a-tool-starts-goes-through-weir-residents-child-call), and
//! flume's store is read through flume alone
//! (a-reader-keeps-its-own-position).
//!
//! Each call ends at its limit, so that a flume that hangs holds no pass for
//! good (a-call-that-can-wait-never-holds-a-queue): a read, a done or an amendment at the
//! family's limit for a try, a launch at [`LAUNCH_FOR`], the ask for a bolt's merge,
//! or its cancel, at [`SUBMIT_FOR`], the drop of a place at [`DROP_FOR`], the retry of a stage at
//! [`RETRY_FOR`], and a follow's read of a place, which holds
//! nothing else back, at [`STATUS_FOR`]. A place is asked for by its one line
//! ([`line`]) first, which costs flume a tenth of its whole status. [`is_slow`] knows the words of a read that got no
//! answer within its limit. A launch that is stopped can leave a place that no
//! answer names. A unit's start is in the plan before its launch is asked for
//! (a-unit-starts-in-the-plan-before-its-launch-is-asked-for), and flume's
//! store gives the launch by the id that the start names
//! (a-launch-belongs-to-the-unit-whose-start-names-its-id), so the pass finds
//! that place there, or asks for the same launch again.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use rollway_rules::cut_off::{is_the_runs, CutOff, Wait};
use rollway_rules::long_waits::InLine;
use rollway_rules::records::{Fact, Record};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use sha1::{Digest as _, Sha1};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_bounded::{Halt, Stopped, TRY_FOR};
use weir_resident::children::{Call, Ended, Run};

use crate::events::v1::UnitAmendment;
use crate::programs;

/// The program.
pub const FLUME: &str = "flume";

/// The most that a launch may take. A launch readies its place before it
/// answers, and flume ends that setup at 55 minutes, so an hour ends only a
/// launch of a flume that hangs.
pub const LAUNCH_FOR: Duration = Duration::from_secs(60 * 60);

/// The most that the ask for a bolt's merge, or its cancel, may take. It runs no setup, and
/// flume waits up to 60 seconds for each line of the merge queue's answer.
pub const SUBMIT_FOR: Duration = Duration::from_secs(5 * 60);

/// The most that the drop of a place may take: flume can wait there for the
/// merge queue to end the place's submission.
pub const DROP_FOR: Duration = Duration::from_secs(5 * 60);

/// The most that the retry of a stage may take. flume opens a terminal and
/// starts an agent for it, which takes as long as a submit at most.
pub const RETRY_FOR: Duration = Duration::from_secs(5 * 60);

/// The most that a read of one place may take where nothing waits for it: on
/// a busy host flume's whole status of a place takes more than the family's
/// limit for a try.
pub const STATUS_FOR: Duration = Duration::from_secs(5 * 60);

/// The variable that names the folder of flume's socket.
const USER_SCRATCH: &str = "FLUME_USER_SCRATCH";

/// The socket of flume's own resident, for a process whose variables `var` gives:
/// `host-<key>.sock` in the user's own folder, `$FLUME_USER_SCRATCH`, else `flume-<uid>`
/// in `/tmp` resolved. The key is of flume's state folder, `$XDG_STATE_HOME/flume`, else
/// `~/.local/state/flume`, resolved.
pub fn host_socket(var: impl Fn(&str) -> Option<PathBuf>) -> Result<PathBuf, String> {
    let given = |name: &str| var(name).filter(|value| !value.as_os_str().is_empty());
    let state = match given("XDG_STATE_HOME") {
        Some(folder) => folder,
        None => given("HOME").ok_or("HOME is not set")?.join(".local/state"),
    };
    let state = state.join("flume");
    let state = state
        .canonicalize()
        .map_err(|error| format!("flume's state folder {}: {error}", state.display()))?;
    let folder = match given(USER_SCRATCH) {
        Some(folder) => folder,
        None => {
            let tmp = Path::new("/tmp").canonicalize();
            let tmp = tmp.map_err(|error| format!("/tmp: {error}"))?;
            tmp.join(format!("flume-{}", rustix::process::geteuid().as_raw()))
        }
    };
    Ok(folder.join(format!("host-{}.sock", key(&state))))
}

/// flume's key of `folder`: the first 10 hexadecimal digits of the SHA-1 of its path.
pub(crate) fn key(folder: &Path) -> String {
    let hash = Sha1::digest(folder.as_os_str().as_bytes());
    hash[..5].iter().map(|byte| format!("{byte:02x}")).collect()
}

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
        let is_launch = value["launch"].is_object();
        let of = if is_launch { "launch" } else { "end" };
        let launch_id = value[of]["launch_id"].as_str().map(str::to_owned);
        let read = serde_json::from_value(value);
        Some(read.unwrap_or_else(|error| Record {
            number,
            place,
            fact: Fact::Unread {
                launch_id,
                is_launch,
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
    /// The line that the work lands under, after the type that flume gives
    /// it, or none for flume's own.
    pub title: Option<String>,
    /// The branch to start from, or none for the repository's default
    /// branch.
    pub base: Option<String>,
    /// The rules that the work must keep, each as `<name>@<version>`: flume
    /// gives their text to the stages that ask for it, and reads none from
    /// the brief.
    pub rules: Vec<String>,
    pub brief: String,
    /// The recipient of the place's ends, or none for the one that flume
    /// finds.
    pub recipient: Option<String>,
    /// The head of the branch that flume kept of an earlier try, for the
    /// place to take that branch up, or none to cut a new one.
    pub take_up: Option<String>,
    /// The id that Rollway gives the launch, by which a request to merge its
    /// place names it, or none. flume starts a launch once for its id.
    pub id: Option<String>,
    /// How early flume gives the place an agent, the higher number first,
    /// or none for flume's own.
    pub priority: Option<i64>,
}

/// Why flume started nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unlaunched {
    pub words: String,
    /// Whether flume itself refused it, in its own words, or knows no such
    /// option as one of the launch's. flume reads its options before it does
    /// anything, so it then made nothing. Else nobody knows what flume did: it
    /// did not run, did not end in time or broke, or its host did not answer
    /// ([`gave_no_answer`]).
    pub is_refusal: bool,
}

impl From<String> for Unlaunched {
    fn from(words: String) -> Unlaunched {
        Unlaunched {
            words,
            is_refusal: false,
        }
    }
}

/// The recipient that Rollway names where flume finds nobody to answer a
/// launch: Rollway itself waits for the place's end and says it.
pub const RECIPIENT: &str = "rollway";

/// Whether flume refused a launch in `words` because it finds nobody to
/// answer it. It then made nothing.
pub fn finds_no_recipient(words: &str) -> bool {
    words.contains("finds no one to answer it") || words.contains("names no recipient")
}

/// Whether flume says in `words` that it knows no such option as one that it
/// was given.
fn knows_no_option(words: &str) -> bool {
    let mut lines = words.lines();
    lines.any(|line| line.starts_with("error: unexpected argument '"))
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

/// How flume's words begin where its host was not reached, so that it was
/// given nothing: its state folder or its socket is not there, or its hello
/// did not come.
const NOT_UP: [&str; 10] = [
    "flume's state folder ",
    "flume host answers on no socket at ",
    "flume host did not take the connection within ",
    "flume host did not take the hello within ",
    "flume host did not give its hello within ",
    "flume host closed the connection before its hello",
    "flume host's hello names no version",
    "reading its hello from flume host: ",
    "writing to flume host: ",
    "asking flume host: ",
];

/// How flume's words begin where its host was reached and gave no command's
/// answer: it broke off, it ran none or its run of it broke, or it is of a
/// version that runs none.
const NOT_RUN: [&str; 3] = [
    "flume host was given the command and gave no answer",
    "flume host refused the ask: ",
    "the flume host on ",
];

/// Whether flume says in `words`, whole and as it gave them, that its host is
/// not up, so that it can answer the same call later.
pub fn is_not_up(words: &str) -> bool {
    NOT_UP.iter().any(|begins| words.starts_with(begins))
}

/// Whether flume says in `words`, whole and as it gave them, that its host was
/// not reached, did not run the command or gave no answer to it. flume says so
/// in the form of a refusal, and it is none: nobody knows whether the command
/// was done, or it was not, and it is asked again by the same id
/// (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).
pub fn gave_no_answer(words: &str) -> bool {
    is_not_up(words) || NOT_RUN.iter().any(|begins| words.starts_with(begins))
}

/// The reads of flume, each of which has a limit, as their calls name them.
const READS: [&str; 7] = [LAUNCHES, CLONE, STATUS, LINE, LIST, STORE, AMEND];
const AMEND: &str = "flume amend";
const LAUNCHES: &str = "flume launches";
const CLONE: &str = "flume clone";
const STATUS: &str = "flume status";
const LINE: &str = "flume status --line";
const LIST: &str = "flume list";
const STORE: &str = "flume store";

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

/// The most characters of flume's words that the plan keeps of an end.
const RECORDED: usize = 4_000;

/// flume's `words` for the end of a launch as Rollway's store takes them: with
/// a stand-in for each path of the computer and each secret, as weir finds
/// them (a-rule-two-tools-apply-has-one-owner), and cut to [`RECORDED`]
/// characters, the last of which is then `…`. The cut comes last, since no
/// beginning of cleaned words holds a path or a secret.
pub fn recorded(words: &str) -> String {
    let cleaned = weir_words::clean(words, &weir_words::Known::default()).words;
    if cleaned.chars().count() <= RECORDED {
        return cleaned;
    }
    let kept = cleaned.chars().take(RECORDED - 1);
    kept.chain(['…']).collect()
}

/// The kinds of Rollway's own plugin that it launches.
const KINDS: [&str; 2] = ["rollway/plan@9", "rollway/bolt@1"];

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
    /// The id that its launch was given, or none where it was given none.
    pub launch_id: Option<String>,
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
    /// The newest take of a base place's base into its branch.
    #[serde(deserialize_with = "or_none")]
    pub take: Option<Take>,
    /// The move that the place waits on its caller for.
    pub waiting_on: Option<Waiting>,
    /// What somebody holds of the place, whichever move it is on.
    #[serde(deserialize_with = "or_none")]
    pub holds: Vec<Held>,
    /// The run of a kind with a statechart.
    pub statechart: Option<Chart>,
    /// Each amendment that the place holds, whole, in the order kept, also once
    /// the place is over. A flume that takes none gives none of them, and that
    /// is not the same as an empty list.
    #[serde(deserialize_with = "or_none")]
    amendments: Option<Vec<Value>>,
    /// The fixes that flume launched for a base place, each live or ended.
    pub fixes: Vec<Fix>,
    /// The checks that sluice says failed the submission. flume gives none of
    /// them, so a read adds them.
    #[serde(skip)]
    pub failed: Option<FailedChecks>,
    /// Its entry in the host's line for room, where it stands in it. flume gives that
    /// line beside the places, so a read adds it.
    #[serde(skip)]
    pub for_room: Option<ForRoom>,
}

/// What a place that waits for room says of it, by its entry in the host's line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForRoom {
    /// Why there is no room, in flume's word, or none where flume gives none.
    pub room: Option<String>,
    /// Since when it waits.
    pub since: Option<OffsetDateTime>,
    /// Its place among all that wait for room on the host.
    pub line: InLine,
    /// When there is room again, where flume knows it.
    pub until: Option<OffsetDateTime>,
}

impl ForRoom {
    /// The entry of the place whose folder is `place` in `host`, what flume's status
    /// says of its host, or none where no line there holds it.
    fn of(host: &Value, place: &Path) -> Option<ForRoom> {
        let queue = host["queue"].as_array()?;
        let is_of_it = |entry: &Value| entry["place"].as_str().map(Path::new) == Some(place);
        let at = queue.iter().position(is_of_it)?;
        let wants = &queue[at]["wants"];
        Some(ForRoom {
            room: wants["room"].as_str().and_then(clean),
            since: moment_of(&queue[at]["since"]),
            line: InLine {
                place: at + 1,
                of: queue.len(),
            },
            until: moment_of(&wants["until"]),
        })
    }
}

/// `role`, `<stream>/<role>`, with no stream; none of an empty one.
pub fn role(role: &str) -> Option<String> {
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

/// The states of a place that waits for no person, and whose whole status can
/// hold more than its line: flume, its agent or the merge queue moves next,
/// or it is over.
const MOVES: [&str; 13] = [
    "being made",
    "starting",
    "in conversation",
    "agent unread",
    "answer being taken",
    "waiting on its session",
    "submitted",
    "delivered",
    "not_reached",
    "not reached",
    "landed",
    "dropped",
    "done",
];

impl Line {
    /// Whether the place goes on by itself, so that its whole status holds no
    /// words for a person. A state that Rollway does not know counts as one
    /// that can wait for a person.
    pub fn goes_on(&self) -> bool {
        matches!(self.state.as_str(), "working" | "waiting for room")
    }

    /// Whether flume has queued its agent for room, by its state.
    pub fn is_for_room(&self) -> bool {
        self.state == "waiting for room"
    }

    /// Whether the place waits for a person, its caller or the end of a
    /// hold, by its state alone: also where its agent asks in a dialog, was
    /// stopped or lost, or stalled. A state that Rollway does not know
    /// counts as one that waits.
    pub fn waits(&self) -> bool {
        let is_open = self.state.ends_with("open");
        !self.goes_on() && !is_open && !MOVES.contains(&self.state.as_str())
    }

    /// Whether its agent asks a question, by its state alone.
    pub fn is_question(&self) -> bool {
        let state = self.state.as_str();
        matches!(
            state,
            "waiting on an answer" | "waiting on a decision" | "asking"
        )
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

/// A hold as flume records it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Held {
    /// `stage`, `submission`, or `waiting` for the move that the place waits
    /// on its caller for.
    pub on: String,
    /// The stage that it is on, `<region>.<stage>`.
    #[serde(deserialize_with = "or_none")]
    pub stage: Option<String>,
    /// Who placed it, `<stream>/<role>`; flume does not know it of each.
    #[serde(deserialize_with = "or_none")]
    pub by: Option<String>,
    #[serde(deserialize_with = "moment")]
    pub since: Option<OffsetDateTime>,
    #[serde(deserialize_with = "or_none")]
    pub words: Option<String>,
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
    Ok(moment_of(&Value::deserialize(given)?))
}

/// The same of `given`.
fn moment_of(given: &Value) -> Option<OffsetDateTime> {
    match given.as_str() {
        Some(text) => OffsetDateTime::parse(text, &Rfc3339).ok(),
        None => given
            .as_i64()
            .and_then(|seconds| OffsetDateTime::from_unix_timestamp(seconds).ok()),
    }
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

    /// Each amendment that the place holds, whole, in the order kept, or why
    /// that is not known.
    pub fn amendments(&self) -> Result<Vec<UnitAmendment>, String> {
        let held = self.amendments.as_deref();
        held.map_or_else(
            || Err(TAKES_NONE.to_owned()),
            |held| each_amendment(STATUS, held),
        )
    }

    /// The hold on the move that the place waits for now, or none. A hold on
    /// a later stage, or on the submission while a stage asks, holds back
    /// nothing yet. Where flume gives the wait as on hold and no hold of it,
    /// the hold has the wait's own words and moment.
    pub fn hold(&self) -> Option<Held> {
        let waiting = self.waiting_on.as_ref()?;
        if let Some(held) = self.holds.iter().find(|held| held.on == "waiting") {
            return Some(held.cleaned());
        }
        if !waiting.is_on_hold() {
            return None;
        }
        let is_of_it = |held: &&Held| match waiting.stage.as_deref() {
            Some(stage) => {
                let of = held.stage.as_deref().map(stage_name);
                held.on == "stage" && of == Some(stage_name(stage))
            }
            None => held.on == "submission",
        };
        let held = self.holds.iter().find(is_of_it).cloned();
        let held = held.unwrap_or_default();
        let held = Held {
            words: held.words.or_else(|| waiting.words.clone()),
            since: held.since.or(waiting.since),
            ..held
        };
        Some(held.cleaned())
    }

    /// The stage whose retry the place waits for and that Rollway's run asks
    /// for itself, since a stop cut it off and nobody holds it; or none. It is
    /// none too where flume does not say since when the place waits, as no
    /// question can then be told from an earlier one of the same stage.
    pub fn cut_off(&self) -> Option<CutOffStage> {
        let waiting = self.waiting_on.as_ref()?;
        let wait = Wait {
            act: &waiting.act,
            stage: waiting.stage.as_deref(),
            cut_off_by: waiting.cut_off_by,
            is_held: self.hold().is_some(),
        };
        if !is_the_runs(&wait) {
            return None;
        }
        Some(CutOffStage {
            stage: waiting.stage.clone()?,
            since: waiting.since?,
            by: waiting.cut_off_by?,
        })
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

/// A stage that a stop of the computer cut off, by the question that the place
/// then asks: its session, the moment since which it waits, and what cut it
/// off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CutOffStage {
    pub stage: String,
    pub since: OffsetDateTime,
    pub by: CutOff,
}

impl Held {
    /// This hold, its words with no character that a terminal obeys.
    fn cleaned(&self) -> Held {
        Held {
            words: self.words.as_deref().and_then(clean),
            ..self.clone()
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

/// A take of a base place's base into its branch.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Take {
    /// `open`, `held` while the forge refuses its landing, `landed`, or how
    /// else it ended.
    state: String,
    /// The commit at which it landed.
    commit: Option<String>,
}

impl Take {
    pub fn is_under_way(&self) -> bool {
        matches!(self.state.as_str(), "open" | "held")
    }

    /// Whether it ended with no word on the merge itself, as where the merge
    /// queue withdrew it for a newer one, which flume then reads next.
    pub fn is_left(&self) -> bool {
        matches!(self.state.as_str(), "withdrawn" | "refused")
    }

    pub fn landed(&self) -> Option<&str> {
        self.commit.as_deref().filter(|_| self.state == "landed")
    }
}

/// A place's submission to the merge queue.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Submission {
    /// `none`, or what the merge queue holds, under `found`.
    read: Value,
    /// How many times flume submitted the place, or 0 where it gives no number.
    #[serde(deserialize_with = "or_none")]
    pub submits: i64,
    /// The last outcome that flume's own store holds of it, or null.
    verdict: Value,
}

/// Where a submission stands in the merge queue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Queued {
    /// The merge queue holds it and does not test it yet.
    Waiting,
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
            (None, Some("waiting")) => Queued::Waiting,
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
    #[serde(deserialize_with = "moment")]
    pub since: Option<OffsetDateTime>,
    /// What cut the stage off, where a restart or a sign-out did.
    #[serde(deserialize_with = "or_none")]
    pub cut_off_by: Option<CutOff>,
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

    /// Whether the stage or the submission itself waits by a hold.
    pub fn is_on_hold(&self) -> bool {
        self.why == "on_hold"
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
        #[serde(default)]
        host: Value,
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
    let Status { places, host } = read::<Answer>(STATUS, answer)?.status;
    let mut place = places.into_iter().next();
    if let Some(place) = &mut place {
        let folder = place.place.as_deref();
        place.for_room = folder.and_then(|folder| ForRoom::of(&host, folder));
    }
    Ok(place)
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

/// How flume holds the repository in `folder`: its binding and its kinds.
fn binding(run: &dyn Run, folder: &Path) -> Result<Value, String> {
    let mut command = Command::new(FLUME);
    command
        .args(["status", "--binding", "--json", "--repository"])
        .arg(folder);
    asked(run, Call::new(STATUS, command, TRY_FOR))
}

/// The default branch of the repository in `folder`, whose name flume owns
/// (a-rule-two-tools-apply-has-one-owner), or why it gives none.
pub fn default_branch(run: &dyn Run, folder: &Path) -> Result<String, String> {
    let answer = binding(run, folder)?;
    let held = &answer["status"]["repositories"][0]["binding"];
    let branch = held["read"]["branch"].as_str();
    branch
        .filter(|branch| !branch.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| {
            let folder = folder.display();
            format!("flume gives no default branch of the repository in {folder}: {held}")
        })
}

/// A kind at one version, as flume holds it for a repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldKind {
    /// Its source and its name, `<source>/<name>`.
    pub name: String,
    pub version: u32,
    /// Whether its work lands there, or none where flume did not read it.
    pub lands: Option<bool>,
    /// Why flume would not run it there, in flume's words.
    pub refused: Option<String>,
}

/// Each version of each kind that flume holds for the repository in
/// `folder`, in the order that flume gives them.
pub fn held_kinds(run: &dyn Run, folder: &Path) -> Result<Vec<HeldKind>, String> {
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
    let answer = read::<Answer>(STATUS, binding(run, folder)?)?;
    let kinds = answer.status.repositories.into_iter();
    let kinds = kinds.flat_map(|one| one.kinds).filter_map(|kind| {
        let (name, version) = kind.kind.split_once('@')?;
        Some(HeldKind {
            name: name.to_owned(),
            version: version.parse().ok()?,
            lands: kind.lands,
            refused: kind.refused,
        })
    });
    Ok(kinds.collect())
}

/// The one of `held` that flume runs for the kind `name`, which names no
/// version: the newest. flume reads a name with no source as the
/// repository's kind, else its own.
pub fn kind_named<'a>(held: &'a [HeldKind], name: &str) -> Option<&'a HeldKind> {
    let of = |name: &str| {
        let all = held.iter().filter(|one| one.name == name);
        all.max_by_key(|one| one.version)
    };
    if name.contains('/') {
        return of(name);
    }
    of(&format!("repo/{name}")).or_else(|| of(&format!("flume/{name}")))
}

/// The kinds that flume holds for the repository in `folder`, each at its
/// newest version, in the order that flume gives them.
pub fn kinds(run: &dyn Run, folder: &Path) -> Result<Vec<Kind>, String> {
    let mut newest: Vec<Kind> = Vec::new();
    for held in held_kinds(run, folder)? {
        let refused = held.refused.or_else(|| match held.lands {
            Some(true) => None,
            Some(false) => Some("it does not land".to_owned()),
            None => Some("flume did not read whether it lands".to_owned()),
        });
        let kind = Kind {
            name: held.name,
            version: held.version,
            refused,
        };
        match newest.iter_mut().find(|one| one.name == kind.name) {
            Some(one) if one.version < kind.version => *one = kind,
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

/// The place on the host named `name`, `<kind>--<name>`, whose id in flume's
/// store is `id`, or none where flume lists none. Another place can have the
/// name, so flume says of each within `limit`, and until the caller's `halt`,
/// which it is (a-launch-belongs-to-the-unit-whose-start-names-its-id).
pub fn find(
    run: &dyn Run,
    halt: &Halt,
    limit: Duration,
    name: &str,
    id: &str,
) -> Result<Option<Listed>, String> {
    for listed in list(run)?.into_iter().filter(|listed| listed.name == name) {
        let status = status_within(run, halt, limit, &listed.repository, &listed.place)?;
        if status.is_some_and(|status| status.store_id.as_deref() == Some(id)) {
            return Ok(Some(listed));
        }
    }
    Ok(None)
}

/// Has flume drop the place `place` of the repository in `folder`, also while
/// its agent works where `force`. flume keeps the branch.
pub fn drop(run: &dyn Run, folder: &Path, place: &str, force: bool) -> Result<(), String> {
    let mut command = Command::new(FLUME);
    command.args(["drop", place]);
    if force {
        command.arg("--force");
    }
    command.args(["--json", "--repository"]).arg(folder);
    asked(run, Call::new("flume drop", command, DROP_FOR)).map(|_| ())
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

/// The key of the question that the place `store_id` of `drive` asks since
/// `since` because it lost `stage`, as flume's store gives it, or none where the
/// store holds no such question. flume alone makes the key.
pub fn question(
    run: &dyn Run,
    halt: &Halt,
    drive: &str,
    store_id: &str,
    stage: &str,
    since: OffsetDateTime,
) -> Result<Option<String>, Unlaunched> {
    #[derive(Deserialize)]
    struct Answer {
        stores: Vec<Store>,
    }
    #[derive(Deserialize)]
    struct Store {
        drive: String,
        #[serde(default)]
        places: Vec<Value>,
    }
    let mut command = Command::new(FLUME);
    command.args(["store", "--json"]);
    let answer = answered(run, Call::new(STORE, command, TRY_FOR), halt)?;
    let stores = read::<Answer>(STORE, answer)?.stores;
    let store = stores.into_iter().find(|store| store.drive == drive);
    let store = store.ok_or_else(|| format!("flume gives no open store of the drive {drive}"))?;
    let mut places = store.places.iter();
    let place = places.find(|place| place["id"] == store_id);
    let questions = place.and_then(|place| place["questions"].as_array());
    let is_it = |question: &&Value| {
        let asked_at = moment_of(&question["asked_at"]).map(OffsetDateTime::unix_timestamp);
        question["stage"] == stage && asked_at == Some(since.unix_timestamp())
    };
    let question = questions.into_iter().flatten().find(is_it);
    Ok(question.and_then(|question| Some(question["key"].as_str()?.to_owned())))
}

/// Asks flume to start again the stage of the place `place` of the repository
/// in `folder` that asked the question `key`. flume takes one such ask of a
/// question, so the same one made again starts nothing twice.
pub fn retry(
    run: &dyn Run,
    halt: &Halt,
    folder: &Path,
    place: &str,
    key: &str,
) -> Result<(), Unlaunched> {
    let mut command = Command::new(FLUME);
    command
        .args(["retry", place, "--answers", key, "--json", "--repository"])
        .arg(folder);
    answered(run, Call::new("flume retry", command, RETRY_FOR), halt).map(|_| ())
}

/// A request to merge the branch of a base place, as flume's store holds it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct MergeRequest {
    /// The id of the place's launch.
    pub launch: String,
    /// Its number, from 1, which its caller counts for the launch.
    #[serde(rename = "request_number")]
    pub number: i64,
    /// Whether its caller took it back. It can merge first all the same.
    pub canceled: bool,
    /// Each status that it had, the last of which stands.
    statuses: Vec<MergeStatus>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
struct MergeStatus {
    status: String,
    reason: Option<String>,
}

impl MergeRequest {
    /// The word of its newest status, or none where flume has not done it
    /// yet.
    pub fn status(&self) -> Option<&str> {
        self.statuses.last().map(|newest| &*newest.status)
    }

    /// Whether flume still works for it: it did not merge, end or fail, and
    /// was not canceled. A new try after that takes the next number.
    pub fn stands(&self) -> bool {
        matches!(self.status(), None | Some("queued" | "blocked"))
    }

    /// Whether flume queued nothing for it and is done with it: it rejected
    /// the request, or found the branch at another commit. The place then
    /// still shows the submission before it.
    pub fn is_turned_away(&self) -> bool {
        self.status() == Some("rejected") || self.found_another_head()
    }

    /// Whether flume found the branch at another commit than it names.
    pub fn found_another_head(&self) -> bool {
        self.status() == Some("head-changed")
    }

    /// Why nothing merges by it, in flume's words, or none where the merge
    /// queue has it, it merged or flume does it later.
    pub fn refusal(&self) -> Option<&str> {
        let newest = self.statuses.last()?;
        let is_taken = matches!(&*newest.status, "queued" | "merged");
        (!is_taken).then(|| newest.reason.as_deref().unwrap_or(&newest.status))
    }
}

/// Each request to merge that flume's store of `drive` holds, or none from a
/// flume that knows no `flume merge`.
pub fn merge_requests(run: &dyn Run, drive: &str) -> Result<Option<Vec<MergeRequest>>, String> {
    #[derive(Deserialize)]
    struct Answer {
        stores: Vec<Store>,
    }
    #[derive(Deserialize)]
    struct Store {
        drive: String,
        merge_requests: Option<Vec<MergeRequest>>,
    }
    let mut command = Command::new(FLUME);
    command.args(["store", "--json"]);
    let answer = asked(run, Call::new(STORE, command, TRY_FOR))?;
    let stores = read::<Answer>(STORE, answer)?.stores;
    let store = stores.into_iter().find(|store| store.drive == drive);
    let store = store.ok_or_else(|| format!("flume gives no open store of the drive {drive}"))?;
    Ok(store.merge_requests)
}

/// Why an amendment waits where flume's status of a place names none, not even
/// that there is none.
const TAKES_NONE: &str =
    "this flume takes no amendments: its status of the place does not say which it holds";

/// The amendments `held` that the answer of `what` gives.
fn each_amendment(what: &str, held: &[Value]) -> Result<Vec<UnitAmendment>, String> {
    let each = held.iter().map(|one| read(what, one.clone()));
    each.collect()
}

/// The amendments of each place that flume's store of `drive` holds, by the
/// place's id there, or why those of a place are not known. The store keeps a
/// place after flume removed it
/// (flumes-store-keeps-each-place-after-its-document-goes).
pub type Kept = BTreeMap<String, Result<Vec<UnitAmendment>, String>>;

/// Reads the [`Kept`] amendments of `drive`.
pub fn kept_places(run: &dyn Run, drive: &str) -> Result<Kept, String> {
    #[derive(Deserialize)]
    struct Answer {
        stores: Vec<Store>,
    }
    #[derive(Deserialize)]
    struct Store {
        drive: String,
        #[serde(default)]
        places: Vec<Value>,
    }
    let mut command = Command::new(FLUME);
    command.args(["store", "--json"]);
    let answer = asked(run, Call::new(STORE, command, TRY_FOR))?;
    let stores = read::<Answer>(STORE, answer)?.stores;
    let store = stores.into_iter().find(|store| store.drive == drive);
    let store = store.ok_or_else(|| format!("flume gives no open store of the drive {drive}"))?;
    let places = store.places.into_iter().filter_map(|place| {
        let held = place["amendments"].as_array();
        let held = held.map_or_else(
            || Err("flume's store does not say which amendments the place took".to_owned()),
            |held| each_amendment(STORE, held),
        );
        Some((place["id"].as_str()?.to_owned(), held))
    });
    Ok(places.collect())
}

/// flume's answer to an amendment, in the published form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "answer", rename_all = "snake_case")]
pub enum Amended {
    /// The place holds it. Where the place's work is in the merge queue, that
    /// work can land without it.
    Kept { queued: bool },
    /// The place's work is over.
    Refused { reason: Over },
    /// The fault is the amendment's own. It is final for the amendment's id,
    /// and the amendments after it go on.
    NotKept { reason: Fault },
}

/// How the work ended that takes no amendment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Over {
    Landed,
    Ended,
}

/// Why flume does not keep an amendment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fault {
    SecretInWords,
    SecretInChange,
    PathInWords,
    PathInChange,
    NoAgent,
    Follows,
    Other,
}

/// Asks flume to keep `amendment` with the place at the location `place`,
/// whole and as it was written. flume answers the same id with the same
/// answer again. Its answer is read whatever its exit code, and any other than
/// the published ones is why nobody knows what became of the amendment.
pub fn amend(run: &dyn Run, place: &Path, amendment: &UnitAmendment) -> Result<Amended, String> {
    let unwritten =
        |error: std::io::Error| format!("the amendment is not written for flume to read: {error}");
    let mut file = tempfile::Builder::new()
        .prefix("rollway-amendment-")
        .suffix(".json")
        .tempfile()
        .map_err(unwritten)?;
    serde_json::to_writer(&mut file, amendment).map_err(|error| unwritten(error.into()))?;
    file.flush().map_err(unwritten)?;
    let mut command = Command::new(FLUME);
    command
        .arg("amend")
        .arg(place)
        .arg("--amendment")
        .arg(file.path())
        .arg("--json");
    let call = Call::new(AMEND, command, TRY_FOR);
    let ended = run
        .output(call, &Halt::default())
        .map_err(|error| format!("{AMEND} did not run: {error}"))?;
    if ended.stopped.is_some() {
        return Err(weir_bounded::stopped(AMEND, HOST, TRY_FOR));
    }
    let answer = serde_json::from_slice::<Value>(&ended.stdout).ok();
    let read = answer
        .clone()
        .and_then(|answer| serde_json::from_value(answer).ok());
    read.ok_or_else(|| refusal(AMEND, &ended, answer))
}

/// Asks flume, by the request `number`, to merge the base place of `launch`
/// at the commit `head`, or takes that request back where `head` is none,
/// and gives the request as flume's store then holds it. The same number
/// asked again is the same request.
pub fn merge(
    run: &dyn Run,
    drive: &str,
    launch: &str,
    number: i64,
    head: Option<&str>,
) -> Result<MergeRequest, String> {
    #[derive(Deserialize)]
    struct Answer {
        merge: Merge,
    }
    #[derive(Deserialize)]
    struct Merge {
        request: MergeRequest,
    }
    const MERGE: &str = "flume merge";
    let mut command = Command::new(FLUME);
    command
        .args(["merge", launch, "--number"])
        .arg(number.to_string());
    match head {
        Some(head) => command.args(["--head", head]),
        None => command.arg("--cancel"),
    };
    command.args(["--drive", drive, "--json"]);
    let answer = asked(run, Call::new(MERGE, command, SUBMIT_FOR))?;
    read::<Answer>(MERGE, answer).map(|answer| answer.merge.request)
}

/// Asks flume for `launch`, and gives the place that it launched. Where the
/// launch names no recipient and flume finds none, it names [`RECIPIENT`].
/// Where flume refuses the launch's priority, it is asked again with none, and
/// the answer says why there is none. It never leaves out an id that the
/// launch has, since nothing else tells a unit's place from another
/// (a-launch-belongs-to-the-unit-whose-start-names-its-id).
/// Where flume took the launch and its answer does not read, the words say
/// so, since the place then stands.
pub fn launch(run: &dyn Run, launch: &Launch) -> Result<Made, Unlaunched> {
    let mut launch = launch.clone();
    let mut no_priority = None;
    loop {
        let why = match launched(run, &launch) {
            Ok(made) => {
                return Ok(Made {
                    no_priority,
                    ..made
                })
            }
            Err(why) => why,
        };
        if launch.recipient.is_none() && finds_no_recipient(&why.words) {
            launch.recipient = Some(RECIPIENT.to_owned());
            continue;
        }
        let refused = launch.priority.and_then(|_| refuses_priority(&why.words));
        if refused.is_none() {
            return Err(why);
        }
        no_priority = refused;
        launch.priority = None;
    }
}

/// Asks flume once for `launch`.
fn launched(run: &dyn Run, launch: &Launch) -> Result<Made, Unlaunched> {
    let mut command = Command::new(FLUME);
    command
        .args(["launch", "--json", "--drive", &launch.drive])
        .arg("--repository")
        .arg::<&Path>(&launch.repository)
        .args(["--kind", &launch.kind, "--name", &launch.name]);
    // In one argument, as the brief is.
    if let Some(title) = &launch.title {
        command.arg(format!("--title={title}"));
    }
    if let Some(base) = &launch.base {
        command.args(["--base", base]);
    }
    for rule in &launch.rules {
        command.args(["--rule", rule]);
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
    if let Some(head) = &launch.take_up {
        command.args(["--take-up", head]);
    }
    if let Some(id) = &launch.id {
        command.args(["--id", id]);
    }
    let answer = answered(
        run,
        Call::new("flume launch", command, LAUNCH_FOR),
        &Halt::default(),
    )
    .map_err(|why| Unlaunched {
        is_refusal: why.is_refusal || knows_no_option(&why.words),
        ..why
    })?;
    // An earlier ask of the same launch got no answer, and made the place.
    if let Some(place) = answer["already_launched"]["place"].as_str() {
        return Ok(Made {
            place: place.to_owned(),
            store_id: Some(place.to_owned()),
            no_priority: None,
        });
    }
    serde_json::from_value(answer["launched"]["place"].clone()).map_err(|_| {
        let words = "flume launched the place, and its answer does not name it";
        format!("{words}: {answer}").into()
    })
}

/// The JSON that the program of `call`, flume or the merge queue, answers it
/// with, or why there is none: it did not run or did not end within the call's limit, or it refused, in its own
/// words.
pub(crate) fn asked(run: &dyn Run, call: Call) -> Result<Value, String> {
    asked_until(run, call, &Halt::default())
}

/// The same, where the caller's `halt` ends the call too.
pub(crate) fn asked_until(run: &dyn Run, call: Call, halt: &Halt) -> Result<Value, String> {
    answered(run, call, halt).map_err(|why| why.words)
}

/// The same, with whether the program itself refused it: where flume says that
/// its host gave no answer, nobody did.
fn answered(run: &dyn Run, call: Call, halt: &Halt) -> Result<Value, Unlaunched> {
    let (what, limit) = (call.what().to_owned(), call.limit());
    let ended = run
        .output(call, halt)
        .map_err(|error| format!("{what} did not run: {error}"))?;
    match ended.stopped {
        Some(Stopped::AtLimit) => return Err(weir_bounded::stopped(&what, HOST, limit).into()),
        Some(Stopped::Halted) => return Err(weir_bounded::halted(&what, HOST).into()),
        None => {}
    }
    let answer = serde_json::from_slice::<Value>(&ended.stdout);
    if ended.status.is_some_and(|status| status.success()) {
        return answer.map_err(|error| format!("{what}'s answer is no JSON: {error}").into());
    }
    let answer = answer.ok();
    Err(Unlaunched {
        is_refusal: answer
            .as_ref()
            .and_then(programs::reason)
            .is_some_and(|why| !gave_no_answer(why)),
        words: refusal(&what, &ended, answer),
    })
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
            title: Some("--The title".into()),
            base: Some("bolt/the-bolt".into()),
            rules: vec!["b-rule@0123456789ab".into(), "a-rule@ba9876543210".into()],
            brief: "--The words.".into(),
            recipient: Some("boomdrive/planner".into()),
            take_up: Some("a".repeat(40)),
            id: None,
            priority: Some(-3),
        }
    }

    /// The asks for a merge by a number, and what flume's store holds of
    /// them; none from a flume whose store gives no request.
    #[test]
    fn the_requests_to_merge() {
        let head = "a".repeat(40);
        let request = |status: Value| {
            json!({
                "launch": "lch-1", "request_number": 2, "head": head, "at": "2026-12-27T10:00:00Z",
                "canceled": false, "open": false, "statuses": [status],
            })
        };
        let rejected = request(json!({"status": "rejected", "reason": "its work is over"}));
        let script = Scripted::default();
        let merge_of = ["merge", "lch-1", "--number", "2"];
        let asked = [&merge_of[..], &["--head", &head, "--drive", "d1", "--json"]].concat();
        let answer = json!({"merge": {"drive": "d1", "request": rejected}});
        script.script(FLUME, &asked, Answer::code(0).stdout(answer.to_string()));
        let given = merge(&script, "d1", "lch-1", 2, Some(&head)).unwrap();
        assert_eq!(given.number, 2);
        assert_eq!(given.refusal(), Some("its work is over"));
        assert!(!given.stands());
        assert!(given.is_turned_away());

        let canceled = request(json!({"status": "canceled", "reason": null}));
        let asked = [&merge_of[..], &["--cancel", "--drive", "d1", "--json"]].concat();
        let answer = json!({"merge": {"drive": "d1", "request": canceled}});
        script.script(FLUME, &asked, Answer::code(0).stdout(answer.to_string()));
        let given = merge(&script, "d1", "lch-1", 2, None).unwrap();
        assert_eq!(given.status(), Some("canceled"));
        assert!(!given.is_turned_away());

        for (status, is_turned_away) in [
            ("head-changed", true),
            ("queued", false),
            ("blocked", false),
            ("failed", false),
        ] {
            let given = request(json!({"status": status, "reason": null}));
            let given: MergeRequest = serde_json::from_value(given).unwrap();
            assert_eq!(given.is_turned_away(), is_turned_away, "{status}");
        }

        let queued = request(json!({"status": "queued", "reason": null}));
        for (requests, count) in [(Some(json!([queued])), Some(1)), (None, None)] {
            let mut store = json!({"store": "flume_d1", "drive": "d1", "places": []});
            if let Some(requests) = requests {
                store["merge_requests"] = requests;
            }
            let answer = json!({"stores": [store], "closed": []}).to_string();
            let run = answering(Answer::code(0).stdout(answer));
            let held = merge_requests(&run, "d1").unwrap();
            assert_eq!(held.as_ref().map(Vec::len), count);
            assert!(held.iter().flatten().all(MergeRequest::stands));
            assert!(merge_requests(&run, "d2").is_err());
        }
    }

    /// A launch names the id that it is given. A flume that takes none, since
    /// it gives the ids itself or knows no such option, is asked once, and one
    /// that made the place already names it.
    #[test]
    fn the_id_of_a_launch() {
        let named = Launch {
            id: Some("lch-1".into()),
            ..a_launch()
        };
        let refusal = |reason: &str| {
            let answer = json!({"refused": {"refusal": {"reason": reason}}});
            Answer::code(1).stdout(answer.to_string())
        };
        for refused in [
            Answer::code(2).stderr("error: unexpected argument '--id' found"),
            refusal("the launch gives the id lch-1 on the attached drive d1, whose launches with an id come as its offers: give no id, or name no drive"),
        ] {
            struct Refusing(Mutex<Vec<bool>>, Answer);
            impl Run for Refusing {
                fn output(&self, call: Call, halt: &Halt) -> std::io::Result<Ended> {
                    self.0.lock().unwrap().push(call.command().get_args().any(|each| each == "--id"));
                    answering(self.1.clone()).output(call, halt)
                }
            }
            let run = Refusing(Mutex::default(), refused);
            let why = launch(&run, &named).unwrap_err();
            assert!(why.is_refusal, "{why:?}");
            assert_eq!(*run.0.lock().unwrap(), [true]);
        }
        let answer =
            json!({"already_launched": {"launch_id": "lch-1", "place": PLACE, "end": null}});
        let run = answering(Answer::code(0).stdout(answer.to_string()));
        assert_eq!(
            launch(&run, &named).unwrap().store_id.as_deref(),
            Some(PLACE)
        );
    }

    /// An amendment that follows `follows`, whole.
    fn an_amendment(follows: Option<&str>) -> Value {
        json!({
            "id": "6e1b9d3f5a7c4e2b8d0f6a1c3e5b7d92",
            "follows": follows,
            "made_by": PLACE,
            "claims": [{"claim": "a-rule@ba9876543210", "replaces": "a-rule@0123456789ab"}],
            "words": "The new words.",
            "change": "What to change.",
        })
    }

    /// The amendments `held` as JSON, or the words of why they are not known.
    fn as_json(held: Result<Vec<UnitAmendment>, String>) -> Result<Vec<Value>, String> {
        let json = |one| serde_json::to_value(one).unwrap();
        held.map(|held| held.into_iter().map(json).collect())
    }

    /// The amendments of a place's status, by an example of the answer that is
    /// made after flume's plan `a-places-agent-gets-each-amendment` at its
    /// commit e90a2acead: none, two whole and in their order, and a status
    /// that lacks the field, or gives it in another form.
    #[test]
    fn the_amendments_of_a_place_by_flumes_plan() {
        let two = [an_amendment(None), an_amendment(Some(PLACE))];
        let cases = [
            (json!({"amendments": []}), Ok(Vec::new())),
            (json!({"amendments": two}), Ok(two.to_vec())),
            (json!({}), Err(TAKES_NONE)),
            (json!({"amendments": "none"}), Err(TAKES_NONE)),
        ];
        for (mut place, expected) in cases {
            place["store_id"] = json!(PLACE);
            let answer = json!({"status": {"places": [place]}});
            let run = answering(Answer::code(0).stdout(answer.to_string()));
            let held = status(&run, Path::new("/clones/rollway"), "change--first");
            let held = held.unwrap().unwrap();
            assert_eq!(held.store_id.as_deref(), Some(PLACE));
            assert_eq!(as_json(held.amendments()), expected.map_err(str::to_owned));
        }
        let answer = json!({"status": {"places": [{"amendments": [{"id": PLACE}]}]}});
        let run = answering(Answer::code(0).stdout(answer.to_string()));
        let held = status(&run, Path::new("/clones/rollway"), "change--first");
        let why = held.unwrap().unwrap().amendments().unwrap_err();
        assert!(why.contains("missing field"), "{why}");
    }

    /// The amendments of each place of a drive's store, a removed one too, by
    /// an example made after the same plan of flume's; and a store that does
    /// not say which a place took.
    #[test]
    fn the_amendments_of_a_removed_place_by_flumes_plan() {
        let two = [an_amendment(None), an_amendment(Some(PLACE))];
        let answer = json!({"stores": [
            {"store": "flume_d2", "drive": "d2", "places": [{"id": PLACE, "amendments": []}]},
            {"store": "flume_d1", "drive": "d1", "places": [
                {"id": PLACE, "ended": {"outcome": "landed"}, "amendments": two},
                {"id": "none", "amendments": []},
                {"id": "older"},
            ]},
        ], "closed": []});
        let run = answering(Answer::code(0).stdout(answer.to_string()));
        let mut kept = kept_places(&run, "d1").unwrap();
        assert_eq!(as_json(kept.remove(PLACE).unwrap()), Ok(two.to_vec()));
        assert_eq!(as_json(kept.remove("none").unwrap()), Ok(Vec::new()));
        let why = kept.remove("older").unwrap().unwrap_err();
        assert!(why.contains("does not say which amendments"), "{why}");
        assert!(kept.is_empty());
        let why = kept_places(&run, "d3").unwrap_err();
        assert!(why.contains("no open store of the drive d3"), "{why}");
    }

    /// Each published answer to an amendment, whatever the exit code, and each
    /// other as its words, by examples made after the same plan of flume's.
    /// The file holds the amendment as it was written.
    #[test]
    fn each_answer_to_an_amendment_by_flumes_plan() {
        struct Reading(Answer, Mutex<Vec<Value>>);
        impl Run for Reading {
            fn output(&self, call: Call, halt: &Halt) -> std::io::Result<Ended> {
                let arguments: Vec<_> = call.command().get_args().collect();
                let file = std::fs::read(arguments[3])?;
                self.1.lock().unwrap().push(serde_json::from_slice(&file)?);
                answering(self.0.clone()).output(call, halt)
            }
        }
        let given = an_amendment(Some(PLACE));
        let amendment: UnitAmendment = serde_json::from_value(given.clone()).unwrap();
        let answered = |code, stdout: String| {
            let run = Reading(Answer::code(code).stdout(stdout), Mutex::default());
            let answer = amend(&run, Path::new("/places/first"), &amendment);
            assert_eq!(*run.1.lock().unwrap(), std::slice::from_ref(&given));
            answer
        };
        for queued in [false, true] {
            let kept = json!({"answer": "kept", "queued": queued});
            assert_eq!(answered(0, kept.to_string()), Ok(Amended::Kept { queued }));
        }
        for (word, reason) in [("landed", Over::Landed), ("ended", Over::Ended)] {
            let refused = json!({"answer": "refused", "reason": word});
            let expected = Ok(Amended::Refused { reason });
            assert_eq!(answered(1, refused.to_string()), expected);
        }
        for (word, reason) in [
            ("secret_in_words", Fault::SecretInWords),
            ("secret_in_change", Fault::SecretInChange),
            ("path_in_words", Fault::PathInWords),
            ("path_in_change", Fault::PathInChange),
            ("no_agent", Fault::NoAgent),
            ("follows", Fault::Follows),
            ("other", Fault::Other),
        ] {
            let not_kept = json!({"answer": "not_kept", "reason": word});
            let expected = Ok(Amended::NotKept { reason });
            assert_eq!(answered(1, not_kept.to_string()), expected);
        }
        let behind = json!({"refused": {"reason": "the store of d1 is behind"}});
        let unknown = json!({"answer": "not_kept", "reason": "too_long"});
        for (code, stdout, words) in [
            (1, behind.to_string(), "the store of d1 is behind"),
            (1, unknown.to_string(), "too_long"),
            (0, json!({"answer": "kept"}).to_string(), "kept"),
            (2, String::new(), "said nothing"),
        ] {
            let why = answered(code, stdout).unwrap_err();
            assert!(why.contains(words), "{why}");
        }
    }

    /// The arguments of each call, as flume's command line takes them: a
    /// launch with every field, and one with no title, no base, no rule, no
    /// recipient and no priority.
    #[test]
    fn the_arguments_of_each_call() {
        let script = Scripted::default();
        // Nothing is scripted, so each call fails once it is kept.
        launches(&script, "d1", 31).unwrap_err();
        clone(&script, "boomdrivedev/rollway").unwrap_err();
        launch(&script, &a_launch()).unwrap_err();
        let plain = Launch {
            title: None,
            base: None,
            rules: Vec::new(),
            recipient: None,
            take_up: None,
            priority: None,
            ..a_launch()
        };
        launch(&script, &plain).unwrap_err();
        let amendment = serde_json::from_value(an_amendment(None)).unwrap();
        amend(&script, Path::new("/places/first"), &amendment).unwrap_err();
        let calls = script.calls();
        assert!(calls.iter().all(|call| call.program == "flume"));
        assert!(calls.iter().all(|call| call.input.is_none()));
        let arguments: Vec<Vec<&str>> = calls
            .iter()
            .map(|call| call.arguments.iter().map(String::as_str).collect())
            .collect();
        // The file is another at each call, and is gone after it.
        let file = arguments[4][3];
        assert!(
            file.ends_with(".json") && !Path::new(file).exists(),
            "{file}"
        );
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
            "--title=--The title",
            "--base",
            "bolt/the-bolt",
            "--rule",
            "b-rule@0123456789ab",
            "--rule",
            "a-rule@ba9876543210",
            "--brief=--The words.",
            "--recipient",
            "boomdrive/planner",
            "--priority",
            "-3",
            "--take-up",
            &"a".repeat(40),
        ];
        assert_eq!(
            arguments,
            [
                vec!["launches", "--json", "--drive", "d1", "--after", "31"],
                vec!["clone", "--json", "boomdrivedev/rollway"],
                [&start[..], &whole].concat(),
                [&start[..], &["--brief=--The words."]].concat(),
                vec!["amend", "/places/first", "--amendment", file, "--json"],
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
                            branch: Some("change/the-unit".into()),
                            base: "bolt/the-bolt".into(),
                            launched_at: "2026-12-12T10:00:00Z".into(),
                            priority: Some(5),
                            launch_id: None,
                        }),
                    },
                    Record {
                        number: 31,
                        place: PLACE.into(),
                        fact: Fact::End(End {
                            outcome: "landed".into(),
                            commit: Some(commit),
                            ended_at: "2026-12-12T11:00:00Z".into(),
                            reason: None,
                            head: None,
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

    /// The default branch by its name. Where flume does not read the
    /// repository's binding, its answer is why there is none, and where it
    /// refuses, its words are.
    #[test]
    fn the_default_branch_of_a_repository() {
        let folder = Path::new("/clones/rollway");
        let answered = |answer: Answer| {
            let script = Scripted::default();
            let asked = [
                "status",
                "--binding",
                "--json",
                "--repository",
                "/clones/rollway",
            ];
            script.script(FLUME, &asked, answer);
            default_branch(&script, folder)
        };
        let gives = |binding: Value| {
            let bound = json!({"repository": "/clones/rollway", "binding": binding, "kinds": []});
            let answer = json!({"status": {"repositories": [bound]}});
            answered(Answer::code(0).stdout(answer.to_string()))
        };
        let read = json!({"read": {"branch": "trunk", "revision": "a".repeat(40)}});
        assert_eq!(gives(read), Ok("trunk".to_owned()));
        let why = gives(json!({"unread": {"why": "its origin does not answer"}})).unwrap_err();
        assert!(why.starts_with("flume gives no default branch"), "{why}");
        assert!(why.contains("its origin does not answer"), "{why}");
        let reason = "no repository of the host is in /clones/rollway";
        let refused = json!({"refused": {"refusal": {"reason": reason}}}).to_string();
        let refused = answered(Answer::code(1).stdout(refused));
        assert_eq!(refused, Err(reason.to_owned()));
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
        assert!(why.words.starts_with("flume launched the place"), "{why:?}");
        assert!(!why.is_refusal);
    }

    /// Each form in which flume says that its host gave no answer is no refusal
    /// of a launch, and only a host that is not up is asked again by a follow's
    /// first read. What flume says of the launch itself is a refusal, also where
    /// it names flume's host.
    #[test]
    fn a_launch_that_flumes_host_did_not_answer() {
        const SOCKET: &str = "/tmp/flume-501/host-0123456789.sock";
        let not_up = [
            "flume's state folder /s is not there (No such file or directory (os error 2)): flume host has never run as this user",
            &format!("flume host answers on no socket at {SOCKET} (Connection refused (os error 61)); the host's service manager runs flume host"),
            "flume host did not take the connection within 30s, the most a client waits on its socket",
            "flume host did not take the hello within 30s, the most a client waits on its socket",
            "flume host did not give its hello within 30s, the most a client waits on its socket",
            "flume host closed the connection before its hello",
            "flume host's hello names no version: {}",
            "reading its hello from flume host: Connection reset by peer (os error 54)",
            "writing to flume host: Broken pipe (os error 32)",
            "asking flume host: Invalid argument (os error 22)",
        ];
        let not_run = [
            "flume host was given the command and gave no answer, so whether it was done is not known: flume host closed the connection before its answer. Read flume status before you run it again",
            "flume host refused the ask: the core panicked: a bug",
            &format!("the flume host on {SOCKET} is of an earlier version, which runs no command for another process: start it again as this version"),
        ];
        let of_the_launch = [
            "the base bolt/the-bolt does not stand",
            "the place change--the-unit stands already, though flume host answers on no socket at /s",
        ];
        let not_up = not_up.iter().map(|why| (*why, true, false));
        let not_run = not_run.iter().map(|why| (*why, false, false));
        let refusals = of_the_launch.iter().map(|why| (*why, false, true));
        for (why, not_up, is_refusal) in not_up.chain(not_run).chain(refusals) {
            let answer = json!({"refused": {"refusal": {"reason": why}}}).to_string();
            let run = answering(Answer::code(1).stdout(answer));
            let words = why.to_owned();
            assert_eq!(
                launch(&run, &a_launch()),
                Err(Unlaunched { words, is_refusal })
            );
            assert_eq!(is_not_up(why), not_up, "{why}");
        }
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

    /// A refusal is flume's reason alone, in the one form and in today's, and
    /// no other failure is one: in
    /// JSON with no reason, the whole of it; with no JSON, its standard error; with
    /// neither, how it ended; and a program that does not run says so.
    #[test]
    fn flumes_refusal_in_its_words() {
        let reason = "the base bolt/the-bolt does not stand";
        let refused = json!({"refused": {"refusal": {"reason": reason}}}).to_string();
        let why = launch(&answering(Answer::code(1).stdout(refused)), &a_launch()).unwrap_err();
        assert_eq!((why.words.as_str(), why.is_refusal), (reason, true));
        let said = |answer: Answer| {
            let why = launch(&answering(answer), &a_launch()).unwrap_err();
            assert_eq!(why.is_refusal, why.words == reason, "{why:?}");
            why.words
        };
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
        let absent = launch(&Scripted::default(), &a_launch()).unwrap_err().words;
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
        for (state, waits, is_question) in [
            ("asking", true, true),
            ("waiting on a decision", true, true),
            ("stopped", true, false),
            ("stalled", true, false),
            ("lost", true, false),
            ("eclipsed", true, false),
            ("starting", false, false),
            ("waiting on its session", false, false),
            ("submitted", false, false),
            ("2 on its branch \u{b7} open", false, false),
        ] {
            let line = at(json!("main.apply"), Value::Null, state);
            assert_eq!(
                (line.waits(), line.is_question()),
                (waits, is_question),
                "{state}"
            );
        }
        let held = at(json!("main.apply"), Value::Null, "held");
        assert!(held.is_held() && held.waits() && !held.goes_on());

        let none = json!({"refused": {"refusal": {"reason": "no place change--x stands"}}});
        let run = answering(Answer::code(1).stdout(none.to_string()));
        let folder = "/clones/rollway".as_ref();
        assert_eq!(
            line(&run, &Halt::default(), TRY_FOR, folder, "change--x"),
            Ok(None)
        );
    }

    /// Where a submission stands by each state that flume copies from the merge queue.
    #[test]
    fn where_a_submission_stands() {
        for (state, expected) in [
            (json!("waiting"), Queued::Waiting),
            (json!("under_test"), Queued::UnderTest),
            (
                json!({"failed": {"words": "A test failed."}}),
                Queued::Failed("A test failed.".to_owned()),
            ),
            (
                json!({"conflict": {"words": "It conflicts."}}),
                Queued::Failed("It conflicts.".to_owned()),
            ),
            (json!("eclipsed"), Queued::Other),
            (json!(null), Queued::Other),
        ] {
            let read = json!({"found": {"submission": {"id": "7", "state": state}}});
            let given: Submission = serde_json::from_value(json!({"read": read})).unwrap();
            assert_eq!(given.queued(), Some(("7", expected)), "{state}");
        }
    }

    /// The entry of a place in the host's line for room, as flume's status gives the line
    /// beside the place. An odd line gives none, or an entry with what it does give, and
    /// the place reads all the same.
    #[test]
    fn the_line_for_room() {
        const FOLDER: &str = "/places/change--tidy";
        let entry = |place: &str, since: Value, wants: Value| {
            json!({
                "place": place, "stage": "main.propose#1/1", "stream": "example",
                "label": null, "priority": 0, "since": since, "wants": wants,
            })
        };
        let host = || json!({"room": "host", "bound": 2});
        let other = || entry("/places/change--other", json!(1_798_867_000), host());
        let since = OffsetDateTime::from_unix_timestamp(1_798_867_213).unwrap();
        let until = OffsetDateTime::from_unix_timestamp(1_798_870_000).unwrap();
        let second = ForRoom {
            room: Some("host".to_owned()),
            since: Some(since),
            line: InLine { place: 2, of: 3 },
            until: None,
        };
        let alone = |room: Option<&str>, since, until| ForRoom {
            room: room.map(str::to_owned),
            since,
            line: InLine { place: 1, of: 1 },
            until,
        };
        let seconds = json!(since.unix_timestamp());
        let its =
            |since: &Value, wants: Value| json!({"queue": [entry(FOLDER, since.clone(), wants)]});
        for (what, host, expected) in [
            ("no host", None, None),
            ("a host of another form", Some(json!("busy")), None),
            ("no line", Some(json!({"running": 1})), None),
            ("an empty line", Some(json!({"queue": []})), None),
            (
                "another place alone",
                Some(json!({"queue": [other()]})),
                None,
            ),
            (
                "the second of three",
                Some(json!({"queue": [other(), entry(FOLDER, seconds.clone(), host()), other()]})),
                Some(second),
            ),
            (
                "no moment",
                Some(its(&json!(null), host())),
                Some(alone(Some("host"), None, None)),
            ),
            (
                "a word that Rollway does not know",
                Some(its(&seconds, json!({"room": "moonlight", "lux": 3}))),
                Some(alone(Some("moonlight"), Some(since), None)),
            ),
            (
                "no reason",
                Some(its(&seconds, json!(null))),
                Some(alone(None, Some(since), None)),
            ),
            (
                "a pool with the time at which it has room",
                Some(its(
                    &seconds,
                    json!({"room": "pool", "until": until.unix_timestamp()}),
                )),
                Some(alone(Some("pool"), Some(since), Some(until))),
            ),
        ] {
            let mut answer = json!({"status": {"places": [{"place": FOLDER, "head": "abc"}]}});
            if let Some(host) = host {
                answer["status"]["host"] = host;
            }
            let run = answering(Answer::code(0).stdout(answer.to_string()));
            let place = status(&run, "/clones/kit".as_ref(), "change--tidy");
            let place = place.unwrap().unwrap();
            assert_eq!(place.head.as_deref(), Some("abc"), "{what}");
            assert_eq!(place.for_room, expected, "{what}");
        }
        let line = Line {
            state: "waiting for room".to_owned(),
            ..Line::default()
        };
        assert!(line.is_for_room() && line.goes_on());
        assert!(!Line::default().is_for_room());
    }

    /// The hold on the move that a place waits for: on the wait itself, on
    /// the next stage and on the submission, with who placed it where flume
    /// gives that; and none for a hold on a later move, nor for a place that
    /// waits for nothing.
    #[test]
    fn the_hold_of_a_place() {
        let on = |on: &str, stage: Option<&str>, words: &str| {
            json!({
                "on": on, "stage": stage, "by": "example/planner", "since": 1_798_321_310,
                "words": words,
            })
        };
        let waits = |why: &str, stage: Option<&str>| {
            json!({
                "act": "retry", "why": why, "stage": stage, "since": 1_798_321_310,
                "words": "The wait's own.",
            })
        };
        let named = |words: &str| Some((Some("example/planner".to_owned()), words.to_owned()));
        let apply = Some("main.apply#1/1");
        let cases = [
            (
                json!({
                    "holds": [on("submission", None, "Later."), on("waiting", None, "Not yet.")],
                    "waiting_on": waits("answer", apply),
                }),
                named("Not yet."),
            ),
            (
                json!({
                    "holds": [
                        on("stage", Some("main.propose"), "Over."),
                        on("stage", Some("main.apply"), "After the first."),
                    ],
                    "waiting_on": waits("on_hold", apply),
                }),
                named("After the first."),
            ),
            (
                json!({
                    "holds": [on("submission", None, "Lands \u{1b}[31mlater.\nThen it goes on.")],
                    "waiting_on": waits("on_hold", None),
                }),
                named("Lands [31mlater.\nThen it goes on."),
            ),
            (
                json!({
                    "holds": [{"on": "submission", "since": 1_798_321_310}],
                    "waiting_on": waits("on_hold", None),
                }),
                Some((None, "The wait's own.".to_owned())),
            ),
            (
                json!({"waiting_on": waits("on_hold", apply)}),
                Some((None, "The wait's own.".to_owned())),
            ),
            (
                json!({
                    "holds": [on("submission", None, "Lands later.")],
                    "waiting_on": waits("answer", apply),
                }),
                None,
            ),
            (
                json!({"holds": [on("submission", None, "Lands later.")]}),
                None,
            ),
        ];
        for (given, hold) in cases {
            let place: Place = serde_json::from_value(given.clone()).unwrap();
            let found = place.hold();
            if let Some(held) = &found {
                let since = held.since.map(OffsetDateTime::unix_timestamp);
                assert_eq!(since, Some(1_798_321_310), "{given}");
            }
            let found = found.map(|held| (held.by, held.words.unwrap()));
            assert_eq!(found, hold, "{given}");
        }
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
            let within = format!("its end is not recorded: {words}");
            assert!(is_slow(&within), "{within}");
            assert_eq!(
                plainly(&within),
                "its end is not recorded: Flume is slow to answer"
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

    /// The key of the question of one place, one stage and one moment, among
    /// those of another place, another stage and another moment; none without
    /// it.
    #[test]
    fn the_question_of_a_wait() {
        const STAGE: &str = "main.apply#1/1";
        let since = OffsetDateTime::from_unix_timestamp(1_798_648_953).unwrap();
        let question = |key: &str, stage: &str, asked_at: &str| json!({"key": key, "id": "7", "stage": stage, "asked_at": asked_at, "answer": null});
        let at = "2026-12-30T16:42:33Z";
        let others = [
            question("another stage", "main.propose#1/1", at),
            question("another moment", STAGE, "2026-12-30T16:52:33Z"),
        ];
        let right = question("the right one", STAGE, at);
        for (own, expected) in [
            ([&others[..], &[right]].concat(), Some("the right one")),
            (others.to_vec(), None),
        ] {
            let store = json!({"stores": [
                {"drive": "d2", "places": [
                    {"id": PLACE, "questions": [question("another drive", STAGE, at)]},
                ]},
                {"drive": "d1", "places": [
                    {"id": "another", "questions": [question("another place", STAGE, at)]},
                    {"id": PLACE, "questions": own},
                ]},
            ]});
            let run = answering(Answer::code(0).stdout(store.to_string()));
            let key = super::question(&run, &Halt::default(), "d1", PLACE, STAGE, since);
            assert_eq!(key.unwrap().as_deref(), expected);
        }
    }

    /// Each read has the family's limit, the launch an hour, and the ask for a
    /// merge, its cancel, the drop of a place and the retry of a stage five minutes; and a read and a launch that are stopped at their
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
            why.words.contains("flume launch ") && why.words.contains("3600s"),
            "{why:?}"
        );
        submit(&run, Path::new("/clones/rollway"), "bolt--the-bolt").unwrap_err();
        merge(&run, "d1", "lch-1", 1, None).unwrap_err();
        merge_requests(&run, "d1").unwrap_err();
        list(&run).unwrap_err();
        done(&run, Path::new("/clones/rollway"), "plan--ask-1").unwrap_err();
        let place = "/places/1/change--first";
        let why = drop(&run, Path::new("/clones/rollway"), place, false).unwrap_err();
        assert!(
            why.contains("flume drop") && why.contains("300s") && !is_slow(&why),
            "{why}"
        );
        let (folder, halt) = (Path::new("/clones/rollway"), Halt::default());
        let why = retry(&run, &halt, folder, "change--first", "the-key").unwrap_err();
        assert!(
            why.words.contains("flume retry") && why.words.contains("300s") && !why.is_refusal,
            "{why:?}"
        );
        let (hour, minutes) = (Duration::from_secs(3600), Duration::from_secs(300));
        assert_eq!(
            *run.0.lock().unwrap(),
            [
                TRY_FOR, TRY_FOR, TRY_FOR, hour, minutes, minutes, TRY_FOR, TRY_FOR, TRY_FOR,
                minutes, minutes
            ]
        );
    }
}

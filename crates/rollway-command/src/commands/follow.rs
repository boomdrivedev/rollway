//! What a person follows from the terminal: `rollway run --follow`, which
//! makes passes until nothing of the plan is left to run, and the records
//! that it and the wait of `rollway ask` say. Of an agent they say what it
//! was given at its start, each commit, how many tasks are done, and its
//! end with its commits and its time. A fact that neither flume nor the
//! clone gives is left out
//! (a-figure-a-tool-cannot-measure-is-absent-with-its-reason).
//!
//! [`changes`] decides each record from what flume gives of a place, the
//! new commits of its branch, the moment of the look and what was said of it
//! before, on plain values, so that a page can take the same records. The
//! loop beside it makes the calls: it reads flume's launches past the last
//! one that it read, which give each start and each end, and what the places
//! of the plan that run do, those alone, after 2 seconds, and up to 10 where
//! nothing changes. Each place is read in a task of its own, in flume's
//! short form where that says enough ([`super::places`]), so a slow place
//! holds back no other and no launch. It reads from the host's clone the commits of a branch whose head moved
//! ([`commits::new`]). At each look it reads how far Rollway's own store
//! moved too, so that a yes that is given meanwhile starts its work. It
//! needs nothing that it keeps: what it says comes from flume's store, the
//! clone and Rollway's store, so one stopped at any point and started again
//! starts no unit twice.
//!
//! One follow of a drive makes passes at a time, under the drive's lock
//! ([`crate::background`]), whoever started it: a person, the service
//! manager, or a yes, which starts it in the background. It writes what it
//! says to the drive's file, and a second `rollway run --follow` prints
//! that ([`super::watch`]) and asks flume nothing.
//!
//! In a terminal the last line of a [`Screen`], the look's live line, counts
//! how long an agent has been at work, or names what it waits for
//! (each-wait-names-whom-or-what-it-waits-on). While flume is slow with a
//! place, [`SLOW_WORK`] says so once. Where it does not answer a pass or the
//! read of its launches in time, that is asked again after 30 seconds, and
//! [`Silence`] says so and ends the waiting once flume answered nothing for
//! 30 minutes.

use std::collections::BTreeMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::Duration;

use rollway_rules::records::branch;
use rollway_rules::{waits_for_approval, Bolt, BoltStage, Due, Unit, UnitState};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use time::OffsetDateTime;
use tokio::time::Instant;
use weir_resident::children::Run;
use weir_terminal::{LiveLine, Page, Weight, Words};

use super::bolts::{approval_awaited, as_told, change_of, is_unasked, Bolts};
use super::idle::Idle;
use super::places::{Endings, Found, Reads};
use super::plan::name_in;
use super::run::{has_no_cloud, pass, Clones, Made, Unmade};
use super::watch::{self, Beside};
use super::{
    last_value, moment, next_command, refused_of, Answer, Host, Outcome, Refused, FOLLOW, WAITING,
};
use crate::background::{Folder, Lines, Lock, Read, Yes};
use crate::commits::{self, Commit, Span};
use crate::flume::{self, Fix, OwnTask, Place, Queued, Waiting};
use crate::pages;
use crate::store::drive_store::{MergeAsk, Reading};

/// How long a look waits for the next where something changed.
const SOON: Duration = Duration::from_secs(2);

/// How long it waits at most, where nothing changes.
const LATE: Duration = Duration::from_secs(10);

/// How long it waits after a read that flume did not answer in time.
pub(super) const SLOW: Duration = Duration::from_secs(30);

/// That flume is slow while nothing waits for it.
pub(super) const SLOW_WORK: &str = "Flume is slow to answer; the work goes on";

/// How long flume may answer nothing before the waiting ends.
const SILENT: Duration = Duration::from_secs(30 * 60);

/// How often the last line of a terminal is drawn, so that its mark turns.
const TICK: Duration = Duration::from_millis(100);

/// How often a run in the background looks whether it can begin.
const BEGINS: Duration = Duration::from_secs(1);

/// The last line of a terminal while a command waits: its words before how
/// long that goes on, those right behind it, and a note.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Live {
    pub before: String,
    pub time: Duration,
    pub after: String,
    pub note: Option<&'static str>,
}

impl Live {
    fn new(before: impl Into<String>, time: Duration, after: impl Into<String>) -> Live {
        Live {
            before: before.into(),
            time,
            after: after.into(),
            note: None,
        }
    }

    /// The line as the look draws it.
    pub fn line(&self) -> LiveLine {
        let line = LiveLine::new(&self.before, &self.after);
        match self.note {
            Some(note) => line.note(note),
            None => line,
        }
    }
}

/// Draws the last line of a terminal in place, or takes it away.
pub type Last = Box<dyn FnMut(Option<&Live>)>;

/// Where a command says its lines as it goes, and what stops its waiting.
/// Its last line is gone once it is dropped.
pub struct Screen {
    /// Says one record or more, as pages or as JSON.
    pub say: Box<dyn FnMut(&Answer)>,
    /// The last line, which says what goes on now, or none where the lines
    /// go to a file, to a pipe or to a program.
    pub last: Option<Last>,
    /// The drive's file of a run's lines, which the windows that watch it
    /// print, or none where the command is no run.
    pub lines: Option<Lines>,
    /// Ends once the person stops the waiting.
    pub stop: Pin<Box<dyn Future<Output = ()>>>,
}

impl Screen {
    /// Says `answer` in the place of the last line, and in the run's file.
    pub(crate) fn says(&mut self, answer: &Answer) {
        self.clear();
        self.keeps(&answer.json);
        (self.say)(answer);
    }

    /// Writes `value` to the run's file alone.
    fn keeps(&mut self, value: &Value) {
        if let Some(lines) = &mut self.lines {
            lines.write(value);
        }
    }

    fn clear(&mut self) {
        if let Some(last) = &mut self.last {
            last(None);
        }
    }

    /// Waits for `time`, with `line` as the last line, drawn anew at each
    /// [`TICK`] of it, and gives whether the person stopped it.
    pub(super) async fn stopped_within(
        &mut self,
        time: Duration,
        line: &dyn Fn() -> Option<Live>,
    ) -> bool {
        let end = Instant::now() + time;
        loop {
            let mut next = end;
            if let Some(last) = &mut self.last {
                last(line().as_ref());
                next = end.min(Instant::now() + TICK);
            }
            if tokio::time::timeout_at(next, &mut self.stop).await.is_ok() {
                return true;
            }
            if next == end {
                return false;
            }
        }
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        self.clear();
    }
}

/// How a wait for a slow flume ended.
pub(super) enum Waited {
    /// flume is to be asked again.
    Over,
    /// The person stopped it.
    Stopped,
    /// flume answered nothing for [`SILENT`], so nothing more is asked.
    Silent,
}

/// Since when flume answers nothing, and since when it was said to be slow.
pub(super) struct Silence {
    answered: Instant,
    said: Option<Instant>,
}

impl Silence {
    pub(super) fn new() -> Silence {
        Silence {
            answered: Instant::now(),
            said: None,
        }
    }

    /// flume answered a read, in whatever words, and is slow no more.
    pub(super) fn is_broken(&mut self) {
        *self = Silence::new();
    }

    /// flume answered a read, and may still be slow with another.
    fn is_answered(&mut self) {
        self.answered = Instant::now();
    }

    /// How long ago it was said that flume is slow.
    fn slow_for(&self) -> Duration {
        self.said.map_or(Duration::ZERO, |said| said.elapsed())
    }

    /// Says on `screen` in `words`, once until flume is slow no more, that it
    /// is slow. Where there is a last line, that says it.
    fn says(&mut self, screen: &mut Screen, clock: &dyn Fn() -> OffsetDateTime, words: String) {
        if self.said.is_some() {
            return;
        }
        self.said = Some(Instant::now());
        let slow = Change {
            asks_again_at: Some(moment(clock() + SLOW)),
            ..Change::of("", "flume", What::Slow).with_words(words)
        };
        let slow = slow.answer();
        match &screen.last {
            None => screen.says(&slow),
            Some(_) => screen.keeps(&slow.json),
        }
    }

    /// Says on `screen` that a read got no answer in time, and waits until
    /// flume is asked again. Where there is a last line, that says it.
    pub(super) async fn wait(
        &mut self,
        screen: &mut Screen,
        clock: &dyn Fn() -> OffsetDateTime,
    ) -> Waited {
        if self.answered.elapsed() >= SILENT {
            return Waited::Silent;
        }
        self.says(screen, clock, slow_words(SLOW));
        let end = Instant::now() + SLOW;
        let line = || {
            let left = end.saturating_duration_since(Instant::now());
            Some(slow_line(left, self.answered.elapsed()))
        };
        if screen.stopped_within(SLOW, &line).await {
            Waited::Stopped
        } else {
            Waited::Over
        }
    }
}

/// That flume is slow, and is asked again once `left` is over.
pub(super) fn slow_words(left: Duration) -> String {
    let left = left.as_secs_f64().ceil();
    format!("Flume is slow to answer; asked again in {left} s")
}

/// The last line while flume is slow, which it has been for `slow`: that it
/// is asked again once `left` is over.
pub(super) fn slow_line(left: Duration, slow: Duration) -> Live {
    Live::new(format!("{}, slow for", slow_words(left)), slow, "")
}

/// How long flume was silent when a waiting ends, in words.
pub(super) fn silence() -> String {
    format!("flume gave no answer for {} minutes", SILENT.as_secs() / 60)
}

/// The time from `began` to `now` as a person reads it.
fn length(began: OffsetDateTime, now: OffsetDateTime) -> String {
    let seconds = (now - began).whole_seconds().max(0);
    let (minutes, hours) = (seconds / 60, seconds / 3600);
    if hours > 0 {
        format!("{hours}h {}m", minutes % 60)
    } else if minutes > 0 {
        format!("{minutes}m {}s", seconds % 60)
    } else {
        format!("{seconds}s")
    }
}

/// How long the look after one waits: [`SOON`] where something changed,
/// and else twice as long as the last, up to [`LATE`].
pub(super) fn next_look(last: Duration, changed: bool) -> Duration {
    if changed {
        SOON
    } else {
        (last * 2).min(LATE)
    }
}

/// What changed of a unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum What {
    Started,
    /// Its place works at a stage.
    Stage,
    /// Its agent made a commit.
    Wrote,
    /// More of its tasks are done.
    Tasks,
    /// Its agent delivered its stage.
    Done,
    /// The merge of a bolt was asked for.
    MergeRequested,
    /// The ask for the merge of a bolt was taken back.
    MergeCanceled,
    UnderTest,
    /// The merge queue did not land it, in its words.
    SentBack,
    Landed,
    Dropped,
    /// It waits for the person, and `command` answers it.
    Waits,
    /// flume did not start it.
    NotStarted,
    /// Its start or its end is in flume's store and not in the plan.
    NotRecorded,
    /// flume, or a store, refused to say how it stands. Nothing of it is
    /// lost.
    NotRead,
    /// Its place is still to be ended.
    NotEnded,
    /// The launches go without what the person named for them.
    NotGiven,
    /// flume gave no answer in time, and is asked again.
    Slow,
}

/// What a launch gave an agent, as a record says it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GivenOf {
    /// Whether it was given the unit's words.
    pub words: bool,
    /// The claims, each `<name>@<version>`.
    pub claims: Vec<String>,
}

/// How many of a unit's tasks are done.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tally {
    pub done: usize,
    pub total: usize,
}

/// One change of a unit or a bolt of the plan, or of a planning run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    #[serde(default)]
    pub repository: String,
    #[serde(default)]
    pub unit: String,
    pub change: What,
    pub stage: Option<String>,
    pub words: Option<String>,
    pub branch: Option<String>,
    pub commit: Option<String>,
    /// The command that answers it.
    pub command: Option<String>,
    /// The program of the agent that the record is of.
    pub agent: Option<String>,
    pub given: Option<GivenOf>,
    /// The first line of the agent's commit.
    pub subject: Option<String>,
    pub tasks: Option<Tally>,
    /// How many commits the agent made at its stage.
    pub commits: Option<usize>,
    /// When the agent began its stage, and when it had delivered it.
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    /// When a slow flume is asked again.
    pub asks_again_at: Option<String>,
}

impl Change {
    pub(crate) fn of(repository: &str, unit: &str, change: What) -> Change {
        Change {
            repository: repository.to_owned(),
            unit: unit.to_owned(),
            change,
            stage: None,
            words: None,
            branch: None,
            commit: None,
            command: None,
            agent: None,
            given: None,
            subject: None,
            tasks: None,
            commits: None,
            started_at: None,
            finished_at: None,
            asks_again_at: None,
        }
    }

    pub(super) fn with_words(self, words: impl Into<String>) -> Change {
        Change {
            words: Some(words.into()),
            ..self
        }
    }

    /// The change as a record for a person, and as its JSON.
    pub fn answer(&self) -> Answer {
        Answer::new(self.page(), json!(self))
    }

    /// The change as a record, which begins with one word of what happened,
    /// the same in each look, then the unit, the words and, last, the
    /// command that answers it.
    fn page(&self) -> Page {
        let stage = self.stage.as_deref();
        if self.change == What::Slow {
            // It is of no unit.
            return pages::plain(self.words.as_deref().unwrap_or_default());
        }
        let word = match self.change {
            What::Started => "started",
            What::Stage | What::Wrote | What::Tasks | What::Done => stage.unwrap_or("works"),
            What::MergeRequested => "merging",
            What::MergeCanceled => "taken back",
            What::UnderTest => "checks",
            What::SentBack => "sent back",
            What::Landed => "landed",
            What::Dropped => "dropped",
            What::Waits => "waits",
            What::NotStarted => "not started",
            What::NotRecorded => "not recorded",
            What::NotRead => "not read",
            What::NotEnded => "not ended",
            What::NotGiven => "not given",
            What::Slow => "slow",
        };
        let mut text = columns(word, &self.unit);
        let branch = self.branch.as_deref().unwrap_or_default();
        match (self.change, &self.commit) {
            (What::Started, _) if !branch.is_empty() => text.push_str(&format!("  from {branch}")),
            (What::Landed, Some(commit)) => {
                let short = commit.get(..7).unwrap_or(commit);
                text.push_str(&format!("  {short} on {branch}"));
            }
            _ => {}
        }
        if let (What::Waits, Some(stage)) = (self.change, stage) {
            text.push_str(&format!("  at {stage}"));
        }
        if let Some(words) = &self.words {
            let words: Vec<&str> = words.split_whitespace().collect();
            text.push_str(&format!("  {}", words.join(" ")));
        }
        match &self.command {
            Some(command) => pages::one(pages::command(&format!("{text}: "), command)),
            None => pages::one(Words::new(Weight::Plain, text)),
        }
    }
}

/// The record that launches go without the priority `priority` that the
/// person named, because of `words`.
pub(super) fn not_given(priority: i64, words: &str) -> Change {
    Change::of("", &format!("priority {priority}"), What::NotGiven).with_words(words)
}

/// The first two columns of a line: `word`, and the name of its unit.
fn columns(word: &str, unit: &str) -> String {
    format!("{word:<9} {unit}")
}

/// What the agents of a place were given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Given {
    /// Whether each agent plans for the claims. Else the first agent alone
    /// was given them, with the unit's words, to make them hold.
    pub plans: bool,
    /// The claims, each `<name>@<version>`.
    pub claims: Vec<String>,
}

/// A place that a person follows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Followed {
    pub repository: String,
    /// The name that its lines give.
    pub name: String,
    /// The place as flume's commands name it.
    pub place: String,
    /// Its id in flume's store.
    pub id: Option<String>,
    /// The folder of its repository.
    pub folder: PathBuf,
    /// What its agents were given, or none for a bolt and a fix.
    pub given: Option<Given>,
}

impl Followed {
    fn change(&self, change: What) -> Change {
        Change::of(&self.repository, &self.name, change)
    }

    /// The place of `fix`, which flume launched for this one, a bolt's.
    pub(super) fn fix(&self, fix: &Fix) -> Followed {
        Followed {
            name: format!("fix/{}", fix.name),
            place: fix.place.clone(),
            id: None,
            given: None,
            ..self.clone()
        }
    }

    /// The command `flume <act> <place> <more>` in the unit's repository.
    pub(super) fn flume(&self, act: &str, more: &str) -> String {
        let space = if more.is_empty() { "" } else { " " };
        let (place, folder) = (quoted(self.place.as_ref()), quoted(&self.folder));
        format!("flume {act} {place}{space}{more} --repository {folder}")
    }
}

/// `path` as a shell reads it back in one word.
pub(super) fn quoted(path: &Path) -> String {
    let path = path.to_string_lossy();
    let plain = |c: char| c.is_ascii_alphanumeric() || "/._-+@%".contains(c);
    if path.chars().all(plain) {
        path.into_owned()
    } else {
        format!("'{}'", path.replace('\'', r"'\''"))
    }
}

/// What was last said of a unit, so that each change is said once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Told {
    /// Whether this follow launched the place or looked at it before, so
    /// that it sees each stage that begins now.
    is_watched: bool,
    /// Each start of a stage that a look found, with the moment of the
    /// first look that did, or none where the stage can be older.
    found: BTreeMap<(String, u32), Option<OffsetDateTime>>,
    stage: Option<AtStage>,
    /// Commits of an ended stage that the clone did not give.
    owed: Vec<Owed>,
    /// How many of its tasks were last found done.
    tasks: Option<usize>,
    /// What its agent does now, for the last line.
    doing: Option<Doing>,
    queued: Option<(String, Queued)>,
    waits: Option<Change>,
    /// Why the unit could not be read or landed.
    failed: Option<String>,
}

/// One start of a stage, as it was said.
#[derive(Clone, Debug, PartialEq, Eq)]
struct AtStage {
    /// The stage's session, with the number of its start.
    start: (String, u32),
    /// The agent's program, or none where Rollway itself works.
    agent: Option<String>,
    began: Option<OffsetDateTime>,
    /// The head at the start, or none where nobody saw it.
    first: Option<String>,
    /// How far the branch's commits were said.
    reached: Reached,
    /// How many of them are the stage's, or none where one can be missing.
    commits: Option<usize>,
    /// Whether its end was said.
    is_over: bool,
}

/// How far the commits of a branch were said.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Reached {
    /// Nobody knows, so nothing says which commits are new.
    Unknown,
    /// None was said past the branch that the place was cut from.
    Base,
    /// Each up to this head.
    Head(String),
}

impl Reached {
    /// The commits from here to `head`, or none where there are none to ask
    /// for.
    fn to(&self, head: Option<&str>) -> Option<Span> {
        let from = match self {
            Reached::Unknown => return None,
            Reached::Base => None,
            Reached::Head(from) if Some(&**from) == head => return None,
            Reached::Head(from) => Some(from.clone()),
        };
        Some(Span {
            from,
            head: head?.to_owned(),
        })
    }
}

/// Commits of the ended stage `stage` that are still to be said.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Owed {
    stage: AtStage,
    span: Span,
}

/// What an agent does while nothing new comes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Doing {
    pub unit: String,
    pub stage: String,
    pub began: Option<OffsetDateTime>,
    /// What it waits for that it started, or none where it works.
    pub waits: Option<OwnTask>,
}

/// The commits that the clone gives of a span.
pub type Written = (Span, Vec<Commit>);

/// Where `place` works now, and how the stage last told of ended.
struct Turn {
    /// The stage that was told of, and the head that it reached.
    left: Option<(AtStage, Option<String>)>,
    /// Whether that stage delivered.
    is_delivered: bool,
    /// Whether it delivered at a later start, which no look found at work.
    is_later: bool,
    /// The start that works and was not told of, with how far the commits
    /// before it go.
    next: Option<(Work, Reached)>,
}

/// The work at one start of a stage.
struct Work {
    start: (String, u32),
    /// The agent's program, or none where Rollway itself works.
    agent: Option<String>,
    /// Whether it is the first start of the place's first stage.
    is_first: bool,
}

fn turn(told: &Told, unit: &Followed, place: &Place) -> Turn {
    let works = works(place);
    let left = told.stage.as_ref().filter(|stage| !stage.is_over);
    let of = left.and_then(|left| {
        let mut stages = place.stages.iter();
        stages.find(|stage| stage.name == left.start.0)
    });
    let is_again = works.as_ref().zip(left).is_some_and(|(works, left)| {
        works.start.0 == left.start.0 && works.start.1 != left.start.1
    });
    let left = left.filter(|left| left.agent.is_some()).map(|left| {
        let is_current = place.current.as_ref() == Some(&left.start.0);
        let end = of.and_then(|stage| stage.end.as_ref()?.head.clone());
        let is_at_it = works
            .as_ref()
            .is_some_and(|works| works.start == left.start);
        let head = match (is_again, is_at_it) {
            // What it wrote before is the next start's to say.
            (true, _) => None,
            (_, true) => place.head.clone(),
            _ => end.or_else(|| place.head.clone().filter(|_| is_current)),
        };
        (left.clone(), head)
    });
    let is_told = |works: &Work| {
        let told = told.stage.as_ref();
        told.is_some_and(|told| told.start == works.start)
    };
    let waits = waits(unit, place).is_some();
    let next = works.filter(|works| !waits && !is_told(works));
    let next = next.map(|works| {
        let reached = before(told, place, &works);
        (works, reached)
    });
    Turn {
        is_later: left
            .as_ref()
            .zip(of)
            .is_some_and(|((left, _), stage)| stage.starts > left.start.1),
        is_delivered: left.is_some() && of.is_some_and(|stage| stage.state == "delivered"),
        left,
        next,
    }
}

/// How far the branch's commits go that are older than the start `works`:
/// those of the stage before it, and at a later start those that were said.
fn before(told: &Told, place: &Place, works: &Work) -> Reached {
    if works.is_first {
        return Reached::Base;
    }
    if works.start.1 > 1 {
        let told = told.stage.as_ref();
        let told = told.filter(|told| told.start.0 == works.start.0);
        return told.map_or(Reached::Unknown, |told| told.reached.clone());
    }
    let at = place
        .stages
        .iter()
        .position(|each| each.name == works.start.0);
    let before = at.and_then(|at| place.stages.get(at.checked_sub(1)?));
    let head = before.and_then(|stage| stage.end.as_ref()?.head.clone());
    head.map_or(Reached::Unknown, Reached::Head)
}

/// The commits that [`changes`] needs to say what `place` makes of what was
/// `told`.
pub fn spans(told: &Told, unit: &Followed, place: &Place) -> Vec<Span> {
    let turn = turn(told, unit, place);
    let mut spans: Vec<Span> = told.owed.iter().map(|owed| owed.span.clone()).collect();
    if let Some((left, head)) = &turn.left {
        spans.extend(left.reached.to(head.as_deref()));
    }
    if let Some((works, reached)) = &turn.next {
        if works.agent.is_some() {
            spans.extend(reached.to(place.head.as_deref()));
        }
    }
    spans
}

/// The changes that `place`, the place of `unit` as flume gives it at the
/// moment `now`, makes to what was `told` of it, with the commits `written`
/// that the clone gave of the [`spans`]. One that it did not give is asked
/// for again at the next look.
pub fn changes(
    told: &mut Told,
    unit: &Followed,
    place: &Place,
    written: &[Written],
    now: OffsetDateTime,
) -> Vec<Change> {
    let mut said = Vec::new();
    let waits = waits(unit, place);
    find(told, place, waits.is_some(), now);
    let turn = turn(told, unit, place);
    told.owed.retain(|owed| {
        let given = given(written, &owed.span);
        said.extend(
            given
                .into_iter()
                .flatten()
                .map(|commit| owed.stage.wrote(unit, commit)),
        );
        given.is_none()
    });
    let is_left = turn.is_delivered || turn.next.is_some();
    if let Some((mut left, head)) = turn.left {
        let span = left.reached.to(head.as_deref());
        said.extend(left.take(unit, head.as_deref(), span.as_ref(), written));
        if turn.is_delivered {
            if turn.is_later {
                (left.began, left.commits) = (None, None);
            }
            said.extend(tasks(told, unit, place, &left));
            said.push(left.done(unit, head.as_deref(), now));
            left.is_over = true;
        }
        let owed = left.reached.to(head.as_deref()).filter(|_| is_left);
        told.owed.extend(owed.map(|span| Owed {
            stage: left.clone(),
            span,
        }));
        told.stage = Some(left);
    }
    if let Some((works, reached)) = turn.next {
        let is_seen = told.found.get(&works.start).copied().flatten();
        let mut stage = AtStage {
            began: place.began().or(is_seen),
            first: match &reached {
                Reached::Head(head) => Some(head.clone()),
                _ => None,
            },
            commits: (reached != Reached::Unknown).then_some(0),
            start: works.start,
            agent: works.agent,
            reached,
            is_over: false,
        };
        said.push(stage.begins(unit, works.is_first, is_seen.is_some()));
        if stage.agent.is_some() {
            let head = place.head.as_deref();
            let span = stage.reached.to(head);
            let is_from_base = stage.reached == Reached::Base;
            said.extend(stage.take(unit, head, span.as_ref(), written));
            if is_from_base && is_seen.is_some() && stage.commits == Some(0) {
                // Nothing was written before the look that saw it begin.
                stage.first = head.map(str::to_owned);
            }
        }
        told.stage = Some(stage);
    }
    let works = works(place).filter(|_| waits.is_none());
    let at = told.stage.clone().filter(|stage| {
        stage.agent.is_some() && works.is_some_and(|works| works.start == stage.start)
    });
    if let Some(stage) = &at {
        said.extend(tasks(told, unit, place, stage));
    }
    told.doing = at.map(|stage| doing(unit, place, &stage));
    let queued = place.submission.as_ref().and_then(|given| given.queued());
    let queued = queued.map(|(id, state)| (id.to_owned(), state));
    if queued != told.queued {
        match &queued {
            Some((_, Queued::UnderTest)) => {
                said.push(unit.change(What::UnderTest).with_words("Sluice tests it"));
            }
            Some((_, Queued::Failed(words))) => {
                said.push(unit.change(What::SentBack).with_words(words));
            }
            _ => {}
        }
        told.queued = queued;
    }
    if waits != told.waits {
        said.extend(waits.clone());
        told.waits = waits;
    }
    said
}

/// Keeps the moment `now` for each start of a stage that no look found
/// before. An agent that waits for a person to start it has not begun.
fn find(told: &mut Told, place: &Place, waits: bool, now: OffsetDateTime) {
    for stage in &place.stages {
        let is_current = place.current.as_ref() == Some(&stage.name);
        if waits && is_current && stage.state == "starting" {
            continue;
        }
        let start = (stage.name.clone(), stage.starts);
        let moment = told.is_watched.then_some(now);
        told.found.entry(start).or_insert(moment);
    }
    told.is_watched = true;
}

/// The commits that `written` holds of `span`, or none where the clone did
/// not give them.
fn given<'a>(written: &'a [Written], span: &Span) -> Option<&'a [Commit]> {
    let of = written.iter().find(|(each, _)| each == span);
    of.map(|(_, commits)| &commits[..])
}

/// How many of the tasks of `place` are done, said at `stage` where the
/// number changed and is not 0.
fn tasks(told: &mut Told, unit: &Followed, place: &Place, stage: &AtStage) -> Option<Change> {
    let tally = Tally {
        done: place.tasks.iter().filter(|task| task.ticked).count(),
        total: place.tasks.len(),
    };
    let is_new = told.tasks.replace(tally.done) != Some(tally.done);
    (is_new && tally.done > 0).then(|| Change {
        tasks: Some(tally),
        ..stage
            .change(unit, What::Tasks)
            .with_words(format!("{} of {} tasks done", tally.done, tally.total))
    })
}

/// What the agent at `stage` does now, by the status `place`.
fn doing(unit: &Followed, place: &Place, stage: &AtStage) -> Doing {
    let agent = place.agent.as_ref();
    let waits = agent
        .filter(|agent| agent.waits_for_its_own())
        .map(|agent| {
            // An older one is often a listener that the agent leaves on.
            let newest = agent.own_tasks.iter().max_by_key(|task| task.since);
            newest.cloned().unwrap_or_default()
        });
    Doing {
        unit: unit.name.clone(),
        stage: stage_name(&stage.start.0).to_owned(),
        began: stage.began,
        waits,
    }
}

/// The last line of a terminal while the agents `doing` work, or none where
/// none does: that of the one at work longest, and how many more there are.
/// Where nobody knows since when that one works, it says for how long this
/// command has `watched`.
pub(super) fn last_line<'a>(
    doing: impl Iterator<Item = &'a Doing>,
    now: OffsetDateTime,
    watched: Duration,
) -> Option<Live> {
    let since = |began: OffsetDateTime| Duration::try_from(now - began).unwrap_or_default();
    let mut doing: Vec<&Doing> = doing.collect();
    doing.sort_by_key(|each| (each.began.is_none(), each.began));
    let (first, more) = doing.split_first()?;
    let who = format!("{} {}:", first.stage, first.unit);
    let more = match more.len() {
        0 => String::new(),
        1 => ", and 1 more agent runs".to_owned(),
        more => format!(", and {more} more agents run"),
    };
    Some(match (&first.waits, first.began) {
        (Some(own), _) => {
            let what = own.description.iter();
            let what: String = what.map(|what| format!(": {what}")).collect();
            let waits = format!("{who} waits for what it started");
            match own.since {
                Some(began) => Live::new(waits, since(began), format!(" ago{what}{more}")),
                None => Live::new(format!("{waits}{what}, watched for"), watched, more),
            }
        }
        (None, Some(began)) => Live::new(format!("{who} at work for"), since(began), more),
        (None, None) => Live::new(format!("{who} at work, watched for"), watched, more),
    })
}

impl Told {
    /// The last line of a terminal while the agent of this unit alone
    /// works.
    pub(super) fn last_line(&self, now: OffsetDateTime, watched: Duration) -> Option<Live> {
        last_line(self.doing.iter(), now, watched)
    }
}

impl AtStage {
    fn change(&self, unit: &Followed, change: What) -> Change {
        Change {
            stage: Some(stage_name(&self.start.0).to_owned()),
            agent: self.agent.clone(),
            ..unit.change(change)
        }
    }

    /// What a person calls who works at it.
    fn name(&self) -> &str {
        match self.agent.as_deref() {
            None => "Rollway",
            Some("claude") => "a Claude",
            Some(program) => program,
        }
    }

    /// The record of its start. `is_first` holds for the first start of the
    /// place's first stage, which the launch's brief goes to, and `is_seen`
    /// where this follow saw it begin.
    fn begins(&self, unit: &Followed, is_first: bool, is_seen: bool) -> Change {
        let given = unit.given.as_ref().filter(|_| self.agent.is_some());
        let given = given.filter(|given| given.plans || is_first);
        let does = match given {
            Some(given) if given.plans => "plans",
            _ if self.agent.is_none() => "works",
            _ if self.start.1 > 1 => "works again",
            _ if is_seen => "begins",
            _ => "works",
        };
        let mut words = format!("{} {does}", self.name());
        if let Some(given) = given {
            let rules = rules(&given.claims);
            words.push_str(&match (given.plans, rules) {
                (true, None) => String::new(),
                (true, Some(rules)) => format!(", with the {rules}"),
                (false, None) => ", with the unit's words".to_owned(),
                (false, Some(rules)) => format!(", with the unit's words and the {rules}"),
            });
        }
        Change {
            given: given.map(|given| GivenOf {
                words: !given.plans,
                claims: given.claims.clone(),
            }),
            started_at: self.began.filter(|_| self.agent.is_some()).map(moment),
            ..self.change(unit, What::Stage).with_words(words)
        }
    }

    fn wrote(&self, unit: &Followed, commit: &Commit) -> Change {
        Change {
            subject: Some(commit.subject.clone()),
            commit: Some(commit.hash.clone()),
            ..self.change(unit, What::Wrote).with_words(format!(
                "{} wrote: {}",
                self.name(),
                commit.subject
            ))
        }
    }

    /// Takes the commits that `written` gives of `span`, the ones up to the
    /// head that it asks for, and says each. With no span there are none, or
    /// nobody knows them, and then they count from `head` on.
    fn take(
        &mut self,
        unit: &Followed,
        head: Option<&str>,
        span: Option<&Span>,
        written: &[Written],
    ) -> Vec<Change> {
        let Some(span) = span else {
            if let (Reached::Unknown, Some(head)) = (&self.reached, head) {
                self.reached = Reached::Head(head.to_owned());
            }
            return Vec::new();
        };
        let Some(commits) = given(written, span) else {
            return Vec::new();
        };
        // Past an earlier head, no commit means a merge or a landing, which
        // can hide commits of the agent's.
        self.commits = match self.commits {
            _ if commits.is_empty() && span.from.is_some() => None,
            count => count.map(|count| count + commits.len()),
        };
        self.reached = Reached::Head(span.head.clone());
        commits.iter().map(|each| self.wrote(unit, each)).collect()
    }

    /// The record of its end, delivered at `head`, which the look at the
    /// moment `now` found.
    fn done(&self, unit: &Followed, head: Option<&str>, now: OffsetDateTime) -> Change {
        let is_whole = matches!(&self.reached, Reached::Head(at) if Some(&**at) == head);
        let commits = self.commits.filter(|commits| {
            let is_still = self.first.is_some() && self.first.as_deref() == head;
            is_whole && (*commits > 0 || is_still)
        });
        let count = commits.map(|commits| match commits {
            0 => "no commit".to_owned(),
            1 => "1 commit".to_owned(),
            more => format!("{more} commits"),
        });
        let time = self.began.map(|began| format!("in {}", length(began, now)));
        let mut words = format!("{} is done", self.name());
        let more: Vec<String> = count.into_iter().chain(time).collect();
        if !more.is_empty() {
            words.push_str(&format!(", {}", more.join(" ")));
        }
        Change {
            commits,
            started_at: self.began.map(moment),
            finished_at: Some(moment(now)),
            ..self.change(unit, What::Done).with_words(words)
        }
    }
}

/// `claims` as a line names them: the first one's name and how many more,
/// or none for none.
fn rules(claims: &[String]) -> Option<String> {
    let (first, more) = claims.split_first()?;
    let name = first.split_once('@').map_or(&**first, |(name, _)| name);
    Some(match more.len() {
        0 => format!("rule {name}"),
        more => format!("rules {name} and {more} more"),
    })
}

/// The work that goes on at `place`; none where no agent and no command
/// works.
fn works(place: &Place) -> Option<Work> {
    let current = place.current.as_deref()?;
    let at = place
        .stages
        .iter()
        .position(|stage| stage.name == current)?;
    let stage = &place.stages[at];
    if !matches!(stage.state.as_str(), "starting" | "started" | "begun") {
        return None;
    }
    let program = place.agent.as_ref().map(|agent| agent.program.as_str());
    let agent = match program {
        None | Some("") => return None,
        Some("rollway") => None,
        Some(program) => Some(program.to_owned()),
    };
    Some(Work {
        start: (stage.name.clone(), stage.starts),
        agent,
        is_first: at == 0 && stage.starts <= 1,
    })
}

/// A stage's own name in its session's, `<region>.<stage>#<entry>/<session>`.
fn stage_name(session: &str) -> &str {
    let stage = session.split_once('#').map_or(session, |(stage, _)| stage);
    stage.rsplit('.').next().unwrap_or(stage)
}

/// What `place` waits for from the person, with the command that answers
/// it, or none.
pub fn waits(unit: &Followed, place: &Place) -> Option<Change> {
    if let Some(waiting) = &place.waiting_on {
        // A base place that nobody submitted waits for Rollway's own ask.
        return (!waiting.is_for_a_request()).then(|| asks(unit, waiting));
    }
    let current = place.current.as_deref()?;
    let stage = place.stages.iter().find(|stage| stage.name == current)?;
    let agent = place.agent.as_ref()?;
    let waits = stage.state == "starting" && agent.started != "yes" && agent.printed.is_some();
    // The start's own line holds the agent's whole prompt, so the command
    // reads it from flume rather than give it.
    let printed = unit.flume("status", "--json");
    waits.then(|| Change {
        stage: Some(stage_name(current).to_owned()),
        command: Some(format!(
            "sh -c \"$({printed} | jq -r '.status.places[0].agent.printed')\""
        )),
        ..unit
            .change(What::Waits)
            .with_words("no terminal of flume's opens it, so start it in one")
    })
}

/// The record of the move that `waiting` asks of the person.
fn asks(unit: &Followed, waiting: &Waiting) -> Change {
    let stage = waiting.stage.as_deref().unwrap_or_default();
    let command = match (waiting.act.as_str(), waiting.why.as_str()) {
        ("retry", _) if stage.is_empty() => unit.flume("retry", "--submission"),
        ("retry", "answer") => unit.flume(
            "retry",
            &format!("--stage {stage} --words \"<your answer>\""),
        ),
        ("retry", _) => unit.flume("retry", &format!("--stage {stage}")),
        ("done", _) => unit.flume("done", ""),
        ("decide", _) => unit.flume("answer", &format!("{stage} \"<your answer>\"")),
        // A dialog is answered in the agent's own terminal, which the
        // status names.
        _ => unit.flume("status", ""),
    };
    let words = waiting.words.clone().unwrap_or_else(|| waiting.why.clone());
    Change {
        stage: (!stage.is_empty()).then(|| stage_name(stage).to_owned()),
        command: Some(command),
        ..unit.change(What::Waits).with_words(words)
    }
}

/// Follows the plan of the host's drive to its end, as the drive's one run,
/// or watches the run that is at work.
pub async fn follow(host: &mut Host, recipient: Option<&str>, screen: &mut Screen) -> Outcome {
    has_no_cloud(host)?;
    let folder = host.store.run().map_err(Refused::Words)?;
    // Before the lock is taken, which is then in use.
    let idle = Idle::read(host).await?;
    let lock = match folder.take().await.map_err(Refused::Words)? {
        Some(lock) => {
            if let Some(idle) = idle {
                idle.tell_that_it_goes_on(host);
            }
            lock
        }
        None => match watch::beside(host, &folder, screen).await? {
            Beside::Free(lock) => lock,
            Beside::Watched(answer) => return Ok(answer),
        },
    };
    run_under(lock, &folder, host, recipient, screen).await
}

/// Follows the plan for the yes of the number `yes`, in the background: once
/// nothing else makes passes, or not at all where the run at work has read
/// the yes.
pub async fn follow_for(
    host: &mut Host,
    recipient: Option<&str>,
    yes: i64,
    screen: &mut Screen,
) -> Outcome {
    has_no_cloud(host)?;
    let folder = host.store.run().map_err(Refused::Words)?;
    let mut own: Option<Yes> = None;
    loop {
        // The lock before the file: with nothing at work a run begins,
        // whatever an earlier one wrote. One with nothing to do just ends.
        if let Some(lock) = folder.try_take().map_err(Refused::Words)? {
            return run_under(lock, &folder, host, recipient, screen).await;
        }
        if own.is_none() {
            // A store that does not read now is read at the next look.
            let store = host.store.reading(|reading| reading.first()).await.ok();
            own = store.map(|store| Yes { number: yes, store });
        }
        if own.as_ref().is_some_and(|yes| folder.is_reading(yes)) {
            return Ok(Answer::new(
                pages::plain("another run has read the yes, and does its work"),
                json!({"done": false, "next": [next_command(host, FOLLOW)]}),
            ));
        }
        if screen.stopped_within(BEGINS, &|| None).await {
            return Ok(stopped(host));
        }
    }
}

/// Makes the drive's passes while `lock` is held, with each line in the file
/// of `folder` too, and the last value before the lock is free.
async fn run_under(
    lock: Lock,
    folder: &Folder,
    host: &mut Host,
    recipient: Option<&str>,
    screen: &mut Screen,
) -> Outcome {
    screen.lines = Some(Lines::of(folder));
    let outcome = passes(host, recipient, screen).await;
    screen.keeps(&last_value(&outcome, host.store.drive().as_str()));
    screen.lines = None;
    drop(lock);
    outcome
}

/// How far a follow knows Rollway's store: how many events its log holds
/// once each that the follow wrote itself is counted, and which store it is.
struct StoreRead {
    count: u64,
    store: String,
}

impl StoreRead {
    /// Reads the store before the first pass, and says so in the run's file.
    async fn of(host: &Host, screen: &mut Screen) -> Result<StoreRead, Refused> {
        let read = StoreRead::read(host).await.map_err(Refused::Words)?;
        Ok(StoreRead::kept(read, screen))
    }

    async fn read(host: &Host) -> Result<Read, String> {
        let read = |reading: &Reading<'_>| {
            Ok(Read {
                count: reading.count()?,
                yes: reading.newest_yes()?,
                store: reading.first()?,
                at: moment((host.clock)()),
            })
        };
        host.store.reading(read).await
    }

    fn kept(read: Read, screen: &mut Screen) -> StoreRead {
        if let Some(lines) = &mut screen.lines {
            lines.read(&read);
        }
        StoreRead {
            count: read.count,
            store: read.store,
        }
    }

    /// Whether something else wrote to the store since, or began it anew,
    /// which the next pass then reads. A store that does not read is said
    /// once, and the next look reads it again.
    async fn has_moved(
        &mut self,
        host: &Host,
        screen: &mut Screen,
        told: &mut BTreeMap<String, Told>,
    ) -> bool {
        if let Some(lines) = &screen.lines {
            lines.is_at_work();
        }
        match StoreRead::read(host).await {
            Ok(read) if read.count > self.count || read.store != self.store => {
                *self = StoreRead::kept(read, screen);
                true
            }
            Ok(_) => false,
            Err(why) => {
                let name = "Rollway's store";
                let change = Change::of("", name, What::NotRead).with_words(why);
                say(
                    screen,
                    &once(told.entry(name.to_owned()).or_default(), change),
                );
                false
            }
        }
    }
}

/// Makes passes over the host's drive until nothing of the plan is left to
/// run, and says each change of a unit on `screen`. After a read that flume
/// did not answer in time it waits and asks again, and it ends where flume
/// stays silent. Where something else wrote to Rollway's store, as a yes
/// does, the next pass is made too.
async fn passes(host: &mut Host, recipient: Option<&str>, screen: &mut Screen) -> Outcome {
    let drive = host.store.drive().as_str().to_owned();
    let mut clones = Clones::default();
    let mut reads = Reads::of(host);
    let mut bolts = Bolts::default();
    bolts.looked = Some(BTreeMap::new());
    bolts.endings = Some(reads.endings());
    let mut told: BTreeMap<String, Told> = BTreeMap::new();
    let mut fixes: Vec<LiveFix> = Vec::new();
    let mut silence = Silence::new();
    let begun = Instant::now();
    let mut has_passed = false;
    let mut has_hurried = false;
    let mut wait = SOON;
    let mut store = StoreRead::of(host, screen).await?;
    loop {
        let made = match pass(host, recipient, &mut clones, &mut bolts).await {
            Ok(made) => made,
            Err(Unmade::Unread(why)) if flume::is_slow(&why) => {
                match silence.wait(screen, &host.clock).await {
                    Waited::Over => {
                        store.has_moved(host, screen, &mut told).await;
                        continue;
                    }
                    Waited::Stopped => return Ok(stopped(host)),
                    Waited::Silent => return Err(silent(host)),
                }
            }
            // What runs goes on while flume refuses, so a later pass is
            // made again as a look is.
            Err(Unmade::Unread(why)) if has_passed => {
                silence.is_broken();
                say(screen, &unread(&mut told, why));
                wait = next_look(wait, false);
                if screen.stopped_within(wait, &|| None).await {
                    return Ok(stopped(host));
                }
                store.has_moved(host, screen, &mut told).await;
                continue;
            }
            Err(unmade) => return Err(unmade.refused()),
        };
        // It answered the pass's first read.
        silence.is_answered();
        has_passed = true;
        store.count += made.pass.events;
        wait = SOON;
        for (_, bolt, change) in &made.pass.bolts {
            if matches!(change.change, What::MergeRequested | What::MergeCanceled) {
                reads.forget(bolt);
            }
        }
        say(screen, &ended(&mut fixes, &bolts));
        say(screen, &passed(&made, &mut told));
        if is_slow_pass(&made) {
            // What the pass did is not known whole, so nothing is judged by
            // it: a unit that it launched can read as left.
            match silence.wait(screen, &host.clock).await {
                Waited::Over => {
                    store.has_moved(host, screen, &mut told).await;
                    continue;
                }
                Waited::Stopped => return Ok(stopped(host)),
                Waited::Silent => return Err(silent(host)),
            }
        }
        if turned(&made, &bolts) {
            continue;
        }
        let mut cursor = made.last;
        loop {
            let units = running(&made, &bolts, &mut clones, &*host.run);
            if units.is_empty() {
                // The place of an answered planning run ends with the follow.
                while bolts.endings.as_ref().is_some_and(Endings::is_under_way) {
                    if screen.stopped_within(SOON, &|| None).await {
                        return Ok(stopped(host));
                    }
                }
                return over(host, &made, &bolts);
            }
            // What was read of a place that ended is over.
            reads.keep(|name| {
                units.iter().any(|each| each.id == name)
                    || fixes
                        .iter()
                        .any(|fix| !fix.is_over && fix.unit.place == name)
            });
            let looked = look(
                host, &units, &made, &mut told, &mut fixes, &mut reads, &mut bolts,
            )
            .await;
            if looked.is_answered {
                silence.is_answered();
            }
            say(screen, &looked.said);
            if looked.is_slow {
                silence.says(screen, &host.clock, SLOW_WORK.to_owned());
            } else if looked.is_whole {
                silence.is_broken();
            }
            // The last pass did not know that nobody asked for the merge, or
            // did not take an ask back whole, and the next one goes on: at
            // once, but no second time without a wait.
            let goes_on = looked.is_unsubmitted || looked.is_freed;
            if goes_on && !std::mem::replace(&mut has_hurried, true) {
                break;
            }
            let live = fixes.iter().filter(|fix| !fix.is_over);
            let live = live.map(|fix| &fix.unit.place);
            let ids = units.iter().map(|each| &each.id).chain(live);
            let told_of = ids.filter_map(|id| told.get(id));
            let doing: Vec<Doing> = told_of.filter_map(|told| told.doing.clone()).collect();
            if let Some(lines) = &mut screen.lines {
                lines.doing(&doing);
            }
            wait = next_look(wait, !looked.said.is_empty());
            let line = || {
                if looked.is_slow {
                    Some(Live::new(
                        format!("{SLOW_WORK}, slow for"),
                        silence.slow_for(),
                        "",
                    ))
                } else {
                    last_line(doing.iter(), (host.clock)(), begun.elapsed())
                }
            };
            if screen.stopped_within(wait, &line).await {
                return Ok(stopped(host));
            }
            has_hurried = false;
            // Before flume's store, so that the file names a yes before what
            // comes of it.
            if store.has_moved(host, screen, &mut told).await {
                break;
            }
            match flume::launches(&*host.run, &drive, cursor) {
                Ok(read) => {
                    silence.is_answered();
                    if !read.records.is_empty() {
                        bolts.places.take(&read.records);
                        break;
                    }
                    cursor = read.last;
                }
                Err(why) if flume::is_slow(&why) => match silence.wait(screen, &host.clock).await {
                    Waited::Over => {}
                    Waited::Stopped => return Ok(stopped(host)),
                    Waited::Silent => return Err(silent(host)),
                },
                // flume's host can be starting again, and the next look
                // asks it once more.
                Err(why) => {
                    silence.is_broken();
                    say(screen, &unread(&mut told, why));
                }
            }
            if goes_on {
                break;
            }
        }
    }
}

/// The refusal of a follow that flume answers nothing.
fn silent(host: &Host) -> Refused {
    Refused::Words(format!(
        "{}, so what it did since is not recorded, and nothing more of the plan starts. What runs goes on. Follow it again: {}",
        silence(),
        next_command(host, FOLLOW)
    ))
}

/// The record that flume's store was not read because of `why`, said once.
fn unread(told: &mut BTreeMap<String, Told>, why: String) -> Vec<Change> {
    let change = Change::of("", "flume's store", What::NotRead);
    once(
        told.entry(String::new()).or_default(),
        change.with_words(why),
    )
}

/// A fix of a bolt that a look found live.
struct LiveFix {
    unit: Followed,
    /// Its name in flume's store.
    name: String,
    /// The bolt's branch, which it lands on.
    base: String,
    /// Whether its end was said: the bolt's status can name it live for a
    /// moment more.
    is_over: bool,
}

/// The end of each of `fixes` that the records which `bolts` holds end,
/// said once.
fn ended(fixes: &mut [LiveFix], bolts: &Bolts) -> Vec<Change> {
    let mut said = Vec::new();
    for fix in fixes.iter_mut().filter(|fix| !fix.is_over) {
        let Some(end) = bolts
            .places
            .end_on(&fix.unit.repository, &fix.base, &fix.name)
        else {
            continue;
        };
        fix.is_over = true;
        match end.outcome.as_str() {
            "landed" => said.push(Change {
                branch: Some(fix.base.clone()),
                commit: end.commit.clone(),
                ..fix.unit.change(What::Landed)
            }),
            "dropped" => said.push(fix.unit.change(What::Dropped)),
            // The bolt's place then waits, with flume's words.
            _ => {}
        }
    }
    said
}

pub(super) fn say(screen: &mut Screen, changes: &[Change]) {
    for change in changes {
        screen.says(&change.answer());
    }
}

/// Whether `change` says only that a read of flume got no answer in time.
fn is_slow(change: &Change) -> bool {
    change.words.as_deref().is_some_and(flume::is_slow)
}

/// Whether a read of the pass `made` got no answer in time.
fn is_slow_pass(made: &Made) -> bool {
    let pass = &made.pass;
    pass.bolts.iter().any(|(_, _, change)| is_slow(change))
        || pass.not_started.iter().any(|(_, why)| flume::is_slow(why))
        || pass.unrecorded.iter().any(|each| flume::is_slow(&each.why))
}

/// `change`, where its words are not the last that failed of the unit.
fn once(told: &mut Told, change: Change) -> Vec<Change> {
    if told.failed == change.words {
        return Vec::new();
    }
    told.failed.clone_from(&change.words);
    vec![change]
}

/// The changes that a pass made, with what flume refused, said once. What
/// flume did not answer in time is no change.
fn passed(made: &Made, told: &mut BTreeMap<String, Told>) -> Vec<Change> {
    let mut said = Vec::new();
    for unit in &made.pass.launched {
        told.entry(unit.clone()).or_default().is_watched = true;
    }
    let mut bolts = made.pass.bolts.iter().peekable();
    let mut of_bolts = |moved: usize, said: &mut Vec<Change>| {
        while let Some((_, id, change)) = bolts.next_if(|(at, _, _)| *at <= moved) {
            match change.change {
                _ if is_slow(change) => {}
                What::Started | What::MergeRequested | What::MergeCanceled | What::Landed => {
                    said.push(change.clone());
                }
                _ => said.extend(once(told.entry(id.clone()).or_default(), change.clone())),
            }
        }
    };
    for (at, moved) in made.pass.moved.iter().enumerate() {
        of_bolts(at, &mut said);
        let change = match moved.state {
            UnitState::Merged => What::Landed,
            UnitState::Dropped => What::Dropped,
            _ => What::Started,
        };
        said.push(Change {
            branch: moved.branch.clone(),
            commit: moved.commit.clone(),
            ..Change::of(&moved.unit.repository, &moved.unit.name, change)
        });
    }
    of_bolts(usize::MAX, &mut said);
    let units = made.pass.not_started.iter().map(|(unit, why)| {
        let change = Change::of(&unit.repository, &unit.name, What::NotStarted);
        (&unit.unit, change, why)
    });
    let unrecorded = made.pass.unrecorded.iter().map(|each| {
        let change = Change::of(&each.unit.repository, &each.unit.name, What::NotRecorded);
        (&each.unit.unit, change, &each.why)
    });
    let answered = units.chain(unrecorded);
    for (id, change, why) in answered.filter(|(_, _, why)| !flume::is_slow(why)) {
        let change = Change {
            command: flume::unlocked(why),
            ..change.with_words(why)
        };
        said.extend(once(told.entry(id.clone()).or_default(), change));
    }
    said
}

/// Whether something is due that the pass did not try: its last read freed
/// it.
fn turned(made: &Made, bolts: &Bolts) -> bool {
    let named = |unit: &str| {
        let mut refused = made.pass.not_started.iter();
        let mut unrecorded = made.pass.unrecorded.iter();
        refused.any(|(each, _)| each.unit == unit) || unrecorded.any(|each| each.unit.unit == unit)
    };
    let standing = &made.plan.standing;
    let mut closes = bolts
        .closes(standing, &made.plan.runs.entered)
        .into_iter()
        .filter(|(bolt, _)| !bolts.refused.contains_key(&bolt.bolt));
    closes.next().is_some()
        || made.plan.due(&made.places).iter().any(|next| match next {
            Due::StartUnit(unit) => !named(unit),
            Due::StartBolt(bolt) | Due::RequestMerge(bolt) => !bolts.refused.contains_key(bolt),
            // The pass tried each, and a look finds what the merge queue
            // made of it.
            Due::CancelMerge(_) => false,
        })
}

/// A place that the loop looks at, by its unit's or its bolt's id.
struct Running {
    id: String,
    unit: Result<Followed, Change>,
}

/// The places of the plan that run: each started unit's that has not ended, and that of each
/// bolt whose merge was asked for.
fn running(made: &Made, bolts: &Bolts, clones: &mut Clones, run: &dyn Run) -> Vec<Running> {
    let mut of = |id: &str,
                  repository: &str,
                  name: String,
                  place: String,
                  at: &str,
                  given: Option<Given>| {
        let unit = match clones.folder(run, repository) {
            Ok(folder) => Ok(Followed {
                repository: repository.to_owned(),
                name,
                place,
                id: Some(at.to_owned()),
                folder,
                given,
            }),
            Err(why) => Err(Change::of(repository, &name, What::NotRead).with_words(why)),
        };
        Running {
            id: id.to_owned(),
            unit,
        }
    };
    let standing = &made.plan.standing;
    let mut running = Vec::new();
    let is_over = |id: &str| made.pass.unrecorded.iter().any(|each| each.is_end_of(id));
    for (id, started) in &made.plan.runs.started {
        // Nothing more comes of a place that ended.
        if is_over(id) {
            continue;
        }
        if let Some(unit) = standing.plan.unit(id) {
            let place = flume::place_name(&unit.kind, &unit.name);
            let name = unit.name.clone();
            let given = Given {
                plans: false,
                claims: unit.claims.clone(),
            };
            running.push(of(
                id,
                &unit.repository,
                name,
                place,
                &started.place,
                Some(given),
            ));
        }
    }
    for place in &made.places {
        let asked = matches!(
            place.stage,
            BoltStage::MergeRequested | BoltStage::MergeFailed
        );
        let bolt = standing.plan.bolt(&place.bolt).filter(|_| asked);
        let Some(bolt) = bolt else { continue };
        if let Some(at) = bolts.places.live(standing, &made.plan.runs.entered, bolt) {
            let name = flume::place_name("bolt", &bolt.name);
            running.push(of(
                &bolt.bolt,
                &bolt.repository,
                branch(&bolt.name),
                name,
                at,
                None,
            ));
        }
    }
    running
}

/// What a look found.
#[derive(Default)]
struct Looked {
    said: Vec<Change>,
    /// Whether nobody asked for the merge of a bolt that it looked at.
    is_unsubmitted: bool,
    /// Whether the next pass can go further with an ask for a merge that is
    /// due to be taken back.
    is_freed: bool,
    /// Whether flume answered a read of it.
    is_answered: bool,
    /// Whether flume is slow with a read of it.
    is_slow: bool,
    /// Whether flume answered each read of it, and none late.
    is_whole: bool,
}

/// Looks at each of `units`, and at each live fix that a bolt's names, which
/// it adds to `fixes`, by the `reads`, and gives what changed. The bolts'
/// places go to `bolts` for the next pass. It waits for none that is slow.
async fn look(
    host: &Host,
    units: &[Running],
    made: &Made,
    told: &mut BTreeMap<String, Told>,
    fixes: &mut Vec<LiveFix>,
    reads: &mut Reads,
    bolts: &mut Bolts,
) -> Looked {
    let mut looked = Looked {
        is_whole: true,
        ..Looked::default()
    };
    let due = made.plan.due(&made.places);
    for Running { id, unit } in units {
        let unit = match unit {
            Ok(unit) => unit,
            Err(change) if is_slow(change) => {
                (looked.is_slow, looked.is_whole) = (true, false);
                continue;
            }
            Err(change) => {
                let told = told.entry(id.clone()).or_default();
                looked.said.extend(once(told, change.clone()));
                continue;
            }
        };
        let told_of = told.entry(id.clone()).or_default();
        let is_watched = told_of.is_watched;
        let ask = made.plan.runs.merge_asks.get(id);
        if let Some(place) = read(host, id, unit, ask, told_of, reads, &mut looked).await {
            looked.is_unsubmitted |= is_unasked(&place, ask);
            looked.is_freed |=
                due.contains(&Due::CancelMerge(id.clone())) && bolts.is_freed(id, &place, ask);
            if let (Some(bolts), None) = (&mut bolts.looked, &unit.given) {
                bolts.insert(id.clone(), place);
            }
        }
        // While a read of the bolt is under way, the fixes that the last one
        // named go on.
        let named = reads.last(id).map_or(&[][..], |place| &place.fixes);
        let live = named.iter().filter(|fix| fix.ended == "live");
        let live: Vec<Fix> = live.cloned().collect();
        for fix in &live {
            let of_fix = unit.fix(fix);
            // A fix that no earlier look at its bolt found began since.
            let told = told.entry(fix.place.clone()).or_insert_with(|| Told {
                is_watched,
                ..Told::default()
            });
            read(host, &fix.place, &of_fix, None, told, reads, &mut looked).await;
            if !fixes.iter().any(|each| each.unit == of_fix) {
                fixes.push(LiveFix {
                    unit: of_fix,
                    name: fix.name.clone(),
                    base: unit.name.clone(),
                    is_over: false,
                });
            }
        }
    }
    looked
}

/// Looks at `unit`, named `name` in the `reads`, and adds to `looked` what
/// changed; none where flume gives no place of it, or none yet. `ask`
/// is the newest ask for the merge of a bolt.
async fn read(
    host: &Host,
    name: &str,
    unit: &Followed,
    ask: Option<&MergeAsk>,
    told: &mut Told,
    reads: &mut Reads,
    looked: &mut Looked,
) -> Option<Place> {
    let place = match reads.look(name, unit).await {
        Found::Place { place, is_late } => {
            looked.is_whole &= !is_late;
            place
        }
        Found::Refused(why) => {
            looked.is_answered = true;
            let change = unit.change(What::NotRead).with_words(why);
            looked.said.extend(once(told, change));
            return None;
        }
        Found::Nothing => {
            looked.is_whole = false;
            return None;
        }
        Found::Slow => {
            (looked.is_slow, looked.is_whole) = (true, false);
            return None;
        }
    };
    looked.is_answered = true;
    let is_another =
        |place: &Place| unit.id.is_some() && place.store_id.is_some() && place.store_id != unit.id;
    // Where it is none, its end is the next record of flume's store.
    let place = place.filter(|place| !is_another(place));
    let place = place.map(|place| as_told(*place, ask));
    match &place {
        Some(place) => looked.said.extend(changed(host, unit, told, place)),
        None => told.doing = None,
    }
    place
}

/// What `place`, the place of `unit` as flume gives it now, changes of what
/// was `told` of it, with the new commits that the host's clone gives.
pub(super) fn changed(host: &Host, unit: &Followed, told: &mut Told, place: &Place) -> Vec<Change> {
    let base = place.base.as_deref();
    let written = spans(told, unit, place).into_iter().filter_map(|span| {
        let commits = commits::new(&*host.run, &unit.folder, base?, &span)?;
        Some((span, commits))
    });
    let written: Vec<Written> = written.collect();
    changes(told, unit, place, &written, (host.clock)())
}

/// The answer once nothing of the plan runs: that nothing is left, or,
/// refused, each unit that is and why it does not run.
fn over(host: &Host, made: &Made, bolts: &Bolts) -> Outcome {
    let standing = &made.plan.standing;
    let ended = made.pass.unrecorded.iter();
    let ended = ended.filter(|each| each.is_end_of(&each.unit.unit));
    let mut left: Vec<String> = ended
        .map(|each| format!("{}: {}", each.unit.name, each.why))
        .collect();
    let queued = |unit: &&Unit| unit.state == UnitState::Queued;
    for unit in standing.plan.units.iter().filter(queued) {
        let refused = made.pass.not_started.iter();
        let refused = refused.map(|(each, why)| (&each.unit, why));
        let unrecorded = made.pass.unrecorded.iter();
        let unrecorded = unrecorded.map(|each| (&each.unit.unit, &each.why));
        let why = refused.chain(unrecorded).find(|(id, _)| **id == unit.id);
        let bolt = unit.bolt.as_deref().and_then(|id| standing.plan.bolt(id));
        let why = match why {
            Some((_, why)) => why.clone(),
            None if bolt.is_some_and(|bolt| bolt.held) => "its bolt is held".to_owned(),
            None if bolt.is_some_and(|bolt| bolts.refused.contains_key(&bolt.bolt)) => {
                "its bolt does not go on".to_owned()
            }
            None => {
                let merged = |id: &&String| {
                    let unit = standing.plan.unit(id);
                    unit.is_none_or(|unit| unit.state != UnitState::Merged)
                };
                let waits = unit.waits.iter().filter(merged);
                let waits: Vec<String> = waits.map(|id| name_in(&standing.plan, id)).collect();
                format!("it waits for {}", waits.join(", "))
            }
        };
        left.push(format!("{}: {why}", unit.name));
    }
    let mut of_bolt = |change: &Change| {
        let command = change
            .command
            .as_deref()
            .map(|command| format!(": {command}"));
        left.push(format!(
            "{}: {}{}",
            change.unit,
            change.words.as_deref().unwrap_or_default(),
            command.unwrap_or_default()
        ));
    };
    bolts.refused.values().for_each(&mut of_bolt);
    for place in &made.places {
        let bolt = standing.plan.bolt(&place.bolt);
        if let Some(bolt) = bolt.filter(|bolt| waits_for_approval(&standing.plan, bolt, place)) {
            let head = place.head_commit.as_deref();
            let refused = &made.plan.runs.refused_approvals;
            let is_refused = refused.contains_key(&bolt.bolt);
            of_bolt(&approval_awaited(host, bolt, head, is_refused));
        }
    }
    let held = |bolt: &&Bolt| bolt.is_open() && bolt.held;
    for bolt in standing.plan.bolts.iter().filter(held) {
        let words = "it is held, so nothing of it starts or lands until a member releases it";
        of_bolt(&change_of(bolt, What::Waits).with_words(words));
    }
    if left.is_empty() {
        let mut waiting = standing.proposals.iter();
        let waits = waiting.any(|proposal| proposal.waits());
        return Ok(done(waits.then(|| next_command(host, WAITING))));
    }
    Err(Refused::Words(format!(
        "nothing of the plan runs, and this is left:\n  {}\nonce that is mended, go on with: {}",
        left.join("\n  "),
        next_command(host, FOLLOW)
    )))
}

/// The answer that nothing is left, with the command `next` where a proposal
/// waits.
fn done(next: Option<String>) -> Answer {
    let done = "done: nothing of the plan is left to run";
    match next {
        None => Answer::new(pages::plain(done), json!({"done": true})),
        Some(next) => {
            let done = format!("{done}, and a proposal waits for your answer: ");
            let page = pages::one(pages::command(&done, &next));
            Answer::new(page, json!({"done": true, "next": [next]}))
        }
    }
}

/// The outcome of a run whose last value is `value`, as [`last_value`]
/// gives it.
pub(super) fn outcome_of(host: &Host, value: &Value) -> Outcome {
    if let Some(error) = value.get("error") {
        return Err(refused_of(error));
    }
    let next = value["next"][0].as_str().map(str::to_owned);
    let answer = match value["done"].as_bool() {
        Some(true) => done(next),
        _ => stopped(host),
    };
    Ok(Answer {
        json: value.clone(),
        ..answer
    })
}

/// The answer to a person who stopped the waiting.
fn stopped(host: &Host) -> Answer {
    let next = next_command(host, FOLLOW);
    let words = "stopped following: what runs goes on. Follow it again: ";
    Answer::new(
        pages::one(pages::command(words, &next)),
        json!({"done": false, "next": [next]}),
    )
}

/// A flume of the tests that goes on as its places do: it keeps its
/// launches, and gives each place's status by the steps that a test names.
#[cfg(test)]
pub(super) mod world {
    use std::io;
    use std::ops::Range;
    use std::os::unix::process::ExitStatusExt as _;
    use std::process::ExitStatus;
    use std::sync::{Arc, Mutex};

    use weir_bounded::{Halt, Stopped};
    use weir_resident::children::{Call, Ended};

    use super::*;
    use crate::commands::support::{self, record, ROLLWAY};

    /// The first fix of the bolt `the-bolt`, as the bolt's status names it.
    pub(in crate::commands) const FIX: &str = "/places/fix--the-bolt-1";

    /// What the next look at a place finds.
    #[derive(Clone)]
    pub(in crate::commands) enum Step {
        /// The place stands so.
        Is(Value),
        /// It landed at this commit.
        Lands(&'static str),
        Drops,
        /// It ended done, which is no unit's end.
        Done,
        /// It ended before this look.
        Gone,
        /// flume launches the first fix of the bolt `the-bolt`, whose place
        /// stands so.
        Fixes(Value),
        /// flume gives no answer to this look in time.
        Slow,
        /// Before the merge of a bolt's place is asked for, flume refuses
        /// the look with these words, or gives a place that waits on
        /// nothing.
        Unasked(Option<&'static str>),
    }

    #[derive(Default)]
    pub(in crate::commands) struct State {
        /// flume's records, whose numbers go up from 1.
        pub(in crate::commands) records: Vec<Value>,
        /// The bolts' places whose merge was asked for. One that was not
        /// says so, and goes by its steps from the ask on.
        asked: Vec<String>,
        /// The steps that each place has left, the last of which stays.
        steps: BTreeMap<String, Vec<Step>>,
        /// The steps of the bolt `the-bolt` once sluice withdrew it.
        pub(in crate::commands) withdrawn: Vec<Step>,
        /// The commit at which the bolt `the-bolt` lands before sluice is
        /// asked to withdraw it, or none.
        pub(in crate::commands) landed: Option<&'static str>,
        /// The steps of a place from the next ask for its merge on, where
        /// there are any.
        pub(in crate::commands) again: Vec<Step>,
        /// Each call's words.
        pub(in crate::commands) calls: Vec<Vec<String>>,
        /// The repository that flume gives of a launch, or none.
        pub(in crate::commands) no_repository: bool,
        /// Whether flume finds nobody to answer a launch.
        pub(in crate::commands) nobody: bool,
        /// Whether flume takes no priority.
        pub(in crate::commands) no_priority: bool,
        /// Whether no lock records Rollway's kinds.
        pub(in crate::commands) unlocked: bool,
        /// A kind that flume does not know.
        pub(in crate::commands) unknown: Option<&'static str>,
        /// The read of the records that flume does not answer, by its
        /// number from 1.
        pub(in crate::commands) slow: Option<usize>,
        /// The calls that are stopped at their limit: what they ask, as
        /// `status`, and which of them, by their numbers from 1.
        pub(in crate::commands) stops: Vec<(&'static str, Range<usize>)>,
        /// How long flume takes for a place's whole status, and for its one
        /// line, where it takes any time. A call with a shorter limit is
        /// stopped.
        pub(in crate::commands) takes: Option<Duration>,
        pub(in crate::commands) line_takes: Option<Duration>,
        /// The status of each place whose line was given and whose status was
        /// not since.
        lined: BTreeMap<String, Value>,
        /// The head of the branch of each place, where its status gave one.
        heads: BTreeMap<String, String>,
        /// The commits of each branch in the clone, by hash and subject,
        /// the oldest first, past a base whose commit is `base`.
        pub(in crate::commands) branch: Vec<(&'static str, &'static str)>,
    }

    /// The words by which [`State::answers`] says that a call was stopped.
    const STOPPED: &str = "stopped at its limit";

    /// The commits of `branch` up to `head` and past each of `not`.
    pub(in crate::commands) fn between(
        branch: &[(&str, &str)],
        not: &[&str],
        head: &str,
    ) -> Vec<Commit> {
        let at = |hash: &str| branch.iter().position(|each| each.0 == hash);
        let from = not.iter().filter_map(|hash| at(hash)).max();
        let from = from.map_or(0, |at| at + 1);
        let to = at(head).map_or(0, |at| at + 1);
        let commits = branch.get(from..to).unwrap_or_default().iter();
        let commits = commits.map(|(hash, subject)| Commit {
            hash: (*hash).to_owned(),
            subject: (*subject).to_owned(),
        });
        commits.collect()
    }

    #[derive(Clone, Default)]
    pub(in crate::commands) struct World(pub(in crate::commands) Arc<Mutex<State>>);

    impl World {
        /// The place `place`, `<kind>--<name>`, goes by `steps`.
        pub(in crate::commands) fn goes(&self, place: &str, steps: &[Step]) {
            let mut state = self.0.lock().unwrap();
            state.steps.insert(place.to_owned(), steps.to_vec());
        }

        /// The names of the launches that flume took, in order.
        pub(in crate::commands) fn launched(&self) -> Vec<String> {
            let state = self.0.lock().unwrap();
            let names = state.records.iter().filter_map(|each| {
                let launch = each.get("launch")?;
                Some(place_of(launch))
            });
            names.collect()
        }

        /// The calls of `flume <act>`.
        pub(in crate::commands) fn calls(&self, act: &str) -> Vec<Vec<String>> {
            let state = self.0.lock().unwrap();
            let calls = state.calls.iter();
            calls.filter(|call| call[0] == act).cloned().collect()
        }
    }

    fn place_of(launch: &Value) -> String {
        let of = |field: &str| launch[field].as_str().unwrap().to_owned();
        flume::place_name(&of("kind"), &of("name"))
    }

    impl State {
        pub(in crate::commands) fn end(
            &mut self,
            place: &str,
            outcome: &str,
            commit: Option<&str>,
        ) {
            let number = self.records.len() + 1;
            self.records
                .push(json!({"number": number, "place": id_of(place), "end": {
                    "outcome": outcome,
                    "commit": commit,
                    "ended_at": format!("2026-12-12T11:00:{number:02}Z"),
                }}));
        }

        /// Whether this call of `act`, which is not kept yet, is stopped.
        fn is_stopped(&self, act: &str) -> bool {
            let number = 1 + self.calls.iter().filter(|call| call[0] == act).count();
            let mut stops = self.stops.iter();
            stops.any(|(of, which)| *of == act && which.contains(&number))
        }

        /// What git prints for `arguments`, past the folder that they name.
        fn prints(&self, arguments: &[String]) -> Result<String, String> {
            if self.is_stopped(&arguments[0]) {
                return Err(STOPPED.into());
            }
            let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
            Ok(match arguments[..] {
                ["for-each-ref", _, branch] => {
                    let place = branch.replacen("refs/heads/", "", 1).replacen('/', "--", 1);
                    let mut heads = self.heads.iter();
                    let head = heads.find(|(of, _)| of.rsplit('/').next() == Some(&*place));
                    head.map_or_else(String::new, |(_, head)| format!("{head}\n"))
                }
                ["for-each-ref", ..] => "base\n".to_owned(),
                ["log", .., "--"] => {
                    let not = arguments.iter().position(|each| *each == "--not").unwrap();
                    let past = &arguments[not + 1..arguments.len() - 1];
                    let commits = between(&self.branch, past, arguments[not - 1]).into_iter();
                    let lines = commits.map(|each| format!("{}\0{}\n", each.hash, each.subject));
                    lines.collect()
                }
                _ => panic!("git {arguments:?} was asked"),
            })
        }

        /// What sluice prints for `arguments`. The bolt `the-bolt` then goes
        /// by `withdrawn`.
        fn withdraws(&mut self, arguments: &[String]) -> Result<String, String> {
            assert_eq!(arguments[0], "withdraw");
            let place = "bolt--the-bolt";
            if let Some(commit) = self.landed {
                self.end(place, "landed", Some(commit));
                self.steps.insert(place.to_owned(), vec![Step::Gone]);
                return Err(format!("#{} is landed, out of the queue", arguments[1]));
            }
            let steps = std::mem::take(&mut self.withdrawn);
            self.steps.insert(place.to_owned(), steps);
            Ok(json!({"id": 1, "state": "withdrawn"}).to_string())
        }

        fn answers(&mut self, arguments: &[String]) -> Result<Value, String> {
            if self.is_stopped(&arguments[0]) {
                return Err(STOPPED.into());
            }
            let after = |option: &str| {
                let at = arguments.iter().position(|each| each == option)?;
                Some(arguments[at + 1].clone())
            };
            match arguments[0].as_str() {
                "clone" => Ok(json!({"clone": {"folder": "/clones/rollway"}})),
                "launches" => {
                    let reads = self.calls.iter().filter(|call| call[0] == "launches");
                    if self.slow == Some(reads.count() + 1) {
                        return Err("the store is held".into());
                    }
                    let after = after("--after").unwrap().parse().unwrap();
                    Ok(json!({"launches": {
                        "launches": self.records.iter().skip(after).collect::<Vec<_>>(),
                        "last": self.records.len(),
                    }}))
                }
                "launch" => {
                    let kind = after("--kind").unwrap();
                    if self.unknown == Some(&*kind) {
                        return Err(format!("flume knows no kind {kind}"));
                    }
                    if self.unlocked && kind.starts_with("rollway/") {
                        return Err(format!(
                            "the kind {kind}@1 is recorded in no lock: record it"
                        ));
                    }
                    if self.nobody && after("--recipient").is_none() {
                        return Err(
                            "the launch finds no one to answer it: it names no --recipient".into(),
                        );
                    }
                    let priority = after("--priority");
                    if self.no_priority && priority.is_some() {
                        return Err(
                            "error: unexpected argument '--priority' found\n\nUsage: flume".into(),
                        );
                    }
                    let priority = priority.map(|each| each.parse::<i64>().unwrap());
                    let launch = json!({
                        "name": after("--name").unwrap(),
                        "kind": match after("--kind").unwrap() {
                            kind if kind.contains('/') => format!("{kind}@1"),
                            kind => format!("flume/{kind}@5"),
                        },
                        "repository": (!self.no_repository).then_some(ROLLWAY),
                        "base": after("--base").unwrap_or_else(|| "main".into()),
                        "launched_at": "2026-12-12T10:00:00Z",
                        "priority": priority,
                    });
                    let place = place_of(&launch);
                    let launch_kind = launch["kind"].clone();
                    let id = id_of(&place);
                    let number = self.records.len() + 1;
                    let record = json!({"number": number, "place": id, "launch": launch});
                    self.records.push(record);
                    Ok(
                        json!({"launched": {"place": {"place": place, "store_id": id, "identity": launch_kind}}}),
                    )
                }
                "status" if arguments[2] == "--line" => {
                    let place = &arguments[1];
                    self.lined.remove(place);
                    let whole =
                        self.answers(&["status".to_owned(), place.clone(), "--json".to_owned()])?;
                    let status = whole["status"]["places"][0].clone();
                    let line = line_of(place, &status);
                    self.lined.insert(place.clone(), status);
                    Ok(json!({"lines": {"lines": [line]}}))
                }
                "status" => {
                    let place = arguments[1].clone();
                    if let Some(status) = self.lined.remove(&place) {
                        return Ok(json!({"status": {"places": [status]}}));
                    }
                    if place.starts_with("bolt--") && !self.asked.contains(&place) {
                        let steps = self.steps.entry(place).or_default();
                        if let Some(Step::Unasked(why)) = steps.first().cloned() {
                            steps.remove(0);
                            let still = json!({"status": {"places": [{}]}});
                            return why.map_or(Ok(still), |why| Err(why.into()));
                        }
                        let waits = json!({"act": "retry", "why": "unsubmitted"});
                        return Ok(json!({"status": {"places": [{"waiting_on": waits}]}}));
                    }
                    let steps = self.steps.entry(place.clone()).or_default();
                    let step = match steps.len() {
                        0 => Step::Is(json!({})),
                        1 => steps[0].clone(),
                        _ => steps.remove(0),
                    };
                    match step {
                        Step::Is(status) => {
                            if let Some(head) = status["head"].as_str() {
                                self.heads.insert(place, head.to_owned());
                            }
                            Ok(json!({"status": {"places": [status]}}))
                        }
                        Step::Fixes(status) => {
                            let number = self.records.len() + 1;
                            self.records.push(
                                json!({"number": number, "place": id_of(FIX), "launch": {
                                    "name": "the-bolt-1",
                                    "kind": "flume/fix@1",
                                    "repository": ROLLWAY,
                                    "base": "bolt/the-bolt",
                                    "launched_at": "2026-12-12T10:30:00Z",
                                }}),
                            );
                            Ok(json!({"status": {"places": [status]}}))
                        }
                        Step::Slow => Err(STOPPED.into()),
                        Step::Unasked(_) => panic!("the merge of {place} was asked for"),
                        Step::Lands(_) | Step::Drops | Step::Done => {
                            let (outcome, commit) = match step {
                                Step::Lands(commit) => ("landed", Some(commit)),
                                Step::Drops => ("dropped", None),
                                _ => ("done", None),
                            };
                            self.steps.insert(place.clone(), vec![Step::Gone]);
                            self.end(&place, outcome, commit);
                            Err(format!("no place {place} stands on this host"))
                        }
                        Step::Gone => Err(format!("no place {place} stands on this host")),
                    }
                }
                "retry" => {
                    self.asked.push(arguments[1].clone());
                    let again = std::mem::take(&mut self.again);
                    if self.asked.len() > 1 && !again.is_empty() {
                        self.steps.insert(arguments[1].clone(), again);
                    } else {
                        self.again = again;
                    }
                    Ok(json!({"acted": {}}))
                }
                other => panic!("flume {other} was asked"),
            }
        }
    }

    /// The one line of the place `place` whose status is `status`: it differs
    /// wherever that does, but in the head and the tasks.
    fn line_of(place: &str, status: &Value) -> Value {
        let current = &status["current"];
        let stages = status["stages"].as_array();
        let mut stages = stages.into_iter().flatten();
        let stage = stages.find(|stage| stage["name"] == *current);
        let is_begun = stage.is_some_and(|stage| stage["state"] == "begun");
        let waits = ["waiting_on", "fixes"].iter();
        let waits = waits.filter(|field| !status[**field].is_null()).count() > 0;
        let is_queued = status["submission"]["read"].is_object();
        let state = if status["waiting_on"]["why"] == "answer" {
            "waiting on an answer".to_owned()
        } else if is_begun && !waits && !is_queued {
            "working".to_owned()
        } else {
            let mut status = status.clone();
            for field in ["head", "tasks"] {
                if let Some(status) = status.as_object_mut() {
                    status.remove(field);
                }
            }
            status.to_string()
        };
        json!({
            "name": place, "stage": current, "state": state,
            "run": stage.map(|stage| stage["starts"].clone()),
        })
    }

    thread_local! {
        /// How long after its call the answer to a read of a place comes.
        static LATE: std::cell::Cell<Duration> = const { std::cell::Cell::new(Duration::ZERO) };
    }

    /// Each read of a place on this thread's clock answers `late` after its
    /// call from now on.
    pub(in crate::commands) fn answers_after(late: Duration) {
        LATE.set(late);
    }

    pub(in crate::commands) fn late() -> Duration {
        LATE.get()
    }

    /// The id of the place named `place` in flume's store.
    fn id_of(place: &str) -> String {
        let bytes = place.bytes().map(|byte| format!("{byte:02x}"));
        let id: String = bytes.rev().collect();
        format!("{id:0<32}")[..32].to_owned()
    }

    impl Run for World {
        fn output(&self, call: Call, _: &Halt) -> io::Result<Ended> {
            let command = call.command();
            let arguments = command
                .get_args()
                .map(|each| each.to_str().unwrap().to_owned());
            let mut arguments: Vec<String> = arguments.collect();
            let mut state = self.0.lock().unwrap();
            let refused = |why| {
                (
                    1,
                    json!({"refused": {"refusal": {"reason": why}}}).to_string(),
                )
            };
            let takes = match (arguments.first(), arguments.get(2)) {
                (Some(act), Some(line)) if act == "status" && line == "--line" => state.line_takes,
                (Some(act), _) if act == "status" => state.takes,
                _ => None,
            };
            let is_late = takes.is_some_and(|takes| takes > call.limit());
            let answer = match command.get_program().to_str().unwrap() {
                "flume" if is_late => Err(STOPPED.to_owned()),
                "flume" => state.answers(&arguments).map(|answer| answer.to_string()),
                "git" => {
                    assert_eq!(arguments[0], "-C");
                    assert!(arguments[1].starts_with("/clones/"), "{arguments:?}");
                    arguments.drain(..2);
                    state.prints(&arguments)
                }
                "sluice" => {
                    let folder = command.get_current_dir();
                    assert_eq!(folder, Some("/clones/rollway".as_ref()));
                    state.withdraws(&arguments)
                }
                // This host has no Boom, so each brief goes without an intent.
                "boom" => return Err(io::ErrorKind::NotFound.into()),
                other => panic!("{other} was asked"),
            };
            state.calls.push(arguments);
            let is_stopped = answer.as_ref().is_err_and(|why| why == STOPPED);
            let (code, answer) = answer.map_or_else(refused, |answer| (0, answer));
            Ok(Ended {
                status: (!is_stopped).then(|| ExitStatus::from_raw(code << 8)),
                stopped: is_stopped.then_some(Stopped::AtLimit),
                stdout: answer.into_bytes(),
                stderr: Vec::new(),
                stdout_cut: false,
                stderr_cut: false,
            })
        }
    }

    /// The status of a place at `stages`, each by its session, its state,
    /// its start's number and the head at its end, the last of which is the
    /// current one, of `program`; and whose branch, cut from `main`, is at
    /// `head`.
    pub(in crate::commands) fn at(
        stages: &[(&str, &str, u32, Option<&str>)],
        program: &str,
        head: &str,
    ) -> Value {
        let given = stages.iter().map(|(name, state, starts, end)| {
            json!({"name": name, "state": state, "starts": starts, "end": end.map(|head| json!({"head": head}))})
        });
        json!({
            "current": stages[stages.len() - 1].0,
            "stages": given.collect::<Vec<_>>(),
            "agent": {"program": program, "started": "yes"},
            "head": head,
            "base": "main",
        })
    }

    /// A place whose stage `code` works in its start number `starts`.
    pub(in crate::commands) fn works(starts: u32) -> Step {
        Step::Is(json!({
            "current": "code",
            "stages": [{"name": "code", "state": "begun", "starts": starts}],
            "agent": {"program": "claude", "started": "yes"},
            "submission": {"read": "none"},
        }))
    }

    /// A place whose submission `id` stands at `state`.
    pub(in crate::commands) fn queued(id: &str, state: Value) -> Step {
        Step::Is(json!({
            "current": "code",
            "stages": [{"name": "code", "state": "delivered", "starts": 1}],
            "submission": {"read": {"found": {"submission": {"id": id, "state": state}}}},
        }))
    }

    /// A screen that keeps what it is told, and that a person stops once
    /// `stop` ends.
    pub(in crate::commands) fn screen(
        stop: impl Future<Output = ()> + 'static,
    ) -> (Screen, Arc<Mutex<Vec<Answer>>>) {
        let told: Arc<Mutex<Vec<Answer>>> = Arc::default();
        let kept = Arc::clone(&told);
        let screen = Screen {
            say: Box::new(move |answer| kept.lock().unwrap().push(answer.clone())),
            last: None,
            lines: None,
            stop: Box::pin(stop),
        };
        (screen, told)
    }

    /// The moment at which the tests' looks begin.
    pub(in crate::commands) fn support_now() -> OffsetDateTime {
        OffsetDateTime::parse(support::NOW, &time::format_description::well_known::Rfc3339).unwrap()
    }

    /// `line` in words, with its time as whole seconds and its note after a
    /// bar.
    pub(in crate::commands) fn words_of(line: &Live) -> String {
        let note = line.note.map(|note| format!(" | {note}"));
        format!(
            "{} {}s{}{}",
            line.before,
            line.time.as_secs(),
            line.after,
            note.unwrap_or_default()
        )
    }

    /// A screen that keeps each record and each last line that it is given,
    /// none where a line is taken away, and a line drawn again as one.
    pub(in crate::commands) fn terminal(
        stop: impl Future<Output = ()> + 'static,
    ) -> (Screen, Arc<Mutex<Vec<Option<String>>>>) {
        let shown: Arc<Mutex<Vec<Option<String>>>> = Arc::default();
        let (said, drawn) = (Arc::clone(&shown), Arc::clone(&shown));
        let screen = Screen {
            say: Box::new(move |answer| said.lock().unwrap().push(Some(record(answer)))),
            last: Some(Box::new(move |line| {
                let (line, mut drawn) = (line.map(words_of), drawn.lock().unwrap());
                if drawn.last() != Some(&line) {
                    drawn.push(line);
                }
            })),
            lines: None,
            stop: Box::pin(stop),
        };
        (screen, shown)
    }

    /// Takes the stores of `kit` away, as a person does who begins a drive's
    /// data anew. The folder of its run stays.
    pub(in crate::commands) fn begins_anew(kit: &weir_resident::kit::Kit) {
        std::fs::remove_dir_all(kit.data().join("stores")).unwrap();
    }

    /// Moves the clock of `host` with the kit's.
    pub(in crate::commands) fn ticks(host: &mut Host) {
        let start = Instant::now();
        host.clock = Box::new(move || support_now() + start.elapsed());
    }
}

#[cfg(test)]
mod tests {
    use std::future::pending;

    use weir_resident::kit::{self, Kit, Setup};

    use super::world::{
        answers_after, at, begins_anew, between, queued, screen, support_now, terminal, ticks,
        words_of, works, Step, World, FIX,
    };
    use super::*;
    use crate::background::{Line, Reader};
    use crate::commands::run;
    use crate::commands::support::{
        self, approved, flat, id, made_bolt, no_bolt, record, records, unit,
    };
    use crate::events::Event;
    use crate::flume::Launch;
    use crate::store::DriveStore;

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const C: &str = "cccccccccccccccccccccccccccccccccccccccc";

    fn host(kit: &Kit) -> (Host, World) {
        let mut host = support::host(kit, "");
        let world = World::default();
        host.run = Box::new(world.clone());
        (host, world)
    }

    /// Approves the bolt `the-bolt` with `first`, and `second`, which waits
    /// for it.
    async fn two_units(host: &Host) {
        let (bolt, first, second) = (id(0xb1), id(0xc1), id(0xc2));
        let units = [
            unit(&first, Some(&bolt), "first", &[]),
            unit(&second, Some(&bolt), "second", &[&first]),
        ];
        approved(host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
    }

    /// Approves the bolt `the-bolt` with `first` alone.
    async fn one_unit(host: &Host) {
        let bolt = id(0xb1);
        let units = [unit(&id(0xc1), Some(&bolt), "first", &[])];
        approved(host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
    }

    /// What a follow says, as text, and its outcome.
    async fn followed(host: &mut Host) -> (String, Outcome) {
        let (mut screen, told) = screen(pending());
        // One that never ends fails at once, on the kit's own clock.
        let day = Duration::from_secs(86_400);
        let follow = follow(host, None, &mut screen);
        let outcome = tokio::time::timeout(day, follow).await.unwrap();
        let told = told.lock().unwrap();
        (records(&told), outcome)
    }

    fn done(outcome: Outcome) {
        let text = record(&outcome.unwrap());
        assert_eq!(text, "done: nothing of the plan is left to run\n");
    }

    /// The bolt's branch is made, its first unit runs and lands, then the
    /// one that waits for it, and then the bolt lands: one line for each
    /// change.
    #[test]
    fn a_bolt_of_two_units_to_main() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            let tested = || queued("1", json!("under_test"));
            world.goes(
                "change--first",
                &[works(1), works(1), tested(), Step::Lands(A)],
            );
            world.goes("change--second", &[works(1), Step::Lands(B)]);
            world.goes("bolt--the-bolt", &[tested(), Step::Lands(C)]);

            let (said, outcome) = followed(&mut host).await;
            assert_eq!(
                said,
                "started   bolt/the-bolt  from main\n\
                 started   first  from bolt/the-bolt\n\
                 code      first  a Claude begins, with the unit's words and the rule rollway-keeps-the-plan\n\
                 code      first  a Claude is done, in 0s\n\
                 checks    first  Sluice tests it\n\
                 landed    first  aaaaaaa on bolt/the-bolt\n\
                 started   second  from bolt/the-bolt\n\
                 code      second  a Claude begins, with the unit's words and the rule rollway-keeps-the-plan\n\
                 landed    second  bbbbbbb on bolt/the-bolt\n\
                 merging   bolt/the-bolt  each unit has ended, so Sluice is asked to merge it\n\
                 checks    bolt/the-bolt  Sluice tests it\n\
                 landed    bolt/the-bolt  ccccccc on main\n"
            );
            done(outcome);
            assert_eq!(world.calls("retry").len(), 1, "one ask for the merge");
            assert_eq!(
                world.launched(),
                ["bolt--the-bolt", "change--first", "change--second"]
            );
            let shown = super::super::plan::plan(&mut host, false).await.unwrap();
            let nothing_left = "Your plan 2 done Nothing is left to do.";
            assert!(shown.text().starts_with(nothing_left), "{}", shown.text());
            assert_eq!(shown.json["repositories"][0]["merged"][0]["commit"], C);
            let places = world.calls("status");
            assert!(
                places.iter().all(|call| call[1].contains("--")),
                "{places:?}"
            );

            // Followed again, it finds each landing in the stores.
            let (said, outcome) = followed(&mut host).await;
            assert_eq!(said, "");
            done(outcome);
        });
    }

    /// A unit whose first submission fails is sent back with Sluice's
    /// words, and lands on its second.
    #[test]
    fn a_unit_sent_back_that_lands() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let words = json!({"failed": {"words": "#1 failed on main: sh check.sh."}});
            let steps = [
                works(1),
                queued("1", json!("under_test")),
                queued("1", words.clone()),
                works(2),
                queued("2", json!("under_test")),
                Step::Lands(A),
            ];
            world.goes("chore--tidy", &steps);

            let (said, outcome) = followed(&mut host).await;
            assert_eq!(
                said,
                "started   tidy  from main\n\
                 code      tidy  a Claude begins, with the unit's words\n\
                 code      tidy  a Claude is done, in 0s\n\
                 checks    tidy  Sluice tests it\n\
                 sent back tidy  #1 failed on main: sh check.sh.\n\
                 code      tidy  a Claude works again\n\
                 code      tidy  a Claude is done, in 0s\n\
                 checks    tidy  Sluice tests it\n\
                 landed    tidy  aaaaaaa on main\n"
            );
            done(outcome);
        });
    }

    /// Stopped after its launch and started again, which says since when
    /// nothing ran: one launch.
    #[test]
    fn stopped_and_started_again() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            world.goes("chore--tidy", &[works(1), works(1), Step::Lands(A)]);
            let (mut screen, _) = screen(async {});
            let answer = follow(&mut host, None, &mut screen).await.unwrap();
            assert!(
                answer.text().contains(&flat("rollway run --follow")),
                "{}",
                answer.text()
            );
            support::last_ran(&host, "2026-12-11T08:51:00Z");
            let warned = support::warned(&mut host);
            let (said, outcome) = followed(&mut host).await;
            assert_eq!(
                warned.take(),
                "Nothing runs on this drive since 8:51 AM UTC, and 1 unit waits for it. \
                 This goes on with it.\n"
            );
            assert!(
                said.ends_with("landed    tidy  aaaaaaa on main\n"),
                "{said}"
            );
            done(outcome);
            assert_eq!(world.launched(), ["chore--tidy"]);
        });
    }

    /// A place that asks its caller is said once, with the command that
    /// answers it, and the other unit goes on and lands meanwhile.
    #[test]
    fn a_place_that_asks() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let units = [no_bolt(&id(0xc1), "asks"), no_bolt(&id(0xc2), "tidy")];
            approved(&host, id(0xa1), &[], &units).await;
            let asks = Step::Is(json!({"waiting_on": {
                "act": "retry", "stage": "code", "why": "answer", "words": "Which color is it?",
            }}));
            let steps = [asks.clone(), asks.clone(), asks, works(2), Step::Lands(B)];
            world.goes("chore--asks", &steps);
            world.goes("chore--tidy", &[works(1), Step::Lands(A)]);

            let (said, outcome) = followed(&mut host).await;
            assert_eq!(
                said,
                "started   asks  from main\n\
                 started   tidy  from main\n\
                 waits     asks  at code  Which color is it?: \
                 flume retry chore--asks --stage code --words \"<your answer>\" --repository /clones/rollway\n\
                 code      tidy  a Claude begins, with the unit's words\n\
                 landed    tidy  aaaaaaa on main\n\
                 code      asks  a Claude works again\n\
                 landed    asks  bbbbbbb on main\n"
            );
            done(outcome);
        });
    }

    /// The same bolt by `rollway run` alone, or by a follow that is stopped
    /// at each of its looks: every step is done once.
    #[test]
    fn a_bolt_by_passes_that_each_stop() {
        for follows in [false, true] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                two_units(&host).await;
                world.goes("change--first", &[works(1), Step::Lands(A)]);
                world.goes("change--second", &[works(1), Step::Lands(B)]);
                let tested = queued("1", json!("under_test"));
                world.goes("bolt--the-bolt", &[tested.clone(), tested, Step::Lands(C)]);
                for _ in 0..12 {
                    if follows {
                        let (mut screen, _) = screen(async {});
                        follow(&mut host, None, &mut screen).await.unwrap();
                    } else {
                        super::super::run::run(&mut host, None).await.unwrap();
                        // Each place goes on between two passes.
                        for place in world.launched() {
                            let _ = flume::status(&world, "/clones/rollway".as_ref(), &place);
                        }
                    }
                }
                assert_eq!(
                    world.launched(),
                    ["bolt--the-bolt", "change--first", "change--second"]
                );
                assert_eq!(world.calls("retry").len(), 1, "follows: {follows}");
                let logged = support::logged(&kit).await;
                let closes = logged.iter().filter(|name| *name == "v1.BoltClosed");
                assert_eq!(closes.count(), 1, "{logged:?}");
            });
        }
    }

    /// The bolt `the-bolt` with `first` landed and its merge under test, and
    /// `second`, which a yes adds to it from then on.
    async fn joined_after_the_ask(host: &mut Host, world: &World) {
        one_unit(host).await;
        world.goes("change--first", &[Step::Lands(A)]);
        world.goes("change--second", &[Step::Lands(B)]);
        world.goes("bolt--the-bolt", &[queued("1", json!("under_test"))]);
        super::super::run::run(host, None).await.unwrap();
        let _ = flume::status(world, "/clones/rollway".as_ref(), "change--first");
        super::super::run::run(host, None).await.unwrap();
        assert_eq!(world.calls("retry").len(), 1);
        let second = unit(&id(0xc2), Some(&id(0xb1)), "second", &[]);
        approved(host, id(0xa2), &[], &[second]).await;
    }

    /// The status of the bolt `the-bolt` once sluice withdrew its first
    /// submission.
    fn withdrawn() -> Step {
        Step::Is(json!({
            "submission": {
                "read": {"found": {"submission": {"id": "1", "state": "withdrawn"}}},
                "submits": 1, "verdict": "withdrawn",
            },
            "waiting_on": {"act": "retry", "why": "submission", "words": "it was withdrawn"},
        }))
    }

    /// The number of each ask for a merge in the log, and of each cancel, in
    /// its order, by the event's name.
    async fn asks(kit: &Kit) -> Vec<String> {
        let logged = support::logged(kit).await.into_iter();
        logged.filter(|name| name.contains("BoltMerge")).collect()
    }

    /// A unit that a yes adds to a bolt whose merge is asked for takes the
    /// ask back, also where flume shows it only at a later look: the unit
    /// runs, and the merge is asked for again once it has landed.
    #[test]
    fn a_unit_added_while_the_merge_is_asked_for() {
        let still = queued("1", json!("under_test"));
        for steps in [vec![withdrawn()], vec![still.clone(), still, withdrawn()]] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                joined_after_the_ask(&mut host, &world).await;
                {
                    let mut state = world.0.lock().unwrap();
                    state.withdrawn = steps;
                    state.again = vec![queued("2", json!("under_test")), Step::Lands(C)];
                }
                let (said, outcome) = followed(&mut host).await;
                let said: Vec<&str> = said
                    .lines()
                    .filter(|line| !line.starts_with("checks"))
                    .collect();
                assert_eq!(
                    said,
                    [
                        "taken back bolt/the-bolt  a new unit joined it, so the ask for its merge is taken back",
                        "started   second  from bolt/the-bolt",
                        "landed    second  bbbbbbb on bolt/the-bolt",
                        "merging   bolt/the-bolt  each unit has ended, so Sluice is asked to merge it",
                        "landed    bolt/the-bolt  ccccccc on main",
                    ]
                );
                done(outcome);
                let withdraws = world.calls("withdraw");
                assert_eq!(withdraws[0][..2], ["withdraw", "1"]);
                assert_eq!(withdraws.len(), 1);
                assert_eq!(world.calls("retry").len(), 2);
                assert_eq!(
                    asks(&kit).await,
                    [
                        "v5.BoltMergeRequested",
                        "v5.BoltMergeCancelRequested",
                        "v5.BoltMergeRequested",
                    ]
                );
            });
        }
    }

    /// Where the bolt lands before its merge is taken back, it closes, and
    /// the follow and the plan name the unit that it left; a yes that adds
    /// another to it is refused, and a yes that moves the unit runs it.
    #[test]
    fn a_unit_added_as_its_bolt_lands() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            joined_after_the_ask(&mut host, &world).await;
            world.0.lock().unwrap().landed = Some(C);
            let (said, outcome) = followed(&mut host).await;
            assert!(
                said.contains("landed    bolt/the-bolt  ccccccc on main\n"),
                "{said}"
            );
            let words = "its bolt has landed without it, so a new plan moves it";
            let left = left(outcome);
            assert!(left.contains(&format!("second: {words}")), "{left}");
            assert_eq!(world.launched(), ["bolt--the-bolt", "change--first"]);

            let shown = super::super::plan::plan(&mut host, false).await.unwrap();
            let line = "failed second its bolt landed without it";
            assert!(shown.text().contains(line), "{}", shown.text());
            let merged = &shown.json["repositories"][0]["merged"][0];
            assert_eq!(merged["units"][0]["name"], "second");

            let third = unit(&id(0xc3), Some(&id(0xb1)), "third", &[]);
            let made = Event::read(
                "v1.ProposalMade",
                support::proposal_made(&id(0xa3), &[], &[third]),
            );
            let refused = host.store.write(&made.unwrap()).await;
            assert!(
                format!("{refused:?}").contains("BoltNotOpen"),
                "{refused:?}"
            );

            let mut second = unit(&id(0xc2), Some(&id(0xb2)), "second", &[]);
            second["does"] = json!("move");
            let next = [made_bolt(&id(0xb2), "the-next")];
            approved(&host, id(0xa4), &next, &[second]).await;
            world.goes("bolt--the-next", &[Step::Lands(C)]);
            done(followed(&mut host).await.1);
            assert_eq!(world.launched()[2..], ["bolt--the-next", "change--second"]);
        });
    }

    /// A bolt whose place stands already is given no second one, and its
    /// units start from its branch.
    #[test]
    fn a_bolt_whose_place_stands() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            let launch = Launch {
                kind: "bolt".into(),
                name: "the-bolt".into(),
                ..Launch::default()
            };
            flume::launch(&world, &launch).unwrap();
            super::super::run::run(&mut host, None).await.unwrap();
            assert_eq!(world.launched(), ["bolt--the-bolt", "change--first"]);
        });
    }

    /// A bolt whose units were all dropped is asked for no merge, and the
    /// follow ends.
    #[test]
    fn a_bolt_whose_units_were_all_dropped() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            one_unit(&host).await;
            world.goes("change--first", &[Step::Drops]);
            let (said, outcome) = followed(&mut host).await;
            assert!(said.ends_with("dropped   first\n"), "{said}");
            done(outcome);
            assert_eq!(world.calls("retry"), Vec::<Vec<String>>::new());
        });
    }

    /// A bolt that Sluice sends back is said with its words, by the follow
    /// and by the plan's JSON, with the command that flume waits for; the
    /// plan's text says that it came back.
    #[test]
    fn a_bolt_sent_back() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            world.goes("change--first", &[Step::Lands(A)]);
            world.goes("change--second", &[Step::Lands(B)]);
            let words = "#3 failed on main: sh check.sh.";
            let failed = Step::Is(json!({
                "submission": {"read": {"found": {"submission": {
                    "id": "3", "state": {"failed": {"words": words}},
                }}}},
                "waiting_on": {"act": "retry", "why": "refused", "words": "past its fixes"},
            }));
            let steps = [failed.clone(), failed.clone(), failed, Step::Lands(C)];
            world.goes("bolt--the-bolt", &steps);
            let mut shown = Answer::new(Page::new(), Value::Null);
            for _ in 0..6 {
                super::super::run::run(&mut host, None).await.unwrap();
                for place in &world.launched()[1..] {
                    let _ = flume::status(&world, "/clones/rollway".as_ref(), place);
                }
                shown = super::super::plan::plan(&mut host, false).await.unwrap();
                if shown.text().contains("came back") {
                    break;
                }
            }
            let retry = "flume retry bolt--the-bolt --submission --repository /clones/rollway";
            let text = shown.text();
            for part in [
                "A merge came back rollway show first",
                "failed The goal of the-bolt came back",
            ] {
                assert!(text.contains(part), "{part}: {text}");
            }
            let merge = shown.json["repositories"][0]["bolts"][0]["merge"].to_string();
            for part in [words, retry] {
                assert!(merge.contains(part), "{part}: {merge}");
            }
            let (said, outcome) = followed(&mut host).await;
            assert!(said.contains(words) && said.contains(retry), "{said}");
            assert!(
                said.ends_with("landed    bolt/the-bolt  ccccccc on main\n"),
                "{said}"
            );
            done(outcome);
            assert_eq!(world.calls("retry").len(), 1);
        });
    }

    /// The bolt `the-bolt` whose merge failed and whose first fix has
    /// `ended` so, and which waits on its caller for `why`.
    fn mended(ended: &str, why: Option<&str>) -> Value {
        json!({
            "submission": {"read": {"found": {"submission": {
                "id": "3", "state": {"failed": {"words": "#3 failed on main."}},
            }}}},
            "fixes": [{
                "number": 1, "name": "the-bolt-1", "place": FIX,
                "cause": {"failed": {"submission": "3"}}, "ended": ended,
            }],
            "waiting_on": why.map(|why| json!({"act": "retry", "why": why})),
        })
    }

    /// A bolt that Sluice sends back is mended by the fix that flume
    /// launches: the fix is followed as a unit, its question among its
    /// lines, and once it has landed the merge is asked for again.
    #[test]
    fn a_bolt_sent_back_that_its_fix_mends() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            one_unit(&host).await;
            world.goes("change--first", &[Step::Lands(A)]);
            let live = Step::Is(mended("live", None));
            let steps = [
                Step::Fixes(mended("live", None)),
                live.clone(),
                live.clone(),
                live,
                Step::Is(mended("landed", Some("unsubmitted"))),
                queued("4", json!("under_test")),
                Step::Lands(C),
            ];
            world.goes("bolt--the-bolt", &steps);
            let asks = Step::Is(json!({"waiting_on": {
                "act": "retry", "stage": "fix", "why": "answer", "words": "Which one holds?",
            }}));
            world.goes(FIX, &[asks, works(2), Step::Lands(B)]);

            let (said, outcome) = followed(&mut host).await;
            assert_eq!(
                said,
                "started   bolt/the-bolt  from main\n\
                 started   first  from bolt/the-bolt\n\
                 landed    first  aaaaaaa on bolt/the-bolt\n\
                 merging   bolt/the-bolt  each unit has ended, so Sluice is asked to merge it\n\
                 sent back bolt/the-bolt  #3 failed on main.\n\
                 waits     fix/the-bolt-1  at fix  Which one holds?: \
                 flume retry /places/fix--the-bolt-1 --stage fix --words \"<your answer>\" --repository /clones/rollway\n\
                 code      fix/the-bolt-1  a Claude works again\n\
                 landed    fix/the-bolt-1  bbbbbbb on bolt/the-bolt\n\
                 merging   bolt/the-bolt  each unit has ended, so Sluice is asked to merge it\n\
                 checks    bolt/the-bolt  Sluice tests it\n\
                 landed    bolt/the-bolt  ccccccc on main\n"
            );
            done(outcome);
            assert_eq!(world.calls("retry").len(), 2);
        });
    }

    /// Where the pass after the last unit's landing does not learn that
    /// nobody asked for the bolt's merge, the look that learns it leads to
    /// the ask.
    #[test]
    fn a_merge_that_a_pass_did_not_know_of() {
        for why in [Some("flume status took too long"), None] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                one_unit(&host).await;
                world.goes("change--first", &[Step::Lands(A)]);
                world.goes("bolt--the-bolt", &[Step::Unasked(why), Step::Lands(C)]);
                let follow = followed(&mut host);
                let hour = Duration::from_secs(3600);
                let (said, outcome) = tokio::time::timeout(hour, follow).await.unwrap();
                assert!(
                    said.ends_with("landed    bolt/the-bolt  ccccccc on main\n"),
                    "{said}"
                );
                done(outcome);
                assert_eq!(world.calls("retry").len(), 1);
            });
        }
    }

    /// A read of flume's records that fails at the start of a later pass is
    /// said once, and the follow goes on; at the first pass it ends it.
    #[test]
    fn a_later_pass_that_cannot_read_flume() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            world.goes("chore--tidy", &[Step::Lands(A)]);
            world.0.lock().unwrap().slow = Some(1);
            let (said, outcome) = followed(&mut host).await;
            assert_eq!((said.as_str(), outcome.is_err()), ("", true));

            // The first pass reads twice, and the look after it once.
            world.0.lock().unwrap().slow = Some(5);
            let (said, outcome) = followed(&mut host).await;
            assert_eq!(
                said,
                "started   tidy  from main\n\
                 not read  flume's store  the store is held\n\
                 landed    tidy  aaaaaaa on main\n"
            );
            done(outcome);
        });
    }

    /// A bolt whose kind no lock records starts nothing: the follow ends
    /// and names the command that locks it.
    #[test]
    fn a_bolt_whose_kind_is_not_locked() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            world.0.lock().unwrap().unlocked = true;
            let (_, outcome) = followed(&mut host).await;
            let Err(Refused::Words(words)) = outcome else {
                panic!("{outcome:?}");
            };
            let lock = "flume kinds lock --host rollway/plan@3 rollway/bolt@1";
            assert!(words.contains(lock), "{words}");
            assert_eq!(world.launched(), Vec::<String>::new());
        });
    }

    /// A manual bolt whose units have landed is not asked for: the follow
    /// ends and names the approval of its head.
    #[test]
    fn a_manual_bolt_waits_for_its_approval() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            let policy = json!({"bolt": id(0xb1), "policy": "manual", "by": support::PLACE, "at": support::AT});
            support::write(&host, "v2.BoltPolicySet", policy).await;
            world.goes("change--first", &[Step::Lands(A)]);
            world.goes("change--second", &[Step::Lands(B)]);
            let (_, outcome) = followed(&mut host).await;
            let Err(Refused::Words(words)) = outcome else {
                panic!("{outcome:?}");
            };
            let yes = format!("rollway approve --bolt the-bolt --artifact {B}");
            assert!(words.contains(&yes), "{words}");
            assert_eq!(world.calls("retry"), Vec::<Vec<String>>::new());
        });
    }

    /// A manual bolt whose head moved after its yes asks for a new yes, of
    /// the head that it has now.
    #[test]
    fn a_manual_bolt_whose_head_moved_after_its_yes() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            let policy = json!({"bolt": id(0xb1), "policy": "manual", "by": support::PLACE, "at": support::AT});
            support::write(&host, "v2.BoltPolicySet", policy).await;
            let yes = json!({
                "bolt": id(0xb1), "artifact": A, "approver": "mbr-ada", "at": support::AT,
            });
            let yes = support::signed_by(&support::a_key(), yes);
            support::write(&host, "v2.BoltApproved", yes).await;
            world.goes("change--first", &[Step::Lands(A)]);
            world.goes("change--second", &[Step::Lands(B)]);
            let words = left(followed(&mut host).await.1);
            let yes = format!("rollway approve --bolt the-bolt --artifact {B}");
            assert!(words.contains(&yes), "{words}");
            assert_eq!(world.calls("retry"), Vec::<Vec<String>>::new());
        });
    }

    /// A yes that does not verify, of a unit in a new bolt: a follow asks
    /// for no place, ends and names the unit.
    #[test]
    fn a_unit_whose_approval_does_not_verify() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let (proposal, bolt) = (id(0xa1), id(0xb1));
            let units = [unit(&id(0xc1), Some(&bolt), "first", &[])];
            support::made(&host, &proposal, &[made_bolt(&bolt, "the-bolt")], &units).await;
            let mut yes = support::yes_of(&host, &proposal, &support::a_key()).await;
            yes["notes"] = json!("Another's.");
            support::commit(&kit, "v5.ProposalAnswered", yes).await;
            let words = left(followed(&mut host).await.1);
            assert!(words.contains("does not verify"), "{words}");
            assert_eq!(world.calls("launch"), Vec::<Vec<String>>::new());
        });
    }

    /// A yes that does not verify drops a bolt's last queued unit: the merge
    /// is not asked for, and the follow names the bolt.
    #[test]
    fn a_bolt_that_a_yes_which_does_not_verify_changed() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            world.goes("change--first", &[Step::Lands(A)]);
            let mut second = unit(&id(0xc2), Some(&id(0xb1)), "second", &[&id(0xc1)]);
            second["does"] = json!("drop");
            let proposal = id(0xa2);
            support::made(&host, &proposal, &[], &[second]).await;
            let mut yes = support::yes_of(&host, &proposal, &support::a_key()).await;
            yes["notes"] = json!("Another's.");
            support::commit(&kit, "v5.ProposalAnswered", yes).await;
            let words = left(followed(&mut host).await.1);
            assert!(words.contains("ask for its merge yourself"), "{words}");
            assert_eq!(world.calls("retry"), Vec::<Vec<String>>::new());
        });
    }

    /// The words of a follow that ends with something left.
    fn left(outcome: Outcome) -> String {
        match outcome {
            Err(Refused::Words(words)) => words,
            outcome => panic!("{outcome:?}"),
        }
    }

    /// A held bolt whose units have landed is still open: the follow does
    /// not end done, and names it.
    #[test]
    fn a_held_bolt_whose_units_have_landed() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            one_unit(&host).await;
            world.goes("change--first", &[Step::Lands(A)]);
            super::super::run::run(&mut host, None).await.unwrap();
            let _ = flume::status(&world, "/clones/rollway".as_ref(), "change--first");
            let held = json!({"bolt": id(0xb1), "by": support::PLACE, "at": support::AT});
            support::write(&host, "v1.BoltHeld", held).await;
            let words = left(followed(&mut host).await.1);
            assert!(words.contains("bolt/the-bolt: it is held"), "{words}");
        });
    }

    /// A started unit whose place ended done is said by each pass after,
    /// with what to do, and a follow ends and names it, however often it is
    /// started, though later runs moved Rollway's position past the end.
    #[test]
    fn a_unit_whose_place_ended_done() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let units = [no_bolt(&id(0xc1), "asks"), no_bolt(&id(0xc2), "tidy")];
            approved(&host, id(0xa1), &[], &units).await;
            world.goes("chore--asks", &[Step::Done]);
            world.goes("chore--tidy", &[works(1), works(1), Step::Lands(A)]);
            let todo = "propose its work again under another name";
            for _ in 0..2 {
                let (said, outcome) = followed(&mut host).await;
                assert_eq!(said.matches("not recorded asks").count(), 1, "{said}");
                let words = left(outcome);
                for part in ["asks: its place ended done", todo] {
                    assert!(words.contains(part), "{part}: {words}");
                }
            }
            let answer = super::super::run::run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["unrecorded"][0]["name"], "asks");
            assert!(answer.text().contains(&flat(todo)), "{}", answer.text());
        });
    }

    /// The command that starts a bolt's dropped place again runs in any
    /// folder: it names the repository, the drive and the recipient.
    #[test]
    fn a_bolt_whose_place_was_dropped() {
        for (given, named) in [(None, "rollway"), (Some("a/role"), "a/role")] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                one_unit(&host).await;
                super::super::run::run(&mut host, None).await.unwrap();
                world
                    .0
                    .lock()
                    .unwrap()
                    .end("bolt--the-bolt", "dropped", None);
                let answer = super::super::run::run(&mut host, given).await.unwrap();
                let command = format!(
                    "flume launch --kind rollway/bolt --name the-bolt \
                     --repository /clones/rollway --drive local --recipient {named}"
                );
                assert_eq!(answer.json["bolts"][0]["command"], command);
            });
        }
    }

    /// A plan with nothing to run, beside a proposal that waits: the follow
    /// ends and names the command that shows it.
    #[test]
    fn a_proposal_that_still_waits() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _) = host(&kit);
            support::made(&host, &id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let (said, outcome) = followed(&mut host).await;
            assert_eq!(said, "");
            assert_eq!(outcome.unwrap().json["next"], json!(["rollway proposals"]));
        });
    }

    /// Where flume finds nobody to answer a launch, the launch names
    /// `rollway`, and is not refused.
    #[test]
    fn a_launch_that_finds_nobody() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            world.0.lock().unwrap().nobody = true;
            world.goes("chore--tidy", &[Step::Lands(A)]);
            done(followed(&mut host).await.1);
            let launch = world.calls("launch").pop().unwrap();
            let named = launch
                .windows(2)
                .any(|pair| pair == ["--recipient", "rollway"]);
            assert!(named, "{launch:?}");
        });
    }

    /// The launches of a bolt's place and of its unit carry the run's
    /// priority, and none where the run has none.
    #[test]
    fn the_priority_of_a_bolt_and_of_its_unit() {
        for priority in [None, Some(5), Some(-3)] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                host.priority = priority;
                one_unit(&host).await;
                let answer = super::super::run::run(&mut host, None).await.unwrap();
                assert!(!answer.text().contains("priority"), "{}", answer.text());
                assert_eq!(world.launched(), ["bolt--the-bolt", "change--first"]);
                for launch in world.calls("launch") {
                    let at = launch.iter().position(|each| each == "--priority");
                    let given = at.map(|at| launch[at + 1].parse::<i64>().unwrap());
                    assert_eq!(given, priority, "{launch:?}");
                }
            });
        }
    }

    /// Where flume refuses the priority, a follow says so in one line, once,
    /// and the bolt and its units run without it.
    #[test]
    fn a_priority_that_flume_refuses() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            host.priority = Some(5);
            world.0.lock().unwrap().no_priority = true;
            two_units(&host).await;
            world.goes("change--first", &[Step::Lands(A)]);
            world.goes("change--second", &[Step::Lands(B)]);
            world.goes("bolt--the-bolt", &[Step::Lands(C)]);
            let (said, outcome) = followed(&mut host).await;
            let line = "not given priority 5  flume refuses it, so each launch goes without \
                        one: unexpected argument '--priority' found\n";
            assert_eq!(said.matches(line).count(), 1, "{said}");
            assert_eq!(said.matches("priority 5").count(), 1, "{said}");
            done(outcome);
            assert_eq!(
                world.launched(),
                ["bolt--the-bolt", "change--first", "change--second"]
            );
        });
    }

    /// The command that starts a bolt's dropped place again carries the
    /// run's priority.
    #[test]
    fn a_dropped_bolt_keeps_its_priority() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            host.priority = Some(5);
            one_unit(&host).await;
            super::super::run::run(&mut host, None).await.unwrap();
            let dropped = "bolt--the-bolt";
            world.0.lock().unwrap().end(dropped, "dropped", None);
            let answer = super::super::run::run(&mut host, None).await.unwrap();
            let command = answer.json["bolts"][0]["command"].as_str().unwrap();
            assert!(
                command.ends_with("--recipient rollway --priority 5"),
                "{command}"
            );
        });
    }

    /// Beside a run at work, a priority changes nothing, and `rollway run`
    /// says so.
    #[test]
    fn a_priority_beside_a_run() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _) = host(&kit);
            let _held = host.store.run().unwrap().take().await.unwrap().unwrap();
            host.priority = Some(5);
            let answer = super::super::run::run(&mut host, None).await.unwrap();
            let line = format!("not given priority 5 {}", run::AT_WORK);
            assert!(answer.text().ends_with(&line), "{}", answer.text());
            assert_eq!(answer.json["bolts"][0]["change"], "not_given");
        });
    }

    /// A launch of a place of no repository and one of another form, beside
    /// the plan's own, stop nothing: the plan's own is recorded.
    #[test]
    fn launches_of_other_places() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let other = |number: i64, repository: serde_json::Value| {
                json!({"number": number, "place": format!("{number:032x}"), "launch": {
                    "name": "other",
                    "kind": "flume/chore@5",
                    "repository": repository,
                    "base": "main",
                    "launched_at": "2026-12-12T10:00:00Z",
                }})
            };
            let others = [other(1, json!(null)), other(2, json!({"folder": "/r"}))];
            world.0.lock().unwrap().records.extend(others);
            let answer = super::super::run::run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["started"][0]["name"], "tidy");
            assert_eq!(answer.json["unrecorded"], json!([]));
        });
    }

    /// A start that no terminal opens is one line, whose command runs the
    /// line that flume prints for it; it ends once the agent starts.
    #[test]
    fn a_start_that_a_person_runs() {
        let unit = Followed {
            repository: "acme/atlas".into(),
            name: "tidy".into(),
            place: "chore--tidy".into(),
            id: None,
            folder: "/my clones/atlas".into(),
            given: None,
        };
        let now = support_now();
        let at = |state: &str, started: &str| -> Place {
            serde_json::from_value(json!({
                "current": "code",
                "stages": [{"name": "code", "state": state, "starts": 1}],
                "agent": {"program": "claude", "started": started, "printed": "claude 'two\nlines'"},
            }))
            .unwrap()
        };
        let mut told = Told::default();
        let said = changes(&mut told, &unit, &at("starting", "no"), &[], now);
        assert_eq!(
            record(&said[0].answer()),
            "waits     tidy  at code  no terminal of flume's opens it, so start it in one: \
             sh -c \"$(flume status chore--tidy --json --repository '/my clones/atlas' | jq -r '.status.places[0].agent.printed')\"\n"
        );
        assert_eq!(
            changes(&mut told, &unit, &at("starting", "no"), &[], now),
            []
        );
        let said = changes(&mut told, &unit, &at("begun", "yes"), &[], now);
        assert_eq!(said[0].change, What::Stage);
    }

    /// Looks at the unit `greeting`, by the statuses and the clone that a
    /// test gives.
    struct Looks {
        unit: Followed,
        told: Told,
        /// The clone's commits past the base, the oldest first.
        branch: Vec<(&'static str, &'static str)>,
        /// Whether the clone gives them.
        gives: bool,
    }

    impl Looks {
        /// Looks at the unit, which makes `claims` hold, of a follow that
        /// launched it where `is_launched` holds.
        fn new(claims: &[&str], is_launched: bool) -> Looks {
            let claims = claims.iter().map(|claim| format!("{claim}@3a91c0d2e8f4"));
            Looks {
                unit: Followed {
                    repository: "acme/atlas".into(),
                    name: "greeting".into(),
                    place: "change--greeting".into(),
                    id: None,
                    folder: "/clones/atlas".into(),
                    given: Some(Given {
                        plans: false,
                        claims: claims.collect(),
                    }),
                },
                told: Told {
                    is_watched: is_launched,
                    ..Told::default()
                },
                branch: Vec::new(),
                gives: true,
            }
        }

        /// What a look `seconds` after the first moment changes.
        fn changes(&mut self, seconds: i64, status: Value) -> Vec<Change> {
            let place: Place = serde_json::from_value(status).unwrap();
            let spans = spans(&self.told, &self.unit, &place).into_iter();
            let written = spans.filter(|_| self.gives).map(|span| {
                let not: Vec<&str> = span.from.as_deref().into_iter().collect();
                let commits = between(&self.branch, &not, &span.head);
                (span, commits)
            });
            let written: Vec<Written> = written.collect();
            let now = support_now() + time::Duration::seconds(seconds);
            changes(&mut self.told, &self.unit, &place, &written, now)
        }

        /// The same as lines.
        fn sees(&mut self, seconds: i64, status: Value) -> String {
            let changes = self.changes(seconds, status);
            changes.iter().map(|each| record(&each.answer())).collect()
        }

        fn line(&self, seconds: i64) -> Option<String> {
            let now = support_now() + time::Duration::seconds(seconds);
            let line = self.told.last_line(now, Duration::from_secs(9));
            line.as_ref().map(words_of)
        }
    }

    /// The status of a place at its one stage `code`, its branch at `head`.
    fn code(state: &str, starts: u32, head: &str) -> Value {
        let end = (state == "delivered").then_some(head);
        at(&[("code", state, starts, end)], "claude", head)
    }

    const FRIENDLY: &str = "a-greeting-is-friendly";

    /// A unit's agent begins with the unit's words, and the rules where the
    /// unit has them.
    #[test]
    fn an_agents_start_with_what_it_was_given() {
        for (claims, given) in [
            (&[FRIENDLY][..], " and the rule a-greeting-is-friendly"),
            (
                &[FRIENDLY, "b", "c"],
                " and the rules a-greeting-is-friendly and 2 more",
            ),
            (&[], ""),
        ] {
            let mut looks = Looks::new(claims, true);
            assert_eq!(
                looks.sees(0, code("begun", 1, "base")),
                format!("code      greeting  a Claude begins, with the unit's words{given}\n")
            );
            assert_eq!(looks.sees(2, code("begun", 1, "base")), "");
            let again = looks.sees(4, code("begun", 2, "base"));
            assert_eq!(again, "code      greeting  a Claude works again\n");
        }
    }

    /// The agent of a later stage was given nothing that Rollway knows.
    #[test]
    fn an_agents_start_at_a_later_stage() {
        let mut looks = Looks::new(&[FRIENDLY], true);
        looks.sees(
            0,
            at(&[("main.propose#1/1", "begun", 1, None)], "claude", A),
        );
        let stages = [
            ("main.propose#1/1", "delivered", 1, Some(A)),
            ("main.apply#1/1", "begun", 1, None),
        ];
        let said = looks.changes(60, at(&stages, "claude", A));
        let start = said.last().unwrap();
        assert_eq!(
            record(&start.answer()),
            "apply     greeting  a Claude begins\n"
        );
        assert_eq!(start.given, None);
    }

    /// A follow that comes later did not see the agent begin, though flume
    /// gives when it did.
    #[test]
    fn an_agents_start_that_a_later_follow_finds() {
        let works =
            "greeting  a Claude works, with the unit's words and the rule a-greeting-is-friendly\n";
        let mut looks = Looks::new(&[FRIENDLY], false);
        let said = looks.sees(0, code("begun", 1, "base"));
        assert_eq!(said, format!("code      {works}"));
        let mut looks = Looks::new(&[FRIENDLY], false);
        let mut place = at(&[("main.code#1/1", "begun", 1, None)], "claude", "base");
        place["statechart"] = json!({"regions": [{
            "region": "main.code.run", "state": "working",
            "since": (support_now() - time::Duration::seconds(60)).unix_timestamp(),
        }]});
        let said = looks.sees(0, place);
        assert_eq!(said, format!("code      {works}"));
        assert_eq!(looks.line(5).unwrap(), "code greeting: at work for 65s");
    }

    /// A fix that a bolt names begins with nothing given.
    #[test]
    fn an_agents_start_at_a_fix() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            one_unit(&host).await;
            world.goes("change--first", &[Step::Lands(A)]);
            let steps = [
                queued("3", json!("under_test")),
                Step::Fixes(mended("live", None)),
                Step::Is(mended("live", None)),
                Step::Is(mended("landed", Some("unsubmitted"))),
                Step::Lands(C),
            ];
            world.goes("bolt--the-bolt", &steps);
            world.goes(FIX, &[works(1), Step::Lands(B)]);
            let (said, _) = followed(&mut host).await;
            let begins = "code      fix/the-bolt-1  a Claude begins\n";
            assert!(said.contains(begins), "{said}");
        });
    }

    /// Each commit that an agent makes between two looks is said once, the
    /// oldest first.
    #[test]
    fn an_agents_commits_between_two_looks() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "greeting")]).await;
            world.0.lock().unwrap().branch =
                vec![(A, "test: greet a friend"), (B, "feat: say hello friend")];
            let steps = [
                Step::Is(code("begun", 1, "base")),
                Step::Is(code("begun", 1, B)),
                Step::Is(code("begun", 1, B)),
                Step::Is(code("delivered", 1, B)),
                Step::Lands(B),
            ];
            world.goes("chore--greeting", &steps);
            let (said, outcome) = followed(&mut host).await;
            assert_eq!(
                said,
                "started   greeting  from main\n\
                 code      greeting  a Claude begins, with the unit's words\n\
                 code      greeting  a Claude wrote: test: greet a friend\n\
                 code      greeting  a Claude wrote: feat: say hello friend\n\
                 code      greeting  a Claude is done, 2 commits in 0s\n\
                 landed    greeting  bbbbbbb on main\n"
            );
            done(outcome);
            // At the start and where the head moved, and at no other look.
            assert_eq!(world.calls("log").len(), 2);
        });
    }

    /// A clone that does not give the commits is asked again at the next
    /// look, also once their stage has ended.
    #[test]
    fn an_agents_commits_that_the_clone_gives_later() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "greeting")]).await;
            {
                let mut state = world.0.lock().unwrap();
                state.branch = vec![(A, "test: greet a friend")];
                state.stops = vec![("log", 1..2)];
            }
            let steps = [
                Step::Is(code("begun", 1, A)),
                Step::Is(code("begun", 1, A)),
                Step::Is(code("begun", 1, A)),
                Step::Lands(A),
            ];
            world.goes("chore--greeting", &steps);
            let (said, _) = followed(&mut host).await;
            assert_eq!(
                said,
                "started   greeting  from main\n\
                 code      greeting  a Claude begins, with the unit's words\n\
                 code      greeting  a Claude wrote: test: greet a friend\n\
                 landed    greeting  aaaaaaa on main\n"
            );
        });

        let mut looks = Looks::new(&[], true);
        looks.branch = vec![(A, "test: greet a friend")];
        looks.sees(0, code("begun", 1, "base"));
        looks.gives = false;
        let end = "code      greeting  a Claude is done, in 4s\n";
        assert_eq!(looks.sees(4, code("delivered", 1, A)), end);
        looks.gives = true;
        let wrote = "code      greeting  a Claude wrote: test: greet a friend\n";
        assert_eq!(looks.sees(8, code("delivered", 1, A)), wrote);
        assert_eq!(looks.sees(12, code("delivered", 1, A)), "");
    }

    /// The tasks done are said at each change of their number, from the
    /// first one done on.
    #[test]
    fn an_agents_tasks() {
        let mut looks = Looks::new(&[], true);
        let mut said = Vec::new();
        for done in [0, 3, 3, 4] {
            let mut place = at(&[("main.apply#1/1", "begun", 1, None)], "claude", "base");
            let tasks = (0..13).map(|n| json!({"text": "a task", "ticked": n < done}));
            place["tasks"] = tasks.collect();
            said.push(looks.sees(0, place));
        }
        assert_eq!(
            said,
            [
                "apply     greeting  a Claude begins, with the unit's words\n",
                "apply     greeting  3 of 13 tasks done\n",
                "",
                "apply     greeting  4 of 13 tasks done\n",
            ]
        );
    }

    #[test]
    fn an_agents_end_with_one_commit() {
        let mut looks = Looks::new(&[], true);
        looks.branch = vec![(A, "feat: say hello friend")];
        looks.sees(0, code("begun", 1, "base"));
        assert_eq!(
            looks.sees(92, code("delivered", 1, A)),
            "code      greeting  a Claude wrote: feat: say hello friend\n\
             code      greeting  a Claude is done, 1 commit in 1m 32s\n"
        );
        assert_eq!(looks.sees(94, code("delivered", 1, A)), "");
    }

    /// No commit is said where the head stands as it did at the start, and
    /// where it moved with no commit that is known, no count.
    #[test]
    fn an_agents_end_with_no_commit() {
        let mut looks = Looks::new(&[], true);
        looks.sees(0, code("begun", 1, "base"));
        let end = "code      greeting  a Claude is done, no commit in 2h 5m\n";
        assert_eq!(looks.sees(7_509, code("delivered", 1, "base")), end);

        let mut looks = Looks::new(&[], true);
        looks.sees(0, code("begun", 1, "base"));
        let end = "code      greeting  a Claude is done, in 45s\n";
        assert_eq!(looks.sees(45, code("delivered", 1, C)), end);
    }

    /// A start that neither a look nor flume gives leaves out the time, and
    /// flume's own is counted from.
    #[test]
    fn an_agents_end_whose_start_nobody_saw() {
        let mut looks = Looks::new(&[], false);
        looks.branch = vec![(A, "feat: say hello friend")];
        looks.sees(0, code("begun", 1, A));
        let end = "code      greeting  a Claude is done, 1 commit\n";
        assert_eq!(looks.sees(92, code("delivered", 1, A)), end);

        let mut looks = Looks::new(&[], false);
        looks.branch = vec![(A, "feat: say hello friend")];
        let mut place = at(&[("main.code#1/1", "begun", 1, None)], "claude", A);
        place["statechart"] = json!({"regions": [{
            "region": "main.code.run", "state": "working",
            "since": (support_now() - time::Duration::seconds(60)).unix_timestamp(),
        }]});
        looks.sees(0, place);
        let stages = [("main.code#1/1", "delivered", 1, Some(A))];
        let end = "code      greeting  a Claude is done, 1 commit in 1m 32s\n";
        assert_eq!(looks.sees(32, at(&stages, "claude", A)), end);
    }

    /// An agent that stopped short is said by what its place waits for.
    #[test]
    fn an_agents_end_that_stops_short() {
        let mut looks = Looks::new(&[], true);
        looks.sees(0, code("begun", 1, "base"));
        let mut place = code("stopped", 1, "base");
        place["waiting_on"] =
            json!({"act": "retry", "stage": "code", "why": "answer", "words": "Which color?"});
        assert_eq!(
            looks.sees(4, place),
            "waits     greeting  at code  Which color?: flume retry change--greeting \
             --stage code --words \"<your answer>\" --repository /clones/atlas\n"
        );
        assert_eq!(looks.line(5), None);
    }

    /// Where one stage ended and the next began between two looks, each
    /// commit is said of its own stage, whose end comes before the next
    /// one's start.
    #[test]
    fn an_agents_end_and_the_next_ones_start() {
        let mut looks = Looks::new(&[], true);
        looks.branch = vec![(A, "docs: propose"), (B, "feat: say hello")];
        let propose = |state, end| ("main.propose#1/1", state, 1, end);
        looks.sees(0, at(&[propose("begun", None)], "claude", "base"));
        let stages = [
            propose("delivered", Some(A)),
            ("main.apply#1/1", "begun", 1, None),
        ];
        assert_eq!(
            looks.sees(10, at(&stages, "claude", B)),
            "propose   greeting  a Claude wrote: docs: propose\n\
             propose   greeting  a Claude is done, 1 commit in 10s\n\
             apply     greeting  a Claude begins\n\
             apply     greeting  a Claude wrote: feat: say hello\n"
        );
    }

    /// The live line counts on, goes before each record, and is gone at the
    /// end; a screen with none gets the records alone.
    #[test]
    fn the_last_line_of_a_follow() {
        for is_terminal in [true, false] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                ticks(&mut host);
                approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                world.goes("chore--tidy", &[works(1), Step::Lands(A)]);
                let records = [
                    "started   tidy  from main\n",
                    "code      tidy  a Claude begins, with the unit's words\n",
                    "landed    tidy  aaaaaaa on main\n",
                ];
                if !is_terminal {
                    let (said, _) = followed(&mut host).await;
                    assert_eq!(said, records.concat());
                    return;
                }
                let (mut screen, shown) = terminal(pending());
                done(follow(&mut host, None, &mut screen).await);
                drop(screen);
                let shown = shown.lock().unwrap().clone();
                let lines: Vec<&str> = shown.iter().flatten().map(String::as_str).collect();
                let counts = ["code tidy: at work for 0s", "code tidy: at work for 1s"];
                assert!(
                    lines.starts_with(&[&records[..2], &counts].concat()),
                    "{lines:?}"
                );
                let last = shown
                    .iter()
                    .rposition(|each| each.as_deref() == Some(records[2]));
                assert_eq!(shown[last.unwrap() - 1], None);
                assert_eq!(shown.last(), Some(&None));
            });
        }
    }

    /// A record begins with its word, in color and in plain text: the word is
    /// what an eye and a search find, and no mark stands before it.
    #[test]
    fn a_record_keeps_its_first_word() {
        let of = |change: What, command: Option<&str>| Change {
            stage: Some("code".into()),
            branch: Some("main".into()),
            commit: Some(A.into()),
            command: command.map(str::to_owned),
            ..Change::of("example/anchor", "tidy", change)
        };
        for (change, word) in [
            (of(What::Started, None), "started"),
            (of(What::Done, None), "code"),
            (of(What::UnderTest, None), "checks"),
            (of(What::SentBack, None), "sent back"),
            (of(What::Landed, None), "landed"),
            (of(What::Waits, Some("flume retry chore--tidy")), "waits"),
        ] {
            let page = change.page();
            let (plain, color) = (
                weir_terminal::Look::plain(80),
                weir_terminal::Look::color(80),
            );
            for look in [plain, color] {
                let line = page.render(&look);
                assert!(line.starts_with(&format!(" {word:<9} tidy")), "{line:?}");
                // A command alone has a color.
                let is_dressed = look == color && change.command.is_some();
                assert_eq!(line.contains('\u{1b}'), is_dressed, "{line:?}");
            }
        }
    }

    /// The live line of an agent at work, with and without a known start,
    /// and of one that waits for what it started last. Where no start is
    /// known it says how long the command has watched.
    #[test]
    fn the_live_line_of_an_agent() {
        let mut looks = Looks::new(&[], true);
        looks.sees(0, code("begun", 1, "base"));
        let line = |looks: &Looks| looks.line(130).unwrap();
        assert_eq!(line(&looks), "code greeting: at work for 130s");
        let mut late = Looks::new(&[], false);
        late.sees(0, code("begun", 1, "base"));
        assert_eq!(line(&late), "code greeting: at work, watched for 9s");

        let since = |seconds: i64| {
            (support_now() + time::Duration::seconds(130 - seconds)).unix_timestamp()
        };
        let suite = json!({"id": "2", "description": "run the suite", "since": since(275)});
        let listener = json!({"id": "1", "description": "listen", "since": since(900)});
        let unnamed = json!({"id": "3", "description": null, "since": since(275)});
        for (tasks, waits) in [
            (json!([suite]), " 275s ago: run the suite"),
            (json!([unnamed]), " 275s ago"),
            (json!([suite, listener]), " 275s ago: run the suite"),
            (json!([]), ", watched for 9s"),
        ] {
            let mut place = code("begun", 1, "base");
            place["agent"]["state"] = json!("waiting");
            place["agent"]["own_work"] = json!("yes");
            place["agent"]["own_tasks"] = tasks;
            looks.sees(120, place);
            let expected = format!("code greeting: waits for what it started{waits}");
            assert_eq!(line(&looks), expected);
        }
    }

    /// Of several agents the last line is that of the one at work longest.
    #[test]
    fn the_last_line_of_several_agents() {
        let doing = |unit: &str, began: Option<i64>| Doing {
            unit: unit.into(),
            stage: "code".into(),
            began: began.map(|began| support_now() + time::Duration::seconds(began)),
            waits: None,
        };
        let all = [
            doing("late", Some(30)),
            doing("unknown", None),
            doing("first", Some(10)),
        ];
        let line = |doing: &[Doing]| {
            last_line(
                doing.iter(),
                support_now() + time::Duration::seconds(60),
                Duration::ZERO,
            )
            .as_ref()
            .map(words_of)
        };
        let expected = "code first: at work for 50s, and 2 more agents run";
        assert_eq!(line(&all).as_deref(), Some(expected));
        let expected = "code late: at work for 30s, and 1 more agent runs";
        assert_eq!(line(&all[..2]).as_deref(), Some(expected));
        assert_eq!(line(&[]), None);
    }

    const SLOWLY: &str = "Flume is slow to answer; asked again in 30 s\n";
    const GOES_ON: &str = "Flume is slow to answer; the work goes on\n";

    /// A follow of the unit `tidy`, whose place goes by `steps`, where the
    /// calls `stops` get no answer in time.
    async fn slowly(
        kit: &Kit,
        steps: &[Step],
        stops: Vec<(&'static str, std::ops::Range<usize>)>,
    ) -> (String, Outcome, World) {
        let (mut host, world) = host(kit);
        approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
        world.goes("chore--tidy", steps);
        world.0.lock().unwrap().stops = stops;
        let (said, outcome) = followed(&mut host).await;
        (said, outcome, world)
    }

    /// One status that gets no answer in time is said once, and asked again
    /// after 30 seconds.
    #[test]
    fn a_slow_flume_at_one_status() {
        kit::run(Setup::default(), |kit| async move {
            let start = Instant::now();
            let steps = [works(1), Step::Slow, works(1), Step::Lands(A)];
            let (said, outcome, _) = slowly(&kit, &steps, Vec::new()).await;
            assert_eq!(
                said,
                format!(
                    "started   tidy  from main\n\
                     code      tidy  a Claude begins, with the unit's words\n\
                     {GOES_ON}landed    tidy  aaaaaaa on main\n"
                )
            );
            done(outcome);
            assert!(start.elapsed() >= SLOW, "{:?}", start.elapsed());
        });
    }

    /// In a terminal the last line says it.
    #[test]
    fn a_slow_flume_in_a_terminal() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            world.goes("chore--tidy", &[Step::Slow, Step::Lands(A)]);
            let (mut screen, shown) = terminal(pending());
            done(follow(&mut host, None, &mut screen).await);
            let shown = shown.lock().unwrap().clone();
            let line = format!("{SLOW_WORK}, slow for ");
            let mut lines = shown.iter().flatten();
            assert!(lines.any(|each| each.starts_with(&line)), "{shown:?}");
            assert!(!shown.contains(&Some(GOES_ON.to_owned())), "{shown:?}");
        });
    }

    /// A place whose status never comes in time hides no other unit, which
    /// is said and lands.
    #[test]
    fn a_slow_flume_at_one_of_two_units() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let units = [no_bolt(&id(0xc1), "slow"), no_bolt(&id(0xc2), "tidy")];
            approved(&host, id(0xa1), &[], &units).await;
            world.goes("chore--slow", &[Step::Slow]);
            world.goes("chore--tidy", &[works(1), works(1), Step::Lands(A)]);
            let (mut screen, told) = screen(tokio::time::sleep(Duration::from_secs(600)));
            follow(&mut host, None, &mut screen).await.unwrap();
            let told = told.lock().unwrap();
            let said: String = records(&told);
            for line in [
                GOES_ON,
                "code      tidy  a Claude begins, with the unit's words\n",
                "landed    tidy  aaaaaaa on main\n",
            ] {
                assert!(said.contains(line), "{line}: {said}");
            }
            assert_eq!(said.matches("Flume is slow").count(), 1, "{said}");
            assert!(!said.contains("not recorded"), "{said}");
        });
    }

    /// A flume that takes 60 seconds for whatever it says of a place, with
    /// three units at work: each is started, said and landed, its slowness is
    /// said once, and nothing reads as lost. The third unit's question comes
    /// late and holds back neither of the others.
    #[test]
    fn a_slow_flume_with_three_units_at_work() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let names = ["one", "two", "asks"];
            let units: Vec<Value> = (1..)
                .zip(names)
                .map(|(n, name)| no_bolt(&id(0xc0 + n), name))
                .collect();
            approved(&host, id(0xa1), &[], &units).await;
            let late = Duration::from_secs(60);
            answers_after(late);
            {
                let mut state = world.0.lock().unwrap();
                (state.takes, state.line_takes) = (Some(late), Some(late));
            }
            let asks = Step::Is(json!({"waiting_on": {
                "act": "retry", "stage": "code", "why": "answer", "words": "Which color?",
            }}));
            world.goes("chore--one", &[works(1), Step::Lands(A)]);
            world.goes("chore--two", &[works(1), works(1), Step::Lands(B)]);
            world.goes("chore--asks", &[asks, works(2), Step::Lands(C)]);
            let (said, outcome) = followed(&mut host).await;
            answers_after(Duration::ZERO);
            done(outcome);
            for (name, commit) in names.into_iter().zip(["aaaaaaa", "bbbbbbb", "ccccccc"]) {
                for line in [
                    format!("started   {name}  from main\n"),
                    format!("code      {name}  a Claude "),
                    format!("landed    {name}  {commit} on main\n"),
                ] {
                    assert_eq!(said.matches(&line).count(), 1, "{line}: {said}");
                }
            }
            assert!(
                said.contains("at code  Which color?: flume retry"),
                "{said}"
            );
            assert_eq!(said.matches("Flume is slow").count(), 1, "{said}");
            for lost in ["not recorded", "not read", "not started", "still going"] {
                assert!(!said.contains(lost), "{lost}: {said}");
            }
            assert_eq!(world.launched().len(), 3);
        });
    }

    /// A place that works on is asked for by its one line alone: its whole
    /// status is read where the line changes.
    #[test]
    fn a_place_that_works_on_is_asked_for_in_short() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let mut steps = vec![works(1); 6];
            steps.extend([works(2), works(2), Step::Lands(A)]);
            world.goes("chore--tidy", &steps);
            done(followed(&mut host).await.1);
            let reads = world.calls("status");
            let whole = reads.iter().filter(|call| call[2] != "--line");
            assert_eq!(whole.count(), 2, "{reads:?}");
        });
    }

    /// A start that flume made and Rollway did not read, as it was stopped
    /// in between, is in the plan with the next pass, by one launch.
    #[test]
    fn a_start_that_no_pass_read() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            world.0.lock().unwrap().stops = vec![("launches", 2..3)];
            let first = run::run(&mut host, None).await.unwrap();
            assert_eq!(first.json["unrecorded"][0]["name"], "tidy");
            let next = "Flume is slow to answer; the next pass reads it again and records it";
            assert!(first.text().contains(next), "{}", first.text());
            let second = run::run(&mut host, None).await.unwrap();
            assert_eq!(second.json["started"][0]["name"], "tidy");
            assert_eq!(second.json["unrecorded"], json!([]));
            assert_eq!(world.launched(), ["chore--tidy"]);
        });
    }

    /// A read after a launch, a clone and a first read that get no answer
    /// in time: each is said once, and a later pass starts the unit or
    /// records its start, by one launch in the end.
    #[test]
    fn a_slow_flume_at_a_pass() {
        for stops in [("launches", 2..3), ("clone", 1..2), ("launches", 1..2)] {
            kit::run(Setup::default(), move |kit| async move {
                let steps = [works(1), Step::Lands(A)];
                let (said, outcome, world) = slowly(&kit, &steps, vec![stops.clone()]).await;
                assert_eq!(
                    said,
                    format!(
                        "{SLOWLY}started   tidy  from main\n\
                         code      tidy  a Claude begins, with the unit's words\n\
                         landed    tidy  aaaaaaa on main\n"
                    ),
                    "{stops:?}"
                );
                done(outcome);
                assert_eq!(world.calls("launch").len(), 1, "{stops:?}");
            });
        }
    }

    /// Where flume answers nothing for 30 minutes the follow ends, and says
    /// how it goes on.
    #[test]
    fn a_slow_flume_that_stays_silent() {
        kit::run(Setup::default(), |kit| async move {
            let start = Instant::now();
            let never = [("launches", 3..usize::MAX), ("status", 2..usize::MAX)];
            let (said, outcome, _) = slowly(&kit, &[works(1)], never.to_vec()).await;
            assert_eq!(said.matches("Flume is slow").count(), 1, "{said}");
            assert!(!said.contains("not recorded"), "{said}");
            let words = left(outcome);
            assert_eq!(words.matches("not recorded").count(), 1, "{words}");
            for part in ["What runs goes on", "rollway run --follow"] {
                assert!(words.contains(part), "{part}: {words}");
            }
            let took = start.elapsed();
            assert!(took >= SILENT && took < SILENT + SLOW * 2, "{took:?}");
        });
    }

    /// The other yes of a test: the unit `later`, approved.
    async fn later(host: &Host) {
        approved(host, id(0xa2), &[], &[no_bolt(&id(0xc2), "later")]).await;
    }

    async fn count(host: &Host) -> u64 {
        host.store.reading(|reading| reading.count()).await.unwrap()
    }

    /// The lines of the drive's file that `is` holds for.
    fn lines(host: &Host, is: fn(&Line) -> bool) -> Vec<Line> {
        let mut lines = Reader::of(&host.store.run().unwrap()).new_lines();
        lines.retain(is);
        lines
    }

    /// `rollway run` beside a follow says that a run is at work, asks flume
    /// nothing and writes nothing; one of another drive makes its pass, and
    /// so does one once the follow has ended.
    #[test]
    fn a_run_at_work_and_a_single_pass() {
        kit::run(Setup::default(), |kit| async move {
            let (mut first, world) = host(&kit);
            let (mut beside, others) = host(&kit);
            let (mut theirs, away) = host(&kit);
            let (data, state) = (kit.data().to_path_buf(), kit.state().to_path_buf());
            let drive = weir_resident::store::DriveId::new("d1").unwrap();
            let build = crate::store::open::tests::build();
            theirs.store = DriveStore::new(Some(data), Some(state), drive, None, build);
            approved(&first, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            world.goes(
                "chore--tidy",
                &[works(1), works(1), works(1), Step::Lands(A)],
            );
            let passes = async {
                tokio::time::sleep(Duration::from_secs(1)).await;
                let before = count(&beside).await;
                let answer = run::run(&mut beside, None).await.unwrap();
                assert_eq!(count(&beside).await, before);
                assert_eq!(answer.json["at_work"], true);
                assert_eq!(answer.json["next"], json!(["rollway run --follow"]));
                assert_eq!(answer.json["started"], json!([]));
                assert!(
                    answer.text().starts_with(&flat("a run is at work")),
                    "{}",
                    answer.text()
                );
                assert!(others.0.lock().unwrap().calls.is_empty());

                let answer = run::run(&mut theirs, None).await.unwrap();
                assert_eq!(answer.json["at_work"], Value::Null);
                assert_eq!(away.calls("launches").len(), 1);
            };
            let ((_, outcome), ()) = tokio::join!(followed(&mut first), passes);
            done(outcome);
            let answer = run::run(&mut beside, None).await.unwrap();
            assert!(
                answer.text().starts_with(&flat("nothing to do")),
                "{}",
                answer.text()
            );
        });
    }

    /// The file of a follow holds what `--json` prints, with a slow flume as
    /// one record also where the screen has a last line; and one that cannot
    /// be written stops no pass.
    #[test]
    fn the_file_of_a_follow() {
        for is_terminal in [false, true] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                one_unit(&host).await;
                let steps = [works(1), Step::Slow, works(1), Step::Lands(A)];
                world.goes("change--first", &steps);
                world.goes("bolt--the-bolt", &[Step::Lands(C)]);
                let (mut screen, told) = screen(pending());
                if is_terminal {
                    screen.last = Some(Box::new(|_| {}));
                }
                let answer = follow(&mut host, None, &mut screen).await.unwrap();
                let told = told.lock().unwrap();
                let printed: Vec<Value> = told.iter().map(|each| each.json.clone()).collect();
                let is_slow = |value: &&Value| value["change"] == "slow";
                assert_eq!(
                    printed.iter().filter(is_slow).count(),
                    usize::from(!is_terminal)
                );
                let records = lines(&host, |line| matches!(line, Line::Record(..)));
                let mut kept = records.iter().map(|line| match line {
                    Line::Record(_, value) => value.clone(),
                    _ => unreachable!(),
                });
                let kept: Vec<Value> = kept.by_ref().collect();
                assert_eq!(kept.iter().filter(is_slow).count(), 1);
                let rest = |of: &[Value]| -> Vec<Value> {
                    of.iter().filter(|each| !is_slow(each)).cloned().collect()
                };
                assert_eq!(rest(&kept), rest(&printed));
                let file = lines(&host, |_| true);
                assert!(matches!(&file[0], Line::Read(read) if read.yes == 2));
                assert_eq!(file.last(), Some(&Line::Last(answer.json)));
                let does = |line: &Line| matches!(line, Line::Doing(does) if !does.is_empty());
                assert_eq!(file.iter().filter(|line| does(line)).count(), 1);
            });
        }
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            world.goes("chore--tidy", &[works(1), Step::Lands(A)]);
            let folder = host.store.run().unwrap();
            std::fs::create_dir_all(folder.path().join("lines.jsonl")).unwrap();
            let (said, outcome) = followed(&mut host).await;
            assert!(
                said.ends_with("landed    tidy  aaaaaaa on main\n"),
                "{said}"
            );
            done(outcome);
        });
    }

    /// A yes that is given while the first unit works, and one while flume
    /// is slow: the next look finds it, and its unit starts while the first
    /// still works. The follow's own writes bring no look at the store that
    /// finds something.
    #[test]
    fn a_second_yes_while_a_unit_works() {
        for (is_slow, at_most) in [(false, 10), (true, 32)] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut follows, world) = host(&kit);
                let (gives, _) = host(&kit);
                approved(&follows, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                let mut steps = vec![works(1); 8];
                if is_slow {
                    steps.insert(1, Step::Slow);
                }
                steps.push(Step::Lands(A));
                world.goes("chore--tidy", &steps);
                world.goes("chore--later", &[works(1), Step::Lands(B)]);
                let yes = async {
                    tokio::time::sleep(Duration::from_secs(5)).await;
                    assert_eq!(world.launched(), ["chore--tidy"]);
                    later(&gives).await;
                    let start = Instant::now();
                    while world.launched().len() < 2 {
                        tokio::time::sleep(Duration::from_millis(100)).await;
                    }
                    let took = start.elapsed();
                    assert!(took <= Duration::from_secs(at_most), "{took:?}");
                };
                let ((said, outcome), ()) = tokio::join!(followed(&mut follows), yes);
                done(outcome);
                assert_eq!(world.launched(), ["chore--tidy", "chore--later"]);
                let at = |line: &str| said.find(line).unwrap_or_else(|| panic!("{line}: {said}"));
                assert!(at("started   later") < at("landed    tidy"), "{said}");
                let reads = lines(&follows, |line| matches!(line, Line::Read(_)));
                assert_eq!(reads.len(), 2, "{reads:?}");
            });
        }
    }

    /// Rollway's store held by another at one look is said once, and the
    /// follow goes on.
    #[test]
    fn a_second_yes_past_a_held_store() {
        kit::run(Setup::default(), |kit| async move {
            let (mut follows, world) = host(&kit);
            let (gives, _) = host(&kit);
            let short = Duration::from_secs(1);
            follows.store = follows.store.clone().waiting(short, short);
            approved(&follows, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let mut steps = vec![works(1); 9];
            steps.push(Step::Lands(A));
            world.goes("chore--tidy", &steps);
            world.goes("chore--later", &[works(1), Step::Lands(B)]);
            let holds = async {
                tokio::time::sleep(Duration::from_secs(5)).await;
                let folders = crate::store::open::tests::folders(&kit);
                let drive = crate::drive::local();
                let held = crate::store::open::open(
                    &folders,
                    crate::store::open::tests::build(),
                    &drive,
                    None,
                    kit.tasks().tracker(),
                    kit.tasks().token().child_token(),
                );
                let held = held.await.unwrap();
                tokio::time::sleep(Duration::from_secs(25)).await;
                held.shut().await.unwrap();
                later(&gives).await;
            };
            let ((said, outcome), ()) = tokio::join!(followed(&mut follows), holds);
            done(outcome);
            assert_eq!(said.matches("Rollway's store").count(), 1, "{said}");
            assert_eq!(world.launched(), ["chore--tidy", "chore--later"]);
        });
    }

    /// The time of day is 8 hours later at one look, and flume is slow at
    /// it: the follow goes on, and launches nothing twice.
    #[test]
    fn a_computer_that_slept() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let start = Instant::now();
            host.clock = Box::new(move || {
                let slept = if start.elapsed() > Duration::from_secs(3) {
                    8
                } else {
                    0
                };
                support_now() + start.elapsed() + time::Duration::hours(slept)
            });
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let steps = [works(1), works(1), Step::Slow, works(1), Step::Lands(A)];
            world.goes("chore--tidy", &steps);
            let (said, outcome) = followed(&mut host).await;
            assert_eq!(
                said,
                format!(
                    "started   tidy  from main\n\
                     code      tidy  a Claude begins, with the unit's words\n\
                     {GOES_ON}landed    tidy  aaaaaaa on main\n"
                )
            );
            done(outcome);
            assert!((host.clock)() - support_now() > time::Duration::hours(8));
            assert_eq!(world.launched(), ["chore--tidy"]);
        });
    }

    /// The run for a yes, in the background, and its outcome.
    async fn followed_for(host: &mut Host, yes: i64) -> Outcome {
        let (mut screen, _) = screen(pending());
        let day = Duration::from_secs(86_400);
        let follow = follow_for(host, None, yes, &mut screen);
        tokio::time::timeout(day, follow).await.unwrap()
    }

    async fn newest(host: &Host) -> i64 {
        let newest = host.store.reading(|reading| reading.newest_yes());
        newest.await.unwrap()
    }

    /// A yes after the last pass of a run, which has written its last value
    /// and still holds the lock; and one beside a single pass, which writes
    /// no line: the run of the yes begins once the lock is free.
    #[test]
    fn no_yes_is_lost_beside_what_ends() {
        for is_run in [true, false] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                let folder = host.store.run().unwrap();
                let held = folder.take().await.unwrap().unwrap();
                if is_run {
                    let mut lines = Lines::of(&folder);
                    lines.read(&Read::default());
                    lines.write(&json!({"done": true}));
                }
                later(&host).await;
                world.goes("chore--later", &[works(1), Step::Lands(B)]);
                let yes = newest(&host).await;
                let ends = async {
                    tokio::time::sleep(Duration::from_secs(3)).await;
                    assert!(world.launched().is_empty());
                    drop(held);
                };
                let (outcome, ()) = tokio::join!(followed_for(&mut host, yes), ends);
                done(outcome);
                assert_eq!(world.launched(), ["chore--later"]);
            });
        }
    }

    /// A yes that the run at work reads: its own run ends with no call of
    /// flume.
    #[test]
    fn no_yes_is_lost_that_a_run_reads() {
        kit::run(Setup::default(), |kit| async move {
            let (mut first, world) = host(&kit);
            let (mut second, others) = host(&kit);
            approved(&first, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let mut steps = vec![works(1); 6];
            steps.push(Step::Lands(A));
            world.goes("chore--tidy", &steps);
            world.goes("chore--later", &[works(1), Step::Lands(B)]);
            let yes = async {
                tokio::time::sleep(Duration::from_secs(5)).await;
                later(&second).await;
                let yes = newest(&second).await;
                let answer = followed_for(&mut second, yes).await.unwrap();
                assert_eq!(answer.json["done"], false);
                assert!(second.store.run().unwrap().is_held());
            };
            let ((_, outcome), ()) = tokio::join!(followed(&mut first), yes);
            done(outcome);
            assert_eq!(world.launched(), ["chore--tidy", "chore--later"]);
            assert!(others.0.lock().unwrap().calls.is_empty());
        });
    }

    /// Two yeses with no run at work, and a run for each: one of them does
    /// the work of both.
    #[test]
    fn no_yes_is_lost_of_two_at_once() {
        kit::run(Setup::default(), |kit| async move {
            let (mut first, world) = host(&kit);
            let (mut second, _) = host(&kit);
            second.run = Box::new(world.clone());
            approved(&first, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let one = newest(&first).await;
            later(&first).await;
            let two = newest(&first).await;
            assert!(one < two);
            world.goes("chore--tidy", &[works(1), Step::Lands(A)]);
            world.goes("chore--later", &[works(1), Step::Lands(B)]);
            let (one, two) = tokio::join!(
                followed_for(&mut first, one),
                followed_for(&mut second, two)
            );
            let whole = [one, two].map(|outcome| outcome.unwrap().json["done"] == true);
            assert_eq!(whole.iter().filter(|whole| **whole).count(), 1);
            let mut launched = world.launched();
            launched.sort();
            assert_eq!(launched, ["chore--later", "chore--tidy"]);
        });
    }

    /// A yes of a store begun anew, whose number is less than the last that
    /// the old store's run read: its run begins where the lock is free, and
    /// once it is free where a single pass holds it.
    #[test]
    fn no_yes_is_lost_of_a_store_begun_anew() {
        for is_held in [false, true] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                two_units(&host).await;
                approved(&host, id(0xa3), &[], &[no_bolt(&id(0xc3), "tidy")]).await;
                let folder = host.store.run().unwrap();
                let old = newest(&host).await;
                let held = folder.take().await.unwrap();
                Lines::of(&folder).read(&StoreRead::read(&host).await.unwrap());
                assert_eq!(folder.last_read().unwrap().yes, old);
                begins_anew(&kit);
                later(&host).await;
                world.goes("chore--later", &[works(1), Step::Lands(B)]);
                let yes = newest(&host).await;
                assert!(yes < old);
                let held = held.filter(|_| is_held);
                let ends = async {
                    tokio::time::sleep(Duration::from_secs(3)).await;
                    assert_eq!(world.launched().is_empty(), held.is_some());
                    drop(held);
                };
                let (outcome, ()) = tokio::join!(followed_for(&mut host, yes), ends);
                done(outcome);
                assert_eq!(world.launched(), ["chore--later"]);
            });
        }
    }

    /// A store begun anew, and a yes of it, while a run works for the old one:
    /// that run starts the yes's unit, and the run for the yes ends.
    #[test]
    fn no_yes_is_lost_of_a_store_begun_anew_under_a_run() {
        kit::run(Setup::default(), |kit| async move {
            let (mut first, world) = host(&kit);
            let (mut second, others) = host(&kit);
            two_units(&first).await;
            approved(&first, id(0xa3), &[], &[no_bolt(&id(0xc3), "tidy")]).await;
            world.goes("chore--tidy", &[works(1)]);
            world.goes("change--first", &[works(1)]);
            world.goes("chore--later", &[works(1), Step::Lands(B)]);
            let yes = async {
                tokio::time::sleep(Duration::from_millis(5500)).await;
                begins_anew(&kit);
                later(&second).await;
                let yes = newest(&second).await;
                let answer = followed_for(&mut second, yes).await.unwrap();
                assert_eq!(answer.json["done"], false);
            };
            let ((_, outcome), ()) = tokio::join!(followed(&mut first), yes);
            done(outcome);
            assert_eq!(world.launched().last().unwrap(), "chore--later");
            assert!(others.0.lock().unwrap().calls.is_empty());
        });
    }

    /// The fields that a record has beside those that `fields` gives.
    fn whole(fields: Value) -> Value {
        let mut whole = json!({
            "repository": "acme/atlas", "unit": "greeting", "change": null, "stage": null,
            "words": null, "branch": null, "commit": null, "command": null, "agent": null,
            "given": null, "subject": null, "tasks": null, "commits": null,
            "started_at": null, "finished_at": null, "asks_again_at": null,
        });
        for (field, value) in fields.as_object().unwrap() {
            whole[field.as_str()] = value.clone();
        }
        whole
    }

    /// A change as `--json` gives it: one object, with each of its members.
    #[test]
    fn a_change_as_json() {
        let change = Change {
            branch: Some("main".into()),
            commit: Some(A.into()),
            ..Change::of("acme/atlas", "tidy", What::Landed)
        };
        assert_eq!(
            change.answer().json,
            whole(json!({"unit": "tidy", "change": "landed", "branch": "main", "commit": A}))
        );
    }

    /// The records of an agent as `--json` gives them: its start, a commit,
    /// the tasks and its end; and that of a slow flume.
    #[test]
    fn an_agent_as_json() {
        let mut looks = Looks::new(&[FRIENDLY], true);
        looks.branch = vec![(A, "feat: say hello friend")];
        let mut said = looks.changes(0, code("begun", 1, "base"));
        let mut place = code("delivered", 1, A);
        place["tasks"] = json!([{"ticked": true}, {"ticked": false}]);
        said.extend(looks.changes(92, place));
        let said: Vec<Value> = said.iter().map(|each| each.answer().json).collect();
        let of = |fields: Value| {
            let mut whole = whole(fields);
            whole["stage"] = json!("code");
            whole["agent"] = json!("claude");
            whole
        };
        assert_eq!(
            said,
            [
                of(json!({
                    "change": "stage",
                    "words": "a Claude begins, with the unit's words and the rule a-greeting-is-friendly",
                    "given": {"words": true, "claims": ["a-greeting-is-friendly@3a91c0d2e8f4"]},
                    "started_at": "2026-12-11T09:00:00Z",
                })),
                of(json!({
                    "change": "wrote", "words": "a Claude wrote: feat: say hello friend",
                    "subject": "feat: say hello friend", "commit": A,
                })),
                of(json!({
                    "change": "tasks", "words": "1 of 2 tasks done",
                    "tasks": {"done": 1, "total": 2},
                })),
                of(json!({
                    "change": "done", "words": "a Claude is done, 1 commit in 1m 32s",
                    "commits": 1,
                    "started_at": "2026-12-11T09:00:00Z", "finished_at": "2026-12-11T09:01:32Z",
                })),
            ]
        );
    }

    /// The record of a slow flume as `--json` gives it.
    #[test]
    fn a_slow_flume_as_json() {
        kit::run(Setup::default(), |_| async move {
            let (mut screen, told) = screen(async {});
            let mut silence = Silence::new();
            silence.wait(&mut screen, &support_now).await;
            let expected = whole(json!({
                "repository": "", "unit": "flume", "change": "slow",
                "words": SLOWLY.trim_end(), "asks_again_at": "2026-12-11T09:00:30Z",
            }));
            assert_eq!(told.lock().unwrap()[0].json, expected);
        });
    }
}

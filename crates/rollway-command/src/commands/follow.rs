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
//! one that it read, which give the place of each launch and each end, and
//! what the places of the plan that run do, those alone, after 2 seconds, and up to 10 where
//! nothing changes. Each place is read in a task of its own, in flume's
//! short form where that says enough ([`super::places`]), so a slow place
//! holds back no other and no launch. It reads from the host's clone the
//! commits of a branch whose head moved ([`commits::new`]), and asks sluice
//! once for each submission that failed which checks failed it. At each look
//! it reads how far Rollway's own store moved too, so that a yes that is given
//! meanwhile starts its work. It needs nothing that it keeps: what it says
//! comes from flume's store, the clone and Rollway's store, so one stopped at
//! any point and started again starts no unit twice.
//!
//! A stage that a restart of the computer or a sign-out cut off waits for no
//! person: the follow has flume start it again ([`Reads::start_again`]) and says
//! once that the work goes on. Only where flume keeps refusing that, or the
//! question stands for 30 minutes, does the place wait for the person, with why.
//!
//! One follow of a drive makes passes at a time, under the drive's lock
//! ([`crate::background`]), whoever started it: a person, the service
//! manager, or a yes, which starts it in the background. It writes what it
//! says to the drive's file, and a second `rollway run --follow` prints
//! that ([`super::watch`]) and asks flume nothing.
//!
//! In a terminal the last line of a [`Screen`], the look's live line, counts
//! how many agents work, how long the first of them has, and how many places
//! wait, for the person, for an agent or for the end of a hold
//! (each-wait-names-whom-or-what-it-waits-on). A place on hold asks nothing:
//! its record says who holds it, until when and why, with no command. While
//! flume is slow with a place, [`SLOW_WORK`] says so once. Where it does not
//! answer a pass or the read of its launches in time, that is asked again after
//! 30 seconds, and [`Silence`] says so and ends the waiting once flume answered
//! nothing for 30 minutes. A flume whose host is not up at the first read is
//! waited for the same way, and a launch that its host did not answer is asked
//! for again.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::Duration;

use rollway_rules::cut_off::CutOff;
use rollway_rules::records::branch;
use rollway_rules::{
    held_back, waits_for_approval, BoltPlace, BoltStage, Due, NewWork, Unit, UnitState,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use tokio::time::Instant;
use weir_terminal::{LiveLine, Page};

use super::amendments::Became;
use super::back;
use super::bolts::{approval_awaited, as_told, drops, goal_of, is_unasked, Bolts, OfMerge};
use super::idle::Idle;
use super::places::{self, Endings, Found, Reads};
use super::plan::name_in;
use super::record::{rules, Again, Asks, Doing, Now, Shown, Works};
use super::run::{has_canceled, has_no_cloud, pass, Clones, Made, Named, Unmade, LANDED};
use super::watch::{self, Beside};
use super::{
    goes_on, is_kept, last_value, moment, next_command, refused_of, time_of_day, Answer, Host,
    Outcome, Refused, FOLLOW, WAITING,
};
use crate::background::{Lines, Lock, Read, Settled, Yes};
use crate::commits::{self, Commit, Span};
use crate::flume::{self, stage_name, CutOffStage, Fix, Held, Place, Queued, Waiting};
use crate::new_work;
use crate::pages;
use crate::sheet::title_of;
use crate::store::drive_store::Reading;
use crate::store::through::News;

/// How long a look waits for the next where something changed.
const SOON: Duration = Duration::from_secs(2);

/// How long it waits at most, where nothing changes.
const LATE: Duration = Duration::from_secs(10);

/// How long it waits after a read that flume did not answer in time.
pub(super) const SLOW: Duration = Duration::from_secs(30);

/// How long after a pass the next one is made where an amendment waits, a unit
/// waits for Boom, or the drive is joining a cloud: what they wait for, such as an
/// accept in Boom, an answer of it or the end of the join, is in no store that a look
/// reads.
const AGAIN: Duration = Duration::from_secs(60);

/// That flume is slow while nothing waits for it.
pub(super) const SLOW_WORK: &str = "Flume is slow to answer; the work goes on";

/// How long flume may answer nothing before the waiting ends.
pub(super) const SILENT: Duration = Duration::from_secs(30 * 60);

/// How often the last line of a terminal is drawn, so that its mark turns.
const TICK: Duration = Duration::from_millis(100);

/// The note of the last line of a run.
const STOPS: &str = "Ctrl-C: nothing new starts, begun work goes on";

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
    pub(super) fn new(before: impl Into<String>, time: Duration, after: impl Into<String>) -> Live {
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

/// Prints a page that a terminal with color alone gives.
pub type Head = Box<dyn FnMut(&Page)>;

/// Draws the last line of a terminal in place, or takes it away.
pub type Last = Box<dyn FnMut(Option<&Live>)>;

/// Where a command says its lines as it goes, and what stops its waiting.
/// Its last line is gone once it is dropped.
pub struct Screen {
    /// Says one record or more, as pages or as JSON.
    pub say: Box<dyn FnMut(&Answer)>,
    /// Prints what stands above the records, or none where they do not go to
    /// a terminal with color.
    pub head: Option<Head>,
    /// The last line, which says what goes on now, or none where the lines
    /// go to a file, to a pipe or to a program.
    pub last: Option<Last>,
    /// The drive's file of a run's lines, which the windows that watch it
    /// print, or none where the command is no run.
    pub lines: Option<Lines>,
    /// The news of the drive that a resident tells, or none where the command hears
    /// none.
    pub news: Option<News>,
    /// Ends once the person stops the waiting.
    pub stop: Pin<Box<dyn Future<Output = ()>>>,
}

impl Screen {
    /// Says `answer` in the place of the last line, and in the run's file.
    pub(crate) fn says(&mut self, answer: &Answer) {
        self.clear();
        let record = answer.record.as_ref();
        self.keeps(&record.map_or_else(|| answer.json.clone(), |record| record.line()));
        (self.say)(answer);
    }

    /// Says how much a run works on, above its records.
    pub(super) fn opens(&mut self, works: &Works) {
        if let Some(lines) = &mut self.lines {
            lines.opens(works);
        }
        self.clear();
        if let (Some(head), Some(page)) = (&mut self.head, works.page()) {
            head(&page);
        }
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
        self.stopped_by(end, end, line).await
    }

    /// The same, before the next look at the plan's work, which news brings on: it then
    /// comes [`SOON`] after the last at the earliest. News decides nothing but when the
    /// look is made (news-from-outside-wakes-a-tool-and-decides-nothing).
    async fn stopped_before_a_look(
        &mut self,
        time: Duration,
        line: &dyn Fn() -> Option<Live>,
    ) -> bool {
        let now = Instant::now();
        let stopped = self.stopped_by(now + time, now + time.min(SOON), line);
        let stopped = stopped.await;
        // What comes during the look brings the next one on.
        if let Some(news) = &mut self.news {
            news.is_heard();
        }
        stopped
    }

    /// Waits until `end`, or until `soonest` once there is news.
    async fn stopped_by(
        &mut self,
        mut end: Instant,
        soonest: Instant,
        line: &dyn Fn() -> Option<Live>,
    ) -> bool {
        loop {
            let mut next = end;
            if let Some(last) = &mut self.last {
                last(line().as_ref());
                next = end.min(Instant::now() + TICK);
            }
            let hears = end > soonest;
            let comes = async {
                match &mut self.news {
                    Some(news) if hears => news.comes().await,
                    _ => std::future::pending().await,
                }
            };
            tokio::select! {
                biased;
                () = &mut self.stop => return true,
                () = comes => end = soonest,
                () = tokio::time::sleep_until(next) => {
                    if next == end {
                        return false;
                    }
                }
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
        if self.answered.elapsed() < SILENT {
            self.says(screen, clock, slow_words(SLOW));
        }
        self.rests(screen, slow_line).await
    }

    /// Waits until flume is asked again, and says no record of it. Where there
    /// is a last line, that is `line` of how long is left and how long flume
    /// has answered nothing.
    async fn rests(&self, screen: &mut Screen, line: fn(Duration, Duration) -> Live) -> Waited {
        if self.answered.elapsed() >= SILENT {
            return Waited::Silent;
        }
        let end = Instant::now() + SLOW;
        let line = || {
            let left = end.saturating_duration_since(Instant::now());
            Some(line(left, self.answered.elapsed()))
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

/// The last line while flume's host does not answer, which it has not for
/// `away`: that it is asked again once `left` is over.
fn away_line(left: Duration, away: Duration) -> Live {
    let left = left.as_secs_f64().ceil();
    let before = format!("Flume's host does not answer; asked again in {left} s, waited for");
    Live::new(before, away, "")
}

/// How long flume was silent when a waiting ends, in words.
pub(super) fn silence() -> String {
    format!("flume gave no answer for {} minutes", SILENT.as_secs() / 60)
}

/// The time from `began` to `now` in the words of a record's JSON.
pub(super) fn length(began: OffsetDateTime, now: OffsetDateTime) -> String {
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
    /// A restart of the computer or a sign-out cut its stage off, and the run
    /// has flume start that again by itself.
    GoesOn,
    /// The merge of a bolt was asked for.
    MergeRequested,
    /// The ask for the merge of a bolt was taken back.
    MergeCanceled,
    UnderTest,
    /// The merge queue did not land it, in its words.
    SentBack,
    Landed,
    Dropped,
    /// Its launch ended with nothing merged, and it waits for a person:
    /// `command` tries it again, and `drop_command` drops it.
    CameBack,
    /// It waits for the person, and `command` answers it.
    Waits,
    /// Somebody holds it on purpose, as `hold` says, so it waits for nobody's
    /// answer.
    Held,
    /// flume did not start it.
    NotStarted,
    /// Its end is in flume's store and not in the plan.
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
    /// The resident started this run after a pause, in which nothing ran on the
    /// drive since `since_at`.
    WentOn,
    /// flume keeps an amendment for its agent, as `amendment` says which.
    Amended,
    AmendmentWaits,
    AmendmentRefused,
    /// flume does not keep it, for a fault of its own.
    AmendmentNotKept,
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

/// The amendment that a record is of.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AmendmentOf {
    pub id: String,
    /// The launch of the attempt that it is for.
    pub launch: String,
    /// The published word of why it is refused, or flume's of why it does not
    /// keep it.
    pub reason: Option<String>,
}

/// A hold on the move that a place waits for.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hold {
    /// Who placed it, or none where flume does not give it.
    pub by: Option<String>,
    pub since_at: Option<String>,
    /// What ends it.
    pub until: String,
    /// What the place waited for before the hold, such as the question of its
    /// agent.
    pub before: Option<String>,
    /// The command that lets it go, which starts the work. It answers nothing.
    pub let_go: String,
}

/// `since <time> on <day>` of the moment `at` in RFC 3339, or none for any
/// other words.
fn since_words(at: &str) -> Option<String> {
    let at = OffsetDateTime::parse(at, &Rfc3339).ok()?;
    let (time, day) = (time_of_day(at, None), at.date());
    Some(format!("since {time} on {} {}", day.day(), day.month()))
}

impl Hold {
    /// That it is held, by whom, since when and until what; that alone
    /// where flume gives none of these.
    pub(super) fn line(&self) -> String {
        if self.until.is_empty() {
            return "held".to_owned();
        }
        let by = match &self.by {
            Some(by) => format!("by {by}"),
            None => "flume does not say by whom".to_owned(),
        };
        let since = self.since_at.as_deref().and_then(since_words);
        let since = since.map_or_else(String::new, |since| format!(", {since}"));
        format!("held, {by}{since}, until {}", self.until)
    }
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
    /// The command that drops the work instead, where that answers it too.
    pub drop_command: Option<String>,
    /// The hold of one that is held, whose `words` are the hold's.
    pub hold: Option<Hold>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amendment: Option<AmendmentOf>,
    /// Since when it is known, where a slow flume does not say how it stands
    /// now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub known_since_at: Option<String>,
    /// Since when nothing ran on the drive, where a run went on after a pause.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since_at: Option<String>,
    /// What its text gives besides, which is no field of its JSON.
    #[serde(default, skip_serializing, deserialize_with = "flume::or_none")]
    pub shown: Shown,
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
            drop_command: None,
            hold: None,
            agent: None,
            given: None,
            subject: None,
            tasks: None,
            commits: None,
            started_at: None,
            finished_at: None,
            asks_again_at: None,
            amendment: None,
            known_since_at: None,
            since_at: None,
            shown: Shown::default(),
        }
    }

    pub(super) fn with_words(self, words: impl Into<String>) -> Change {
        Change {
            words: Some(words.into()),
            ..self
        }
    }

    /// Since when it is known, in words, where flume did not say it now.
    pub(super) fn known(&self) -> Option<String> {
        let since = self.known_since_at.as_deref().and_then(since_words)?;
        Some(format!("known {since}"))
    }

    /// The commands that answer it, as the end of a line.
    fn answers(&self) -> String {
        match (&self.command, &self.drop_command) {
            (Some(again), Some(drop)) => format!("; try it again: {again}, or drop it: {drop}"),
            (Some(command), None) => format!(": {command}"),
            (None, Some(drop)) => format!("; drop it: {drop}"),
            (None, None) => String::new(),
        }
    }

    /// The change as a record for a person, and as its JSON.
    pub fn answer(&self) -> Answer {
        Answer {
            record: Some(Box::new(self.clone())),
            ..Answer::new(self.plain(), json!(self))
        }
    }

    /// The change with the title `title`.
    pub(super) fn titled(mut self, title: impl Into<String>) -> Change {
        self.shown.title = title.into();
        self
    }
}

/// The record that launches go without the priority `priority` that the
/// person named, because of `words`.
pub(super) fn not_given(priority: i64, words: &str) -> Change {
    Change::of("", &format!("priority {priority}"), What::NotGiven).with_words(words)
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
    /// The name that its records' JSON gives.
    pub name: String,
    /// The title that their text gives.
    pub title: String,
    /// What stands above its records in a terminal, where that is no title.
    pub heading: Option<String>,
    /// The place as flume's commands name it.
    pub place: String,
    /// Its id in flume's store.
    pub id: Option<String>,
    /// The folder of its repository.
    pub folder: PathBuf,
    /// What its agents were given, or none for a bolt and a fix.
    pub given: Option<Given>,
    /// The command that drops the bolt, or none where it is none.
    pub drop_command: Option<String>,
}

impl Followed {
    fn change(&self, change: What) -> Change {
        let mut change = Change::of(&self.repository, &self.name, change);
        change.shown.title.clone_from(&self.title);
        change.shown.heading.clone_from(&self.heading);
        change
    }

    /// The place of `fix`, which flume launched for this one, a bolt's.
    pub(super) fn fix(&self, fix: &Fix) -> Followed {
        Followed {
            name: format!("fix/{}", fix.name),
            place: fix.place.clone(),
            id: None,
            given: None,
            drop_command: None,
            ..self.clone()
        }
    }

    /// The command `flume <act> <place> <more>` in the unit's repository.
    pub(super) fn flume(&self, act: &str, more: &str) -> String {
        flume_command(act, &self.place, more, &self.folder)
    }
}

/// The command `flume <act> <place> <more>` in the repository in `folder`.
pub(super) fn flume_command(act: &str, place: &str, more: &str, folder: &Path) -> String {
    let space = if more.is_empty() { "" } else { " " };
    let (place, folder) = (quoted(place.as_ref()), quoted(folder));
    format!("flume {act} {place}{space}{more} --repository {folder}")
}

/// `path` as a shell reads it back in one word.
fn quoted(path: &Path) -> String {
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
    /// The stage that a stop cut off of which it was last said that it goes
    /// on.
    goes_on: Option<CutOffStage>,
    /// Why the unit could not be read or landed.
    failed: Option<String>,
    /// The launch after which it was last said that the unit or the bolt came
    /// back.
    back: Option<String>,
    /// What was last said of each of its amendments, by the amendment's id.
    amendments: BTreeMap<String, Change>,
    /// The launch by which it was last said that the unit started: flume can
    /// take one launch from two passes.
    started: Option<String>,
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

impl Told {
    /// What its place does now, or waits for.
    pub(super) fn now(&self) -> Now {
        let mut now = Now::default();
        now.adds(self);
        now
    }

    /// What its agent does, and what the place waits for.
    pub(super) fn goes(&self) -> (Option<&Doing>, Option<&Change>) {
        (self.doing.as_ref(), self.waits.as_ref())
    }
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
    let queued = place.submission.as_ref().and_then(|given| given.queued());
    let queued = queued.map(|(id, state)| (id.to_owned(), state));
    let is_moved = queued != told.queued;
    if let (true, Some((_, Queued::Failed(words)))) = (is_moved, &queued) {
        // The agent that starts next mends it.
        let mut sent_back = unit.change(What::SentBack).with_words(words);
        sent_back.shown.failed.clone_from(&place.failed);
        said.push(sent_back);
    }
    if let Some((works, reached)) = turn.next {
        let again = again(told, unit, place, &works);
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
        let mut begins = stage.begins(unit, works.is_first, is_seen.is_some());
        begins.shown.again = again;
        said.push(begins);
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
    if is_moved {
        if let Some((_, Queued::UnderTest)) = &queued {
            said.push(unit.change(What::UnderTest).with_words("Sluice tests it"));
        }
        told.queued = queued;
    }
    if waits != told.waits {
        said.extend(waits.clone());
        told.waits = waits;
    }
    for change in &mut said {
        change.shown.at.get_or_insert_with(|| moment(now));
    }
    said
}

/// That the agent of `unit` starts again at `works`, and whether it mends
/// what the merge queue failed; none where it starts for the first time, or
/// where it plans, since each such start is given the same.
fn again(told: &Told, unit: &Followed, place: &Place, works: &Work) -> Option<Again> {
    let plans = unit.given.as_ref().is_some_and(|given| given.plans);
    if plans || works.agent.is_none() {
        return None;
    }
    let given = place.submission.as_ref();
    let now = given.and_then(|given| given.queued());
    let before = told.queued.as_ref().map(|(_, queued)| queued);
    let is_failed = [before, now.as_ref().map(|(_, queued)| queued)]
        .into_iter()
        .flatten()
        .any(|queued| matches!(queued, Queued::Failed(_)));
    if is_failed {
        let submits = given.map(|given| given.submits);
        let submits = submits.filter(|submits| *submits > 0);
        return Some(Again::Mends(submits.map(|submits| submits + 1)));
    }
    (works.start.1 > 1).then_some(Again::GoesOn)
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
        let mut begins = Change {
            given: given.map(|given| GivenOf {
                words: !given.plans,
                claims: given.claims.clone(),
            }),
            started_at: self.began.filter(|_| self.agent.is_some()).map(moment),
            ..self.change(unit, What::Stage).with_words(words)
        };
        // A follow that comes later says when it began.
        begins.shown.at = self.began.map(moment);
        begins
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

/// What `place` waits for: the end of the hold on its next move, which is
/// nobody's to answer; else the answer of the person, or of the role that its
/// agent asks, with the command that gives it; or none
/// (each-wait-names-whom-or-what-it-waits-on).
pub fn waits(unit: &Followed, place: &Place) -> Option<Change> {
    if let Some(waiting) = &place.waiting_on {
        if let Some(held) = place.hold() {
            return Some(holds(unit, waiting, held));
        }
        // A base place that nobody submitted waits for Rollway's own ask.
        if waiting.is_for_a_request() {
            return None;
        }
        let mut waits = asks(unit, waiting);
        if let Some(role) = place.addressee() {
            waits.shown.asks = Some(Asks::Role(role));
        } else if waiting.is_question() {
            waits.shown.asks = Some(Asks::You);
        }
        return Some(waits);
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

/// The record of the hold `held` on the move that `waiting` names.
fn holds(unit: &Followed, waiting: &Waiting, held: Held) -> Change {
    let until = match &waiting.stage {
        _ if waiting.is_question() => "its question is answered",
        Some(_) if waiting.is_on_hold() => "it is started",
        Some(_) => "it is started again",
        None => "it is sent to the merge queue",
    };
    let before = waiting.words.clone().filter(|_| !waiting.is_on_hold());
    let stage = waiting.stage.as_deref().map(stage_name);
    Change {
        stage: stage.map(str::to_owned),
        words: held.words,
        hold: Some(Hold {
            by: held.by,
            since_at: held.since.map(moment),
            until: until.to_owned(),
            before,
            let_go: moves(unit, waiting),
        }),
        ..unit.change(What::Held)
    }
}

/// The place of a person's own words in a command that answers a question.
const YOUR_ANSWER: &str = "<your answer>";

/// The command that makes the move that `waiting` names.
fn moves(unit: &Followed, waiting: &Waiting) -> String {
    let stage = waiting.stage.as_deref().unwrap_or_default();
    match (waiting.act.as_str(), waiting.why.as_str()) {
        ("retry", _) if stage.is_empty() => unit.flume("retry", "--submission"),
        ("retry", "answer") => unit.flume(
            "retry",
            &format!("--stage {stage} --words \"{YOUR_ANSWER}\""),
        ),
        ("retry", _) => unit.flume("retry", &format!("--stage {stage}")),
        ("done", _) => unit.flume("done", ""),
        ("decide", _) => unit.flume("answer", &format!("{stage} \"{YOUR_ANSWER}\"")),
        // A dialog is answered in the agent's own terminal, which the
        // status names.
        _ => unit.flume("status", ""),
    }
}

/// The record of the move that `waiting` asks of the person.
fn asks(unit: &Followed, waiting: &Waiting) -> Change {
    let stage = waiting.stage.as_deref().unwrap_or_default();
    let words = waiting.words.clone().unwrap_or_else(|| waiting.why.clone());
    let is_of_its_merge = waiting.act == "retry" && stage.is_empty();
    Change {
        stage: (!stage.is_empty()).then(|| stage_name(stage).to_owned()),
        command: Some(moves(unit, waiting)),
        drop_command: unit.drop_command.clone().filter(|_| is_of_its_merge),
        ..unit.change(What::Waits).with_words(words)
    }
}

/// The record that the stage `question` of `unit`, which a stop cut off, goes
/// on by itself.
fn taken_up(unit: &Followed, question: &CutOffStage) -> Change {
    let words = match question.by {
        CutOff::ComputerStopped => "the computer was restarted while its agent worked",
        CutOff::UserSignedOut => "you signed out while its agent worked",
    };
    Change {
        stage: Some(stage_name(&question.stage).to_owned()),
        ..unit.change(What::GoesOn).with_words(words)
    }
}

/// `place`, whose stage a stop cut off, as a person reads it while the run has
/// flume start that stage again: it waits for no person, and no agent works
/// there.
pub(super) fn as_going_on(mut place: Place) -> Place {
    (place.waiting_on, place.agent) = (None, None);
    place
}

/// `place`, whose stage a stop cut off, once that stage is left to the person,
/// with `why` flume did not start it behind the words of its question.
fn as_left(mut place: Place, why: &str) -> Place {
    if let Some(waiting) = &mut place.waiting_on {
        let words = waiting.words.as_deref().unwrap_or(&waiting.why);
        waiting.words = Some(format!("{words} {why}"));
    }
    place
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
    run_under(lock, Lines::of(&folder), host, recipient, screen).await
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
            return run_under(lock, Lines::of(&folder), host, recipient, screen).await;
        }
        if own.is_none() {
            // A store that does not read now is read at the next look.
            let store = host.store.reading(|reading| reading.first()).await.ok();
            own = store.map(|store| Yes { number: yes, store });
        }
        if own.as_ref().is_some_and(|yes| folder.is_reading(yes)) {
            return Ok(Answer::new(
                pages::plain("another run has read the approval, and does its work"),
                json!({"done": false, "next": [next_command(host, FOLLOW)]}),
            ));
        }
        if screen.stopped_within(BEGINS, &|| None).await {
            return Ok(stopped(host));
        }
    }
}

/// Follows the plan as the child of `rollway host`: under the drive's lock, or not
/// at all where another run holds it, whose work this would do.
pub async fn follow_for_host(
    host: &mut Host,
    recipient: Option<&str>,
    screen: &mut Screen,
) -> Outcome {
    has_no_cloud(host)?;
    let folder = host.store.run().map_err(Refused::Words)?;
    // Before the lock is taken, which is then in use.
    let idle = Idle::read(host).await?;
    let Some(lock) = folder.take().await.map_err(Refused::Words)? else {
        return Ok(Answer::new(Page::new(), json!({"done": false})));
    };
    let mut lines = Lines::kept(&folder);
    if let Some(went_on) = idle.and_then(|idle| idle.went_on(host)) {
        let read = StoreRead::read(host).await.map_err(Refused::Words)?;
        // Nothing paused for a yes that no run has read.
        if folder
            .last_read()
            .is_some_and(|last| last.has(&read.newest()))
        {
            lines.write(&went_on.line());
        }
    }
    run_under(lock, lines, host, recipient, screen).await
}

/// Makes the drive's passes while `lock` is held, with each line in the run's file
/// by `lines` too, and the last value before the lock is free.
async fn run_under(
    lock: Lock,
    lines: Lines,
    host: &mut Host,
    recipient: Option<&str>,
    screen: &mut Screen,
) -> Outcome {
    screen.lines = Some(lines);
    let outcome = passes(host, recipient, screen).await;
    screen.news = None;
    if let Some(mut lines) = screen.lines.take() {
        lines.ends(last_value(&outcome, host.store.named()));
    }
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

    /// Has the run's file say beside its last value that nothing of the plan goes on
    /// before the store holds another event than those that the run knows, where `held`
    /// says whether new work was held back, or flume's store another launch or end of the
    /// plan past `flume`, the last that it read.
    fn settles(&self, screen: &mut Screen, held: bool, flume: i64) {
        if let Some(lines) = &mut screen.lines {
            lines.settles(Settled {
                count: self.count,
                store: self.store.clone(),
                held,
                flume,
            });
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
        if let Some(lines) = &mut screen.lines {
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
                let said = once(told.entry(name.to_owned()).or_default(), change);
                say(screen, &host.clock, &said);
                false
            }
        }
    }

    /// Waits while `is_ending` holds, and looks at the store at each
    /// [`SOON`] of it and once at its end, so that no yes waits for what a
    /// run without work still ends.
    async fn rests(
        &mut self,
        host: &Host,
        screen: &mut Screen,
        told: &mut BTreeMap<String, Told>,
        is_ending: &dyn Fn() -> bool,
    ) -> Rest {
        loop {
            // Before the look, so that one follows the end.
            let is_over = !is_ending();
            if self.has_moved(host, screen, told).await {
                return Rest::Moved;
            }
            if is_over {
                return Rest::Over;
            }
            if screen.stopped_within(SOON, &|| None).await {
                return Rest::Stopped;
            }
        }
    }
}

/// How a follow with nothing left to run came to its end.
#[derive(Debug, PartialEq, Eq)]
enum Rest {
    /// Something else wrote to the store, as a new yes does, so there can be
    /// more to run.
    Moved,
    /// The person stopped it.
    Stopped,
    Over,
}

/// Makes passes over the host's drive until nothing of the plan is left to
/// run, and says each change of a unit on `screen`. After a read that flume
/// did not answer in time it waits and asks again, and it ends where flume
/// stays silent. Where something else wrote to Rollway's store, as a yes
/// does, the next pass is made too. Before it ends it looks once more for each
/// launch that a member took back and whose place flume can still make.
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
    let mut has_opened = false;
    let mut has_hurried = false;
    // The launches that a member took back and that had their second look.
    let mut looked_again: BTreeSet<String> = BTreeSet::new();
    let mut idle_since = None;
    let mut wait = SOON;
    let mut store = StoreRead::of(host, screen).await?;
    screen.news = host.store.news();
    'passes: loop {
        let made = match pass(host, recipient, &mut clones, &mut bolts).await {
            Ok(made) => made,
            Err(Unmade::Unread(why)) if flume::is_slow(&why) => {
                match silence.wait(screen, &host.clock).await {
                    Waited::Over => {
                        store.has_moved(host, screen, &mut told).await;
                        continue;
                    }
                    Waited::Stopped => return Ok(stopped(host)),
                    Waited::Silent => return Err(silent(host, &told)),
                }
            }
            // flume's host can be starting beside this follow.
            Err(Unmade::Unread(why)) if !has_passed && flume::is_not_up(&why) => {
                say(screen, &host.clock, &unread(&mut told, why));
                match silence.rests(screen, away_line).await {
                    Waited::Over => {
                        store.has_moved(host, screen, &mut told).await;
                        continue;
                    }
                    Waited::Stopped => return Ok(stopped(host)),
                    Waited::Silent => return Err(silent(host, &told)),
                }
            }
            // What runs goes on while flume refuses, so a later pass is
            // made again as a look is. So is the first one where flume can make
            // the place of a launch that a member took back.
            Err(Unmade::Unread(why)) => {
                if !has_passed && !takes_back(host).await? {
                    return Err(Refused::Words(why));
                }
                silence.is_broken();
                say(screen, &host.clock, &unread(&mut told, why));
                wait = next_look(wait, false);
                if screen.stopped_within(wait, &|| None).await {
                    return Ok(stopped(host));
                }
                store.has_moved(host, screen, &mut told).await;
                continue;
            }
            Err(Unmade::Refused(refused)) => return Err(refused),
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
        if !std::mem::replace(&mut has_opened, true) {
            screen.opens(&works_on(&made));
        }
        say(screen, &host.clock, &ended(&mut fixes, &bolts));
        say(screen, &host.clock, &passed(host, &made, &mut told));
        if is_slow_pass(&made) {
            // What the pass did is not known whole, so nothing is judged by
            // it: a unit that it launched can read as left.
            match silence.wait(screen, &host.clock).await {
                Waited::Over => {
                    store.has_moved(host, screen, &mut told).await;
                    continue;
                }
                Waited::Stopped => return Ok(stopped(host)),
                Waited::Silent => return Err(silent(host, &told)),
            }
        }
        if turned(&made, &bolts) {
            continue;
        }
        let mut cursor = made.last;
        let mut amendments = made.pass.amendments.iter();
        let is_unanswered = has_unanswered_launch(&made);
        let has_waiting = is_unanswered
            || amendments.any(|each| each.answer == Became::Waits)
            || made.plan.waits_for_boom()
            || made.plan.new_work != NewWork::Starts;
        let passed_at = Instant::now();
        loop {
            let units = running(&made, &bolts, &mut clones, host);
            if units.is_empty() && is_unanswered {
                // Only a pass asks for the launch again.
                match silence.rests(screen, away_line).await {
                    Waited::Over => {
                        store.has_moved(host, screen, &mut told).await;
                        continue 'passes;
                    }
                    Waited::Stopped => return Ok(stopped(host)),
                    Waited::Silent => return Err(silent(host, &told)),
                }
            }
            if units.is_empty() {
                // The place of an answered planning run ends with the follow.
                let is_ending = || bolts.endings.as_ref().is_some_and(Endings::is_under_way);
                match store.rests(host, screen, &mut told, &is_ending).await {
                    Rest::Moved => continue 'passes,
                    Rest::Stopped => return Ok(stopped(host)),
                    Rest::Over => {}
                }
                let unsettled = made.unsettled(&bolts).map(|(launch, _)| launch.to_owned());
                let count = looked_again.len();
                looked_again.extend(unsettled);
                if looked_again.len() == count {
                    let outcome = over(host, &made, &bolts);
                    if outcome.is_ok() || waits_for_the_store(&made, &bolts) {
                        let held = made.plan.new_work != NewWork::Starts;
                        store.settles(screen, held, cursor);
                    }
                    return outcome;
                }
                if screen.stopped_within(SOON, &|| None).await {
                    return Ok(stopped(host));
                }
                store.has_moved(host, screen, &mut told).await;
                continue 'passes;
            }
            let overdue = units.iter().map(|each| bolts.overdue(&each.id));
            if let Some(overdue) = overdue.collect::<Option<Vec<_>>>() {
                return Err(headless(host, &overdue));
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
            say(screen, &host.clock, &looked.said);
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
            let mut now = Now::default();
            told_of.for_each(|told| now.adds(told));
            idle_since = now
                .doing
                .is_empty()
                .then(|| idle_since.unwrap_or_else(|| (host.clock)()));
            now.idle_since = idle_since;
            if let Some(lines) = &mut screen.lines {
                lines.now(&now);
            }
            wait = next_look(wait, !looked.said.is_empty());
            let line = || {
                let line = if looked.is_slow {
                    let slow = format!("{SLOW_WORK}, slow for");
                    Some(Live::new(slow, silence.slow_for(), ""))
                } else {
                    now.line((host.clock)(), begun.elapsed())
                };
                line.map(|line| Live {
                    note: Some(STOPS),
                    ..line
                })
            };
            if screen.stopped_before_a_look(wait, &line).await {
                return Ok(stopped(host));
            }
            has_hurried = false;
            // Before flume's store, so that the file names a yes before what
            // comes of it.
            if store.has_moved(host, screen, &mut told).await {
                break;
            }
            // A wait ends by itself once what it names comes
            // (each-wait-names-whom-or-what-it-waits-on). How long a bolt has
            // waited for its head, and what the clone holds, a pass alone judges.
            let has_waiting = has_waiting || !bolts.headless.is_empty();
            if has_waiting && passed_at.elapsed() >= AGAIN {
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
                    Waited::Silent => return Err(silent(host, &told)),
                },
                // flume's host can be starting again, and the next look
                // asks it once more.
                Err(why) => {
                    silence.is_broken();
                    say(screen, &host.clock, &unread(&mut told, why));
                }
            }
            if goes_on {
                break;
            }
        }
    }
}

/// Whether the plan holds a launch that a member took back.
async fn takes_back(host: &Host) -> Result<bool, Refused> {
    let read = host.store.reading(|reading| reading.standing());
    read.await
        .map(|standing| has_canceled(&standing))
        .map_err(Refused::Words)
}

/// How many units of the plan that `made` leaves have not ended.
fn works_on(made: &Made) -> Works {
    let units = &made.plan.standing.plan.units;
    let of = |state: UnitState| units.iter().filter(|unit| unit.state == state).count();
    Works {
        at_work: of(UnitState::Started),
        to_come: of(UnitState::Queued),
    }
}

/// The refusal of a follow that flume answers nothing, with each place that
/// was `told` of as on hold.
fn silent(host: &Host, told: &BTreeMap<String, Told>) -> Refused {
    let waits = told.values().filter_map(|told| told.waits.as_ref());
    let held = waits.filter_map(|waits| {
        let hold = waits.hold.as_ref()?.line();
        let words = waits.words.iter().map(|words| format!(": {words}"));
        let words: String = std::iter::once(hold).chain(words).collect();
        Some(format!(
            " {} is {}.",
            waits.title(),
            words.trim_end_matches('.')
        ))
    });
    let held: String = held.collect();
    let nothing_starts = if is_kept(host) {
        ""
    } else {
        ", and nothing more of the plan starts"
    };
    Refused::Words(format!(
        "{}, so what it did since is not recorded{nothing_starts}. What runs goes on.{held} {}",
        silence(),
        goes_on(host, "Follow it again: ")
    ))
}

/// The refusal of a follow in which nothing is at work but bolts that wait too
/// long for the head of their branch, with what was said last of each.
fn headless(host: &Host, overdue: &[&Change]) -> Refused {
    let left: Vec<String> = overdue.iter().map(|change| left_of(change)).collect();
    let until = if is_kept(host) {
        ""
    } else {
        ", so nothing asks for it until the next follow"
    };
    Refused::Words(format!(
        "nothing else is at work, and for {} minutes there was no commit at which to ask for this merge{until}:\n  {}\n{}",
        SILENT.as_secs() / 60,
        left.join("\n  "),
        goes_on(host, "Follow it again: ")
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

/// Says each of `changes` on `screen`, one with no time of its own at that of
/// the `clock`.
pub(super) fn say(screen: &mut Screen, clock: &dyn Fn() -> OffsetDateTime, changes: &[Change]) {
    for change in changes {
        let mut change = change.clone();
        change.shown.at.get_or_insert_with(|| moment(clock()));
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

/// Whether flume's host did not answer the launch of a unit or a bolt that the
/// pass `made` asked for, so that the plan holds it as started and a later pass
/// asks again.
fn has_unanswered_launch(made: &Made) -> bool {
    let pass = &made.pass;
    let bolts = pass.bolts.iter().map(|(_, _, change)| change);
    let mut bolts = bolts.filter(|change| change.change == What::NotStarted);
    let mut units = pass.not_started.iter();
    bolts.any(|change| change.words.as_deref().is_some_and(flume::gave_no_answer))
        || units.any(|(_, why)| flume::gave_no_answer(why))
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
/// flume did not answer in time is no change. What came back before the pass
/// is first.
pub(super) fn passed(host: &Host, made: &Made, told: &mut BTreeMap<String, Told>) -> Vec<Change> {
    let mut said = Vec::new();
    let units = &made.plan.standing.plan;
    let titled = |unit: &Named, change: What| {
        let title = units.unit(&unit.unit);
        let title = title.map(|held| title_of(&held.words, &held.name));
        Change::of(&unit.repository, &unit.name, change).titled(title.unwrap_or_default())
    };
    for unit in &made.pass.launched {
        told.entry(unit.clone()).or_default().is_watched = true;
    }
    let mut back: BTreeMap<String, Change> = BTreeMap::new();
    let standing = &made.plan.standing;
    let of_units = back::units(host, standing).into_iter();
    for (id, change) in of_units.chain(back::bolts(host, standing)) {
        let last = standing.came_back(&id).or(standing.bolt_came_back(&id));
        let last = last.map(|last| last.launch.clone());
        let told = told.entry(id.clone()).or_default();
        if told.back != last {
            told.back = last;
            back.insert(id, change);
        }
    }
    let moved = &made.pass.moved;
    back.retain(|id, change| {
        let has_moved = moved.iter().any(|each| each.unit.unit == *id);
        if !has_moved {
            said.push(change.clone());
        }
        has_moved
    });
    let is_said = moved.iter().map(|each| {
        let launch = each.launch.as_ref()?;
        let told = told.entry(each.unit.unit.clone()).or_default();
        told.started
            .replace(launch.clone())
            .filter(|said| said == launch)
    });
    let is_said: Vec<bool> = is_said.map(|said| said.is_some()).collect();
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
            UnitState::CameBack => {
                said.extend(back.remove(&moved.unit.unit));
                continue;
            }
            _ if is_said[at] => continue,
            _ => What::Started,
        };
        said.push(Change {
            words: moved.words().map(str::to_owned),
            branch: moved.branch.clone(),
            commit: moved.commit.clone(),
            ..titled(&moved.unit, change)
        });
    }
    of_bolts(usize::MAX, &mut said);
    let units = made
        .pass
        .not_started
        .iter()
        .map(|(unit, why)| (&unit.unit, titled(unit, What::NotStarted), why));
    let unrecorded = made.pass.unrecorded.iter().map(|each| {
        let change = titled(&each.unit, What::NotRecorded);
        (&each.unit.unit, change, &each.why)
    });
    let answered = units.chain(unrecorded);
    for (id, change, why) in answered.filter(|(_, _, why)| !flume::is_slow(why)) {
        let change = change.with_words(why);
        said.extend(once(told.entry(id.clone()).or_default(), change));
    }
    for each in &made.pass.amendments {
        let change = Change {
            amendment: Some(AmendmentOf {
                id: each.id.clone(),
                launch: each.launch.clone(),
                reason: each.reason.clone(),
            }),
            ..titled(&each.unit, amended(each.answer)).with_words(each.told())
        };
        let told = told.entry(each.unit.unit.clone()).or_default();
        let last = told.amendments.insert(each.id.clone(), change.clone());
        if last.as_ref() != Some(&change) {
            said.push(change);
        }
    }
    said
}

/// The change that the answer `answer` to an amendment is. A pass hands over
/// what is due, so it leaves none so.
fn amended(answer: Became) -> What {
    match answer {
        Became::HandedOver => What::Amended,
        Became::Waits | Became::Due => What::AmendmentWaits,
        Became::Refused => What::AmendmentRefused,
        Became::NotKept => What::AmendmentNotKept,
    }
}

/// Whether something is due that the pass did not try: its last read freed
/// it, left the end or the close of a bolt to write, or gave the place of a
/// launch that a member took back.
fn turned(made: &Made, bolts: &Bolts) -> bool {
    let named = |unit: &str| {
        let mut refused = made.pass.not_started.iter();
        let mut unrecorded = made.pass.unrecorded.iter();
        refused.any(|(each, _)| each.unit == unit) || unrecorded.any(|each| each.unit.unit == unit)
    };
    let runs = &made.plan.runs;
    let mut started = runs.bolts.keys();
    let is_left = |launch: &str| made.not_dropped.iter().any(|(left, _)| left == launch);
    let mut unsettled = made.unsettled(bolts);
    unsettled.any(|(launch, is_live)| is_live && !is_left(launch))
        || started.any(|bolt| !bolts.refused.contains_key(bolt) && bolts.has_ended(runs, bolt))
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

/// The places of the plan that run: each started unit's whose launch flume
/// holds or took and that has not ended, and that of each bolt whose merge was
/// asked for.
fn running(made: &Made, bolts: &Bolts, clones: &mut Clones, host: &Host) -> Vec<Running> {
    let run = &*host.run;
    let mut of = |id: &str,
                  repository: &str,
                  (name, title): (String, String),
                  place: String,
                  at: Option<&str>,
                  given: Option<Given>,
                  drop_command: Option<String>| {
        let unit = match clones.folder(run, repository) {
            Ok(folder) => Ok(Followed {
                repository: repository.to_owned(),
                name,
                title,
                heading: None,
                place,
                id: at.map(str::to_owned),
                folder,
                given,
                drop_command,
            }),
            Err(why) => Err(Change::of(repository, &name, What::NotRead)
                .titled(title)
                .with_words(why)),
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
        // flume can have a launch that it took from this pass and that no read
        // gave yet. Without either there is no place to look at.
        let at = bolts.places.place_of(started);
        let stands = at.is_some() || made.pass.launched.contains(id);
        if let Some(unit) = standing.plan.unit(id).filter(|_| stands) {
            let place = flume::place_name(&unit.kind, &unit.name);
            let title = title_of(&unit.words, &unit.name);
            let name = (unit.name.clone(), title);
            let given = Given {
                plans: false,
                claims: unit.claims.clone(),
            };
            running.push(of(id, &unit.repository, name, place, at, Some(given), None));
        }
    }
    for place in &made.places {
        let asked = matches!(
            place.stage,
            BoltStage::MergeRequested | BoltStage::MergeFailed
        );
        let bolt = standing.plan.bolt(&place.bolt).filter(|_| asked);
        let Some(bolt) = bolt else { continue };
        if let Some(at) = bolts.live(&made.plan.runs, &bolt.bolt) {
            let name = flume::place_name("bolt", &bolt.name);
            running.push(of(
                &bolt.bolt,
                &bolt.repository,
                (branch(&bolt.name), goal_of(bolt)),
                name,
                Some(at),
                None,
                Some(drops(bolt, host.store.named())),
            ));
        }
    }
    running
}

/// What a look found.
#[derive(Default)]
struct Looked {
    said: Vec<Change>,
    /// Whether nobody asked for the merge of a bolt that it looked at, and the
    /// last pass did not judge what it found.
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
        let of = OfMerge::of(&made.plan.runs, id);
        let read_of = read(host, id, unit, of, told_of, reads, &mut looked).await;
        if let Some((place, is_unasked)) = read_of {
            looked.is_unsubmitted |= is_unasked && !bolts.is_judged(id, &place);
            if unit.given.is_none() {
                bolts.saw(id, &place, is_unasked);
            }
            looked.is_freed |=
                due.contains(&Due::CancelMerge(id.clone())) && bolts.is_freed(id, &place, of.ask);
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
            read(
                host,
                &fix.place,
                &of_fix,
                OfMerge::default(),
                told,
                reads,
                &mut looked,
            )
            .await;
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
/// changed. It gives the place, with whether nobody asked for its merge, or
/// none where flume gives no place of it, or none yet. `of` is what the store
/// holds of the merge of a bolt. A stage that a stop cut off is asked for
/// again, and the look waits for no answer to that.
async fn read(
    host: &Host,
    name: &str,
    unit: &Followed,
    of: OfMerge<'_>,
    told: &mut Told,
    reads: &mut Reads,
    looked: &mut Looked,
) -> Option<(Place, bool)> {
    reads.hear(name).await;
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
    let Some(place) = place.filter(|place| !is_another(place)) else {
        told.doing = None;
        return None;
    };
    // Until flume says which requests it holds, the place can read as one
    // that waits for the person, so nothing of it is said.
    let is_unasked = match is_unasked(&*host.run, host.store.drive().as_str(), &place, of) {
        Ok(is_unasked) => is_unasked,
        Err(why) if flume::is_slow(&why) => {
            (looked.is_slow, looked.is_whole) = (true, false);
            return None;
        }
        Err(why) => {
            let change = unit.change(What::NotRead).with_words(why);
            looked.said.extend(once(told, change));
            return None;
        }
    };
    let drive = host.store.drive().as_str();
    let again = reads.start_again(name, unit, drive, &place);
    let shown = as_told((*place).clone(), is_unasked);
    let shown = match &again {
        None => shown,
        Some(places::Again {
            left: Some(why), ..
        }) => as_left(shown, why),
        Some(_) => as_going_on(shown),
    };
    looked.said.extend(changed(host, unit, told, &shown));
    if let Some(places::Again { question, .. }) = again {
        if told.goes_on.as_ref() != Some(&question) {
            looked.said.push(taken_up(unit, &question));
            told.goes_on = Some(question);
        }
    }
    Some((*place, is_unasked))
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
/// refused, each unit that is and why it does not run. Where only the drive's join to a
/// cloud holds them back, no person is to do anything, and the words say that.
fn over(host: &Host, made: &Made, bolts: &Bolts) -> Outcome {
    let standing = &made.plan.standing;
    let ended = made.pass.unrecorded.iter();
    let ended = ended.filter(|each| each.is_end_of(&each.unit.unit));
    let mut left: Vec<String> = ended
        .map(|each| format!("{}: {}", each.unit.name, each.why))
        .collect();
    let back = back::units(host, standing).into_iter();
    let back = back.chain(back::bolts(host, standing));
    left.splice(0..0, back.map(|(_, change)| left_of(&change)));
    let for_the_join = wait_for_the_join(made);
    let mut held = Vec::new();
    // A started unit whose launch flume does not have waits as a queued one
    // does, since only its launch makes a place.
    let is_unlaunched = |unit: &Unit| {
        let started = made.plan.runs.started.get(&unit.id);
        started.is_some_and(|started| bolts.places.place_of(started).is_none())
            && !made.pass.launched.contains(&unit.id)
    };
    let waits = |unit: &&Unit| unit.state == UnitState::Queued || is_unlaunched(unit);
    for unit in standing.plan.units.iter().filter(waits) {
        let refused = made.pass.not_started.iter();
        let refused = refused.map(|(each, why)| (&each.unit, why));
        let unrecorded = made.pass.unrecorded.iter();
        let unrecorded = unrecorded.map(|each| (&each.unit.unit, &each.why));
        let why = refused.chain(unrecorded).find(|(id, _)| **id == unit.id);
        let bolt = unit.bolt.as_deref().and_then(|id| standing.plan.bolt(id));
        let why = why.map(|(_, why)| why.clone());
        let why = match why.or_else(|| made.plan.why_waits(host, unit)) {
            Some(why) => why,
            None if unit.state == UnitState::Started => "flume holds no launch of it".to_owned(),
            None if bolt.is_some_and(|bolt| bolt.came_back) => "its bolt came back".to_owned(),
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
        if let Some(is_itself) = for_the_join.get(&unit.id) {
            held.push(if *is_itself {
                unit.name.clone()
            } else {
                format!("{}: {why}", unit.name)
            });
        }
        left.push(format!("{}: {why}", unit.name));
    }
    let mut of_bolt = |change: &Change| left.push(left_of(change));
    made.not_dropped
        .iter()
        .for_each(|(_, change)| of_bolt(change));
    bolts.refused.values().for_each(&mut of_bolt);
    for place in &made.places {
        let bolt = standing.plan.bolt(&place.bolt);
        if let Some(bolt) = bolt.filter(|bolt| waits_for_approval(&standing.plan, bolt, place)) {
            let head = place.head_commit.as_deref();
            of_bolt(&approval_awaited(host, bolts, bolt, head));
        }
    }
    if left.is_empty() {
        let mut waiting = standing.proposals.iter();
        let waits = waiting.any(|proposal| proposal.waits());
        return Ok(done(waits.then(|| next_command(host, WAITING))));
    }
    let now = host.now();
    if let Some(why) = new_work::held(&made.plan.new_work, now).filter(|_| held.len() == left.len())
    {
        let once = match made.plan.new_work {
            NewWork::Unknown { .. } => "that is known",
            _ => "the join is given up",
        };
        return Err(Refused::Words(format!(
            "{why}, so this waits:\n  {}\nonce {once}, {}",
            held.join("\n  "),
            goes_on(host, "go on with: ")
        )));
    }
    Err(Refused::Words(format!(
        "only a person can take the plan further, and this is left:\n  {}\nonce that is answered, {}",
        left.join("\n  "),
        goes_on(host, "go on with: ")
    )))
}

/// Each unit of the pass `made` that only the drive's join to a cloud holds back, by its
/// id: with true one that would have its turn, and with false one that waits for nothing
/// but units that wait so.
fn wait_for_the_join(made: &Made) -> BTreeMap<String, bool> {
    let standing = &made.plan.standing;
    let held = held_back(standing).into_iter();
    let mut wait: BTreeMap<String, bool> = held.map(|unit| (unit.id.clone(), true)).collect();
    let is_open = |unit: &Unit| {
        let bolt = unit.bolt.as_deref();
        let bolt = bolt.and_then(|bolt| standing.plan.bolt(bolt));
        bolt.is_none_or(|bolt| bolt.is_open() && !bolt.came_back)
    };
    loop {
        let units = standing.plan.units.iter().filter(|unit| {
            let mut left = unit.waits.iter().filter(|id| {
                let waited = standing.plan.unit(id);
                waited.is_none_or(|waited| !standing.plan.base_holds(unit, waited))
            });
            unit.state == UnitState::Queued
                && !wait.contains_key(&unit.id)
                && is_open(unit)
                && !standing.waits_for_planning(unit)
                && standing.not_known(unit).is_empty()
                && unit.waits.iter().any(|id| wait.contains_key(id))
                && left.all(|id| wait.contains_key(id))
        });
        let more: Vec<String> = units.map(|unit| unit.id.clone()).collect();
        if more.is_empty() {
            return wait;
        }
        wait.extend(more.into_iter().map(|id| (id, false)));
    }
}

/// Whether each thing that the follow of the pass `made` left waits for an event of
/// Rollway's store alone: a unit or a bolt that came back, a unit that waits for
/// planning, one whose bolt landed without it, a manual bolt that waits for an
/// approval, and each unit that waits for one of these. What waits for an answer of
/// flume or of Boom, or whose end is not recorded, can go on without one. A unit that
/// the drive's join to a cloud holds back counts as one that waits for the store, since
/// the run's end says too that new work was held back.
fn waits_for_the_store(made: &Made, bolts: &Bolts) -> bool {
    let (standing, pass) = (&made.plan.standing, &made.pass);
    let is_open = |change: &Change| {
        matches!(
            change.change,
            What::NotRead | What::NotEnded | What::NotRecorded
        )
    };
    let needs_an_answer = !pass.unrecorded.is_empty()
        || !made.not_dropped.is_empty()
        || !bolts.refused.is_empty()
        || pass.bolts.iter().any(|(_, _, change)| is_open(change))
        || !made.plan.due(&made.places).is_empty();
    let units = || standing.plan.units.iter();
    let held = held_back(standing);
    let is_refused = |unit: &Unit| {
        let mut refused = pass.not_started.iter();
        !standing.waits_for_planning(unit)
            && !held.iter().any(|each| each.id == unit.id)
            && refused.any(|(each, why)| each.unit == unit.id && why != LANDED)
    };
    let can_go_on = |place: &BoltPlace| {
        let bolt = standing.plan.bolt(&place.bolt);
        bolt.is_some_and(|bolt| match place.stage {
            BoltStage::BranchCreated => {
                place.head_commit.is_none() && waits_for_approval(&standing.plan, bolt, place)
            }
            BoltStage::MergeRequested | BoltStage::MergeFailed => !bolt.came_back,
            BoltStage::Merged | BoltStage::Dropped => false,
        })
    };
    !needs_an_answer
        && !made.plan.waits_for_boom()
        && !units().any(|unit| unit.state == UnitState::Started || is_refused(unit))
        && !made.places.iter().any(can_go_on)
}

/// What is left of the unit of `change`, with the commands that answer it.
fn left_of(change: &Change) -> String {
    let words = change.words.as_deref().unwrap_or_default();
    format!("{}: {words}{}", change.unit, change.answers())
}

/// The answer that nothing is left, with the command `next` where a proposal
/// waits.
fn done(next: Option<String>) -> Answer {
    let done = "done: nothing of the plan is left to run";
    match next {
        None => Answer::new(pages::plain(done), json!({"done": true})),
        Some(next) => {
            let done = format!("{done}, and a proposal needs approval: ");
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
pub(crate) mod world {
    use std::io;
    use std::ops::Range;
    use std::os::unix::process::ExitStatusExt as _;
    use std::process::ExitStatus;
    use std::sync::{Arc, Mutex};

    use weir_bounded::{Halt, Stopped};
    use weir_resident::children::{Call, Ended, Run};
    use weir_resident::kit;

    use super::*;
    use crate::commands::support::{self, record, ROLLWAY};

    /// The first fix of the bolt `the-bolt`, as the bolt's status names it.
    pub(crate) const FIX: &str = "/places/fix--the-bolt-1";

    /// What the next look at a place finds.
    #[derive(Clone)]
    pub(crate) enum Step {
        /// The place stands so.
        Is(Value),
        /// It landed at this commit.
        Lands(&'static str),
        Drops,
        /// It ended done, with nothing left to do.
        Done,
        /// It ended before this look.
        Gone,
        /// flume launches the first fix of the bolt `the-bolt`, whose place
        /// stands so.
        Fixes(Value),
        /// flume gives no answer to this look in time.
        Slow,
        /// The session `stage` of the place, which stood as at the look before,
        /// was lost at the moment `since`, in seconds, because of what `by`
        /// names, where flume names it. It stands until a retry names the key
        /// of its question.
        CutOff {
            stage: &'static str,
            since: i64,
            by: Option<&'static str>,
        },
        /// Before the merge of a bolt's place is asked for, flume refuses
        /// the look with these words, or gives a place that waits on
        /// nothing.
        Unasked(Option<&'static str>),
    }

    /// The question of a place whose stage was lost.
    struct Question {
        place: String,
        key: String,
        stage: &'static str,
        since: i64,
        is_answered: bool,
    }

    #[derive(Default)]
    pub(crate) struct State {
        /// flume's records, whose numbers go up from 1.
        pub(crate) records: Vec<Value>,
        /// The bolts' places whose merge was asked for. One that was not
        /// says so, and goes by its steps from the ask on.
        pub(crate) asked: Vec<String>,
        /// The steps that each place has left, the last of which stays.
        steps: BTreeMap<String, Vec<Step>>,
        /// The steps of the bolt `the-bolt` once it was withdrawn.
        pub(crate) withdrawn: Vec<Step>,
        /// The commit at which the bolt `the-bolt` lands before its
        /// submission is withdrawn, or none.
        pub(crate) landed: Option<&'static str>,
        /// The steps of a place from the next ask for its merge on, where
        /// there are any.
        pub(crate) again: Vec<Step>,
        /// Each call's words, but Boom's.
        pub(crate) calls: Vec<Vec<String>>,
        /// The versions that Boom holds before [`support::CLAIM`], the one in
        /// force of each name first.
        pub(crate) in_force: Vec<String>,
        /// Whether Boom does not run.
        pub(crate) is_boom_away: bool,
        /// The repository that flume gives of a launch, or none.
        pub(crate) no_repository: bool,
        /// Whether flume finds nobody to answer a launch.
        pub(crate) nobody: bool,
        /// Whether flume takes no priority.
        pub(crate) no_priority: bool,
        /// Whether no lock records Rollway's kinds.
        pub(crate) unlocked: bool,
        /// A unit's kind that no lock records.
        pub(crate) unlocked_kind: Option<&'static str>,
        /// A kind that flume does not know.
        pub(crate) unknown: Option<&'static str>,
        /// The read of the records that flume does not answer, by its
        /// number from 1.
        pub(crate) slow: Option<usize>,
        /// The calls that are stopped at their limit: what they ask, as
        /// `status`, and which of them, by their numbers from 1.
        pub(crate) stops: Vec<(&'static str, Range<usize>)>,
        /// The calls that flume's host does not answer, as in `stops`, and the
        /// words that flume says so in.
        pub(crate) unanswered: Vec<(&'static str, Range<usize>, &'static str)>,
        /// Whether flume knows `flume merge`, and so says the id of each
        /// place's launch and keeps the requests to merge the bolt `the-bolt`.
        pub(crate) merges: bool,
        /// The id of the launch of each bolt's place, by the place's name.
        ids: BTreeMap<String, String>,
        /// The requests to merge, as flume's store gives them.
        pub(crate) requests: Vec<Value>,
        /// Why flume rejects the next request to merge, or none.
        pub(crate) rejects: Option<&'static str>,
        /// Where the branch of the bolt `the-bolt` stands, where that is not
        /// its newest landing.
        pub(crate) head: Option<&'static str>,
        /// The newest take of `main` into that branch, as its status gives
        /// it, or null.
        pub(crate) take: Value,
        /// The commit at which a take of `main` lands on that branch just
        /// before the next request to merge it, or none.
        pub(crate) moves: Option<&'static str>,
        /// The landings that a head lacks, each as the head and the landing:
        /// any other head holds each landing.
        pub(crate) lacks: Vec<(&'static str, &'static str)>,
        /// Whether flume cannot read that branch.
        pub(crate) no_head: bool,
        /// How many asks to cancel a request flume answers with no new
        /// status, as the merge queue is not done with it.
        pub(crate) pending: usize,
        /// How long flume takes for a place's whole status, and for its one
        /// line, where it takes any time. A call with a shorter limit is
        /// stopped.
        pub(crate) takes: Option<Duration>,
        pub(crate) line_takes: Option<Duration>,
        /// The status of each place whose line was given and whose status was
        /// not since.
        lined: BTreeMap<String, Value>,
        /// The head of the branch of each place, where its status gave one.
        pub(crate) heads: BTreeMap<String, String>,
        /// The commits of each branch in the clone, by hash and subject,
        /// the oldest first, past a base whose commit is `base`.
        pub(crate) branch: Vec<(&'static str, &'static str)>,
        /// The checks that sluice says failed any submission, as it gives
        /// them.
        pub(crate) failed: Value,
        /// A launch that flume takes by itself, as one whose answer never came,
        /// and the number from 1 of the read of the records that gives it first.
        comes: Option<(usize, Vec<String>)>,
        /// Why flume drops no place, or none where it does.
        pub(crate) keeps: Option<&'static str>,
        /// How each place stood when its status last came from a step.
        stood: BTreeMap<String, Value>,
        /// The question of each lost stage that a look found.
        questions: Vec<Question>,
        /// The key of each retry that flume took by the key of a question.
        pub(in crate::commands) taken: Vec<String>,
        /// When each such retry was asked for, taken or not.
        pub(in crate::commands) retried: Vec<Instant>,
        /// The words in which flume refuses the next such retries, in order.
        pub(in crate::commands) refuses: Vec<&'static str>,
        /// How many of the next such retries flume takes with an answer that
        /// never comes.
        pub(in crate::commands) unheard: usize,
        /// How many looks still show a question whose retry flume took.
        pub(in crate::commands) still_asks: usize,
    }

    /// The folder on the host of the places that `flume list` gives.
    const ON_HOST: &str = "/places/1/";

    /// The words by which [`State::answers`] says that a call was stopped.
    const STOPPED: &str = "stopped at its limit";

    /// The commits of `branch` up to `head` and past each of `not`.
    pub(crate) fn between(branch: &[(&str, &str)], not: &[&str], head: &str) -> Vec<Commit> {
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
    pub(crate) struct World(pub(crate) Arc<Mutex<State>>);

    impl World {
        /// The place `place`, `<kind>--<name>`, goes by `steps`.
        pub(crate) fn goes(&self, place: &str, steps: &[Step]) {
            let mut state = self.0.lock().unwrap();
            state.steps.insert(place.to_owned(), steps.to_vec());
        }

        /// The launch `id` of the unit `name`, which flume never answered,
        /// makes its place all the same, by the read `at` of the records.
        pub(crate) fn makes(&self, name: &str, id: &str, at: usize) {
            let base = "bolt/the-bolt";
            let asked = [
                "launch", "--kind", "change", "--name", name, "--base", base, "--id", id,
            ];
            let asked = asked.map(str::to_owned).to_vec();
            self.0.lock().unwrap().comes = Some((at, asked));
        }

        /// The names of the launches that flume took, in order.
        pub(crate) fn launched(&self) -> Vec<String> {
            let state = self.0.lock().unwrap();
            let names = state.records.iter().filter_map(|each| {
                let launch = each.get("launch")?;
                Some(place_of(launch))
            });
            names.collect()
        }

        /// The place and the key that each `flume retry --answers` named, in
        /// order.
        pub(in crate::commands) fn answered(&self) -> Vec<(String, String)> {
            let retries = self.calls("retry").into_iter();
            let named = retries.filter_map(|call| {
                let at = call.iter().position(|each| each == "--answers")?;
                Some((call[1].clone(), call[at + 1].clone()))
            });
            named.collect()
        }

        /// The calls of `flume <act>`.
        pub(crate) fn calls(&self, act: &str) -> Vec<Vec<String>> {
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
        pub(crate) fn end(&mut self, place: &str, outcome: &str, commit: Option<&str>) {
            let number = self.records.len() + 1;
            let id = self.id_now(place);
            self.records
                .push(json!({"number": number, "place": id, "end": {
                    "outcome": outcome,
                    "commit": commit,
                    "ended_at": format!("2026-12-12T11:00:{number:02}Z"),
                }}));
        }

        /// The id of the newest place named `place`: each launch makes
        /// another.
        fn id_now(&self, place: &str) -> String {
            let launches = self.records.iter().filter_map(|each| each.get("launch"));
            match launches.filter(|launch| place_of(launch) == place).count() {
                0 | 1 => id_of(place),
                n => format!("{n:x}{}", &id_of(place)[1..]),
            }
        }

        /// `main` is taken into the bolt's branch, which then stands at
        /// `head`.
        pub(crate) fn takes_main(&mut self, head: &'static str) {
            self.head = Some(head);
            self.take = json!({"number": 1, "state": "landed", "commit": head});
        }

        /// Whether a take of `main` into that branch is under way.
        fn is_taking(&self) -> bool {
            self.take["state"] == "open"
        }

        /// Where the branch of the bolt's place `place` stands: by default at
        /// its newest landing, or where it was cut.
        fn stands_at(&self, place: &str) -> String {
            let base = place.replacen("--", "/", 1);
            let on_it = |id: &Value| {
                let mut launches = self.records.iter();
                launches.any(|each| each["place"] == *id && each["launch"]["base"] == *base)
            };
            let mut ends = self.records.iter().rev();
            let landed =
                ends.find(|each| each["end"]["outcome"] == "landed" && on_it(&each["place"]));
            let landed = landed.and_then(|each| each["end"]["commit"].as_str());
            self.head.or(landed).unwrap_or("base").to_owned()
        }

        /// The launch `id` with its place's id, where flume holds it.
        fn held(&self, id: &str) -> Option<(String, Value)> {
            let mut records = self.records.iter();
            let held = records.find(|each| each["launch"]["launch_id"] == id)?;
            Some((id.to_owned(), held["place"].clone()))
        }

        /// The id of the live place named `place`, or none.
        fn live(&self, place: &str) -> Option<String> {
            let mut launches = self.records.iter().filter_map(|each| each.get("launch"));
            let id = self.id_now(place);
            let has_ended = |each: &Value| each["place"] == *id && each.get("end").is_some();
            let is_made = launches.any(|launch| place_of(launch) == place);
            (is_made && !self.records.iter().any(has_ended)).then_some(id)
        }

        /// Whether this call of `act`, which is not kept yet, is stopped.
        fn is_stopped(&self, act: &str) -> bool {
            let number = self.number(act);
            let mut stops = self.stops.iter();
            stops.any(|(of, which)| *of == act && which.contains(&number))
        }

        /// The number of this call of `act`, which is not kept yet, from 1.
        fn number(&self, act: &str) -> usize {
            1 + self.calls.iter().filter(|call| call[0] == act).count()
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
                    match head {
                        Some((_, head)) => format!("{head}\n"),
                        // The branch that a launch's record names, with nothing
                        // written on it since it was cut.
                        None if place.starts_with("branch--") => "base\n".to_owned(),
                        None => String::new(),
                    }
                }
                ["for-each-ref", ..] => "base\n".to_owned(),
                ["log", .., "--"] => {
                    let not = arguments.iter().position(|each| *each == "--not").unwrap();
                    let past = &arguments[not + 1..arguments.len() - 1];
                    let commits = between(&self.branch, past, arguments[not - 1]).into_iter();
                    let lines = commits.map(|each| format!("{}\0{}\n", each.hash, each.subject));
                    lines.collect()
                }
                ["rev-list", "--max-count=1", ref landings @ .., "--not", head, "--"] => {
                    let mut lacks = self.lacks.iter();
                    let past = lacks.find(|(at, lacked)| *at == head && landings.contains(lacked));
                    past.map_or_else(String::new, |(_, lacked)| format!("{lacked}\n"))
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

        /// The merge of the bolt's place `place` is asked for, and it goes
        /// by its steps from then on.
        fn submits(&mut self, place: &str) {
            self.asked.push(place.to_owned());
            let again = std::mem::take(&mut self.again);
            if self.asked.len() > 1 && !again.is_empty() {
                self.steps.insert(place.to_owned(), again);
            } else {
                self.again = again;
            }
        }

        /// What `flume merge` does of the request `number` of `launch`: its
        /// place is submitted at `head`, or, where that is none, withdrawn.
        fn merge(&mut self, launch: &str, number: i64, head: Option<String>) -> Value {
            let ids = self.ids.iter();
            let place = ids.clone().find(|(_, id)| *id == launch);
            let place = place.expect("a launch that flume holds").0.clone();
            let is_it = |each: &Value| each["request_number"] == number;
            let held = self.requests.iter().position(is_it);
            let (at, is_new) = match held {
                Some(at) => (at, false),
                None => {
                    self.requests.push(json!({
                        "launch": launch, "request_number": number, "head": head,
                        "canceled": head.is_none(), "statuses": [],
                    }));
                    (self.requests.len() - 1, true)
                }
            };
            if let Some(moved) = self.moves.take_if(|_| head.is_some()) {
                self.takes_main(moved);
            }
            let stands = self.stands_at(&place);
            let says =
                |status: &str, reason: Option<&str>| json!({"status": status, "reason": reason});
            let status = match head {
                Some(_) if !is_new => None,
                Some(_) => Some(match self.rejects.take() {
                    Some(why) => says("rejected", Some(why)),
                    None if self.requests[at]["head"] != *stands => {
                        says("head-changed", Some("the branch stands at another commit"))
                    }
                    None => {
                        self.submits(&place);
                        says("queued", None)
                    }
                }),
                None => {
                    self.requests[at]["canceled"] = json!(true);
                    if self.pending > 0 {
                        self.pending -= 1;
                        None
                    } else if let Some(commit) = self.landed.take() {
                        self.end(&place, "landed", Some(commit));
                        self.steps.insert(place, vec![Step::Gone]);
                        Some(says("merged", Some("The merge came before the cancel.")))
                    } else {
                        let steps = std::mem::take(&mut self.withdrawn);
                        self.steps.insert(place, steps);
                        Some(says("canceled", None))
                    }
                }
            };
            let statuses = self.requests[at]["statuses"].as_array_mut().unwrap();
            statuses.extend(status);
            self.requests[at].clone()
        }

        /// The status of `place` while its next step is a lost stage whose
        /// question no retry answered, or none. An answered one is over.
        fn cut_off(&mut self, place: &str) -> Option<Value> {
            let steps = self.steps.get_mut(place)?;
            let Some(&Step::CutOff { stage, since, by }) = steps.first() else {
                return None;
            };
            let key = format!("wait/lost/{stage}/{since}");
            let mut questions = self.questions.iter();
            match questions.find(|each| each.place == place && each.key == key) {
                Some(question) if question.is_answered && self.still_asks == 0 => {
                    steps.remove(0);
                    return None;
                }
                Some(question) if question.is_answered => self.still_asks -= 1,
                Some(_) => {}
                None => self.questions.push(Question {
                    place: place.to_owned(),
                    key,
                    stage,
                    since,
                    is_answered: false,
                }),
            }
            let mut status = self.stood.get(place).cloned().unwrap_or(json!({}));
            let mut stages = status["stages"].as_array().cloned().unwrap_or_default();
            match stages.iter_mut().find(|each| each["name"] == stage) {
                Some(lost) => lost["state"] = json!("lost"),
                None => stages.push(json!({"name": stage, "state": "lost", "starts": 1})),
            }
            status["current"] = json!(stage);
            status["stages"] = json!(stages);
            status["store_id"] = json!(self.id_now(place));
            status["waiting_on"] = json!({
                "act": "retry", "stage": stage, "why": "lost", "since": since,
                "words": "The computer restarted while the agent was at work.",
            });
            if let Some(by) = by {
                status["waiting_on"]["cut_off_by"] = json!(by);
            }
            Some(status)
        }

        /// The places of flume's store that a question was asked of, each with
        /// its questions.
        fn asked_of(&self) -> Vec<Value> {
            let mut places: BTreeMap<&str, Vec<Value>> = BTreeMap::new();
            for (number, question) in self.questions.iter().enumerate() {
                let asked_at = OffsetDateTime::from_unix_timestamp(question.since).unwrap();
                let answer = question.is_answered.then(|| json!({"act": "retry"}));
                places.entry(&question.place).or_default().push(json!({
                    "key": question.key,
                    "id": format!("question-{number}"),
                    "stage": question.stage,
                    "asked_at": moment(asked_at),
                    "answer": answer,
                }));
            }
            let places = places.into_iter();
            let places = places.map(
                |(place, questions)| json!({"id": self.id_now(place), "questions": questions}),
            );
            places.collect()
        }

        /// What flume does of the retry of `place` that names the question
        /// `key`: it takes one.
        fn takes_answer(&mut self, place: &str, key: &str) -> Result<Value, String> {
            if !self.refuses.is_empty() {
                return Err(self.refuses.remove(0).into());
            }
            let mut questions = self.questions.iter_mut();
            let question = questions.find(|each| each.place == place && each.key == key);
            let question =
                question.ok_or_else(|| format!("the place {place} holds no question {key}"))?;
            if question.is_answered {
                return Err(format!(
                    "the question {key} of the place {place} was answered and takes no more moves: \
                     it was retried"
                ));
            }
            question.is_answered = true;
            self.taken.push(key.to_owned());
            if self.unheard > 0 {
                self.unheard -= 1;
                return Err(STOPPED.into());
            }
            Ok(json!({"acted": {"act": "retry"}}))
        }

        fn answers(&mut self, arguments: &[String]) -> Result<Value, String> {
            if self.is_stopped(&arguments[0]) {
                return Err(STOPPED.into());
            }
            let number = self.number(&arguments[0]);
            let mut unanswered = self.unanswered.iter();
            let is_this = |(of, which, _): &&(&str, Range<usize>, _)| {
                *of == arguments[0] && which.contains(&number)
            };
            if let Some((_, _, why)) = unanswered.find(is_this) {
                return Err((*why).into());
            }
            let after = |option: &str| {
                let at = arguments.iter().position(|each| each == option)?;
                Some(arguments[at + 1].clone())
            };
            match arguments[0].as_str() {
                "clone" => Ok(json!({"clone": {"folder": "/clones/rollway"}})),
                "launches" => {
                    let reads = self.calls.iter().filter(|call| call[0] == "launches");
                    let number = reads.count() + 1;
                    if self.slow == Some(number) {
                        return Err("the store is held".into());
                    }
                    if let Some((_, launch)) = self.comes.take_if(|(at, _)| *at <= number) {
                        self.answers(&launch)?;
                    }
                    let after = after("--after").unwrap().parse().unwrap();
                    Ok(json!({"launches": {
                        "launches": self.records.iter().skip(after).collect::<Vec<_>>(),
                        "last": self.records.len(),
                    }}))
                }
                "launch" => {
                    let given = after("--id");
                    if let Some((id, place)) = given.as_ref().and_then(|id| self.held(id)) {
                        return Ok(json!({"already_launched": {
                            "launch_id": id, "place": place, "end": null,
                        }}));
                    }
                    let kind = after("--kind").unwrap();
                    if self.unknown == Some(&*kind) {
                        return Err(format!("flume knows no kind {kind}"));
                    }
                    if self.unlocked && kind.starts_with("rollway/")
                        || self.unlocked_kind == Some(&*kind)
                    {
                        return Err(format!(
                            "the kind {kind}@1 is recorded in no lock: record it"
                        ));
                    }
                    let place = flume::place_name(&kind, &after("--name").unwrap());
                    if let Some(id) = self.live(&place) {
                        return Err(format!("the place {place} stands already as {id}"));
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
                    let mut launch = json!({
                        "name": after("--name").unwrap(),
                        "kind": match after("--kind").unwrap() {
                            kind if kind.contains('/') => format!("{kind}@1"),
                            kind => format!("flume/{kind}@5"),
                        },
                        "repository": (!self.no_repository).then_some(ROLLWAY),
                        "branch": format!("branch/{}", after("--name").unwrap()),
                        "base": after("--base").unwrap_or_else(|| "main".into()),
                        "launched_at": "2026-12-12T10:00:00Z",
                        "priority": priority,
                    });
                    // As flume does, a launch with no id gives none.
                    if let Some(id) = &given {
                        launch["launch_id"] = json!(id);
                    }
                    let place = place_of(&launch);
                    let launch_kind = launch["kind"].clone();
                    let number = self.records.len() + 1;
                    let record = json!({"number": number, "place": null, "launch": launch});
                    self.records.push(record);
                    let id = self.id_now(&place);
                    self.records[number - 1]["place"] = json!(id);
                    if let Some(given) = given.filter(|_| self.merges) {
                        self.ids.insert(place.clone(), given);
                    }
                    Ok(
                        json!({"launched": {"place": {"place": place, "store_id": id, "identity": launch_kind}}}),
                    )
                }
                "binding" => Ok(json!({"status": {"repositories": [{
                    "binding": {"read": {"branch": "main"}},
                    "kinds": [
                        {"kind": "flume/chore@5", "lands": true},
                        {"kind": "flume/fix@5", "lands": true},
                        {"kind": "flume/research@1", "lands": false},
                    ],
                }]}})),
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
                "list" => {
                    let launches = self.records.iter().filter_map(|each| each.get("launch"));
                    let live = launches
                        .map(place_of)
                        .filter(|place| self.live(place).is_some());
                    let listed = live.map(|place| {
                        let at = format!("{ON_HOST}{place}");
                        json!({"place": at, "repository": "/clones/rollway", "name": place})
                    });
                    Ok(json!({"list": {"places": listed.collect::<Vec<_>>()}}))
                }
                "drop" => {
                    if let Some(why) = self.keeps {
                        return Err(why.into());
                    }
                    let place = arguments[1].strip_prefix(ON_HOST).unwrap().to_owned();
                    self.end(&place, "dropped", None);
                    Ok(json!({"acted": {"act": "drop"}}))
                }
                "status" if arguments[1].starts_with(ON_HOST) => {
                    let id = self.live(&arguments[1][ON_HOST.len()..]);
                    Ok(json!({"status": {"places": [{"store_id": id}]}}))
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
                        // As flume does, a place whose take is under way
                        // waits on the merge queue, and on no caller.
                        let waits = json!({"act": "retry", "why": "unsubmitted"});
                        let waits = (!self.is_taking()).then_some(waits);
                        return Ok(json!({"status": {"places": [
                            {"waiting_on": waits, "submission": {"read": "none"}},
                        ]}}));
                    }
                    if let Some(status) = self.cut_off(&place) {
                        return Ok(json!({"status": {"places": [status]}}));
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
                                self.heads.insert(place.clone(), head.to_owned());
                            }
                            self.stood.insert(place, status.clone());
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
                        Step::CutOff { .. } => unreachable!("its question stands"),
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
                    if let Some(key) = after("--answers") {
                        return self.takes_answer(&arguments[1], &key);
                    }
                    self.submits(&arguments[1]);
                    Ok(json!({"acted": {}}))
                }
                "store" => {
                    let mut store = json!({"store": "flume_local", "drive": "local"});
                    if self.merges {
                        store["merge_requests"] = json!(self.requests);
                    }
                    if !self.questions.is_empty() {
                        store["places"] = json!(self.asked_of());
                    }
                    Ok(json!({"stores": [store], "closed": []}))
                }
                "merge" => {
                    assert!(self.merges, "this flume knows no merge");
                    let number = after("--number").unwrap().parse().unwrap();
                    let request = self.merge(&arguments[1], number, after("--head"));
                    Ok(json!({"merge": {"drive": "local", "request": request}}))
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
        /// The same of the retry of a lost stage.
        static RETRY_LATE: std::cell::Cell<Duration> =
            const { std::cell::Cell::new(Duration::ZERO) };
    }

    /// Each read of a place on this thread's clock answers `late` after its
    /// call from now on.
    pub(crate) fn answers_after(late: Duration) {
        LATE.set(late);
    }

    pub(crate) fn late() -> Duration {
        LATE.get()
    }

    /// Each retry of a lost stage on this thread's clock answers `late` after
    /// flume took it from now on.
    pub(in crate::commands) fn retries_after(late: Duration) {
        RETRY_LATE.set(late);
    }

    pub(in crate::commands) fn retry_late() -> Duration {
        RETRY_LATE.get()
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
            // How flume holds the repository is no read of a place.
            if arguments.get(1).is_some_and(|line| line == "--binding") {
                "binding".clone_into(&mut arguments[0]);
            }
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
                "flume" => state.answers(&arguments).map(|mut answer| {
                    let id = arguments.get(1).and_then(|place| state.ids.get(place));
                    if let Some(place) = answer.pointer_mut("/status/places/0") {
                        place["launch_id"] = json!(id);
                        let name = arguments[1].as_str();
                        let is_bolt = name.starts_with("bolt--");
                        let is_told = !place["waiting_on"].is_null() || state.is_taking();
                        if is_bolt && is_told && !state.no_head {
                            place["head"] = json!(state.stands_at(name));
                            place["take"] = state.take.clone();
                        }
                    }
                    answer.to_string()
                }),
                "git" => {
                    assert_eq!(arguments[0], "-C");
                    assert!(arguments[1].starts_with("/clones/"), "{arguments:?}");
                    arguments.drain(..2);
                    state.prints(&arguments)
                }
                "sluice" => {
                    let folder = command.get_current_dir();
                    assert_eq!(folder, Some("/clones/rollway".as_ref()));
                    if arguments[0] == "status" {
                        // The calls of `status` are flume's.
                        "failed".clone_into(&mut arguments[0]);
                        Ok(json!({"id": 1, "failed": state.failed}).to_string())
                    } else {
                        state.withdraws(&arguments)
                    }
                }
                // This Boom says which version of a rule is in force, and no more,
                // so each brief goes without an intent.
                "boom" => match (&arguments[..], state.is_boom_away) {
                    ([show, name, ..], false) if show == "show" && !name.contains('@') => {
                        let held = state.in_force.iter().map(String::as_str);
                        let held: Vec<&str> = held.chain([support::CLAIM]).collect();
                        let (code, shown) = support::boom_shows(&held, name);
                        return Ok(Ended {
                            status: Some(ExitStatus::from_raw(code << 8)),
                            stopped: None,
                            stdout: shown.to_string().into_bytes(),
                            stderr: Vec::new(),
                            stdout_cut: false,
                            stderr_cut: false,
                        });
                    }
                    _ => return Err(io::ErrorKind::NotFound.into()),
                },
                other => panic!("{other} was asked"),
            };
            if arguments.iter().any(|each| each == "--answers") {
                state.retried.push(Instant::now());
            }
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
    pub(crate) fn at(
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
    pub(crate) fn works(starts: u32) -> Step {
        Step::Is(json!({
            "current": "code",
            "stages": [{"name": "code", "state": "begun", "starts": starts}],
            "agent": {"program": "claude", "started": "yes"},
            "submission": {"read": "none"},
        }))
    }

    /// The host of a test over a flume that `merges`, whose plan has the bolt
    /// `the-bolt` with `first` landed and its merge under test.
    pub(crate) async fn under_test(kit: &kit::Kit, merges: bool) -> (Host, World) {
        let mut host = support::host(kit, "");
        let world = World::default();
        world.0.lock().unwrap().merges = merges;
        host.run = Box::new(world.clone());
        let bolt = support::id(0xb1);
        let first = support::unit(&support::id(0xc1), Some(&bolt), "first", &[]);
        let made = [support::made_bolt(&bolt, "the-bolt")];
        support::approved(&host, support::id(0xa1), &made, &[first]).await;
        let landed = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        world.goes("change--first", &[Step::Lands(landed)]);
        world.goes("bolt--the-bolt", &[queued("1", json!("under_test"))]);
        super::super::run::run(&mut host, None).await.unwrap();
        let _ = flume::status(&world, "/clones/rollway".as_ref(), "change--first");
        super::super::run::run(&mut host, None).await.unwrap();
        (host, world)
    }

    /// The status of the bolt `the-bolt` once its first submission was
    /// withdrawn.
    pub(crate) fn withdrawn() -> Step {
        Step::Is(json!({
            "submission": {
                "read": {"found": {"submission": {"id": "1", "state": "withdrawn"}}},
                "submits": 1, "verdict": "withdrawn",
            },
            "waiting_on": {"act": "retry", "why": "submission", "words": "it was withdrawn"},
        }))
    }

    /// A place whose submission `id` stands at `state`.
    pub(crate) fn queued(id: &str, state: Value) -> Step {
        Step::Is(json!({
            "current": "code",
            "stages": [{"name": "code", "state": "delivered", "starts": 1}],
            "submission": {"read": {"found": {"submission": {"id": id, "state": state}}}},
        }))
    }

    /// A screen that keeps what it is told, and that a person stops once
    /// `stop` ends.
    pub(crate) fn screen(
        stop: impl Future<Output = ()> + 'static,
    ) -> (Screen, Arc<Mutex<Vec<Answer>>>) {
        let told: Arc<Mutex<Vec<Answer>>> = Arc::default();
        let kept = Arc::clone(&told);
        let screen = Screen {
            say: Box::new(move |answer| kept.lock().unwrap().push(answer.clone())),
            head: None,
            last: None,
            lines: None,
            news: None,
            stop: Box::pin(stop),
        };
        (screen, told)
    }

    /// The moment at which the tests' looks begin.
    pub(crate) fn support_now() -> OffsetDateTime {
        OffsetDateTime::parse(support::NOW, &time::format_description::well_known::Rfc3339).unwrap()
    }

    /// `line` in words, with its time as whole seconds and its note after a
    /// bar.
    pub(crate) fn words_of(line: &Live) -> String {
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
    pub(crate) fn terminal(
        stop: impl Future<Output = ()> + 'static,
    ) -> (Screen, Arc<Mutex<Vec<Option<String>>>>) {
        let shown: Arc<Mutex<Vec<Option<String>>>> = Arc::default();
        let (said, drawn) = (Arc::clone(&shown), Arc::clone(&shown));
        let screen = Screen {
            say: Box::new(move |answer| said.lock().unwrap().push(Some(record(answer)))),
            head: None,
            last: Some(Box::new(move |line| {
                let (line, mut drawn) = (line.map(words_of), drawn.lock().unwrap());
                if drawn.last() != Some(&line) {
                    drawn.push(line);
                }
            })),
            lines: None,
            news: None,
            stop: Box::pin(stop),
        };
        (screen, shown)
    }

    /// Takes the stores of `kit` away, as a person does who begins a drive's
    /// data anew. The folder of its run stays.
    pub(crate) fn begins_anew(kit: &weir_resident::kit::Kit) {
        std::fs::remove_dir_all(kit.data().join("stores")).unwrap();
    }

    /// Moves the clock of `host` with the kit's.
    pub(crate) fn ticks(host: &mut Host) {
        let start = Instant::now();
        host.clock = Box::new(move || support_now() + start.elapsed());
    }
}

#[cfg(test)]
mod tests {
    use std::future::pending;
    use std::sync::{Arc, Mutex};

    use rollway_rules::NewWork;
    use weir_resident::kit::{self, Kit, Setup};

    use super::world::{
        answers_after, at, begins_anew, between, queued, retries_after, screen, support_now,
        terminal, ticks, under_test, withdrawn, words_of, works, Step, World, FIX,
    };
    use super::*;
    use crate::background::{Line, Reader};
    use crate::commands::amendments;
    use crate::commands::record::{Scroll, Shown};
    use crate::commands::start::Session;
    use crate::commands::support::{
        self, approved, flat, id, made_bolt, no_bolt, record, records, tagged, unit,
    };
    use crate::commands::{made_up, run};
    use crate::events::Event;
    use crate::flume::{FailedCheck, FailedChecks, Launch};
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
                "started   The goal of the-bolt  from main\n\
                 started   first  from bolt/the-bolt\n\
                 code      first  a Claude writes, with your words and the rule rollway-keeps-the-plan\n\
                 code      first  done, in 0 s\n\
                 checks    first  Sluice tests it\n\
                 landed    first  on the bolt, aaaaaaa\n\
                 started   second  from bolt/the-bolt\n\
                 code      second  a Claude writes, with your words and the rule rollway-keeps-the-plan\n\
                 landed    second  on the bolt, bbbbbbb\n\
                 merging   The goal of the-bolt  Sluice is asked to merge it; flume holds the ask by no number, so no command of Rollway's takes it back\n\
                 checks    The goal of the-bolt  Sluice tests it\n\
                 landed    The goal of the-bolt  on main, ccccccc\n"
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

    /// The launch of a bolt names no rule, and the launch of each of its
    /// units names that unit's claim alone, once.
    #[test]
    fn the_rules_of_each_launch() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let bolt = id(0xb1);
            let mut first = unit(&id(0xc1), Some(&bolt), "first", &[]);
            first["claims"] = json!(["b-rule@0123456789ab"]);
            let mut second = unit(&id(0xc2), Some(&bolt), "second", &[]);
            second["claims"] = json!(["a-rule@ba9876543210"]);
            let bolts = [made_bolt(&bolt, "the-bolt")];
            approved(&host, id(0xa1), &bolts, &[first, second]).await;
            let in_force = ["b-rule@0123456789ab", "a-rule@ba9876543210"];
            world.0.lock().unwrap().in_force = in_force.map(str::to_owned).to_vec();
            world.goes("change--first", &[Step::Lands(A)]);
            world.goes("change--second", &[Step::Lands(B)]);
            world.goes("bolt--the-bolt", &[Step::Lands(C)]);
            done(followed(&mut host).await.1);

            let calls = world.calls("launch");
            let after = |call: &[String], option: &str| -> Vec<String> {
                let pairs = call.windows(2).filter(|pair| pair[0] == option);
                pairs.map(|pair| pair[1].clone()).collect()
            };
            let mut rules: Vec<_> = calls
                .iter()
                .map(|call| (after(call, "--name").concat(), after(call, "--rule")))
                .collect();
            rules.sort();
            let of = |name: &str, rules: &[&str]| {
                let rules = rules.iter().map(|&rule| rule.to_owned());
                (name.to_owned(), rules.collect::<Vec<_>>())
            };
            assert_eq!(
                rules,
                [
                    of("first", &["b-rule@0123456789ab"]),
                    of("second", &["a-rule@ba9876543210"]),
                    of("the-bolt", &[]),
                ]
            );
        });
    }

    /// The launch of a bolt gives its goal as the title, and each unit's
    /// the title of its words.
    #[test]
    fn the_title_of_each_launch() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let bolt = id(0xb1);
            let mut first = unit(&id(0xc1), Some(&bolt), "first", &[]);
            first["words"] = json!("Greet a friend\n\nSay hello.");
            let mut held = made_bolt(&bolt, "the-bolt");
            held["goal"] = json!("Friends are greeted.");
            approved(&host, id(0xa1), &[held], &[first]).await;
            super::super::run::run(&mut host, None).await.unwrap();
            let calls = world.calls("launch");
            let titles = calls.iter().flatten();
            let titles: Vec<_> = titles
                .filter_map(|each| each.strip_prefix("--title="))
                .collect();
            assert_eq!(titles, ["Friends are greeted", "Greet a friend"]);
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
                 code      tidy  a Claude writes, with your words\n\
                 code      tidy  done, in 0 s\n\
                 checks    tidy  Sluice tests it\n\
                 sent back tidy  #1 failed on main: sh check.sh.\n\
                 code      tidy  a Claude mends it\n\
                 code      tidy  done, in 0 s\n\
                 checks    tidy  Sluice tests it\n\
                 landed    tidy  on main, aaaaaaa\n"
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
                said.ends_with("landed    tidy  on main, aaaaaaa\n"),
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
                 waits     asks  asks you: \"Which color is it?\": \
                 flume retry chore--asks --stage code --words \"<your answer>\" --repository /clones/rollway\n\
                 code      tidy  a Claude writes, with your words\n\
                 landed    tidy  on main, aaaaaaa\n\
                 code      asks  a Claude goes on\n\
                 landed    asks  on main, bbbbbbb\n"
            );
            done(outcome);
        });
    }

    /// The session of the stage that a restart cuts off, and the moment.
    const CUT: &str = "main.apply#1/1";
    const CUT_AT: i64 = 1_798_648_953;

    /// The key of the question of that stage, lost at `since`, as flume makes it.
    fn key(since: i64) -> String {
        format!("wait/lost/main.apply#1/1/{since}")
    }

    /// That stage works in its start number `starts`, on a branch at `head`.
    fn applies(starts: u32, head: &str) -> Step {
        Step::Is(at(&[(CUT, "begun", starts, None)], "claude", head))
    }

    /// A restart of the computer cut that stage off at `since`.
    fn restarted(since: i64) -> Step {
        let by = Some("computer_stopped");
        Step::CutOff {
            stage: CUT,
            since,
            by,
        }
    }

    /// `line` as often as `said` holds it.
    fn count_of(said: &str, line: &str) -> usize {
        said.lines().filter(|each| each.starts_with(line)).count()
    }

    /// A stage that a restart cut off before its first commit, and one that a
    /// sign-out cut off after it: flume is asked once for the retry of each, by
    /// the key of its question, and the person for nothing.
    #[test]
    fn a_stage_that_a_restart_cut_off() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let units = [no_bolt(&id(0xc1), "first"), no_bolt(&id(0xc2), "second")];
            approved(&host, id(0xa1), &[], &units).await;
            let before = support::logged(&kit).await.len();
            world.0.lock().unwrap().branch = vec![(C, "feat: the dough")];
            let steps = [
                applies(1, "base"),
                restarted(CUT_AT),
                applies(2, "base"),
                Step::Lands(A),
            ];
            world.goes("chore--first", &steps);
            let signed_out = Step::CutOff {
                stage: CUT,
                since: CUT_AT + 1,
                by: Some("user_signed_out"),
            };
            let steps = [applies(1, C), signed_out, applies(2, C), Step::Lands(B)];
            world.goes("chore--second", &steps);

            let (mut screen, told) = screen(tokio::time::sleep(Duration::from_secs(600)));
            let outcome = follow(&mut host, None, &mut screen).await;
            let asked = world.answered();
            let of = |place: &str, since: i64| (place.to_owned(), key(since));
            assert_eq!(
                asked,
                [of("chore--first", CUT_AT), of("chore--second", CUT_AT + 1)],
                "the retries that were asked for"
            );
            assert_eq!(
                records(&told.lock().unwrap()),
                "started   first  from main\n\
                 started   second  from main\n\
                 apply     first  a Claude writes, with your words\n\
                 apply     second  a Claude writes, with your words\n\
                 apply     second  wrote: feat: the dough\n\
                 goes on   first  the computer was restarted while its agent worked\n\
                 goes on   second  you signed out while its agent worked\n\
                 apply     first  a Claude goes on\n\
                 apply     second  a Claude goes on\n\
                 landed    first  on main, aaaaaaa\n\
                 landed    second  on main, bbbbbbb\n"
            );
            done(outcome);
            let logged = support::logged(&kit).await.split_off(before);
            assert_eq!(
                logged,
                [
                    "v1.WorkAttemptStarted",
                    "v1.WorkAttemptStarted",
                    "v1.UnitMerged",
                    "v1.UnitMerged"
                ]
            );
        });
    }

    /// flume took a retry and no run read its answer: the follow ended before
    /// it came, or it never came and flume still shows the question for a
    /// while. Asked again by the same key, flume starts nothing twice.
    #[test]
    fn a_retry_whose_answer_no_run_read() {
        for is_stopped in [true, false] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                let steps = [
                    applies(1, "base"),
                    restarted(CUT_AT),
                    applies(2, "base"),
                    Step::Lands(A),
                ];
                world.goes("chore--tidy", &steps);
                if is_stopped {
                    retries_after(Duration::from_secs(240));
                    let (mut screen, _) = screen(tokio::time::sleep(Duration::from_secs(5)));
                    follow(&mut host, None, &mut screen).await.unwrap();
                    retries_after(Duration::ZERO);
                } else {
                    let mut state = world.0.lock().unwrap();
                    (state.unheard, state.still_asks) = (1, 8);
                }
                let (mut screen, told) = screen(tokio::time::sleep(Duration::from_secs(600)));
                let outcome = follow(&mut host, None, &mut screen).await;
                let asked = world.answered();
                let taken = world.0.lock().unwrap().taken.clone();
                assert_eq!(taken, [key(CUT_AT)], "the retries that were asked for");
                assert!(asked.iter().all(|(_, of)| *of == key(CUT_AT)), "{asked:?}");
                assert_eq!(asked.len(), if is_stopped { 1 } else { 2 }, "{asked:?}");
                let said = records(&told.lock().unwrap());
                assert_eq!(count_of(&said, "waits"), 0, "{said}");
                assert!(
                    said.ends_with("landed    tidy  on main, aaaaaaa\n"),
                    "{said}"
                );
                done(outcome);
            });
        }
    }

    /// A second restart asks a question of its own, however soon it comes, and
    /// that gets a retry of its own.
    #[test]
    fn two_restarts_within_ten_minutes() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let steps = [
                applies(1, "base"),
                restarted(CUT_AT),
                applies(2, "base"),
                restarted(CUT_AT + 600),
                applies(3, "base"),
                Step::Lands(A),
            ];
            world.goes("chore--tidy", &steps);
            let (mut screen, told) = screen(tokio::time::sleep(Duration::from_secs(600)));
            let outcome = follow(&mut host, None, &mut screen).await;
            let asked = world.answered().into_iter().map(|(_, key)| key);
            let asked: Vec<String> = asked.collect();
            assert_eq!(
                asked,
                [key(CUT_AT), key(CUT_AT + 600)],
                "the retries that were asked for"
            );
            let said = records(&told.lock().unwrap());
            assert_eq!(count_of(&said, "goes on   tidy"), 2, "{said}");
            assert_eq!(count_of(&said, "waits"), 0, "{said}");
            assert!(
                said.ends_with("landed    tidy  on main, aaaaaaa\n"),
                "{said}"
            );
            done(outcome);
        });
    }

    /// What no restart cut off gets no retry from Rollway, and neither does what
    /// somebody holds: an agent that asks, one that was lost for no reason that
    /// flume names or for one that Rollway does not know. A single pass asks for
    /// no retry of any.
    #[test]
    fn what_no_restart_cut_off() {
        let lost = |by: Option<&'static str>| Step::CutOff {
            stage: CUT,
            since: CUT_AT,
            by,
        };
        let asks = json!({
            "current": CUT,
            "stages": [{"name": CUT, "state": "stopped", "starts": 1}],
            "waiting_on": {
                "act": "retry", "stage": CUT, "why": "answer", "words": "Which color?",
                "since": CUT_AT,
            },
        });
        let mut held = at(&[(CUT, "begun", 1, None)], "claude", "base");
        held["holds"] = json!([{
            "on": "waiting", "by": "example/planner", "words": "Not before Monday.",
        }]);
        let retry = "flume retry chore--tidy --stage main.apply#1/1";
        let clone = "--repository /clones/rollway";
        let is_lost = format!(
            "waits     tidy  The computer restarted while the agent was at work.: {retry} {clone}\n"
        );
        let cases = [
            (
                applies(1, "base"),
                Step::Is(asks),
                format!(
                    "waits     tidy  asks you: \"Which color?\": \
                     {retry} --words \"<your answer>\" {clone}\n"
                ),
            ),
            (applies(1, "base"), lost(None), is_lost.clone()),
            (applies(1, "base"), lost(Some("power_lost")), is_lost),
            (
                Step::Is(held),
                restarted(CUT_AT),
                "held      tidy  by example/planner, until it is started again: Not before Monday. \
                 before the hold: The computer restarted while the agent was at work.\n"
                    .to_owned(),
            ),
        ];
        for (before, stops, line) in cases {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                world.goes("chore--tidy", &[before, stops]);
                let (mut screen, told) = screen(tokio::time::sleep(Duration::from_secs(120)));
                follow(&mut host, None, &mut screen).await.unwrap();
                let said = records(&told.lock().unwrap());
                assert_eq!(
                    said,
                    format!(
                        "started   tidy  from main\n\
                         apply     tidy  a Claude writes, with your words\n{line}"
                    )
                );
                assert_eq!(world.answered(), [], "{line}");
            });
        }
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            world.goes("chore--tidy", &[restarted(CUT_AT)]);
            for _ in 0..3 {
                run::run(&mut host, None).await.unwrap();
                let place = flume::status(&world, "/clones/rollway".as_ref(), "chore--tidy");
                assert!(place.unwrap().unwrap().waiting_on.is_some());
            }
            assert_eq!(world.answered(), []);
        });
    }

    /// A restart that cuts off a stage in the place of a bolt whose merge was
    /// asked for, or the stage of its live fix: flume is asked once for its
    /// retry, the bolt lands, and the ask for its merge stays what it was.
    #[test]
    fn a_bolt_and_a_fix_that_a_restart_cut_off() {
        for is_fix in [false, true] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                one_unit(&host).await;
                world.goes("change--first", &[Step::Lands(A)]);
                let tested = |id: &str| queued(id, json!("under_test"));
                let (place, merges) = if is_fix {
                    let live = Step::Is(mended("live", None));
                    let steps = [
                        Step::Fixes(mended("live", None)),
                        live.clone(),
                        live.clone(),
                        live.clone(),
                        live,
                        Step::Is(mended("landed", Some("unsubmitted"))),
                        tested("4"),
                        Step::Lands(C),
                    ];
                    world.goes("bolt--the-bolt", &steps);
                    let steps = [
                        applies(1, "base"),
                        restarted(CUT_AT),
                        applies(2, "base"),
                        Step::Lands(B),
                    ];
                    world.goes(FIX, &steps);
                    (FIX, 2)
                } else {
                    let steps = [tested("1"), restarted(CUT_AT), tested("1"), Step::Lands(C)];
                    world.goes("bolt--the-bolt", &steps);
                    ("bolt--the-bolt", 1)
                };
                let (mut screen, told) = screen(tokio::time::sleep(Duration::from_secs(600)));
                let outcome = follow(&mut host, None, &mut screen).await;
                let said = records(&told.lock().unwrap());
                assert_eq!(
                    world.answered(),
                    [(place.to_owned(), key(CUT_AT))],
                    "{said}"
                );
                let line = "goes on   The goal of the-bolt  \
                            the computer was restarted while its agent worked";
                assert_eq!(count_of(&said, line), 1, "{said}");
                assert_eq!(count_of(&said, "goes on"), 1, "{said}");
                assert_eq!(count_of(&said, "waits"), 0, "{said}");
                assert!(
                    said.ends_with("landed    The goal of the-bolt  on main, ccccccc\n"),
                    "{said}"
                );
                done(outcome);
                let retries = world.calls("retry").into_iter();
                let asks = retries.filter(|call| call.contains(&"--submission".to_owned()));
                assert_eq!(asks.count(), merges, "the asks for the merge");
            });
        }
    }

    /// A retry that flume does not take at once. One refusal is said to nobody.
    /// After two in a row, or 30 minutes with no answer, the work waits for the
    /// person, once and with why, and the asks go on by the same key, at least
    /// 30 seconds apart.
    #[test]
    fn a_retry_that_flume_refuses() {
        const BUSY: &str = "the host opens no terminal now";
        let waits = |why: &str| {
            format!(
                "waits     tidy  The computer restarted while the agent was at work. {why}: \
                 flume retry chore--tidy --stage main.apply#1/1 --repository /clones/rollway\n"
            )
        };
        let refused = waits(&format!("Flume did not start it again: {BUSY}"));
        let silent = waits("Flume gave no answer to the retry for 30 minutes");
        for (refusals, is_silent, wait) in [
            (1, false, String::new()),
            (2, false, refused),
            (0, true, silent),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                let steps = [
                    applies(1, "base"),
                    restarted(CUT_AT),
                    applies(2, "base"),
                    Step::Lands(A),
                ];
                world.goes("chore--tidy", &steps);
                {
                    let mut state = world.0.lock().unwrap();
                    state.refuses = vec![BUSY; refusals];
                    if is_silent {
                        state.stops = vec![("retry", 1..usize::MAX)];
                    }
                }
                let (mut screen, told) = screen(tokio::time::sleep(Duration::from_secs(45 * 60)));
                let outcome = follow(&mut host, None, &mut screen).await;
                let goes_on = "started   tidy  from main\n\
                     apply     tidy  a Claude writes, with your words\n\
                     goes on   tidy  the computer was restarted while its agent worked\n";
                let lands = "apply     tidy  a Claude goes on\n\
                     landed    tidy  on main, aaaaaaa\n";
                let lands = if is_silent { "" } else { lands };
                let said = records(&told.lock().unwrap());
                assert_eq!(said, format!("{goes_on}{wait}{lands}"));
                let asked = world.answered();
                assert!(asked.iter().all(|(_, of)| *of == key(CUT_AT)), "{asked:?}");
                let at = world.0.lock().unwrap().retried.clone();
                if is_silent {
                    assert!(at.len() > 2, "{at:?}");
                } else {
                    assert_eq!(at.len(), refusals + 1);
                    done(outcome);
                }
                let apart = at.windows(2).map(|two| two[1] - two[0]).min();
                assert!(apart >= Some(Duration::from_secs(30)), "{apart:?}");
            });
        }
    }

    /// A retry that flume answers after four minutes holds back no other unit,
    /// whose landing is said long before, and no second ask is made meanwhile.
    /// The live line counts the unit among nothing that asks.
    #[test]
    fn a_slow_retry_beside_another_unit() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            ticks(&mut host);
            let units = [no_bolt(&id(0xc1), "slow"), no_bolt(&id(0xc2), "tidy")];
            approved(&host, id(0xa1), &[], &units).await;
            let steps = [
                applies(1, "base"),
                restarted(CUT_AT),
                applies(2, "base"),
                Step::Lands(A),
            ];
            world.goes("chore--slow", &steps);
            world.goes(
                "chore--tidy",
                &[
                    applies(1, "base"),
                    applies(1, "base"),
                    applies(1, "base"),
                    Step::Lands(B),
                ],
            );
            world.0.lock().unwrap().still_asks = 20;
            let late = Duration::from_secs(240);
            retries_after(late);
            let (mut screen, shown) = terminal(pending());
            let said: Arc<Mutex<Vec<(Instant, String)>>> = Arc::default();
            let kept = Arc::clone(&said);
            screen.say = Box::new(move |answer| {
                let said = (Instant::now(), record(answer));
                kept.lock().unwrap().push(said);
            });
            let outcome = follow(&mut host, None, &mut screen).await;
            retries_after(Duration::ZERO);
            done(outcome);
            drop(screen);
            let said = said.lock().unwrap();
            let when = |line: &str| {
                let mut lines = said.iter().filter(|(_, text)| text.starts_with(line));
                let at = lines.next().unwrap_or_else(|| panic!("{line}: {said:?}")).0;
                assert!(lines.next().is_none(), "{line}: {said:?}");
                at
            };
            let retried = world.0.lock().unwrap().retried.clone();
            assert_eq!(retried.len(), 1, "{retried:?}");
            assert!(when("landed    tidy") > retried[0]);
            assert!(when("landed    tidy") < retried[0] + late, "{said:?}");
            assert!(when("goes on   slow") < retried[0] + late, "{said:?}");
            when("landed    slow");
            let shown = shown.lock().unwrap();
            assert!(!shown.is_empty());
            let mut lines = shown.iter().flatten();
            assert!(lines.all(|line| !line.contains("asks you")), "{shown:?}");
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
                        "taken back The goal of the-bolt  a new unit joined it, so it is not merged yet",
                        "started   second  from bolt/the-bolt",
                        "landed    second  on the bolt, bbbbbbb",
                        "merging   The goal of the-bolt  Sluice is asked to merge it; flume holds the ask by no number, so no command of Rollway's takes it back",
                        "landed    The goal of the-bolt  on main, ccccccc",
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
                        "v1.BoltMergeRequested",
                        "v1.BoltMergeCancelRequested",
                        "v1.BoltMergeRequested",
                    ]
                );
            });
        }
    }

    /// The arguments of `flume merge` past its launch: the request `number`,
    /// at `head` or its cancel.
    fn merge_of(number: &str, head: Option<&str>) -> Vec<String> {
        let mut words = vec!["--number", number];
        match head {
            Some(head) => words.extend(["--head", head]),
            None => words.push("--cancel"),
        }
        words.extend(["--drive", "local", "--json"]);
        words.into_iter().map(str::to_owned).collect()
    }

    /// Each call of `flume merge`, past its launch, which is the one id that
    /// the bolt's place was launched with.
    fn merges(world: &World) -> Vec<Vec<String>> {
        let launches = world.calls("launch");
        let id = launches[0].iter().position(|each| each == "--id").unwrap();
        let id = &launches[0][id + 1];
        let calls = world.calls("merge").into_iter();
        calls
            .map(|call| {
                assert_eq!(call[1], *id);
                call[2..].to_vec()
            })
            .collect()
    }

    /// Of a flume that takes requests by number, a merge is asked for at the
    /// bolt's head by the first number, taken back by that number for a new
    /// unit, and asked for at the new head by the next.
    #[test]
    fn a_merge_asked_for_and_taken_back_by_its_number() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = under_test(&kit, true).await;
            assert_eq!(merges(&world), [merge_of("1", Some(A))]);
            let second = unit(&id(0xc2), Some(&id(0xb1)), "second", &[]);
            approved(&host, id(0xa2), &[], &[second]).await;
            world.goes("change--second", &[Step::Lands(B)]);
            {
                let mut state = world.0.lock().unwrap();
                state.withdrawn = vec![withdrawn()];
                state.again = vec![queued("2", json!("under_test")), Step::Lands(C)];
            }
            let (said, outcome) = followed(&mut host).await;
            assert!(said.contains("  Sluice is asked to merge it\n"), "{said}");
            done(outcome);
            assert_eq!(
                merges(&world),
                [
                    merge_of("1", Some(A)),
                    merge_of("1", None),
                    merge_of("2", Some(B)),
                ]
            );
            assert_eq!(world.calls("retry").len(), 0);
            assert_eq!(world.calls("withdraw").len(), 0);
        });
    }

    /// An ask that Rollway's store holds and that never reached flume, whose
    /// own store holds the canceled one before it: a follow that starts anew
    /// asks by the same number and goes on to the end, and neither it nor the
    /// plan says that the bolt waits for the person.
    #[test]
    fn a_later_ask_that_never_reached_flume() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = under_test(&kit, true).await;
            let second = unit(&id(0xc2), Some(&id(0xb1)), "second", &[]);
            approved(&host, id(0xa2), &[], &[second]).await;
            world.goes("change--second", &[Step::Lands(B)]);
            {
                let mut state = world.0.lock().unwrap();
                state.withdrawn = vec![withdrawn()];
                state.again = vec![queued("2", json!("under_test")), Step::Lands(C)];
                // The ask 1, its cancel, and then the ask 2.
                state.stops = vec![("merge", 3..4)];
            }
            super::super::run::run(&mut host, None).await.unwrap();
            let _ = flume::status(&world, "/clones/rollway".as_ref(), "change--second");
            super::super::run::run(&mut host, None).await.unwrap();
            let before = [
                merge_of("1", Some(A)),
                merge_of("1", None),
                merge_of("2", Some(B)),
            ];
            assert_eq!(merges(&world), before);
            assert_eq!(world.0.lock().unwrap().requests.len(), 1);

            let shown = super::super::plan::plan(&mut host, false).await.unwrap();
            assert!(!shown.text().contains("came back"), "{}", shown.text());
            let (said, outcome) = followed(&mut host).await;
            assert!(!said.contains("waits"), "{said}");
            done(outcome);
            assert_eq!(merges(&world)[..3], before);
            assert_eq!(merges(&world)[3..], [merge_of("2", Some(B))]);
        });
    }

    /// An ask that flume rejected, whose store holds the canceled one before
    /// it, and whose place still shows that one's submission withdrawn: a
    /// follow that starts anew asks by the next number and goes on to the end,
    /// and neither it nor the plan says that the bolt waits for the person.
    #[test]
    fn a_later_ask_that_flume_rejected() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = under_test(&kit, true).await;
            let second = unit(&id(0xc2), Some(&id(0xb1)), "second", &[]);
            approved(&host, id(0xa2), &[], &[second]).await;
            world.goes("change--second", &[Step::Lands(B)]);
            {
                let mut state = world.0.lock().unwrap();
                state.withdrawn = vec![withdrawn()];
                state.again = vec![queued("2", json!("under_test")), Step::Lands(C)];
                // It cancels the ask 1, and rejects the ask 2.
                state.rejects = Some("the merge queue takes no work now");
            }
            super::super::run::run(&mut host, None).await.unwrap();
            let _ = flume::status(&world, "/clones/rollway".as_ref(), "change--second");
            super::super::run::run(&mut host, None).await.unwrap();
            let before = [
                merge_of("1", Some(A)),
                merge_of("1", None),
                merge_of("2", Some(B)),
            ];
            assert_eq!(merges(&world), before);
            let newest = world.0.lock().unwrap().requests[1].clone();
            assert_eq!(newest["statuses"][0]["status"], "rejected");

            let shown = super::super::plan::plan(&mut host, false).await.unwrap();
            assert!(!shown.text().contains("came back"), "{}", shown.text());
            let (said, outcome) = followed(&mut host).await;
            assert!(!said.contains("waits"), "{said}");
            done(outcome);
            assert_eq!(merges(&world)[..3], before);
            assert_eq!(merges(&world)[3..], [merge_of("3", Some(B))]);
        });
    }

    /// The bolt `the-bolt` whose one unit landed at `A`, of a flume that takes
    /// requests by number, and whose merge no pass asked for yet.
    async fn landed_unasked(kit: &Kit) -> (Host, World) {
        let (mut host, world) = host(kit);
        world.0.lock().unwrap().merges = true;
        one_unit(&host).await;
        world.goes("change--first", &[Step::Lands(A)]);
        world.goes("bolt--the-bolt", &[queued("1", json!("under_test"))]);
        super::super::run::run(&mut host, None).await.unwrap();
        let _ = flume::status(&world, "/clones/rollway".as_ref(), "change--first");
        (host, world)
    }

    /// The bolt `the-bolt` whose two units landed in one push, `first` at `A`
    /// and `second` on top of it at `B`. Flume read the end of `first` last,
    /// and no pass asked for the merge yet.
    async fn landed_in_one_push(kit: &Kit) -> (Host, World) {
        let (mut host, world) = host(kit);
        world.0.lock().unwrap().merges = true;
        let bolt = id(0xb1);
        let units = [
            unit(&id(0xc1), Some(&bolt), "first", &[]),
            unit(&id(0xc2), Some(&bolt), "second", &[]),
        ];
        approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
        world.goes("change--first", &[Step::Lands(A)]);
        world.goes("change--second", &[Step::Lands(B)]);
        world.goes("bolt--the-bolt", &[queued("1", json!("under_test"))]);
        super::super::run::run(&mut host, None).await.unwrap();
        for place in ["change--second", "change--first"] {
            let _ = flume::status(&world, "/clones/rollway".as_ref(), place);
        }
        {
            let mut state = world.0.lock().unwrap();
            state.head = Some(B);
            state.lacks = vec![(A, B)];
        }
        (host, world)
    }

    /// Two units landed in one push and their ends were read in the wrong
    /// order: the merge is asked for once, where the branch stands.
    #[test]
    fn a_merge_of_two_units_that_landed_in_one_push() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = landed_in_one_push(&kit).await;
            for _ in 0..2 {
                super::super::run::run(&mut host, None).await.unwrap();
            }
            assert_eq!(merges(&world), [merge_of("1", Some(B))]);
        });
    }

    /// The branch stands at the earlier landing, as where somebody set it back
    /// or flume's copy is behind: a pass asks for nothing, and says which unit's
    /// work the branch lacks. Once it stands at the later one, the next pass
    /// asks there.
    #[test]
    fn a_branch_that_lacks_a_landing() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = landed_in_one_push(&kit).await;
            world.0.lock().unwrap().head = Some(A);
            for _ in 0..2 {
                let made = super::super::run::run(&mut host, None).await.unwrap();
                let text = made.text();
                assert!(text.contains("lacks the work of second,"), "{text}");
                assert!(!text.contains("manual"), "{text}");
            }
            assert_eq!(merges(&world), Vec::<Vec<String>>::new());
            world.0.lock().unwrap().head = Some(B);
            super::super::run::run(&mut host, None).await.unwrap();
            assert_eq!(merges(&world), [merge_of("1", Some(B))]);
        });
    }

    /// Main landed again while a take of it waited, so flume holds that take
    /// as withdrawn before it reads the newer one, and the same once more some
    /// minutes later: a single pass and a follow wait, and neither names the
    /// policy. The follow then asks by itself.
    #[test]
    fn a_take_that_a_newer_one_replaces() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = landed_unasked(&kit).await;
            {
                let mut state = world.0.lock().unwrap();
                state.head = Some(B);
                state.take = json!({"number": 2, "state": "withdrawn"});
            }
            let steps = [queued("1", json!("under_test")), Step::Lands(C)];
            world.goes("bolt--the-bolt", &steps);
            let made = super::super::run::run(&mut host, None).await.unwrap();
            let text = made.text();
            assert!(text.contains("the next pass looks again"), "{text}");
            assert!(!text.contains("manual"), "{text}");
            let newer = async {
                tokio::time::sleep(Duration::from_secs(20)).await;
                for (number, state, seconds) in
                    [(3, "open", 300), (3, "withdrawn", 200), (4, "open", 300)]
                {
                    world.0.lock().unwrap().take = json!({"number": number, "state": state});
                    tokio::time::sleep(Duration::from_secs(seconds)).await;
                }
                assert_eq!(merges(&world), Vec::<Vec<String>>::new());
                world.0.lock().unwrap().takes_main(C);
            };
            let ((said, outcome), ()) = tokio::join!(followed(&mut host), newer);
            assert!(!said.contains("manual"), "{said}");
            done(outcome);
            assert_eq!(merges(&world), [merge_of("1", Some(C))]);
        });
    }

    /// Main is being taken in for the first time and that never ends, or flume
    /// never says the head: the follow says why it waits, ends after 30 minutes
    /// and asks for nothing.
    #[test]
    fn a_head_that_never_comes() {
        for (is_taking, why) in [
            (true, "main is being taken into its branch"),
            (false, "flume does not say yet at which commit"),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = landed_unasked(&kit).await;
                {
                    let mut state = world.0.lock().unwrap();
                    state.no_head = !is_taking;
                    if is_taking {
                        state.take = json!({"number": 1, "state": "open"});
                    }
                }
                let began = Instant::now();
                let (said, outcome) = followed(&mut host).await;
                let minutes = began.elapsed().as_secs() / 60;
                assert_eq!(minutes, 30);
                assert!(said.contains(why), "{said}");
                let words = left(outcome);
                for part in [why, "for 30 minutes", "rollway run --follow"] {
                    assert!(words.contains(part), "{part}: {words}");
                }
                assert!(!words.contains("manual"), "{words}");
                assert_eq!(merges(&world), Vec::<Vec<String>>::new());
            });
        }
    }

    /// The newest take stays withdrawn: the follow ends after six minutes and
    /// names the commit to look at, and once an approval names it, one pass
    /// asks there.
    #[test]
    fn a_take_that_stays_withdrawn() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = landed_unasked(&kit).await;
            {
                let mut state = world.0.lock().unwrap();
                state.head = Some(B);
                state.take = json!({"number": 2, "state": "withdrawn"});
            }
            let began = Instant::now();
            let words = left(followed(&mut host).await.1);
            assert_eq!(began.elapsed().as_secs() / 60, 6);
            for part in [B, "look at that commit first", "policy the-bolt manual"] {
                assert!(words.contains(part), "{part}: {words}");
            }
            let policy = json!({"bolt": id(0xb1), "policy": "manual", "by": support::PLACE, "at": support::AT});
            support::write(&host, "v1.BoltPolicySet", policy).await;
            let yes = json!({
                "bolt": id(0xb1), "artifact": B, "approver": "mbr-ada", "at": support::AT,
            });
            let yes = support::approval_of(&host, yes, &support::a_key()).await;
            support::write(&host, "v1.BoltApproved", yes).await;
            super::super::run::run(&mut host, None).await.unwrap();
            assert_eq!(merges(&world), [merge_of("1", Some(B))]);
        });
    }

    /// Flume took main into the bolt's branch after its last unit landed: the
    /// next pass asks for the merge at the head of now, and none after it asks
    /// again.
    #[test]
    fn a_merge_asked_for_after_main_was_taken_in() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = landed_unasked(&kit).await;
            world.0.lock().unwrap().takes_main(B);
            for _ in 0..3 {
                super::super::run::run(&mut host, None).await.unwrap();
            }
            assert_eq!(merges(&world), [merge_of("1", Some(B))]);
            assert_eq!(asks(&kit).await, ["v1.BoltMergeRequested"]);
        });
    }

    /// Main is taken in as the merge is asked for, so flume turns the ask
    /// away: the next pass asks at the new head by the next number, no pass
    /// after it asks again, and the store holds both asks.
    #[test]
    fn a_merge_asked_for_as_the_branch_moves() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = landed_unasked(&kit).await;
            world.0.lock().unwrap().moves = Some(B);
            for _ in 0..4 {
                super::super::run::run(&mut host, None).await.unwrap();
            }
            let both = [merge_of("1", Some(A)), merge_of("2", Some(B))];
            assert_eq!(merges(&world), both);
            assert_eq!(asks(&kit).await, ["v1.BoltMergeRequested"; 2]);
        });
    }

    /// Flume found the branch at another commit, and its status still gives
    /// the one of that ask: no pass asks at it again, until the status gives
    /// the new one.
    #[test]
    fn a_head_that_flume_left_is_asked_for_once() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = landed_unasked(&kit).await;
            world.0.lock().unwrap().moves = Some(B);
            super::super::run::run(&mut host, None).await.unwrap();
            {
                let mut state = world.0.lock().unwrap();
                (state.head, state.take) = (None, Value::Null);
            }
            for _ in 0..2 {
                let made = super::super::run::run(&mut host, None).await.unwrap();
                let text = made.text();
                assert!(text.contains("at another commit than its status"), "{text}");
            }
            assert_eq!(merges(&world), [merge_of("1", Some(A))]);
            world.0.lock().unwrap().takes_main(B);
            super::super::run::run(&mut host, None).await.unwrap();
            assert_eq!(merges(&world)[1..], [merge_of("2", Some(B))]);
        });
    }

    /// A follow goes on by itself where the branch moves as it asks, and the
    /// bolt that landed closes at its landing, whatever head was asked for.
    #[test]
    fn a_follow_whose_bolt_moves_as_it_asks() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = landed_unasked(&kit).await;
            world.0.lock().unwrap().moves = Some(B);
            let steps = [queued("1", json!("under_test")), Step::Lands(C)];
            world.goes("bolt--the-bolt", &steps);
            done(followed(&mut host).await.1);
            let both = [merge_of("1", Some(A)), merge_of("2", Some(B))];
            assert_eq!(merges(&world), both);
            let (said, outcome) = followed(&mut host).await;
            assert_eq!(said, "");
            done(outcome);
            assert_eq!(merges(&world), both);
        });
    }

    /// A branch at a commit that no landing and no take of main left there:
    /// an auto bolt is not asked for, and says why; a manual one waits for an
    /// approval of that commit, also where one names an earlier head.
    #[test]
    fn a_head_with_work_that_the_plan_does_not_know() {
        for is_manual in [false, true] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = landed_unasked(&kit).await;
                world.0.lock().unwrap().head = Some(C);
                if is_manual {
                    let policy = json!({"bolt": id(0xb1), "policy": "manual", "by": support::PLACE, "at": support::AT});
                    support::write(&host, "v1.BoltPolicySet", policy).await;
                }
                let words = left(followed(&mut host).await.1);
                let next = if is_manual {
                    format!("rollway approve --bolt the-bolt --artifact {C}")
                } else {
                    format!(
                        "rollway bolt policy the-bolt manual --repository {}",
                        support::ROLLWAY
                    )
                };
                for part in [&*next, C, "flume does not say what put that commit there"] {
                    assert!(words.contains(part), "{part}: {words}");
                }
                assert_eq!(merges(&world), Vec::<Vec<String>>::new());
            });
        }
    }

    /// Flume gives no head of the bolt's branch, or a take of main is under
    /// way since an earlier one: the bolt waits and says so, and is asked for
    /// once flume says the head.
    #[test]
    fn a_head_that_flume_does_not_say() {
        for is_taking in [false, true] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = landed_unasked(&kit).await;
                {
                    let mut state = world.0.lock().unwrap();
                    state.no_head = !is_taking;
                    state.head = Some(B);
                    if is_taking {
                        state.take = json!({"number": 2, "state": "open"});
                    }
                }
                let made = super::super::run::run(&mut host, None).await.unwrap();
                let text = made.text();
                let why = if is_taking {
                    "main is being taken into its branch"
                } else {
                    "flume does not say yet"
                };
                assert!(text.contains(why), "{text}");
                assert!(!text.contains("manual"), "{text}");
                assert_eq!(merges(&world), Vec::<Vec<String>>::new());
                {
                    let mut state = world.0.lock().unwrap();
                    state.no_head = false;
                    state.takes_main(C);
                }
                super::super::run::run(&mut host, None).await.unwrap();
                assert_eq!(merges(&world), [merge_of("1", Some(C))]);
            });
        }
    }

    /// An ask that flume rejected is made again by the next number, by a run
    /// that starts anew, and one that stands is never made twice.
    #[test]
    fn a_merge_that_flume_rejected() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            {
                let mut state = world.0.lock().unwrap();
                state.merges = true;
                state.rejects = Some("the merge queue takes no work now");
            }
            one_unit(&host).await;
            world.goes("change--first", &[Step::Lands(A)]);
            world.goes("bolt--the-bolt", &[queued("1", json!("under_test"))]);
            super::super::run::run(&mut host, None).await.unwrap();
            let _ = flume::status(&world, "/clones/rollway".as_ref(), "change--first");
            let made = super::super::run::run(&mut host, None).await.unwrap();
            assert!(
                made.text().contains("the merge queue takes no work now"),
                "{}",
                made.text()
            );
            for _ in 0..3 {
                super::super::run::run(&mut host, None).await.unwrap();
            }
            assert_eq!(
                merges(&world),
                [merge_of("1", Some(A)), merge_of("2", Some(A))]
            );
        });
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
                said.contains("landed    The goal of the-bolt  on main, ccccccc\n"),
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

    /// A place that a person launched under the bolt's name is not the bolt's:
    /// flume refuses the bolt's own launch for it, and the follow says that the
    /// bolt came back, with flume's words, and starts no unit of it.
    #[test]
    fn a_bolt_whose_place_was_launched_by_hand() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            let launch = Launch {
                kind: "rollway/bolt".into(),
                name: "the-bolt".into(),
                ..Launch::default()
            };
            flume::launch(&world, &launch).unwrap();
            let (said, outcome) = followed(&mut host).await;
            let words = "its launch was refused: the place bolt--the-bolt stands already as ";
            assert_eq!(said.matches(words).count(), 1, "{said}");
            let left = left(outcome);
            assert!(left.contains(&format!("bolt/the-bolt: {words}")), "{left}");
            assert_eq!(world.launched(), ["bolt--the-bolt"]);
        });
    }

    /// The tests' flume makes one place for one id, as flume does: asked again
    /// it names that place, and its records give the id. While that place stands
    /// it takes no launch by another id.
    #[test]
    fn a_launch_asked_twice_by_one_id_makes_one_place() {
        let world = World::default();
        let launch = |id: &str| Launch {
            kind: "change".into(),
            name: "first".into(),
            id: Some(id.into()),
            ..Launch::default()
        };
        let made = flume::launch(&world, &launch("lch-1")).unwrap();
        let again = flume::launch(&world, &launch("lch-1")).unwrap();
        assert_eq!(again.store_id, made.store_id);
        assert_eq!(world.launched(), ["change--first"]);
        let mut places = rollway_rules::records::Places::default();
        places.take(&flume::launches(&world, "local", 0).unwrap().records);
        assert!(places.holds("lch-1") && !places.holds("lch-2"));
        let why = flume::launch(&world, &launch("lch-2")).unwrap_err().words;
        assert!(why.contains("change--first stands already"), "{why}");
        world
            .0
            .lock()
            .unwrap()
            .end("change--first", "dropped", None);
        flume::launch(&world, &launch("lch-2")).unwrap();
        assert_eq!(world.launched().len(), 2);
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
                said.ends_with("landed    The goal of the-bolt  on main, ccccccc\n"),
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
                "started   The goal of the-bolt  from main\n\
                 started   first  from bolt/the-bolt\n\
                 landed    first  on the bolt, aaaaaaa\n\
                 merging   The goal of the-bolt  Sluice is asked to merge it; flume holds the ask by no number, so no command of Rollway's takes it back\n\
                 sent back The goal of the-bolt  #3 failed on main.\n\
                 waits     The goal of the-bolt  asks you: \"Which one holds?\": \
                 flume retry /places/fix--the-bolt-1 --stage fix --words \"<your answer>\" --repository /clones/rollway\n\
                 code      The goal of the-bolt  a Claude goes on\n\
                 landed    The goal of the-bolt  on the bolt, bbbbbbb\n\
                 merging   The goal of the-bolt  Sluice is asked to merge it; flume holds the ask by no number, so no command of Rollway's takes it back\n\
                 checks    The goal of the-bolt  Sluice tests it\n\
                 landed    The goal of the-bolt  on main, ccccccc\n"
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
                    said.ends_with("landed    The goal of the-bolt  on main, ccccccc\n"),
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
                 landed    tidy  on main, aaaaaaa\n"
            );
            done(outcome);
        });
    }

    const DROPPED: &str = "dropped   first  Flume made a place for its launch, which you took back, so the place is dropped\n";

    /// flume holds no place of a launch that a member took back, and then one at
    /// the second look: the follow has it dropped, says so once, and ends.
    #[test]
    fn a_place_that_shows_at_the_second_look() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let launch = support::taken_back(&host, &[]).await;
            world.makes("first", &launch, 2);
            let (said, outcome) = followed(&mut host).await;
            assert_eq!(said, DROPPED);
            done(outcome);
            assert_eq!(world.calls("drop").len(), 1);
            assert_eq!(world.calls("launches").len(), 2);
        });
    }

    /// flume refuses the first read of a follow over a launch that a member took
    /// back, or its host is not up yet: the follow says so once, asks again, and
    /// ends once flume has answered.
    #[test]
    fn a_launch_taken_back_with_flume_away_at_first() {
        for why in ["the store is held", NOT_UP] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                support::taken_back(&host, &[]).await;
                world.0.lock().unwrap().unanswered = vec![("launches", 1..2, why)];
                let (said, outcome) = followed(&mut host).await;
                assert_eq!(said, format!("not read  flume's store  {why}\n"));
                done(outcome);
                assert_eq!(world.calls("launches").len(), 3);
                assert_eq!(world.calls("drop").len(), 0);
            });
        }
    }

    /// flume refuses to drop the place: the follow says it once, and ends with
    /// what is left, flume's words and the command.
    #[test]
    fn a_place_that_flume_does_not_drop() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let launch = support::taken_back(&host, &[]).await;
            world.makes("first", &launch, 1);
            let why = "the merge queue holds its branch";
            world.0.lock().unwrap().keeps = Some(why);
            let (said, outcome) = followed(&mut host).await;
            let words = format!(
                "Flume made a place for its launch, which you took back, and the place is not dropped: {why}: flume drop change--first --repository /clones/rollway"
            );
            assert_eq!(said, format!("not ended first  {words}\n"));
            let left = left(outcome);
            assert!(left.contains(&format!("first: {words}")), "{left}");
        });
    }

    /// The work landed after the member's drop: the follow says it once, however
    /// many passes another unit has it make, and undoes nothing.
    #[test]
    fn a_landing_after_the_drop_is_said_once() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let launch = support::taken_back(&host, &[no_bolt(&id(0xc2), "tidy")]).await;
            world.makes("first", &launch, 1);
            let _ = crate::flume::launches(&world, "local", 0).unwrap();
            {
                let mut state = world.0.lock().unwrap();
                state.end("change--first", "landed", Some(A));
            }
            world.goes("chore--tidy", &[works(1), Step::Lands(B)]);
            let (said, outcome) = followed(&mut host).await;
            let landed = format!(
                "landed    first  its work landed on bolt/the-bolt at {A} after it was dropped, and nothing is undone\n"
            );
            assert_eq!(said.matches("landed    first").count(), 1, "{said}");
            assert!(said.contains(&landed), "{said}");
            assert!(
                said.ends_with("landed    tidy  on main, bbbbbbb\n"),
                "{said}"
            );
            done(outcome);
            assert_eq!(world.calls("drop").len(), 0);
            let (standing, _) = host.store.read().await.unwrap();
            let first = standing.plan.unit(&id(0xc1)).unwrap();
            assert_eq!(first.state, UnitState::Dropped);
        });
    }

    /// A bolt whose kind no lock records comes back and starts nothing: the
    /// follow says so once and ends, with the command that locks the kind and
    /// the two that answer the bolt.
    #[test]
    fn a_bolt_whose_kind_is_not_locked() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            world.0.lock().unwrap().unlocked = true;
            let (said, outcome) = followed(&mut host).await;
            let lock = "lock its kind first: flume kinds lock --host rollway/plan@9 rollway/bolt@1";
            assert_eq!(said.matches(lock).count(), 1, "{said}");
            assert!(said.starts_with("came back "), "{said}");
            let words = left(outcome);
            for part in [
                lock,
                "rollway retry --bolt the-bolt",
                "first: its bolt came back",
            ] {
                assert!(words.contains(part), "{part}: {words}");
            }
            let (standing, _) = host.store.read().await.unwrap();
            assert!(standing.bolt_came_back(&id(0xb1)).is_some());
            assert_eq!(world.launched(), Vec::<String>::new());
        });
    }

    /// A retry of a bolt that came back starts no unit on a replaced rule, so the
    /// follow says of that unit that it waits for planning, and of one with no rule
    /// that its bolt came back.
    #[test]
    fn a_bolt_that_came_back_with_a_unit_on_a_replaced_rule() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let bolt = id(0xb1);
            let ruled = unit(&id(0xc1), Some(&bolt), "ruled", &[]);
            let mut free = unit(&id(0xc2), Some(&bolt), "free", &[]);
            free["claims"] = json!([]);
            let bolts = [made_bolt(&bolt, "the-bolt")];
            approved(&host, id(0xa1), &bolts, &[ruled, free]).await;
            let (rule, _) = support::CLAIM.split_once('@').unwrap();
            {
                let mut world = world.0.lock().unwrap();
                world.unlocked = true;
                world.in_force = vec![format!("{rule}@222222222222")];
            }
            let words = left(followed(&mut host).await.1);
            for part in [
                "  bolt/the-bolt: ",
                &format!("  ruled: {}", amendments::WAITS_FOR_PLANNING),
                &format!("rollway ask {} {rule}", support::ROLLWAY),
                "  free: its bolt came back",
            ] {
                assert!(words.contains(part), "{part}: {words}");
            }
            assert_eq!(words.matches("its bolt came back").count(), 1, "{words}");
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
            support::write(&host, "v1.BoltPolicySet", policy).await;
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
            support::write(&host, "v1.BoltPolicySet", policy).await;
            let yes = json!({
                "bolt": id(0xb1), "artifact": A, "approver": "mbr-ada", "at": support::AT,
            });
            let yes = support::approval_of(&host, yes, &support::a_key()).await;
            support::write(&host, "v1.BoltApproved", yes).await;
            world.goes("change--first", &[Step::Lands(A)]);
            world.goes("change--second", &[Step::Lands(B)]);
            let words = left(followed(&mut host).await.1);
            let yes = format!("rollway approve --bolt the-bolt --artifact {B}");
            assert!(words.contains(&yes), "{words}");
            assert_eq!(world.calls("retry"), Vec::<Vec<String>>::new());
        });
    }

    /// A manual bolt whose approved head moved by a take of main waits for an
    /// approval of the head of now.
    #[test]
    fn a_manual_bolt_that_took_main_in_after_its_yes() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = landed_unasked(&kit).await;
            let policy = json!({"bolt": id(0xb1), "policy": "manual", "by": support::PLACE, "at": support::AT});
            support::write(&host, "v1.BoltPolicySet", policy).await;
            let yes = json!({
                "bolt": id(0xb1), "artifact": A, "approver": "mbr-ada", "at": support::AT,
            });
            let yes = support::approval_of(&host, yes, &support::a_key()).await;
            support::write(&host, "v1.BoltApproved", yes).await;
            world.0.lock().unwrap().takes_main(B);
            let words = left(followed(&mut host).await.1);
            let yes = format!("rollway approve --bolt the-bolt --artifact {B}");
            assert!(words.contains(&yes), "{words}");
            assert_eq!(merges(&world), Vec::<Vec<String>>::new());
        });
    }

    /// The words of a follow that ends with something left.
    fn left(outcome: Outcome) -> String {
        match outcome {
            Err(Refused::Words(words)) => words,
            outcome => panic!("{outcome:?}"),
        }
    }

    /// The unit `tidy` at work, launched while new work might start, and `later`, which
    /// is approved since; and what the drive then says of new work, which a test can
    /// change.
    async fn one_at_work(host: &mut Host, world: &World, then: NewWork) -> Arc<Mutex<NewWork>> {
        approved(host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
        world.goes("chore--tidy", &[works(1)]);
        run::run(host, None).await.unwrap();
        approved(host, id(0xa2), &[], &[no_bolt(&id(0xc2), "later")]).await;
        support::new_work(host, then)
    }

    #[test]
    fn joining_takes_a_bolt_at_work_to_its_landing() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            one_unit(&host).await;
            world.goes("change--first", &[works(1), works(1), Step::Lands(A)]);
            world.goes(
                "bolt--the-bolt",
                &[queued("1", json!("under_test")), Step::Lands(C)],
            );
            run::run(&mut host, None).await.unwrap();
            support::new_work(&mut host, support::joining());
            let (said, outcome) = followed(&mut host).await;
            assert!(
                said.contains("landed    first  on the bolt, aaaaaaa\n"),
                "{said}"
            );
            assert!(said.contains("Sluice is asked to merge it"), "{said}");
            assert!(said.ends_with("on main, ccccccc\n"), "{said}");
            done(outcome);
        });
    }

    /// While a unit is at work, a follow asks again each minute, and it starts what
    /// waited within a minute of the end of the join, or of the answer that was not
    /// known, with nothing written to the store.
    #[test]
    fn joining_that_is_given_up_while_a_unit_runs() {
        for held in [support::joining(), support::not_known()] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                let says = one_at_work(&mut host, &world, held).await;
                let seen = world.clone();
                let ends = async move {
                    tokio::time::sleep(Duration::from_secs(10 * 60)).await;
                    assert_eq!(seen.launched(), ["chore--tidy"]);
                    *says.lock().unwrap() = NewWork::Starts;
                    // A minute, and the time to the next look.
                    tokio::time::sleep(AGAIN + LATE).await;
                    assert_eq!(seen.launched(), ["chore--tidy", "chore--later"]);
                    seen.goes("chore--tidy", &[Step::Lands(A)]);
                    seen.goes("chore--later", &[Step::Lands(B)]);
                };
                let ((said, outcome), ()) = tokio::join!(followed(&mut host), ends);
                assert_eq!(said.matches("not started").count(), 1, "{said}");
                done(outcome);
            });
        }
    }

    /// Only the join is left: the follow names it with its time, and the unit that
    /// waits for it with the one that waits for that unit, and asks nothing of a person
    /// but the command that starts a run once the join is given up.
    #[test]
    fn joining_alone_is_left() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            one_at_work(&mut host, &world, support::joining()).await;
            let bolt = id(0xb1);
            let units = [
                unit(&id(0xc3), Some(&bolt), "first", &[]),
                unit(&id(0xc4), Some(&bolt), "second", &[&id(0xc3)]),
            ];
            approved(&host, id(0xa3), &[made_bolt(&bolt, "the-bolt")], &units).await;
            world.goes("chore--tidy", &[works(1), Step::Lands(A)]);
            let (_, outcome) = followed(&mut host).await;
            assert_eq!(crate::commands::printed(&outcome, false).exit, 1);
            assert_eq!(
                left(outcome),
                "this drive is joining a cloud since 8:15 AM UTC, so this waits:\n  \
                 later\n  first\n  second: it waits for first\n\
                 once the join is given up, go on with: rollway run --follow"
            );
            assert_eq!(world.launched(), ["chore--tidy"]);
        });
    }

    #[test]
    fn joining_that_is_not_known_is_left() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            one_at_work(&mut host, &world, support::not_known()).await;
            world.goes("chore--tidy", &[works(1), Step::Lands(A)]);
            assert_eq!(
                left(followed(&mut host).await.1),
                "it is not known whether this drive is joining a cloud: host.toml does not read, \
                 so this waits:\n  later\n\
                 once that is known, go on with: rollway run --follow"
            );
        });
    }

    /// What waits for a person is left too, so the words of any other end stand, with
    /// the held unit among what is left.
    #[test]
    fn joining_beside_a_unit_that_came_back() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            one_at_work(&mut host, &world, support::joining()).await;
            world.goes("chore--tidy", &[works(1), Step::Drops]);
            let words = left(followed(&mut host).await.1);
            assert!(
                words.starts_with("only a person can take the plan further"),
                "{words}"
            );
            assert!(words.contains("rollway retry tidy"), "{words}");
            assert!(
                words.contains("later: waits for this drive to join a cloud"),
                "{words}"
            );
        });
    }

    /// What the file of the last run says of its end, which is the store as it
    /// stands where it says anything.
    async fn is_settled(host: &Host) -> bool {
        let folder = host.store.run().unwrap();
        let Some(settled) = folder.settled() else {
            return false;
        };
        assert_eq!(settled.count, count(host).await);
        let first = host.store.reading(|reading| reading.first()).await.unwrap();
        assert_eq!(settled.store, first);
        true
    }

    async fn is_manual(host: &Host) {
        let (by, at) = (support::PLACE, support::AT);
        let policy = json!({"bolt": id(0xb1), "policy": "manual", "by": by, "at": at});
        support::write(host, "v1.BoltPolicySet", policy).await;
    }

    #[test]
    fn a_done_plan_is_settled() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            world.goes("chore--tidy", &[works(1), Step::Lands(A)]);
            assert!(!is_settled(&host).await);
            done(followed(&mut host).await.1);
            assert!(is_settled(&host).await);
            // It read each record of flume's.
            let settled = host.store.run().unwrap().settled().unwrap();
            let records = world.0.lock().unwrap().records.len();
            assert_eq!(settled.flume, i64::try_from(records).unwrap());
            assert!(records > 0);
        });
    }

    /// A manual bolt with no approval, and one whose approval is of an older head:
    /// each waits for an approval alone.
    #[test]
    fn a_manual_bolt_is_settled_with_no_approval_of_its_head() {
        for has_an_older in [false, true] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                two_units(&host).await;
                is_manual(&host).await;
                if has_an_older {
                    let yes = json!({
                        "bolt": id(0xb1), "artifact": A, "approver": "mbr-ada", "at": support::AT,
                    });
                    let yes = support::approval_of(&host, yes, &support::a_key()).await;
                    support::write(&host, "v1.BoltApproved", yes).await;
                }
                world.goes("change--first", &[Step::Lands(A)]);
                world.goes("change--second", &[Step::Lands(B)]);
                let words = left(followed(&mut host).await.1);
                assert!(words.contains("--artifact"), "{words}");
                assert!(is_settled(&host).await, "{has_an_older}");
            });
        }
    }

    /// A unit that came back, with one that waits for it.
    #[test]
    fn a_unit_that_came_back_is_settled() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            world.goes("change--first", &[works(1), Step::Drops]);
            let words = left(followed(&mut host).await.1);
            assert!(words.contains("rollway retry first"), "{words}");
            assert!(words.contains("second: it waits for first"), "{words}");
            assert!(is_settled(&host).await);
        });
    }

    /// Whether the file of the last run says that new work was held back.
    fn was_held(host: &Host) -> bool {
        host.store.run().unwrap().settled().unwrap().held
    }

    /// A run that ends with one unit left, which waits for the join, says so, and that
    /// new work was held back then. One that ends after the join does not.
    #[test]
    fn a_run_that_ends_during_a_join_is_settled() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let says = one_at_work(&mut host, &world, support::joining()).await;
            world.goes("chore--tidy", &[works(1), Step::Lands(A)]);
            left(followed(&mut host).await.1);
            assert!(is_settled(&host).await);
            assert!(was_held(&host));

            *says.lock().unwrap() = NewWork::Starts;
            world.goes("chore--later", &[Step::Lands(B)]);
            done(followed(&mut host).await.1);
            assert!(is_settled(&host).await);
            assert!(!was_held(&host));
        });
    }

    #[test]
    fn a_unit_that_waits_for_planning_is_settled() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let mut ruled = no_bolt(&id(0xc1), "ruled");
            ruled["claims"] = json!([support::CLAIM]);
            approved(&host, id(0xa1), &[], &[ruled]).await;
            let (rule, _) = support::CLAIM.split_once('@').unwrap();
            world.0.lock().unwrap().in_force = vec![format!("{rule}@222222222222")];
            let words = left(followed(&mut host).await.1);
            assert!(words.contains(amendments::WAITS_FOR_PLANNING), "{words}");
            assert!(is_settled(&host).await);
        });
    }

    /// flume can still take the launch of a started unit that it holds none of.
    #[test]
    fn a_started_unit_with_no_launch_is_not_settled() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            world.0.lock().unwrap().stops = vec![("launch", 1..2)];
            left(followed(&mut host).await.1);
            assert!(!is_settled(&host).await);
        });
    }

    #[test]
    fn a_boom_that_does_not_answer_is_not_settled() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let mut ruled = no_bolt(&id(0xc1), "ruled");
            ruled["claims"] = json!([support::CLAIM]);
            approved(&host, id(0xa1), &[], &[ruled]).await;
            world.0.lock().unwrap().is_boom_away = true;
            let words = left(followed(&mut host).await.1);
            assert!(words.contains(amendments::WAITS_FOR_BOOM), "{words}");
            assert!(!is_settled(&host).await);
        });
    }

    /// Ten runs that the resident starts and that each end at once with the same
    /// words leave the lines of one. The eleventh ends with others, and adds its own.
    #[test]
    fn ten_runs_with_the_same_end_and_their_kept_lines() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let mut ruled = no_bolt(&id(0xc1), "ruled");
            ruled["claims"] = json!([support::CLAIM]);
            approved(&host, id(0xa1), &[], &[ruled]).await;
            world.0.lock().unwrap().is_boom_away = true;
            let mut first = None;
            for run in 1..=11 {
                if run == 11 {
                    let (rule, _) = support::CLAIM.split_once('@').unwrap();
                    let mut world = world.0.lock().unwrap();
                    world.is_boom_away = false;
                    world.in_force = vec![format!("{rule}@222222222222")];
                }
                let (mut screen, _) = screen(pending());
                left(follow_for_host(&mut host, None, &mut screen).await);
                let file = lines(&host, |_| true);
                let ends = |line: &&Line| matches!(line, Line::Last(_));
                assert!(ends(&file.last().unwrap()));
                let first = first.get_or_insert_with(|| file.clone());
                if run < 11 {
                    assert_eq!(&file, first, "{run}");
                } else {
                    assert!(file.starts_with(first) && file.len() > first.len());
                    assert_eq!(file.iter().filter(ends).count(), 2);
                }
            }
        });
    }

    /// The unit `tidy`, whose run ended at `ended` with the unit left, as at a
    /// restart of the computer. flume takes its launch from now on.
    async fn paused(host: &mut Host, world: &World, ended: &str) {
        approved(host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
        world.0.lock().unwrap().stops = vec![("launch", 1..2)];
        left(followed(host).await.1);
        world.goes("chore--tidy", &[works(1), Step::Lands(A)]);
        let ended = OffsetDateTime::parse(ended, &Rfc3339).unwrap();
        let lock = host.store.run().unwrap().path().join("lock");
        let lock = std::fs::File::options().write(true).open(lock).unwrap();
        lock.set_modified(ended.into()).unwrap();
    }

    /// The run that the resident starts after a pause says so first, with the day
    /// where it is not today, and prints nothing itself. A window that opens later
    /// prints it, and its JSON names the moment.
    #[test]
    fn a_run_that_went_on_after_a_pause() {
        for (ended, since) in [
            ("2026-12-11T08:51:00Z", "8:51 AM UTC"),
            ("2026-12-10T15:51:00Z", "3:51 PM UTC on 10 December"),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                paused(&mut host, &world, ended).await;
                let before = lines(&host, |_| true).len();
                let (mut quiet, _) = screen(pending());
                follow_for_host(&mut host, None, &mut quiet).await.unwrap();

                let words = format!(
                    "Nothing ran on this drive since {since}. Rollway went on with 1 unit by itself."
                );
                let file = lines(&host, |_| true);
                let Line::Record(change, value) = &file[before] else {
                    panic!("{file:?}");
                };
                assert_eq!(value["change"], "went_on");
                assert_eq!(value["since_at"], ended);
                assert_eq!(value["words"], *words);
                let page = Scroll::at(None).page(change);
                assert!(tagged(&[page], 200).starts_with(" Nothing ran"));

                let (mut window, told) = screen(pending());
                watch::watch(&host, watch::Since::LastYes, &mut window)
                    .await
                    .unwrap();
                let said = records(&told.lock().unwrap());
                assert!(said.contains(&format!("\n{words}\n")), "{said}");
            });
        }
    }

    /// A yes that no run has read, on a drive on which nothing ran since yesterday:
    /// nothing paused for it.
    #[test]
    fn a_new_yes_that_no_run_went_on_from() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            paused(&mut host, &world, "2026-12-10T15:51:00Z").await;
            later(&host).await;
            world.goes("chore--later", &[works(1), Step::Lands(B)]);
            let (mut quiet, _) = screen(pending());
            follow_for_host(&mut host, None, &mut quiet).await.unwrap();
            let is_said = lines(
                &host,
                |line| matches!(line, Line::Record(change, _) if change.change == What::WentOn),
            );
            assert_eq!(is_said, []);
            assert_eq!(world.launched(), ["chore--tidy", "chore--later"]);
        });
    }

    /// The unit `tidy`, whose stage a restart cut off while a run followed it, at
    /// 8:51 AM. Its place then takes the steps `then`.
    async fn paused_by_a_restart(host: &mut Host, world: &World, then: &[Step]) {
        approved(host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
        world.goes("chore--tidy", &[applies(1, "base")]);
        let (mut screen, _) = screen(tokio::time::sleep(Duration::from_secs(5)));
        follow(host, None, &mut screen).await.unwrap();
        support::last_ran(host, "2026-12-11T08:51:00Z");
        let steps = [&[restarted(CUT_AT)], then].concat();
        world.goes("chore--tidy", &steps);
    }

    /// The run that the resident starts after the restart that cut a stage off:
    /// it says the pause first and then that the unit goes on, and flume is asked
    /// for one retry and no second launch.
    #[test]
    fn a_unit_cut_off_for_the_host_goes_on_after_the_pause() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let then = [applies(2, "base"), Step::Lands(A)];
            paused_by_a_restart(&mut host, &world, &then).await;
            let before = lines(&host, |_| true).len();
            let (mut quiet, _) = screen(pending());
            done(follow_for_host(&mut host, None, &mut quiet).await);

            let asked = world.answered();
            assert_eq!(asked, [("chore--tidy".to_owned(), key(CUT_AT))]);
            assert_eq!(world.launched(), ["chore--tidy"]);
            let file = lines(&host, |_| true).split_off(before);
            let said = file.iter().filter_map(|line| match line {
                Line::Record(change, _) => Some(change.change),
                _ => None,
            });
            let said: Vec<What> = said.collect();
            assert_eq!(said.first(), Some(&What::WentOn), "{said:?}");
            assert_eq!(said.last(), Some(&What::Landed), "{said:?}");
            for once in [What::WentOn, What::GoesOn] {
                assert_eq!(said.iter().filter(|each| **each == once).count(), 1);
            }
            assert!(is_settled(&host).await);
        });
    }

    /// A run that ends while the question of a cut-off stage stands, since flume
    /// falls silent or the resident stops it: flume can still take the retry with
    /// no new event of Rollway's store.
    #[test]
    fn a_question_cut_off_for_the_host_is_not_settled() {
        const BUSY: &str = "the host opens no terminal now";
        for is_silent in [true, false] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                paused_by_a_restart(&mut host, &world, &[]).await;
                {
                    let mut state = world.0.lock().unwrap();
                    state.refuses = vec![BUSY; 1000];
                    if is_silent {
                        let calls =
                            |act: &str| state.calls.iter().filter(|call| call[0] == act).count();
                        let (launches, statuses) = (calls("launches"), calls("status"));
                        state.stops = vec![
                            ("launches", launches + 20..usize::MAX),
                            ("status", statuses + 20..usize::MAX),
                        ];
                    }
                }
                let stop = async move {
                    if is_silent {
                        pending::<()>().await;
                    }
                    tokio::time::sleep(Duration::from_secs(120)).await;
                };
                let (mut quiet, _) = screen(stop);
                let outcome = follow_for_host(&mut host, None, &mut quiet).await;
                assert_eq!(outcome.is_err(), is_silent, "{outcome:?}");
                assert!(!world.answered().is_empty());
                assert!(world.0.lock().unwrap().taken.is_empty());
                let ends = lines(&host, |line| matches!(line, Line::Last(_)));
                assert!(!ends.is_empty());
                assert!(!is_settled(&host).await, "{is_silent}");
            });
        }
    }

    /// A unit whose work was there already has merged, and says so in one
    /// line; the follow goes on with the other and ends done.
    #[test]
    fn a_unit_whose_place_ended_done() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let units = [no_bolt(&id(0xc1), "asks"), no_bolt(&id(0xc2), "tidy")];
            approved(&host, id(0xa1), &[], &units).await;
            world.goes("chore--asks", &[Step::Done]);
            world.goes("chore--tidy", &[works(1), works(1), Step::Lands(A)]);
            let (said, outcome) = followed(&mut host).await;
            let line =
                "landed    asks  its work was there already, so it counts as merged with nothing to merge\n";
            assert_eq!(said.matches(line).count(), 1, "{said}");
            done(outcome);
        });
    }

    /// A bolt whose place is dropped while its unit is queued: the follow says
    /// once that it came back, however many passes it makes, and ends once
    /// nothing runs, with the bolt first in what is left and its unit after it.
    /// Nothing that it says has a person ask flume for the place.
    #[test]
    fn a_bolt_whose_place_was_dropped() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            let bolt = id(0xb1);
            let units = [
                unit(&id(0xc1), Some(&bolt), "first", &[]),
                no_bolt(&id(0xc2), "tidy"),
            ];
            approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            run::scripts::starts_bolt(&host, 1, 1).await;
            let place = "bolt--the-bolt";
            let launch = Launch {
                kind: "rollway/bolt".into(),
                name: "the-bolt".into(),
                id: Some(run::scripts::launch_of_bolt(1, 1)),
                ..Launch::default()
            };
            flume::launch(&world, &launch).unwrap();
            world.0.lock().unwrap().end(place, "dropped", None);
            world.goes("chore--tidy", &[works(1), works(1), Step::Lands(A)]);
            let (said, outcome) = followed(&mut host).await;
            let named = format!("--bolt the-bolt --repository {}", support::ROLLWAY);
            let line = format!(
                "its place was dropped; try it again: rollway retry {named}, \
                 or drop it: rollway drop {named}"
            );
            assert_eq!(said.matches(&line).count(), 1, "{said}");
            assert_eq!(said.matches("came back").count(), 1, "{said}");
            let words = left(outcome);
            let left = format!("  bolt/the-bolt: {line}\n  first: its bolt came back\n");
            assert!(words.contains(&left), "{words}");
            assert!(!format!("{said}{words}").contains("flume launch"));
            assert_eq!(world.launched(), [place, "chore--tidy"]);
        });
    }

    /// The record of a bolt's launch does not read: a follow says once that
    /// nothing holds when the branch was made, however many passes it makes, and
    /// the bolt lands.
    #[test]
    fn a_follow_names_an_unread_launch_of_a_bolt_once() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            run::scripts::starts_bolt(&host, 1, 1).await;
            let launch = Launch {
                kind: "rollway/bolt".into(),
                name: "the-bolt".into(),
                id: Some(run::scripts::launch_of_bolt(1, 1)),
                ..Launch::default()
            };
            flume::launch(&world, &launch).unwrap();
            world.0.lock().unwrap().records[0]["launch"]["launched_at"] = json!(7);
            world.goes("change--first", &[works(1), Step::Lands(A)]);
            world.goes("change--second", &[works(1), Step::Lands(B)]);
            world.goes("bolt--the-bolt", &[Step::Lands(C)]);
            let (said, outcome) = followed(&mut host).await;
            let words = "does not hold when its branch was made";
            assert_eq!(flat(&said).matches(words).count(), 1, "{said}");
            done(outcome);
        });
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

    /// The launch of the second try of a bolt whose place was dropped carries the
    /// run's priority, as that of the first does.
    #[test]
    fn a_dropped_bolt_keeps_its_priority() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            host.priority = Some(5);
            one_unit(&host).await;
            super::super::run::run(&mut host, None).await.unwrap();
            let dropped = "bolt--the-bolt";
            world.0.lock().unwrap().end(dropped, "dropped", None);
            super::super::run::run(&mut host, None).await.unwrap();
            let launch = |attempt| run::scripts::launch_of_bolt(1, attempt);
            let retry = json!({
                "work": {"type": "bolt", "id": id(0xb1)}, "launch": launch(1),
                "words": null, "member": "mbr-ada", "place": null,
                "request_number": null, "at": support::NOW,
            });
            support::write(&host, "v1.WorkRetryRequested", retry).await;
            super::super::run::run(&mut host, None).await.unwrap();
            let launches = world.calls("launch").into_iter();
            let launches = launches.filter(|call| call.contains(&"the-bolt".to_owned()));
            let given = launches.map(|call| {
                let after = |option: &str| {
                    let at = call.iter().position(|each| each == option).unwrap();
                    call[at + 1].clone()
                };
                (after("--id"), after("--priority"))
            });
            let expected = [1, 2].map(|attempt| (launch(attempt), "5".to_owned()));
            assert_eq!(given.collect::<Vec<_>>(), expected);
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
            title: "tidy".into(),
            heading: None,
            place: "chore--tidy".into(),
            id: None,
            folder: "/my clones/atlas".into(),
            given: None,
            drop_command: None,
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
            "waits     tidy  no terminal of flume's opens it, so start it in one: \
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
                    title: "greeting".into(),
                    heading: None,
                    place: "change--greeting".into(),
                    id: None,
                    folder: "/clones/atlas".into(),
                    given: Some(Given {
                        plans: false,
                        claims: claims.collect(),
                    }),
                    drop_command: None,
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
            let line = self.told.now().line(now, Duration::from_secs(9));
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
                format!("code      greeting  a Claude writes, with your words{given}\n")
            );
            assert_eq!(looks.sees(2, code("begun", 1, "base")), "");
            let again = looks.sees(4, code("begun", 2, "base"));
            assert_eq!(again, "code      greeting  a Claude goes on\n");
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
            "apply     greeting  a Claude writes\n"
        );
        assert_eq!(start.given, None);
    }

    /// A follow that comes later did not see the agent begin, though flume
    /// gives when it did.
    #[test]
    fn an_agents_start_that_a_later_follow_finds() {
        let works =
            "greeting  a Claude writes, with your words and the rule a-greeting-is-friendly\n";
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
        assert_eq!(looks.line(5).unwrap(), "1 at work for 65s");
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
            let begins = "code      The goal of the-bolt  a Claude writes\n";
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
                 code      greeting  a Claude writes, with your words\n\
                 code      greeting  wrote: test: greet a friend\n\
                 code      greeting  wrote: feat: say hello friend\n\
                 code      greeting  done, 2 commits in 0 s\n\
                 landed    greeting  on main, bbbbbbb\n"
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
                 code      greeting  a Claude writes, with your words\n\
                 code      greeting  wrote: test: greet a friend\n\
                 landed    greeting  on main, aaaaaaa\n"
            );
        });

        let mut looks = Looks::new(&[], true);
        looks.branch = vec![(A, "test: greet a friend")];
        looks.sees(0, code("begun", 1, "base"));
        looks.gives = false;
        let end = "code      greeting  done, in 4 s\n";
        assert_eq!(looks.sees(4, code("delivered", 1, A)), end);
        looks.gives = true;
        let wrote = "code      greeting  wrote: test: greet a friend\n";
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
                "apply     greeting  a Claude writes, with your words\n",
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
            "code      greeting  wrote: feat: say hello friend\n\
             code      greeting  done, 1 commit in 1 min 32 s\n"
        );
        assert_eq!(looks.sees(94, code("delivered", 1, A)), "");
    }

    /// No commit is said where the head stands as it did at the start, and
    /// where it moved with no commit that is known, no count.
    #[test]
    fn an_agents_end_with_no_commit() {
        let mut looks = Looks::new(&[], true);
        looks.sees(0, code("begun", 1, "base"));
        let end = "code      greeting  done, no commit in 2 h 5 min\n";
        assert_eq!(looks.sees(7_509, code("delivered", 1, "base")), end);

        let mut looks = Looks::new(&[], true);
        looks.sees(0, code("begun", 1, "base"));
        let end = "code      greeting  done, in 45 s\n";
        assert_eq!(looks.sees(45, code("delivered", 1, C)), end);
    }

    /// A start that neither a look nor flume gives leaves out the time, and
    /// flume's own is counted from.
    #[test]
    fn an_agents_end_whose_start_nobody_saw() {
        let mut looks = Looks::new(&[], false);
        looks.branch = vec![(A, "feat: say hello friend")];
        looks.sees(0, code("begun", 1, A));
        let end = "code      greeting  done, 1 commit\n";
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
        let end = "code      greeting  done, 1 commit in 1 min 32 s\n";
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
            "waits     greeting  asks you: \"Which color?\": flume retry change--greeting \
             --stage code --words \"<your answer>\" --repository /clones/atlas\n"
        );
        let live = "nothing at work for 9s, 1 asks you";
        assert_eq!(looks.line(5).as_deref(), Some(live));
    }

    /// A place that somebody holds reads as held, with who placed the hold,
    /// since when, until what and its words, and with no command: on its next
    /// stage, on its submission, and on a question from before it, which
    /// stands under the hold. Where flume does not say who placed it, the
    /// line says that. A question, a failure and a stage that never began or
    /// that stopped keep their own words, a hold on a later move beside them
    /// or not.
    #[test]
    fn a_hold_and_what_is_none() {
        let since = 1_798_321_310;
        let hold = |on: &str, stage: Option<&str>| {
            json!([{
                "on": on, "stage": stage, "by": "example/planner", "since": since,
                "words": "Not before\nthe first.",
            }])
        };
        let waits = |why: &str, stage: Option<&str>, words: Option<&str>| json!({"act": "retry", "why": why, "stage": stage, "words": words});
        let by = "by example/planner, since 9:41 PM UTC on 26 December";
        let retry = "flume retry change--greeting --stage code";
        let clone = "--repository /clones/atlas";
        let stage = Some("code");
        let cases = [
            (
                hold("stage", stage),
                waits("on_hold", stage, Some("on hold")),
                format!("held      greeting  {by}, until it is started: Not before the first.\n"),
            ),
            (
                hold("submission", None),
                waits("on_hold", None, None),
                format!("held      greeting  {by}, until it is sent to the merge queue: Not before the first.\n"),
            ),
            (
                json!([{"on": "submission", "since": since}]),
                waits("on_hold", None, Some("Lands later.")),
                "held      greeting  flume does not say by whom, since 9:41 PM UTC on 26 December, \
                 until it is sent to the merge queue: Lands later.\n"
                    .to_owned(),
            ),
            (
                hold("waiting", None),
                waits("answer", stage, Some("Which color?")),
                format!(
                    "held      greeting  {by}, until its question is answered: Not before the first. \
                     before the hold: Which color?\n"
                ),
            ),
            (
                hold("waiting", None),
                waits("never_begun", stage, None),
                format!("held      greeting  {by}, until it is started again: Not before the first.\n"),
            ),
            (
                hold("submission", None),
                waits("answer", stage, Some("Which color?")),
                format!("waits     greeting  asks you: \"Which color?\": {retry} --words \"<your answer>\" {clone}\n"),
            ),
            (
                json!([]),
                waits("failed", stage, Some("the tests are red")),
                format!("waits     greeting  the tests are red: {retry} {clone}\n"),
            ),
            (
                json!([]),
                waits("never_begun", stage, None),
                format!("waits     greeting  never_begun: {retry} {clone}\n"),
            ),
            (
                json!([]),
                waits("stopped", stage, None),
                format!("waits     greeting  stopped: {retry} {clone}\n"),
            ),
        ];
        for (holds, waits, line) in cases {
            let mut looks = Looks::new(&[], true);
            looks.sees(0, code("begun", 1, "base"));
            let mut place = code("stopped", 1, "base");
            place["holds"] = holds;
            place["waiting_on"] = waits;
            assert_eq!(looks.sees(4, place), line);
        }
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
            "propose   greeting  wrote: docs: propose\n\
             propose   greeting  done, 1 commit in 10 s\n\
             apply     greeting  a Claude writes\n\
             apply     greeting  wrote: feat: say hello\n"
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
                    "code      tidy  a Claude writes, with your words\n",
                    "landed    tidy  on main, aaaaaaa\n",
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
                let counts = [0, 1].map(|time| format!("1 at work for {time}s | {STOPS}"));
                let counts = [&*counts[0], &*counts[1]];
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

    /// Each record in both looks. The plain one begins with
    /// its word, which a search finds, and the unit's title; the one in color
    /// stands under the title, with a mark of its state and no stage.
    #[test]
    fn a_record_keeps_its_first_word() {
        let of = |change: What| Change {
            stage: Some("code".into()),
            agent: Some("claude".into()),
            branch: Some("main".into()),
            commit: Some(A.into()),
            ..Change::of("example/bakery", "rye", change).titled("Bake the rye")
        };
        let shows = |change: What, shown: Shown| Change {
            shown: Shown {
                title: "Bake the rye".into(),
                ..shown
            },
            ..of(change)
        };
        let answered = |change: Change| Change {
            command: Some("flume retry rye".into()),
            ..change.with_words("Which tin?")
        };
        let asks = |asks: Option<Asks>| {
            answered(shows(
                What::Waits,
                Shown {
                    asks,
                    ..Shown::default()
                },
            ))
        };
        let hold = Hold {
            by: Some("example/planner".into()),
            until: "it is started".into(),
            before: Some("Which tin?".into()),
            ..Hold::default()
        };
        let check = |check: &str, why: Option<&str>| FailedCheck {
            check: check.into(),
            why: why.map(str::to_owned),
        };
        let failed = |checks: Vec<FailedCheck>| {
            let failed = Some(FailedChecks {
                submission: "7".into(),
                checks,
            });
            let shown = Shown {
                failed,
                ..Shown::default()
            };
            shows(What::SentBack, shown).with_words("#7 failed on main.")
        };
        let took = |seconds: i64| moment(support_now() + time::Duration::seconds(seconds));
        for (change, plain, color) in [
            (of(What::Started), "started   Bake the rye  from main", ""),
            (
                of(What::Stage),
                "code      Bake the rye  a Claude writes",
                "  <cyan>▶</> a Claude writes",
            ),
            (
                Change {
                    subject: Some("fix: the crust".into()),
                    ..of(What::Wrote)
                },
                "code      Bake the rye  wrote: fix: the crust",
                "    wrote: fix: the crust",
            ),
            (
                Change {
                    tasks: Some(Tally { done: 3, total: 9 }),
                    ..of(What::Tasks)
                },
                "code      Bake the rye  3 of 9 tasks done",
                "    3 of 9 tasks done",
            ),
            (
                Change {
                    commits: Some(1),
                    started_at: Some(took(0)),
                    finished_at: Some(took(220)),
                    ..of(What::Done)
                },
                "code      Bake the rye  done, 1 commit in 3 min 40 s",
                "  <green>✓</> done, 1 commit in 3 min 40 s",
            ),
            (
                of(What::GoesOn).with_words("the computer was restarted while its agent worked"),
                "goes on   Bake the rye  the computer was restarted while its agent worked",
                "  <cyan>▶</> goes on: the computer was restarted while its agent worked",
            ),
            (
                of(What::GoesOn).with_words("you signed out while its agent worked"),
                "goes on   Bake the rye  you signed out while its agent worked",
                "  <cyan>▶</> goes on: you signed out while its agent worked",
            ),
            (
                of(What::MergeRequested),
                "merging   Bake the rye  Sluice is asked to merge it",
                "  <cyan>▶</> Sluice is asked to merge it",
            ),
            (
                of(What::MergeCanceled),
                "taken back Bake the rye  a new unit joined it, so it is not merged yet",
                "  <dim>·</> a new unit joined it, so it is not merged yet",
            ),
            (
                of(What::UnderTest),
                "checks    Bake the rye  Sluice tests it",
                "  <cyan>▶</> Sluice tests it",
            ),
            (
                failed(Vec::new()),
                "sent back Bake the rye  #7 failed on main.",
                "  <red>✗</> sent back: #7 failed on main.",
            ),
            (
                failed(vec![
                    check("lint", None),
                    check("specs", Some("could not run, no host took it")),
                ]),
                "sent back Bake the rye  lint failed; specs failed: could not run, no host took it; why: sluice wait 7",
                "  <red>✗</> lint failed\n         <dim>why: </><cyan>sluice wait 7</>\n       <red>✗</> specs failed: could not run, no host took it",
            ),
            (
                of(What::Landed),
                "landed    Bake the rye  on main, aaaaaaa",
                "  <green>✓</> landed on main, aaaaaaa",
            ),
            (
                Change {
                    branch: Some("bolt/bread-by-noon".into()),
                    ..of(What::Landed)
                },
                "landed    Bake the rye  on the bolt, aaaaaaa",
                "  <green>✓</> landed on the bolt, aaaaaaa",
            ),
            (
                of(What::Dropped),
                "dropped   Bake the rye",
                "  <red>✗</> dropped",
            ),
            (
                asks(Some(Asks::You)),
                "waits     Bake the rye  asks you: \"Which tin?\": flume retry rye",
                "  <yellow>?</> <bold>asks you: \"Which tin?\"</>\n         <dim>answer: </><cyan>flume retry rye</>",
            ),
            (
                asks(Some(Asks::Role("design".into()))),
                "waits     Bake the rye  asks design: \"Which tin?\"",
                "  <dim>·</> asks design: \"Which tin?\"",
            ),
            (
                asks(None),
                "waits     Bake the rye  Which tin?: flume retry rye",
                "  <yellow>?</> <bold>waits for you: Which tin?</>\n         <dim>run: </><cyan>flume retry rye</>",
            ),
            (
                Change {
                    hold: Some(hold),
                    ..of(What::Held).with_words("Not yet.\nThe oven is cold.")
                },
                "held      Bake the rye  by example/planner, until it is started: Not yet. The oven is cold. before the hold: Which tin?",
                "  <dim>·</> held, by example/planner, until it is started\n         Not yet.\n         The oven is cold.\n         before the hold: Which tin?",
            ),
            (
                of(What::NotStarted).with_words("no clone"),
                "not started Bake the rye  no clone",
                "  <red>✗</> not started: no clone",
            ),
            (
                of(What::NotRecorded).with_words("no store"),
                "not recorded Bake the rye  no store",
                "  <red>✗</> not recorded: no store",
            ),
            (
                of(What::NotRead).with_words("no store"),
                "not read  Bake the rye  no store",
                "  <red>✗</> not read: no store",
            ),
            (
                of(What::NotEnded).with_words("no store"),
                "not ended Bake the rye  no store",
                "  <red>✗</> not ended: no store",
            ),
            (
                of(What::NotGiven).with_words("no store"),
                "not given Bake the rye  no store",
                "  <red>✗</> not given: no store",
            ),
        ] {
            assert_eq!(record(&change.answer()), format!("{plain}\n"));
            let mut page = Page::new();
            change.lines(&mut page, "3:52");
            let shown = match color {
                "" => String::new(),
                color => format!(" <dim>3:52</>{color}\n"),
            };
            assert_eq!(tagged(&[page], 80), shown, "{plain}");
        }
        // It is of no unit, and has no time.
        let slow = Change::of("", "flume", What::Slow).with_words(SLOW_WORK);
        assert_eq!(record(&slow.answer()), format!("{SLOW_WORK}\n"));
        let page = Scroll::at(None).page(&slow);
        assert_eq!(tagged(&[page], 80), format!(" {SLOW_WORK}\n"));
    }

    /// The records of two units in turn: the title stands above them where the
    /// unit changes, and the time where it is another than the last.
    #[test]
    fn two_units_in_turn() {
        let wrote = |title: &str, at: &str, subject: &str| {
            let mut wrote = Change {
                subject: Some(subject.into()),
                ..Change::of("example/bakery", title, What::Wrote).titled(title)
            };
            wrote.shown.at = Some(format!("2026-12-11T{at}Z"));
            wrote
        };
        let mut scroll = Scroll::at(None);
        let pages = [
            wrote("Bake the rye", "09:05:01", "feat: the dough"),
            wrote("Bake the rolls", "09:05:40", "feat: the rolls"),
            wrote("Bake the rye", "21:06:00", "feat: the crust"),
            wrote("Bake the rye", "21:06:59", "fix: the crust"),
            wrote("Bake the rye", "21:07:00", "docs: the crust"),
        ]
        .map(|change| scroll.page(&change));
        assert_eq!(
            tagged(&pages, 80),
            "\n <dim>9:05</>  <bold>Bake the rye</>\n         wrote: feat: the dough\n\
             \n <dim>9:05</>  <bold>Bake the rolls</>\n         wrote: feat: the rolls\n\
             \n <dim>9:06</>  <bold>Bake the rye</>\n         wrote: feat: the crust\n         \
             wrote: fix: the crust\n <dim>9:07</>    wrote: docs: the crust\n"
        );
    }

    /// An agent that starts once the merge queue failed its unit mends it, at
    /// the try that flume's number of submissions gives, or at none. The
    /// checks that failed come before it, in both of the looks' values.
    #[test]
    fn the_try_that_mends() {
        for (submits, says) in [
            (Some(1), "a Claude mends it, second try"),
            (Some(2), "a Claude mends it, third try"),
            (None, "a Claude mends it"),
        ] {
            for is_one_look in [false, true] {
                let mut looks = Looks::new(&[FRIENDLY], true);
                looks.sees(0, code("begun", 1, "base"));
                let submission = json!({
                    "read": {"found": {"submission": {
                        "id": "7", "state": {"failed": {"words": "#7 failed."}},
                    }}},
                    "submits": submits,
                });
                if !is_one_look {
                    let mut failed = code("delivered", 1, "base");
                    failed["submission"] = submission.clone();
                    let said = looks.sees(60, failed);
                    assert!(said.ends_with("sent back greeting  #7 failed.\n"), "{said}");
                }
                let mut works = code("begun", 2, "base");
                works["submission"] = submission;
                let said = looks.sees(90, works);
                let starts = format!("code      greeting  {says}\n");
                assert!(said.ends_with(&starts), "{is_one_look}: {said}");
                assert_eq!(said.contains("sent back"), is_one_look, "{said}");
            }
        }
    }

    /// The place `chore--<name>` waits at `code` for the answer to `words`,
    /// which its agent asks `role`, or nobody.
    fn asking(words: &str, role: Option<&str>) -> Step {
        Step::Is(json!({
            "current": "code",
            "stages": [{
                "name": "code", "state": "stopped", "starts": 1, "end": {"addressee": role},
            }],
            "waiting_on": {"act": "retry", "stage": "code", "why": "answer", "words": words},
        }))
    }

    /// Follows the units `first` and `second` in a terminal, whose places
    /// stand so for some looks and then land. Gives the records as JSON, and
    /// what the terminal gave.
    async fn two_that_wait(kit: &Kit, first: Step, second: Step) -> (Vec<Value>, Vec<String>) {
        let (mut host, world) = host(kit);
        ticks(&mut host);
        let units = [no_bolt(&id(0xc1), "first"), no_bolt(&id(0xc2), "second")];
        approved(&host, id(0xa1), &[], &units).await;
        for (place, waits) in [("chore--first", first), ("chore--second", second)] {
            world.goes(
                place,
                &[waits.clone(), waits.clone(), waits, Step::Lands(A)],
            );
        }
        let (mut screen, shown) = terminal(pending());
        done(follow(&mut host, None, &mut screen).await);
        drop(screen);
        let records = lines(&host, |line| matches!(line, Line::Record(..)));
        let records = records.into_iter().map(|line| match line {
            Line::Record(change, _) => change.answer().json,
            _ => unreachable!(),
        });
        let waits = records.filter(|value| value["change"] == "waits" || value["change"] == "held");
        let waits = waits.collect();
        let shown = shown.lock().unwrap().iter().flatten().cloned().collect();
        (waits, shown)
    }

    /// A unit that a role holds back beside one whose agent asks the person:
    /// the hold is said once, with its reason and no command.
    #[test]
    fn a_hold_beside_a_question_in_a_run() {
        kit::run(Setup::default(), |kit| async move {
            let held = Step::Is(json!({
                "current": "code",
                "stages": [{"name": "code", "state": "waiting", "starts": 0}],
                "holds": [{
                    "on": "stage", "stage": "code", "by": "example/planner",
                    "words": "Not before Monday.",
                }],
                "waiting_on": {"act": "retry", "stage": "code", "why": "on_hold", "words": "on hold"},
            }));
            let (waits, shown) = two_that_wait(&kit, held, asking("Which color?", None)).await;
            let said: Vec<&String> = shown
                .iter()
                .filter(|each| each.starts_with("waits") || each.starts_with("held"))
                .collect();
            assert_eq!(
                said,
                [
                    "held      first  by example/planner, until it is started: Not before Monday.\n",
                    "waits     second  asks you: \"Which color?\": flume retry chore--second --stage code \
                     --words \"<your answer>\" --repository /clones/rollway\n",
                ]
            );
            assert_eq!(waits.len(), 2, "{waits:?}");
            assert_eq!(waits[0]["command"], Value::Null);
            assert_eq!(waits[0]["words"], "Not before Monday.");
            assert_eq!(waits[0]["hold"]["by"], "example/planner");
            assert!(waits[0].get("shown").is_none(), "{}", waits[0]);
            let live = format!("nothing at work for 0s, 1 asks you, 1 held | {STOPS}");
            assert!(shown.contains(&live), "{shown:?}");
        });
    }

    /// An agent that asks a role beside one that names nobody: one waits for
    /// the person, and the JSON of both is that of a question.
    #[test]
    fn a_question_to_a_role_beside_one_to_nobody() {
        kit::run(Setup::default(), |kit| async move {
            let role = asking("Which font?", Some("example/design"));
            let (waits, shown) = two_that_wait(&kit, role, asking("Which color?", None)).await;
            let said: Vec<&String> = shown
                .iter()
                .filter(|each| each.starts_with("waits"))
                .collect();
            assert_eq!(said[0], "waits     first  asks design: \"Which font?\"\n");
            assert!(
                said[1].starts_with("waits     second  asks you: \"Which color?\": flume retry")
            );
            assert_eq!(said.len(), 2, "{said:?}");
            for (value, words) in waits.iter().zip(["Which font?", "Which color?"]) {
                assert_eq!(value["words"], words);
                let command = value["command"].as_str().unwrap();
                assert!(command.starts_with("flume retry chore--"), "{command}");
            }
            let live = format!("nothing at work for 0s, 1 asks you, 1 asks an agent | {STOPS}");
            assert!(shown.contains(&live), "{shown:?}");
        });
    }

    /// The checks that sluice says failed a submission are asked for once, and
    /// each is said with the reason that it gives.
    #[test]
    fn a_unit_sent_back_with_its_checks() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            world.0.lock().unwrap().failed = json!([
                {"task": "check-static"},
                {"task": "check-openspec", "not_run": "no host took it"},
            ]);
            let failed = queued("7", json!({"failed": {"words": "#7 failed on main."}}));
            let steps = [
                works(1),
                failed.clone(),
                failed.clone(),
                failed,
                Step::Lands(A),
            ];
            world.goes("chore--tidy", &steps);
            let (said, outcome) = followed(&mut host).await;
            done(outcome);
            let line =
                "sent back tidy  check-static failed; check-openspec failed: could not run, \
                        no host took it; why: sluice wait 7\n";
            assert_eq!(said.matches(line).count(), 1, "{said}");
            assert_eq!(world.calls("failed").len(), 1);
        });
    }

    /// The first line of a run in a terminal with color: how many units it
    /// works on, of a plan that has some left.
    #[test]
    fn the_heading_of_a_run() {
        for (at_work, to_come, expected) in [
            (
                3,
                3,
                Some(("Rollway works on 6 units", "3 at work, 3 to come")),
            ),
            (0, 1, Some(("Rollway works on 1 unit", "1 to come"))),
            (2, 0, Some(("Rollway works on 2 units", "2 at work"))),
            (0, 0, None),
        ] {
            let page = Works { at_work, to_come }.page();
            let shown = page.map(|page| tagged(&[page], 80));
            let expected = expected.map(|(title, note)| {
                let between = " ".repeat(78 - title.len() - note.len());
                format!(" <bold>{title}</>{between}<dim>{note}</>\n")
            });
            assert_eq!(shown, expected);
        }
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            two_units(&host).await;
            world.goes("change--first", &[works(1), Step::Lands(A)]);
            world.goes("change--second", &[works(1), Step::Lands(B)]);
            world.goes("bolt--the-bolt", &[Step::Lands(C)]);
            let heads: std::rc::Rc<std::cell::RefCell<Vec<String>>> = std::rc::Rc::default();
            let kept = std::rc::Rc::clone(&heads);
            let (mut screen, _) = screen(pending());
            screen.head = Some(Box::new(move |page| {
                let page = support::plain(std::slice::from_ref(page));
                kept.borrow_mut().push(flat(&page));
            }));
            done(follow(&mut host, None, &mut screen).await);
            let expected = "Rollway works on 2 units 1 at work, 1 to come";
            assert_eq!(*heads.borrow(), [expected]);
            let opens = lines(&host, |line| matches!(line, Line::Opens(_)));
            let works = Works {
                at_work: 1,
                to_come: 1,
            };
            assert_eq!(opens, [Line::Opens(works)]);
        });
    }

    /// The made-up run, in color and plain, in a narrow terminal and in one
    /// wider than a page grows. That in color names no stage but in a command.
    /// Each record of the plain one begins with its word, and wraps at the
    /// width.
    #[test]
    fn the_run_at_a_glance() {
        let records = made_up::run();
        let mut scroll = Scroll::at(None);
        let mut color = vec![made_up::WORKS.page().unwrap()];
        color.extend(records.iter().map(|change| scroll.page(change)));
        let plain: Vec<Page> = records.iter().map(Change::plain).collect();
        let look = |width: usize| -> String {
            let look = weir_terminal::Look::plain(width);
            plain.iter().map(|page| page.render(&look)).collect()
        };
        for width in [80, 120] {
            let run = tagged(&color, width);
            let told = run.lines().filter(|line| !line.contains("--"));
            let told: Vec<&str> = told.collect();
            for stage in ["code", "propose", "apply"] {
                assert!(!told.join("\n").contains(stage), "{stage}: {run}");
            }
            insta::assert_snapshot!(format!("the-run-at-a-glance-in-color-at-{width}"), run);
            let run = look(width);
            insta::assert_snapshot!(format!("the-run-at-a-glance-plain-at-{width}"), run);
        }
        let words = [
            "started",
            "code",
            "started",
            "propose",
            "code",
            "code",
            "checks",
            "sent back",
            "code",
            "landed",
            "apply",
            "waits",
            "started",
            "held",
        ];
        for (page, word) in plain.iter().zip(words) {
            for (width, most) in [(80, 80), (120, 96)] {
                let record = page.render(&weir_terminal::Look::plain(width));
                assert!(record.starts_with(&format!(" {word:<9} ")), "{record}");
                let is_within = record.lines().all(|line| line.chars().count() <= most);
                assert!(is_within, "{record}");
            }
        }
        assert_eq!(plain.len(), words.len());
    }

    /// The live line of an agent at work, with and without a known start,
    /// and of one that waits for what it started last. Where no start is
    /// known it says how long the command has watched.
    #[test]
    fn the_live_line_of_an_agent() {
        let mut looks = Looks::new(&[], true);
        looks.sees(0, code("begun", 1, "base"));
        let line = |looks: &Looks| looks.line(130).unwrap();
        assert_eq!(line(&looks), "1 at work for 130s");
        let mut late = Looks::new(&[], false);
        late.sees(0, code("begun", 1, "base"));
        assert_eq!(line(&late), "1 at work, watched for 9s");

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
            let expected = format!("1 waits for what it started{waits}");
            assert_eq!(line(&looks), expected);
        }
    }

    /// How many agents work and for how long the longest, then what asks and
    /// what is on hold; and since when nothing works.
    #[test]
    fn the_last_line_of_several_agents() {
        let at = |seconds: i64| support_now() + time::Duration::seconds(seconds);
        let doing = |unit: &str, began: Option<i64>| Doing {
            unit: unit.into(),
            stage: "code".into(),
            began: began.map(at),
            waits: None,
        };
        let all = vec![
            doing("late", Some(30)),
            doing("unknown", None),
            doing("first", Some(10)),
        ];
        let one = Now {
            doing: all.clone(),
            asks_you: 1,
            on_hold: 1,
            ..Now::default()
        };
        let both = Now {
            doing: all[..2].to_vec(),
            asks_you: 2,
            asks_an_agent: 1,
            ..Now::default()
        };
        let idle = Now {
            asks_you: 1,
            asks_an_agent: 2,
            idle_since: Some(at(20)),
            ..Now::default()
        };
        let unknown = Now {
            doing: vec![doing("unknown", None), doing("another", None)],
            ..Now::default()
        };
        for (now, expected) in [
            (one, Some("3 at work for 50s, 1 asks you, 1 held")),
            (both, Some("2 at work for 30s, 2 ask you, 1 asks an agent")),
            (
                idle,
                Some("nothing at work for 40s, 1 asks you, 2 ask an agent"),
            ),
            (unknown, Some("2 at work, watched for 9s")),
            (Now::default(), None),
        ] {
            let line = now.line(at(60), Duration::from_secs(9));
            assert_eq!(line.as_ref().map(words_of).as_deref(), expected);
        }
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
                     code      tidy  a Claude writes, with your words\n\
                     {GOES_ON}landed    tidy  on main, aaaaaaa\n"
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
                "code      tidy  a Claude writes, with your words\n",
                "landed    tidy  on main, aaaaaaa\n",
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
                    format!("landed    {name}  on main, {commit}\n"),
                ] {
                    assert_eq!(said.matches(&line).count(), 1, "{line}: {said}");
                }
            }
            assert!(
                said.contains("asks you: \"Which color?\": flume retry"),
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

    /// A start whose launch flume took and Rollway did not read, as it was
    /// stopped in between: nothing of it reads as not recorded, and the next
    /// pass launches it no second time.
    #[test]
    fn a_start_that_no_pass_read() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            world.0.lock().unwrap().stops = vec![("launches", 2..3)];
            let first = run::run(&mut host, None).await.unwrap();
            assert_eq!(first.json["started"][0]["name"], "tidy");
            assert_eq!(first.json["started"][0]["number"], Value::Null);
            assert_eq!(first.json["unrecorded"], json!([]));
            assert!(first.text().contains(SLOW_WORK), "{}", first.text());
            let second = run::run(&mut host, None).await.unwrap();
            assert_eq!(second.json["not_started"], json!([]));
            assert_eq!(second.json["unrecorded"], json!([]));
            assert_eq!(world.launched(), ["chore--tidy"]);
        });
    }

    /// A unit whose launch flume does not take has no place to look at, and
    /// the follow ends and names it with why. Where flume did not answer, the
    /// unit stays started, and the next follow launches it. Where no lock
    /// records the kind, the unit came back, with the command that locks the
    /// kind, and a follow launches it only after a retry. Its start is said
    /// once.
    #[test]
    fn a_follow_names_a_start_that_flume_does_not_take() {
        for lock in [None, Some("flume kinds lock --host chore@1")] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, world) = host(&kit);
                approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                match lock {
                    None => world.0.lock().unwrap().stops = vec![("launch", 1..2)],
                    Some(_) => world.0.lock().unwrap().unlocked_kind = Some("chore"),
                }
                let (said, outcome) = followed(&mut host).await;
                assert!(!said.contains("started   tidy"), "{said}");
                assert_eq!(said.contains("came back"), lock.is_some(), "{said}");
                let words = left(outcome);
                assert!(words.contains("tidy: "), "{words}");
                let why = lock.unwrap_or("flume launch");
                assert!(words.contains(why), "{words}");
                assert_eq!(world.calls("status").len(), 0);

                world.0.lock().unwrap().unlocked_kind = None;
                world.goes("chore--tidy", &[works(1), Step::Lands(A)]);
                if let Some(lock) = lock {
                    assert!(flat(&said).contains(lock), "{said}");
                    let (_, outcome) = followed(&mut host).await;
                    assert!(left(outcome).contains("rollway retry tidy"));
                    assert_eq!(world.launched(), Vec::<String>::new());
                    let agent = Session::Place(Some(support::PLACE.to_owned()));
                    let tidy = back::Named::Unit("tidy");
                    let retried = back::retry(&mut host, &agent, tidy, None, None).await;
                    retried.unwrap();
                }
                let (said, outcome) = followed(&mut host).await;
                assert_eq!(said.matches("started   tidy").count(), 1, "{said}");
                done(outcome);
                assert_eq!(world.launched(), ["chore--tidy"]);
            });
        }
    }

    /// While another unit's agent works on, a follow starts a unit that waits for
    /// Boom within two minutes of its first pass, once Boom answers, though nothing
    /// else changes. Where nothing else runs it ends, and names the unit with why.
    #[test]
    fn a_follow_while_a_unit_waits_for_boom() {
        let with_a_rule = || {
            let mut unit = no_bolt(&id(0xc2), "ruled");
            unit["claims"] = json!([support::CLAIM]);
            unit
        };
        kit::run(Setup::default(), move |kit| async move {
            let (mut host, world) = host(&kit);
            let units = [no_bolt(&id(0xc1), "tidy"), with_a_rule()];
            approved(&host, id(0xa1), &[], &units).await;
            world.goes("chore--tidy", &[works(1)]);
            world.goes("chore--ruled", &[works(1)]);
            world.0.lock().unwrap().is_boom_away = true;
            let stand_in = world.clone();
            let (mut screen, told) = screen(async move {
                tokio::time::sleep(Duration::from_secs(20)).await;
                assert_eq!(stand_in.launched(), ["chore--tidy"]);
                stand_in.0.lock().unwrap().is_boom_away = false;
                tokio::time::sleep(Duration::from_secs(100)).await;
            });
            follow(&mut host, None, &mut screen).await.unwrap();
            assert_eq!(world.launched(), ["chore--tidy", "chore--ruled"]);
            let said = records(&told.lock().unwrap());
            assert_eq!(
                said.matches(amendments::WAITS_FOR_BOOM).count(),
                1,
                "{said}"
            );
            assert_eq!(said.matches("started   ruled").count(), 1, "{said}");
        });
        kit::run(Setup::default(), move |kit| async move {
            let (mut host, world) = host(&kit);
            approved(&host, id(0xa1), &[], &[with_a_rule()]).await;
            world.0.lock().unwrap().is_boom_away = true;
            let (_, outcome) = followed(&mut host).await;
            let words = format!("ruled: {}; ", amendments::WAITS_FOR_BOOM);
            let Err(refused) = outcome else {
                panic!("the unit is left");
            };
            let printed = crate::commands::printed(&Err(refused), false);
            assert_eq!(printed.exit, 1);
            assert!(printed.stderr.contains(&words), "{}", printed.stderr);
            assert_eq!(world.launched(), Vec::<String>::new());
        });
    }

    /// A read after a launch, a clone and a first read that get no answer
    /// in time: each is said once, and so is the unit's start, which comes
    /// first where flume took the launch, by one launch in the end.
    #[test]
    fn a_slow_flume_at_a_pass() {
        for stops in [("launches", 2..3), ("clone", 1..2), ("launches", 1..2)] {
            kit::run(Setup::default(), move |kit| async move {
                let steps = [works(1), Step::Lands(A)];
                let (said, outcome, world) = slowly(&kit, &steps, vec![stops.clone()]).await;
                let started = "started   tidy  from main\n";
                let begins = if stops == ("launches", 2..3) {
                    [started, SLOWLY]
                } else {
                    [SLOWLY, started]
                };
                assert_eq!(
                    said,
                    format!(
                        "{}code      tidy  a Claude writes, with your words\n\
                         landed    tidy  on main, aaaaaaa\n",
                        begins.concat()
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

    /// What flume says while its host is not up.
    const NOT_UP: &str = support::NO_ANSWERS[0];

    /// A follow of the unit `tidy`, whose calls of `act` in `which` flume's host
    /// does not answer, in the words `why`.
    async fn unanswered(
        kit: &Kit,
        (act, which, why): (&'static str, std::ops::Range<usize>, &'static str),
    ) -> (String, Outcome, World) {
        let (mut host, world) = host(kit);
        approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
        world.goes("chore--tidy", &[Step::Lands(A)]);
        world.0.lock().unwrap().unanswered = vec![(act, which, why)];
        let (said, outcome) = followed(&mut host).await;
        (said, outcome, world)
    }

    /// A follow that begins before flume's host is up says so once, asks again
    /// every 30 seconds, and goes on once it is up.
    #[test]
    fn a_flume_that_is_not_up_yet() {
        kit::run(Setup::default(), |kit| async move {
            let start = Instant::now();
            let (said, outcome, _) = unanswered(&kit, ("launches", 1..4, NOT_UP)).await;
            assert_eq!(
                said,
                format!(
                    "not read  flume's store  {NOT_UP}\n\
                     started   tidy  from main\n\
                     landed    tidy  on main, aaaaaaa\n"
                )
            );
            done(outcome);
            assert!(start.elapsed() >= SLOW * 3, "{:?}", start.elapsed());
        });
    }

    /// Where flume's host does not come up for 30 minutes the follow ends, as it
    /// does where flume falls silent.
    #[test]
    fn a_flume_that_never_comes_up() {
        kit::run(Setup::default(), |kit| async move {
            let start = Instant::now();
            let never = ("launches", 1..usize::MAX, NOT_UP);
            let (said, outcome, _) = unanswered(&kit, never).await;
            assert_eq!(said, format!("not read  flume's store  {NOT_UP}\n"));
            let words = left(outcome);
            assert!(words.contains("rollway run --follow"), "{words}");
            let took = start.elapsed();
            assert!(took >= SILENT && took < SILENT + SLOW * 2, "{took:?}");
        });
    }

    /// A launch that flume's host did not answer leaves the unit started, and the
    /// follow asks for it again by the same id, with nothing else at work.
    #[test]
    fn a_launch_that_flume_does_not_answer_a_follow() {
        for why in support::NO_ANSWERS {
            kit::run(Setup::default(), move |kit| async move {
                let (said, outcome, world) = unanswered(&kit, ("launch", 1..3, why)).await;
                assert_eq!(
                    said,
                    format!(
                        "not started tidy  {why}\n\
                         started   tidy  from main\n\
                         landed    tidy  on main, aaaaaaa\n"
                    )
                );
                done(outcome);
                let launches = world.calls("launch");
                assert_eq!(launches.len(), 3);
                assert!(launches.iter().all(|call| *call == launches[0]));
            });
        }
    }

    /// The same of a bolt's launch, whose units wait for its branch.
    #[test]
    fn a_bolts_launch_that_flume_does_not_answer_a_follow() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            one_unit(&host).await;
            world.goes("change--first", &[Step::Lands(A)]);
            world.goes("bolt--the-bolt", &[Step::Lands(C)]);
            world.0.lock().unwrap().unanswered = vec![("launch", 1..2, NOT_UP)];
            let (said, outcome) = followed(&mut host).await;
            assert_eq!(said.matches(NOT_UP).count(), 1, "{said}");
            assert!(
                said.ends_with("landed    The goal of the-bolt  on main, ccccccc\n"),
                "{said}"
            );
            done(outcome);
            let launches = world.calls("launch");
            assert_eq!(launches[0], launches[1]);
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
                let kept = records.iter().map(|line| match line {
                    Line::Record(_, value) => {
                        // The file alone gives what its text says besides.
                        let mut value = value.clone();
                        let shown = value.as_object_mut().unwrap().remove("shown");
                        assert!(shown.is_some() || value["change"] == "slow", "{value}");
                        value
                    }
                    _ => unreachable!(),
                });
                let kept: Vec<Value> = kept.collect();
                assert_eq!(kept.iter().filter(is_slow).count(), 1);
                let rest = |of: &[Value]| -> Vec<Value> {
                    of.iter().filter(|each| !is_slow(each)).cloned().collect()
                };
                assert_eq!(rest(&kept), rest(&printed));
                let file = lines(&host, |_| true);
                assert!(matches!(&file[0], Line::Read(read) if read.yes == 2));
                let Some(Line::Last(mut last)) = file.last().cloned() else {
                    panic!("{file:?}");
                };
                last.as_object_mut().unwrap().remove("shown");
                assert_eq!(last, answer.json);
                let does = |line: &Line| matches!(line, Line::Now(now) if !now.doing.is_empty());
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
                said.ends_with("landed    tidy  on main, aaaaaaa\n"),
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

    /// A follow with nothing left to run, which waits for the end of a
    /// planning run's place: a yes that comes meanwhile is found within
    /// seconds, one that came just before the end too, and with none it ends.
    #[test]
    fn a_yes_while_a_follow_ends() {
        kit::run(Setup::default(), |kit| async move {
            let (follows, _) = host(&kit);
            let (gives, _) = host(&kit);
            approved(&follows, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let (mut screen, _) = screen(pending());
            let mut told = BTreeMap::new();
            let mut store = StoreRead::of(&follows, &mut screen).await.unwrap();
            let start = Instant::now();
            let ends = Duration::from_secs(300);
            let is_ending = || start.elapsed() < ends;
            let yes = async {
                tokio::time::sleep(Duration::from_secs(5)).await;
                later(&gives).await;
            };
            let rests = store.rests(&follows, &mut screen, &mut told, &is_ending);
            let (rest, ()) = tokio::join!(rests, yes);
            assert_eq!(rest, Rest::Moved);
            assert!(start.elapsed() <= Duration::from_secs(10));

            let rest = store.rests(&follows, &mut screen, &mut told, &is_ending);
            assert_eq!(rest.await, Rest::Over);
            assert!(start.elapsed() >= ends);

            let units = [no_bolt(&id(0xc3), "last")];
            approved(&gives, id(0xa3), &[], &units).await;
            let rest = store.rests(&follows, &mut screen, &mut told, &|| false);
            assert_eq!(rest.await, Rest::Moved);
        });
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
                    std::sync::Arc::new(crate::ledger::given::Given::members()),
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
                     code      tidy  a Claude writes, with your words\n\
                     {GOES_ON}landed    tidy  on main, aaaaaaa\n"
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
            "words": null, "branch": null, "commit": null, "command": null, "drop_command": null,
            "hold": null, "agent": null,
            "given": null, "subject": null, "tasks": null, "commits": null,
            "started_at": null, "finished_at": null, "asks_again_at": null,
        });
        for (field, value) in fields.as_object().unwrap() {
            whole[field.as_str()] = value.clone();
        }
        whole
    }

    /// A change as `--json` gives it: one object, with each of its members.
    /// A window reads the records of a run of another build, so one that
    /// lacks a member, or has one that the window does not know, reads too.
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
        let mut other = change.answer().json;
        other.as_object_mut().unwrap().remove("hold");
        other["of_a_later_build"] = json!({"a": 1});
        assert_eq!(Change::deserialize(&other).unwrap(), change);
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

    /// The three ends of a follow that leave work say who goes on with it: the
    /// person's next follow, or the resident.
    #[test]
    fn the_ends_of_a_follow_while_the_resident_runs() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, world) = host(&kit);
            one_unit(&host).await;
            world.goes("change--first", &[works(1), Step::Drops]);
            let itself = "Rollway goes on with it by itself. See it: rollway run --follow";
            let words = |refused: Refused| match refused {
                Refused::Words(words) => words,
                refused => panic!("{refused:?}"),
            };
            let waits = Change::of(&id(0xb1), "the-bolt", What::Waits);
            for is_kept in [false, true] {
                let _resident = match is_kept {
                    true => Some(support::resident(&host).await),
                    false => None,
                };
                let ends = |person: &str, resident: &str| {
                    if is_kept {
                        format!("{resident}{itself}")
                    } else {
                        format!("{person}rollway run --follow")
                    }
                };
                let said = words(silent(&host, &BTreeMap::new()));
                let end = ends(
                    "is not recorded, and nothing more of the plan starts. What runs goes on. Follow it again: ",
                    "is not recorded. What runs goes on. ",
                );
                assert!(said.ends_with(&end), "{said}");

                let said = words(headless(&host, &[&waits]));
                let middle = if is_kept {
                    "ask for this merge:\n  "
                } else {
                    "ask for this merge, so nothing asks for it until the next follow:\n  "
                };
                assert!(said.contains(middle), "{said}");
                assert!(said.ends_with(&ends("\nFollow it again: ", "\n")), "{said}");

                let (_, outcome) = followed(&mut host).await;
                let said = words(outcome.unwrap_err());
                let end = ends(
                    "once that is answered, go on with: ",
                    "once that is answered, ",
                );
                assert!(
                    said.starts_with("only a person can take the plan further"),
                    "{said}"
                );
                assert!(said.ends_with(&end), "{said}");
            }
        });
    }
}

/// A run beside a resident that holds the drive's store, and hears of news there.
#[cfg(test)]
mod hears_news {
    use std::sync::Arc;

    use weir_resident::kit::{self, Kit, Setup};

    use super::world::{screen, works, Step, World};
    use super::*;
    use crate::commands::support::{self, approved, id, no_bolt};
    use crate::drive::local;
    use crate::resident::asks::tests::{stores, Served};
    use crate::resident::lead::Lead;
    use crate::store::through::clock;

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    /// A plan of the unit `tidy`, whose place works until a test ends it, and the
    /// resident that holds its store.
    struct Beside {
        host: Host,
        world: World,
        lead: Arc<Lead>,
        served: Served,
    }

    impl Beside {
        async fn of(kit: &Kit) -> Beside {
            clock::stands_while_connected(true);
            let world = World::default();
            let mut host = support::host(kit, "");
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            world.goes("chore--tidy", &[works(1)]);
            let served = Served::of(kit).await;
            // Each end is on this runtime, so the clock can stand while they meet.
            tokio::time::pause();
            let lead = served.leads(kit, &local(), stores(kit)).await;
            assert!(lead.store().await.is_some());
            host.store = stores(kit)(&local(), &Default::default()).through(&served.socket);
            host.run = Box::new(world.clone());
            Beside {
                host,
                world,
                lead,
                served,
            }
        }

        /// Follows the plan to its end beside `test`, which is given how many looks at
        /// the place of `tidy` were made.
        async fn follows(self, test: impl AsyncFnOnce(&dyn Fn() -> usize, &Lead)) {
            let Beside {
                mut host,
                world,
                lead,
                served,
            } = self;
            let (mut quiet, _) = screen(std::future::pending());
            let looks = || world.calls("status").len();
            let follows = follow(&mut host, None, &mut quiet);
            let (outcome, ()) = tokio::join!(follows, test(&looks, &lead));
            outcome.unwrap();
            lead.ends().await;
            drop(served);
        }
    }

    /// Returns right after the next look, which `looks` counts.
    async fn next_of(looks: &dyn Fn() -> usize) {
        let before = looks();
        while looks() == before {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        // One look can ask twice.
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    /// Returns right after a look once the looks come each ten seconds.
    async fn is_late(looks: &dyn Fn() -> usize) {
        tokio::time::sleep(Duration::from_secs(60)).await;
        next_of(looks).await;
    }

    async fn seconds(seconds: u64) {
        tokio::time::sleep(Duration::from_secs(seconds)).await;
    }

    /// The unit ends 3 seconds after a look: the look comes with the news of it, and
    /// not 7 seconds later.
    #[test]
    fn an_end_that_a_run_hears_news_of() {
        kit::run(Setup::default(), |kit| async move {
            let beside = Beside::of(&kit).await;
            let world = beside.world.clone();
            beside
                .follows(async |looks, lead| {
                    is_late(looks).await;
                    seconds(3).await;
                    let before = looks();
                    world.goes("chore--tidy", &[Step::Lands(A)]);
                    lead.tells();
                    seconds(1).await;
                    assert!(looks() > before, "a look at once");
                })
                .await;
        });
    }

    /// A yes to another unit 3 seconds after a look. Its proposal is news too and has a
    /// look made, so the launch comes with the next, 2 seconds later, and not after 7.
    #[test]
    fn a_yes_that_a_run_hears_news_of() {
        kit::run(Setup::default(), |kit| async move {
            let beside = Beside::of(&kit).await;
            let world = beside.world.clone();
            let another = beside.host.store.clone();
            world.goes("chore--later", &[Step::Lands(B)]);
            beside
                .follows(async |looks, _| {
                    is_late(looks).await;
                    seconds(3).await;
                    let member = support::host_of(another, "");
                    let later = [no_bolt(&id(0xc2), "later")];
                    approved(&member, id(0xa2), &[], &later).await;
                    seconds(3).await;
                    assert_eq!(world.launched(), ["chore--tidy", "chore--later"]);
                    world.goes("chore--tidy", &[Step::Lands(A)]);
                })
                .await;
        });
    }

    /// News that comes ten times a second brings a look each 2 seconds and no more.
    #[test]
    fn a_run_that_hears_news_all_the_time() {
        kit::run(Setup::default(), |kit| async move {
            let beside = Beside::of(&kit).await;
            let world = beside.world.clone();
            beside
                .follows(async |looks, lead| {
                    is_late(looks).await;
                    let before = looks();
                    next_of(looks).await;
                    let each = looks() - before;
                    let before = looks();
                    for _ in 0..600 {
                        lead.tells();
                        tokio::time::sleep(Duration::from_millis(100)).await;
                    }
                    let made = (looks() - before) / each;
                    assert!((25..=31).contains(&made), "{made} looks in a minute");
                    world.goes("chore--tidy", &[Step::Lands(A)]);
                })
                .await;
        });
    }

    /// The resident goes while the run waits: the run looks each 10 seconds as before,
    /// opens the store by itself, and comes to its end.
    #[test]
    fn a_run_that_hears_news_until_the_resident_goes() {
        kit::run(Setup::default(), |kit| async move {
            let beside = Beside::of(&kit).await;
            let world = beside.world.clone();
            beside
                .follows(async |looks, lead| {
                    is_late(looks).await;
                    seconds(3).await;
                    lead.ends().await;
                    for _ in 0..3 {
                        let waited = Instant::now();
                        next_of(looks).await;
                        assert!(waited.elapsed() <= Duration::from_secs(11));
                    }
                    world.goes("chore--tidy", &[Step::Lands(A)]);
                    assert!(lead.store().await.is_none());
                })
                .await;
        });
    }
}

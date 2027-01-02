//! A window that watches the drive's run, wherever that run was started: it
//! prints what the run writes to the drive's file ([`crate::background`]),
//! as the run itself would, and asks flume nothing. The window opens no store:
//! [`follow`] reads it while no run is at work, and an answer once it is
//! written, each to learn whether a run is to come. The end of a window
//! ends the watching and nothing else. A record's text is drawn from its JSON
//! and from its field `shown`, which no window prints.
//!
//! It is `rollway run --follow` beside a run, and what `rollway approve`
//! goes on with in a terminal, and `rollway start` after its yes. The resident starts
//! that run, by the event of the yes: a command starts none
//! (rollway-has-a-resident-rollway-host).

use std::time::Duration;

use rollway_rules::shows::{self, Facts, Step, BEGINS_WITHIN};
use rollway_rules::{Bolt, NewWork, Unit};
use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use tokio::time::Instant;
use weir_terminal::Page;

use super::follow::{
    done, not_given, outcome_of, say, slow_line, Change, Live, Screen, What, SLOW,
};
use super::idle;
use super::idle::Idle;
use super::record::Now;
use super::run::has_no_cloud;
use super::{
    is_kept, last_value, next_command, Answer, Host, Outcome, Refused, FOLLOW, PLAN, RESIDENT,
    WAITING,
};
use crate::background::{Folder, Line, Reader, Yes};
use crate::new_work;
use crate::pages;
use crate::store::drive_store::{Left, Reading};

/// How often a window reads the file.
const LOOKS_EVERY: Duration = Duration::from_secs(1);

/// How often a command with no window looks whether a run read its yes.
const PROVES_EVERY: Duration = Duration::from_millis(100);

/// What an approval says, in a window too, where no run said in time that it read
/// its yes. A pass that is under way can have read it, and started its work,
/// before the run says so.
pub(super) const UNREAD: &str = "No run has said yet that it read it.";

/// Why nothing starts where no resident answers, which alone starts a run.
const NO_RESIDENT: &str = "no rollway host runs";

/// The note of the last line of a window.
const GOES_ON: &str = "Ctrl-C stops watching, the work goes on";

/// Why a person's follow gives flume no recipient and no priority.
const ONLY_SHOWS: &str =
    "a follow only shows the work, whose places have the drive as their recipient and no priority";

/// Where in the file a window begins.
#[derive(Clone, Debug)]
pub enum Since {
    /// Where a run first read this yes, or a newer one of its store.
    Yes(Yes),
    /// Where a run first read the last yes that the file names.
    LastYes,
}

/// Shows a person the work of the host's drive, as [`shows::next`] decides: the lines of
/// the run at work, or of the one that the resident starts, or why none comes. It makes
/// no pass, starts nothing, asks flume nothing and writes nothing. It opens the store at
/// its start and once each time the lock was in use since, and holds none while it waits
/// (a-rollway-command-opens-its-store-only-to-read-or-write-it).
pub async fn follow(host: &Host, recipient: Option<&str>, screen: &mut Screen) -> Outcome {
    has_no_cloud(host)?;
    let recipient = recipient.map(|recipient| format!("recipient {recipient}"));
    let priority = host.priority.map(|priority| format!("priority {priority}"));
    let given: Vec<String> = recipient.into_iter().chain(priority).collect();
    if !given.is_empty() {
        let change = not_given(&given.join(" and "), ONLY_SHOWS);
        say(screen, &host.clock, &[change]);
    }
    let folder = host.store.run().map_err(Refused::Words)?;
    let opened = Instant::now();
    let mut free_since = opened;
    let mut read: Option<(Option<OffsetDateTime>, Stands)> = None;
    loop {
        // The lock before the file, as in a window.
        let is_held = folder.is_held();
        let mut facts = Facts {
            is_held,
            is_amid_a_run: folder.is_amid_a_run(),
            ..Facts::default()
        };
        let mut stands = None;
        if is_held {
            free_since = Instant::now();
        } else {
            // A run can begin and end between two looks, and its lock says so.
            let last = folder.last_held();
            if read.as_ref().is_none_or(|(held, _)| *held != last) {
                if read.is_some() {
                    free_since = Instant::now();
                }
                read = Some((last, Stands::read(host).await?));
            }
            stands = read.as_ref().map(|(_, stands)| stands);
        }
        if let Some(stands) = stands {
            stands.tells(host, &folder, &mut facts);
            facts.free_for = free_since.elapsed();
        }
        match (shows::next(&facts), stands) {
            (Step::Show, _) => return watch(host, Since::LastYes, screen).await,
            (Step::Wait, _) | (_, None) => {}
            (step, Some(stands)) => return stands.ends(host, &folder, step),
        }
        let line = || Some(waiting(opened.elapsed()));
        if screen.stopped_within(LOOKS_EVERY, &line).await {
            return Ok(stopped(host));
        }
    }
}

/// How the plan stands by the store, as a person's follow last read it.
struct Stands {
    left: Left,
    count: u64,
    store: String,
}

impl Stands {
    async fn read(host: &Host) -> Result<Stands, Refused> {
        let new_work = host.new_work();
        let read = |reading: &Reading<'_>| {
            Ok(Stands {
                left: reading.for_a_run(new_work)?,
                count: reading.count()?,
                store: reading.first()?,
            })
        };
        host.store.reading(read).await.map_err(Refused::Words)
    }

    fn joins(&self) -> bool {
        self.left.standing.new_work != NewWork::Starts
    }

    /// Adds to `facts` what a follow turns on while nothing holds the lock of `folder`.
    fn tells(&self, host: &Host, folder: &Folder, facts: &mut Facts) {
        let plan = &self.left.standing.plan;
        let settled = folder.settled();
        facts.is_settled = settled.is_some_and(|settled| {
            settled.store == self.store
                && settled.count == self.count
                && settled.held == self.joins()
        });
        facts.is_left =
            plan.units.iter().any(Unit::in_work) || plan.bolts.iter().any(Bolt::is_open);
        facts.is_due = self.left.due.is_any();
        facts.joins = self.joins();
        facts.has_resident = is_kept(host);
        facts.is_held_back = idle::held_back(host).is_some();
    }

    /// The last words of a follow that ends with `step`.
    fn ends(&self, host: &Host, folder: &Folder, step: Step) -> Outcome {
        let standing = &self.left.standing;
        let words = match step {
            Step::LastWords => {
                if let Some(Line::Last(value)) = Reader::of(folder).new_lines().pop() {
                    return outcome_of(host, &with_no_shown(&value));
                }
                // Another run has begun since, which the next follow shows.
                format!("a run has just begun. See it: {}", next_command(host, FOLLOW))
            }
            Step::Show | Step::Wait | Step::Done => {
                let waits = standing.proposals.iter().any(|proposal| proposal.waits());
                return Ok(done(waits.then(|| next_command(host, WAITING))));
            }
            Step::Joins => {
                new_work::not_yet(&standing.new_work, host.now()).unwrap_or_default()
            }
            Step::WaitsForThePerson => format!(
                "nothing runs, and what is left waits for you. See it: {}",
                next_command(host, PLAN)
            ),
            Step::NoneRuns => {
                let idle = Idle::of(host, standing).and_then(|idle| idle.words(host));
                let words =
                    idle.unwrap_or_else(|| "Nothing runs on this drive, and work waits".to_owned());
                format!("{words}. Start it: {RESIDENT}")
            }
            Step::HeldBack => idle::held_back(host).unwrap_or_default(),
            Step::NotBegun => format!(
                "no run has begun for {} seconds, though work is due; Rollway goes on with it by itself. See it: {}",
                BEGINS_WITHIN.as_secs(),
                next_command(host, FOLLOW)
            ),
        };
        Err(Refused::Words(words))
    }
}

/// Prints the run's lines from `since` on until the run ends, and gives its
/// last words, or until the person stops watching. A run that died before
/// its last value is refused.
pub async fn watch(host: &Host, since: Since, screen: &mut Screen) -> Outcome {
    let seen = seen(host, since, screen).await?;
    seen.ok_or_else(|| dead(host))
}

/// The same, or none where no run gave it a line to begin at within [`BEGINS_WITHIN`].
/// A window of a yes counts that from its start, whatever holds the lock meanwhile. One
/// with no yes of its own counts it from the last look at which the lock was held.
async fn seen(host: &Host, since: Since, screen: &mut Screen) -> Result<Option<Answer>, Refused> {
    let folder = host.store.run().map_err(Refused::Words)?;
    let mut reader = Reader::of(&folder);
    let has_yes = matches!(since, Since::Yes(_));
    let mut window = Window::new(since);
    let mut waits_since = Instant::now();
    let mut was_dead = false;
    loop {
        // The lock before the file: a run writes its last value first, and
        // frees the lock after.
        let is_held = folder.is_held();
        let lines = reader.new_lines();
        let is_still = lines.is_empty();
        window.takes(lines, screen);
        if is_held && !has_yes {
            waits_since = Instant::now();
        }
        if window.has_begun && !is_held {
            if let Some(Line::Last(value)) = &window.last {
                return outcome_of(host, &with_no_shown(value)).map(Some);
            }
            if was_dead && is_still {
                return Err(dead(host));
            }
        } else if !window.has_begun && waits_since.elapsed() >= BEGINS_WITHIN {
            return Ok(None);
        }
        was_dead = !is_held && window.has_begun;
        let line = || Some(window.line((host.clock)()));
        if screen.stopped_within(LOOKS_EVERY, &line).await {
            return Ok(Some(stopped(host)));
        }
    }
}

/// What follows a written yes on a drive that no cloud leads.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Follows {
    /// Nothing is due, so no run comes and none is waited for.
    NothingDue,
    /// Something is due and a resident answers, which starts the run that reads the
    /// newest yes, or this one: none where the store did not read after the write.
    Run(Option<Yes>),
    /// Something is due and no resident answers.
    NoResident,
}

impl Follows {
    /// What follows the event that the command of `host` just wrote. A store that does
    /// not read counts as one with something due, since the yes stands.
    /// None on a drive with the cloud, whose broker takes up the work.
    pub(super) async fn of(host: &Host) -> Option<Follows> {
        if host.store.syncing().is_some() {
            return None;
        }
        let new_work = host.new_work();
        let read = |reading: &Reading<'_>| {
            let left = reading.for_a_run(new_work)?;
            Ok((left.due.is_any(), reading.yes()?))
        };
        let yes = match host.store.reading(read).await {
            Ok((false, _)) => return Some(Follows::NothingDue),
            Ok((true, yes)) => Some(yes),
            Err(_) => None,
        };
        Some(if (host.wakes)().await {
            Follows::Run(yes)
        } else {
            Follows::NoResident
        })
    }

    /// Why nothing started, or none where something can have.
    pub(super) fn starts_nothing(&self) -> Option<String> {
        let is_none = *self == Follows::NoResident;
        is_none.then(|| format!("Nothing started: {NO_RESIDENT}."))
    }
}

/// The command that an answer ends with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ends {
    /// The one that shows the work.
    See,
    /// The one that starts it.
    Start,
}

impl Ends {
    fn command(self, host: &Host) -> String {
        match self {
            Ends::See => next_command(host, FOLLOW),
            Ends::Start => RESIDENT.to_owned(),
        }
    }

    fn page(self, host: &Host) -> Page {
        let does = match self {
            Ends::See => "See it: ",
            Ends::Start => "Start it: ",
        };
        pages::one(pages::command(does, &self.command(host)))
    }
}

/// An approval that is written, or another answer, and the run that takes it
/// up.
#[derive(Debug)]
pub struct Written {
    pub answer: Answer,
    /// The yes that a run is to read, or none where no run is waited for.
    pub run: Option<Yes>,
    /// The command that shows the work or starts it, where the plan has a run on
    /// this host.
    ends: Option<Ends>,
    /// The pages in the place of the answer's, where no run has said yet that it
    /// read the yes.
    unread: Vec<Page>,
}

impl Written {
    /// The written answer `answer`, which no run takes up on this host.
    pub(super) fn alone(answer: Answer) -> Written {
        Written {
            answer,
            run: None,
            ends: None,
            unread: Vec::new(),
        }
    }

    /// The signed yes of `answer`, or a retry or a drop, which is written, with what
    /// [`Follows`] it: where nothing starts, it says why.
    pub(super) async fn begun(host: &Host, mut answer: Answer) -> Written {
        let Some(follows) = Follows::of(host).await else {
            return Written::alone(answer);
        };
        let mut unread = answer.pages.clone();
        unread.push(pages::plain(UNREAD));
        if let Some(why) = follows.starts_nothing() {
            answer.then(pages::plain(&why));
        }
        Written::followed(host, answer, unread, follows)
    }

    /// `answer`, whose pages say already what `follows` it, and its pages where no run
    /// read it, `unread`. Its JSON gets the command that it ends with, and that nothing
    /// started where that is so.
    pub(super) fn followed(
        host: &Host,
        answer: Answer,
        unread: Vec<Page>,
        follows: Follows,
    ) -> Written {
        let mut written = Written {
            unread,
            ..Written::alone(answer)
        };
        let ends = match follows {
            Follows::NothingDue => Ends::See,
            Follows::Run(Some(yes)) => {
                written.run = Some(yes);
                Ends::See
            }
            Follows::Run(None) => {
                written.is_unread();
                Ends::See
            }
            Follows::NoResident => {
                starts_nothing(&mut written.answer.json);
                Ends::Start
            }
        };
        written.ends_with(host, ends);
        written
    }

    fn ends_with(&mut self, host: &Host, ends: Ends) {
        // An answer can name a command of its own beside it.
        let next = self.answer.json["next"].as_array().into_iter().flatten();
        let both = [Ends::See, Ends::Start].map(|ends| json!(ends.command(host)));
        let others = next.filter(|next| !both.contains(next)).cloned();
        let next: Vec<Value> = [json!(ends.command(host))]
            .into_iter()
            .chain(others)
            .collect();
        self.answer.json["next"] = json!(next);
        self.ends = Some(ends);
    }

    /// Says that no run has said yet that it read the yes, which one can have.
    fn is_unread(&mut self) {
        self.run = None;
        self.answer.pages = std::mem::take(&mut self.unread);
        let why = "no run has said yet that it read the approval";
        starts_unknown(&mut self.answer.json, why);
    }

    /// The answer of a command that returns.
    pub fn returned(self, host: &Host) -> Answer {
        let mut answer = self.answer;
        if let Some(ends) = self.ends {
            answer.then(ends.page(host));
        }
        answer
    }

    /// Goes on with the lines of the run that takes it up, in `window`, the
    /// terminal of a person, and gives the run's last words, whatever they
    /// are: the approval did what it was asked. With no window it returns
    /// once the run has read the yes, or says that it has not yet. With no
    /// run it returns.
    pub async fn goes_on(self, host: &Host, window: Option<&mut Screen>) -> Outcome {
        let Some(yes) = self.run.clone() else {
            return Ok(self.returned(host));
        };
        let Some(screen) = window else {
            return self.proved(host, &yes).await;
        };
        let outcome = self.watched(host, screen).await;
        let json = last_value(&outcome, host.store.named());
        let words = json["error"]["message"].as_str();
        let words = vec![pages::plain(words.unwrap_or_default())];
        Ok(Answer {
            pages: outcome.map_or(words, |answer| answer.pages),
            json,
            record: None,
        })
    }

    /// This approval once a run has read its yes, `yes`, or,
    /// where none has within [`BEGINS_WITHIN`], with the words that say so.
    async fn proved(self, host: &Host, yes: &Yes) -> Outcome {
        let folder = host.store.run().map_err(Refused::Words)?;
        let mut reader = Reader::of(&folder);
        let start = Instant::now();
        loop {
            let is_read = |line: &Line| matches!(line, Line::Read(read) if read.has(yes));
            if reader.new_lines().iter().any(is_read) {
                return Ok(self.returned(host));
            }
            if start.elapsed() >= BEGINS_WITHIN {
                return Ok(self.that_no_run_read(host));
            }
            tokio::time::sleep(PROVES_EVERY).await;
        }
    }

    /// This approval once no run read its yes in time, with why the resident starts
    /// none where it says so. The command that it ends with shows the run at work, which
    /// reads the yes at a later look, or the resident's next one; where neither is there
    /// it starts a resident.
    fn that_no_run_read(mut self, host: &Host) -> Answer {
        self.is_unread();
        if let Some(why) = idle::held_back(host) {
            self.answer.then(pages::plain(&why));
        }
        let is_at_work = host.store.run().is_ok_and(|folder| folder.is_held());
        let ends = if is_at_work || is_kept(host) {
            Ends::See
        } else {
            Ends::Start
        };
        self.ends_with(host, ends);
        self.returned(host)
    }

    /// Goes on with the lines of the run that takes it up, on `screen`, and
    /// ends as the run ends, or with the words that no run has read the yes in time.
    /// With no run it returns.
    pub(super) async fn watched(self, host: &Host, screen: &mut Screen) -> Outcome {
        let Some(yes) = self.run.clone() else {
            return Ok(self.returned(host));
        };
        screen.says(&self.answer);
        let seen = seen(host, Since::Yes(yes), screen).await?;
        Ok(seen.unwrap_or_else(|| self.that_no_run_read(host)))
    }
}

/// Says in `json`, an approval's, that it started nothing, and why.
fn starts_nothing(json: &mut Value) {
    json["not_begun"] = json!(NO_RESIDENT);
    json["from_before"] = json!([]);
    if json.get("starts").is_some() {
        json["starts"] = json!(0);
    }
}

/// Says in `json`, an approval's, that it is not known how many units it
/// started, and `why`: a run can have started them before it says so. The
/// units from before that it can have started stay named
/// (a-figure-a-tool-cannot-measure-is-absent-with-its-reason).
fn starts_unknown(json: &mut Value, why: &str) {
    json["not_begun"] = json!(why);
    if json.get("starts").is_some() {
        json["starts"] = Value::Null;
    }
}

/// What a window knows of the run.
struct Window {
    since: Since,
    has_begun: bool,
    /// The lines before it began.
    before: Vec<Line>,
    /// The last line that it took.
    last: Option<Line>,
    now: Now,
    /// When a slow flume is asked again, where nothing came since.
    asks_again: Option<OffsetDateTime>,
    /// When the window opened.
    opened: Instant,
}

impl Window {
    fn new(since: Since) -> Window {
        Window {
            since,
            has_begun: false,
            before: Vec::new(),
            last: None,
            now: Now::default(),
            asks_again: None,
            opened: Instant::now(),
        }
    }

    /// Takes the new `lines`, and says on `screen` each that it prints.
    fn takes(&mut self, lines: Vec<Line>, screen: &mut Screen) {
        let lines = if self.has_begun {
            lines
        } else {
            self.before.extend(lines);
            let Some(start) = self.start() else { return };
            self.has_begun = true;
            self.before.split_off(start)
        };
        for line in lines {
            self.take(&line, screen);
            self.last = Some(line);
        }
    }

    /// Where it begins among the lines so far.
    fn start(&self) -> Option<usize> {
        let read_of = |line: &Line| match line {
            Line::Read(read) => Some(read.clone()),
            _ => None,
        };
        let mut reads = self.before.iter().map(read_of);
        match &self.since {
            Since::Yes(yes) => reads.position(|each| each.is_some_and(|read| read.has(yes))),
            Since::LastYes => {
                let last = self.before.iter().rev().find_map(read_of)?.newest();
                reads.position(|each| each.is_some_and(|read| read.newest() == last))
            }
        }
    }

    fn take(&mut self, line: &Line, screen: &mut Screen) {
        match line {
            // The run looks at Rollway's store beside a slow flume too.
            Line::Read(_) => return,
            Line::Opens(works) => screen.opens(works),
            Line::Now(now) => self.now.clone_from(now),
            Line::Record(change, value) if change.change == What::Slow => {
                if screen.last.is_some() {
                    self.asks_again = again(change);
                    return;
                }
                says(screen, change, value);
            }
            Line::Record(change, value) => says(screen, change, value),
            // Another run goes on after it, or it is the window's outcome.
            Line::Last(_) => self.now = Now::default(),
            Line::Unknown(value) => screen.says(&Answer {
                pages: Vec::new(),
                json: with_no_shown(value),
                record: None,
            }),
        }
        self.asks_again = None;
    }

    /// The last line of the terminal at the moment `now`.
    fn line(&self, now: OffsetDateTime) -> Live {
        let left = self.asks_again.map(|again| again - now);
        let left = left.and_then(|left| Duration::try_from(left).ok());
        let slow = left.filter(|left| !left.is_zero());
        let slow = slow.map(|left| slow_line(left, SLOW.saturating_sub(left)));
        let watched = self.opened.elapsed();
        let line = slow.or_else(|| self.now.line(now, watched));
        line.map_or_else(
            || waiting(watched),
            |line| Live {
                note: Some(GOES_ON),
                ..line
            },
        )
    }
}

/// The last line of a window that has `watched` for so long, while no agent
/// works.
fn waiting(watched: Duration) -> Live {
    Live {
        before: "no agent works now, watched for".to_owned(),
        time: watched,
        after: String::new(),
        note: Some(GOES_ON),
    }
}

/// Says `change` on `screen`, with its JSON as the line `value` has it.
fn says(screen: &mut Screen, change: &Change, value: &Value) {
    screen.says(&Answer {
        json: with_no_shown(value),
        ..change.answer()
    });
}

/// `value`, a line of the file, as `--json` prints it.
fn with_no_shown(value: &Value) -> Value {
    let mut value = value.clone();
    if let Some(fields) = value.as_object_mut() {
        fields.remove("shown");
    }
    value
}

/// When the slow flume of `change` is asked again.
fn again(change: &Change) -> Option<OffsetDateTime> {
    OffsetDateTime::parse(change.asks_again_at.as_deref()?, &Rfc3339).ok()
}

/// The refusal of a window whose run died.
fn dead(host: &Host) -> Refused {
    let goes_on = if is_kept(host) {
        let follow = next_command(host, FOLLOW);
        format!("Rollway goes on with it by itself within a minute. See it: {follow}")
    } else {
        format!("go on with: {RESIDENT}")
    };
    Refused::Words(format!("the run ended before its work was done; {goes_on}"))
}

/// The answer to a person who stopped watching.
fn stopped(host: &Host) -> Answer {
    let next = next_command(host, FOLLOW);
    let words = "stopped watching: the work goes on. See it again: ";
    Answer::new(
        pages::one(pages::command(words, &next)),
        json!({"done": false, "next": [next]}),
    )
}

#[cfg(test)]
mod tests {
    use std::future::pending;
    use std::sync::{Arc, Mutex};

    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::background::{Lines, Lock, Read, Settled};
    use crate::commands::follow::follow_for_host;
    use crate::commands::follow::slow_words;
    use crate::commands::follow::world::{
        begins_anew, follows, screen, support_now, terminal, ticks, works, Step, World,
    };
    use crate::commands::record::{Doing, Now};
    use crate::commands::support::{self, approved, flat, id, made_bolt, no_bolt, records, unit};
    use crate::commands::{moment, printed};
    use crate::flume::OwnTask;
    use crate::resident::note::Note;

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const DONE: &str = "done: nothing of the plan is left to run\n";

    fn host(kit: &Kit) -> (Host, World) {
        let mut host = support::host(kit, "");
        let world = World::default();
        host.run = Box::new(world.clone());
        (host, world)
    }

    /// A run whose lines a test writes, which holds the lock.
    struct Run {
        lines: Lines,
        _held: Lock,
    }

    impl Run {
        /// A run that has read the yes `yes`.
        async fn of(host: &Host, yes: i64) -> Run {
            let folder = host.store.run().unwrap();
            let held = folder.take().await.unwrap().unwrap();
            let mut run = Run {
                lines: Lines::of(&folder),
                _held: held,
            };
            run.reads(yes);
            run
        }

        fn reads(&mut self, yes: i64) {
            self.reads_yes(numbered(yes));
        }

        fn reads_yes(&mut self, yes: Yes) {
            self.lines.read(&Read {
                yes: yes.number,
                store: yes.store,
                ..Read::default()
            });
        }

        fn says(&mut self, unit: &str, change: What) {
            self.lines
                .write(&Change::of("acme/atlas", unit, change).answer().json);
        }

        fn ends(mut self) {
            self.lines.write(&json!({"done": true}));
        }

        fn fails(mut self) {
            self.lines
                .write(&json!({"error": {"kind": "failed", "message": "left"}}));
        }
    }

    /// The yes `number` of the store that the lines of a [`Run`] name.
    fn numbered(number: i64) -> Yes {
        let store = Read::default().store;
        Yes { number, store }
    }

    async fn seconds(seconds: u64) {
        tokio::time::sleep(Duration::from_secs(seconds)).await;
    }

    type Told = Arc<Mutex<Vec<Answer>>>;

    fn text(told: &Told) -> String {
        let told = told.lock().unwrap();
        records(&told)
    }

    /// What a window since `since` says, and its outcome.
    async fn watched(host: &Host, since: Since) -> (String, Outcome) {
        let (mut screen, told) = screen(pending());
        let day = Duration::from_secs(86_400);
        let watch = watch(host, since, &mut screen);
        let outcome = tokio::time::timeout(day, watch).await.unwrap();
        (text(&told), outcome)
    }

    /// Follows the plan with one window for each host of `beside`, and gives
    /// what the run and each window say, with their outcomes.
    async fn beside_a_run(host: &mut Host, beside: [&Host; 2]) -> [(Vec<Answer>, Outcome); 3] {
        async fn watches(host: &Host, after: u64) -> (Vec<Answer>, Outcome) {
            seconds(after).await;
            let (mut screen, told) = screen(pending());
            let outcome = super::follow(host, None, &mut screen).await;
            let told = told.lock().unwrap().clone();
            (told, outcome)
        }
        let run = async {
            let (mut screen, told) = screen(pending());
            let outcome = follows(host, None, &mut screen).await;
            let told = told.lock().unwrap().clone();
            (told, outcome)
        };
        let [one, two] = beside;
        let (run, one, two) = tokio::join!(run, watches(one, 1), watches(two, 3));
        [run, one, two]
    }

    /// Two windows beside one run print what the run does, as text and as
    /// JSON, a slow flume and the end among it, and flume gets no call of
    /// theirs.
    #[test]
    fn a_second_follow_only_watches() {
        kit::run(Setup::default(), |kit| async move {
            let (mut runs, world) = host(&kit);
            let ((one, ones), (two, twos)) = (host(&kit), host(&kit));
            approved(&runs, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let steps = [works(1), Step::Slow, works(1), works(1), Step::Lands(A)];
            world.goes("chore--tidy", &steps);
            let [run, one, two] = beside_a_run(&mut runs, [&one, &two]).await;
            assert_eq!(run.0.len(), 4, "{run:?}");
            assert_eq!(one, run);
            assert_eq!(two, run);
            assert_eq!(run.1.unwrap().text(), flat(DONE));
            assert_eq!(world.launched(), ["chore--tidy"]);
            for others in [ones, twos] {
                assert!(others.0.lock().unwrap().calls.is_empty());
            }
        });
    }

    /// A run that leaves a manual bolt: each window ends with the run's last
    /// words, and exit 1.
    #[test]
    fn a_window_of_a_run_that_leaves_work() {
        kit::run(Setup::default(), |kit| async move {
            let (mut runs, world) = host(&kit);
            let ((one, _), (two, _)) = (host(&kit), host(&kit));
            let bolt = id(0xb1);
            let units = [unit(&id(0xc1), Some(&bolt), "first", &[])];
            approved(&runs, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            let by = support::PLACE;
            let policy = json!({"bolt": bolt, "policy": "manual", "by": by, "at": support::AT});
            support::write(&runs, "v1.BoltPolicySet", policy).await;
            world.goes(
                "change--first",
                &[works(1), works(1), works(1), Step::Lands(A)],
            );
            let [run, one, two] = beside_a_run(&mut runs, [&one, &two]).await;
            assert_eq!(one, run);
            assert_eq!(two, run);
            let printed = printed(&one.1, false);
            assert_eq!(printed.exit, 1);
            let yes = format!("rollway approve --bolt the-bolt --artifact {A}");
            assert!(flat(&printed.stderr).contains(&yes), "{}", printed.stderr);
        });
    }

    /// A later window begins at the last yes that the run read, and one of
    /// an earlier yes at that one.
    #[test]
    fn a_window_opened_after_a_second_yes() {
        kit::run(Setup::default(), |kit| async move {
            let (host, _) = host(&kit);
            let mut run = Run::of(&host, 9).await;
            run.says("first", What::Landed);
            run.reads(12);
            run.says("second", What::Started);
            run.ends();
            let (said, outcome) = watched(&host, Since::LastYes).await;
            assert_eq!(said, "started   second\n");
            assert_eq!(outcome.unwrap().text(), flat(DONE));
            for yes in [8, 9] {
                let (said, _) = watched(&host, Since::Yes(numbered(yes))).await;
                assert_eq!(said, "landed    first\nstarted   second\n");
            }
            let (said, _) = watched(&host, Since::Yes(numbered(10))).await;
            assert_eq!(said, "started   second\n");
        });
    }

    /// A run that died, and one started again with the same yes: a window
    /// prints what both said.
    #[test]
    fn a_window_of_a_run_started_again() {
        kit::run(Setup::default(), |kit| async move {
            let (host, _) = host(&kit);
            let mut died = Run::of(&host, 9).await;
            died.says("first", What::Started);
            drop(died);
            let mut run = Run::of(&host, 9).await;
            run.says("first", What::Landed);
            run.ends();
            let (said, outcome) = watched(&host, Since::LastYes).await;
            assert_eq!(said, "started   first\nlanded    first\n");
            assert_eq!(outcome.unwrap().text(), flat(DONE));
        });
    }

    /// A last value that a next run's lines follow, in the same file or in a
    /// new one, ends no window.
    #[test]
    fn a_window_goes_on_with_the_next_run() {
        for next in [9, 12] {
            kit::run(Setup::default(), move |kit| async move {
                let (host, _) = host(&kit);
                let mut first = Run::of(&host, 9).await;
                let runs = async {
                    seconds(3).await;
                    first.says("first", What::Landed);
                    first.fails();
                    let mut second = Run::of(&host, next).await;
                    seconds(3).await;
                    second.says("second", What::Landed);
                    second.ends();
                };
                let ((said, outcome), ()) = tokio::join!(watched(&host, Since::LastYes), runs);
                assert_eq!(said, "landed    first\nlanded    second\n", "{next}");
                assert_eq!(outcome.unwrap().text(), flat(DONE));
            });
        }
    }

    /// A window that is opened while a run keeps its lines waits for them, as it
    /// does beside a single pass, and then prints them.
    #[test]
    fn a_window_beside_kept_lines() {
        kit::run(Setup::default(), |kit| async move {
            let ((runs, _), (beside, _)) = (host(&kit), host(&kit));
            let mut first = Run::of(&runs, 9).await;
            first.says("first", What::Started);
            first.fails();
            let folder = runs.store.run().unwrap();
            let held = folder.take().await.unwrap().unwrap();
            let mut run = Run {
                lines: Lines::kept(&folder),
                _held: held,
            };
            run.reads(9);
            run.says("first", What::Landed);
            let (mut screen, told) = screen(pending());
            let runs = async {
                seconds(5).await;
                assert_eq!(text(&told), "");
                run.lines.now(&Now::default());
                seconds(3).await;
                run.says("second", What::Landed);
                run.ends();
            };
            let (outcome, ()) = tokio::join!(super::follow(&beside, None, &mut screen), runs);
            assert_eq!(outcome.unwrap().text(), flat(DONE));
            assert_eq!(
                text(&told),
                "started   first\nlanded    first\nlanded    second\n"
            );
        });
    }

    /// What a person's follow of `host` says and its outcome. Its made-up flume `world`
    /// got no call and the store no event.
    async fn a_follow(kit: &Kit, host: &Host, world: &World) -> (String, Outcome) {
        let before = support::logged(kit).await;
        let (mut screen, told) = screen(pending());
        let day = Duration::from_secs(86_400);
        let follow = super::follow(host, None, &mut screen);
        let outcome = tokio::time::timeout(day, follow).await.unwrap();
        assert_eq!(support::logged(kit).await, before);
        assert!(world.0.lock().unwrap().calls.is_empty());
        (text(&told), outcome)
    }

    /// The words of a follow that ends at once with exit 1.
    async fn refused_at_once(kit: &Kit, host: &Host, world: &World) -> String {
        let start = Instant::now();
        let (said, outcome) = a_follow(kit, host, world).await;
        assert!(start.elapsed() < Duration::from_secs(1));
        assert_eq!((said.as_str(), printed(&outcome, false).exit), ("", 1));
        match outcome {
            Err(Refused::Words(words)) => words,
            other => panic!("{other:?}"),
        }
    }

    /// The resident's run of the drive of `kit` over the flume `world`, `after` so many
    /// seconds.
    async fn residents_run(kit: &Kit, world: &World, after: u64) {
        seconds(after).await;
        let mut runs = support::host(kit, "");
        runs.run = Box::new(world.clone());
        let (mut quiet, _) = screen(pending());
        let _ = follow_for_host(&mut runs, None, &mut quiet).await;
    }

    /// A person's follow that is started a moment before the resident's run begins, and
    /// one beside a single pass of a minute, print that run's lines and end as it does.
    #[test]
    fn a_persons_follow_waits_for_the_residents_run() {
        for passes_for in [None, Some(60)] {
            kit::run(Setup::default(), move |kit| async move {
                let (host, own) = host(&kit);
                let world = World::default();
                world.goes("chore--tidy", &[works(1), Step::Lands(A)]);
                approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                let _resident = support::resident(&host).await;
                let folder = host.store.run().unwrap();
                let pass = match passes_for {
                    Some(_) => folder.take().await.unwrap(),
                    None => None,
                };
                let work = async {
                    seconds(passes_for.unwrap_or_default()).await;
                    drop(pass);
                    residents_run(&kit, &world, 3).await;
                };
                let (mut screen, told) = screen(pending());
                let follow = super::follow(&host, None, &mut screen);
                let (outcome, ()) = tokio::join!(follow, work);
                assert_eq!(outcome.unwrap().text(), flat(DONE));
                let said = text(&told);
                assert!(said.starts_with("started   tidy  from main\n"), "{said}");
                assert!(
                    said.ends_with("landed    tidy  on main, aaaaaaa\n"),
                    "{said}"
                );
                assert_eq!(world.launched(), ["chore--tidy"]);
                assert!(own.0.lock().unwrap().calls.is_empty());
            });
        }
    }

    /// Ctrl-C ends a follow that shows a run, and one that waits, with exit 0. The run
    /// goes on.
    #[test]
    fn a_persons_follow_that_is_stopped() {
        for has_lines in [true, false] {
            kit::run(Setup::default(), move |kit| async move {
                let (host, world) = host(&kit);
                approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                let folder = host.store.run().unwrap();
                let _run = if has_lines {
                    (Some(Run::of(&host, 9).await), None)
                } else {
                    (None, folder.take().await.unwrap())
                };
                let before = support::logged(&kit).await;
                let (mut screen, shown) = terminal(seconds(3));
                let printed = printed(&super::follow(&host, None, &mut screen).await, false);
                assert_eq!(printed.exit, 0);
                assert_eq!(
                    flat(&printed.stdout()),
                    "stopped watching: the work goes on. See it again: rollway run --follow"
                );
                let line = shown.lock().unwrap().iter().flatten().next().cloned();
                let waits = format!("no agent works now, watched for 0s | {GOES_ON}");
                assert_eq!(line, Some(waits));
                assert!(folder.is_held());
                assert_eq!(support::logged(&kit).await, before);
                assert!(world.0.lock().unwrap().calls.is_empty());
            });
        }
    }

    /// A plan whose work has landed, with the last run's words and with none, and with a
    /// resident and without one: nothing is left, with exit 0.
    #[test]
    fn a_persons_follow_with_nothing_left() {
        for (has_run, is_kept) in [(true, true), (true, false), (false, true), (false, false)] {
            kit::run(Setup::default(), move |kit| async move {
                let (host, own) = host(&kit);
                if has_run {
                    approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                    let world = World::default();
                    world.goes("chore--tidy", &[works(1), Step::Lands(A)]);
                    residents_run(&kit, &world, 0).await;
                }
                let _resident = match is_kept {
                    true => Some(support::resident(&host).await),
                    false => None,
                };
                let (said, outcome) = a_follow(&kit, &host, &own).await;
                assert_eq!(said, "");
                assert_eq!(printed(&outcome, false).exit, 0);
                assert_eq!(outcome.unwrap().text(), flat(DONE));
            });
        }
    }

    /// The last run ended with a manual bolt that waits for its approval, and nothing was
    /// written since: the follow gives that run's own words.
    #[test]
    fn a_persons_follow_of_a_bolt_that_waits_for_its_approval() {
        kit::run(Setup::default(), |kit| async move {
            let (host, own) = host(&kit);
            let bolt = id(0xb1);
            let units = [unit(&id(0xc1), Some(&bolt), "first", &[])];
            approved(&host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
            let by = support::PLACE;
            let policy = json!({"bolt": bolt, "policy": "manual", "by": by, "at": support::AT});
            support::write(&host, "v1.BoltPolicySet", policy).await;
            let world = World::default();
            world.goes("change--first", &[works(1), Step::Lands(A)]);
            residents_run(&kit, &world, 0).await;
            let words = refused_at_once(&kit, &host, &own).await;
            let yes = format!("rollway approve --bolt the-bolt --artifact {A}");
            assert!(flat(&words).contains(&yes), "{words}");
        });
    }

    /// A unit that came back, and an event since the last run: what is left waits for the
    /// person.
    #[test]
    fn a_persons_follow_of_a_unit_that_came_back() {
        kit::run(Setup::default(), |kit| async move {
            let (host, own) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let world = World::default();
            world.goes("chore--tidy", &[works(1), Step::Drops]);
            residents_run(&kit, &world, 0).await;
            let units = [no_bolt(&id(0xc2), "later")];
            support::made(&host, &id(0xa2), &[], &units).await;
            let _resident = support::resident(&host).await;
            assert_eq!(
                refused_at_once(&kit, &host, &own).await,
                "nothing runs, and what is left waits for you. See it: rollway plan"
            );
        });
    }

    /// A queued unit that waits for the drive's join alone, and no run since its yes.
    #[test]
    fn a_persons_follow_during_a_join() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, own) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            support::new_work(&mut host, support::joining());
            let _resident = support::resident(&host).await;
            assert_eq!(
                refused_at_once(&kit, &host, &own).await,
                "Nothing new starts yet: this drive is joining a cloud since 8:15 AM UTC."
            );
        });
    }

    /// Each run dies at once, and the resident waits for its next start: since when, why
    /// and when the next try is.
    #[test]
    fn a_persons_follow_while_runs_end_soon() {
        kit::run(Setup::default(), |kit| async move {
            let (host, own) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let since = (host.clock)();
            let next = since + time::Duration::minutes(5);
            let note = Note::of(since, "flume does not run.", Some(next));
            Note::keep(&host.store.run().unwrap(), Some(&note)).unwrap();
            let _resident = support::resident(&host).await;
            assert_eq!(
                refused_at_once(&kit, &host, &own).await,
                "Rollway's run ends at once since 9:00 AM UTC: flume does not run. \
                 The next try is at 9:05 AM UTC."
            );
        });
    }

    /// Work that is due where no resident runs, once with no run ever and once after a
    /// run that died: the follow starts none.
    #[test]
    fn a_persons_follow_with_no_resident() {
        for ran in [false, true] {
            kit::run(Setup::default(), move |kit| async move {
                let (host, own) = host(&kit);
                approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                if ran {
                    drop(Run::of(&host, 1).await);
                    support::last_ran(&host, "2026-12-11T08:51:00Z");
                }
                let words = refused_at_once(&kit, &host, &own).await;
                let (starts, ends) = (
                    "Nothing runs on this drive",
                    ", and 1 unit waits for it. Start it: rollway host",
                );
                let since = words
                    .strip_prefix(starts)
                    .and_then(|words| words.strip_suffix(ends));
                let since = since.unwrap_or_else(|| panic!("{words}"));
                assert_eq!(since.starts_with(" since 8:51 AM UTC"), ran, "{words}");
                assert_eq!(since.is_empty(), !ran, "{words}");
                assert!(!crate::resident::lock::is_running(
                    host.store.state().unwrap()
                ));
            });
        }
    }

    /// The resident runs and no run begins: the follow gives up 30 seconds after the
    /// lock was last held, by a single pass here.
    #[test]
    fn a_persons_follow_that_no_run_begins_for() {
        kit::run(Setup::default(), |kit| async move {
            let (host, own) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let _resident = support::resident(&host).await;
            let pass = host.store.run().unwrap().take().await.unwrap();
            let start = Instant::now();
            let ends = async {
                seconds(20).await;
                drop(pass);
            };
            let ((_, outcome), ()) = tokio::join!(a_follow(&kit, &host, &own), ends);
            let took = start.elapsed();
            let least = BEGINS_WITHIN + Duration::from_secs(19);
            assert!(took >= least && took < least * 2, "{took:?}");
            let printed = printed(&outcome, false);
            assert_eq!(printed.exit, 1);
            let end = "See it: rollway run --follow";
            assert!(flat(&printed.stderr).ends_with(end), "{}", printed.stderr);
        });
    }

    /// A recipient and a priority change nothing of a follow, which says so once in one
    /// line and goes on with the run's lines.
    #[test]
    fn a_persons_follow_with_a_priority() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, own) = host(&kit);
            host.priority = Some(5);
            for (yes, recipient, what) in [
                (9, None, "priority 5"),
                (10, Some("role:me"), "recipient role:me and priority 5"),
            ] {
                let mut run = Run::of(&host, yes).await;
                run.says("first", What::Landed);
                let ends = async {
                    seconds(3).await;
                    run.ends();
                };
                let (mut screen, told) = screen(pending());
                let follow = super::follow(&host, recipient, &mut screen);
                let (outcome, ()) = tokio::join!(follow, ends);
                assert_eq!(outcome.unwrap().text(), flat(DONE));
                let said = text(&told);
                let lines: Vec<&str> = said.lines().collect();
                assert_eq!(lines.len(), 2, "{said}");
                assert!(lines[0].contains(what), "{said}");
                assert!(lines[0].contains("only shows the work"), "{said}");
                assert_eq!(lines[1], "landed    first");
                assert!(own.0.lock().unwrap().calls.is_empty());
            }
        });
    }

    /// A record of a change that this Rollway does not know: as text the
    /// landing after it stands alone, and as JSON both stand as they are.
    #[test]
    fn a_window_passes_over_a_line_of_another_version() {
        kit::run(Setup::default(), |kit| async move {
            let (host, _) = host(&kit);
            let mut run = Run::of(&host, 9).await;
            let newer = json!({"change": "eclipsed", "unit": "first", "moon": 3});
            run.lines.write(&newer);
            run.says("first", What::Landed);
            run.ends();
            let (mut screen, told) = screen(pending());
            watch(&host, Since::LastYes, &mut screen).await.unwrap();
            assert_eq!(text(&told), "landed    first\n");
            let told = told.lock().unwrap();
            let json: Vec<&Value> = told.iter().map(|each| &each.json).collect();
            assert_eq!(json[0], &newer);
            assert_eq!(json[1]["change"], "landed");
            assert_eq!(json.len(), 2);
        });
    }

    /// The run's file holds what a record's text gives beside its JSON: a
    /// window prints the text by it, and leaves it out with `--json`.
    #[test]
    fn a_window_prints_no_shown_as_json() {
        kit::run(Setup::default(), |kit| async move {
            let (host, _) = host(&kit);
            let mut run = Run::of(&host, 9).await;
            let landed = Change {
                branch: Some("bolt/the-bolt".into()),
                commit: Some(A.into()),
                ..Change::of("acme/atlas", "greeting", What::Landed).titled("Greet a friend")
            };
            run.lines.write(&landed.line());
            let written =
                std::fs::read_to_string(host.store.run().unwrap().path().join("lines.jsonl"));
            assert!(written
                .unwrap()
                .contains("\"shown\":{\"title\":\"Greet a friend\""));
            run.ends();
            let (mut screen, told) = screen(pending());
            watch(&host, Since::LastYes, &mut screen).await.unwrap();
            assert_eq!(
                text(&told),
                "landed    Greet a friend  on the bolt, aaaaaaa\n"
            );
            assert_eq!(told.lock().unwrap()[0].json, landed.answer().json);
            assert!(landed.answer().json.get("shown").is_none());
        });
    }

    /// What a run says of its end beside its last value is the file's alone.
    #[test]
    fn a_window_prints_nothing_of_a_settled_end() {
        kit::run(Setup::default(), |kit| async move {
            let (host, _) = host(&kit);
            let mut run = Run::of(&host, 9).await;
            let settled = Settled {
                count: 12,
                store: Read::default().store,
                held: true,
                flume: 7,
            };
            run.lines.settles(settled.clone());
            run.lines.ends(json!({"done": true}));
            drop(run);
            assert_eq!(host.store.run().unwrap().settled(), Some(settled));
            let (_, outcome) = watched(&host, Since::LastYes).await;
            let printed = printed(&outcome, true);
            assert!(!printed.stdout().contains("shown"), "{}", printed.stdout());
            assert_eq!(outcome.unwrap().json, json!({"done": true}));
        });
    }

    fn is_dead(outcome: Outcome) {
        let printed = printed(&outcome, false);
        assert_eq!(printed.exit, 1);
        assert_eq!(
            flat(&printed.stderr),
            "rollway: refused: the run ended before its work was done; go on with: rollway host"
        );
    }

    /// The unit `tidy` approved in one window, and its run beside it: the
    /// window prints the answer and then the run's lines from its yes on, and
    /// ends well, whatever the run ends with.
    #[test]
    fn an_approval_then_its_work_in_a_terminal() {
        for lands in [true, false] {
            kit::run(Setup::default(), move |kit| async move {
                let (host, _) = host(&kit);
                let (mut runs, world) = self::host(&kit);
                let end = if lands { Step::Lands(A) } else { Step::Drops };
                world.goes("chore--tidy", &[works(1), end]);
                approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                let written = written(&host).await;
                let run = async {
                    let (mut quiet, _) = screen(pending());
                    follow_for_host(&mut runs, None, &mut quiet).await
                };
                let (mut window, told) = screen(pending());
                let (gone, run) = tokio::join!(written.goes_on(&host, Some(&mut window)), run);
                let printed = printed(&gone, false);
                assert_eq!(printed.exit, 0);
                let said = text(&told);
                let start = "Yes.\nstarted   tidy  from main\ncode      tidy  a Claude writes";
                assert!(said.starts_with(start), "{said}");
                assert_eq!(said.contains("landed    tidy  on main, aaaaaaa\n"), lands);
                if lands {
                    assert_eq!(flat(&printed.stdout()), flat(DONE));
                } else {
                    let Err(Refused::Words(words)) = run else {
                        panic!("{run:?}");
                    };
                    assert_eq!(flat(&printed.stdout()), flat(&words));
                }
            });
        }
    }

    /// An approval on a store begun anew, beside the file of the old store's
    /// run, whose yes was newer and which ended: the window waits for its
    /// own run and prints that one's lines, and so does a later window.
    #[test]
    fn an_approval_then_its_work_on_a_store_begun_anew() {
        kit::run(Setup::default(), |kit| async move {
            let (host, _) = host(&kit);
            let (mut runs, world) = self::host(&kit);
            for (n, name) in [(1, "older"), (2, "old")] {
                world.goes(&format!("chore--{name}"), &[works(1), Step::Lands(A)]);
                approved(&host, id(0xa0 + n), &[], &[no_bolt(&id(0xc0 + n), name)]).await;
            }
            world.goes("chore--tidy", &[works(1), Step::Lands(A)]);
            let (mut quiet, _) = screen(pending());
            follows(&mut runs, None, &mut quiet).await.unwrap();
            begins_anew(&kit);
            approved(&host, id(0xa3), &[], &[no_bolt(&id(0xc3), "tidy")]).await;
            let written = written(&host).await;
            let run = async {
                seconds(3).await;
                let (mut quiet, _) = screen(pending());
                follow_for_host(&mut runs, None, &mut quiet).await
            };
            let (mut window, told) = screen(pending());
            let (gone, run) = tokio::join!(written.goes_on(&host, Some(&mut window)), run);
            assert_eq!(flat(&printed(&gone, false).stdout()), flat(DONE));
            run.unwrap();
            let said = text(&told);
            assert!(said.starts_with("Yes.\nstarted   tidy"), "{said}");
            assert!(
                said.ends_with("landed    tidy  on main, aaaaaaa\n"),
                "{said}"
            );
            let (later, _) = watched(&host, Since::LastYes).await;
            assert_eq!(format!("Yes.\n{later}"), said);
        });
    }

    /// The newest yes of the store of `host`.
    async fn yes(host: &Host) -> Yes {
        host.store.reading(|reading| reading.yes()).await.unwrap()
    }

    /// An approval as its command wrote it, while a resident answers.
    async fn written(host: &Host) -> Written {
        Written {
            answer: Answer::new(pages::plain("Yes."), json!({"starts": 1})),
            run: Some(yes(host).await),
            ends: Some(Ends::See),
            unread: vec![pages::plain("Yes, unread.")],
        }
    }

    /// What an answer says and gives, by whether something is due and whether a resident
    /// answers. The resident is looked for only where something is due, and never on a
    /// drive with the cloud.
    #[test]
    fn an_answer_and_its_resident() {
        for (name, is_due, answers) in [
            ("something-due-and-a-resident", true, true),
            ("something-due-and-no-resident", true, false),
            ("nothing-due-and-a-resident", false, true),
            ("nothing-due-and-no-resident", false, false),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, _) = host(&kit);
                let looks = support::wakes(&mut host, answers);
                if is_due {
                    approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                }
                let starts = usize::from(is_due);
                let before = vec![json!({"name": "tidy"}); starts];
                let json = json!({"starts": starts, "from_before": before});
                let answer = Answer::new(pages::plain("Approved."), json);
                let written = Written::begun(&host, answer).await;
                assert_eq!(looks.get(), starts, "{name}");
                assert_eq!(written.run.is_some(), is_due && answers, "{name}");
                let answer = written.returned(&host);
                let json = serde_json::to_string_pretty(&answer.json).unwrap();
                let text = support::plain(&answer.pages);
                insta::assert_snapshot!(name, format!("{text}\n{json}"));
            });
        }
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let looks = support::wakes(&mut host, true);
            let _cloud = support::with_the_cloud(&kit, &mut host).await;
            let answer = Answer::new(pages::plain("Approved."), json!({}));
            let answer = Written::begun(&host, answer).await.returned(&host);
            assert_eq!(answer.text(), "Approved.");
            assert_eq!((answer.json, looks.get()), (json!({}), 0));
        });
    }

    /// With `--json` or no terminal the command returns while the run is at
    /// work, and so does one in a terminal whose run did not start.
    #[test]
    fn an_approval_then_its_work_with_no_window() {
        kit::run(Setup::default(), |kit| async move {
            let (host, _) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let mut run = Run::of(&host, 1).await;
            run.reads_yes(yes(&host).await);
            let (mut window, told) = screen(pending());
            for has_window in [false, true] {
                let mut written = written(&host).await;
                if has_window {
                    written.run = None;
                }
                let window = has_window.then_some(&mut window);
                let answer = written.goes_on(&host, window).await.unwrap();
                assert_eq!(answer.text(), flat("Yes.\nSee it: rollway run --follow\n"));
                assert_eq!(answer.json, json!({"starts": 1}));
            }
            assert_eq!(text(&told), "");
        });
    }

    /// With no window the approval waits for a run that reads its yes. One
    /// that no run reads in time says so, with the command that starts the
    /// work, or that shows the run at work that has yet to read it.
    #[test]
    fn an_approval_that_no_run_has_read() {
        kit::run(Setup::default(), |kit| async move {
            let (host, _) = host(&kit);
            approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let unread = |end: &str| format!("Yes, unread.\n{end}\n");
            let start = Instant::now();
            let answer = written(&host).await.goes_on(&host, None).await.unwrap();
            assert!(start.elapsed() >= BEGINS_WITHIN);
            assert_eq!(answer.text(), flat(&unread("Start it: rollway host")));
            // It can have started its work, so the count is not known, and never 0.
            assert_eq!(answer.json.get("starts"), Some(&Value::Null));
            assert_eq!(
                answer.json["not_begun"],
                "no run has said yet that it read the approval"
            );

            // A read of another store is none of this yes, whatever its number.
            let mut run = Run::of(&host, 9).await;
            let answer = written(&host).await.goes_on(&host, None).await.unwrap();
            assert_eq!(answer.text(), flat(&unread("See it: rollway run --follow")));

            let start = Instant::now();
            let written = written(&host).await;
            let yes = written.run.clone().unwrap();
            let reads = async {
                seconds(5).await;
                run.reads_yes(yes);
            };
            let (answer, ()) = tokio::join!(written.goes_on(&host, None), reads);
            let answer = answer.unwrap();
            assert!(start.elapsed() >= Duration::from_secs(5));
            assert!(start.elapsed() < BEGINS_WITHIN);
            assert_eq!(answer.text(), flat("Yes.\nSee it: rollway run --follow\n"));
            assert_eq!(answer.json, json!({"starts": 1}));
        });
    }

    /// A run that dies while a window watches it.
    #[test]
    fn a_run_that_dies_under_a_window() {
        kit::run(Setup::default(), |kit| async move {
            let (host, world) = host(&kit);
            let mut run = Run::of(&host, 9).await;
            let dies = async {
                seconds(5).await;
                run.says("first", What::Started);
                drop(run);
            };
            let ((said, outcome), ()) = tokio::join!(watched(&host, Since::LastYes), dies);
            is_dead(outcome);
            assert_eq!(said, "started   first\n");
            assert!(world.0.lock().unwrap().calls.is_empty());
        });
    }

    /// A yes that no run has read in time, in a window and in none, each with exit 0:
    /// while the resident runs, with why it starts no run where it says so, and where it
    /// ended meanwhile.
    #[test]
    fn a_yes_that_no_run_reads() {
        let why = "the file /h/host.toml does not read: expected a value";
        for (is_kept, note, end) in [
            (true, None, "See it: rollway run --follow"),
            (
                true,
                Some(why),
                "Rollway starts nothing until this file reads: the file /h/host.toml does not \
                 read: expected a value. See it: rollway run --follow",
            ),
            (false, Some(why), "Start it: rollway host"),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let (host, _) = host(&kit);
                approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                let since = (host.clock)();
                let note = note.map(|why| Note::of(since, why, None));
                Note::keep(&host.store.run().unwrap(), note.as_ref()).unwrap();
                let _resident = match is_kept {
                    true => Some(support::resident(&host).await),
                    false => None,
                };
                for has_window in [false, true] {
                    let (mut window, told) = screen(pending());
                    let start = Instant::now();
                    let written = written(&host).await;
                    let outcome = written
                        .goes_on(&host, has_window.then_some(&mut window))
                        .await;
                    let took = start.elapsed();
                    assert!(
                        took >= BEGINS_WITHIN && took < BEGINS_WITHIN * 2,
                        "{took:?}"
                    );
                    assert_eq!(printed(&outcome, false).exit, 0);
                    let answer = outcome.unwrap();
                    assert_eq!(answer.text(), format!("Yes, unread. {end}"));
                    // A run can have started its work, so the count is not known.
                    assert_eq!(answer.json.get("starts"), Some(&Value::Null));
                    assert_eq!(
                        answer.json["not_begun"],
                        "no run has said yet that it read the approval"
                    );
                    let next = end.rsplit(": ").next();
                    assert_eq!(answer.json["next"], json!([next]));
                    assert_eq!(text(&told), if has_window { "Yes.\n" } else { "" });
                }
            });
        }
    }

    /// A window beside something that holds the drive's lock for a minute counts its 30
    /// seconds from the yes: it says that no run read it, and shows the lines of a run
    /// that read it in time for as long as that run goes on.
    #[test]
    fn a_window_beside_a_held_lock() {
        for reads_it in [false, true] {
            kit::run(Setup::default(), move |kit| async move {
                let (host, _) = host(&kit);
                approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                let mut run = Run::of(&host, 9).await;
                let written = written(&host).await;
                let yes = written.run.clone().unwrap();
                let holds = async {
                    seconds(20).await;
                    if reads_it {
                        run.reads_yes(yes);
                    }
                    seconds(40).await;
                    run.says("tidy", What::Landed);
                    run.ends();
                };
                let (mut window, told) = screen(pending());
                let start = Instant::now();
                let watches = async {
                    let outcome = written.goes_on(&host, Some(&mut window)).await;
                    (outcome, start.elapsed())
                };
                let ((outcome, took), ()) = tokio::join!(watches, holds);
                assert_eq!(printed(&outcome, false).exit, 0);
                let answer = outcome.unwrap();
                if reads_it {
                    assert!(took >= Duration::from_secs(60), "{took:?}");
                    assert_eq!(answer.text(), flat(DONE));
                    assert_eq!(text(&told), "Yes.\nlanded    tidy\n");
                } else {
                    let most = BEGINS_WITHIN + LOOKS_EVERY * 2;
                    assert!(took >= BEGINS_WITHIN && took < most, "{took:?}");
                    let end = "Yes, unread.\nSee it: rollway run --follow\n";
                    assert_eq!(answer.text(), flat(end));
                    assert_eq!(answer.json.get("starts"), Some(&Value::Null));
                    assert_eq!(text(&told), "Yes.\n");
                }
            });
        }
    }

    /// A run that frees the lock only a while after its last value is no
    /// dead one.
    #[test]
    fn a_dead_run_is_none_that_wrote_its_last_value() {
        kit::run(Setup::default(), |kit| async move {
            let (host, _) = host(&kit);
            let mut run = Run::of(&host, 9).await;
            let ends = async {
                seconds(2).await;
                run.lines.write(&json!({"done": true}));
                seconds(4).await;
                drop(run);
            };
            let start = Instant::now();
            let ((_, outcome), ()) = tokio::join!(watched(&host, Since::Yes(numbered(9))), ends);
            assert_eq!(outcome.unwrap().text(), flat(DONE));
            assert!(start.elapsed() >= Duration::from_secs(6));
        });
    }

    /// The live line of a window: an agent at work beside what asks and what
    /// is on hold, one that waits for its own task, none at work and a slow
    /// flume, each with the note on Ctrl-C.
    #[test]
    fn the_live_line_of_a_window() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _) = host(&kit);
            ticks(&mut host);
            let began = support_now() - time::Duration::seconds(130);
            let doing = |waits| Doing {
                unit: "greeting".into(),
                stage: "code".into(),
                began: Some(began),
                waits,
            };
            let own = OwnTask {
                description: Some("run the whole suite of the end-to-end tests".into()),
                since: Some(began),
            };
            let slow = Change {
                asks_again_at: Some(moment(support_now() + time::Duration::seconds(30))),
                ..Change::of("", "flume", What::Slow).with_words(slow_words(BEGINS_WITHIN))
            };
            let slow = slow.answer().json;
            let one = |waits| Now {
                doing: vec![doing(waits)],
                ..Now::default()
            };
            let waiting = Now {
                asks_you: 1,
                on_hold: 1,
                ..one(None)
            };
            let idle = Now {
                asks_you: 1,
                asks_an_agent: 1,
                idle_since: Some(began),
                ..Now::default()
            };
            for (now, is_slow, expected) in [
                (one(None), false, "1 at work for 130s"),
                (waiting, false, "1 at work for 130s, 1 asks you, 1 held"),
                (idle, false, "nothing at work for 130s, 1 asks you, 1 asks an agent"),
                (
                    one(Some(own)),
                    false,
                    "1 waits for what it started 130s ago: run the whole suite of the end-to-end tests",
                ),
                (Now::default(), false, "no agent works now, watched for 0s"),
                (
                    one(None),
                    true,
                    "Flume is slow to answer; asked again in 30 s, slow for 0s",
                ),
            ] {
                let mut run = Run::of(&host, 9).await;
                run.lines.now(&now);
                if is_slow {
                    run.lines.write(&slow);
                }
                let now = (host.clock)();
                let since = Instant::now();
                host.clock = Box::new(move || support_now() + since.elapsed());
                let (mut screen, shown) = terminal(std::future::ready(()));
                watch(&host, Since::LastYes, &mut screen).await.unwrap();
                let first = shown.lock().unwrap().iter().flatten().next().cloned();
                assert_eq!(first, Some(format!("{expected} | {GOES_ON}")), "{now}");
            }
        });
    }

    /// A slow flume counts down in the last line of a terminal, and is a line
    /// of its own where there is none.
    #[test]
    fn the_last_line_of_a_window_counts_down() {
        for is_terminal in [true, false] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, _) = host(&kit);
                ticks(&mut host);
                let mut run = Run::of(&host, 9).await;
                let at = (host.clock)() + time::Duration::seconds(30);
                let slow = Change {
                    asks_again_at: Some(moment(at)),
                    ..Change::of("", "flume", What::Slow).with_words(slow_words(BEGINS_WITHIN))
                };
                run.lines.write(&slow.answer().json);
                let ends = async {
                    seconds(40).await;
                    run.ends();
                };
                if !is_terminal {
                    let ((said, _), ()) = tokio::join!(watched(&host, Since::LastYes), ends);
                    assert_eq!(said, "Flume is slow to answer; asked again in 30 s\n");
                    return;
                }
                let (mut screen, shown) = terminal(pending());
                let watch = watch(&host, Since::LastYes, &mut screen);
                tokio::join!(watch, ends).0.unwrap();
                let shown = shown.lock().unwrap().clone();
                for left in [29, 2, 1] {
                    let line = format!("Flume is slow to answer; asked again in {left} s, slow ");
                    let mut lines = shown.iter().flatten();
                    assert!(
                        lines.any(|each| each.starts_with(&line)),
                        "{line}: {shown:?}"
                    );
                }
                let mut lines = shown.iter().flatten();
                let none = "no agent works now, watched for ";
                assert!(lines.any(|each| each.starts_with(none)), "{shown:?}");
                let own = Some("Flume is slow to answer; asked again in 30 s\n".to_owned());
                assert!(!shown.contains(&own), "{shown:?}");
            });
        }
    }

    /// Ctrl-C ends the window alone, with exit 0.
    #[test]
    fn the_last_line_of_a_window_after_ctrl_c() {
        kit::run(Setup::default(), |kit| async move {
            let (host, _) = host(&kit);
            let (gives, _) = self::host(&kit);
            let _run = Run::of(&gives, 9).await;
            let (mut screen, _) = terminal(seconds(3));
            let printed = printed(&super::follow(&host, None, &mut screen).await, false);
            assert_eq!(printed.exit, 0);
            assert_eq!(
                flat(&printed.stdout()),
                "stopped watching: the work goes on. See it again: rollway run --follow"
            );
            assert!(host.store.run().unwrap().is_held());
        });
    }

    /// The refusal of a window whose run was ended says who goes on with the work.
    #[test]
    fn a_dead_run_while_the_resident_runs() {
        kit::run(Setup::default(), |kit| async move {
            let (host, _) = host(&kit);
            is_dead(Err(dead(&host)));
            let _resident = support::resident(&host).await;
            let printed = printed(&Err(dead(&host)), false);
            assert_eq!(printed.exit, 1);
            assert_eq!(
                flat(&printed.stderr),
                "rollway: refused: the run ended before its work was done; Rollway goes on with \
                 it by itself within a minute. See it: rollway run --follow"
            );
        });
    }
}

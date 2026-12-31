//! The one run of a drive: its lock, the file of its lines, and its start
//! in the background, in a session of its own.
//!
//! Both files lie in `runs/rollway_<drive>/` of Rollway's state folder, and
//! not under `stores/`, where weir takes a folder for a store. Whoever makes
//! passes over the drive holds `lock`, which the system frees at the end of
//! its process in whatever way, so nothing judges by a process's number
//! whether it lives. `lines.jsonl` holds what a run says since one yes, for
//! the windows that watch it ([`crate::commands::watch`]). No run needs what
//! it holds, so a line that is not written stops nothing.
//!
//! A run outlives the command that starts it, as a resident does that a
//! command starts (the-service-manager-starts-each-resident), so it is
//! started apart from the child call, which ends each child with its owner.

use std::ffi::OsString;
use std::fs::{File, OpenOptions, TryLockError};
use std::io::{self, Read as _, Seek as _, SeekFrom, Write as _};
use std::os::unix::fs::MetadataExt as _;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use tokio::time::Instant;
use weir_resident::children::OWNER;
use weir_resident::store::DriveId;

use crate::commands::follow::Change;
use crate::commands::moment;
use crate::commands::record::{Doing, Now, Works};
use crate::flume::OwnTask;
use crate::store::open::store_id;

/// How long a taker of the lock tries before it counts it as held: whoever
/// only looks at the lock shares it for a moment.
const TAKES_FOR: Duration = Duration::from_secs(1);

/// How often it tries.
const TRIES_EVERY: Duration = Duration::from_millis(100);

/// How long a run that the resident starts keeps its lines before it writes them.
const KEPT_FOR: Duration = Duration::from_secs(30);

/// The folder of a drive's run, which is made at need.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folder(PathBuf);

/// The drive's lock, held until it is dropped.
#[derive(Debug)]
pub struct Lock(File);

impl Drop for Lock {
    fn drop(&mut self) {
        is_in_use(&self.0);
        // A process that another thread starts at this moment holds a copy
        // of the file until it runs its program, so the end of this one
        // alone could free the lock late.
        let _ = self.0.unlock();
    }
}

/// Marks the lock's file `lock` as in use now, by the time of its last
/// change, so that the time stays once its holder died.
fn is_in_use(lock: &File) {
    let _ = lock.set_modified(SystemTime::now());
}

impl Folder {
    /// The folder of the run of `drive` in Rollway's state folder `state`.
    pub fn of(state: &Path, drive: &DriveId) -> Folder {
        Folder(state.join("runs").join(store_id(drive)))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    fn lock(&self) -> PathBuf {
        self.0.join("lock")
    }

    fn lines(&self) -> PathBuf {
        self.0.join("lines.jsonl")
    }

    /// Takes the lock, or gives none where another holds it for as long as
    /// this tries.
    pub async fn take(&self) -> Result<Option<Lock>, String> {
        let end = Instant::now() + TAKES_FOR;
        loop {
            let taken = self.try_take()?;
            if taken.is_some() || Instant::now() >= end {
                return Ok(taken);
            }
            tokio::time::sleep(TRIES_EVERY).await;
        }
    }

    /// Takes the lock where nobody holds it now, not even to look.
    pub fn try_take(&self) -> Result<Option<Lock>, String> {
        let lock = self.lock();
        let unopened = |error: io::Error| format!("{} is not locked: {error}", lock.display());
        std::fs::create_dir_all(&self.0).map_err(unopened)?;
        let mut options = OpenOptions::new();
        let file = options.write(true).create(true).truncate(false);
        let file = file.open(&lock).map_err(unopened)?;
        match file.try_lock() {
            Ok(()) => {
                is_in_use(&file);
                Ok(Some(Lock(file)))
            }
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(unopened(error)),
        }
    }

    /// Whether anything makes passes over the drive now. It makes nothing,
    /// and no lock that can be read means that nothing does.
    pub fn is_held(&self) -> bool {
        let Ok(file) = File::open(self.lock()) else {
            return false;
        };
        let is_held = matches!(file.try_lock_shared(), Err(TryLockError::WouldBlock));
        if !is_held {
            let _ = file.unlock();
        }
        is_held
    }

    /// When the lock was last seen in use, or none where nothing ever held
    /// it. A run says so at each look, so of one that died this is at most
    /// one look, or one launch, too early.
    pub fn last_held(&self) -> Option<OffsetDateTime> {
        let lock = std::fs::metadata(self.lock()).ok()?;
        lock.modified().ok().map(OffsetDateTime::from)
    }

    /// What the last run that read Rollway's store read, by the file.
    pub fn last_read(&self) -> Option<Read> {
        let lines = Reader::of(self).new_lines().into_iter().rev();
        lines
            .filter_map(|line| match line {
                Line::Read(read) => Some(read),
                _ => None,
            })
            .next()
    }

    /// How far the last run in the file had read the store where it ended with
    /// nothing left but what waits for the store alone, or none for any other end,
    /// and where a run has begun since.
    pub fn settled(&self) -> Option<Settled> {
        match Reader::of(self).new_lines().pop()? {
            Line::Last(value) => Settled::deserialize(&value["shown"]["settled"]).ok(),
            _ => None,
        }
    }

    /// Whether the run that holds the lock has read the yes `yes`. Where
    /// nothing holds it, no run has, whatever the file says.
    pub fn is_reading(&self, yes: &Yes) -> bool {
        self.is_held() && self.is_amid_a_run() && self.last_read().is_some_and(|read| read.has(yes))
    }

    /// Whether the file ends in the middle of a run.
    pub fn is_amid_a_run(&self) -> bool {
        let last = Reader::of(self).new_lines().pop();
        last.is_some_and(|line| !matches!(line, Line::Last(_)))
    }
}

/// A yes of Rollway's store. A store that is begun anew counts from the
/// start again, so a number alone names no yes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Yes {
    /// Its number in the store's log.
    pub number: i64,
    /// The store, by the first event of its log.
    pub store: String,
}

/// How far a run read Rollway's store: how many events its log held, the
/// number of its newest yes, or 0, and the store, by the first event of its
/// log. A line of an earlier version names no store.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Read {
    pub count: u64,
    pub yes: i64,
    pub store: String,
    pub at: String,
}

impl Read {
    /// Whether it read the yes `yes`.
    pub fn has(&self, yes: &Yes) -> bool {
        self.store == yes.store && self.yes >= yes.number
    }

    /// Its newest yes.
    pub fn newest(&self) -> Yes {
        Yes {
            number: self.yes,
            store: self.store.clone(),
        }
    }
}

/// Whether `flume` is the number of no event, which a run gives that read none.
fn is_none_read(flume: &i64) -> bool {
    *flume == 0
}

/// The state of Rollway's store in which nothing of the plan goes on before a new
/// event: how many events its log holds, and the store, by the first of them; and
/// whether new work was held back then. The end of a join writes no event, so such an end
/// counts only while that is as it was. A later launch or end of the plan's in flume's
/// store ends it too.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settled {
    pub count: u64,
    pub store: String,
    /// Left out of the text where nothing was held back, as an earlier version wrote it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub held: bool,
    /// The number of the last event of flume's store that the run had read, or 0 in a
    /// line of an earlier Rollway, which kept none. Left out of the text where it is 0.
    #[serde(default, skip_serializing_if = "is_none_read")]
    pub flume: i64,
}

/// What an agent does, as a line holds it.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct DoesOne {
    unit: String,
    stage: String,
    began_at: Option<String>,
    /// Whether it waits for what it started itself, since `since_at`.
    waits: bool,
    since_at: Option<String>,
    description: Option<String>,
}

impl From<&Doing> for DoesOne {
    fn from(doing: &Doing) -> DoesOne {
        let own = doing.waits.as_ref();
        DoesOne {
            unit: doing.unit.clone(),
            stage: doing.stage.clone(),
            began_at: doing.began.map(moment),
            waits: own.is_some(),
            since_at: own.and_then(|own| own.since).map(moment),
            description: own.and_then(|own| own.description.clone()),
        }
    }
}

impl From<DoesOne> for Doing {
    fn from(does: DoesOne) -> Doing {
        let own = OwnTask {
            description: does.description,
            since: read_moment(does.since_at),
        };
        Doing {
            unit: does.unit,
            stage: does.stage,
            began: read_moment(does.began_at),
            waits: does.waits.then_some(own),
        }
    }
}

/// What the agents do, and what waits, as a line holds it. A line of an
/// earlier version holds `doing` alone.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Does {
    doing: Vec<DoesOne>,
    asks_you: usize,
    asks_an_agent: usize,
    on_hold: usize,
    idle_since_at: Option<String>,
}

impl From<&Now> for Does {
    fn from(now: &Now) -> Does {
        Does {
            doing: now.doing.iter().map(DoesOne::from).collect(),
            asks_you: now.asks_you,
            asks_an_agent: now.asks_an_agent,
            on_hold: now.on_hold,
            idle_since_at: now.idle_since.map(moment),
        }
    }
}

impl From<Does> for Now {
    fn from(does: Does) -> Now {
        Now {
            doing: does.doing.into_iter().map(Doing::from).collect(),
            asks_you: does.asks_you,
            asks_an_agent: does.asks_an_agent,
            on_hold: does.on_hold,
            idle_since: read_moment(does.idle_since_at),
        }
    }
}

/// The moment `at` in RFC 3339, or none for any other words.
fn read_moment(at: Option<String>) -> Option<OffsetDateTime> {
    OffsetDateTime::parse(&at?, &Rfc3339).ok()
}

/// A line of the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// The run read Rollway's store. No window prints it.
    Read(Read),
    /// How much the run works on. A window opens with it, and prints none of it
    /// as JSON.
    Opens(Works),
    /// What the places do now. No window prints it.
    Now(Now),
    /// A record of the run, with its JSON as it stands.
    Record(Box<Change>, Value),
    /// The run's last value: its answer, or its `error`.
    Last(Value),
    /// An object that this version does not know.
    Unknown(Value),
}

impl Line {
    /// The line `text`, or none where it is no JSON object.
    fn of(text: &[u8]) -> Option<Line> {
        let value: Value = serde_json::from_slice(text).ok()?;
        let object = value.as_object()?;
        let has = |field: &str| object.contains_key(field);
        let read = if has("change") {
            let change = Change::deserialize(&value).ok();
            change.map(|change| Line::Record(Box::new(change), value.clone()))
        } else if has("read") {
            Read::deserialize(&value["read"]).ok().map(Line::Read)
        } else if has("works") {
            Works::deserialize(&value["works"]).ok().map(Line::Opens)
        } else if has("doing") {
            let does = Does::deserialize(&value).ok();
            does.map(|does| Line::Now(Now::from(does)))
        } else if has("done") || has("error") {
            Some(Line::Last(value.clone()))
        } else {
            None
        };
        Some(read.unwrap_or(Line::Unknown(value)))
    }
}

/// Reads the file on from where it was read last, and goes on with another
/// that lies in its place from that one's start.
pub struct Reader {
    path: PathBuf,
    file: Option<File>,
    /// The start of a line whose end is not written yet.
    kept: Vec<u8>,
}

impl Reader {
    pub fn of(folder: &Folder) -> Reader {
        Reader {
            path: folder.lines(),
            file: None,
            kept: Vec::new(),
        }
    }

    /// The whole lines that are new, those that are no JSON object left out.
    pub fn new_lines(&mut self) -> Vec<Line> {
        let mut lines = Vec::new();
        loop {
            if self.file.is_none() {
                self.kept.clear();
                self.file = File::open(&self.path).ok();
            }
            let Some(file) = &mut self.file else {
                return lines;
            };
            // Nobody writes to a file once another lies in its place, so it
            // is asked first, and then this one is read to its end.
            let id = |of: io::Result<std::fs::Metadata>| of.ok().map(|of| (of.dev(), of.ino()));
            let there = id(std::fs::metadata(&self.path));
            let is_replaced = there.is_some() && there != id(file.metadata());
            let _ = file.read_to_end(&mut self.kept);
            if let Some(end) = self.kept.iter().rposition(|byte| *byte == b'\n') {
                let rest = self.kept.split_off(end + 1);
                let whole = std::mem::replace(&mut self.kept, rest);
                lines.extend(whole.split(|byte| *byte == b'\n').filter_map(Line::of));
            }
            if !is_replaced {
                return lines;
            }
            self.file = None;
        }
    }
}

/// Writes the lines of a run, which holds the lock.
pub struct Lines {
    folder: Folder,
    file: Option<File>,
    /// Whether the file ends in the middle of a line.
    is_torn: bool,
    /// What the places do, as it was written last.
    now: Option<Now>,
    settled: Option<Settled>,
    /// The lines that are not written yet, or none where each is written at once.
    kept: Option<Kept>,
}

/// Lines that a run keeps until it has more to say than the last run said.
struct Kept {
    lines: Vec<Value>,
    until: Instant,
}

impl Lines {
    pub fn of(folder: &Folder) -> Lines {
        Lines {
            folder: folder.clone(),
            file: None,
            is_torn: false,
            now: None,
            settled: None,
            kept: None,
        }
    }

    /// The lines of a run that the resident starts. They are kept, and written in
    /// their order once an agent works, a yes is read that the file does not name,
    /// [`KEPT_FOR`] is over, or the run ends in another way than the last one in the
    /// file. So a run that ends at once as that one did leaves the file as it was.
    pub fn kept(folder: &Folder) -> Lines {
        let kept = Kept {
            lines: Vec::new(),
            until: Instant::now() + KEPT_FOR,
        };
        Lines {
            kept: Some(kept),
            ..Lines::of(folder)
        }
    }

    /// Writes the lines that were kept, and keeps none from now on.
    fn writes_kept(&mut self) {
        let kept = self.kept.take();
        for line in kept.into_iter().flat_map(|kept| kept.lines) {
            self.put(&line);
        }
    }

    fn writes_overdue(&mut self) {
        if self
            .kept
            .as_ref()
            .is_some_and(|kept| Instant::now() >= kept.until)
        {
            self.writes_kept();
        }
    }

    /// Writes how much the run works on, as what the agents do too, which a
    /// window of an earlier version passes over.
    pub fn opens(&mut self, works: &Works) {
        self.write(&json!({ "doing": [], "works": works }));
    }

    /// Writes how far the run read Rollway's store. The first one begins a
    /// new file where its yes is newer than the last that the file holds,
    /// or of another store.
    pub fn read(&mut self, read: &Read) {
        let value = json!({ "read": read });
        if self.file.is_none() {
            let last = self.folder.last_read();
            if last.is_none_or(|last| last.store != read.store || last.yes < read.yes) {
                let mut kept = self.kept.iter().flat_map(|kept| &kept.lines);
                let is_first = !kept.any(|line| line.get("read").is_some());
                if is_first {
                    if let Ok(file) = self.fresh(&value) {
                        // What it kept before is of the time before this yes.
                        self.kept = None;
                        self.file = Some(file);
                        return;
                    }
                }
                self.writes_kept();
            }
        }
        self.write(&value);
    }

    /// Says that the run is at work still, by its lock.
    pub fn is_at_work(&mut self) {
        self.writes_overdue();
        // It opens the file beside the holder's, whose lock that leaves.
        if let Ok(lock) = File::open(self.folder.lock()) {
            is_in_use(&lock);
        }
    }

    /// Writes what the places do now, where that changed.
    pub fn now(&mut self, now: &Now) {
        if self.now.as_ref() == Some(now) {
            return;
        }
        self.writes_kept();
        self.write(&json!(Does::from(now)));
        self.now = Some(now.clone());
    }

    /// Has the run's last value say, beside itself, that what is left waits for the
    /// store alone.
    pub fn settles(&mut self, settled: Settled) {
        self.settled = Some(settled);
    }

    /// Writes the run's last value, `value`. Its field `shown` is no part of it, and
    /// no window prints it.
    pub fn ends(&mut self, mut value: Value) {
        if let Some(settled) = &self.settled {
            value["shown"] = json!({ "settled": settled });
        }
        self.writes_overdue();
        if self.kept.is_some() {
            if Reader::of(&self.folder).new_lines().pop() == Some(Line::Last(value.clone())) {
                self.kept = None;
                return;
            }
            self.writes_kept();
        }
        self.write(&value);
    }

    /// Writes `value`, a record or a last value.
    pub fn write(&mut self, value: &Value) {
        self.writes_overdue();
        match &mut self.kept {
            Some(kept) => kept.lines.push(value.clone()),
            None => self.put(value),
        }
    }

    /// Writes `value` at the file's end.
    fn put(&mut self, value: &Value) {
        if self.file.is_none() {
            self.file = self.opened().ok();
        }
        let Some(file) = &mut self.file else { return };
        let torn = if self.is_torn { "\n" } else { "" };
        let written = file.write_all(format!("{torn}{value}\n").as_bytes());
        self.is_torn = written.is_err();
    }

    /// A new file with the line `first`, in the place of the last one.
    fn fresh(&self, first: &Value) -> io::Result<File> {
        let new = self.folder.0.join("lines.jsonl.new");
        let mut file = File::create(&new)?;
        file.write_all(format!("{first}\n").as_bytes())?;
        std::fs::rename(&new, self.folder.lines())?;
        Ok(file)
    }

    /// The file that stands, to go on at its end. A run that was killed can
    /// have left half a line.
    fn opened(&mut self) -> io::Result<File> {
        let mut options = OpenOptions::new();
        let options = options.read(true).append(true).create(true);
        let mut file = options.open(self.folder.lines())?;
        if file.seek(SeekFrom::End(0))? > 0 {
            let mut last = [0];
            file.seek(SeekFrom::End(-1))?;
            file.read_exact(&mut last)?;
            self.is_torn = last != *b"\n";
        }
        Ok(file)
    }
}

/// Whether the variable `name` names the window that a command runs in: the
/// place or the standing agent that flume runs there, whom flume answers,
/// or the pane of a terminal multiplexer.
fn is_of_the_window(name: &OsString) -> bool {
    let name = name.to_string_lossy();
    let mut kinds = ["FLUME_", "HERDR_", "REX_", "ZELLIJ"].iter();
    kinds.any(|kind| name.starts_with(kind)) || name == "TMUX" || name == "TMUX_PANE"
}

/// The program `program` as the run for the yes of the number `yes` on
/// `drive`: with this process's variables, whose names are `variables`, but
/// the owner of its children, which the run outlives, and those of the
/// window that starts it, and with no input and no output. Its places
/// belong to the drive: their questions go to the recipient of the drive's
/// name, which no window has to hold.
fn run_for(
    program: &Path,
    drive: &DriveId,
    folder: &Folder,
    yes: i64,
    variables: impl Iterator<Item = OsString>,
) -> Command {
    let mut run = apart(program, drive, folder.path(), variables);
    run.args([
        "run",
        "--follow",
        "--recipient",
        drive.as_str(),
        "--for-yes",
    ])
    .arg(yes.to_string());
    run
}

/// The program `program` as the run of `drive` that the resident `rollway host`
/// starts as its child, in the run's folder `folder`. It leaves out the same
/// variables of this process, `variables`, as [`run_for`] does, and its places
/// belong to the drive too. The child call that starts it sets what its output
/// goes to, and names the resident as its owner.
pub fn run_for_host(
    program: &Path,
    drive: &DriveId,
    folder: &Folder,
    variables: impl Iterator<Item = OsString>,
) -> Command {
    let mut run = apart(program, drive, folder.path(), variables);
    run.args([
        "run",
        "--follow",
        "--recipient",
        drive.as_str(),
        "--for-host",
    ]);
    run
}

/// The program `program` on `drive`, to run in `folder` apart from the command
/// that starts it, as [`run_for`] says; the caller gives its command.
fn apart(
    program: &Path,
    drive: &DriveId,
    folder: &Path,
    variables: impl Iterator<Item = OsString>,
) -> Command {
    let mut command = outside(program, folder, variables);
    command.args(["--drive", drive.as_str()]);
    command
}

/// The program `program`, to run in `folder` with this process's variables, whose names
/// are `variables`, but the owner of its children and those of the window, and with no
/// input and no output.
fn outside(program: &Path, folder: &Path, variables: impl Iterator<Item = OsString>) -> Command {
    let mut command = Command::new(program);
    for name in variables.filter(is_of_the_window) {
        command.env_remove(name);
    }
    command
        .current_dir(folder)
        .env_remove(OWNER)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}

/// The command of `rollway` that gives timber the head of a drive's store.
pub const GIVE_HEAD: &str = "give-head";

/// Starts `program`, a `rollway`, in `folder` to give timber the head of the
/// store of `drive` ([`crate::heads`]), and does not wait for it. It leads a
/// process group of its own from its first moment: the command that starts it
/// ends at once, and a terminal that closes then, or a caller that ends the
/// command's group, would else end it before it gave the head.
pub fn give_head(program: &Path, drive: &DriveId, folder: &Path) -> io::Result<()> {
    let variables = std::env::vars_os().map(|(name, _)| name);
    let mut gives = apart(program, drive, folder, variables);
    std::fs::create_dir_all(folder)?;
    let mut child = gives.arg(GIVE_HEAD).process_group(0).spawn()?;
    // A run that follows a plan lives for hours and writes often, and each
    // child that ended stays in the system's table until it is waited for.
    std::thread::Builder::new().spawn(move || child.wait())?;
    Ok(())
}

/// Starts `program`, a `rollway`, as the run for the yes of the number `yes`
/// on `drive`, whose run's folder is `folder`, and does not wait for it.
pub fn begin(program: &Path, drive: &DriveId, folder: &Folder, yes: i64) -> Result<(), String> {
    let variables = std::env::vars_os().map(|(name, _)| name);
    let mut run = run_for(program, drive, folder, yes, variables);
    let begun = std::fs::create_dir_all(folder.path()).and_then(|()| run.spawn());
    begun
        .map(drop)
        .map_err(|error| format!("{} does not run: {error}", program.display()))
}

/// The program `program` as the resident of the state folder `state` that a command
/// starts by itself, with this process's variables, whose names are `variables`, but
/// those of the window.
fn host_apart(program: &Path, state: &Path, variables: impl Iterator<Item = OsString>) -> Command {
    let mut host = outside(program, state, variables);
    host.args(["host", "--apart"]);
    host
}

/// Starts `program`, a `rollway`, as the resident of the state folder `state`, whose
/// lines go to the file `log`, and does not wait for it.
pub fn begin_host(program: &Path, state: &Path, log: &Path) -> io::Result<()> {
    let variables = std::env::vars_os().map(|(name, _)| name);
    let mut host = host_apart(program, state, variables);
    let log = OpenOptions::new().create(true).append(true).open(log)?;
    let mut child = host.stderr(log).spawn()?;
    // As in `give_head`: one that ended stays in the table until it is waited for.
    std::thread::Builder::new().spawn(move || child.wait())?;
    Ok(())
}

/// Takes this process, which [`begin`] or [`begin_host`] started, into a session
/// of its own, so that neither a hangup nor a Ctrl-C of the terminal reaches it.
/// One that leads its process group already, as in a shell or from
/// [`give_head`], stays in its session, whose terminal signals its group for
/// neither.
pub fn leaves_the_terminal() {
    let _ = rustix::process::setsid();
}

#[cfg(test)]
mod tests {
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::commands::follow::world::{self, World};
    use crate::commands::follow::{follow_for_host, What};
    use crate::commands::support;
    use crate::drive::local;

    fn folder(kit: &Kit) -> Folder {
        Folder::of(kit.state(), &local())
    }

    /// One holder at a time, and the next once it is dropped.
    #[test]
    fn the_lock_has_one_holder() {
        kit::run(Setup::default(), |kit| async move {
            let folder = folder(&kit);
            assert!(!folder.is_held());
            assert!(!folder.path().exists(), "a look makes nothing");
            let held = folder.take().await.unwrap().unwrap();
            assert!(folder.is_held());
            let start = Instant::now();
            assert!(folder.take().await.unwrap().is_none());
            assert!(start.elapsed() >= TAKES_FOR);
            drop(held);
            assert!(!folder.is_held());
            assert!(folder.take().await.unwrap().is_some());
        });
    }

    /// The lock's last use: none before the first, its holder's end, and a
    /// run's last look where the holder died.
    #[test]
    fn the_locks_last_use() {
        kit::run(Setup::default(), |kit| async move {
            let folder = folder(&kit);
            assert_eq!(folder.last_held(), None);
            let long_ago = SystemTime::UNIX_EPOCH + Duration::from_secs(1_796_115_600);
            let ages = || {
                let lock = OpenOptions::new().write(true).open(folder.lock());
                lock.unwrap().set_modified(long_ago).unwrap();
                assert_eq!(folder.last_held(), Some(long_ago.into()));
            };
            let held = folder.take().await.unwrap().unwrap();
            assert!(folder.last_held().is_some());
            ages();
            assert!(folder.is_held());
            assert_eq!(
                folder.last_held(),
                Some(long_ago.into()),
                "a look is no use"
            );
            Lines::of(&folder).is_at_work();
            assert!(folder.last_held() > Some(long_ago.into()));
            assert!(folder.is_held(), "the holder keeps the lock");
            ages();
            drop(held);
            assert!(folder.last_held() > Some(long_ago.into()));
        });
    }

    /// A look shares the lock for a moment: a taker waits that out, and
    /// another look does not take it for a holder.
    #[test]
    fn the_lock_that_one_looks_at_is_taken() {
        kit::run(Setup::default(), |kit| async move {
            let folder = folder(&kit);
            drop(folder.take().await.unwrap());
            let look = File::open(folder.lock()).unwrap();
            look.try_lock_shared().unwrap();
            assert!(!folder.is_held());
            assert!(folder.try_take().unwrap().is_none());
            let ends = async {
                tokio::time::sleep(TRIES_EVERY * 3).await;
                look.unlock().unwrap();
            };
            let (taken, ()) = tokio::join!(folder.take(), ends);
            assert!(taken.unwrap().is_some());
        });
    }

    /// Two drives have two locks, neither of them where weir looks for a
    /// store.
    #[test]
    fn the_lock_is_a_drives_own() {
        kit::run(Setup::default(), |kit| async move {
            let ours = folder(&kit);
            let theirs = Folder::of(kit.state(), &DriveId::new("d1").unwrap());
            let _held = ours.take().await.unwrap().unwrap();
            assert!(theirs.take().await.unwrap().is_some());
            assert_eq!(ours.path(), kit.state().join("runs/rollway_local"));
            assert!(!kit.state().join("stores").exists());
        });
    }

    /// The run for a yes: its arguments, with the drive as the recipient of
    /// its places' ends, its folder, and the variables that it does not take
    /// from its starter, each that names the window among them.
    #[test]
    fn the_program_for_yes() {
        let folder = Folder::of(Path::new("/state/rollway"), &local());
        let window = [
            "FLUME_PLACE",
            "FLUME_RECIPIENT",
            "HERDR_PANE_ID",
            "TMUX",
            "ZELLIJ",
        ];
        let names = window.iter().chain(&["HOME", "PATH", "TMUX_TMPDIR"]);
        let names = names.map(OsString::from);
        let run = run_for(Path::new("/bin/rollway"), &local(), &folder, 9, names);
        assert_eq!(run.get_program(), "/bin/rollway");
        let arguments: Vec<_> = run.get_args().collect();
        let expected = [
            "--drive",
            "local",
            "run",
            "--follow",
            "--recipient",
            "local",
            "--for-yes",
            "9",
        ];
        assert_eq!(arguments, expected);
        let runs = Path::new("/state/rollway/runs/rollway_local");
        assert_eq!(run.get_current_dir(), Some(runs));
        let variables: Vec<_> = run.get_envs().collect();
        let removed = window.iter().chain(&["WEIR_RESIDENT_OWNER"]);
        let mut removed: Vec<_> = removed.map(|name| (name.as_ref(), None)).collect();
        removed.sort_unstable();
        assert_eq!(variables, removed);
    }

    /// The run that the resident starts: its arguments, its folder, and that it
    /// takes neither the variables of a window nor the owner.
    #[test]
    fn the_program_for_the_host() {
        let folder = Folder::of(Path::new("/state/rollway"), &local());
        let window = ["FLUME_PLACE", "FLUME_RECIPIENT", "HERDR_PANE_ID", "TMUX"];
        let names = window.iter().chain(&["HOME", "PATH"]).map(OsString::from);
        let run = run_for_host(Path::new("/bin/rollway"), &local(), &folder, names);
        assert_eq!(run.get_program(), "/bin/rollway");
        let arguments: Vec<_> = run.get_args().collect();
        let expected = [
            "--drive",
            "local",
            "run",
            "--follow",
            "--recipient",
            "local",
            "--for-host",
        ];
        assert_eq!(arguments, expected);
        let runs = Path::new("/state/rollway/runs/rollway_local");
        assert_eq!(run.get_current_dir(), Some(runs));
        let variables: Vec<_> = run.get_envs().collect();
        let removed = window.iter().chain(&["WEIR_RESIDENT_OWNER"]);
        let removed: Vec<_> = removed.map(|name| (name.as_ref(), None)).collect();
        assert_eq!(variables, removed);
    }

    /// A run for the host tries a lock that is held for a second, and ends with no
    /// pass and no line. Once it is free, it makes its passes under it.
    #[test]
    fn a_run_for_the_host_beside_another() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let world = World::default();
            host.run = Box::new(world.clone());
            let folder = folder(&kit);
            let held = folder.take().await.unwrap().unwrap();
            let start = Instant::now();
            let (mut screen, told) = world::screen(std::future::pending());
            let ended = follow_for_host(&mut host, Some("local"), &mut screen).await;
            let ended = ended.unwrap();
            assert_eq!(ended.json, json!({"done": false}));
            assert!(start.elapsed() >= TAKES_FOR);
            assert!(world.calls("launches").is_empty(), "it made a pass");
            assert!(!folder.lines().exists());

            drop(held);
            let ended = follow_for_host(&mut host, Some("local"), &mut screen).await;
            assert_eq!(ended.unwrap().json, json!({"done": true}));
            assert_eq!(world.calls("launches").len(), 1);
            assert!(told.lock().unwrap().is_empty());
            assert!(!folder.is_held());
        });
    }

    /// The process that gives a head gets the command of the drive, and leads
    /// its own process group from its start, before it runs a line of its own.
    /// The system says the group and `ps` does not: `ps` runs as root, and the
    /// sandbox of a sluice run on a Mac starts no such program. The process
    /// lives until its file is gone, so that it has a group to ask for.
    #[test]
    fn the_process_of_a_head_leads_its_own_group() {
        use std::os::unix::fs::PermissionsExt as _;
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("rollway");
        let script = "#!/bin/sh\necho $$ \"$@\" > new\nmv new said\n\
                      while [ -e said ]; do sleep 0.05; done\n";
        std::fs::write(&program, script).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        let heads = folder.path().join("heads");
        give_head(&program, &local(), &heads).unwrap();
        let ends = std::time::Instant::now() + Duration::from_secs(30);
        let said = loop {
            if let Ok(said) = std::fs::read_to_string(heads.join("said")) {
                break said;
            }
            assert!(std::time::Instant::now() < ends, "it says nothing");
            std::thread::sleep(Duration::from_millis(20));
        };
        let said: Vec<&str> = said.split_whitespace().collect();
        let process = rustix::process::Pid::from_raw(said[0].parse().unwrap());
        assert!(process.is_some(), "it names no process");
        assert_eq!(rustix::process::getpgid(process).ok(), process);
        assert_eq!(said[1..], ["--drive", "local", "give-head"]);
        std::fs::remove_file(heads.join("said")).unwrap();
    }

    fn read(yes: i64) -> Read {
        Read {
            count: 14,
            yes,
            store: "first".into(),
            at: "2026-12-11T09:00:00Z".into(),
        }
    }

    fn landed(unit: &str) -> Change {
        Change::of("acme/atlas", unit, What::Landed)
    }

    fn text(folder: &Folder) -> String {
        std::fs::read_to_string(folder.lines()).unwrap()
    }

    /// Each kind of line is read back as it was written, and what the places
    /// do is written where it changed.
    #[test]
    fn the_lines_of_each_kind() {
        kit::run(Setup::default(), |kit| async move {
            let folder = folder(&kit);
            let _held = folder.take().await.unwrap();
            let at =
                |seconds: i64| OffsetDateTime::from_unix_timestamp(1_796_115_600 + seconds).ok();
            let doing = [
                Doing {
                    unit: "first".into(),
                    stage: "code".into(),
                    began: at(0),
                    waits: None,
                },
                Doing {
                    unit: "second".into(),
                    stage: "verify".into(),
                    began: None,
                    waits: Some(OwnTask {
                        description: Some("run the suite".into()),
                        since: at(60),
                    }),
                },
            ];
            let record = landed("first");
            let value = record.answer().json;
            let (done, failed) = (json!({"done": true}), json!({"error": {"message": "why"}}));
            let mut lines = Lines::of(&folder);
            lines.read(&read(9));
            let now = Now {
                doing: doing.to_vec(),
                asks_you: 1,
                asks_an_agent: 2,
                on_hold: 3,
                idle_since: None,
            };
            let idle = Now {
                asks_you: 1,
                idle_since: at(90),
                ..Now::default()
            };
            let works = Works {
                at_work: 1,
                to_come: 2,
            };
            lines.opens(&works);
            lines.now(&now);
            lines.now(&now);
            lines.now(&idle);
            lines.write(&value);
            lines.write(&done);
            lines.write(&failed);
            assert_eq!(
                Reader::of(&folder).new_lines(),
                [
                    Line::Read(read(9)),
                    Line::Opens(works),
                    Line::Now(now),
                    Line::Now(idle),
                    Line::Record(Box::new(record), value),
                    Line::Last(done),
                    Line::Last(failed),
                ]
            );
            let does: Value = serde_json::from_str(text(&folder).lines().nth(2).unwrap()).unwrap();
            assert_eq!(
                does["doing"][1],
                json!({
                    "unit": "second", "stage": "verify", "began_at": null, "waits": true,
                    "since_at": "2026-12-01T09:01:00Z", "description": "run the suite",
                })
            );
        });
    }

    /// A record of fewer fields reads with none for each that is missing,
    /// one of an unknown `change` as unknown, and what is no object not at
    /// all.
    #[test]
    fn the_lines_of_another_version() {
        let of = |value: Value| Line::of(value.to_string().as_bytes());
        let sparse = json!({
            "change": "tasks", "unit": "first", "given": {"claims": ["a@1"]},
            "tasks": {"done": 1}, "moon": 3,
        });
        let Some(Line::Record(change, value)) = of(sparse.clone()) else {
            panic!("it is no record");
        };
        assert_eq!(value, sparse);
        assert_eq!((&*change.repository, change.stage), ("", None));
        let given = change.given.unwrap();
        assert_eq!((given.words, given.claims), (false, vec!["a@1".to_owned()]));
        assert_eq!(change.tasks.unwrap().total, 0);

        for value in [
            json!({"change": "eclipsed", "unit": "a"}),
            json!({"moon": 3}),
        ] {
            assert_eq!(of(value.clone()), Some(Line::Unknown(value)));
        }
        assert_eq!(
            of(json!({"read": {}, "moon": 3})),
            Some(Line::Read(Read::default()))
        );
        assert_eq!(of(json!([1])), None);
        assert_eq!(Line::of(b"{\"change\": \"lan"), None);
    }

    /// A line is read once it is whole, and a run goes on in a new line
    /// after one that died in the middle of its own.
    #[test]
    fn the_lines_after_half_a_line() {
        kit::run(Setup::default(), |kit| async move {
            let folder = folder(&kit);
            let _held = folder.take().await.unwrap();
            Lines::of(&folder).read(&read(9));
            let mut reader = Reader::of(&folder);
            assert_eq!(reader.new_lines().len(), 1);
            let mut file = OpenOptions::new()
                .append(true)
                .open(folder.lines())
                .unwrap();
            file.write_all(b"{\"done\": ").unwrap();
            assert_eq!(reader.new_lines(), []);
            assert!(folder.is_amid_a_run());

            let mut next = Lines::of(&folder);
            next.read(&read(9));
            next.write(&json!({"done": true}));
            let whole = [Line::Read(read(9)), Line::Last(json!({"done": true}))];
            assert_eq!(reader.new_lines(), whole);
            assert!(!folder.is_amid_a_run());
        });
    }

    /// A run with the same yes goes on in the file, and one with a newer yes
    /// writes a new one, which a reader goes on with after the rest of the
    /// old one.
    #[test]
    fn the_lines_since_one_yes() {
        kit::run(Setup::default(), |kit| async move {
            let folder = folder(&kit);
            let _held = folder.take().await.unwrap();
            assert_eq!(folder.last_read(), None);
            let mut reader = Reader::of(&folder);
            Lines::of(&folder).read(&read(9));
            assert_eq!(reader.new_lines().len(), 1);
            let mut again = Lines::of(&folder);
            again.read(&read(9));
            // A yes that a run reads on its way begins no file.
            again.read(&read(11));
            assert_eq!(text(&folder).lines().count(), 3);

            let mut newer = Lines::of(&folder);
            newer.read(&read(12));
            newer.write(&json!({"done": true}));
            assert_eq!(text(&folder).lines().count(), 2);
            let since = [read(9), read(11), read(12)].map(Line::Read);
            let last = Line::Last(json!({"done": true}));
            assert_eq!(reader.new_lines(), [&since[..], &[last]].concat());
            assert_eq!(folder.last_read(), Some(read(12)));

            let anew = Read {
                store: "anew".into(),
                ..read(2)
            };
            Lines::of(&folder).read(&anew);
            assert_eq!(text(&folder).lines().count(), 1);
            assert_eq!(folder.last_read(), Some(anew));
        });
    }

    /// A run for the host whose lines are kept, beside the file of one that ended:
    /// `then` is what comes once it has read the store and said something. Gives the
    /// lines that the file gained.
    async fn gained(kit: &Kit, then: impl AsyncFnOnce(&mut Lines)) -> Vec<Line> {
        let folder = folder(kit);
        let _held = folder.take().await.unwrap();
        let mut last = Lines::of(&folder);
        last.read(&read(9));
        last.ends(json!({"done": true}));
        let mut reader = Reader::of(&folder);
        reader.new_lines();
        let mut lines = Lines::kept(&folder);
        lines.read(&read(9));
        lines.write(&landed("first").answer().json);
        assert_eq!(reader.new_lines(), []);
        then(&mut lines).await;
        reader.new_lines()
    }

    /// What comes before the lines that a test adds.
    fn said_before() -> [Line; 2] {
        let record = landed("first");
        let value = record.answer().json;
        [Line::Read(read(9)), Line::Record(Box::new(record), value)]
    }

    /// Each moment that writes the lines writes them all, in their order, and the
    /// lines after it at once.
    #[test]
    fn kept_lines_are_written_at_the_first_reason() {
        kit::run(Setup::default(), |kit| async move {
            let before = said_before();
            let now = Now {
                asks_you: 1,
                ..Now::default()
            };
            let works = gained(&kit, async |lines| lines.now(&now)).await;
            assert_eq!(works, [&before[..], &[Line::Now(now.clone())]].concat());

            let yes = gained(&kit, async |lines| lines.read(&read(12))).await;
            assert_eq!(yes, [&before[..], &[Line::Read(read(12))]].concat());

            let failed = json!({"error": {"message": "why"}});
            let ends = gained(&kit, async |lines| lines.ends(failed.clone())).await;
            assert_eq!(ends, [&before[..], &[Line::Last(failed)]].concat());

            let late = gained(&kit, async |lines| {
                tokio::time::sleep(KEPT_FOR - Duration::from_secs(1)).await;
                lines.is_at_work();
                assert!(lines.kept.is_some());
                tokio::time::sleep(Duration::from_secs(1)).await;
                lines.is_at_work();
            });
            assert_eq!(late.await, before);
        });
    }

    /// What an earlier Rollway settled names no number of flume's and no work that was
    /// held back. Each of the two stands in the text only where there is one.
    #[test]
    fn a_settled_value_of_an_earlier_rollway() {
        let of = |held, flume| Settled {
            count: 3,
            store: "a".into(),
            held,
            flume,
        };
        for (settled, text) in [
            (of(false, 0), json!({"count": 3, "store": "a"})),
            (of(true, 0), json!({"count": 3, "store": "a", "held": true})),
            (of(false, 9), json!({"count": 3, "store": "a", "flume": 9})),
            (
                of(true, 9),
                json!({"count": 3, "store": "a", "held": true, "flume": 9}),
            ),
        ] {
            assert_eq!(serde_json::to_value(&settled).unwrap(), text);
            assert_eq!(serde_json::from_value::<Settled>(text).unwrap(), settled);
        }
    }

    /// The same end leaves the file alone, and so does a run that died with its
    /// lines kept. One that settled further on in the store has another end.
    #[test]
    fn kept_lines_of_the_same_end_are_not_written() {
        kit::run(Setup::default(), |kit| async move {
            let done = || json!({"done": true});
            assert_eq!(gained(&kit, async |lines| lines.ends(done())).await, []);
            assert_eq!(gained(&kit, async |_| ()).await, []);
            let settled = gained(&kit, async |lines| {
                lines.settles(Settled {
                    count: 14,
                    store: "first".into(),
                    held: false,
                    flume: 0,
                });
                lines.ends(done());
            });
            assert_eq!(settled.await.len(), 3);
        });
    }

    /// A file of an earlier version says nothing of work that was held back, and one of
    /// this version has the same text where there was none.
    #[test]
    fn a_settled_end_of_an_older_file() {
        kit::run(Setup::default(), |kit| async move {
            let folder = folder(&kit);
            let _held = folder.take().await.unwrap();
            let of = |held: bool| Settled {
                count: 14,
                store: "first".into(),
                held,
                flume: 0,
            };
            let old = json!({
                "done": true, "shown": {"settled": {"count": 14, "store": "first"}},
            });
            Lines::of(&folder).write(&old);
            assert_eq!(folder.settled(), Some(of(false)));
            let before = text(&folder);
            for held in [false, true] {
                let mut lines = Lines::of(&folder);
                lines.settles(of(held));
                lines.ends(json!({"done": true}));
                assert_eq!(folder.settled(), Some(of(held)));
            }
            let text = text(&folder);
            let lines: Vec<&str> = text.lines().collect();
            assert_eq!(format!("{}\n", lines[1]), before);
            assert!(lines[2].contains(r#""held":true"#), "{}", lines[2]);
        });
    }

    /// A yes that no run has read begins a new file at once.
    #[test]
    fn kept_lines_begin_a_file_with_a_new_yes() {
        kit::run(Setup::default(), |kit| async move {
            let folder = folder(&kit);
            let _held = folder.take().await.unwrap();
            Lines::of(&folder).read(&read(9));
            Lines::kept(&folder).read(&read(12));
            assert_eq!(text(&folder).lines().count(), 1);
            assert_eq!(folder.last_read(), Some(read(12)));
        });
    }
}

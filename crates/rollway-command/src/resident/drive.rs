//! One drive of `rollway host`: a look at what is due there, once each minute, and the
//! drive's run as a child of the resident where something is due and nothing runs it.
//! Each drive is a task of its own, so what fails or hangs in one holds no other.
//!
//! A look asks whether new work may start in the drive, since a drive that joins a
//! cloud finishes its work under way alone. It then reads Rollway's store, and opens it
//! only where its log or that answer changed since the last look. The one other tool
//! that it waits on is timber, for the drive's ledger, and the stop of the resident ends
//! that wait (no-wait-on-another-tool-holds-a-resident-past-its-bounds).

use std::fs::Metadata;
use std::future::pending;
use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use rollway_rules::pace::{next_start, Ended as Stood, SOON};
use rollway_rules::{for_a_run, NewWork};
use time::OffsetDateTime;
use tokio::sync::watch;
use tokio::time::{sleep_until, Instant};
use tokio_util::sync::CancellationToken;
use weir_bounded::{Halt, Stopped};
use weir_resident::children::{Call, Ended, Run};
use weir_resident::store::DriveId;
use weir_resident::tasks::Tasks;

use super::log::Log;
use super::note::Note;
use crate::background::{run_for_host, Settled, Yes};
use crate::new_work::AskNewWork;
use crate::store::drive_store::Clock;
use crate::store::DriveStore;

/// How long after one look the next one comes.
pub const EVERY: Duration = Duration::from_secs(60);

/// How long a run may stand: weir's child call wants a limit. One that is ended there
/// is started again at the next look, and loses nothing.
const RUNS_FOR: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// The store of a drive for one call of the resident, whose waits end at the halt.
pub type Stores = Arc<dyn Fn(&DriveId, &Halt) -> DriveStore + Send + Sync>;

/// What the resident works with on each drive.
#[derive(Clone)]
pub struct Hosting {
    /// Flume's configuration folder, which holds the computer's `host.toml` files.
    pub configuration: PathBuf,
    pub stores: Stores,
    /// What says whether new work may start in a drive.
    pub new_work: AskNewWork,
    /// What starts each run, as a child of the resident.
    pub runs: Arc<dyn Run>,
    /// The program of each run: this one.
    pub program: PathBuf,
    pub tasks: Tasks,
    pub log: Arc<Log>,
    /// The system's clock, for each moment that a person reads. Weir's own stands
    /// still while the computer sleeps, as the waits here do.
    pub clock: Clock,
}

/// What a look found.
#[derive(Debug, PartialEq, Eq)]
enum Look {
    /// Nothing is due, or the drive is none that the resident runs.
    Rests,
    /// Something makes passes over the drive.
    Held,
    /// Something is due and nothing runs it, with the store's newest yes.
    Due(Yes),
}

/// The file of a store's log as it stood.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Stamp {
    inode: u64,
    size: u64,
    changed: (i64, i64),
}

impl Stamp {
    fn of(file: &Path) -> Option<Stamp> {
        let of = |file: Metadata| Stamp {
            inode: file.ino(),
            size: file.size(),
            changed: (file.mtime(), file.mtime_nsec()),
        };
        std::fs::metadata(file).ok().map(of)
    }
}

/// What the last look that opened the store read there.
#[derive(Clone, Debug)]
struct Found {
    /// The log's file before the opening, so an event that is written right after the
    /// read is seen at the next look.
    stamp: Option<Stamp>,
    /// What was said of new work at the read, by which `has_work` holds.
    new_work: NewWork,
    has_work: bool,
    count: u64,
    yes: Yes,
}

/// What the resident knows of one drive, in its memory alone: a new start of it tries
/// at once.
#[derive(Default)]
struct Known {
    found: Option<Found>,
    /// Whether new work might start at the last look, or none before the first.
    may_start: Option<bool>,
    /// The runs that ended soon, one after the other.
    ends: Vec<Stood>,
    /// Before when no run is started, or none where the next look can start one.
    starts_from: Option<Instant>,
    /// The store's newest yes at the last start.
    yes: Option<Yes>,
    /// Why no run is started, since when, and when one is; none while runs go well.
    held_back: Option<Note>,
    /// The note that the commands read, where this resident has kept one or none.
    noted: Option<Option<Note>>,
}

impl Known {
    /// Forgets the runs that ended soon.
    fn is_well(&mut self) {
        self.ends.clear();
        self.starts_from = None;
        self.held_back = None;
    }

    /// Takes it that new work may start by `new_work`, or may not. Where that changed
    /// since the last read of the store, what is due did too, so nothing waits for the
    /// runs that ended soon before.
    fn hears(&mut self, new_work: &NewWork) {
        let may_start = *new_work == NewWork::Starts;
        if self.may_start.replace(may_start) == Some(!may_start) {
            self.is_well();
        }
    }

    /// Whether a run can start now for what is due with the newest yes `yes`.
    fn can_start(&mut self, yes: &Yes) -> bool {
        if self.yes.as_ref().is_some_and(|last| last != yes) {
            self.is_well();
        }
        self.waits_until().is_none()
    }

    /// Until when no run is started, or none where one can start now.
    fn waits_until(&self) -> Option<Instant> {
        self.starts_from.filter(|from| *from > Instant::now())
    }

    /// Counts a run that stood for `stood` until `ended` and left something due, with
    /// the store's newest yes `yes` where it was read since.
    fn ended(&mut self, stood: Duration, ended: Instant, yes: Option<&Yes>) {
        self.ends.push(Stood {
            stood,
            is_settled: false,
            has_new_yes: yes.is_some_and(|yes| Some(yes) != self.yes.as_ref()),
        });
        let wait = next_start(&self.ends);
        if wait.is_zero() {
            self.is_well();
        } else {
            self.starts_from = Some(ended + wait);
        }
    }

    /// Notes that the last run ended soon for the reason `why`: `begun` is its start,
    /// and `ended` its end.
    fn notes(&mut self, begun: OffsetDateTime, ended: OffsetDateTime, why: &str) {
        let wait = next_start(&self.ends);
        if wait.is_zero() {
            return;
        }
        let mut note = Note::of(begun, why, Some(ended + wait));
        // Since the first of them, which the note before this one names.
        if let Some(first) = self.held_back.take().filter(|_| self.ends.len() > 1) {
            note.since_at = first.since_at;
        }
        self.held_back = Some(note);
    }
}

impl Hosting {
    /// Keeps `drive` until `quit`: looks at it at once and then each minute, and
    /// starts its run where something is due. It starts none while `unread` names a
    /// `host.toml` of the computer that does not read, since that one can attach the
    /// drive to a cloud, which leads its work. A run that is at work at `quit` goes on
    /// to its end, unless the resident stops.
    pub async fn keep(
        self,
        drive: DriveId,
        mut unread: watch::Receiver<Vec<String>>,
        quit: CancellationToken,
    ) {
        let mut known = Known::default();
        let mut unread_since = None;
        loop {
            let mut next = Instant::now() + EVERY;
            let files = unread.borrow_and_update().join("; ");
            let note = if files.is_empty() {
                unread_since = None;
                if self.looks(&drive, &mut known).await {
                    next = Instant::now() + EVERY;
                }
                known.held_back.clone()
            } else {
                let since = *unread_since.get_or_insert_with(|| (self.clock)());
                Some(Note::of(since, &files, None))
            };
            self.note(&drive, &mut known, note).await;
            let next = known.waits_until().map_or(next, |from| from.min(next));
            tokio::select! {
                biased;
                () = quit.cancelled() => return,
                () = changed(&mut unread) => {}
                () = sleep_until(next) => {}
            }
        }
    }

    /// Looks once at `drive`, and runs it to the end of the run where something is due
    /// and no wait stands. Gives whether a run was started.
    async fn looks(&self, drive: &DriveId, known: &mut Known) -> bool {
        match self.look(drive, known).await {
            Some(Look::Due(yes)) if known.can_start(&yes) => {
                // A file can have changed since the reading of the last minute.
                if !self.listed().await.1.is_empty() || self.tasks.token().is_cancelled() {
                    return false;
                }
                known.yes = Some(yes);
                self.run(drive, known).await;
                true
            }
            Some(Look::Rests) => {
                self.rests(drive, known);
                false
            }
            _ => false,
        }
    }

    /// Keeps `note` for the commands that read `drive`, where it is another than the
    /// last. A drive that the resident does not run, or that has no store, gets none.
    async fn note(&self, drive: &DriveId, known: &mut Known, note: Option<Note>) {
        if self.tasks.token().is_cancelled() || known.noted.as_ref() == Some(&note) {
            return;
        }
        let (stores, of, new) = (self.stores.clone(), drive.clone(), note.clone());
        let kept = self.tasks.core_caught(move |halt| {
            let store = stores(&of, halt);
            if store.syncing().is_some() || !store.is_there() {
                return Ok(false);
            }
            let kept = Note::keep(&store.run()?, new.as_ref());
            kept.map(|()| true).map_err(|error| error.to_string())
        });
        let kept = kept.await.unwrap_or_else(|why| Err(why.to_string()));
        if kept == Ok(true) {
            known.noted = Some(note);
        }
        let failures: Vec<String> = kept.err().into_iter().collect();
        let what = format!("{}: its note for the commands", of_drive(drive));
        self.log.fails(&what, &failures);
    }

    /// Takes it that nothing is due on `drive`.
    fn rests(&self, drive: &DriveId, known: &mut Known) {
        known.is_well();
        self.log.fails(&of_run(drive), &[]);
    }

    /// What is due on `drive`, or none where its store does not read, which the log
    /// then says.
    async fn look(&self, drive: &DriveId, known: &mut Known) -> Option<Look> {
        let (stores, of) = (self.stores.clone(), drive.clone());
        let new_work = self.new_work.clone();
        let mut found = known.found.take();
        let looked = self.tasks.core_caught(move |halt| {
            let store = stores(&of, halt);
            // The broker of a drive with the cloud starts its work.
            let new_work = match store.syncing() {
                Some(_) => NewWork::Starts,
                None => new_work(&of),
            };
            let looked = look_at(&store, halt, &new_work, &mut found);
            (looked, found, new_work)
        });
        let looked = match looked.await {
            Ok((looked, found, new_work)) => {
                known.found = found;
                known.hears(&new_work);
                looked
            }
            Err(panicked) => Err(panicked.to_string()),
        };
        // What a stop cut off is no failure of the drive.
        if self.tasks.token().is_cancelled() {
            return None;
        }
        let failures = looked.as_ref().err().cloned();
        let failures: Vec<String> = failures.into_iter().collect();
        self.log.fails(&of_drive(drive), &failures);
        looked.ok()
    }

    /// Runs `drive` as a child of the resident until the run ends, and counts how it
    /// ended.
    async fn run(&self, drive: &DriveId, known: &mut Known) {
        let (begun, begun_at) = (Instant::now(), (self.clock)());
        let ended = self.child(drive).await;
        let (end, end_at) = (Instant::now(), (self.clock)());
        if self.tasks.token().is_cancelled() {
            return;
        }
        let stood = end - begun;
        match self.look(drive, known).await {
            Some(Look::Rests) => self.rests(drive, known),
            Some(Look::Held) => {}
            // It found the lock held by another, which is over by now.
            Some(Look::Due(_)) if ended.is_ok() && stood < SOON => {}
            looked => {
                let yes = match &looked {
                    Some(Look::Due(yes)) => Some(yes),
                    _ => None,
                };
                known.ended(stood, end, yes);
                let why = ended.err();
                let words = why.as_deref().unwrap_or("Rollway's store does not read");
                known.notes(begun_at, end_at, words);
                let why: Vec<String> = why.into_iter().collect();
                self.log.fails(&of_run(drive), &why);
            }
        }
    }

    /// Runs the drive's run to its end, or says how it failed.
    async fn child(&self, drive: &DriveId) -> Result<(), String> {
        let (stores, of) = (self.stores.clone(), drive.clone());
        let (runs, program) = (self.runs.clone(), self.program.clone());
        let ended = self.tasks.core_caught(move |halt| {
            let folder = stores(&of, halt).run()?;
            std::fs::create_dir_all(folder.path())
                .map_err(|error| format!("{}: {error}", folder.path().display()))?;
            let variables = std::env::vars_os().map(|(name, _)| name);
            let command = run_for_host(&program, &of, &folder, variables);
            runs.output(Call::new("run", command, RUNS_FOR), halt)
                .map_err(|error: io::Error| format!("it did not start: {error}"))
        });
        match ended.await {
            Ok(Ok(ended)) => how_it_ended(&ended).map_or(Ok(()), Err),
            Ok(Err(why)) => Err(why),
            Err(panicked) => Err(format!("it did not start: {panicked}")),
        }
    }
}

/// Returns once the files that do not read changed. Never where nothing says so any
/// more.
async fn changed(unread: &mut watch::Receiver<Vec<String>>) {
    if unread.changed().await.is_err() {
        pending::<()>().await;
    }
}

/// The drive in the log.
fn of_drive(drive: &DriveId) -> String {
    format!("the drive {}", drive.as_str())
}

/// The drive's run in the log.
fn of_run(drive: &DriveId) -> String {
    format!("{}: its run ended early", of_drive(drive))
}

/// Why the run that `ended` so did not end well, or none where it did: the last line
/// of its standard error, else how it ended.
fn how_it_ended(ended: &Ended) -> Option<String> {
    let status = ended.status;
    if ended.stopped.is_none() && status.is_some_and(|status| status.success()) {
        return None;
    }
    if ended.stopped == Some(Stopped::AtLimit) {
        let days = RUNS_FOR.as_secs() / (24 * 60 * 60);
        return Some(format!("it was ended at its limit of {days} days"));
    }
    let errors = String::from_utf8_lossy(&ended.stderr);
    let mut lines = errors.lines().rev().map(str::trim);
    if let Some(last) = lines.find(|line| !line.is_empty()) {
        return Some(last.to_owned());
    }
    let signal = status.and_then(|status| status.signal());
    let code = status.and_then(|status| status.code());
    Some(match (signal, code) {
        (Some(signal), _) => format!("it was ended by signal {signal}"),
        (None, Some(code)) => format!("it ended with exit {code} and no words"),
        (None, None) => "nobody knows how it ended".to_owned(),
    })
}

/// Looks at the drive of `store`, whose waits end at `halt`, where `new_work` says
/// whether new work may start there. `found` is what the last opening read, and what this
/// one reads where the log or that answer changed since.
fn look_at(
    store: &DriveStore,
    halt: &Halt,
    new_work: &NewWork,
    found: &mut Option<Found>,
) -> Result<Look, String> {
    if store.syncing().is_some() {
        return Ok(Look::Rests);
    }
    let folder = store.run()?;
    if folder.is_held() {
        return Ok(Look::Held);
    }
    if !store.is_there() {
        return Ok(Look::Rests);
    }
    let stamp = store.log_file().as_deref().and_then(Stamp::of);
    let is_known = |found: &Found| {
        found.stamp.is_some() && found.stamp == stamp && found.new_work == *new_work
    };
    let found = match found.take().filter(is_known) {
        Some(known) => found.insert(known),
        None => found.insert(read(store, halt, new_work, stamp)?),
    };
    let settled = Settled {
        count: found.count,
        store: found.yes.store.clone(),
        held: *new_work != NewWork::Starts,
    };
    if !found.has_work || folder.settled() == Some(settled) {
        return Ok(Look::Rests);
    }
    Ok(Look::Due(found.yes.clone()))
}

/// Opens `store` on a runtime of its own, as a command does, and reads what a run
/// would take further by `new_work`, with the log as it stood before, `stamp`.
fn read(
    store: &DriveStore,
    halt: &Halt,
    new_work: &NewWork,
    stamp: Option<Stamp>,
) -> Result<Found, String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("no runtime starts: {error}"))?;
    let reading = store.reading(|reading| {
        let mut standing = reading.standing()?;
        standing.new_work = new_work.clone();
        let places = reading.runs()?.places(&standing);
        Ok(Found {
            stamp,
            new_work: new_work.clone(),
            has_work: for_a_run(&standing, &places).is_any(),
            count: reading.count()?,
            yes: Yes {
                number: reading.newest_yes()?,
                store: reading.first()?,
            },
        })
    });
    runtime.block_on(async {
        tokio::select! {
            biased;
            () = halt.wait() => Err("the resident stops".to_owned()),
            found = reading => found,
        }
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use std::io::Write;
    use std::process::ExitStatus;
    use std::sync::Mutex;

    use serde_json::json;
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::background::Line;
    use crate::commands::follow::world::{screen, works, Step, World};
    use crate::commands::follow::{follow, follow_for, follow_for_host};
    use crate::commands::support::{self, approved, id, made_bolt, no_bolt, unit};
    use crate::commands::{refusal_line, Host, Outcome};
    use crate::drive::local;
    use crate::ledger::given::Given;
    use crate::programs::HaltedBy;
    use crate::store::open::tests::build;
    use crate::timber::OnHost;

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const C: &str = "cccccccccccccccccccccccccccccccccccccccc";

    /// A log that a test reads.
    #[derive(Clone, Default)]
    pub(crate) struct Kept(Arc<Mutex<Vec<u8>>>);

    impl Kept {
        /// Each line, without its time and the resident's name.
        pub(crate) fn lines(&self) -> Vec<String> {
            let kept = String::from_utf8(self.0.lock().unwrap().clone()).unwrap();
            let words = |line: &str| line.split_once("rollway host: ").unwrap().1.to_owned();
            kept.lines().map(words).collect()
        }
    }

    impl Write for Kept {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// What a made-up run does.
    type Does = Arc<dyn Fn(&Runs, &DriveId) -> io::Result<Ended> + Send + Sync>;

    /// The made-up child of the resident: a run in this process, or what a test has it
    /// do.
    #[derive(Clone)]
    pub(crate) struct Runs {
        pub(crate) world: World,
        stores: Stores,
        does: Does,
        /// What says whether new work may start, to the resident and to each run.
        new_work: AskNewWork,
        /// The drive of each run that was started, and when.
        starts: Arc<Mutex<Vec<(String, Instant)>>>,
    }

    impl Runs {
        /// Runs of the kit's drives that go on as a run for the host does, on the flume
        /// `world`.
        pub(crate) fn of(kit: &Kit, world: &World) -> Runs {
            Runs {
                world: world.clone(),
                stores: stores(kit),
                does: Arc::new(Runs::follows),
                new_work: Arc::new(|_| NewWork::Starts),
                starts: Arc::default(),
            }
        }

        /// Follows the plan of `drive` as a run for the host does.
        pub(crate) fn follows(&self, drive: &DriveId) -> io::Result<Ended> {
            Ok(self.on(drive, async |mut host| {
                let (mut screen, _) = screen(pending());
                ended(&follow_for_host(&mut host, None, &mut screen).await)
            }))
        }

        /// The same runs, each of which does what `does` does.
        pub(crate) fn doing(
            self,
            does: impl Fn(&Runs, &DriveId) -> io::Result<Ended> + Send + Sync + 'static,
        ) -> Runs {
            Runs {
                does: Arc::new(does),
                ..self
            }
        }

        /// The same runs on drives of which `new_work` says whether new work may start.
        pub(crate) fn asking(self, new_work: AskNewWork) -> Runs {
            Runs { new_work, ..self }
        }

        /// The same, by the value that this gives, which begins as `first`.
        fn saying(self, first: NewWork) -> (Runs, Arc<Mutex<NewWork>>) {
            let says = Arc::new(Mutex::new(first));
            let said = Arc::clone(&says);
            let runs = self.asking(Arc::new(move |_| said.lock().unwrap().clone()));
            (runs, says)
        }

        /// Has `act` act on the store of `drive` on a runtime of its own, whose paused
        /// clock leaves the kit's alone.
        fn on<T>(&self, drive: &DriveId, act: impl AsyncFnOnce(Host) -> T) -> T {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .start_paused(true)
                .build()
                .unwrap();
            let store = (self.stores)(drive, &Halt::default());
            let mut host = support::host_of(store, "");
            host.run = Box::new(self.world.clone());
            host.new_work = self.new_work.clone();
            // One that never ends fails at once, on its own clock.
            let day = Duration::from_secs(86_400);
            let acts = async { tokio::time::timeout(day, act(host)).await };
            runtime.block_on(acts).expect("it ends within a day")
        }

        /// The drive of each run that was started.
        pub(crate) fn drives(&self) -> Vec<String> {
            let starts = self.starts.lock().unwrap();
            starts.iter().map(|(drive, _)| drive.clone()).collect()
        }

        /// How long after the first run each was started, in seconds.
        fn seconds(&self) -> Vec<u64> {
            let starts = self.starts.lock().unwrap();
            let first = starts[0].1;
            let since = starts.iter().map(|(_, at)| (*at - first).as_secs());
            since.collect()
        }
    }

    impl Run for Runs {
        fn output(&self, call: Call, halt: &Halt) -> io::Result<Ended> {
            if halt.halted() {
                return Ok(of_status(9, ""));
            }
            let arguments = call.command().get_args();
            let arguments: Vec<_> = arguments.map(|each| each.to_str().unwrap()).collect();
            let [_, drive, "run", "--follow", _, recipient, "--for-host"] = arguments[..] else {
                panic!("{arguments:?}");
            };
            assert_eq!(drive, recipient);
            let start = (drive.to_owned(), Instant::now());
            self.starts.lock().unwrap().push(start);
            (self.does)(self, &DriveId::new(drive).unwrap())
        }
    }

    /// A child that ended with the raw status `status` and the last words `errors`.
    pub(crate) fn of_status(status: i32, errors: &str) -> Ended {
        Ended {
            status: Some(ExitStatus::from_raw(status)),
            stopped: None,
            stdout: Vec::new(),
            stderr: errors.as_bytes().to_vec(),
            stdout_cut: false,
            stderr_cut: false,
        }
    }

    /// The raw status of an exit with 1.
    pub(crate) const FAILED: i32 = 1 << 8;

    /// How the program ends with `outcome`.
    fn ended(outcome: &Outcome) -> Ended {
        let status = if outcome.is_ok() { 0 } else { FAILED };
        of_status(status, &refusal_line(outcome))
    }

    /// Each drive's store in the kit's folders.
    pub(crate) fn stores(kit: &Kit) -> Stores {
        let (data, state) = (kit.data().to_path_buf(), kit.state().to_path_buf());
        Arc::new(move |drive, _| {
            let folders = (Some(data.clone()), Some(state.clone()));
            DriveStore::new(folders.0, folders.1, drive.clone(), None, build())
                .by_ledger(Arc::new(Given::members()))
        })
    }

    /// The resident's parts in the kit's folders, with `runs` in the place of its
    /// children and `kept` as its log.
    pub(crate) fn hosting(kit: &Kit, runs: &Runs, kept: &Kept) -> Hosting {
        let clock = kit.clock();
        let clock: Clock = Arc::new(move || clock.now());
        Hosting {
            configuration: kit.state().join("config"),
            stores: stores(kit),
            new_work: runs.new_work.clone(),
            runs: Arc::new(runs.clone()),
            program: PathBuf::from("rollway"),
            tasks: kit.tasks().clone(),
            log: Arc::new(Log::new(Box::new(kept.clone()), clock.clone())),
            clock,
        }
    }

    /// Keeps the kit's drive for `minutes`, with each `host.toml` read, and gives the
    /// log.
    async fn kept_for(kit: &Kit, runs: &Runs, minutes: u64) -> Kept {
        let kept = Kept::default();
        let (_reads, unread) = watch::channel(Vec::new());
        let keeps = hosting(kit, runs, &kept).keep(local(), unread, CancellationToken::new());
        let minutes = Duration::from_secs(minutes * 60 + 1);
        assert!(tokio::time::timeout(minutes, keeps).await.is_err());
        kept
    }

    fn host(kit: &Kit, world: &World) -> Host {
        let mut host = support::host(kit, "");
        host.run = Box::new(world.clone());
        host
    }

    /// The bolt `the-bolt` with `first`, and `second` which waits for it.
    async fn two_units(host: &Host) {
        let (bolt, first, second) = (id(0xb1), id(0xc1), id(0xc2));
        let units = [
            unit(&first, Some(&bolt), "first", &[]),
            unit(&second, Some(&bolt), "second", &[&first]),
        ];
        approved(host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
    }

    async fn is_manual(host: &Host) {
        let (by, at) = (support::PLACE, support::AT);
        let policy = json!({"bolt": id(0xb1), "policy": "manual", "by": by, "at": at});
        support::write(host, "v1.BoltPolicySet", policy).await;
    }

    /// The approval of a commit at which the bolt's branch stands no more once
    /// `second` has landed.
    async fn approves_an_older_head(host: &Host) {
        let yes = json!({
            "bolt": id(0xb1), "artifact": A, "approver": "mbr-ada", "at": support::AT,
        });
        let yes = support::approval_of(host, yes, &support::a_key()).await;
        support::write(host, "v1.BoltApproved", yes).await;
    }

    /// Follows the plan to its end, and takes the run's file away, so that the store
    /// alone says what is left.
    async fn followed(host: &mut Host) -> Outcome {
        let (mut screen, _) = screen(pending());
        let outcome = follow(host, None, &mut screen).await;
        let lines = host.store.run().unwrap().path().join("lines.jsonl");
        std::fs::remove_file(lines).unwrap();
        outcome
    }

    /// Has each later opening of the store fail, with its log as it stood. A file that
    /// the user can't read still says when it changed.
    fn opens_no_more(host: &Host) {
        use std::os::unix::fs::PermissionsExt as _;
        let log = host.store.log_file().unwrap();
        std::fs::set_permissions(log, std::fs::Permissions::from_mode(0o000)).unwrap();
    }

    /// Looks ten times at the kit's drive, whose store can be opened at the first look
    /// alone, and gives the runs that were started and the log.
    async fn ten_looks(kit: &Kit, world: &World) -> (Vec<String>, Vec<String>) {
        ten_looks_of(kit, Runs::of(kit, world)).await
    }

    /// The same, where each run is one of `runs`.
    async fn ten_looks_of(kit: &Kit, runs: Runs) -> (Vec<String>, Vec<String>) {
        let kept = Kept::default();
        let hosting = hosting(kit, &runs, &kept);
        let mut known = Known::default();
        hosting.looks(&local(), &mut known).await;
        opens_no_more(&host(kit, &runs.world));
        for _ in 1..10 {
            hosting.looks(&local(), &mut known).await;
        }
        (runs.drives(), kept.lines())
    }

    const NOTHING: (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());

    /// A unit has landed, the next one has its turn, and the run is killed: the
    /// resident starts one run, which takes the plan to its end, and flume holds one
    /// launch of each.
    #[test]
    fn a_run_that_was_killed() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            let mut killed = host(&kit, &world);
            two_units(&killed).await;
            world.goes("change--first", &[works(1), Step::Lands(A)]);
            world.goes("change--second", &[works(1), works(1), Step::Lands(B)]);
            world.goes("bolt--the-bolt", &[Step::Lands(C)]);
            let (mut quiet, told) = screen(pending());
            let has_landed = async {
                while !support::records(&told.lock().unwrap()).contains("landed    first") {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            };
            tokio::select! {
                outcome = follow(&mut killed, None, &mut quiet) => panic!("{outcome:?}"),
                () = has_landed => {}
            }
            let folder = killed.store.run().unwrap();
            assert!(!folder.is_held() && folder.is_amid_a_run());

            let runs = Runs::of(&kit, &world);
            let kept = kept_for(&kit, &runs, 10).await;
            assert_eq!(runs.drives(), ["local"]);
            let launched = world.launched();
            assert_eq!(
                launched,
                ["bolt--the-bolt", "change--first", "change--second"]
            );
            assert!(!folder.is_amid_a_run());
            assert_eq!(kept.lines(), Vec::<String>::new());
        });
    }

    /// The approval of the unit `tidy`, or of `later`, whose run works for a while.
    async fn says_yes(host: &Host, world: &World, name: &str) -> i64 {
        let (proposal, unit) = match name {
            "tidy" => (id(0xa1), id(0xc1)),
            _ => (id(0xa2), id(0xc2)),
        };
        let steps = [works(1), works(1), works(1), Step::Lands(A)];
        world.goes(&format!("chore--{name}"), &steps);
        approved(host, proposal, &[], &[no_bolt(&unit, name)]).await;
        let read = host.store.reading(|reading| reading.newest_yes());
        read.await.unwrap()
    }

    /// A yes at the moment at which the resident starts a run, in both orders: the
    /// lock lets one of the two make passes, the other makes none, and flume holds one
    /// launch of each unit.
    #[test]
    fn a_yes_at_the_moment_of_a_look() {
        for is_first in [true, false] {
            kit::run(Setup::default(), move |kit| async move {
                let world = World::default();
                says_yes(&host(&kit, &world), &world, "tidy").await;
                let runs = Runs::of(&kit, &world).doing(move |runs, drive| {
                    let mut yes_of = support::host_of((runs.stores)(drive, &Halt::default()), "");
                    yes_of.run = Box::new(runs.world.clone());
                    let ended = runs.on(drive, async |mut host| {
                        let (mut quiet, _) = screen(pending());
                        let (mut beside, _) = screen(pending());
                        let second = Duration::from_secs(1);
                        let for_host = async {
                            if is_first {
                                tokio::time::sleep(second).await;
                            }
                            follow_for_host(&mut host, None, &mut quiet).await
                        };
                        let for_yes = async {
                            let yes = if is_first {
                                let read = yes_of.store.reading(|reading| reading.newest_yes());
                                read.await.unwrap()
                            } else {
                                tokio::time::sleep(second).await;
                                says_yes(&yes_of, &runs.world, "later").await
                            };
                            follow_for(&mut yes_of, None, yes, &mut beside).await
                        };
                        let (for_host, for_yes) = tokio::join!(for_host, for_yes);
                        let done =
                            |outcome: &Outcome| outcome.as_ref().unwrap().json["done"].clone();
                        assert_eq!(done(&for_host), json!(!is_first));
                        assert_eq!(done(&for_yes), json!(is_first));
                        ended(&for_host)
                    });
                    Ok(ended)
                });
                let kept = kept_for(&kit, &runs, 5).await;
                let expected: &[&str] = if is_first {
                    &["chore--tidy"]
                } else {
                    &["chore--tidy", "chore--later"]
                };
                assert_eq!(world.launched(), expected);
                assert_eq!(runs.drives().len(), 1);
                assert_eq!(kept.lines(), Vec::<String>::new());
            });
        }
    }

    #[test]
    fn a_run_at_work_at_each_look() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            let host = host(&kit, &world);
            says_yes(&host, &world, "tidy").await;
            let _held = host.store.run().unwrap().take().await.unwrap();
            let runs = Runs::of(&kit, &world);
            kept_for(&kit, &runs, 10).await;
            assert_eq!(runs.drives(), Vec::<String>::new());
        });
    }

    /// Ten looks at a manual bolt that nobody approved, at a unit that came back and
    /// at a plan that is done: no process, and one opening of the store.
    #[test]
    fn ten_looks_at_what_waits_for_the_person() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            let mut host = host(&kit, &world);
            two_units(&host).await;
            is_manual(&host).await;
            world.goes("change--first", &[Step::Lands(A)]);
            world.goes("change--second", &[Step::Lands(B)]);
            followed(&mut host).await.unwrap_err();
            assert_eq!(ten_looks(&kit, &world).await, NOTHING);
        });
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            let mut host = host(&kit, &world);
            two_units(&host).await;
            world.goes("change--first", &[works(1), Step::Drops]);
            followed(&mut host).await.unwrap_err();
            assert_eq!(ten_looks(&kit, &world).await, NOTHING);
        });
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            let mut host = host(&kit, &world);
            says_yes(&host, &world, "tidy").await;
            followed(&mut host).await.unwrap();
            assert_eq!(ten_looks(&kit, &world).await, NOTHING);
        });
    }

    /// The approval of a commit that the bolt's branch has left counts as due until a
    /// run has judged it: one run in ten looks, and one more for a new event.
    #[test]
    fn an_approval_of_an_older_head() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            let mut host = host(&kit, &world);
            two_units(&host).await;
            is_manual(&host).await;
            approves_an_older_head(&host).await;
            world.goes("change--first", &[Step::Lands(A)]);
            world.goes("change--second", &[Step::Lands(B)]);
            followed(&mut host).await.unwrap_err();

            let runs = Runs::of(&kit, &world);
            let kept = kept_for(&kit, &runs, 10).await;
            assert_eq!(runs.drives(), ["local"]);
            assert_eq!(kept.lines(), Vec::<String>::new());
            let last = crate::background::Reader::of(&host.store.run().unwrap()).new_lines();
            let Some(Line::Last(last)) = last.last() else {
                panic!("{last:?}");
            };
            assert!(last.to_string().contains("--artifact"), "{last}");

            approves_an_older_head(&host).await;
            kept_for(&kit, &runs, 10).await;
            assert_eq!(runs.drives().len(), 2);
        });
    }

    /// Each run dies at once: the waits from its end grow to 10 minutes and stay, and
    /// the log has one line. A new yes has the next look start one, and the wait after
    /// that one is a minute again.
    #[test]
    fn a_run_that_dies_at_its_start() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            let host = host(&kit, &world);
            says_yes(&host, &world, "tidy").await;
            let dies = |_: &Runs, _: &DriveId| Ok(of_status(FAILED, "a warning\nno flume\n\n"));
            let runs = Runs::of(&kit, &world).doing(dies);
            let kept = Kept::default();
            let (_reads, unread) = watch::channel(Vec::new());
            let quit = CancellationToken::new();
            let keeps = hosting(&kit, &runs, &kept).keep(local(), unread, quit.clone());
            let keeps = kit.tasks().spawn(|_| keeps);
            tokio::time::sleep(Duration::from_secs(60 * 60)).await;
            let hour = [0, 60, 180, 420, 900, 1500, 2100, 2700, 3300];
            assert_eq!(runs.seconds(), hour);
            let line = "the drive local: its run ended early: no flume";
            assert_eq!(kept.lines(), [line]);

            says_yes(&host, &world, "later").await;
            tokio::time::sleep(Duration::from_secs(125)).await;
            let seconds = runs.seconds();
            let [anew, next] = seconds[hour.len()..] else {
                panic!("{seconds:?}");
            };
            assert!(anew <= 3660, "{seconds:?}");
            assert_eq!(next - anew, 60);
            quit.cancel();
            keeps.await.unwrap();
        });
    }

    /// A run that stood for 30 minutes beside a silent flume is started again within a
    /// minute of its end, each time.
    #[test]
    fn a_run_that_ends_with_a_silent_flume() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            says_yes(&host(&kit, &world), &world, "tidy").await;
            let clock = tokio::runtime::Handle::current();
            let stands = Duration::from_secs(30 * 60);
            let runs = Runs::of(&kit, &world).doing(move |_, _| {
                clock.block_on(tokio::time::advance(stands));
                Ok(of_status(FAILED, "flume gave no answer for 30 minutes"))
            });
            kept_for(&kit, &runs, 95).await;
            let seconds = runs.seconds();
            assert!(seconds.len() >= 3, "{seconds:?}");
            for pair in seconds.windows(2) {
                let after = pair[1] - pair[0] - stands.as_secs();
                assert!(after <= 60, "{seconds:?}");
            }
        });
    }

    #[test]
    fn a_drive_with_no_store() {
        kit::run(Setup::default(), |kit| async move {
            let runs = Runs::of(&kit, &World::default());
            let kept = kept_for(&kit, &runs, 10).await;
            assert_eq!(runs.drives(), Vec::<String>::new());
            assert_eq!(kept.lines(), Vec::<String>::new());
            for tools in [kit.data(), kit.state()] {
                for made in ["runs", "stores"] {
                    assert!(!tools.join(made).exists(), "{made}");
                }
            }
        });
    }

    /// Keeps the kit's drive until the kit ends, and gives the log.
    fn keeps(kit: &Kit, runs: &Runs) -> Kept {
        let kept = Kept::default();
        let (_, unread) = watch::channel(Vec::new());
        let quit = kit.tasks().token().child_token();
        let keeps = hosting(kit, runs, &kept).keep(local(), unread, quit);
        kit.tasks().spawn(|_| keeps);
        kept
    }

    async fn minutes(minutes: u64) {
        tokio::time::sleep(Duration::from_secs(minutes * 60 + 1)).await;
    }

    /// The unit `tidy` at work, whose run died, and `later`, which is approved since.
    async fn tidy_at_work(kit: &Kit, world: &World) {
        let mut killed = host(kit, world);
        says_yes(&killed, world, "tidy").await;
        let (mut quiet, _) = screen(pending());
        tokio::select! {
            outcome = follow(&mut killed, None, &mut quiet) => panic!("{outcome:?}"),
            () = tokio::time::sleep(Duration::from_secs(1)) => {}
        }
        assert_eq!(world.launched(), ["chore--tidy"]);
        says_yes(&killed, world, "later").await;
    }

    #[test]
    fn joining_starts_no_run_for_what_never_started() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            says_yes(&host(&kit, &world), &world, "tidy").await;
            let (runs, _) = Runs::of(&kit, &world).saying(support::joining());
            assert_eq!(ten_looks_of(&kit, runs).await, NOTHING);
        });
    }

    /// The end of a join, and an answer that was not known and comes, write nothing to
    /// the store, and a run is started within a minute of each.
    #[test]
    fn joining_that_is_given_up_with_no_run_before() {
        for held in [support::joining(), support::not_known()] {
            kit::run(Setup::default(), move |kit| async move {
                let world = World::default();
                says_yes(&host(&kit, &world), &world, "tidy").await;
                let (runs, says) = Runs::of(&kit, &world).saying(held);
                let kept = keeps(&kit, &runs);
                minutes(10).await;
                assert_eq!(runs.drives(), Vec::<String>::new());
                *says.lock().unwrap() = NewWork::Starts;
                minutes(1).await;
                assert_eq!(runs.drives(), ["local"]);
                assert_eq!(world.launched(), ["chore--tidy"]);
                minutes(10).await;
                assert_eq!(runs.drives(), ["local"]);
                assert_eq!(kept.lines(), Vec::<String>::new());
            });
        }
    }

    /// A run that died while a unit was at work is started again during the join, starts
    /// nothing new, and ends with its file settled. Within a minute of the end of the
    /// join one run starts what waited.
    #[test]
    fn joining_that_is_given_up_after_a_run_ended_during_it() {
        for held in [support::joining(), support::not_known()] {
            kit::run(Setup::default(), move |kit| async move {
                let world = World::default();
                tidy_at_work(&kit, &world).await;
                let (runs, says) = Runs::of(&kit, &world).saying(held);
                let kept = keeps(&kit, &runs);
                minutes(10).await;
                assert_eq!(runs.drives(), ["local"]);
                assert_eq!(world.launched(), ["chore--tidy"]);
                let folder = host(&kit, &world).store.run().unwrap();
                assert!(folder.settled().unwrap().held);

                *says.lock().unwrap() = NewWork::Starts;
                minutes(1).await;
                assert_eq!(runs.drives(), ["local", "local"]);
                assert_eq!(world.launched(), ["chore--tidy", "chore--later"]);
                minutes(10).await;
                assert_eq!(runs.drives().len(), 2);
                assert_eq!(kept.lines(), Vec::<String>::new());
            });
        }
    }

    /// Runs that die at once during the join have the resident wait longer and longer.
    /// The end of the join ends that wait, as a new yes does.
    #[test]
    fn joining_that_is_given_up_after_runs_that_died() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            tidy_at_work(&kit, &world).await;
            let dies = |_: &Runs, _: &DriveId| Ok(of_status(FAILED, "no flume"));
            let (runs, says) = Runs::of(&kit, &world)
                .doing(dies)
                .saying(support::joining());
            keeps(&kit, &runs);
            // The run at 25 minutes failed too, and the next one would come at 35.
            minutes(26).await;
            let before = runs.drives().len();
            *says.lock().unwrap() = NewWork::Starts;
            minutes(1).await;
            assert_eq!(runs.drives().len(), before + 1);
        });
    }

    /// timber's command, which never answers. It says once that it was asked.
    struct Silent(std::sync::mpsc::Sender<()>);

    impl Run for Silent {
        fn output(&self, _: Call, halt: &Halt) -> io::Result<Ended> {
            self.0.send(()).unwrap();
            while !halt.halted() {
                std::thread::sleep(Duration::from_millis(5));
            }
            Ok(Ended {
                stopped: Some(Stopped::Halted),
                ..of_status(15, "")
            })
        }
    }

    /// A look that waits on timber ends with the resident's stop, and starts nothing.
    #[test]
    fn a_stop_while_timber_does_not_answer() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            says_yes(&host(&kit, &world), &world, "tidy").await;
            let (runs, kept) = (Runs::of(&kit, &world), Kept::default());
            let (asks, asked) = std::sync::mpsc::channel();
            let stores = stores(&kit);
            let tasks = kit.tasks().scope();
            let hosting = Hosting {
                stores: Arc::new(move |drive, halt| {
                    let run = HaltedBy {
                        run: Silent(asks.clone()),
                        halt: halt.clone(),
                    };
                    let timber = OnHost::by(None, Box::new(run));
                    stores(drive, halt).by_timber(Arc::new(timber))
                }),
                tasks: tasks.clone(),
                ..hosting(&kit, &runs, &kept)
            };
            let (_reads, unread) = watch::channel(Vec::new());
            let quit = tasks.token().child_token();
            let keeps = tasks.spawn(|_| hosting.keep(local(), unread, quit));
            while asked.try_recv().is_err() {
                assert!(!keeps.is_finished());
                tokio::task::yield_now().await;
            }
            tasks.token().cancel();
            keeps.await.unwrap();
            assert_eq!(runs.drives(), Vec::<String>::new());
            assert_eq!(kept.lines(), Vec::<String>::new());
        });
    }

    #[test]
    fn how_a_run_ended() {
        let at_limit = Ended {
            stopped: Some(Stopped::AtLimit),
            ..of_status(15, "a warning")
        };
        for (ended, why) in [
            (of_status(0, "a warning"), None),
            (of_status(FAILED, "one\n two \n\n"), Some("two")),
            (
                of_status(FAILED, " \n"),
                Some("it ended with exit 1 and no words"),
            ),
            (of_status(9, ""), Some("it was ended by signal 9")),
            (at_limit, Some("it was ended at its limit of 7 days")),
        ] {
            assert_eq!(how_it_ended(&ended).as_deref(), why);
        }
    }
}

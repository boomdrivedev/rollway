//! One drive of `rollway host`: a look at what is due there, at each event of its store
//! and each minute, and the drive's run as a child of the resident where something is
//! due and nothing runs it. Each drive is a task of its own, so what fails or hangs in
//! one holds no other. News brings a look and decides nothing
//! (news-from-outside-wakes-a-tool-and-decides-nothing).
//!
//! A look asks whether new work may start in the drive, since a drive that joins a
//! cloud finishes its work under way alone. It then reads Rollway's store, which the
//! drive's [`Lead`] holds open. It reads the plan only where an event came since the last
//! look, where the tables count by another ledger, or where that answer changed, which no
//! event tells. It asks no other tool
//! (no-wait-on-another-tool-holds-a-resident-past-its-bounds).

use std::collections::BTreeSet;
use std::future::pending;
use std::io;
use std::os::unix::process::ExitStatusExt as _;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use rollway_rules::pace::{next_start, Ended as EndedRun, SOON};
use rollway_rules::rest::{Drive as Stands, Work};
use rollway_rules::{is_of_the_plan, NewWork, Standing};
use time::OffsetDateTime;
use tokio::sync::watch;
use tokio::time::{sleep_until, Instant};
use tokio_util::sync::CancellationToken;
use weir_bounded::{Halt, Stopped};
use weir_resident::children::{Call, Ended, Run};
use weir_resident::serve::Serving;
use weir_resident::store::DriveId;
use weir_resident::tasks::Tasks;

use super::asks::Heard;
use super::ending::Own;
use super::idle::Standings;
use super::lead::{Lead, Leads};
use super::log::Log;
use super::news::Socket;
use super::note::Note;
use crate::background::{run_for_host, Settled, Yes};
use crate::new_work::AskNewWork;
use crate::store::drive_store::{Clock, Left, Reading};
use crate::store::DriveStore;

/// How long after one look the next one comes.
pub const EVERY: Duration = Duration::from_secs(60);

/// How often the lock of a drive is tested while something else holds it.
const TESTS_EVERY: Duration = Duration::from_secs(2);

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
    /// The socket of flume's resident.
    pub flume: Socket,
    /// The version that Rollway names to flume's resident, or empty.
    pub version: String,
    pub stores: Stores,
    /// What says whether new work may start in a drive.
    pub new_work: AskNewWork,
    /// Serves each store that the resident holds.
    pub serving: Serving,
    pub leads: Leads,
    /// The resident itself, as it ends.
    pub own: Own,
    /// How each drive stands, by which the resident is idle.
    pub standings: Standings,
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

/// What came of a look, by which the next one is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Looked {
    /// It started no run.
    Alone,
    /// It started a run, which ended.
    Ran,
    /// It started a run, which ended with a newer yes in the store than at its start,
    /// and something due.
    Outlived,
}

/// Where a store stood as a look read it: its log's last number, and what names the
/// ledger that its tables count by.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Stood {
    last: u64,
    ledger: String,
}

/// What the last look that read the plan found.
#[derive(Clone, Debug)]
struct Found {
    at: Stood,
    has_work: bool,
    count: u64,
    yes: Yes,
    /// The plan, with what was said of new work at the read, by which `has_work` holds.
    standing: Arc<Standing>,
    /// Each launch that a start in the plan names.
    launches: Arc<BTreeSet<String>>,
}

/// What the resident knows of one drive, in its memory alone: a new start of it tries
/// at once.
#[derive(Default)]
struct Known {
    found: Option<Found>,
    /// How the drive stands by the last look, or none where that did not read it.
    stands: Option<Stands>,
    /// What came to the store up to the last look.
    heard: Heard,
    /// The number of the last launch or end of the plan's that flume told of, or 0.
    flume: i64,
    /// Whether new work might start at the last look, or none before the first.
    may_start: Option<bool>,
    /// The runs that ended soon, one after the other.
    ends: Vec<EndedRun>,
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

    /// Whether the store's newest yes `yes` was written since the last start, or is of a
    /// store that was begun anew since.
    fn is_newer(&self, yes: &Yes) -> bool {
        let last = self.yes.as_ref();
        last.is_none_or(|last| last.store != yes.store || last.number < yes.number)
    }

    /// Whether something held the drive's lock at the last look.
    fn is_held(&self) -> bool {
        self.stands.is_some_and(|stands| stands.runs)
    }

    /// Until when no run is started, or none where one can start now.
    fn waits_until(&self) -> Option<Instant> {
        self.starts_from.filter(|from| *from > Instant::now())
    }

    /// How the drive stands, while the computer's files do not read where `is_unread`.
    fn standing(&self, is_unread: bool) -> Stands {
        let stands = self.stands.unwrap_or(Stands {
            is_unread: true,
            ..Stands::default()
        });
        Stands {
            start_waits: self.waits_until().is_some(),
            joins: self.may_start == Some(false),
            is_unread: stands.is_unread || is_unread,
            ..stands
        }
    }

    /// Counts a run that stood for `stood` until `ended` and left something due, with
    /// the store's newest yes `yes` where it was read since.
    fn ended(&mut self, stood: Duration, ended: Instant, yes: Option<&Yes>) {
        self.ends.push(EndedRun {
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

/// What a look read beside the drive's store, and what was said of new work then.
struct Beside {
    new_work: NewWork,
    /// Why timber did not take the last head of the store, in its own words.
    not_taken: Option<String>,
    read: Result<Aside, String>,
}

/// What lies beside the drive's store.
enum Aside {
    /// What it found with no word of the store.
    Found(Look),
    /// The store decides. Its last run settled at this state of it.
    Store(Option<Settled>),
}

impl Hosting {
    /// Keeps `drive` until `quit`: holds its store open, looks at it at once, at
    /// each event that enters it and each minute, and starts its run where something is due. It starts none while
    /// `unread` names a `host.toml` of the computer that does not read, since that one
    /// can attach the drive to a cloud, which leads its work, and leaves the store as
    /// it is. At `quit` it lets the store go, and a run that is at work goes on to its
    /// end, unless the resident stops.
    pub async fn keep(
        self,
        drive: DriveId,
        unread: watch::Receiver<Vec<String>>,
        quit: CancellationToken,
    ) {
        let lead = self.lead(&drive);
        // Before its first look nobody knows it.
        let unknown = Known::default().standing(false);
        self.standings.stands(&drive, unknown);
        let leads = async {
            loop {
                tokio::select! {
                    biased;
                    () = quit.cancelled() => break,
                    () = tokio::time::sleep(EVERY) => {}
                }
                // Also while a run is at work, which can take days.
                if unread.borrow().is_empty() {
                    lead.keeps().await;
                }
            }
            self.leads.remove(&lead);
            lead.ends().await;
        };
        let looks = self.looks_each(&drive, &lead, unread.clone(), quit.clone());
        tokio::join!(leads, looks);
        self.standings.forgets(&drive);
    }

    /// The lead of `drive`, made where there is none.
    pub(super) fn lead(&self, drive: &DriveId) -> Arc<Lead> {
        let lead = self.leads.of(&crate::store::open::store_id(drive));
        lead.unwrap_or_else(|| {
            let lead = Arc::new(Lead::new(
                drive.clone(),
                self.stores.clone(),
                self.serving.clone(),
                self.tasks.clone(),
                self.log.clone(),
            ));
            self.leads.add(&lead);
            lead
        })
    }

    /// Looks at `drive` until `quit`, as [`Hosting::keep`] says.
    async fn looks_each(
        &self,
        drive: &DriveId,
        lead: &Lead,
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
                lead.keeps().await;
                match self.looks(drive, &mut known).await {
                    Looked::Alone => {}
                    Looked::Ran => next = Instant::now() + EVERY,
                    Looked::Outlived => next = Instant::now(),
                }
                known.held_back.clone()
            } else {
                let since = *unread_since.get_or_insert_with(|| (self.clock)());
                Some(Note::of(since, &files, None))
            };
            let stands = known.standing(!files.is_empty());
            self.standings.stands(drive, stands);
            self.note(drive, &mut known, note).await;
            let next = known.waits_until().map_or(next, |from| from.min(next));
            tokio::select! {
                biased;
                () = quit.cancelled() => return,
                () = changed(&mut unread) => {}
                // Without a look nothing is taken as heard.
                () = known.heard.more(&quit), if files.is_empty() => {
                    self.own.ending.happens();
                }
                () = self.frees(drive), if files.is_empty() && known.is_held() => {}
                () = sleep_until(next) => {}
            }
        }
    }

    /// Returns once nothing holds the lock of `drive`: the end of a single pass writes no
    /// event. It tests the lock alone, off the runtime's threads, and opens no store.
    async fn frees(&self, drive: &DriveId) {
        loop {
            tokio::time::sleep(TESTS_EVERY).await;
            let (stores, of) = (self.stores.clone(), drive.clone());
            let held = self.tasks.core_caught(move |halt| {
                let folder = stores(&of, halt).run();
                folder.is_ok_and(|folder| folder.is_held())
            });
            // The look says what fails.
            if !held.await.unwrap_or(false) {
                return;
            }
        }
    }

    /// Looks once at `drive`, and runs it to the end of the run where something is due
    /// and no wait stands.
    async fn looks(&self, drive: &DriveId, known: &mut Known) -> Looked {
        match self.look(drive, known).await {
            Some(Look::Due(yes)) if known.can_start(&yes) => {
                // A file can have changed since the reading of the last minute.
                if !self.listed().await.1.is_empty() || self.tasks.token().is_cancelled() {
                    return Looked::Alone;
                }
                known.yes = Some(yes);
                self.run(drive, known).await
            }
            Some(Look::Rests) => {
                self.rests(drive, known);
                Looked::Alone
            }
            _ => Looked::Alone,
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
        known.stands = None;
        // An event that enters while it reads brings one look more.
        known.heard.marks(&self.lead(drive)).await;
        let (stores, of) = (self.stores.clone(), drive.clone());
        let new_work = self.new_work.clone();
        let beside = self
            .tasks
            .core_caught(move |halt| look_beside(&stores(&of, halt), &new_work));
        let looked = match beside.await {
            Ok(Beside {
                new_work,
                not_taken,
                read,
            }) => {
                // A command says what this means for the person, in words of its own.
                let what = format!("{}: timber did not take its head", of_drive(drive));
                self.log.fails(&what, not_taken.as_slice());
                // Also where the store is not read now.
                known.hears(&new_work);
                match read {
                    Ok(Aside::Found(look)) => {
                        known.stands = Some(Stands {
                            runs: look == Look::Held,
                            ..Stands::default()
                        });
                        Ok(look)
                    }
                    // The lead said why it holds no store.
                    Ok(Aside::Store(settled)) => self.read(drive, known, settled, new_work).await?,
                    Err(why) => Err(why),
                }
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

    /// What the store of `drive` says is due, whose last run settled at `settled`, or
    /// none where the resident does not hold the store now. It reads the plan only where
    /// the store or `new_work`, whether new work may start, changed since the last time.
    async fn read(
        &self,
        drive: &DriveId,
        known: &mut Known,
        settled: Option<Settled>,
        new_work: NewWork,
    ) -> Option<Result<Look, String>> {
        let last = known.found.take();
        let held = new_work != NewWork::Starts;
        let lead = self.lead(drive);
        let found = match lead
            .reads(move |reading| found_in(reading, last, new_work))
            .await?
        {
            Ok(found) => found,
            Err(why) => return Some(Err(why)),
        };
        let of_the_plan = lead.heard().into_iter().filter(|(_, launch)| {
            is_of_the_plan(&found.standing, &found.launches, launch.as_deref())
        });
        let newest = of_the_plan.map(|(number, _)| number).max();
        known.flume = known.flume.max(newest.unwrap_or_default());
        let settled = settled.filter(|settled| settled.store == found.yes.store);
        // What a run settled stands until flume's store holds more of the plan's.
        let has_news = settled
            .as_ref()
            .is_some_and(|settled| known.flume > settled.flume);
        let is_settled =
            settled.is_some_and(|settled| settled.count == found.count && settled.held == held);
        let (look, work) = if has_news || (found.has_work && !is_settled) {
            (Look::Due(found.yes.clone()), Work::Due)
        } else if found.has_work {
            (Look::Rests, Work::Settled)
        } else {
            (Look::Rests, Work::Nothing)
        };
        known.stands = Some(Stands {
            work,
            ..Stands::default()
        });
        known.found = Some(found);
        Some(Ok(look))
    }

    /// Runs `drive` as a child of the resident until the run ends, and counts how it
    /// ended. A yes that was written after the run's last read of the store outlives it:
    /// the look after the run took the event as heard, so nothing else tells of it before
    /// the next minute.
    async fn run(&self, drive: &DriveId, known: &mut Known) -> Looked {
        let (begun, begun_at) = (Instant::now(), (self.clock)());
        let at_work = Stands {
            runs: true,
            ..Stands::default()
        };
        self.standings.stands(drive, at_work);
        let ended = self.child(drive).await;
        self.own.ending.happens();
        let (end, end_at) = (Instant::now(), (self.clock)());
        if self.tasks.token().is_cancelled() {
            return Looked::Ran;
        }
        let stood = end - begun;
        match self.look(drive, known).await {
            Some(Look::Rests) => self.rests(drive, known),
            Some(Look::Held) => {}
            Some(Look::Due(yes)) if known.is_newer(&yes) => {
                known.is_well();
                return Looked::Outlived;
            }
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
        Looked::Ran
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
pub fn of_drive(drive: &DriveId) -> String {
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

/// Looks at what lies beside the store of the drive of `store`, and asks `new_work`
/// whether new work may start there.
fn look_beside(store: &DriveStore, new_work: &AskNewWork) -> Beside {
    Beside {
        // The broker of a drive with the cloud starts its work.
        new_work: match store.syncing() {
            Some(_) => NewWork::Starts,
            None => new_work(store.drive()),
        },
        // An account's ledger takes none of this computer's heads.
        not_taken: match store.syncing() {
            Some(_) => None,
            None => store.heads().ok().and_then(|heads| heads.last()),
        }
        .map(|last| last.why),
        read: aside(store),
    }
}

/// What lies beside the store of the drive of `store`.
fn aside(store: &DriveStore) -> Result<Aside, String> {
    if store.syncing().is_some() {
        return Ok(Aside::Found(Look::Rests));
    }
    let folder = store.run()?;
    if folder.is_held() {
        return Ok(Aside::Found(Look::Held));
    }
    if !store.is_there() {
        return Ok(Aside::Found(Look::Rests));
    }
    Ok(Aside::Store(folder.settled()))
}

/// Reads what a run would take further by `new_work`, or gives `last`, what the last look
/// found, where the store and that answer stand as they did then.
fn found_in(
    reading: &Reading<'_>,
    last: Option<Found>,
    new_work: NewWork,
) -> Result<Found, String> {
    let at = Stood {
        last: reading.last()?,
        ledger: reading.ledger().named(),
    };
    if let Some(found) = last.filter(|found| found.at == at && found.standing.new_work == new_work)
    {
        return Ok(found);
    }
    let Left {
        standing,
        runs,
        due,
    } = reading.for_a_run(new_work)?;
    let started = runs.started.values().chain(runs.bolts.values());
    let started = started.chain(runs.earlier.iter().map(|(_, started)| started));
    let launches = started
        .filter_map(|started| started.launch.clone())
        .collect();
    Ok(Found {
        at,
        has_work: due.is_any(),
        count: reading.count()?,
        yes: reading.yes()?,
        standing: Arc::new(standing),
        launches: Arc::new(launches),
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use std::io::Write;
    use std::process::ExitStatus;
    use std::sync::Mutex;

    use serde_json::json;
    use tokio::task::JoinHandle;
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::background::Line;
    use crate::commands::back::{retry, Named};
    use crate::commands::follow::follow_for_host;
    use crate::commands::follow::world::{follows, screen, works, Step, World};
    use crate::commands::start::Session;
    use crate::commands::support::{self, approved, id, made_bolt, no_bolt, unit};
    use crate::commands::{refusal_line, Host, Outcome};
    use crate::drive::local;
    use crate::heads::Last;
    use crate::ledger::given::Given;
    use crate::ledger::own::plain;
    use crate::store::led;
    use crate::store::open::tests::{build, BUILT};
    use crate::timber::script::{self, Script};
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
        /// Each drive's store as a command has it, which goes through the last resident
        /// that [`hosting`] made.
        pub(crate) stores: Stores,
        pub(crate) socket: Arc<Mutex<Option<tempfile::TempDir>>>,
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
            Runs::by(stores(kit), world)
        }

        /// The same, whose commands have the drives' stores by `stores`.
        fn by(stores: Stores, world: &World) -> Runs {
            crate::store::through::clock::stands_while_connected(true);
            let socket: Arc<Mutex<Option<tempfile::TempDir>>> = Arc::default();
            let of = socket.clone();
            Runs {
                world: world.clone(),
                stores: Arc::new(move |drive, halt| {
                    let store = stores(drive, halt);
                    match &*of.lock().unwrap() {
                        Some(folder) => store.through(&led::socket(folder.path())),
                        None => store,
                    }
                }),
                socket,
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

        /// A command's host on the drive `local`.
        fn host(&self) -> Host {
            let mut host = support::host_of((self.stores)(&local(), &Halt::default()), "");
            host.run = Box::new(self.world.clone());
            host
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
            crate::store::through::clock::stands_while_connected(true);
            let acted = runtime.block_on(acts);
            acted.expect("it ends within a day")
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
    /// children and `kept` as its log. It serves the stores that it holds to the commands
    /// of `runs`.
    pub(crate) async fn hosting(kit: &Kit, runs: &Runs, kept: &Kept) -> Hosting {
        let clock = kit.clock();
        let clock: Clock = Arc::new(move || clock.now());
        let (leads, own) = (Leads::default(), Own::none());
        let about = weir_resident::serve::About {
            version: String::new(),
            revision: BUILT.0.to_owned(),
            build: BUILT.1.to_owned(),
            protocol: led::PROTOCOL,
        };
        let serving = Serving::new(about, kit.tasks());
        let serving = serving.asks(crate::resident::asks::Asked {
            leads: leads.clone(),
            own: own.clone(),
        });
        // A short path, which a socket needs.
        let folder = tempfile::tempdir().unwrap();
        serving.listen(&led::socket(folder.path())).await.unwrap();
        *runs.socket.lock().unwrap() = Some(folder);
        Hosting {
            configuration: kit.state().join("config"),
            flume: Arc::new(|| Err("there is no flume".to_owned())),
            version: "1.0.0".to_owned(),
            stores: stores(kit),
            serving,
            leads,
            own,
            standings: Standings::default(),
            new_work: runs.new_work.clone(),
            runs: Arc::new(runs.clone()),
            program: PathBuf::from("rollway"),
            tasks: kit.tasks().clone(),
            log: Arc::new(Log::new(Box::new(kept.clone()), clock.clone())),
            clock,
        }
    }

    /// Keeps the kit's drive for `minutes`, with each `host.toml` read, then lets it go,
    /// and gives the log.
    async fn kept_for(kit: &Kit, runs: &Runs, minutes: u64) -> Kept {
        let kept = Kept::default();
        let (_reads, unread) = watch::channel(Vec::new());
        let quit = CancellationToken::new();
        let hosting = hosting(kit, runs, &kept).await;
        let keeps = kit
            .tasks()
            .spawn(|_| hosting.keep(local(), unread, quit.clone()));
        tokio::time::sleep(Duration::from_secs(minutes * 60 + 1)).await;
        assert!(!keeps.is_finished());
        quit.cancel();
        keeps.await.unwrap();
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
        let outcome = follows(host, None, &mut screen).await;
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

    /// Looks ten times at the kit's drive, whose store is opened once, before the first
    /// look, and gives the runs that were started and the log.
    async fn ten_looks(kit: &Kit, world: &World) -> (Vec<String>, Vec<String>) {
        ten_looks_of(kit, Runs::of(kit, world)).await
    }

    /// The same, where each run is one of `runs`.
    async fn ten_looks_of(kit: &Kit, runs: Runs) -> (Vec<String>, Vec<String>) {
        let kept = Kept::default();
        let hosting = hosting(kit, &runs, &kept).await;
        let mut known = Known::default();
        let lead = hosting.lead(&local());
        let mut openings = lead.news();
        lead.keeps().await;
        assert!(openings.has_changed().unwrap());
        openings.mark_unchanged();
        opens_no_more(&host(kit, &runs.world));
        for _ in 0..10 {
            lead.keeps().await;
            hosting.looks(&local(), &mut known).await;
        }
        assert!(!openings.has_changed().unwrap(), "it was opened once");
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
                outcome = follows(&mut killed, None, &mut quiet) => panic!("{outcome:?}"),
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

    /// A yes at the moment at which the resident starts a run, before that run takes the
    /// lock and after: the one run takes it up, and flume holds one launch of each unit.
    #[test]
    fn a_yes_at_the_moment_of_a_look() {
        for is_before in [true, false] {
            kit::run(Setup::default(), move |kit| async move {
                let world = World::default();
                says_yes(&host(&kit, &world), &world, "tidy").await;
                let runs = Runs::of(&kit, &world).doing(move |runs, drive| {
                    let member = support::host_of((runs.stores)(drive, &Halt::default()), "");
                    let ended = runs.on(drive, async |mut host| {
                        let (mut quiet, _) = screen(pending());
                        let second = Duration::from_secs(1);
                        let run = async {
                            if is_before {
                                tokio::time::sleep(second).await;
                            }
                            follow_for_host(&mut host, None, &mut quiet).await
                        };
                        let yes = async {
                            if !is_before {
                                tokio::time::sleep(second).await;
                            }
                            says_yes(&member, &runs.world, "later").await
                        };
                        let (outcome, _) = tokio::join!(run, yes);
                        assert_eq!(outcome.as_ref().unwrap().json["done"], true);
                        ended(&outcome)
                    });
                    Ok(ended)
                });
                let kept = kept_for(&kit, &runs, 5).await;
                let mut launched = world.launched();
                launched.sort();
                assert_eq!(launched, ["chore--later", "chore--tidy"]);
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

    /// The lock is held for a minute, and a yes comes in its first second: one run
    /// starts once the lock is free, and the store is not opened anew for the wait.
    /// Another drive has its run meanwhile.
    #[test]
    fn a_lock_that_another_holds() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            let other = DriveId::new("other").unwrap();
            let runs = Runs::of(&kit, &world);
            let of_drive = |drive: &DriveId| {
                let store = (runs.stores)(drive, &Halt::default());
                support::host_of(store, "")
            };
            for (drive, unit, name) in [(local(), 0xc1, "tidy"), (other.clone(), 0xc2, "later")] {
                let units = [no_bolt(&id(unit), name)];
                support::made(&of_drive(&drive), &id(0xa1), &[], &units).await;
                world.goes(&format!("chore--{name}"), &[Step::Lands(A)]);
            }
            let says_yes = async |command: &Host| {
                let yes = support::yes_of(command, &id(0xa1), &support::a_key()).await;
                support::write(command, "v1.ProposalAnswered", yes).await;
            };
            let hosting = hosting(&kit, &runs, &Kept::default()).await;
            let command = of_drive(&local());
            let held = command.store.run().unwrap().take().await.unwrap();
            let start = Instant::now();
            let (_reads, unread) = watch::channel(Vec::new());
            let quit = CancellationToken::new();
            let keeps = [local(), other.clone()].map(|drive| {
                let keeps = hosting.clone().keep(drive, unread.clone(), quit.clone());
                kit.tasks().spawn(|_| keeps)
            });
            tokio::time::sleep(Duration::from_millis(500)).await;
            let mut openings = hosting.lead(&local()).news();
            openings.mark_unchanged();
            says_yes(&command).await;

            tokio::time::sleep(Duration::from_secs(20)).await;
            says_yes(&of_drive(&other)).await;
            tokio::time::sleep(Duration::from_secs(5)).await;
            assert_eq!(runs.drives(), ["other"]);
            tokio::time::sleep(EVERY - start.elapsed()).await;
            assert_eq!(runs.drives(), ["other"]);
            assert!(!openings.has_changed().unwrap(), "no opening for the wait");

            drop(held);
            tokio::time::sleep(Duration::from_secs(5)).await;
            assert_eq!(runs.drives(), ["other", "local"]);
            tokio::time::sleep(EVERY * 2).await;
            assert_eq!(runs.drives().len(), 2);
            assert_eq!(world.launched(), ["chore--later", "chore--tidy"]);
            quit.cancel();
            for keeps in keeps {
                keeps.await.unwrap();
            }
        });
    }

    /// The resident's stop ends the wait for a lock at once.
    #[test]
    fn a_lock_that_another_holds_at_a_stop() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            let host = host(&kit, &world);
            says_yes(&host, &world, "tidy").await;
            let _held = host.store.run().unwrap().take().await.unwrap();
            let runs = Runs::of(&kit, &world);
            let tasks = kit.tasks().scope();
            let hosting = Hosting {
                tasks: tasks.clone(),
                ..hosting(&kit, &runs, &Kept::default()).await
            };
            let (_reads, unread) = watch::channel(Vec::new());
            let quit = tasks.token().child_token();
            let keeps = tasks.spawn(|_| hosting.keep(local(), unread, quit));
            tokio::time::sleep(Duration::from_secs(11)).await;
            let stop = Instant::now();
            tasks.token().cancel();
            keeps.await.unwrap();
            assert!(stop.elapsed() < Duration::from_secs(1));
            assert_eq!(runs.drives(), Vec::<String>::new());
        });
    }

    /// A yes that is written between two residents of a drive is taken up by the first
    /// look of the next one.
    #[test]
    fn a_yes_between_two_residents() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            let units = [no_bolt(&id(0xc1), "tidy")];
            support::made(&host(&kit, &world), &id(0xa1), &[], &units).await;
            world.goes("chore--tidy", &[Step::Lands(A)]);
            let runs = Runs::of(&kit, &world);
            let quit = CancellationToken::new();
            let first = keeps(&kit, &runs, &quit).await;
            tokio::time::sleep(Duration::from_secs(5)).await;
            quit.cancel();
            first.await.unwrap();
            assert_eq!(runs.drives(), Vec::<String>::new());

            let command = host(&kit, &world);
            let yes = support::yes_of(&command, &id(0xa1), &support::a_key()).await;
            support::write(&command, "v1.ProposalAnswered", yes).await;

            let quit = CancellationToken::new();
            let second = keeps(&kit, &runs, &quit).await;
            tokio::time::sleep(Duration::from_secs(5)).await;
            assert_eq!(runs.drives(), ["local"]);
            tokio::time::sleep(EVERY * 2).await;
            assert_eq!(runs.drives(), ["local"]);
            assert_eq!(world.launched(), ["chore--tidy"]);
            quit.cancel();
            second.await.unwrap();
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

    /// Ten looks at a drive whose last head timber did not take, for want of a key of
    /// this computer: one line, with timber's own words.
    #[test]
    fn ten_looks_after_a_head_that_timber_refused() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            let mut host = host(&kit, &world);
            says_yes(&host, &world, "tidy").await;
            followed(&mut host).await.unwrap();
            let heads = host.store.heads().unwrap();
            std::fs::create_dir_all(heads.path()).unwrap();
            let why = "the host's signer has no key to sign it".to_owned();
            heads.keep(Some(&Last { size: 1, why })).unwrap();
            let line = "the drive local: timber did not take its head: the host's signer has no key to sign it";
            let said = (Vec::new(), vec![line.to_owned()]);
            assert_eq!(ten_looks(&kit, &world).await, said);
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
            let keeps = hosting(&kit, &runs, &kept).await;
            let keeps = keeps.keep(local(), unread, quit.clone());
            let keeps = kit.tasks().spawn(|_| keeps);
            tokio::time::sleep(Duration::from_secs(60 * 60)).await;
            let hour = [0, 60, 180, 420, 900, 1500, 2100, 2700, 3300];
            assert_eq!(runs.seconds(), hour);
            let line = "the drive local: its run ended early: no flume";
            assert_eq!(kept.lines(), [line]);

            says_yes(&runs.host(), &world, "later").await;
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

    /// A yes that is written after its run's last read of the store has the next run
    /// start at once, however soon the run ended. A run that ends soon and leaves the
    /// same yes has the next one wait its minute.
    #[test]
    fn a_yes_that_outlived_a_run() {
        for (stands, writes) in [(1, true), (20, true), (1, false)] {
            kit::run(Setup::default(), move |kit| async move {
                let world = World::default();
                says_yes(&host(&kit, &world), &world, "tidy").await;
                let clock = tokio::runtime::Handle::current();
                let runs = Runs::of(&kit, &world).doing(move |runs, drive| {
                    if runs.drives().len() > 1 {
                        return runs.follows(drive);
                    }
                    if writes {
                        let ended = runs.follows(drive)?;
                        assert_eq!(how_it_ended(&ended), None);
                        runs.on(drive, async |host| {
                            says_yes(&host, &runs.world, "later").await;
                        });
                    }
                    clock.block_on(tokio::time::advance(Duration::from_secs(stands)));
                    Ok(of_status(0, ""))
                });
                let kept = kept_for(&kit, &runs, 5).await;
                let seconds = runs.seconds();
                let [0, next] = seconds[..] else {
                    panic!("{seconds:?}");
                };
                let waited = next - stands;
                if writes {
                    assert!(waited <= 5, "{seconds:?}");
                    assert_eq!(world.launched(), ["chore--tidy", "chore--later"]);
                } else {
                    assert!((55..=60).contains(&waited), "{seconds:?}");
                    assert_eq!(world.launched(), ["chore--tidy"]);
                }
                assert_eq!(kept.lines(), Vec::<String>::new());
            });
        }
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
    async fn keeps_on(kit: &Kit, runs: &Runs) -> Kept {
        let kept = Kept::default();
        let (_, unread) = watch::channel(Vec::new());
        let quit = kit.tasks().token().child_token();
        let hosting = hosting(kit, runs, &kept).await;
        kit.tasks().spawn(|_| hosting.keep(local(), unread, quit));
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
            outcome = follows(&mut killed, None, &mut quiet) => panic!("{outcome:?}"),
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
                let kept = keeps_on(&kit, &runs).await;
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
                let kept = keeps_on(&kit, &runs).await;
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
            keeps_on(&kit, &runs).await;
            // The run at 25 minutes failed too, and the next one would come at 35.
            minutes(26).await;
            let before = runs.drives().len();
            *says.lock().unwrap() = NewWork::Starts;
            minutes(1).await;
            assert_eq!(runs.drives().len(), before + 1);
        });
    }

    /// A look that waits on timber ends with the resident's stop, and starts nothing.
    #[test]
    fn a_stop_while_timber_does_not_answer() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            says_yes(&host(&kit, &world), &world, "tidy").await;
            let (runs, kept) = (Runs::of(&kit, &world), Kept::default());
            let mut silent = script::Silent::new();
            let (stores, state) = (stores(&kit), silent.state());
            let tasks = kit.tasks().scope();
            let hosting = Hosting {
                stores: Arc::new(move |drive, halt| {
                    let timber = OnHost::socket_alone(Some(&state), halt);
                    stores(drive, halt).by_timber(Arc::new(timber))
                }),
                tasks: tasks.clone(),
                ..hosting(&kit, &runs, &kept).await
            };
            let (_reads, unread) = watch::channel(Vec::new());
            let quit = tasks.token().child_token();
            let keeps = tasks.spawn(|_| hosting.keep(local(), unread, quit));
            while !silent.is_called() {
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

    /// Keeps the kit's drive until `quit`, with each `host.toml` read.
    async fn keeps(kit: &Kit, runs: &Runs, quit: &CancellationToken) -> JoinHandle<()> {
        let hosting = hosting(kit, runs, &Kept::default()).await;
        let (_, unread) = watch::channel(Vec::new());
        kit.tasks()
            .spawn(|_| hosting.keep(local(), unread, quit.clone()))
    }

    /// A unit came back, and nothing is due. A command's retry has the resident start
    /// the run long before the minute.
    #[test]
    fn a_retry_starts_a_run_at_once() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            let mut before = host(&kit, &world);
            two_units(&before).await;
            world.goes("change--first", &[works(1), Step::Drops]);
            followed(&mut before).await.unwrap_err();

            let runs = Runs::of(&kit, &world);
            let quit = CancellationToken::new();
            let keeps = keeps(&kit, &runs, &quit).await;
            tokio::time::sleep(Duration::from_secs(5)).await;
            assert_eq!(runs.drives(), Vec::<String>::new());

            world.goes("change--first", &[Step::Lands(A)]);
            world.goes("change--second", &[Step::Lands(B)]);
            world.goes("bolt--the-bolt", &[Step::Lands(C)]);
            let retried = Instant::now();
            let asks = &Session::Place(Some(support::PLACE.to_owned()));
            let mut command = runs.host();
            let retry = retry(&mut command, asks, Named::Unit("first"), None, None);
            retry.await.unwrap();
            tokio::time::sleep(Duration::from_secs(1)).await;
            assert_eq!(runs.drives(), ["local"]);
            assert!(retried.elapsed() < Duration::from_secs(5));
            quit.cancel();
            keeps.await.unwrap();
        });
    }

    /// Three events that enter while a look is at work bring one look after it, which
    /// finds nothing that it has not read, and then none.
    #[test]
    fn three_events_during_a_look() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            let host = host(&kit, &world);
            two_units(&host).await;
            is_manual(&host).await;
            let runs = Runs::of(&kit, &world);
            let is_due = Arc::new(Mutex::new(false));
            let (writes, of, due) = (runs.clone(), stores(&kit), is_due.clone());
            let hosting = Hosting {
                // The look reads what lies beside the store after it began to hear.
                stores: Arc::new(move |drive, halt| {
                    if std::mem::take(&mut *due.lock().unwrap()) {
                        writes.on(drive, async |host| {
                            for n in 1..=3 {
                                let mut later = no_bolt(&id(0xd0 + n), "later");
                                later["repository"] = json!(format!("boomdrivedev/later-{n}"));
                                support::made(&host, &id(0xe0 + n), &[], &[later]).await;
                            }
                        });
                    }
                    of(drive, halt)
                }),
                ..hosting(&kit, &runs, &Kept::default()).await
            };
            let lead = hosting.lead(&local());
            lead.keeps().await;
            let mut known = Known::default();
            hosting.look(&local(), &mut known).await.unwrap();
            let count = known.found.as_ref().unwrap().count;

            *is_due.lock().unwrap() = true;
            hosting.look(&local(), &mut known).await.unwrap();
            let stop = CancellationToken::new();
            let soon = Duration::from_secs(1);
            let more = tokio::time::timeout(soon, known.heard.more(&stop)).await;
            assert!(more.is_ok(), "the events bring a look");
            hosting.look(&local(), &mut known).await.unwrap();
            assert_eq!(known.found.as_ref().unwrap().count, count + 3);
            let more = tokio::time::timeout(EVERY * 3, known.heard.more(&stop)).await;
            assert!(more.is_err(), "they bring one alone");
            lead.ends().await;
        });
    }

    /// A yes while the resident keeps the drive, once at rest and once beside a single
    /// pass that holds the lock: the resident starts one run, and flume holds one launch.
    #[test]
    fn a_yes_beside_the_resident_makes_one_launch() {
        for is_at_rest in [true, false] {
            kit::run(Setup::default(), move |kit| async move {
                let world = World::default();
                support::made(
                    &host(&kit, &world),
                    &id(0xa1),
                    &[],
                    &[no_bolt(&id(0xc1), "tidy")],
                )
                .await;
                world.goes("chore--tidy", &[works(1), Step::Lands(A)]);
                let runs = Runs::of(&kit, &world);
                let quit = CancellationToken::new();
                let keeps = keeps(&kit, &runs, &quit).await;
                tokio::time::sleep(Duration::from_secs(1)).await;

                let command = runs.host();
                let pass = match is_at_rest {
                    true => None,
                    false => command.store.run().unwrap().take().await.unwrap(),
                };
                let yes = support::yes_of(&command, &id(0xa1), &support::a_key()).await;
                support::write(&command, "v1.ProposalAnswered", yes).await;
                tokio::time::sleep(Duration::from_secs(1)).await;
                assert_eq!(runs.drives().len(), usize::from(is_at_rest));
                drop(pass);
                tokio::time::sleep(EVERY * 2).await;
                assert_eq!(world.launched(), ["chore--tidy"]);
                assert_eq!(runs.drives().len(), 1);
                quit.cancel();
                keeps.await.unwrap();
            });
        }
    }

    /// A resident that starts where no timber answers opens the store by a ledger that
    /// does not read, and starts the run of a signed yes all the same. The run counts
    /// the yes by the ledger that timber gives itself.
    #[test]
    fn a_restart_where_no_timber_answers() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            world.goes("chore--tidy", &[Step::Lands(A)]);
            let owner = plain(1);
            let timber = Script::default();
            timber.ledger(crate::ledger::own::Log::made(&owner).given());
            let of = stores(&kit);
            let of_commands: Stores =
                Arc::new(move |drive, halt| of(drive, halt).by_timber(Arc::new(timber.clone())));
            let runs = Runs::by(of_commands, &world);
            let host = runs.host();
            support::made(&host, &id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let yes = support::yes_of(&host, &id(0xa1), &owner).await;
            support::write(&host, "v1.ProposalAnswered", yes).await;

            let (of, state) = (stores(&kit), kit.state().to_path_buf());
            let kept = Kept::default();
            let hosting = Hosting {
                stores: Arc::new(move |drive, halt| {
                    let timber = OnHost::socket_alone(Some(&state), halt);
                    of(drive, halt).by_timber(Arc::new(timber))
                }),
                ..hosting(&kit, &runs, &kept).await
            };
            let (_reads, unread) = watch::channel(Vec::new());
            let quit = CancellationToken::new();
            let keeps = kit
                .tasks()
                .spawn(|_| hosting.keep(local(), unread, quit.clone()));
            tokio::time::sleep(Duration::from_secs(90)).await;
            assert_eq!(runs.drives(), ["local"]);
            assert_eq!(world.launched(), ["chore--tidy"]);
            assert_eq!(kept.lines(), Vec::<String>::new());
            quit.cancel();
            keeps.await.unwrap();
        });
    }

    /// A run settled over a launch that a member took back, and then flume's store holds
    /// that launch and its end: one more run, and no second while nothing else comes.
    /// Launches of other work bring none.
    #[test]
    fn a_settled_plan_and_what_flume_gains() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            let mut before = host(&kit, &world);
            let launch = support::taken_back(&before, &[]).await;
            let (mut quiet, _) = screen(pending());
            follows(&mut before, None, &mut quiet).await.unwrap();
            assert!(before.store.run().unwrap().settled().is_some());

            let runs = Runs::of(&kit, &world);
            let hosting = hosting(&kit, &runs, &Kept::default()).await;
            let lead = hosting.lead(&local());
            lead.keeps().await;
            let mut known = Known::default();
            hosting.looks(&local(), &mut known).await;
            for number in 1..=10 {
                let other = (number % 2 == 0).then(|| format!("lch-{number}"));
                lead.hears_of(vec![(number, other)]);
                hosting.looks(&local(), &mut known).await;
            }
            assert_eq!(runs.drives(), Vec::<String>::new());

            // flume makes the place of the launch, and drops it.
            world.makes("first", &launch, 1);
            let _ = crate::flume::launches(&world, "local", 0).unwrap();
            let last = {
                let mut state = world.0.lock().unwrap();
                state.end("change--first", "dropped", None);
                i64::try_from(state.records.len()).unwrap()
            };
            lead.hears_of(vec![(last, Some(launch))]);
            for _ in 0..10 {
                hosting.looks(&local(), &mut known).await;
            }
            assert_eq!(runs.drives(), ["local"]);
            let settled = before.store.run().unwrap().settled().unwrap();
            assert_eq!(settled.flume, last);
            lead.ends().await;
        });
    }

    /// A run settled during a join with a queued unit left. The end of a launch of the
    /// plan's in flume's store has one run go on, which starts nothing new and settles
    /// anew. The end of the join has one more, which starts the unit.
    #[test]
    fn a_settled_plan_during_a_join_and_what_flume_gains() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            world.goes("chore--later", &[Step::Lands(A)]);
            let mut before = host(&kit, &world);
            let later = no_bolt(&id(0xc2), "later");
            let launch = support::taken_back(&before, &[later]).await;
            before.new_work = Arc::new(|_| support::joining());
            let (mut quiet, _) = screen(pending());
            let _ = follows(&mut before, None, &mut quiet).await;
            let folder = before.store.run().unwrap();
            let settled = folder.settled().unwrap();
            assert_eq!((settled.held, settled.flume), (true, 0));

            let (runs, says) = Runs::of(&kit, &world).saying(support::joining());
            let hosting = hosting(&kit, &runs, &Kept::default()).await;
            let lead = hosting.lead(&local());
            lead.keeps().await;
            let mut known = Known::default();
            let mut ten = async || {
                for _ in 0..10 {
                    hosting.looks(&local(), &mut known).await;
                }
                runs.drives().len()
            };
            assert_eq!(ten().await, 0);

            // flume makes the place of the launch, and drops it.
            world.makes("first", &launch, 1);
            let _ = crate::flume::launches(&world, "local", 0).unwrap();
            let last = {
                let mut state = world.0.lock().unwrap();
                state.end("change--first", "dropped", None);
                i64::try_from(state.records.len()).unwrap()
            };
            lead.hears_of(vec![(last, Some(launch))]);
            assert_eq!(ten().await, 1);
            assert_eq!(world.launched(), ["change--first"]);
            let settled = folder.settled().unwrap();
            assert_eq!((settled.held, settled.flume), (true, last));
            assert_eq!(ten().await, 1);

            *says.lock().unwrap() = NewWork::Starts;
            assert_eq!(ten().await, 2);
            assert_eq!(world.launched(), ["change--first", "chore--later"]);
            lead.ends().await;
        });
    }
}

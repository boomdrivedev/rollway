//! `DriveStore`, the store of one drive as a command holds it: opened for
//! one read or one write and shut after, so that no command holds it
//! longer (a-rollway-command-opens-its-store-only-to-read-or-write-it).
//!
//! A write judges each of its acts by Rollway's rules at the head of the
//! host's copy, in its order, and commits its events together only where
//! they take each. An opening that
//! finds the store held by another process tries again for up to the
//! family's limit for a try, and then says that another process holds it
//! (no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit). A write
//! to a store with a backend waits, within its own bound, for its events
//! to reach the cloud before it shuts the store; an event still waiting stays
//! on the host's copy, and a read never waits for the cloud.
//!
//! Each wait is on tokio's clock, so a command runs the store on a runtime
//! of its own, and a test on the kit's paused clock.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use livestore_schema::{Event as _, SqlValue};
use rollway_rules::{judge, signed, Act, Approval, Refusal, Standing, UnitState, Unreadable};
use serde_json::Value;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_resident::health::SyncHealth;
use weir_resident::store::{DriveId, OpenError, OpenStore};

use super::acts::{Acts, PART_ANSWERS, WHOLE_ANSWERS};
use super::open::{self, Accounts, Build, Folders};
use super::query;
use super::tables::{self, ApprovalColumns, PartAnswerColumns, PassedOver, ProposalColumns};
use crate::background::Folder;
use crate::events::{v1, v2, Event};

/// How long a write to a store with a backend waits for none of its events
/// to wait on the cloud before it shuts the store.
pub const PUSH_FOR: Duration = Duration::from_secs(30);

/// How often an opening of a held store, and a write's wait for its push,
/// look again.
const LOOKS_EVERY: Duration = Duration::from_millis(100);

/// The names of a unit's merge, by their generated types, which
/// [`Reading::landed`] selects. A test holds them to the names that the
/// rules read as a unit's merge
/// (a-reader-names-each-event-by-its-stores-generated-definition).
pub(crate) const MERGES: [&str; 2] = [v1::UnitMerged::NAME, v2::UnitMerged::NAME];

/// The names of the unit runs that carry the number of the record of
/// flume's store that each was read from, by their generated types, which
/// [`Reading::position`] selects. A test holds them to the names that
/// the rules read as an act and whose schema has `seq`
/// (a-reader-names-each-event-by-its-stores-generated-definition).
pub(crate) const RUNS: [&str; 3] = [
    v2::UnitStarted::NAME,
    v2::UnitMerged::NAME,
    v2::UnitDropped::NAME,
];

/// What the store holds of the runs of the plan's units beside the
/// standing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Runs {
    /// The place and the branch of each started unit, by its id.
    pub started: BTreeMap<String, Started>,
    /// When each queued unit entered the plan, in RFC 3339, by its id.
    pub entered: BTreeMap<String, String>,
    /// Why nothing starts each queued unit whose approval does not verify,
    /// by its id.
    pub unverified: BTreeMap<String, String>,
    /// Why no merge is asked of each bolt whose units an approval that does
    /// not verify last changed, by its id.
    pub unverified_bolts: BTreeMap<String, String>,
    /// The approvals of each bolt whose signatures do not verify, by its id.
    pub refused_approvals: BTreeMap<String, Vec<Approval>>,
}

/// Where a bolt merged, as its `v1.BoltClosed` gives it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct MergedBolt {
    pub bolt: String,
    /// The branch that it merged into.
    pub branch: String,
    /// The commit that it merged as.
    pub revision: String,
    pub at: String,
}

/// Where a started unit runs, as its start names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Started {
    /// flume's place, by its id.
    pub place: String,
    /// The branch that it started from.
    pub branch: String,
}

/// Why a write took no act.
#[derive(Debug)]
pub enum WriteError {
    /// The rules refused an act at the head of the host's copy, the first
    /// that they refused, with its rule, its words and its offer, and
    /// nothing was committed.
    Refused {
        /// The refused act's event, by its place in the write from 0.
        event: usize,
        refusal: Refusal,
    },
    /// The store did not open, did not read, or did not take the event.
    Failed(String),
}

/// The store of one drive: in Rollway's data folder or its state folder,
/// whichever holds it, synced through the account whose `host.toml` names
/// the drive.
#[derive(Clone)]
pub struct DriveStore {
    /// Rollway's data folder and state folder, or why one is unknown.
    folders: Result<Folders, String>,
    drive: DriveId,
    accounts: Option<Accounts>,
    /// The build that each opening names the store's tables by.
    build: Build,
    /// How long an opening tries again while another process holds the
    /// store.
    held_for: Duration,
    /// How long a write waits for its push.
    push_for: Duration,
}

/// An open store, with the tasks that its opening runs on and their stop.
struct Holding {
    store: OpenStore,
    tasks: TaskTracker,
    stop: CancellationToken,
}

impl Holding {
    /// Shuts the store and ends its tasks. A lock still held at the end is
    /// released with the folder's own lock all the same, and the act's
    /// answer stands.
    async fn shut(self) {
        let _ = self.store.shut().await;
        self.stop.cancel();
        self.tasks.close();
        self.tasks.wait().await;
    }
}

/// The open store as a command's one read reads it: the standing, the
/// count of the store's log, each proposal's own columns, the events
/// passed over with the client id of the copy that it reads, and an event
/// of the log by its name and a field's value
/// (a-rollway-command-opens-its-store-only-to-read-or-write-it,
/// each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows).
pub struct Reading<'a> {
    store: &'a OpenStore,
    drive: &'a DriveId,
}

impl Reading<'_> {
    /// The plan and its proposals that the host's copy holds.
    pub fn standing(&self) -> Result<Standing, String> {
        tables::standing(|sql, binds| query(self.store, sql, binds))
    }

    /// Each proposal's own columns, in the order of their ids.
    pub fn proposals(&self) -> Result<Vec<ProposalColumns>, String> {
        tables::proposal_columns(|sql, binds| query(self.store, sql, binds))
    }

    /// The events that the store passed over, in the store's order.
    pub fn passed_over(&self) -> Result<Vec<PassedOver>, String> {
        tables::passed_over(|sql, binds| query(self.store, sql, binds))
    }

    /// The client id of the copy that this read reads, the host's own,
    /// which marks each act passed over that this host took.
    pub fn client(&self) -> &str {
        self.store.client_id()
    }

    /// Each approval of each bolt, by bolt and in the store's order.
    pub fn approvals(&self) -> Result<Vec<ApprovalColumns>, String> {
        tables::approvals(|sql, binds| query(self.store, sql, binds))
    }

    /// Each answer of each part, by proposal and in the store's order.
    pub fn part_answers(&self) -> Result<Vec<PartAnswerColumns>, String> {
        tables::part_answers(|sql, binds| query(self.store, sql, binds))
    }

    /// The signed acts of the store's log, each checked, with what the next
    /// act names.
    pub fn acts(&self) -> Result<Acts, String> {
        let leader = self.store.leader().ok_or_else(|| self.shut())?;
        let db = leader.db().lock().map_err(|_| self.poisoned())?;
        let mut statement = db
            .eventlog_conn()
            .prepare(
                "SELECT seqNumGlobal, parentSeqNumGlobal, name, argsJson, clientId, sessionId \
                 FROM eventlog WHERE seqNumClient = 0 ORDER BY seqNumGlobal",
            )
            .map_err(|error| self.unread(error))?;
        let log = statement
            .query_map([], |row| {
                Ok(weir_tree::Event {
                    number: row.get::<_, i64>(0)?.unsigned_abs(),
                    parent: row.get::<_, i64>(1)?.unsigned_abs(),
                    name: row.get(2)?,
                    args: Value::String(row.get(3)?),
                    client: row.get(4)?,
                    session: row.get(5)?,
                })
            })
            .and_then(Iterator::collect::<Result<Vec<_>, _>>)
            .map_err(|error| self.unread(error))?;
        let log = log.into_iter().map(|mut event| {
            let read = event.args.as_str().map(serde_json::from_str);
            event.args = read.and_then(Result::ok).unwrap_or_default();
            event
        });
        Ok(Acts::of(self.drive.as_str(), log))
    }

    /// How many events the store's log holds.
    pub fn count(&self) -> Result<u64, String> {
        let leader = self.store.leader().ok_or_else(|| self.shut())?;
        let db = leader.db().lock().map_err(|_| self.poisoned())?;
        let count = db
            .eventlog_conn()
            .query_row("SELECT count(*) FROM eventlog", [], |row| {
                row.get::<_, i64>(0)
            })
            .map_err(|error| self.unread(error))?;
        Ok(u64::try_from(count).unwrap_or_default())
    }

    /// The number of the newest yes of the store's log, or 0: the last
    /// answer that approves, of a proposal or of a part, or approval of a
    /// bolt.
    pub fn newest_yes(&self) -> Result<i64, String> {
        let leader = self.store.leader().ok_or_else(|| self.shut())?;
        let db = leader.db().lock().map_err(|_| self.poisoned())?;
        let answers = listed(&[WHOLE_ANSWERS, PART_ANSWERS].concat());
        let approvals = listed(&[v2::BoltApproved::NAME]);
        let newest = format!(
            "SELECT coalesce(max(seqNumGlobal), 0) FROM eventlog WHERE name IN ({approvals}) \
             OR (name IN ({answers}) AND json_extract(argsJson, '$.answer') = 'approved')"
        );
        db.eventlog_conn()
            .query_row(&newest, [], |row| row.get::<_, i64>(0))
            .map_err(|error| self.unread(error))
    }

    /// The arguments of the last event of the store's log named `name`
    /// whose field `field` is the text `value`, as the log holds them; none
    /// where no event is.
    pub fn event(&self, name: &str, field: &str, value: &str) -> Result<Option<Value>, String> {
        Ok(self.events(name, field, value)?.pop())
    }

    /// The arguments of each event of the store's log named `name` whose
    /// field `field` is the text `value`, in the store's order.
    pub fn events(&self, name: &str, field: &str, value: &str) -> Result<Vec<Value>, String> {
        let leader = self.store.leader().ok_or_else(|| self.shut())?;
        let db = leader.db().lock().map_err(|_| self.poisoned())?;
        let mut statement = db
            .eventlog_conn()
            .prepare(
                "SELECT argsJson FROM eventlog WHERE name = ?1 ORDER BY seqNumGlobal, seqNumClient",
            )
            .map_err(|error| self.unread(error))?;
        let written = statement
            .query_map([name], |row| row.get::<_, String>(0))
            .and_then(Iterator::collect::<Result<Vec<String>, _>>)
            .map_err(|error| self.unread(error))?;
        let mut found = Vec::new();
        for text in written {
            let args: Value = serde_json::from_str(&text).map_err(|error| {
                format!(
                    "an event {name} of {}'s log does not read: {error}",
                    self.store.id()
                )
            })?;
            if args.get(field).and_then(Value::as_str) == Some(value) {
                found.push(args);
            }
        }
        Ok(found)
    }

    /// The unit of `units` that landed last and the revision at which it
    /// landed: the `unit` and `revision` of the last `v1.UnitMerged` or
    /// `v2.UnitMerged`, the names of `MERGES`, of one of `units` in the
    /// store's order that the rules took, passing over each that they
    /// refused; none where none of them merged.
    pub fn landed(&self, units: &[&str]) -> Result<Option<(String, String)>, String> {
        let mut found = None;
        for (_, args) in self.taken(&MERGES)? {
            let unit = args.get("unit").and_then(Value::as_str);
            let revision = args.get("revision").and_then(Value::as_str);
            if let (Some(unit), Some(revision)) = (unit, revision) {
                if units.contains(&unit) {
                    found = Some((unit.to_owned(), revision.to_owned()));
                }
            }
        }
        Ok(found)
    }

    /// The position in flume's store of the drive that this store's runs
    /// were read to: the greatest `seq` of the events of the store's log
    /// that [`RUNS`] names, or 0 where it holds none
    /// (a-reader-keeps-its-own-position).
    pub fn position(&self) -> Result<i64, String> {
        let leader = self.store.leader().ok_or_else(|| self.shut())?;
        let db = leader.db().lock().map_err(|_| self.poisoned())?;
        db.eventlog_conn()
            .query_row(
                &format!(
                    "SELECT coalesce(max(json_extract(argsJson, '$.seq')), 0) FROM eventlog WHERE name IN ({})",
                    listed(&RUNS)
                ),
                [],
                |row| row.get::<_, i64>(0),
            )
            .map_err(|error| self.unread(error))
    }

    /// The place and the branch of each started unit, and when each queued
    /// unit entered the plan: the `at` of the `v1.UnitAdded` that added it,
    /// or of the last answer, of those that the rules took, of the proposal
    /// whose yes made it; and why nothing starts one whose approval does not
    /// verify.
    pub fn runs(&self) -> Result<Runs, String> {
        let mut added: BTreeMap<String, String> = BTreeMap::new();
        for (_, args) in self.taken(&[v1::UnitAdded::NAME])? {
            if let (Some(unit), Some(at)) = (args["unit"]["id"].as_str(), args["at"].as_str()) {
                added.insert(unit.to_owned(), at.to_owned());
            }
        }
        let mut answered: BTreeMap<String, String> = BTreeMap::new();
        for (_, args) in self.taken(&[WHOLE_ANSWERS, PART_ANSWERS].concat())? {
            if let (Some(proposal), Some(at)) = (args["proposal"].as_str(), args["at"].as_str()) {
                answered.insert(proposal.to_owned(), at.to_owned());
            }
        }
        let acts = self.acts()?;
        let mut runs = Runs::default();
        for bolt in self.standing()?.plan.bolts {
            let mut refused = bolt.approvals;
            refused.retain(|each| !acts.is_approved(&bolt.bolt, &each.artifact, &each.approver));
            if let Some(why) = acts.unverified_bolt(&bolt.bolt) {
                runs.unverified_bolts.insert(bolt.bolt.clone(), why);
            }
            if !refused.is_empty() {
                runs.refused_approvals.insert(bolt.bolt, refused);
            }
        }
        for unit in tables::unit_columns(|sql, binds| query(self.store, sql, binds))? {
            match unit.state {
                UnitState::Started => {
                    let (Some(place), Some(branch)) = (unit.place, unit.branch) else {
                        return Err(format!(
                            "{} holds the unit {} started in no place or from no branch",
                            self.store.id(),
                            unit.unit
                        ));
                    };
                    runs.started.insert(unit.unit, Started { place, branch });
                }
                UnitState::Queued => {
                    let at = match &unit.proposal {
                        Some(proposal) => answered.get(proposal),
                        None => added.get(&unit.unit),
                    };
                    let at = at.ok_or_else(|| {
                        format!(
                            "{}'s log holds no event that added the unit {}",
                            self.store.id(),
                            unit.unit
                        )
                    })?;
                    let why = acts.unverified_unit(&unit.unit);
                    if let Some(why) = why {
                        runs.unverified.insert(unit.unit.clone(), why);
                    }
                    runs.entered.insert(unit.unit, at.clone());
                }
                UnitState::Merged | UnitState::Dropped => {}
            }
        }
        Ok(runs)
    }

    /// Each bolt that merged, by its close, the newest last.
    pub fn merged(&self) -> Result<Vec<MergedBolt>, String> {
        let closes = self.taken(&[v1::BoltClosed::NAME])?;
        let closes = closes.into_iter().map(|(name, args)| {
            serde_json::from_value(args).map_err(|error| {
                format!(
                    "an event {name} of {}'s log does not read: {error}",
                    self.store.id()
                )
            })
        });
        closes.collect()
    }

    /// Each event of the store's log that `names` names and the rules took,
    /// by its name and its arguments, in the store's order.
    fn taken(&self, names: &[&str]) -> Result<Vec<(String, Value)>, String> {
        let refused: Vec<i64> = self
            .passed_over()?
            .into_iter()
            .map(|passed| passed.number)
            .collect();
        let leader = self.store.leader().ok_or_else(|| self.shut())?;
        let db = leader.db().lock().map_err(|_| self.poisoned())?;
        let mut statement = db
            .eventlog_conn()
            .prepare(&format!(
                "SELECT seqNumGlobal, name, argsJson FROM eventlog WHERE name IN ({}) ORDER BY seqNumGlobal, seqNumClient",
                listed(names)
            ))
            .map_err(|error| self.unread(error))?;
        let written = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })
            .and_then(Iterator::collect::<Result<Vec<_>, _>>)
            .map_err(|error| self.unread(error))?;
        written
            .into_iter()
            .filter(|(number, _, _)| !refused.contains(number))
            .map(|(_, name, text)| match serde_json::from_str(&text) {
                Ok(args) => Ok((name, args)),
                Err(error) => Err(format!(
                    "an event {name} of {}'s log does not read: {error}",
                    self.store.id()
                )),
            })
            .collect()
    }

    /// Why the store's log is not read: the store is shut.
    fn shut(&self) -> String {
        format!("{} is shut", self.store.id())
    }

    /// Why the store's log is not read: a read of it panicked.
    fn poisoned(&self) -> String {
        format!("{}'s log is held by a read that failed", self.store.id())
    }

    /// Why the store's log is not read: `error`.
    fn unread(&self, error: impl std::fmt::Display) -> String {
        format!("{} does not read its log: {error}", self.store.id())
    }
}

impl DriveStore {
    /// The store of `drive` in the data folder `data` or the state folder
    /// `state`, each none where it is unknown, synced where an account of
    /// `accounts` names the drive, and opened with the build `build`. A
    /// folder that is unknown refuses each read and each write, naming it.
    pub fn new(
        data: Option<PathBuf>,
        state: Option<PathBuf>,
        drive: DriveId,
        accounts: Option<Accounts>,
        build: Build,
    ) -> DriveStore {
        let unknown = |folder: &str, variable: &str| {
            format!(
                "Rollway's {folder} folder is unknown: neither {variable} nor HOME names a folder"
            )
        };
        let folders = match (data, state) {
            (Some(data), Some(state)) => Ok(Folders { data, state }),
            (None, _) => Err(unknown("data", "XDG_DATA_HOME")),
            (_, None) => Err(unknown("state", "XDG_STATE_HOME")),
        };
        DriveStore {
            folders,
            drive,
            accounts,
            build,
            held_for: weir_bounded::TRY_FOR,
            push_for: PUSH_FOR,
        }
    }

    /// The store of `drive` on this host: in Rollway's data folder,
    /// `$XDG_DATA_HOME/rollway`, else `~/.local/share/rollway`, or its state
    /// folder, `$XDG_STATE_HOME/rollway`, else `~/.local/state/rollway`,
    /// synced through flume's accounts, `$XDG_CONFIG_HOME/flume/accounts`,
    /// else `~/.config/flume/accounts`, and opened with the build `build`.
    pub fn of_host(drive: DriveId, build: Build) -> DriveStore {
        let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
        let home = var("HOME");
        let (data, state, config) = (
            var("XDG_DATA_HOME"),
            var("XDG_STATE_HOME"),
            var("XDG_CONFIG_HOME"),
        );
        DriveStore::new(
            open::data_folder(data.as_deref(), home.as_deref()),
            open::state_folder(state.as_deref(), home.as_deref()),
            drive,
            open::accounts_folder(config.as_deref(), home.as_deref())
                .map(|folder| Accounts::at(&folder)),
            build,
        )
    }

    /// The same store, whose opening tries again for `held_for` while
    /// another process holds it, and whose write waits `push_for` for its
    /// push: shorter waits for a test.
    pub fn waiting(self, held_for: Duration, push_for: Duration) -> DriveStore {
        DriveStore {
            held_for,
            push_for,
            ..self
        }
    }

    /// Rollway's state folder, or none where it or the data folder is
    /// unknown.
    pub fn state(&self) -> Option<&Path> {
        Some(&self.folders.as_ref().ok()?.state)
    }

    /// The folder of the drive's run in Rollway's state folder, or why that
    /// one is unknown.
    pub fn run(&self) -> Result<Folder, String> {
        let folders = self.folders.as_ref().map_err(String::clone)?;
        Ok(Folder::of(&folders.state, &self.drive))
    }

    /// The store's drive.
    pub fn drive(&self) -> &DriveId {
        &self.drive
    }

    /// The `host.toml` that attaches the store to the cloud, or none where
    /// the drive has no cloud.
    pub fn syncing(&self) -> Option<PathBuf> {
        self.accounts.as_ref()?.naming(&self.drive)
    }

    /// The store's id, `rollway_<drive>`.
    pub fn id(&self) -> String {
        open::store_id(&self.drive)
    }

    /// Opens the store on the current runtime, with its build, trying
    /// again while another process holds it, for up to `held_for`; why
    /// where it does not open.
    async fn opened(&self) -> Result<Holding, String> {
        let folders = self.folders.clone()?;
        let attached = self
            .accounts
            .as_ref()
            .and_then(|accounts| accounts.attached(&self.drive));
        let (tasks, stop) = (TaskTracker::new(), CancellationToken::new());
        let started = Instant::now();
        let opened = loop {
            let tried = open::open(
                &folders,
                self.build.clone(),
                &self.drive,
                attached.clone(),
                &tasks,
                stop.child_token(),
            )
            .await;
            match tried {
                Err(OpenError::Held(_) | OpenError::LiveStoreHeld { .. })
                    if started.elapsed() < self.held_for =>
                {
                    tokio::time::sleep(LOOKS_EVERY).await;
                }
                Err(OpenError::Held(_) | OpenError::LiveStoreHeld { .. }) => {
                    break Err(format!(
                        "another process holds {}, after {} seconds",
                        self.id(),
                        self.held_for.as_secs()
                    ));
                }
                Err(error) => break Err(error.to_string()),
                Ok(store) => break Ok(store),
            }
        };
        match opened {
            Ok(store) => Ok(Holding { store, tasks, stop }),
            Err(why) => {
                stop.cancel();
                tasks.close();
                tasks.wait().await;
                Err(why)
            }
        }
    }

    /// Writes `event` alone: the write of [`DriveStore::write_all`] with one
    /// event.
    pub async fn write(&self, event: &Event) -> Result<(), WriteError> {
        self.write_all(std::slice::from_ref(event)).await
    }

    /// Writes `events` together: it opens the store, reads the plan and its
    /// proposals at the head of the host's copy once, and judges each
    /// event's act in order against what the acts before it in the write
    /// leave. Where the rules refuse one, or a signed act does not verify
    /// at the head, it commits nothing and gives the
    /// first refusal; where they take each, it commits every event in one
    /// commit, waits once for their push where the store has a backend, and
    /// shuts the store. A write of no event opens no store.
    pub async fn write_all(&self, events: &[Event]) -> Result<(), WriteError> {
        if events.is_empty() {
            return Ok(());
        }
        let mut inputs = Vec::with_capacity(events.len());
        let mut acts = Vec::with_capacity(events.len());
        for event in events {
            inputs.push(event.input().map_err(|refused| {
                WriteError::Failed(format!("{} is refused: {refused}", event.name()))
            })?);
            acts.push(
                Act::from_event(event.name(), event.args()).map_err(|unreadable| {
                    WriteError::Failed(match unreadable {
                        Unreadable::NoAct(name) => format!("{name} is no act that the rules judge"),
                        Unreadable::Args(name, why) => format!("{name} does not read: {why}"),
                    })
                })?,
            );
        }
        let holding = self.opened().await.map_err(WriteError::Failed)?;
        let store = &holding.store;
        let written = async {
            let mut standing = tables::standing(|sql, binds| query(store, sql, binds))
                .map_err(WriteError::Failed)?;
            for (event, act) in acts.iter().enumerate() {
                judge(&mut standing, act)
                    .map_err(|refusal| WriteError::Refused { event, refusal })?;
            }
            if events.iter().any(|event| signed::is_signed(&event.args())) {
                let drive = &self.drive;
                let acts = Reading { store, drive }.acts();
                let mut acts = acts.map_err(WriteError::Failed)?;
                for event in events {
                    let args = event.args();
                    if signed::is_signed(&args) {
                        let checked = acts.check(event.name(), &args).verifies;
                        checked.map_err(|why| {
                            WriteError::Failed(format!(
                                "{} is not written, so run the command again if the store changed meanwhile: {why}",
                                event.name()
                            ))
                        })?;
                    }
                    acts.judge(event.name(), &args);
                }
            }
            store
                .commit(inputs)
                .await
                .map_err(|error| WriteError::Failed(error.to_string()))?;
            self.wait_for_push(store).await;
            Ok(())
        }
        .await;
        holding.shut().await;
        written
    }

    /// Reads the plan and its proposals that the host's copy holds, and the
    /// events that it passed over, in the store's order, and shuts the
    /// store.
    pub async fn read(&self) -> Result<(Standing, Vec<PassedOver>), String> {
        let holding = self.opened().await?;
        let store = &holding.store;
        let read = tables::standing(|sql, binds| query(store, sql, binds)).and_then(|standing| {
            tables::passed_over(|sql, binds| query(store, sql, binds))
                .map(|passed| (standing, passed))
        });
        holding.shut().await;
        read
    }

    /// Opens the store, gives it to `read`, and shuts it: a command's one
    /// read, which holds the store no longer than `read` runs.
    pub async fn reading<T>(
        &self,
        read: impl FnOnce(&Reading<'_>) -> Result<T, String>,
    ) -> Result<T, String> {
        let holding = self.opened().await?;
        let read = read(&Reading {
            store: &holding.store,
            drive: &self.drive,
        });
        holding.shut().await;
        read
    }

    /// Waits up to `push_for` for none of the store's events to wait on the
    /// cloud, where the store has a backend.
    async fn wait_for_push(&self, store: &OpenStore) {
        let started = Instant::now();
        while waiting(store) > 0 && started.elapsed() < self.push_for {
            tokio::time::sleep(LOOKS_EVERY).await;
        }
    }
}

/// `names` as a list of SQL literals.
fn listed(names: &[&str]) -> String {
    let literals: Vec<String> = names
        .iter()
        .map(|name| super::literal(&SqlValue::Text((*name).to_owned())))
        .collect();
    literals.join(", ")
}

/// How many of the store's events wait on the cloud: none with no backend.
fn waiting(store: &OpenStore) -> usize {
    match store.health() {
        SyncHealth::NoBackend => 0,
        SyncHealth::Cloud(sync) => sync.waiting,
    }
}

#[cfg(test)]
mod tests {
    use rollway_rules::Rule;
    use serde_json::json;
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::drive::local;
    use crate::store::open::tests::{
        accounts, attach, attach_as_written, build, folders, ROLLWAYS, UNLISTED,
    };
    use crate::store::open::Build;
    use crate::store::tables::tests::{
        bolt_owned, client_of, id, logged, proposal_made, unit, AT, CLAIM, PLACE, ROLLWAY,
        SIGNATURE,
    };
    use crate::store::tables::Reason;

    /// The `v1.ProposalMade` of the proposal `n` for `repository`, which
    /// makes one bolt with one unit.
    fn proposal(n: u8, repository: &str) -> Event {
        let (bolt, made) = (id(0xb0 + n), id(0xc0 + n));
        let mut args = proposal_made(&id(0xa0 + n), &bolt, &[unit(&made, &bolt, "one", &[])]);
        args["repositories"] = json!([repository]);
        args["bolts"][0]["repository"] = json!(repository);
        args["units"][0]["repository"] = json!(repository);
        Event::read("v1.ProposalMade", args).unwrap()
    }

    /// The drive `local`'s store in the kit's data folder or state folder.
    fn local_store(kit: &Kit) -> DriveStore {
        DriveStore::new(
            Some(kit.data().to_path_buf()),
            Some(kit.state().to_path_buf()),
            local(),
            None,
            build(),
        )
    }

    /// The drive's store, opened apart from a `DriveStore`, as another
    /// process holds it.
    async fn held(kit: &Kit, drive: &DriveId) -> OpenStore {
        open::open(
            &folders(kit),
            build(),
            drive,
            None,
            kit.tasks().tracker(),
            kit.tasks().token().child_token(),
        )
        .await
        .unwrap_or_else(|error| panic!("the store did not open: {error}"))
    }

    /// The name of each event that the drive's store logs, read once it is
    /// open again.
    async fn names(kit: &Kit, drive: &DriveId) -> Vec<String> {
        let store = held(kit, drive).await;
        let names = logged(&store);
        store.shut().await.unwrap();
        names
    }

    fn names_of(events: &[&Event]) -> Vec<String> {
        events
            .iter()
            .map(|event| event.name().to_string())
            .collect()
    }

    /// An act written to the drive `local`, which no account's `host.toml`
    /// names: `stores/rollway_local/` of the data folder holds the store,
    /// the state folder holds none, and the store holds the act's event
    /// (a-host-with-no-account-keeps-each-of-its-drives-on-the-host).
    #[test]
    fn the_local_drives_store() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            assert_eq!(store.id(), "rollway_local");
            let made = proposal(1, ROLLWAY);
            store.write(&made).await.unwrap();
            assert!(kit.data().join("stores/rollway_local").is_dir());
            assert!(!kit.state().join("stores/rollway_local").exists());
            assert_eq!(names(&kit, &local()).await, names_of(&[&made]));
        });
    }

    /// A proposal for `boomdrivedev/rollway` written while a proposal that
    /// covers it waits: refused under `repository-waits`, and the store
    /// holds the events that it held before.
    #[test]
    fn a_refused_act() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            let first = proposal(1, ROLLWAY);
            store.write(&first).await.unwrap();
            match store.write(&proposal(2, ROLLWAY)).await {
                Err(WriteError::Refused { event: 0, refusal }) => {
                    assert_eq!(refusal.rule, Rule::RepositoryWaits);
                    assert!(refusal.words.contains(&id(0xa1)), "{}", refusal.words);
                }
                other => panic!("the write answered {other:?}"),
            }
            assert_eq!(names(&kit, &local()).await, names_of(&[&first]));
            let (standing, passed) = store.read().await.unwrap();
            assert_eq!(standing.proposals.len(), 1);
            assert_eq!(passed, Vec::new());
        });
    }

    /// A proposal written to an empty store: the store holds one
    /// `v1.ProposalMade`, and its tables hold the proposal, waiting.
    #[test]
    fn a_taken_act() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            store.write(&proposal(1, ROLLWAY)).await.unwrap();
            assert_eq!(names(&kit, &local()).await, ["v1.ProposalMade"]);
            let (standing, passed) = store.read().await.unwrap();
            assert_eq!(standing.proposals.len(), 1, "{standing:?}");
            assert_eq!(standing.proposals[0].proposal, id(0xa1));
            assert!(standing.proposals[0].waits());
            assert_eq!(passed, Vec::new());
        });
    }

    /// The `v5.BoltOwnerSet` of the bolt of the proposal `n`, under
    /// `repository`, owned by `mbr-ada` as the drive's member.
    fn owner(n: u8, repository: &str) -> Event {
        let bolt = id(0xb0 + n);
        let mut args = bolt_owned(
            &bolt,
            &format!("bolt/bolt-{bolt}"),
            Some("mbr-ada"),
            "drive",
            None,
            AT,
        );
        args["repository"] = json!(repository);
        Event::read("v5.BoltOwnerSet", args).unwrap()
    }

    /// A write of a proposal that makes a bolt, then that bolt's owner set
    /// under another repository: refused under
    /// `bolt-of-another-repository`, naming its second event, and the store
    /// holds the events that it held before.
    #[test]
    fn a_write_whose_second_act_is_refused() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            let first = proposal(2, "boomdrivedev/boom");
            store.write(&first).await.unwrap();
            let write = [proposal(1, ROLLWAY), owner(1, "boomdrivedev/boom")];
            match store.write_all(&write).await {
                Err(WriteError::Refused { event: 1, refusal }) => {
                    assert_eq!(refusal.rule, Rule::BoltOfAnotherRepository);
                    assert!(refusal.words.contains(&id(0xb1)), "{}", refusal.words);
                }
                other => panic!("the write answered {other:?}"),
            }
            assert_eq!(names(&kit, &local()).await, names_of(&[&first]));
            let (standing, passed) = store.read().await.unwrap();
            assert_eq!(standing.proposals.len(), 1, "{standing:?}");
            assert_eq!(standing.owners, Vec::new());
            assert_eq!(passed, Vec::new());
        });
    }

    /// A write of a proposal that makes a bolt, then that bolt's owner, to
    /// an empty store: the store holds the `v1.ProposalMade` and then the
    /// `v5.BoltOwnerSet`, and its tables hold the proposal waiting and the
    /// bolt's owner.
    #[test]
    fn a_proposal_and_its_bolts_owner_in_one_write() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            let write = [proposal(1, ROLLWAY), owner(1, ROLLWAY)];
            store.write_all(&write).await.unwrap();
            assert_eq!(
                names(&kit, &local()).await,
                ["v1.ProposalMade", "v5.BoltOwnerSet"]
            );
            let (standing, passed) = store.read().await.unwrap();
            assert_eq!(standing.proposals.len(), 1, "{standing:?}");
            assert!(standing.proposals[0].waits());
            assert_eq!(
                standing.owners,
                [rollway_rules::Owner {
                    bolt: id(0xb1),
                    owner: Some("mbr-ada".to_owned()),
                    from: rollway_rules::OwnerSource::Drive,
                    intent: None,
                }]
            );
            assert_eq!(passed, Vec::new());
        });
    }

    /// A proposal made, changed and approved: the one read, run while the
    /// store is open, counts a log of three events, gives the proposal's
    /// place, reasons and answer as they were written, and the arguments of
    /// its `v1.ProposalAnswered` from the log whole; and the store is shut
    /// after it.
    #[test]
    fn a_read_of_the_log_and_a_proposals_columns() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            let (made, unit) = (id(0xa1), id(0xc1));
            store.write(&proposal(1, ROLLWAY)).await.unwrap();
            let change = json!({
                "proposal": made,
                "number": 1,
                "change": {"act": "points", "unit": unit, "points": 5},
                "place": PLACE,
                "signature": null,
                "at": AT,
            });
            let changed = Event::read("v1.ProposalChanged", change).unwrap();
            store.write(&changed).await.unwrap();
            let answer = json!({
                "proposal": made,
                "answer": "approved",
                "changes": 1,
                "units": [{"unit": unit, "claims": [CLAIM]}],
                "notes": "Yes.",
                "signature": SIGNATURE,
                "at": AT,
            });
            let answered = Event::read("v1.ProposalAnswered", answer.clone()).unwrap();
            store.write(&answered).await.unwrap();

            let (count, columns, logged, none) = store
                .reading(|reading| {
                    Ok((
                        reading.count()?,
                        reading.proposals()?,
                        reading.event(v1::ProposalAnswered::NAME, "proposal", &made)?,
                        reading.event(v1::ProposalAnswered::NAME, "proposal", &id(0xa2))?,
                    ))
                })
                .await
                .unwrap();
            assert_eq!(count, 3);
            assert_eq!(columns.len(), 1, "{columns:?}");
            let columns = &columns[0];
            assert_eq!(columns.proposal, made);
            assert_eq!(columns.place.as_deref(), Some(PLACE));
            assert_eq!(columns.point, Some(7));
            assert_eq!(
                columns.reasons,
                [
                    Reason {
                        why: "asked".into(),
                        link: None
                    },
                    Reason {
                        why: "not-holding".into(),
                        link: Some(CLAIM.into())
                    },
                ]
            );
            assert_eq!(columns.changes, Some(1));
            assert_eq!(columns.notes.as_deref(), Some("Yes."));
            assert_eq!(columns.signature.as_deref(), Some(SIGNATURE));
            assert_eq!(logged, Some(answer));
            assert_eq!(none, None);
            assert_eq!(names(&kit, &local()).await.len(), 3, "the store is shut");
        });
    }

    /// A second proposal for `boomdrivedev/rollway`, committed with no judge
    /// while the first waits: the one read gives that event passed over
    /// under `repository-waits`, with the store's client id, its proposal
    /// and its place; and `client()` is the text of the file `client-id` of
    /// the store's folder.
    #[test]
    fn a_read_of_the_acts_passed_over() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            store.write(&proposal(1, ROLLWAY)).await.unwrap();
            let copy = held(&kit, &local()).await;
            copy.commit(vec![proposal(2, ROLLWAY).input().unwrap()])
                .await
                .unwrap();
            copy.shut().await.unwrap();
            drop(copy);

            let (client, passed) = store
                .reading(|reading| Ok((reading.client().to_string(), reading.passed_over()?)))
                .await
                .unwrap();
            assert_eq!(client, client_of(kit.data()));
            assert_eq!(client.len(), 32, "{client}");
            assert_eq!(passed.len(), 1, "{passed:?}");
            assert_eq!(
                passed[0],
                PassedOver {
                    number: 2,
                    event: "v1.ProposalMade".into(),
                    rule: "repository-waits".into(),
                    words: passed[0].words.clone(),
                    client,
                    proposal: Some(id(0xa2)),
                    place: Some(PLACE.into()),
                    ..PassedOver::default()
                }
            );
            assert!(passed[0].words.contains(&id(0xa1)), "{}", passed[0].words);
        });
    }

    /// One write holds the drive's store, and a second write opens it: the
    /// second waits, writes its act once the first shuts the store, and the
    /// store holds both events.
    #[test]
    fn two_writes_at_once() {
        kit::run(Setup::default(), |kit| async move {
            let first = proposal(1, ROLLWAY);
            let second = proposal(2, "boomdrivedev/boom");
            let holder = held(&kit, &local()).await;
            let store = local_store(&kit);
            let waiting = {
                let second = second.clone();
                tokio::spawn(async move { store.write(&second).await })
            };
            tokio::time::sleep(Duration::from_secs(5)).await;
            assert!(!waiting.is_finished(), "the second write did not wait");
            holder.commit(vec![first.input().unwrap()]).await.unwrap();
            holder.shut().await.unwrap();
            drop(holder);
            waiting.await.unwrap().unwrap();
            assert_eq!(names(&kit, &local()).await, names_of(&[&first, &second]));
        });
    }

    /// Another process holds `rollway_local` for longer than 30 seconds:
    /// the write is refused, naming `rollway_local` and that another process
    /// holds it, and keeps nothing.
    #[test]
    fn a_store_held_past_the_wait() {
        kit::run(Setup::default(), |kit| async move {
            assert_eq!(weir_bounded::TRY_FOR, Duration::from_secs(30));
            let holder = held(&kit, &local()).await;
            let store = local_store(&kit);
            let started = Instant::now();
            match store.write(&proposal(1, ROLLWAY)).await {
                Err(WriteError::Failed(why)) => {
                    assert!(why.contains("another process holds rollway_local"), "{why}");
                }
                other => panic!("the write answered {other:?}"),
            }
            assert!(started.elapsed() >= weir_bounded::TRY_FOR);
            holder.shut().await.unwrap();
            drop(holder);
            assert_eq!(names(&kit, &local()).await, Vec::<String>::new());
        });
    }

    /// An act written to a drive that an account's `host.toml` names with
    /// Rollway's store not among the drive's stores: the write takes the act
    /// and waits for no push, and a read gives it.
    #[test]
    fn a_write_where_host_toml_lists_no_store() {
        for stores in UNLISTED {
            kit::run(Setup::default(), move |kit| async move {
                let accounts = accounts(&kit.state().join("accounts"));
                attach_as_written(accounts.folder(), "a", "d1", stores);
                let d1 = DriveId::new("d1").unwrap();
                assert!(accounts.attached(&d1).is_none(), "{stores:?}");
                let (data, state) = (kit.data().to_path_buf(), kit.state().to_path_buf());
                let store = DriveStore::new(Some(data), Some(state), d1, Some(accounts), build());
                let started = Instant::now();
                store.write(&proposal(1, ROLLWAY)).await.unwrap();
                assert!(started.elapsed() < PUSH_FOR, "{stores:?}");
                let (standing, _) = store.read().await.unwrap();
                assert_eq!(standing.proposals.len(), 1, "{stores:?}");
            });
        }
    }

    /// An act written to a drive that an account's `host.toml` names with
    /// `rollway` among its stores, while the cloud does not answer: the
    /// write takes the act once its wait of 30 seconds ends, and the host's
    /// copy holds its event, waiting to be pushed. The drive's new store
    /// lies in `stores/rollway_d1/` of the state folder, and the data folder
    /// holds none
    /// (a-tool-opens-its-store-for-a-drive-through-weir-resident).
    #[test]
    fn a_write_while_the_cloud_does_not_answer() {
        kit::run(Setup::default(), |kit| async move {
            assert_eq!(PUSH_FOR, Duration::from_secs(30));
            let accounts = accounts(&kit.state().join("accounts"));
            attach(accounts.folder(), "a", &[("d1", ROLLWAYS)]);
            let d1 = DriveId::new("d1").unwrap();
            let (data, state) = (kit.data().to_path_buf(), kit.state().to_path_buf());
            let synced = DriveStore::new(
                Some(data.clone()),
                Some(state.clone()),
                d1.clone(),
                Some(accounts.clone()),
                build(),
            );
            let made = proposal(1, ROLLWAY);
            let started = Instant::now();
            synced.write(&made).await.unwrap();
            assert!(started.elapsed() >= PUSH_FOR, "{:?}", started.elapsed());
            assert!(state.join("stores/rollway_d1").is_dir());
            assert!(!data.join("stores/rollway_d1").exists());

            let copy = open::open(
                &folders(&kit),
                build(),
                &d1,
                accounts.attached(&d1),
                kit.tasks().tracker(),
                kit.tasks().token().child_token(),
            )
            .await
            .unwrap();
            match copy.health() {
                SyncHealth::Cloud(sync) => assert_eq!(sync.waiting, 1, "{sync:?}"),
                other => panic!("d1's store has the health {other:?}"),
            }
            assert_eq!(logged(&copy), names_of(&[&made]));
            copy.shut().await.unwrap();
            drop(copy);
            let on_host = DriveStore::new(Some(data), Some(state), d1, None, build());
            let (standing, _) = on_host.read().await.unwrap();
            assert_eq!(standing.proposals.len(), 1);
        });
    }

    /// A store of `local` that one build opened takes an act and shuts;
    /// opened by another build, its tables give the plan that the store's
    /// events give, the act's proposal among its proposals
    /// (a-copy-names-its-build-by-the-default-of-an-empty-build-table,
    /// every-copy-of-a-stores-tables-names-the-build-that-filled-them).
    #[test]
    fn tables_that_another_build_filled() {
        kit::run(Setup::default(), |kit| async move {
            let opened = |build: Build| {
                let folders = folders(&kit);
                let kit = kit.clone();
                async move {
                    open::open(
                        &folders,
                        build,
                        &local(),
                        None,
                        kit.tasks().tracker(),
                        kit.tasks().token().child_token(),
                    )
                    .await
                    .unwrap_or_else(|error| panic!("the store did not open: {error}"))
                }
            };
            let made = proposal(1, ROLLWAY);
            let first = opened(Build::new("one", "the first build")).await;
            first.commit(vec![made.input().unwrap()]).await.unwrap();
            first.shut().await.unwrap();
            drop(first);

            let second = opened(Build::new("two", "the second build")).await;
            let standing = tables::standing(|sql, binds| query(&second, sql, binds)).unwrap();
            second.shut().await.unwrap();
            let proposals: Vec<&str> = standing
                .proposals
                .iter()
                .map(|proposal| proposal.proposal.as_str())
                .collect();
            assert_eq!(proposals, [id(0xa1)], "{standing:?}");
        });
    }

    /// The state folder holds `d1`'s store, opened synced, with an act's
    /// event, and no account's `host.toml` names `d1`: a read of `d1` gives
    /// the plan with that act, from the store in the state folder, and the
    /// data folder holds no store of `d1`
    /// (a-tool-opens-its-store-for-a-drive-through-weir-resident).
    #[test]
    fn a_store_that_the_state_folder_holds() {
        kit::run(Setup::default(), |kit| async move {
            let accounts = accounts(&kit.state().join("accounts"));
            attach(accounts.folder(), "a", &[("d1", ROLLWAYS)]);
            let d1 = DriveId::new("d1").unwrap();
            let made = proposal(1, ROLLWAY);
            let synced = open::open(
                &folders(&kit),
                build(),
                &d1,
                accounts.attached(&d1),
                kit.tasks().tracker(),
                kit.tasks().token().child_token(),
            )
            .await
            .unwrap();
            assert_eq!(synced.folder(), kit.state().join("stores/rollway_d1"));
            synced.commit(vec![made.input().unwrap()]).await.unwrap();
            synced.shut().await.unwrap();
            drop(synced);

            let on_host = DriveStore::new(
                Some(kit.data().to_path_buf()),
                Some(kit.state().to_path_buf()),
                d1,
                None,
                build(),
            );
            let (standing, _) = on_host.read().await.unwrap();
            assert_eq!(standing.proposals.len(), 1, "{standing:?}");
            assert_eq!(standing.proposals[0].proposal, id(0xa1));
            assert!(!kit.data().join("stores/rollway_d1").exists());
        });
    }

    /// The position is 0 over an empty log and over a log of version 1's
    /// runs, which carry no number, and the greatest number over a log of
    /// version 2's, whatever their order and though the rules passed over
    /// the event that carries it.
    #[test]
    fn the_position_is_the_greatest_number_of_a_run() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            let position = || store.reading(|reading| reading.position());
            assert_eq!(position().await, Ok(0));
            let unit = id(0xc1);
            let commit = |name: &'static str, mut args: Value| {
                args["unit"] = json!(unit);
                args["at"] = json!(AT);
                let event = Event::read(name, args).unwrap();
                let kit = kit.clone();
                async move {
                    let copy = held(&kit, &local()).await;
                    copy.commit(vec![event.input().unwrap()]).await.unwrap();
                    copy.shut().await.unwrap();
                }
            };
            let revision = "a".repeat(40);
            commit(
                "v1.UnitStarted",
                json!({"place": PLACE, "branch": "bolt/b"}),
            )
            .await;
            commit(
                "v1.UnitMerged",
                json!({"branch": "bolt/b", "revision": revision}),
            )
            .await;
            assert_eq!(position().await, Ok(0));
            commit(
                "v2.UnitStarted",
                json!({"place": PLACE, "branch": "bolt/b", "seq": 20}),
            )
            .await;
            assert_eq!(position().await, Ok(20));
            commit(
                "v2.UnitMerged",
                json!({"branch": "bolt/b", "revision": revision, "seq": 131}),
            )
            .await;
            commit("v2.UnitDropped", json!({"place": PLACE, "seq": 44})).await;
            assert_eq!(position().await, Ok(131));
        });
    }

    /// The events that the position selects are those of the generated list
    /// of names that the rules read as an act and whose schema has `seq`.
    #[test]
    fn the_position_selects_each_run_that_carries_a_number() {
        let schema = crate::check::schema().unwrap_or_else(|why| panic!("{why}"));
        let numbered: Vec<&str> = crate::events::NAMES
            .iter()
            .copied()
            .filter(|name| {
                let (version, event) = name.split_once('.').expect("a name v<N>.<Name>");
                let path = schema.join(version).join(format!("{event}.schema.json"));
                let file: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
                let is_act = Act::from_event(name, file["examples"][0].clone()).is_ok();
                is_act && file["properties"].get("seq").is_some()
            })
            .collect();
        let sorted = |mut names: Vec<&'static str>| {
            names.sort_unstable();
            names
        };
        assert_eq!(sorted(numbered), sorted(RUNS.to_vec()));
    }

    /// A unit of an approved proposal entered the plan at the approval, not
    /// at a later answer that the rules passed over; a unit that a member
    /// added, at its adding; and a unit of a proposal approved by parts, at
    /// the last part's answer. Once the first starts, the read gives its
    /// place and its branch.
    #[test]
    fn when_a_unit_entered_the_plan() {
        const BOOM: &str = "boomdrivedev/boom";
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            let write = |name: &'static str, args: Value| {
                let event = Event::read(name, args).unwrap();
                let store = store.clone();
                async move { store.write(&event).await.unwrap() }
            };
            let answered = |at: &str| {
                json!({
                    "proposal": id(0xa1),
                    "answer": "approved",
                    "changes": 0,
                    "units": [{"unit": id(0xc1), "claims": [CLAIM]}],
                    "notes": "",
                    "signature": SIGNATURE,
                    "at": at,
                })
            };
            store.write(&proposal(1, ROLLWAY)).await.unwrap();
            write("v1.ProposalAnswered", answered("2026-12-12T10:00:00Z")).await;
            let again = answered("2026-12-19T10:00:00Z");
            let again = Event::read("v1.ProposalAnswered", again).unwrap();
            let copy = held(&kit, &local()).await;
            copy.commit(vec![again.input().unwrap()]).await.unwrap();
            copy.shut().await.unwrap();
            drop(copy);

            write(
                "v1.UnitAdded",
                json!({
                    "unit": unit(&id(0xd1), &id(0xb1), "added", &[]),
                    "signature": SIGNATURE,
                    "at": "2026-12-13T10:00:00Z",
                }),
            )
            .await;

            // Two repositories' bolts, each the part of its own owner.
            let mut parted = proposal(2, BOOM).args();
            let mut second = proposal(3, "boomdrivedev/sluice").args();
            parted["repositories"] = json!([BOOM, "boomdrivedev/sluice"]);
            for list in ["bolts", "units"] {
                let other = second[list][0].take();
                parted[list].as_array_mut().unwrap().push(other);
            }
            write("v1.ProposalMade", parted).await;
            write(
                "v5.ProposalPartsSet",
                json!({
                    "proposal": id(0xa2),
                    "change": 0,
                    "parts": [
                        {"owner": "mbr-ada", "intents": [], "bolts": [id(0xb2)], "units": [id(0xc2)]},
                        {"owner": "mbr-sam", "intents": [], "bolts": [id(0xb3)], "units": [id(0xc3)]},
                    ],
                    "at": AT,
                }),
            )
            .await;
            for (owner, made, at) in [
                ("mbr-ada", 0xc2, "2026-12-14T10:00:00Z"),
                ("mbr-sam", 0xc3, "2026-12-15T10:00:00Z"),
            ] {
                write(
                    "v5.PartAnswered",
                    json!({
                        "proposal": id(0xa2),
                        "owner": owner,
                        "answer": "approved",
                        "changes": 0,
                        "units": [{"unit": id(made), "claims": [CLAIM]}],
                        "notes": "",
                        "signature": SIGNATURE,
                        "at": at,
                    }),
                )
                .await;
            }

            let runs = store.reading(|reading| reading.runs()).await.unwrap();
            assert_eq!(runs.started, BTreeMap::new());
            let entered = |unit: u8, at: &str| (id(unit), at.to_owned());
            assert_eq!(
                runs.entered,
                BTreeMap::from([
                    entered(0xc1, "2026-12-12T10:00:00Z"),
                    entered(0xc2, "2026-12-15T10:00:00Z"),
                    entered(0xc3, "2026-12-15T10:00:00Z"),
                    entered(0xd1, "2026-12-13T10:00:00Z"),
                ])
            );

            write(
                "v2.UnitStarted",
                json!({"unit": id(0xc1), "place": PLACE, "branch": "bolt/one", "at": AT, "seq": 3}),
            )
            .await;
            let runs = store.reading(|reading| reading.runs()).await.unwrap();
            assert_eq!(
                runs.started,
                BTreeMap::from([(
                    id(0xc1),
                    Started {
                        place: PLACE.to_owned(),
                        branch: "bolt/one".to_owned(),
                    }
                )])
            );
            assert!(!runs.entered.contains_key(&id(0xc1)));
        });
    }
}

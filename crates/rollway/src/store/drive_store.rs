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

use std::path::PathBuf;
use std::time::Duration;

use livestore_schema::Event as _;
use rollway_rules::{judge, Act, Refusal, Standing, Unreadable};
use serde_json::Value;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_resident::health::SyncHealth;
use weir_resident::store::{DriveId, OpenError, OpenStore};

use super::open::{self, Accounts, Folders};
use super::query;
use super::tables::{self, ApprovalColumns, PartAnswerColumns, PassedOver, ProposalColumns};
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
/// count of the store's log, each proposal's own columns, and an event of
/// the log by its name and a field's value
/// (a-rollway-command-opens-its-store-only-to-read-or-write-it).
pub struct Reading<'a> {
    store: &'a OpenStore,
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

    /// Each approval of each bolt, by bolt and in the store's order.
    pub fn approvals(&self) -> Result<Vec<ApprovalColumns>, String> {
        tables::approvals(|sql, binds| query(self.store, sql, binds))
    }

    /// Each answer of each part, by proposal and in the store's order.
    pub fn part_answers(&self) -> Result<Vec<PartAnswerColumns>, String> {
        tables::part_answers(|sql, binds| query(self.store, sql, binds))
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
        let refused: Vec<i64> = tables::passed_over(|sql, binds| query(self.store, sql, binds))?
            .into_iter()
            .map(|passed| passed.number)
            .collect();
        let leader = self.store.leader().ok_or_else(|| self.shut())?;
        let db = leader.db().lock().map_err(|_| self.poisoned())?;
        let marks = vec!["?"; MERGES.len()].join(", ");
        let mut statement = db
            .eventlog_conn()
            .prepare(&format!(
                "SELECT seqNumGlobal, argsJson FROM eventlog WHERE name IN ({marks}) ORDER BY seqNumGlobal, seqNumClient",
            ))
            .map_err(|error| self.unread(error))?;
        let written = statement
            .query_map(MERGES, |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })
            .and_then(Iterator::collect::<Result<Vec<(i64, String)>, _>>)
            .map_err(|error| self.unread(error))?;
        let mut found = None;
        for (number, text) in written {
            if refused.contains(&number) {
                continue;
            }
            let args: Value = serde_json::from_str(&text).map_err(|error| {
                format!(
                    "a unit's merge of {}'s log does not read: {error}",
                    self.store.id()
                )
            })?;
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
    /// `accounts` names the drive. A folder that is unknown refuses each
    /// read and each write, naming it.
    pub fn new(
        data: Option<PathBuf>,
        state: Option<PathBuf>,
        drive: DriveId,
        accounts: Option<Accounts>,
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
            held_for: weir_bounded::TRY_FOR,
            push_for: PUSH_FOR,
        }
    }

    /// The store of `drive` on this host: in Rollway's data folder,
    /// `$XDG_DATA_HOME/rollway`, else `~/.local/share/rollway`, or its state
    /// folder, `$XDG_STATE_HOME/rollway`, else `~/.local/state/rollway`,
    /// synced through flume's accounts, `$XDG_CONFIG_HOME/flume/accounts`,
    /// else `~/.config/flume/accounts`.
    pub fn of_host(drive: DriveId) -> DriveStore {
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

    /// The store's id, `rollway_<drive>`.
    pub fn id(&self) -> String {
        open::store_id(&self.drive)
    }

    /// Opens the store on the current runtime, with Rollway's build, trying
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
                open::build(),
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
    /// leave. Where the rules refuse one, it commits nothing and gives the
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
        accounts, attach, attach_as_written, folders, ROLLWAYS, UNLISTED,
    };
    use crate::store::open::Build;
    use crate::store::tables::tests::{
        bolt_owned, id, logged, proposal_made, unit, AT, CLAIM, PLACE, ROLLWAY, SIGNATURE,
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
        )
    }

    /// The drive's store, opened apart from a `DriveStore`, as another
    /// process holds it.
    async fn held(kit: &Kit, drive: &DriveId) -> OpenStore {
        open::open(
            &folders(kit),
            open::build(),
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

    /// The `v4.BoltOwned` of the bolt of the proposal `n`, under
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
        Event::read("v4.BoltOwned", args).unwrap()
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
    /// `v4.BoltOwned`, and its tables hold the proposal waiting and the
    /// bolt's owner.
    #[test]
    fn a_proposal_and_its_bolts_owner_in_one_write() {
        kit::run(Setup::default(), |kit| async move {
            let store = local_store(&kit);
            let write = [proposal(1, ROLLWAY), owner(1, ROLLWAY)];
            store.write_all(&write).await.unwrap();
            assert_eq!(
                names(&kit, &local()).await,
                ["v1.ProposalMade", "v4.BoltOwned"]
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
                let store = DriveStore::new(Some(data), Some(state), d1, Some(accounts));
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
            );
            let made = proposal(1, ROLLWAY);
            let started = Instant::now();
            synced.write(&made).await.unwrap();
            assert!(started.elapsed() >= PUSH_FOR, "{:?}", started.elapsed());
            assert!(state.join("stores/rollway_d1").is_dir());
            assert!(!data.join("stores/rollway_d1").exists());

            let copy = open::open(
                &folders(&kit),
                open::build(),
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
            let on_host = DriveStore::new(Some(data), Some(state), d1, None);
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
                open::build(),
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
            );
            let (standing, _) = on_host.read().await.unwrap();
            assert_eq!(standing.proposals.len(), 1, "{standing:?}");
            assert_eq!(standing.proposals[0].proposal, id(0xa1));
            assert!(!kit.data().join("stores/rollway_d1").exists());
        });
    }
}

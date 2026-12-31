//! One drive's store while `rollway host` leads it: open, served on the
//! resident's socket, its tables filled by the ledger that a command gave last.
//!
//! One lock is the drive's turn. A copy, an opening and a shut have the turn, and
//! nothing in it waits on a tool, on the cloud or on another holder of the store:
//! the ledger is read before it (a-call-that-can-wait-never-holds-a-queue). A
//! commit is weir's and takes no turn, since it names the event that it follows.
//! The resident makes no store.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::sync::watch;
use tokio::time::Instant;
use weir_resident::serve::Serving;
use weir_resident::store::{DriveId, OpenStore};
use weir_resident::tasks::Tasks;

use super::drive::Stores;
use super::log::Log;
use crate::ledger::Ledger;
use crate::store::drive_store::{Holding, Reading, Unopened};
use crate::store::held::{Dump, Held};
use crate::store::led::Handed;
use crate::store::{open, DriveStore};

/// How long an opening tries again while a command holds the store.
const HELD_FOR: Duration = Duration::from_secs(5);

/// How often it tries.
const LOOKS_EVERY: Duration = Duration::from_millis(100);

/// What fails, in the log, where timber says nothing: one for all drives, since one
/// process answers for each.
const TIMBER: &str = "this computer's own ledger";

/// What the log says of it.
const SAYS_NOTHING: &str = "timber host took the connection and gave no answer; it is asked again as a store is opened next";

/// The leads of the resident's drives, by the ids of their stores.
#[derive(Clone, Default)]
pub struct Leads(Arc<Mutex<BTreeMap<String, Arc<Lead>>>>);

impl Leads {
    fn held(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, Arc<Lead>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Answers for the store of `lead` by it from now on.
    pub fn add(&self, lead: &Arc<Lead>) {
        self.held()
            .insert(open::store_id(&lead.drive), lead.clone());
    }

    /// Answers for the store of `lead` no more, unless another lead of it came since.
    pub fn remove(&self, lead: &Arc<Lead>) {
        let id = open::store_id(&lead.drive);
        let mut held = self.held();
        if held.get(&id).is_some_and(|held| Arc::ptr_eq(held, lead)) {
            held.remove(&id);
        }
    }

    pub fn each(&self) -> Vec<Arc<Lead>> {
        self.held().values().cloned().collect()
    }

    /// The lead of the store `id`.
    pub fn of(&self, id: &str) -> Option<Arc<Lead>> {
        self.held().get(id).cloned()
    }
}

/// A launch or an end of flume's store: its number, and the id of the launch that it is
/// of, or none where its caller gave none.
pub type Record = (i64, Option<String>);

/// The lead of one drive's store.
pub struct Lead {
    pub drive: DriveId,
    pub stores: Stores,
    /// Serves the store while it is open.
    pub serving: Serving,
    pub tasks: Tasks,
    pub log: Arc<Log>,
    turn: tokio::sync::Mutex<Turn>,
    /// The ledger that a command gave last, and how it reads.
    given: Mutex<Option<(Handed, Arc<dyn Ledger>)>>,
    /// Each launch or end of flume's store that no look has read, by its number and the
    /// id of its launch.
    heard: Mutex<Vec<Record>>,
    /// Moves at each opening of the store, at its end, and at each word of news that
    /// came from elsewhere.
    news: watch::Sender<()>,
    /// Moves at each change that flume tells and that brought no new launch or end.
    changes: watch::Sender<()>,
}

/// What the holder of the turn has of the store.
#[derive(Default)]
struct Turn {
    led: Option<Arc<Led>>,
    /// Whether another process has the store until it gives it back.
    is_lent: bool,
    /// Whether the drive went, so that nothing opens its store again.
    is_over: bool,
}

/// The open store.
struct Led {
    of: DriveStore,
    holding: Holding,
    /// The `host.toml` that attached the store at its opening.
    host_toml: Option<PathBuf>,
}

/// A store at one moment, as a command reads it.
pub struct Copy {
    /// The client id of the resident's copy.
    pub client: String,
    /// How many of its events wait for the cloud.
    pub waiting: usize,
    /// What names the ledger that the tables count by.
    pub ledger: String,
    pub dump: Dump,
}

/// Why the lead gives no copy.
#[derive(Debug, PartialEq, Eq)]
pub enum NoCopy {
    /// It does not hold the store now.
    NotHeld,
    Failed(String),
}

impl Turn {
    /// Whether nothing is to be opened: the store is open as `host_toml` attaches
    /// it, or is not the resident's to open.
    fn is_kept(&self, host_toml: &Option<PathBuf>) -> bool {
        self.is_lent || self.is_over || self.open().is_some_and(|led| led.host_toml == *host_toml)
    }

    /// The open store, unless LiveStore shut it.
    fn open(&self) -> Option<&Arc<Led>> {
        let led = self.led.as_ref()?;
        led.holding.store().closed().is_none().then_some(led)
    }
}

impl Lead {
    /// The lead of `drive`, which holds no store yet.
    pub fn new(
        drive: DriveId,
        stores: Stores,
        serving: Serving,
        tasks: Tasks,
        log: Arc<Log>,
    ) -> Lead {
        Lead {
            drive,
            stores,
            serving,
            tasks,
            log,
            turn: tokio::sync::Mutex::default(),
            given: Mutex::default(),
            heard: Mutex::default(),
            news: watch::Sender::default(),
            changes: watch::Sender::default(),
        }
    }

    /// What moves at each opening of the store, at its end and at each
    /// [`Lead::tells`]. The store's own events move it not.
    pub fn news(&self) -> watch::Receiver<()> {
        self.news.subscribe()
    }

    /// Tells each caller that hears of news on the drive that there is some.
    pub fn tells(&self) {
        self.news.send_replace(());
    }

    /// What moves at each [`Lead::tells_runs`], which [`Lead::news`] does not.
    pub fn changes(&self) -> watch::Receiver<()> {
        self.changes.subscribe()
    }

    /// Tells the runs that wait on the drive of a change in flume that brought no new
    /// launch or end, so the resident makes no look for it.
    pub fn tells_runs(&self) {
        self.changes.send_replace(());
    }

    /// Keeps `records`, which flume's store gained, for the next look, and tells of them.
    pub fn hears_of(&self, records: Vec<Record>) {
        let mut heard = self.heard.lock().unwrap_or_else(PoisonError::into_inner);
        heard.extend(records);
        drop(heard);
        self.tells();
    }

    /// What flume's store gained since the last call of this.
    pub fn heard(&self) -> Vec<Record> {
        std::mem::take(&mut *self.heard.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Opens the store where one is here and is not open, and opens it again where
    /// another `host.toml` attaches it now, or none does, and where LiveStore shut it.
    /// The log says once why it does not open. While an account's `host.toml` does not
    /// read, the store stays as it is.
    pub async fn keeps(&self) {
        let failed = match self.opens().await {
            // A file that does not read says nothing of the store.
            None => return,
            Some(opened) => opened.err(),
        };
        // What a stop cut off is no failure of the store.
        if self.tasks.token().is_cancelled() {
            return;
        }
        let what = format!("the drive {}: its store", self.drive.as_str());
        self.log.fails(&what, failed.as_slice());
    }

    /// The same, or why the store does not open; none where a `host.toml` does not
    /// read.
    async fn opens(&self) -> Option<Result<(), String>> {
        let read = self.of_stores(|store| (store.attachment(), store.is_made()));
        let (host_toml, is_made) = match read.await {
            Ok((Ok(host_toml), is_made)) => (host_toml, is_made),
            Ok((Err(_), _)) => return None,
            Err(why) => return Some(Err(why)),
        };
        if !is_made || self.turn.lock().await.is_kept(&host_toml) {
            return Some(Ok(()));
        }
        let ledger = match self.ledger(None).await {
            Ok(ledger) => ledger,
            Err(why) => return Some(Err(why)),
        };
        let started = Instant::now();
        loop {
            let tried = {
                let mut turn = self.turn.lock().await;
                if turn.is_kept(&host_toml) {
                    return Some(Ok(()));
                }
                self.leads(&mut turn, ledger.clone()).await
            };
            match tried {
                Err(Unopened::Held(_)) if started.elapsed() < HELD_FOR => {
                    tokio::select! {
                        () = self.tasks.token().cancelled() => return Some(Ok(())),
                        () = tokio::time::sleep(LOOKS_EVERY) => {}
                    }
                }
                Err(Unopened::Held(why) | Unopened::Failed(why)) => return Some(Err(why)),
                Ok(()) => return Some(Ok(())),
            }
        }
    }

    /// In the turn, opens the store by `ledger`, once it has shut the one that is open.
    async fn leads(&self, turn: &mut Turn, ledger: Arc<dyn Ledger>) -> Result<(), Unopened> {
        if let Some(led) = turn.led.take() {
            led.holding.shut().await;
        }
        let of = (self.stores)(&self.drive, &weir_bounded::Halt::default());
        let host_toml = of.syncing();
        let holding = of.led_with(ledger, self.tasks.token()).await?;
        self.serving.store(holding.store());
        turn.led = Some(Arc::new(Led {
            of,
            holding,
            host_toml,
        }));
        self.tells();
        Ok(())
    }

    /// The open store, or none where the resident does not hold it now.
    pub async fn store(&self) -> Option<Arc<OpenStore>> {
        let turn = self.turn.lock().await;
        Some(turn.open()?.holding.store().clone())
    }

    /// What `read` reads of the open store in the turn, or none where the resident
    /// does not hold it now.
    pub async fn reads<T: Send + 'static>(
        &self,
        read: impl FnOnce(&Reading<'_>) -> Result<T, String> + Send + 'static,
    ) -> Option<Result<T, String>> {
        let turn = self.turn.lock().await;
        let led = turn.open()?.clone();
        let read = self.tasks.core_caught(move |_| {
            led.holding.reads(&led.of, None)?;
            read(&led.holding.reading(&led.of))
        });
        let read = read.await;
        Some(read.map_err(|panicked| panicked.to_string()).flatten())
    }

    /// How many events of the store wait for the cloud: 0 where the drive has no store
    /// here, and none where the resident does not hold the one that is here.
    pub async fn waiting(&self) -> Option<usize> {
        if let Some(store) = self.store().await {
            return Some(Held::waiting(&*store));
        }
        let is_made = self.of_stores(DriveStore::is_made).await;
        (is_made == Ok(false)).then_some(0)
    }

    /// Whether the open store is the computer's own, which no account attaches.
    pub async fn is_the_computers(&self) -> bool {
        let turn = self.turn.lock().await;
        turn.open().is_some_and(|led| led.host_toml.is_none())
    }

    /// The position in flume's store that the runs of the drive were read to, or none
    /// where the resident does not hold the store, or it does not read.
    pub async fn position(&self) -> Option<i64> {
        self.reads(|reading| reading.position()).await?.ok()
    }

    /// The store at one moment, its members' acts counted by the ledger that a
    /// command `handed`. Where the tables count by another, the store is opened
    /// again first.
    pub async fn copy(&self, handed: &Handed) -> Result<Copy, NoCopy> {
        let ledger = self.ledger(Some(handed)).await.map_err(NoCopy::Failed)?;
        let mut turn = self.turn.lock().await;
        let led = turn.open().ok_or(NoCopy::NotHeld)?;
        let read = led.holding.reads(&led.of, None);
        let counts = read.and_then(|()| led.holding.counts_by(&led.of, &ledger));
        if !counts.map_err(NoCopy::Failed)? {
            match self.leads(&mut turn, ledger).await {
                Ok(()) => {}
                Err(Unopened::Held(_)) => return Err(NoCopy::NotHeld),
                Err(Unopened::Failed(why)) => return Err(NoCopy::Failed(why)),
            }
        }
        let led = turn.led.as_ref().ok_or(NoCopy::NotHeld)?;
        let store = led.holding.store();
        Ok(Copy {
            client: store.client_id().to_owned(),
            waiting: Held::waiting(&**store),
            ledger: led.holding.ledger(),
            dump: Dump::of(store).await.map_err(NoCopy::Failed)?,
        })
    }

    /// Shuts the store for another process, which opens it by itself, and gives
    /// whether the resident held it. Until [`Lead::takes_back`] nothing opens it here.
    pub async fn lends(&self) -> bool {
        let mut turn = self.turn.lock().await;
        let Some(led) = turn.led.take() else {
            return false;
        };
        turn.is_lent = true;
        led.holding.shut().await;
        true
    }

    /// Opens the store again after [`Lead::lends`].
    pub async fn takes_back(&self) {
        self.turn.lock().await.is_lent = false;
        self.keeps().await;
    }

    /// Shuts the store for good, as the drive went or the resident stops.
    pub async fn ends(&self) {
        let mut turn = self.turn.lock().await;
        turn.is_over = true;
        if let Some(led) = turn.led.take() {
            led.holding.shut().await;
        }
        self.tells();
    }

    /// Whether [`Lead::ends`] shut the store for good.
    pub async fn is_over(&self) -> bool {
        self.turn.lock().await.is_over
    }

    /// The ledger that a command `handed`, else the one that a command gave last, else
    /// the one that the resident reads by itself. An account's is always read anew,
    /// from the host's copy. The same answer of timber's is read once.
    async fn ledger(&self, handed: Option<&Handed>) -> Result<Arc<dyn Ledger>, String> {
        let last = self.given().clone();
        let handed = match (handed, last) {
            (Some(Handed::Account(_)), _) | (None, Some((Handed::Account(_), _)) | None) => {
                let ledger = self.read(None).await?;
                if let Some(handed) = handed {
                    *self.given() = Some((handed.clone(), ledger.clone()));
                }
                return Ok(ledger);
            }
            (None, Some((_, ledger))) => return Ok(ledger),
            (Some(handed), Some((last, ledger))) if *handed == last => return Ok(ledger),
            (Some(handed), _) => handed.clone(),
        };
        let ledger = match &handed {
            Handed::Unread(why) => {
                let why = why.clone();
                self.of_stores(move |store| store.unread(why)).await?
            }
            _ => self.read(Some(handed.clone())).await?,
        };
        *self.given() = Some((handed, ledger.clone()));
        Ok(ledger)
    }

    fn given(&self) -> std::sync::MutexGuard<'_, Option<(Handed, Arc<dyn Ledger>)>> {
        self.given.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Reads the drive's ledger by timber's answer that was `handed`, else by the
    /// resident's own ask, on a thread and a runtime of its own, until the stop. The
    /// log says once that timber says nothing to that ask.
    async fn read(&self, handed: Option<Handed>) -> Result<Arc<dyn Ledger>, String> {
        let (stores, drive) = (self.stores.clone(), self.drive.clone());
        let is_own_ask = handed.is_none();
        let read = self.tasks.core_caught(move |halt| {
            let store = match handed {
                Some(Handed::Own(answer)) => stores(&drive, halt).by_answer(answer),
                _ => stores(&drive, halt),
            };
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|error| format!("no runtime starts: {error}"))?;
            runtime.block_on(async {
                tokio::select! {
                    biased;
                    () = halt.wait() => Err("the resident stops".to_owned()),
                    ledger = store.ledger_at_hand() => Ok((ledger, store.met_silence())),
                }
            })
        });
        let (ledger, silence) = read.await.map_err(|panicked| panicked.to_string())??;
        // What a stop cut off says nothing of timber.
        let is_stopped = self.tasks.token().is_cancelled();
        if let Some(is_silent) = silence.filter(|_| is_own_ask && !is_stopped) {
            let why = is_silent.then(|| SAYS_NOTHING.to_owned());
            self.log.fails(TIMBER, why.as_slice());
        }
        Ok(ledger)
    }

    /// Reads what `read` reads of the files of the drive's store.
    async fn of_stores<T: Send + 'static>(
        &self,
        read: impl FnOnce(&DriveStore) -> T + Send + 'static,
    ) -> Result<T, String> {
        let (stores, drive) = (self.stores.clone(), self.drive.clone());
        let read = self
            .tasks
            .core_caught(move |halt| read(&stores(&drive, halt)));
        read.await.map_err(|panicked| panicked.to_string())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::Path;

    use weir_resident::kit::{self, Kit, Setup};
    use weir_resident::serve::About;
    use weir_resident::sync::Backend;

    use super::super::drive::tests::Kept;
    use super::*;
    use crate::commands::support::{self, approved, id, no_bolt};
    use crate::drive::local;
    use crate::ledger::own::{plain, Log as Entries};
    use crate::store::drive_store::Clock;
    use crate::store::open::tests::{accounts, attach, build, ROLLWAYS};
    use crate::timber::script::{Script, Silent};
    use crate::timber::{Answer, OnHost};

    fn d1() -> DriveId {
        DriveId::new("d1").unwrap()
    }

    /// The folder of the accounts that attach a drive of the kit.
    fn attachments(kit: &Kit) -> PathBuf {
        kit.state().join("accounts")
    }

    /// Each drive's store in the kit's folders, attached by the kit's accounts, on
    /// a computer with no ledger.
    fn stores(kit: &Kit) -> Stores {
        let (data, state) = (kit.data().to_path_buf(), kit.state().to_path_buf());
        let folder = attachments(kit);
        Arc::new(move |drive, _| {
            let folders = (Some(data.clone()), Some(state.clone()));
            let accounts = Some(accounts(&folder));
            DriveStore::new(folders.0, folders.1, drive.clone(), accounts, build())
                .by_timber(Arc::new(Script::default()))
        })
    }

    /// The lead of `drive` in the kit's folders, with `kept` as its log.
    pub(crate) fn lead(kit: &Kit, drive: &DriveId, stores: Stores, kept: &Kept) -> Lead {
        let about = About {
            version: String::new(),
            revision: "a-test".to_owned(),
            build: "a-test".to_owned(),
            protocol: 1,
        };
        let clock = kit.clock();
        let clock: Clock = Arc::new(move || clock.now());
        Lead::new(
            drive.clone(),
            stores,
            Serving::new(about, kit.tasks()),
            kit.tasks().clone(),
            Arc::new(Log::new(Box::new(kept.clone()), clock)),
        )
    }

    /// The unit `tidy` approved on `drive` by a command, which makes its store.
    async fn has_work(kit: &Kit, drive: &DriveId) {
        let store = super::super::drive::tests::stores(kit)(drive, &Default::default());
        let host = support::host_of(store, "");
        approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
    }

    fn is_synced(store: &OpenStore) -> bool {
        matches!(store.backend(), Backend::Cloud { .. })
    }

    /// Whether another process could open the store of `drive` now.
    async fn opens_elsewhere(kit: &Kit, drive: &DriveId) -> bool {
        let store = super::super::drive::tests::stores(kit)(drive, &Default::default());
        let store = store.waiting(Duration::ZERO, Duration::ZERO);
        store.read().await.is_ok()
    }

    const NONE: Vec<String> = Vec::new();

    /// The resident holds the store of a drive that an account attaches, with the
    /// cloud as its backend, beside that of a drive with no cloud, and no other
    /// process opens either.
    #[test]
    fn a_drive_with_a_cloud_beside_one_without() {
        kit::run(Setup::default(), |kit| async move {
            let kept = Kept::default();
            for drive in [local(), d1()] {
                has_work(&kit, &drive).await;
            }
            attach(&attachments(&kit), "a", &[("d1", ROLLWAYS)]);
            for (drive, with_cloud) in [(local(), false), (d1(), true)] {
                let lead = lead(&kit, &drive, stores(&kit), &kept);
                lead.keeps().await;
                let store = lead.store().await.unwrap();
                assert_eq!(is_synced(&store), with_cloud);
                assert!(!opens_elsewhere(&kit, &drive).await);
                lead.ends().await;
            }
            assert_eq!(kept.lines(), NONE);
        });
    }

    /// The lead makes no store, not even of a drive that an account attaches, and
    /// takes one that a command has made since.
    #[test]
    fn a_store_that_comes_later() {
        kit::run(Setup::default(), |kit| async move {
            attach(&attachments(&kit), "a", &[("d1", ROLLWAYS)]);
            let kept = Kept::default();
            for drive in [local(), d1()] {
                let lead = lead(&kit, &drive, stores(&kit), &kept);
                lead.keeps().await;
                assert!(lead.store().await.is_none());
                for tools in [kit.data(), kit.state()] {
                    assert!(!crate::store::open::folder(tools, &drive).exists());
                }
                has_work(&kit, &drive).await;
                lead.keeps().await;
                assert!(lead.store().await.is_some());
                lead.ends().await;
            }
            assert_eq!(kept.lines(), NONE);
        });
    }

    /// A store that does not open is named once, however often it is tried, and one
    /// that a command holds is taken once the command lets it go.
    #[test]
    fn a_store_that_does_not_open() {
        kit::run(Setup::default(), |kit| async move {
            let kept = Kept::default();
            let broken = stores(&kit)(&d1(), &Default::default());
            // No store opens where a folder is in the place of its log.
            std::fs::create_dir_all(broken.log_file().unwrap()).unwrap();
            let of_d1 = lead(&kit, &d1(), stores(&kit), &kept);
            for _ in 0..3 {
                of_d1.keeps().await;
                assert!(of_d1.store().await.is_none());
            }
            let lines = kept.lines();
            assert_eq!(lines.len(), 1, "{lines:?}");
            assert!(lines[0].starts_with("the drive d1: its store: "));

            has_work(&kit, &local()).await;
            let holds = lead(&kit, &local(), stores(&kit), &kept);
            holds.keeps().await;
            let waits = lead(&kit, &local(), stores(&kit), &kept);
            waits.keeps().await;
            assert!(waits.store().await.is_none());
            let lines = kept.lines();
            assert_eq!(lines.len(), 2, "{lines:?}");
            assert!(lines[1].contains("another process holds"), "{lines:?}");
            tokio::join!(waits.keeps(), async {
                tokio::time::sleep(HELD_FOR / 2).await;
                holds.ends().await;
            });
            assert!(waits.store().await.is_some());
            waits.ends().await;
        });
    }

    /// Where an account comes to attach the drive, the store is opened again with the
    /// cloud as its backend, and with none once that account is gone. Where nothing
    /// changed, the open store stays.
    #[test]
    fn an_attachment_that_comes_and_goes() {
        kit::run(Setup::default(), |kit| async move {
            let kept = Kept::default();
            has_work(&kit, &d1()).await;
            let lead = lead(&kit, &d1(), stores(&kit), &kept);
            lead.keeps().await;
            let own = lead.store().await.unwrap();
            assert!(!is_synced(&own));
            lead.keeps().await;
            assert!(Arc::ptr_eq(&own, &lead.store().await.unwrap()));

            attach(&attachments(&kit), "a", &[("d1", ROLLWAYS)]);
            lead.keeps().await;
            assert!(is_synced(&lead.store().await.unwrap()));

            std::fs::remove_dir_all(attachments(&kit)).unwrap();
            lead.keeps().await;
            assert!(!is_synced(&lead.store().await.unwrap()));
            assert_eq!(kept.lines(), NONE);
            lead.ends().await;
        });
    }

    /// While an account's file does not read, the store stays as it is, whether or
    /// not another file attaches the drive.
    #[test]
    fn a_file_that_does_not_read() {
        kit::run(Setup::default(), |kit| async move {
            let kept = Kept::default();
            has_work(&kit, &d1()).await;
            let lead = lead(&kit, &d1(), stores(&kit), &kept);
            lead.keeps().await;
            let before = lead.store().await.unwrap();
            let unread = attachments(&kit).join("b").join("host.toml");
            std::fs::create_dir_all(unread.parent().unwrap()).unwrap();
            std::fs::write(&unread, "drives = ").unwrap();
            attach(&attachments(&kit), "a", &[("d1", ROLLWAYS)]);
            lead.keeps().await;
            assert!(Arc::ptr_eq(&before, &lead.store().await.unwrap()));

            std::fs::remove_file(&unread).unwrap();
            lead.keeps().await;
            assert!(is_synced(&lead.store().await.unwrap()));
            assert_eq!(kept.lines(), NONE);
            lead.ends().await;
        });
    }

    /// A drive that goes lets its store go, and nothing opens it again, nor does the
    /// end of a loan. A store that is lent stays shut until it comes back.
    #[test]
    fn a_drive_that_goes_and_a_store_that_is_lent() {
        kit::run(Setup::default(), |kit| async move {
            let kept = Kept::default();
            has_work(&kit, &local()).await;
            let lead = lead(&kit, &local(), stores(&kit), &kept);
            assert!(!lead.lends().await);
            lead.keeps().await;
            assert!(lead.lends().await);
            lead.keeps().await;
            assert!(lead.store().await.is_none());
            let copy = lead.copy(&Handed::Unread(String::new())).await;
            assert_eq!(copy.err(), Some(NoCopy::NotHeld));
            assert!(opens_elsewhere(&kit, &local()).await);
            lead.takes_back().await;
            assert!(lead.store().await.is_some());

            assert!(lead.lends().await);
            lead.ends().await;
            lead.takes_back().await;
            assert!(lead.store().await.is_none());
            assert!(opens_elsewhere(&kit, &local()).await);
            assert_eq!(kept.lines(), NONE);
        });
    }

    /// The store's tables count by the ledger that a command gives. Where it gives
    /// another, as after a key was revoked, the store is opened again by that one, and
    /// where it gives the same one, the open store stays. An opening with no command
    /// goes by the last ledger that one gave.
    #[test]
    fn a_ledger_that_changes() {
        kit::run(Setup::default(), |kit| async move {
            let kept = Kept::default();
            has_work(&kit, &local()).await;
            let lead = lead(&kit, &local(), stores(&kit), &kept);
            lead.keeps().await;
            let (owner, second) = (plain(1), plain(2));
            let before = Entries::made(&owner).with_key(&second, &owner);
            let after = before.clone().without_key(&second, &owner);
            let of = |log: &Entries| Handed::Own(log.given());
            let named = |log: &Entries| {
                let data = tempfile::tempdir().unwrap();
                crate::ledger::tests::named_of_own(data.path(), log.given())
            };

            let first = lead.copy(&of(&before)).await.ok().unwrap();
            assert_eq!(first.ledger, named(&before));
            let store = lead.store().await.unwrap();
            let again = lead.copy(&of(&before)).await.ok().unwrap();
            assert_eq!(again.dump, first.dump);
            assert!(Arc::ptr_eq(&store, &lead.store().await.unwrap()));

            let revoked = lead.copy(&of(&after)).await.ok().unwrap();
            assert_eq!(revoked.ledger, named(&after));
            assert_ne!(revoked.ledger, first.ledger);
            assert_eq!(revoked.dump.last, first.dump.last);
            assert!(!Arc::ptr_eq(&store, &lead.store().await.unwrap()));

            assert!(lead.lends().await);
            lead.takes_back().await;
            let turn = lead.turn.lock().await;
            assert_eq!(turn.led.as_ref().unwrap().holding.ledger(), named(&after));
            drop(turn);

            // One that the command could not read counts nothing, and says so.
            let unread = Handed::Own(Answer::Unread("timber is gone".to_owned()));
            let unread = lead.copy(&unread).await.ok().unwrap();
            assert!(unread.ledger.contains("timber is gone"));
            lead.ends().await;
            assert!(is_shut(&store, kit.data()));
        });
    }

    /// timber takes the connection and says nothing: each opening asks it, the log names
    /// it once, and nothing judges the store's yes, which is neither passed over nor
    /// counted, until a command hands timber's answer over.
    #[test]
    fn a_silent_timber_at_two_openings() {
        kit::run(Setup::default(), |kit| async move {
            let kept = Kept::default();
            let (owner, mut timber) = (plain(1), Silent::new());
            let entries = Entries::made(&owner);
            let by_script = Script::default();
            by_script.ledger(entries.given());
            let store = stores(&kit)(&local(), &Default::default());
            let host = support::host_of(store.by_timber(Arc::new(by_script)), "");
            support::made(&host, &id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let yes = support::yes_of(&host, &id(0xa1), &owner).await;
            support::write(&host, "v1.ProposalAnswered", yes).await;

            let (of, state) = (stores(&kit), timber.state());
            let silent: Stores = Arc::new(move |drive, halt| {
                let timber = OnHost::socket_alone(Some(&state), halt);
                of(drive, halt).by_timber(Arc::new(timber))
            });
            let lead = lead(&kit, &local(), silent, &kept);
            let judged = async || {
                let read = lead.reads(|reading| {
                    assert_eq!(reading.passed_over()?, []);
                    reading.not_judged()
                });
                read.await.unwrap().unwrap()
            };
            lead.keeps().await;
            assert_eq!(timber.calls(), 1);
            // With the store open, nothing asks again.
            lead.keeps().await;
            assert_eq!(timber.calls(), 1);
            assert!(lead.lends().await);
            lead.takes_back().await;
            assert_eq!(timber.calls(), 2);
            let lines = kept.lines();
            assert_eq!(lines.len(), 1, "{lines:?}");
            assert!(lines[0].contains("timber"), "{lines:?}");
            let acts = judged().await;
            assert_eq!(acts.len(), 1, "{acts:?}");
            assert!(acts[0].words.contains("gave no answer"), "{acts:?}");

            let handed = Handed::Own(entries.given());
            assert!(lead.copy(&handed).await.is_ok());
            assert_eq!(judged().await, []);
            assert_eq!(timber.calls(), 2);
            lead.ends().await;
        });
    }

    /// Whether `store`, which lies in `data`, was let go.
    fn is_shut(store: &OpenStore, data: &Path) -> bool {
        store.folder().starts_with(data) && store.tables().is_none()
    }
}

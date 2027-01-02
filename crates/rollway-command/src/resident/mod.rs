//! `rollway host`, Rollway's one resident for each user of a computer, which the
//! computer's service manager keeps running
//! (rollway-has-a-resident-rollway-host, the-service-manager-starts-each-resident).
//! On each drive with no cloud it starts the drive's run as its child where
//! something is due and nothing runs it, as after a restart of the computer. It holds
//! each drive's store open and serves it on its socket
//! (each-resident-serves-its-stores-to-a-caller-on-the-host).

pub mod asks;
pub mod drive;
pub mod ending;
pub mod idle;
pub mod lead;
pub mod lock;
pub mod log;
pub mod news;
pub mod note;
#[cfg(test)]
pub(crate) mod stand_in;
pub mod start;

use std::collections::BTreeMap;
use std::fs::DirBuilder;
use std::future::Future;
use std::io::Write;
use std::os::unix::fs::DirBuilderExt as _;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use rollway_rules::reach::Keeper;
use time::OffsetDateTime;
use tokio::signal::unix::{signal, Signal, SignalKind};
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use weir_attach::{read_host_drives, HostDrives};
use weir_resident::children::Children;
use weir_resident::run::{Run, Why};
use weir_resident::serve::{About, Serving};
use weir_resident::store::DriveId;
use weir_resident::tasks::{self, Tasks};

use crate::new_work::AskNewWork;
use crate::store::drive_store::Clock;
use crate::store::led;
use crate::version::Build;
use asks::Asked;
use drive::{Hosting, Stores, EVERY};
use ending::Own;
use idle::Standings;
use lead::Leads;
use log::Log;
use news::Socket;

/// The resident's name in its log and its refusals.
const NAME: &str = "rollway host";

/// The computer's `host.toml` files in the log.
const FILES: &str = "the host.toml files";

/// The IDs of the drives that those files list, in the log.
const IDS: &str = "the drives of the host.toml files";

/// The most threads of the resident's blocking pool, and the most children at one
/// time: each drive's run holds one of each.
const BLOCKING: usize = 512;

/// How long a stop may take: weir ends a child within 7 seconds, and timber's socket
/// answers or fails within 5. With weir's end of the runtime it is under the 20 seconds
/// that launchd gives a service
/// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
const STOP_WITHIN: Duration = Duration::from_secs(10);

/// The resident as this computer starts it.
pub struct Host {
    /// Rollway's state folder.
    pub state: PathBuf,
    /// Flume's configuration folder, which holds the `host.toml` files.
    pub configuration: PathBuf,
    pub stores: Stores,
    /// What says whether new work may start in a drive.
    pub new_work: AskNewWork,
    /// This program, which runs each drive too.
    pub program: PathBuf,
    /// The version that Rollway's installer wrote, or none.
    pub version: Option<String>,
    /// Whether the computer's service keeps the resident, which then starts the next one
    /// each time it ends.
    pub managed: bool,
    /// What this program names its build by, which its hello gives.
    pub build: Build,
    /// The socket of flume's resident.
    pub flume: Socket,
}

impl Host {
    /// Runs the resident until a signal, on a runtime of its own whose watchdog ends a
    /// process that stands still, or says why it can't run.
    pub fn runs(self) -> Result<(), String> {
        let runtime = tasks::runtime(BLOCKING);
        let runtime = runtime.map_err(|error| format!("no runtime for {NAME}: {error}"))?;
        runtime.block_on(self.until_a_signal())
    }

    async fn until_a_signal(self) -> Result<(), String> {
        let mut signals = Signals::new()?;
        let log = || -> Box<dyn Write + Send> { Box::new(std::io::stderr()) };
        self.until(signals.next(), log).await
    }

    /// Runs the resident until `signal` gives the number of one, or until it gives way
    /// to an asker, and writes its lines to `log`.
    async fn until(
        self,
        signal: impl Future<Output = i32>,
        log: impl Fn() -> Box<dyn Write + Send>,
    ) -> Result<(), String> {
        let state = self.state.clone();
        let mut folder = DirBuilder::new();
        let made = folder.recursive(true).mode(0o700).create(&state);
        made.map_err(|error| format!("{}: {error}", state.display()))?;
        let keeper = match self.managed {
            true => Keeper::Service,
            false => Keeper::Nobody,
        };
        let version = self.version.as_deref().unwrap_or_default();
        let _lock = lock::take(&state, version, keeper).await?;
        let run = Run::start(&state, NAME, version, tasks::Clock::system(), log())
            .map_err(|error| error.to_string())?;
        let own = Own::of(run, self.managed);
        let tasks = Tasks::new();
        let why = match self.hosting(&tasks, own.clone(), log()).await {
            Err(why) => Why::Error(why),
            Ok(hosting) => {
                let id = std::process::id();
                hosting.log.line(&format!("starts as process {id}"));
                let quit = tasks.token().child_token();
                let mut keeps = tasks.spawn(|_| hosting.serves(quit));
                tokio::select! {
                    number = signal => Why::Signal(number),
                    why = own.ending.comes() => why,
                    ended = &mut keeps => Why::Error(match ended {
                        Ok(()) => "the task of the drives ended".to_owned(),
                        Err(error) => format!("the task of the drives failed: {error}"),
                    }),
                }
            }
        };
        // An asker that was told that the resident ends for it is right.
        let why = own.ending.set(why);
        let failed = match &why {
            Why::Error(words) => Err(words.clone()),
            _ => Ok(()),
        };
        if let Some(run) = own.takes() {
            let stop = run.stop(why, &tasks, STOP_WITHIN).await;
            if let Err(error) = stop.line {
                eprintln!("{NAME}: {error}");
            }
            if let Err(running) = stop.tasks {
                eprintln!("{NAME}: {running}");
            }
        }
        failed
    }

    /// Takes the resident's children, and with them ends each run that a killed
    /// resident left, whose lock is then free. Then it listens on its socket, before
    /// a store is opened: with none, each command would wait for a store that nobody
    /// serves. The resident's run is `own`, and its lines go to `log`.
    async fn hosting(
        self,
        tasks: &Tasks,
        own: Own,
        log: Box<dyn Write + Send>,
    ) -> Result<Hosting, String> {
        let children = Children::own(&self.state, tasks, BLOCKING).await;
        let children = children.map_err(|error| error.to_string())?;
        let clock: Clock = Arc::new(OffsetDateTime::now_utc);
        let leads = Leads::default();
        let version = self.version.unwrap_or_default();
        let about = About {
            version: version.clone(),
            revision: self.build.tree.to_owned(),
            build: self.build.built_by.to_owned(),
            protocol: led::PROTOCOL,
        };
        let asked = Asked {
            leads: leads.clone(),
            own: own.clone(),
        };
        let serving = Serving::new(about, tasks).asks(asked);
        let listens = serving.listen(&led::socket(&self.state)).await;
        listens.map_err(|error| error.to_string())?;
        Ok(Hosting {
            serving,
            leads,
            own,
            standings: Standings::default(),
            configuration: self.configuration,
            flume: self.flume,
            version,
            stores: self.stores,
            new_work: self.new_work,
            runs: Arc::new(children),
            program: self.program,
            tasks: tasks.clone(),
            log: Arc::new(Log::new(log, clock.clone())),
            clock,
        })
    }
}

/// The signals that end the resident.
struct Signals([(SignalKind, Signal); 3]);

impl Signals {
    fn new() -> Result<Signals, String> {
        let of = |kind: SignalKind| match signal(kind) {
            Ok(signal) => Ok((kind, signal)),
            Err(error) => Err(format!("a signal cannot be waited for: {error}")),
        };
        Ok(Signals([
            of(SignalKind::terminate())?,
            of(SignalKind::interrupt())?,
            of(SignalKind::hangup())?,
        ]))
    }

    /// The number of the next signal.
    async fn next(&mut self) -> i32 {
        let [(term, terms), (int, ints), (hup, hups)] = &mut self.0;
        tokio::select! {
            _ = terms.recv() => term.as_raw_value(),
            _ = ints.recv() => int.as_raw_value(),
            _ = hups.recv() => hup.as_raw_value(),
        }
    }
}

/// A drive that is kept: what ends it, and its task.
struct Keeping {
    quit: CancellationToken,
    task: JoinHandle<()>,
}

impl Hosting {
    /// Keeps each drive until `quit`, and beside that hears flume's news of them and
    /// looks whether the resident is idle.
    async fn serves(self, quit: CancellationToken) {
        let hears = self.clone().hears_flume(quit.clone());
        let rests = self.clone().ends_once_idle(quit.clone());
        tokio::join!(self.keep_each(quit), hears, rests);
    }

    /// Keeps each drive that the computer's `host.toml` files list until `quit`, and
    /// reads the files again each minute: a drive that comes into them is kept from
    /// then on, and one that goes gets no new run. While a file does not read, no
    /// drive goes, since that one can list it, and none gets a run.
    pub async fn keep_each(self, quit: CancellationToken) {
        let mut kept: BTreeMap<String, Keeping> = BTreeMap::new();
        let (unread, reads) = watch::channel(Vec::new());
        loop {
            let (listed, failures) = self.listed().await;
            // A stop cut the reading off.
            if quit.is_cancelled() {
                return;
            }
            self.log.fails(FILES, &failures);
            self.standings.files_are_unread(!failures.is_empty());
            if failures.is_empty() {
                let gone = kept.iter().filter(|(id, _)| !listed.contains_key(*id));
                gone.for_each(|(_, keeping)| keeping.quit.cancel());
            }
            // Before a drive is kept, so that its first look knows it.
            unread.send_if_modified(|unread| {
                let is_new = *unread != failures;
                *unread = failures;
                is_new
            });
            // One whose last run goes on is kept again at a later minute.
            kept.retain(|_, keeping| !keeping.task.is_finished());
            for (id, drive) in listed {
                kept.entry(id).or_insert_with(|| {
                    let quit = quit.child_token();
                    let keeps = self.clone().keep(drive, reads.clone(), quit.clone());
                    let task = self.tasks.spawn(|_| keeps);
                    Keeping { quit, task }
                });
            }
            tokio::select! {
                biased;
                () = quit.cancelled() => return,
                () = tokio::time::sleep(EVERY) => {}
            }
        }
    }

    /// Each drive that the files list, by its ID, and why each file that does not read
    /// does not.
    async fn listed(&self) -> (BTreeMap<String, DriveId>, Vec<String>) {
        let folder = self.configuration.clone();
        let read = self.tasks.core_caught(move |_| read_host_drives(&folder));
        let HostDrives { drives, unread, .. } = match read.await {
            Ok(Ok(read)) => read,
            Ok(Err(error)) => return (BTreeMap::new(), vec![error.to_string()]),
            Err(panicked) => return (BTreeMap::new(), vec![panicked.to_string()]),
        };
        let failures = unread.iter().map(ToString::to_string).collect();
        let mut listed = BTreeMap::new();
        let mut refused = Vec::new();
        for drive in drives {
            match DriveId::new(&drive.id) {
                Ok(id) => {
                    listed.insert(drive.id, id);
                }
                Err(error) => refused.push(error.to_string()),
            }
        }
        // It says nothing of whether another drive is attached.
        self.log.fails(IDS, &refused);
        (listed, failures)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::future::pending;

    use rollway_rules::NewWork;
    use serde_json::json;
    use weir_resident::kit::{self, Kit, Setup};

    use super::asks::tests::Talk;
    use super::drive::tests::{hosting, of_status, Kept, Runs, FAILED};
    use super::news::tests::{Flume, Mood};
    use super::*;
    use crate::commands::follow::world::World;
    use crate::commands::support::{self, approved, id, no_bolt};
    use crate::store::open::tests::{accounts, attach, build, BUILT, ROLLWAYS};
    use crate::store::DriveStore;
    use crate::timber::script::Silent;
    use crate::timber::{Answer, Ask, OnHost, Question};

    fn config(kit: &Kit) -> PathBuf {
        kit.state().join("config")
    }

    /// The computer's own `host.toml`, which lists each drive of `drives`.
    pub(crate) fn lists(kit: &Kit, drives: &[&str]) {
        let tables = drives
            .iter()
            .map(|id| format!("[[drives]]\nid = \"{id}\"\n"));
        let tables: String = tables.collect();
        let text = format!("format = \"{}\"\n{tables}", weir_attach::OWN_FORMAT);
        let folder = config(kit);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("host.toml"), text).unwrap();
    }

    /// The unit `tidy` approved on `drive`.
    async fn has_work(hosting: &Hosting, drive: &str) {
        let drive = DriveId::new(drive).unwrap();
        let store = (hosting.stores)(&drive, &weir_bounded::Halt::default());
        let host = support::host_of(store, "");
        approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
    }

    /// Runs that end at once with the unit left, and so are started again.
    fn failing(kit: &Kit) -> Runs {
        let runs = Runs::of(kit, &World::default());
        runs.doing(|_, _| Ok(of_status(FAILED, "no flume")))
    }

    async fn minutes(minutes: u64) {
        tokio::time::sleep(Duration::from_secs(minutes * 60 + 1)).await;
    }

    /// Keeps each drive until the kit ends.
    fn keeps(kit: &Kit, hosting: Hosting) {
        let quit = kit.tasks().token().child_token();
        kit.tasks().spawn(|_| hosting.keep_each(quit));
    }

    /// A drive whose store of Rollway an account attaches gets no run, and the
    /// computer's own drive beside it gets one.
    #[test]
    fn a_drive_that_an_account_attaches() {
        kit::run(Setup::default(), |kit| async move {
            let (runs, kept) = (failing(&kit), Kept::default());
            let own = hosting(&kit, &runs, &kept).await;
            has_work(&own, "d1").await;
            has_work(&own, "local").await;
            lists(&kit, &["local"]);
            let folder = config(&kit).join("accounts");
            attach(&folder, "acc-a", &[("d1", ROLLWAYS)]);
            let (data, state) = (kit.data().to_path_buf(), kit.state().to_path_buf());
            let stores = move |drive: &DriveId, _: &weir_bounded::Halt| {
                let (data, state) = (Some(data.clone()), Some(state.clone()));
                DriveStore::new(data, state, drive.clone(), Some(accounts(&folder)), build())
            };
            let hosting = Hosting {
                stores: Arc::new(stores),
                ..own
            };
            keeps(&kit, hosting);
            minutes(5).await;
            let drives = runs.drives();
            assert!(!drives.is_empty());
            assert!(drives.iter().all(|drive| drive == "local"), "{drives:?}");
        });
    }

    /// While an account's file does not read, no drive gets a run, not even the
    /// computer's own, and the log names the file once. Within a minute of its mend
    /// the run is started, and the log can name the file again.
    #[test]
    fn an_accounts_file_that_does_not_read() {
        kit::run(Setup::default(), |kit| async move {
            let (runs, kept) = (failing(&kit), Kept::default());
            let hosting = hosting(&kit, &runs, &kept).await;
            has_work(&hosting, "local").await;
            lists(&kit, &["local"]);
            let folder = config(&kit).join("accounts");
            std::fs::create_dir_all(folder.join("acc-a")).unwrap();
            let file = folder.join("acc-a").join("host.toml");
            std::fs::write(&file, "drives = ").unwrap();
            keeps(&kit, hosting);
            minutes(10).await;
            assert_eq!(runs.drives(), Vec::<String>::new());
            let lines = kept.lines();
            assert_eq!(lines.len(), 1, "{lines:?}");
            assert!(lines[0].starts_with("the host.toml files: "), "{lines:?}");
            assert!(lines[0].contains("accounts/acc-a/host.toml"), "{lines:?}");

            // Weir writes over no file that it does not read.
            std::fs::remove_file(&file).unwrap();
            attach(&folder, "acc-a", &[("d1", ROLLWAYS)]);
            minutes(1).await;
            assert_eq!(runs.drives(), ["local"]);
            std::fs::write(&file, "drives = ").unwrap();
            minutes(10).await;
            assert_eq!(runs.drives(), ["local"]);
            let named = kept.lines();
            let named = named.iter().filter(|line| **line == lines[0]);
            assert_eq!(named.count(), 2);
        });
    }

    /// A drive that comes into the files gets a run within a minute, and one that goes
    /// gets no other, while the one that stays does.
    #[test]
    fn a_drive_that_is_added_and_one_that_goes() {
        kit::run(Setup::default(), |kit| async move {
            let (runs, kept) = (failing(&kit), Kept::default());
            let hosting = hosting(&kit, &runs, &kept).await;
            has_work(&hosting, "local").await;
            has_work(&hosting, "d1").await;
            keeps(&kit, hosting);
            minutes(1).await;
            assert_eq!(runs.drives(), Vec::<String>::new());
            lists(&kit, &["local"]);
            minutes(1).await;
            assert_eq!(runs.drives(), ["local"]);
            lists(&kit, &["local", "d1"]);
            minutes(1).await;
            assert!(runs.drives().contains(&"d1".to_owned()));

            lists(&kit, &["d1"]);
            minutes(1).await;
            let of = |id: &str| runs.drives().iter().filter(|drive| *drive == id).count();
            let before = (of("local"), of("d1"));
            minutes(30).await;
            assert_eq!(of("local"), before.0);
            assert!(of("d1") > before.1);
        });
    }

    /// The store of one drive does not open: the log says so once, however many looks
    /// find it, and the other drive gets its run.
    #[test]
    fn a_drive_that_fails_beside_another() {
        kit::run(Setup::default(), |kit| async move {
            let (runs, kept) = (failing(&kit), Kept::default());
            let hosting = hosting(&kit, &runs, &kept).await;
            has_work(&hosting, "local").await;
            let d1 = DriveId::new("d1").unwrap();
            let store = (hosting.stores)(&d1, &weir_bounded::Halt::default());
            let log = store.log_file().unwrap();
            // No store opens where a folder is in the place of its log.
            std::fs::create_dir_all(log).unwrap();
            lists(&kit, &["d1", "local"]);
            keeps(&kit, hosting);
            minutes(10).await;
            let drives = runs.drives();
            assert!(!drives.is_empty());
            assert!(drives.iter().all(|drive| drive == "local"), "{drives:?}");
            let lines = kept.lines();
            let named = lines
                .iter()
                .filter(|line| line.starts_with("the drive d1: "));
            assert_eq!(named.count(), 1, "{lines:?}");
        });
    }

    /// Returns once `is` holds, by the real clock.
    async fn comes(what: &str, mut is: impl AsyncFnMut() -> bool) {
        let comes = async {
            while !is().await {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        };
        let within = tokio::time::timeout(Duration::from_secs(60), comes);
        within.await.unwrap_or_else(|_| panic!("{what}"));
    }

    /// timber's process, asked on its socket alone and again until `until`, so that it is
    /// silent for as long as a test needs.
    struct StillAsked {
        timber: OnHost,
        until: weir_bounded::Halt,
        halt: weir_bounded::Halt,
    }

    impl Ask for StillAsked {
        fn ask(&self, question: Question) -> Answer {
            loop {
                let answer = self.timber.ask(question);
                if self.until.halted() || self.halt.halted() {
                    return answer;
                }
            }
        }

        fn declared(&self, drive: &str, folder: &std::path::Path, component: &str) -> Answer {
            self.timber.declared(drive, folder, component)
        }
    }

    /// The timber of one drive takes the call and says nothing: the store of the other
    /// opens meanwhile, and it gets its run. The first gets its own once the resident
    /// asks no more.
    #[test]
    fn a_silent_timber_beside_another_drive() {
        kit::run(Setup::default(), |kit| async move {
            let (runs, kept) = (failing(&kit), Kept::default());
            let own = hosting(&kit, &runs, &kept).await;
            has_work(&own, "d1").await;
            has_work(&own, "local").await;
            lists(&kit, &["d1", "local"]);
            let mut timber = Silent::new();
            let (stores, state) = (own.stores.clone(), timber.state());
            let until = weir_bounded::Halt::default();
            let ends = until.clone();
            let silent = move |drive: &DriveId, halt: &weir_bounded::Halt| {
                let store = stores(drive, halt);
                if drive.as_str() != "d1" {
                    return store;
                }
                store.by_timber(Arc::new(StillAsked {
                    timber: OnHost::socket_alone(Some(&state), halt),
                    until: until.clone(),
                    halt: halt.clone(),
                }))
            };
            let hosting = Hosting {
                stores: Arc::new(silent),
                ..own
            };
            let leads = hosting.leads.clone();
            // The call that never ends would hold a paused clock.
            tokio::time::resume();
            keeps(&kit, hosting);
            comes("d1's timber is asked", async || timber.is_called()).await;
            comes("local gets its run", async || {
                runs.drives().contains(&"local".to_owned())
            })
            .await;
            for lead in leads.each() {
                let is_open = lead.store().await.is_some();
                assert_eq!(is_open, lead.drive.as_str() == "local");
            }
            assert!(!runs.drives().contains(&"d1".to_owned()));

            ends.halt();
            comes("d1 gets its run", async || {
                runs.drives().contains(&"d1".to_owned())
            })
            .await;
        });
    }

    /// flume takes the resident's call and says nothing: a client reads and writes
    /// through the resident meanwhile, and the drive gets its run.
    #[test]
    fn a_silent_flume_while_a_client_reads_and_writes() {
        kit::run(Setup::default(), |kit| async move {
            let (runs, kept) = (failing(&kit), Kept::default());
            let flume = Flume::of(&kit);
            flume.is(Mood::Silent);
            let hosting = Hosting {
                flume: flume.socket(),
                ..hosting(&kit, &runs, &kept).await
            };
            has_work(&hosting, "local").await;
            lists(&kit, &["local"]);
            let leads = hosting.leads.clone();
            tokio::time::resume();
            crate::store::through::clock::stands_while_connected(false);
            let quit = kit.tasks().token().child_token();
            kit.tasks().spawn(|_| hosting.serves(quit));
            comes("flume is called", async || flume.is_called()).await;
            comes("the store is open", async || {
                let lead = leads.each().into_iter().next();
                match lead {
                    Some(lead) => lead.store().await.is_some(),
                    None => false,
                }
            })
            .await;

            let local = DriveId::new("local").unwrap();
            let store = (runs.stores)(&local, &weir_bounded::Halt::default());
            let client = support::host_of(store, "");
            let later = [no_bolt(&id(0xc2), "later")];
            approved(&client, id(0xa2), &[], &later).await;
            let (standing, _) = client.store.read().await.unwrap();
            assert!(standing.plan.unit(&id(0xc2)).is_some());
            assert!(leads.each()[0].store().await.is_some());
            assert!(flume.is_called());
            comes("the drive gets its run", async || !runs.drives().is_empty()).await;
        });
    }

    /// flume and timber each took the resident's call and say nothing, and a newer
    /// client asks it to give way: it ends in time, with its line and its lock free.
    #[test]
    fn give_way_while_flume_and_timber_say_nothing() {
        kit::run(Setup::default(), |kit| async move {
            let (runs, kept) = (failing(&kit), Kept::default());
            let flume = Flume::of(&kit);
            flume.is(Mood::Silent);
            has_work(&hosting(&kit, &runs, &kept).await, "local").await;
            lists(&kit, &["local"]);
            let mut timber = Silent::new();
            let (stores, of_timber) = (super::drive::tests::stores(&kit), timber.state());
            let silent = move |drive: &DriveId, halt: &weir_bounded::Halt| {
                stores(drive, halt).by_timber(Arc::new(StillAsked {
                    timber: OnHost::socket_alone(Some(&of_timber), halt),
                    until: weir_bounded::Halt::default(),
                    halt: halt.clone(),
                }))
            };
            // A short path, which a socket needs.
            let state = tempfile::tempdir().unwrap();
            let host = Host {
                state: state.path().to_path_buf(),
                configuration: config(&kit),
                stores: Arc::new(silent),
                new_work: Arc::new(|_| NewWork::Starts),
                program: PathBuf::from("rollway"),
                version: Some("1.0.0".to_owned()),
                managed: false,
                build: Build {
                    tree: BUILT.0,
                    built_by: BUILT.1,
                },
                flume: flume.socket(),
            };
            tokio::time::resume();
            let log = kept.clone();
            let log = move || -> Box<dyn Write + Send> { Box::new(log.clone()) };
            let runs = kit.tasks().spawn(|_| host.until(pending(), log));
            comes("flume is called", async || flume.is_called()).await;
            comes("timber is called", async || timber.is_called()).await;

            let mut talk = Talk::to(&led::socket(state.path())).await;
            let start = std::time::Instant::now();
            let ask = json!({"ask": "give_way", "version": "1.1.0", "managed": false});
            let answer = talk.ask(ask).await;
            assert_eq!(answer, json!({"gives_way": {"managed": false}}));
            assert_eq!(runs.await.unwrap(), Ok(()));
            assert!(start.elapsed() < STOP_WITHIN, "{:?}", start.elapsed());
            assert_eq!(kept.lines().pop().unwrap(), "ends: 1.1.0 takes over");
            assert!(!lock::is_running(state.path()));
        });
    }

    /// The join of one drive holds back no other.
    #[test]
    fn joining_of_one_drive_beside_another() {
        kit::run(Setup::default(), |kit| async move {
            let kept = Kept::default();
            let runs = failing(&kit).asking(Arc::new(|drive| match drive.as_str() {
                "d1" => support::joining(),
                _ => NewWork::Starts,
            }));
            let hosting = hosting(&kit, &runs, &kept).await;
            has_work(&hosting, "local").await;
            has_work(&hosting, "d1").await;
            lists(&kit, &["d1", "local"]);
            keeps(&kit, hosting);
            minutes(10).await;
            let drives = runs.drives();
            assert!(!drives.is_empty());
            assert!(drives.iter().all(|drive| drive == "local"), "{drives:?}");
        });
    }

    /// A cause is written once while it stands, whatever time or temporary folder it
    /// names, and is news again once it was gone.
    #[test]
    fn the_log_says_a_cause_once() {
        kit::run(Setup::default(), |kit| async move {
            let kept = Kept::default();
            let log = hosting(&kit, &failing(&kit), &kept).await.log;
            let at = |minute: u32, folder: &str| {
                vec![format!(
                    "/T/.tmp{folder}/a: gone at 2026-01-01T00:0{minute}:00Z,\n  no route"
                )]
            };
            log.fails("the drive d1", &at(0, "Ab12"));
            log.fails("the drive d1", &at(1, "Zz98"));
            log.fails("the drive d2", &at(1, "Zz98"));
            let mut two = at(2, "Ab12");
            two.push("no flume".into());
            log.fails("the drive d1", &two);
            let gone = "/T/.tmpAb12/a: gone at 2026-01-01T00:00:00Z, no route";
            let of_d2 = "/T/.tmpZz98/a: gone at 2026-01-01T00:01:00Z, no route";
            let said = [
                format!("the drive d1: {gone}"),
                format!("the drive d2: {of_d2}"),
                "the drive d1: no flume".to_owned(),
            ];
            assert_eq!(kept.lines(), said);
            log.fails("the drive d1", &[]);
            log.fails("the drive d1", &["no flume".into()]);
            assert_eq!(kept.lines().len(), 4);
        });
    }

    /// Words that hold a secret are left out whole, also where the secret is past
    /// what the log keeps of long ones.
    #[test]
    fn the_log_says_no_secret() {
        kit::run(Setup::default(), |kit| async move {
            let kept = Kept::default();
            let log = hosting(&kit, &failing(&kit), &kept).await.log;
            let secret = format!("ghp_{}", "a1B2".repeat(9));
            log.fails("the drive d1", &[format!("401 with {secret}")]);
            log.fails(
                "the drive d2",
                &[format!("{} {secret}", "word ".repeat(90))],
            );
            log.fails("the drive d3", &["word ".repeat(90)]);
            let lines = kept.lines();
            assert_eq!(lines[0], "the drive d1: its reason holds a secret");
            assert_eq!(lines[1], "the drive d2: its reason holds a secret");
            let long = lines[2].strip_prefix("the drive d3: ").unwrap();
            assert_eq!(long.chars().count(), 300);
            assert!(long.ends_with('…'));
        });
    }
}

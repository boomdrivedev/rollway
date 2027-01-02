//! A command's connection to `rollway host` on the resident's socket
//! ([`super::led`]), through which it reads and writes a store that the resident
//! holds (residents-speak-json-lines-over-a-unix-socket).
//!
//! Each wait for a line has a bound. A connection that ends says nothing of the
//! store, so the command then opens it by itself.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::net::UnixStream;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use weir_bounded::span;
use weir_resident::serve::wire::{self, CallerHello, Code, Hello, NewEvent, Refusal};

use super::held::{Copied, Dump, Table};
use super::led::{Ask, Handed, Head, Line, Made, PROTOCOL};
use crate::events::Event;

/// How long the resident has for each line, beside what the ask itself lets it wait.
pub(crate) const ANSWERS_WITHIN: Duration = Duration::from_secs(60);

/// A connection on which the resident said its hello.
pub(crate) struct Connection {
    lines: BufReader<UnixStream>,
    pub(crate) hello: Hello,
    #[cfg(test)]
    _still: clock::Still,
}

/// Why no line came.
pub(crate) enum Broken {
    /// The connection ended.
    Ended,
    /// No line came in time, in words.
    Silent(String),
}

/// What came of the ask to give way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GaveWay {
    /// The resident ends. A service keeps it where it is `managed`.
    Ends { managed: bool },
    /// It runs on.
    Refused,
    /// It knows no such ask.
    KnowsNone,
}

/// What came of an ask.
pub(super) enum Answered<T> {
    Given(T),
    /// The resident does not hold the store.
    Unserved,
    Refused(Refusal),
}

impl Connection {
    /// Connects to the resident on `socket`: none where nothing listens there, or
    /// where it ends before its hello, or why it does not answer.
    pub(crate) async fn to(socket: &Path) -> Result<Option<Connection>, String> {
        #[cfg(test)]
        let still = clock::Still::while_it_is_open();
        let Ok(Ok(stream)) =
            tokio::time::timeout(ANSWERS_WITHIN, UnixStream::connect(socket)).await
        else {
            return Ok(None);
        };
        let pid = stream.peer_cred().ok().and_then(|peer| peer.pid());
        let pid = pid.and_then(|pid| u32::try_from(pid).ok());
        let mut lines = BufReader::new(stream);
        let own = CallerHello {
            client: "rollway".to_owned(),
            version: PROTOCOL.to_string(),
        };
        let own = serde_json::to_value(own).unwrap_or_default();
        let hello = match said(&mut lines, &own, pid).await {
            Ok(()) => heard(&mut lines, ANSWERS_WITHIN, pid).await,
            Err(broken) => Err(broken),
        };
        match hello.map(serde_json::from_value) {
            Ok(Ok(wire::Line::Hello(hello))) => Ok(Some(Connection {
                lines,
                hello,
                #[cfg(test)]
                _still: still,
            })),
            // It is no resident of Rollway's that answers so.
            Ok(_) | Err(Broken::Ended) => Ok(None),
            Err(Broken::Silent(why)) => Err(why),
        }
    }

    /// The next line, which has `within` beside [`ANSWERS_WITHIN`].
    async fn hears(&mut self, within: Duration) -> Result<Value, Broken> {
        let pid = Some(self.hello.pid);
        heard(&mut self.lines, ANSWERS_WITHIN + within, pid).await
    }

    /// Sends the ask `line`.
    pub(super) async fn says(&mut self, line: &Value) -> Result<(), Broken> {
        said(&mut self.lines, line, Some(self.hello.pid)).await
    }

    /// Sends `ask`, whose answer may wait `within`, and gives the first line of it.
    async fn asks(&mut self, ask: &Ask, within: Duration) -> Result<Answered<Line>, Broken> {
        self.says(&ask.line()).await?;
        self.answers(within).await
    }

    /// The next line of an answer.
    async fn answers(&mut self, within: Duration) -> Result<Answered<Line>, Broken> {
        let line = self.hears(within).await?;
        // A line of another form is none of this protocol's.
        match serde_json::from_value(line).map_err(|_| Broken::Ended)? {
            Line::Refused(refusal) if refusal.code == Code::Unserved => Ok(Answered::Unserved),
            Line::Refused(refusal) => Ok(Answered::Refused(refusal)),
            line => Ok(Answered::Given(line)),
        }
    }

    /// Asks the resident once to give way to a command of `version`, or where it is
    /// `managed` to the start of a service.
    pub(crate) async fn gives_way(
        &mut self,
        version: &str,
        managed: bool,
    ) -> Result<GaveWay, Broken> {
        let ask = Ask::GiveWay {
            version: version.to_owned(),
            managed,
        };
        match self.asks(&ask, Duration::ZERO).await? {
            Answered::Given(Line::GivesWay { managed }) => Ok(GaveWay::Ends { managed }),
            Answered::Given(_) => Err(Broken::Ended),
            Answered::Refused(refusal) if refusal.code == Code::Unread => Ok(GaveWay::KnowsNone),
            Answered::Refused(_) | Answered::Unserved => Ok(GaveWay::Refused),
        }
    }

    /// Returns once the connection ended: the resident lets each go at its end.
    pub(crate) async fn ends(&mut self) {
        #[cfg(test)]
        self._still.goes_on();
        while let Ok(read) = self.lines.fill_buf().await {
            let read = read.len();
            if read == 0 {
                return;
            }
            self.lines.consume(read);
        }
    }

    /// Reads the store `id` at one moment, its acts counted by the ledger that is
    /// `handed`, once its copy caught up with the cloud or `within` passed.
    pub(super) async fn reads(
        &mut self,
        id: &str,
        handed: Handed,
        within: Duration,
    ) -> Result<Answered<(Head, Result<Copied, String>)>, Broken> {
        let ask = Ask::Read {
            store: id.to_owned(),
            ledger: handed,
            within,
        };
        let head = match self.asks(&ask, within).await? {
            Answered::Given(Line::Head(head)) => head,
            Answered::Given(_) => return Err(Broken::Ended),
            Answered::Unserved => return Ok(Answered::Unserved),
            Answered::Refused(refusal) => return Ok(Answered::Refused(refusal)),
        };
        let mut tables: Vec<Table> = Vec::new();
        loop {
            match self.answers(Duration::ZERO).await? {
                Answered::Given(Line::Table(Made {
                    name,
                    made,
                    columns,
                })) => tables.push(Table {
                    name,
                    made,
                    columns,
                    rows: Vec::new(),
                }),
                Answered::Given(Line::Row(row)) => match tables.last_mut() {
                    Some(table) => table.rows.push(row),
                    None => return Err(Broken::Ended),
                },
                Answered::Given(Line::Read {}) => break,
                Answered::Refused(refusal) => return Ok(Answered::Refused(refusal)),
                Answered::Given(_) | Answered::Unserved => return Err(Broken::Ended),
            }
        }
        let dump = Dump {
            last: head.last,
            tables,
        };
        let copied = Copied::of(id, &head.client, head.waiting, &dump);
        Ok(Answered::Given((head, copied)))
    }

    /// Has the resident shut the store `id` until this connection ends.
    pub(super) async fn borrows(&mut self, id: &str) -> Result<Answered<()>, Broken> {
        let ask = Ask::Lend {
            store: id.to_owned(),
        };
        Ok(match self.asks(&ask, Duration::ZERO).await? {
            Answered::Given(Line::Lent {}) => Answered::Given(()),
            Answered::Given(_) => return Err(Broken::Ended),
            Answered::Unserved => Answered::Unserved,
            Answered::Refused(refusal) => Answered::Refused(refusal),
        })
    }

    /// Commits `events` to the store `id` as one, where its last event is still the one
    /// of the number `last`. Where no answer comes, they may be written.
    pub(super) async fn commits(
        &mut self,
        id: &str,
        events: &[Event],
        last: u64,
    ) -> Result<Answered<()>, Broken> {
        let events = events.iter().map(|event| NewEvent {
            name: event.name().to_owned(),
            args: event.args(),
        });
        let ask = wire::Ask::Commit {
            store: id.to_owned(),
            events: events.collect(),
            last: Some(last),
        };
        let ask = serde_json::to_value(ask).map_err(|_| Broken::Ended)?;
        self.says(&ask).await?;
        let line = self.hears(Duration::ZERO).await?;
        match serde_json::from_value(line) {
            Ok(wire::Line::Committed(_)) => Ok(Answered::Given(())),
            Ok(wire::Line::Refused(refusal)) if refusal.code == Code::Unserved => {
                Ok(Answered::Unserved)
            }
            Ok(wire::Line::Refused(refusal)) => Ok(Answered::Refused(refusal)),
            _ => Err(Broken::Ended),
        }
    }

    /// How many events of the store `id` wait for the cloud, once none does or
    /// `within` passed.
    pub(super) async fn settles(
        &mut self,
        id: &str,
        within: Duration,
    ) -> Result<Answered<usize>, Broken> {
        let ask = Ask::Settle {
            store: id.to_owned(),
            within,
        };
        match self.asks(&ask, within).await? {
            Answered::Given(Line::Settled { waiting }) => Ok(Answered::Given(waiting)),
            Answered::Given(_) => Err(Broken::Ended),
            Answered::Unserved => Ok(Answered::Unserved),
            Answered::Refused(refusal) => Ok(Answered::Refused(refusal)),
        }
    }
}

/// How long after the end of a connection for news the next one is tried.
const HEARS_AGAIN: Duration = Duration::from_secs(10);

/// The news of a store that the resident holds, heard by a task of its own for as long
/// as this stands. Without a resident there is none, and it is tried again each
/// [`HEARS_AGAIN`].
pub struct News {
    told: watch::Receiver<()>,
    task: JoinHandle<()>,
}

impl News {
    /// Hears the news of the store `id` on `socket`, on the current runtime.
    pub(super) fn of(socket: PathBuf, id: String) -> News {
        let (tells, told) = watch::channel(());
        let task = tokio::spawn(async move {
            loop {
                // It says how things stand no more once it ended, which changes nothing
                // of the looks that a run makes by itself.
                let _ = hears(&socket, &id, &tells).await;
                tokio::time::sleep(HEARS_AGAIN).await;
            }
        });
        News { told, task }
    }

    /// Returns once there is news that [`News::is_heard`] did not take.
    pub async fn comes(&mut self) {
        if self.told.changed().await.is_err() {
            std::future::pending::<()>().await;
        }
    }

    /// Takes all that came as heard: what comes from here on is news.
    pub fn is_heard(&mut self) {
        self.told.mark_unchanged();
    }
}

impl Drop for News {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// Tells `tells` of each piece of news of the store `id`, until the connection ends.
async fn hears(socket: &Path, id: &str, tells: &watch::Sender<()>) -> Result<(), Broken> {
    let connection = Connection::to(socket).await.map_err(Broken::Silent)?;
    let mut by = connection.ok_or(Broken::Ended)?;
    if by.hello.protocol != PROTOCOL {
        return Err(Broken::Ended);
    }
    let ask = Ask::News {
        store: id.to_owned(),
    };
    let mut line = by.asks(&ask, Duration::ZERO).await?;
    #[cfg(test)]
    by._still.goes_on();
    while let Answered::Given(Line::News {}) = line {
        tells.send_replace(());
        // It is silent for as long as nothing happens.
        let mut next = Vec::new();
        let read = by.lines.read_until(b'\n', &mut next).await;
        if read.is_err() || next.last() != Some(&b'\n') {
            return Err(Broken::Ended);
        }
        let next = serde_json::from_slice(&next).map_err(|_| Broken::Ended)?;
        line = Answered::Given(next);
    }
    Err(Broken::Ended)
}

/// Why the resident `pid` gave no line within `within`.
fn silent(pid: Option<u32>, within: Duration) -> Broken {
    let process = pid.map_or_else(String::new, |pid| format!(" (process {pid})"));
    Broken::Silent(format!(
        "rollway host{process}, which holds the plan's store, gave no answer within {}",
        span(within)
    ))
}

/// Writes `line`, which the resident of the process `pid` takes in time.
async fn said(
    lines: &mut BufReader<UnixStream>,
    line: &Value,
    pid: Option<u32>,
) -> Result<(), Broken> {
    let line = format!("{line}\n");
    let write = lines.get_mut().write_all(line.as_bytes());
    match tokio::time::timeout(ANSWERS_WITHIN, write).await {
        Ok(written) => written.map_err(|_| Broken::Ended),
        Err(_) => Err(silent(pid, ANSWERS_WITHIN)),
    }
}

/// The next line that comes `within` from the resident of the process `pid`.
async fn heard(
    lines: &mut BufReader<UnixStream>,
    within: Duration,
    pid: Option<u32>,
) -> Result<Value, Broken> {
    let mut line = Vec::new();
    match tokio::time::timeout(within, lines.read_until(b'\n', &mut line)).await {
        Err(_) => Err(silent(pid, within)),
        Ok(Ok(_)) if line.last() == Some(&b'\n') => {
            serde_json::from_slice(&line).map_err(|_| Broken::Ended)
        }
        Ok(_) => Err(Broken::Ended),
    }
}

/// The paused clock of a test, which jumps to the next timer wherever its runtime waits
/// for a socket, and so past each bound of a connection. Where a test asks for it, the
/// clock goes as fast as the real one instead while a connection is open.
#[cfg(test)]
pub(crate) mod clock {
    use std::cell::Cell;
    use std::time::Duration;

    use tokio::task::JoinHandle;

    /// How far the clock goes at once.
    const STEP: Duration = Duration::from_millis(2);

    thread_local! {
        static STANDS: Cell<bool> = const { Cell::new(false) };
    }

    /// Has the paused clock of each runtime of this thread go no faster than the real
    /// one, or not, while a connection to a resident is open.
    pub(crate) fn stands_while_connected(stands: bool) {
        STANDS.set(stands);
    }

    /// A connection that is open. A blocking task that runs keeps the clock from jumping.
    pub(super) struct Still(Option<JoinHandle<()>>);

    impl Still {
        pub(super) fn while_it_is_open() -> Still {
            Still(STANDS.get().then(|| {
                tokio::spawn(async {
                    loop {
                        let step = tokio::task::spawn_blocking(|| std::thread::sleep(STEP));
                        if step.await.is_err() {
                            return;
                        }
                        tokio::time::advance(STEP).await;
                    }
                })
            }))
        }

        /// Lets the clock go on, as the connection is one that waits for long.
        pub(super) fn goes_on(&mut self) {
            if let Some(steps) = self.0.take() {
                steps.abort();
            }
        }
    }

    impl Drop for Still {
        fn drop(&mut self) {
            self.goes_on();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    use rollway_rules::Rule;
    use serde_json::json;
    use tokio::net::UnixListener;
    use weir_resident::kit::cloud::TOKEN;
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::commands::support::{self, approved, id, no_bolt};
    use crate::drive::local;
    use crate::ledger::own::{plain, Log};
    use crate::resident::asks::tests::{is_back, stores, Served, Talk};
    use crate::resident::drive::Stores;
    use crate::resident::lead::Lead;
    use crate::store::drive_store::{DriveStore, Reached, WriteError};
    use crate::store::open::tests::{attach, BUILT, ROLLWAYS};
    use crate::store::open::Build;
    use crate::timber::script::Script;

    /// The id of the store of the drive `local`.
    const ID: &str = "rollway_local";

    /// The kit's store of the drive `local`, which refuses at once where another
    /// process holds it, so that a read that is not refused beside a resident went
    /// through it.
    fn store(kit: &Kit) -> DriveStore {
        let store = stores(kit)(&local(), &Default::default());
        store.waiting(Duration::ZERO, Duration::from_secs(5))
    }

    /// The unit `tidy` approved by a command that opens the store by itself.
    async fn has_work(kit: &Kit) {
        let host = support::host_of(store(kit), "");
        approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
    }

    async fn count(store: &DriveStore) -> Result<u64, String> {
        store.reading(|reading| reading.count()).await
    }

    /// Where nothing is at the socket's path, or a socket that a killed resident left,
    /// and where a resident does not hold the drive's store, a command opens the store
    /// by itself.
    #[test]
    fn a_read_not_through_the_resident() {
        kit::run(Setup::default(), |kit| async move {
            has_work(&kit).await;
            let folder = tempfile::tempdir().unwrap();
            let left = folder.path().join("left.sock");
            drop(UnixListener::bind(&left).unwrap());
            assert!(left.exists());
            for socket in [folder.path().join("none.sock"), left] {
                assert_eq!(count(&store(&kit).through(&socket)).await, Ok(2));
            }
            let served = Served::of(&kit).await;
            assert_eq!(count(&store(&kit).through(&served.socket)).await, Ok(2));
        });
    }

    /// A command that finds no resident, and then the store held, asks the socket
    /// again at each try, and reads through a resident that started meanwhile.
    #[test]
    fn a_read_through_the_resident_that_starts_meanwhile() {
        kit::run(Setup::default(), |kit| async move {
            has_work(&kit).await;
            let served = Served::of(&kit).await;
            let lead = served.leads(&kit, &local(), stores(&kit)).await;
            let folder = tempfile::tempdir().unwrap();
            let socket = folder.path().join("host.sock");
            let first = UnixListener::bind(&socket).unwrap();
            let starts = async {
                // The first try gets no hello, and the lead has the store already.
                drop(first.accept().await.unwrap());
                drop(first);
                std::fs::remove_file(&socket).unwrap();
                std::os::unix::fs::symlink(&served.socket, &socket).unwrap();
            };
            let waits = store(&kit).waiting(Duration::from_secs(20), Duration::ZERO);
            let waits = waits.through(&socket);
            let (read, ()) = tokio::join!(count(&waits), starts);
            assert_eq!(read, Ok(2));
            assert!(lead.store().await.is_some());
            lead.ends().await;
        });
    }

    /// A resident at `socket` that says `lines` to each caller, each after a line of
    /// the caller's, and then ends the connection.
    fn ends_after(kit: &Kit, listener: UnixListener, lines: Vec<Value>) {
        kit.tasks().spawn(|stop| async move {
            loop {
                let accepted = tokio::select! {
                    () = stop.cancelled() => return,
                    accepted = listener.accept() => accepted,
                };
                let mut caller = BufReader::new(accepted.unwrap().0);
                for line in &lines {
                    let mut asked = String::new();
                    caller.read_line(&mut asked).await.unwrap();
                    let line = format!("{line}\n");
                    caller.get_mut().write_all(line.as_bytes()).await.unwrap();
                }
            }
        });
    }

    /// Where the resident ends before its hello, before its answer or amid it, the
    /// command opens the store by itself.
    #[test]
    fn a_read_through_the_resident_that_ends() {
        kit::run(Setup::default(), |kit| async move {
            has_work(&kit).await;
            tokio::time::resume();
            let (revision, built_by) = BUILT;
            let hello = json!({"hello": {
                "version": "", "revision": revision, "build": built_by,
                "protocol": PROTOCOL, "stores": 1, "pid": 1,
            }});
            let head = json!({"head": {
                "client": "c", "last": 9, "waiting": 0, "source": "own", "ledger": "",
            }});
            for (n, lines) in [vec![], vec![hello.clone()], vec![hello, head]]
                .into_iter()
                .enumerate()
            {
                let folder = tempfile::tempdir().unwrap();
                let socket = folder.path().join("host.sock");
                ends_after(&kit, UnixListener::bind(&socket).unwrap(), lines);
                assert_eq!(count(&store(&kit).through(&socket)).await, Ok(2), "{n}");
            }
        });
    }

    /// A resident that takes the connection and says nothing refuses the command
    /// after 60 seconds, by its name and its process.
    #[test]
    fn a_read_through_the_resident_that_says_nothing() {
        kit::run(Setup::default(), |kit| async move {
            has_work(&kit).await;
            let folder = tempfile::tempdir().unwrap();
            let socket = folder.path().join("host.sock");
            let _listens = UnixListener::bind(&socket).unwrap();
            let refused = count(&store(&kit).through(&socket)).await.unwrap_err();
            let process = format!("rollway host (process {})", std::process::id());
            assert!(refused.starts_with(&process), "{refused}");
            assert!(refused.contains("60s"), "{refused}");
        });
    }

    /// The kit's stores, whose acts count by the computer's own ledger that `timber`
    /// gives.
    fn by_timber(kit: &Kit, timber: &Script) -> Stores {
        let (stores, timber) = (stores(kit), timber.clone());
        Arc::new(move |drive, halt| stores(drive, halt).by_timber(Arc::new(timber.clone())))
    }

    /// How a command reads the approvals of the plan: the standing, and what does not
    /// count.
    async fn answers(store: &DriveStore) -> (bool, usize) {
        let proposal = id(0xa1);
        let read = store.reading(|reading| {
            let standing = reading.standing()?;
            let waits = standing
                .proposal(&proposal)
                .is_some_and(|held| held.waits());
            Ok((waits, reading.passed_over()?.len()))
        });
        read.await.unwrap()
    }

    /// A key that its owner revokes while the resident runs counts for no approval at
    /// the next read, though timber answers the resident nothing. A ledger of another
    /// owner that a caller hands over counts nothing and changes nothing: the next
    /// command reads the plan as before.
    #[test]
    fn a_revoked_key_through_the_resident() {
        kit::run(Setup::default(), |kit| async move {
            let (owner, second) = (plain(1), plain(2));
            let before = Log::made(&owner).with_key(&second, &owner);
            let after = before.clone().without_key(&second, &owner);
            let timber = Script::default();
            timber.ledger(before.given());
            let of_command = by_timber(&kit, &timber);
            let command = |drive: &_| {
                let store = of_command(drive, &Default::default());
                store.waiting(Duration::ZERO, Duration::from_secs(5))
            };
            let host = support::host_of(command(&local()), "");
            support::made(&host, &id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let yes = support::yes_of(&host, &id(0xa1), &second).await;
            support::write(&host, "v1.ProposalAnswered", yes).await;

            let served = Served::of(&kit).await;
            let silent = by_timber(&kit, &Script::default());
            let lead = served.leads(&kit, &local(), silent).await;
            // Each command reads the ledger anew.
            let read = || answers_of(&kit, &timber, &served.socket);
            assert_eq!(read().await, (false, 0));

            let another = Log::made(&plain(3)).given();
            let mut caller = Talk::to(&served.socket).await;
            let ask = Ask::Read {
                store: ID.to_owned(),
                ledger: Handed::Own(another),
                within: Duration::ZERO,
            };
            let head = caller.ask(ask.line()).await;
            let ledger = head["head"]["ledger"].as_str().unwrap();
            assert!(ledger.contains("another ledger stands"), "{head}");
            drop(caller);
            assert_eq!(read().await, (false, 0));

            timber.ledger(after.given());
            assert_eq!(read().await, (true, 1));
            lead.ends().await;
            let alone = by_timber(&kit, &timber)(&local(), &Default::default());
            assert_eq!(answers(&alone).await, (true, 1));
        });
    }

    async fn answers_of(kit: &Kit, timber: &Script, socket: &Path) -> (bool, usize) {
        let store = by_timber(kit, timber)(&local(), &Default::default());
        let store = store.waiting(Duration::ZERO, Duration::from_secs(5));
        answers(&store.through(socket)).await
    }

    /// Where the cloud does not answer, a read, a read at once and a planning run say
    /// what they say where they open the store by themselves, and the planning run is
    /// refused both ways.
    #[test]
    fn a_silent_cloud_through_the_resident() {
        kit::run(Setup::default(), |kit| async move {
            has_work(&kit).await;
            attach(&kit.state().join("accounts"), "a", &[("local", ROLLWAYS)]);
            let served = Served::of(&kit).await;
            let each: [fn(DriveStore) -> DriveStore; 3] =
                [|store| store, DriveStore::at_once, DriveStore::from_source];
            let mut said = Vec::new();
            for through in [false, true] {
                let lead = match through {
                    true => Some(served.leads(&kit, &local(), stores(&kit)).await),
                    false => None,
                };
                for of in each {
                    let store = of(store(&kit).pulling(Duration::from_millis(300)));
                    let store = store.through(&served.socket);
                    let read = count(&store).await;
                    let behind = store.behind().expect("the copy is behind");
                    said.push((read.map_err(|_| ()), behind.cause, behind.since));
                }
                if let Some(lead) = lead {
                    assert!(lead.store().await.is_some());
                    lead.ends().await;
                }
            }
            let through = said.split_off(each.len());
            assert_eq!(through, said);
            let reads: Vec<_> = said.iter().map(|(read, ..)| *read).collect();
            assert_eq!(reads, [Ok(2), Ok(2), Err(())]);
        });
    }

    /// What a relay does with a commit that it hears.
    enum Does {
        /// Has another command write this event first.
        First(Box<Event>),
        /// Ends the resident and the connection: after the store took the commit, or
        /// with the commit never handed on.
        Ends { is_held: bool },
        /// Answers `unheld`, with the commit in the store or not.
        Unheld { is_held: bool },
    }

    /// A resident's socket between a command and the resident, which does to each
    /// commit what the test says, so that the test forces the order of events.
    struct Relay {
        socket: PathBuf,
        does: Mutex<VecDeque<Does>>,
        commits: AtomicUsize,
        /// How many connections are open.
        open: AtomicUsize,
        /// Another command, which goes to the resident past the relay.
        another: DriveStore,
        lead: Arc<Lead>,
        served: PathBuf,
        _folder: tempfile::TempDir,
    }

    impl Relay {
        async fn of(kit: &Kit, served: &Served, stores: Stores) -> Arc<Relay> {
            let another = stores(&local(), &Default::default());
            let lead = served.leads(kit, &local(), stores).await;
            assert!(lead.store().await.is_some(), "the resident holds the store");
            let folder = tempfile::tempdir().unwrap();
            let socket = folder.path().join("host.sock");
            let listener = UnixListener::bind(&socket).unwrap();
            let relay = Arc::new(Relay {
                socket,
                does: Mutex::default(),
                commits: AtomicUsize::new(0),
                open: AtomicUsize::new(0),
                another: another.through(&served.socket),
                lead,
                served: served.socket.clone(),
                _folder: folder,
            });
            let relays = relay.clone();
            kit.tasks().spawn(|stop| async move {
                let all = async {
                    loop {
                        let (caller, _) = listener.accept().await.unwrap();
                        relays.open.fetch_add(1, Ordering::SeqCst);
                        let relays = relays.clone();
                        tokio::spawn(async move {
                            let _ = relays.passes(caller).await;
                            relays.open.fetch_sub(1, Ordering::SeqCst);
                        });
                    }
                };
                tokio::select! {
                    () = stop.cancelled() => {}
                    () = all => {}
                }
            });
            relay
        }

        fn will(&self, does: impl IntoIterator<Item = Does>) {
            self.does.lock().unwrap().extend(does);
        }

        /// The commits that it heard since the last ask.
        fn heard(&self) -> usize {
            self.commits.swap(0, Ordering::SeqCst)
        }

        /// Hands on each line both ways until an end goes.
        async fn passes(&self, caller: UnixStream) -> std::io::Result<()> {
            let (from_caller, mut to_caller) = caller.into_split();
            let (from_host, mut to_host) = UnixStream::connect(&self.served).await?.into_split();
            let mut asks = BufReader::new(from_caller).lines();
            let mut answers = BufReader::new(from_host).lines();
            let unheld = json!({"refused": {"code": "unheld", "why": "it did not say so in time"}});
            loop {
                let line = tokio::select! {
                    ask = asks.next_line() => match ask? {
                        Some(ask) => ask,
                        None => return Ok(()),
                    },
                    answer = answers.next_line() => match answer? {
                        Some(answer) => {
                            to_caller.write_all(format!("{answer}\n").as_bytes()).await?;
                            continue;
                        }
                        None => return Ok(()),
                    },
                };
                let mut does = None;
                if line.contains(r#""op":"commit""#) {
                    self.commits.fetch_add(1, Ordering::SeqCst);
                    does = self.does.lock().unwrap().pop_front();
                }
                if let Some(Does::First(event)) = &does {
                    self.another.write(event).await.unwrap();
                }
                let is_handed_on = !matches!(
                    does,
                    Some(Does::Ends { is_held: false } | Does::Unheld { is_held: false })
                );
                if is_handed_on {
                    to_host.write_all(format!("{line}\n").as_bytes()).await?;
                }
                if let Some(Does::Ends { is_held } | Does::Unheld { is_held }) = does {
                    if is_held {
                        let answer = answers.next_line().await?.unwrap();
                        assert!(answer.contains("committed"), "{answer}");
                    }
                }
                match does {
                    Some(Does::Ends { .. }) => {
                        self.lead.ends().await;
                        return Ok(());
                    }
                    Some(Does::Unheld { .. }) => {
                        to_caller
                            .write_all(format!("{unheld}\n").as_bytes())
                            .await?;
                    }
                    _ => {}
                }
            }
        }
    }

    /// The proposal numbered `n`, of one unit in a repository that no other covers.
    fn proposal(n: u8) -> Event {
        let mut unit = no_bolt(&id(n), &format!("later-{n}"));
        unit["repository"] = json!(format!("boomdrivedev/later-{n}"));
        let made = support::proposal_made(&format!("{:032x}", 0x1000 + u32::from(n)), &[], &[unit]);
        Event::read("v1.ProposalMade", made).unwrap()
    }

    /// How often the log of `store` holds `event`.
    async fn times(store: &DriveStore, event: &Event) -> usize {
        let (name, own) = (event.name(), event.args());
        let read = store.reading(|reading| {
            let of_it = own["proposal"].as_str().unwrap_or_default();
            reading.events(name, "proposal", of_it)
        });
        let written = read.await.unwrap();
        written.iter().filter(|args| **args == own).count()
    }

    fn failed(written: Result<Reached, WriteError>) -> String {
        match written {
            Err(WriteError::Failed(why)) => why,
            other => panic!("the write did not fail: {other:?}"),
        }
    }

    /// Two answers to one proposal, each judged where it waits still: the one that
    /// comes second is judged again, and refused by the rule on an answered proposal.
    /// A refused act sends no commit.
    #[test]
    fn two_answers_written_through() {
        kit::run(Setup::default(), |kit| async move {
            let alone = support::host_of(store(&kit), "");
            support::made(&alone, &id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let yes = support::yes_of(&alone, &id(0xa1), &support::a_key()).await;
            let yes = Event::read("v1.ProposalAnswered", yes).unwrap();
            let served = Served::of(&kit).await;
            let relay = Relay::of(&kit, &served, stores(&kit)).await;
            relay.will([Does::First(Box::new(yes.clone()))]);

            let command = store(&kit).through(&relay.socket);
            let mut second = yes.args();
            second["notes"] = json!("As it is.");
            let second = support::signed_by(&support::a_key(), second);
            let second = Event::read("v1.ProposalAnswered", second).unwrap();
            for commits in [1, 0] {
                let refused = command.write(&second).await.unwrap_err();
                let WriteError::Refused { event: 0, refusal } = refused else {
                    panic!("{refused:?}");
                };
                assert_eq!(refusal.rule, Rule::ProposalNotWaiting, "{refusal:?}");
                assert_eq!(relay.heard(), commits);
            }
            assert_eq!(times(&command, &yes).await, 1);
            assert_eq!(times(&command, &second).await, 0);
            relay.lead.ends().await;
        });
    }

    /// A write that 31 others came before is written at the 32nd try, once. One that
    /// 32 came before is refused and not written.
    #[test]
    fn others_come_first_as_one_is_written_through() {
        kit::run(Setup::default(), |kit| async move {
            has_work(&kit).await;
            let served = Served::of(&kit).await;
            let relay = Relay::of(&kit, &served, stores(&kit)).await;
            let command = store(&kit).through(&relay.socket);

            relay.will((1..32).map(|n| Does::First(Box::new(proposal(n)))));
            let own = proposal(100);
            assert_eq!(command.write(&own).await.unwrap(), Reached::Store);
            assert_eq!(relay.heard(), 32);
            assert_eq!(times(&command, &own).await, 1);

            relay.will((32..64).map(|n| Does::First(Box::new(proposal(n)))));
            let refused = proposal(101);
            let why = failed(command.write(&refused).await);
            assert!(why.starts_with("others write rollway_local"), "{why}");
            assert_eq!(relay.heard(), 32);
            assert_eq!(times(&command, &refused).await, 0);
            relay.lead.ends().await;
        });
    }

    /// Where the resident ends before its answer, or says that it does not know, the
    /// command looks for its event: one that the store holds stands, and of another it
    /// says that nobody knows. It sends neither again.
    #[test]
    fn an_answer_lost_as_one_is_written_through() {
        let each = [true, false].map(|is_held| [Does::Ends { is_held }, Does::Unheld { is_held }]);
        for does in each.into_iter().flatten() {
            let (Does::Ends { is_held } | Does::Unheld { is_held }) = does else {
                unreachable!();
            };
            kit::run(Setup::default(), move |kit| async move {
                has_work(&kit).await;
                let served = Served::of(&kit).await;
                let relay = Relay::of(&kit, &served, stores(&kit)).await;
                let command = store(&kit).through(&relay.socket);
                relay.will([does]);
                let own = proposal(1);
                let written = command.write(&own).await;
                if is_held {
                    assert_eq!(written.unwrap(), Reached::Store);
                } else {
                    let why = failed(written);
                    assert!(why.starts_with("nobody knows yet whether"), "{why}");
                    assert!(why.contains("`rollway show`"), "{why}");
                }
                assert_eq!(relay.heard(), 1);
                assert_eq!(times(&command, &own).await, usize::from(is_held));
                relay.lead.ends().await;
            });
        }
    }

    /// While a key is asked for, no connection to the resident is open, and another
    /// command writes. The signed act then counts.
    #[test]
    fn a_signed_act_written_through() {
        kit::run(Setup::default(), |kit| async move {
            let alone = support::host_of(store(&kit), "");
            support::made(&alone, &id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let served = Served::of(&kit).await;
            let relay = Relay::of(&kit, &served, stores(&kit)).await;
            let command = store(&kit).through(&relay.socket);
            let head = command.reading_to_sign(|reading| reading.head()).await;
            assert!(head.is_ok());
            let host = support::host_of(command.clone(), "");
            let yes = support::yes_of(&host, &id(0xa1), &support::a_key()).await;
            let yes = Event::read("v1.ProposalAnswered", yes).unwrap();
            // The relay sees the end of a connection a moment after its caller.
            while relay.open.load(Ordering::SeqCst) > 0 {
                tokio::task::yield_now().await;
            }
            relay.another.write(&proposal(1)).await.unwrap();

            assert_eq!(command.write(&yes).await.unwrap(), Reached::Store);
            assert_eq!(answers(&command).await, (false, 0));
            relay.lead.ends().await;
        });
    }

    /// A yes whose notes changed after it was signed, given to the write with no
    /// command's own check before it: the write refuses it and sends the resident no
    /// commit, and the store stays as it was.
    #[test]
    fn a_yes_changed_after_its_signature_written_through() {
        kit::run(Setup::default(), |kit| async move {
            let owner = plain(1);
            let timber = Script::default();
            timber.ledger(Log::made(&owner).given());
            let of_command = by_timber(&kit, &timber);
            let store = of_command(&local(), &Default::default());
            let store = store.waiting(Duration::ZERO, Duration::from_secs(5));
            let alone = support::host_of(store.clone(), "");
            support::made(&alone, &id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let served = Served::of(&kit).await;
            let relay = Relay::of(&kit, &served, by_timber(&kit, &timber)).await;
            let command = store.through(&relay.socket);
            let host = support::host_of(command.clone(), "");
            let mut yes = support::yes_of(&host, &id(0xa1), &owner).await;
            yes["notes"] = json!("Changed after the signature.");
            let yes = Event::read("v1.ProposalAnswered", yes).unwrap();

            let why = failed(command.write(&yes).await);
            assert!(why.contains("is not written"), "{why}");
            assert_eq!(relay.heard(), 0);
            assert_eq!(count(&command).await, Ok(1));
            assert_eq!(answers(&command).await, (true, 0));
            relay.lead.ends().await;
        });
    }

    /// A yes that a change of its proposal reaches the cloud before: the store passes
    /// it over, and the command says so.
    #[test]
    fn a_signed_act_that_the_cloud_passes_over_written_through() {
        kit::run(Setup::default(), |kit| async move {
            let (synced, cloud) = support::synced(&kit).await;
            let alone = support::host_of(synced.clone(), "");
            support::made(&alone, &id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            // The cloud and the resident each let the clock run.
            tokio::time::pause();
            let served = Served::of(&kit).await;
            let of_lead = synced.clone();
            let relay = Relay::of(&kit, &served, Arc::new(move |_, _| of_lead.clone())).await;
            let command = synced.through(&relay.socket);
            let host = support::host_of(command.clone(), "");
            let yes = support::yes_of(&host, &id(0xa1), &support::a_key()).await;
            let yes = Event::read("v1.ProposalAnswered", yes).unwrap();
            let (read, _) = command.read().await.unwrap();
            let points = json!({
                "proposal": id(0xa1),
                "number": 1,
                "change": {"act": "points", "unit": id(0xc1), "points": 5},
                "place": support::PLACE,
                "signature": null,
                "at": support::AT,
            });
            let points = support::as_made(&read, 1, "v1.ProposalChanged", points);

            let pushes = cloud.pushes_of(TOKEN).len();
            cloud.hold_pushes_of(TOKEN);
            let first = async {
                while cloud.pushes_of(TOKEN).len() == pushes {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
                cloud.write("v1.ProposalChanged", points);
                cloud.let_pushes_go(TOKEN);
            };
            let (written, ()) = tokio::join!(command.write(&yes), first);
            let why = failed(written);
            assert!(
                why.starts_with("the store passed over your v1.ProposalAnswered"),
                "{why}"
            );
            assert_eq!(relay.heard(), 1);
            relay.lead.ends().await;
        });
    }

    /// The kit's store of the drive `local`, as a command of another build has it, which
    /// refuses at once where another process holds it.
    fn store_of_another_build(kit: &Kit) -> DriveStore {
        let folders = (kit.data().to_path_buf(), kit.state().to_path_buf());
        let build = Build::new(&"a".repeat(40), BUILT.1);
        DriveStore::new(Some(folders.0), Some(folders.1), local(), None, build)
            .by_ledger(Arc::new(crate::ledger::given::Given::members()))
            .waiting(Duration::ZERO, Duration::from_secs(5))
    }

    /// A read and a write of another build each borrow the store, and the resident then
    /// serves it again to a command of its own build, which reads what was written. It
    /// leads on: its socket is the same, and so is the lead.
    #[test]
    fn a_read_and_a_write_of_another_build() {
        kit::run(Setup::default(), |kit| async move {
            has_work(&kit).await;
            let served = Served::of(&kit).await;
            let lead = served.leads(&kit, &local(), stores(&kit)).await;
            let another = store_of_another_build(&kit).through(&served.socket);
            let own = store(&kit).through(&served.socket);

            assert_eq!(count(&another).await, Ok(2));
            is_back(&lead).await;
            assert_eq!(count(&own).await, Ok(2));

            let made = proposal(1);
            assert_eq!(another.write(&made).await.unwrap(), Reached::Store);
            is_back(&lead).await;
            assert_eq!(times(&own, &made).await, 1);
            assert_eq!(count(&own).await, Ok(3));
            let refused = count(&store(&kit)).await.unwrap_err();
            assert!(refused.starts_with("another process holds"), "{refused}");
            lead.ends().await;
        });
    }

    /// A resident of the command's own build that speaks another protocol lends the
    /// store too, and holds it again after.
    #[test]
    fn a_protocol_of_another_build() {
        kit::run(Setup::default(), |kit| async move {
            has_work(&kit).await;
            for protocol in [PROTOCOL - 1, PROTOCOL + 1] {
                let served = Served::by(&kit, BUILT, protocol).await;
                let lead = served.leads(&kit, &local(), stores(&kit)).await;
                let own = store(&kit).through(&served.socket);
                assert_eq!(count(&own).await, Ok(2));
                is_back(&lead).await;
                lead.ends().await;
                tokio::time::pause();
            }
        });
    }
}

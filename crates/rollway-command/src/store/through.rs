//! A command's connection to `rollway host` on the resident's socket
//! ([`super::led`]), through which it reads and writes a store that the resident
//! holds (residents-speak-json-lines-over-a-unix-socket).
//!
//! Each wait for a line has a bound. A connection that ends says nothing of the
//! store, so the command then opens it by itself.

use std::path::Path;
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::net::UnixStream;
use weir_bounded::span;
use weir_resident::serve::wire::{self, CallerHello, Code, Hello, Refusal};

use super::held::{Copied, Dump, Table};
use super::led::{Ask, Handed, Head, Line, Made, PROTOCOL};

/// How long the resident has for each line, beside what the ask itself lets it wait.
pub(super) const ANSWERS_WITHIN: Duration = Duration::from_secs(60);

/// A connection on which the resident said its hello.
pub(super) struct Connection {
    lines: BufReader<UnixStream>,
    pub(super) hello: Hello,
}

/// Why no line came.
pub(super) enum Broken {
    /// The connection ended.
    Ended,
    /// No line came in time, in words.
    Silent(String),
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
    pub(super) async fn to(socket: &Path) -> Result<Option<Connection>, String> {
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
            Ok(Ok(wire::Line::Hello(hello))) => Ok(Some(Connection { lines, hello })),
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

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::json;
    use tokio::net::UnixListener;
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::commands::support::{self, approved, id, no_bolt};
    use crate::drive::local;
    use crate::ledger::own::{plain, Log};
    use crate::resident::asks::tests::{stores, Served, Talk};
    use crate::resident::drive::Stores;
    use crate::store::drive_store::DriveStore;
    use crate::store::open::tests::{attach, ROLLWAYS};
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
            let (revision, built_by) = crate::store::open::tests::BUILT;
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
                    lead.ends().await;
                }
            }
            let through = said.split_off(each.len());
            assert_eq!(through, said);
            let reads: Vec<_> = said.iter().map(|(read, ..)| *read).collect();
            assert_eq!(reads, [Ok(2), Ok(2), Err(())]);
        });
    }
}

//! A made-up resident at Rollway's socket and lock, for the tests of who ends and who
//! follows: it says the hello that a test gives, takes the ask to give way as the test
//! says, and holds no store.

use std::fs::File;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use rollway_rules::reach::Keeper;
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::watch;
use tokio::task::JoinHandle;

use super::lock::tests::{held_by, lets_go};
use crate::store::led;

/// How it takes the ask to give way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Does {
    /// It answers that it ends, and does.
    GivesWay,
    Refuses,
    /// It knows no such ask, as one of an earlier version.
    KnowsNone,
    /// It ends with no answer.
    Ends,
    /// It answers that it ends, and stands still.
    Hangs,
}

/// What a test reads of it, also once it ended.
#[derive(Clone, Default)]
pub(crate) struct Seen {
    asks: Arc<Mutex<Vec<Value>>>,
    connections: Arc<AtomicUsize>,
}

impl Seen {
    /// Each ask to give way that it heard.
    pub(crate) fn asks(&self) -> Vec<Value> {
        self.asks.lock().unwrap().clone()
    }
}

pub(crate) struct StandIn {
    seen: Seen,
    task: JoinHandle<File>,
}

impl StandIn {
    /// A resident of `version` and the process `pid` in the state folder `state`, which
    /// `keeper` keeps. It holds the lock by `lock`, or takes it.
    pub(crate) fn starts(
        state: &Path,
        (version, pid): (&str, u32),
        keeper: Keeper,
        does: Does,
        lock: Option<File>,
    ) -> StandIn {
        let lock = held_by(state, pid, keeper, lock);
        let socket = led::socket(state);
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).unwrap();
        let seen = Seen::default();
        let at_work = Resident {
            hello: json!({"hello": {
                "version": version, "revision": "", "build": "", "stores": 1,
                "protocol": led::PROTOCOL, "pid": pid,
            }}),
            managed: keeper == Keeper::Service,
            does,
            seen: seen.clone(),
        };
        let task = tokio::spawn(async move {
            let (ends, mut ended) = watch::channel(false);
            let ends = Arc::new(ends);
            loop {
                let (caller, _) = tokio::select! {
                    biased;
                    _ = ended.changed() => return lock,
                    accepted = listener.accept() => accepted.unwrap(),
                };
                at_work.seen.connections.fetch_add(1, Ordering::SeqCst);
                let (at_work, ends) = (at_work.clone(), ends.clone());
                tokio::spawn(async move { at_work.converses(caller, &ends).await });
            }
        });
        StandIn { seen, task }
    }

    /// Each ask to give way that it heard.
    pub(crate) fn asks(&self) -> Vec<Value> {
        self.seen.asks()
    }

    /// The same, to read later.
    pub(crate) fn asks_later(&self) -> Seen {
        self.seen.clone()
    }

    pub(crate) fn connections(&self) -> usize {
        self.seen.connections.load(Ordering::SeqCst)
    }

    /// Waits for its end, and gives the lock, which is held still.
    pub(crate) async fn ends(self) -> File {
        self.task.await.unwrap()
    }

    /// Lets the lock go once it ends, as the end of a process does.
    pub(crate) fn frees_its_lock(self) -> Seen {
        let StandIn { seen, task } = self;
        tokio::spawn(async move { lets_go(&task.await.unwrap()) });
        seen
    }
}

#[derive(Clone)]
struct Resident {
    hello: Value,
    managed: bool,
    does: Does,
    seen: Seen,
}

impl Resident {
    /// Answers one caller until it goes or the resident ends.
    async fn converses(self, caller: UnixStream, ends: &watch::Sender<bool>) -> Option<()> {
        let mut lines = BufReader::new(caller);
        let _hello = hears(&mut lines).await?;
        says(&mut lines, &self.hello).await?;
        loop {
            let ask = hears(&mut lines).await?;
            if ask["ask"] != "give_way" {
                let why = json!({"code": "unserved", "why": "it holds no store"});
                says(&mut lines, &json!({"refused": why})).await?;
                continue;
            }
            self.seen.asks.lock().unwrap().push(ask);
            let refused = |code: &str| json!({"refused": {"code": code, "why": "it runs on"}});
            match self.does {
                Does::GivesWay | Does::Hangs => {
                    let line = json!({"gives_way": {"managed": self.managed}});
                    says(&mut lines, &line).await?;
                    if self.does == Does::GivesWay {
                        ends.send_replace(true);
                    }
                    return None;
                }
                Does::Ends => {
                    ends.send_replace(true);
                    return None;
                }
                Does::Refuses => says(&mut lines, &refused("unserved")).await?,
                Does::KnowsNone => says(&mut lines, &refused("unread")).await?,
            }
        }
    }
}

async fn hears(lines: &mut BufReader<UnixStream>) -> Option<Value> {
    let mut line = String::new();
    lines.read_line(&mut line).await.ok()?;
    serde_json::from_str(&line).ok()
}

async fn says(lines: &mut BufReader<UnixStream>, line: &Value) -> Option<()> {
    let line = format!("{line}\n");
    lines.get_mut().write_all(line.as_bytes()).await.ok()
}

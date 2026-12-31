//! The end of `rollway host`: why it ends, set once, and who may have it end. A client
//! asks it to give way on its socket, and weir's run judges that ask by the versions
//! (an-older-client-never-ends-a-newer-resident). The asks in progress are counted
//! under the one lock that the reason is set under, so no ask is cut off by an end for
//! being idle, and none begins once the resident ends.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::sync::watch;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;
use weir_resident::run::{Ask, Run, Why};

use super::NAME;

/// Why the resident ends, once there is a reason, with the asks in progress and the
/// moment at which something last happened. Its clones are one.
#[derive(Clone)]
pub struct Ending {
    now: Arc<Mutex<Now>>,
    /// Cancelled once there is a reason.
    is_set: CancellationToken,
    /// Tells each ask that stays open that the resident is else idle.
    is_there: watch::Sender<()>,
}

struct Now {
    why: Option<Why>,
    asks: usize,
    last: Instant,
}

/// An ask in progress, until it is dropped.
pub struct Begun(Ending);

impl Drop for Begun {
    fn drop(&mut self) {
        let mut now = self.0.now();
        now.asks -= 1;
        now.last = Instant::now();
    }
}

impl Default for Ending {
    fn default() -> Ending {
        Ending {
            now: Arc::new(Mutex::new(Now {
                why: None,
                asks: 0,
                last: Instant::now(),
            })),
            is_set: CancellationToken::new(),
            is_there: watch::Sender::new(()),
        }
    }
}

impl Ending {
    fn now(&self) -> MutexGuard<'_, Now> {
        self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Has the resident end for `why`, unless it ends for another reason already, and
    /// gives the reason that stands.
    pub fn set(&self, why: Why) -> Why {
        let why = self.now().why.get_or_insert(why).clone();
        self.is_set.cancel();
        why
    }

    /// Why the resident ends, or none while it runs on.
    pub fn why(&self) -> Option<Why> {
        self.now().why.clone()
    }

    /// Returns why the resident ends, once it does.
    pub async fn comes(&self) -> Why {
        loop {
            self.is_set.cancelled().await;
            if let Some(why) = self.why() {
                return why;
            }
        }
    }

    /// An ask that begins now, or none where the resident ends.
    pub fn begins(&self) -> Option<Begun> {
        let mut now = self.now();
        if now.why.is_some() {
            return None;
        }
        now.asks += 1;
        Some(Begun(self.clone()))
    }

    /// Takes it that something happened just now: an event entered a store, or a run
    /// ended.
    pub fn happens(&self) {
        self.now().last = Instant::now();
    }

    /// Changes each time that the resident would rest but for the asks in progress. weir
    /// reads nothing of a connection while an ask is answered, so an answer that stays
    /// open then writes a line, which alone shows whether its caller went.
    pub fn who_is_there(&self) -> watch::Receiver<()> {
        self.is_there.subscribe()
    }

    /// Has the resident end for being idle for `limit` where no ask is in progress and
    /// `may`, given how long ago something last happened, says so. Where an ask is, and
    /// alone holds it, this asks who is there.
    pub fn rests(&self, limit: Duration, may: impl FnOnce(Duration) -> bool) {
        let mut now = self.now();
        if now.why.is_some() {
            return;
        }
        if now.asks > 0 {
            drop(now);
            if may(limit) {
                self.is_there.send_replace(());
            }
            return;
        }
        if !may(now.last.elapsed()) {
            return;
        }
        now.why = Some(Why::Idle(limit));
        drop(now);
        self.is_set.cancel();
    }
}

/// The run of this resident, as an ask to end it finds it.
#[derive(Clone)]
pub struct Own {
    /// None once the resident stops.
    run: Arc<Mutex<Option<Run>>>,
    /// Whether a service keeps the resident: it starts the next one at its end
    /// (the-service-manager-starts-each-resident).
    pub managed: bool,
    pub ending: Ending,
}

impl Own {
    pub fn of(run: Run, managed: bool) -> Own {
        Own {
            run: Arc::new(Mutex::new(Some(run))),
            managed,
            ending: Ending::default(),
        }
    }

    /// One that has no run, and so ends for no ask.
    #[cfg(test)]
    pub(crate) fn none() -> Own {
        Own {
            run: Arc::default(),
            managed: false,
            ending: Ending::default(),
        }
    }

    fn run(&self) -> MutexGuard<'_, Option<Run>> {
        self.run.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes the run, to stop it.
    pub fn takes(&self) -> Option<Run> {
        self.run().take()
    }

    /// Why the resident ends for a client of `version`, whose process is `pid`, or why
    /// it does not: for a command where that is newer, and for a start of a service,
    /// which is `managed`, where that is not older and no service keeps this one. It
    /// ends nothing: the client is answered first.
    pub fn answers(&self, version: String, managed: bool, pid: Option<u32>) -> Result<Why, String> {
        if managed && self.managed {
            return Err(format!(
                "a service keeps this {NAME} and starts it again each time it ends, so the start of another by a service does not end it"
            ));
        }
        let ask = match managed {
            true => Ask::End {
                version,
                pid: pid.unwrap_or_default(),
            },
            false => Ask::TakeOver { version },
        };
        match &*self.run() {
            Some(run) => run.answer(&ask).map_err(|refused| refused.to_string()),
            None => Err(format!("this {NAME} ends already")),
        }
    }
}

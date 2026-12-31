//! How a command reaches the resident `rollway host` before it first opens the store: it
//! has an older one end, waits for the service's next one, starts one, or goes on by
//! itself, and says so to the person (rollway-has-a-resident-rollway-host). What it does
//! next is [`rollway_rules::reach::next`]; here is what it knows and how it does it.
//! Every way ends in the opening of the store, which asks a resident that holds it and
//! else opens it by itself. No connection and no lock outlives this.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use rollway_rules::reach::{next, Answers, Facts, Keeper, Part, Reason, Step};
use serde::{Deserialize, Serialize};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use tokio::sync::OnceCell;
use tokio::time::{timeout, timeout_at, Instant};
use weir_resident::version::{reach, Reach};
use weir_words::Held;

use super::cloud::USUALLY_IN;
use super::drive_store::{Clock, Tells};
use super::led;
use super::through::{Broken, Connection, GaveWay};
use crate::resident::lock::{self, HANDS_OVER_WITHIN};
use crate::resident::start::{self, comes_up, Came, Refused, Starts, COMES_UP_WITHIN, LOOKS_EVERY};

/// How long a service that brought an older version back is asked for no other.
const ASKS_AGAIN_AFTER: time::Duration = time::Duration::HOUR;

/// The file in the state folder that keeps such an ask.
const ASKED: &str = "host.asked";

const WAITS: &str = "Waiting for the new version of rollway host.";

const NONE_OF_THE_SERVICE: &str = "The computer's service starts rollway host, and none answers now. Start it by hand: rollway host";

const NONE_RUNS: &str = "No rollway host runs. The next command that changes something starts one.";

/// An ask to give way whose service brought the same older version back.
#[derive(Deserialize, Serialize)]
struct Asked {
    /// The version that asked.
    by: String,
    /// The older version.
    of: String,
    asked_at: String,
}

/// What a command reaches the resident by.
#[derive(Clone)]
pub struct Reaching {
    /// Rollway's state folder.
    pub state: PathBuf,
    /// The command's version, or empty where its installer wrote none.
    pub version: String,
    pub part: Part,
    /// What starts a resident.
    pub starts: Arc<dyn Starts>,
    pub clock: Clock,
    /// Tells the person, where there is one to tell.
    pub tells: Option<Tells>,
}

/// The way of a command to the resident, which each clone of its store shares: it is
/// gone once.
#[derive(Clone)]
pub struct Way {
    socket: PathBuf,
    /// None for a command that takes the resident as it is and starts none.
    reaching: Option<Reaching>,
    gone: Arc<OnceCell<Arrived>>,
}

/// Where the way ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arrived {
    /// Until when a resident that came up just now may still open the stores that it
    /// keeps, or none where it came up before.
    pub opens_until: Option<Instant>,
}

/// What a command did so far.
#[derive(Default)]
struct Done {
    /// What kept the resident that it had end.
    had_end: Option<Keeper>,
    /// The process of that one, which can answer until it is gone.
    gone: Option<u32>,
    /// The connection to it, until it ends.
    leaves: Option<Connection>,
    has_started: bool,
    /// Whether it asks no resident to end, an older one either.
    asks_none: bool,
    /// When the wait for the next one is over.
    end: Option<Instant>,
}

impl Way {
    /// The way to the resident on `socket` as it is.
    pub fn as_it_is(socket: PathBuf) -> Way {
        Way {
            socket,
            reaching: None,
            gone: Arc::default(),
        }
    }

    pub fn of(reaching: Reaching) -> Way {
        Way {
            socket: led::socket(&reaching.state),
            // It uses one as it is.
            reaching: Some(reaching).filter(|reaching| reaching.part != Part::Own),
            gone: Arc::default(),
        }
    }

    pub fn socket(&self) -> &Path {
        &self.socket
    }

    /// Goes the way, where no clone did.
    pub async fn goes(&self) -> Arrived {
        let goes = async {
            match &self.reaching {
                Some(reaching) => Box::pin(reaching.goes(&self.socket)).await,
                None => Arrived { opens_until: None },
            }
        };
        *self.gone.get_or_init(|| goes).await
    }

    /// Whether a resident answers now, on a command's state folder `state`. Where none
    /// does, one is started by the rules of the way, which a person was told of already,
    /// so this tells no line. It asks none to end and leaves no connection open.
    pub async fn wakes(&self, state: Option<&Path>) -> bool {
        if self.is_answered(state).await {
            return true;
        }
        let Some(reaching) = &self.reaching else {
            return false;
        };
        let quiet = Reaching {
            tells: None,
            ..reaching.clone()
        };
        let mut done = Done {
            asks_none: true,
            ..Done::default()
        };
        Box::pin(quiet.goes_on(&self.socket, &mut done)).await;
        self.is_answered(state).await
    }

    /// Whether a resident answers, or holds its lock where the socket does not say.
    async fn is_answered(&self, state: Option<&Path>) -> bool {
        match Connection::to(&self.socket).await {
            Ok(by) => by.is_some(),
            Err(_) => state.is_some_and(lock::is_running),
        }
    }
}

/// `version` as a line names a Rollway by it.
fn named(version: &str) -> String {
    match version {
        "" => "a rollway of no version".to_owned(),
        version => format!("rollway {version}"),
    }
}

impl Reaching {
    /// Tells the person `words`, or that they held a secret.
    fn says(&self, words: &str) {
        let Some(tells) = &self.tells else {
            return;
        };
        if weir_words::holds(words, Held::Secret) {
            tells("What rollway has to say of rollway host holds a secret.");
        } else {
            tells(words);
        }
    }

    async fn goes(&self, socket: &Path) -> Arrived {
        let mut done = Done::default();
        if !self.goes_on(socket, &mut done).await {
            // It had one end.
            let mut rest = Box::pin(self.goes_on(socket, &mut done));
            if timeout(USUALLY_IN, &mut rest).await.is_err() {
                self.says(WAITS);
                rest.await;
            }
        }
        let is_new = done.had_end.is_some() || done.has_started;
        Arrived {
            opens_until: is_new.then(|| Instant::now() + COMES_UP_WITHIN),
        }
    }

    /// Takes each step up to the end of the way, or up to the moment at which a
    /// resident began to end by this command, and gives whether it is the end.
    async fn goes_on(&self, socket: &Path, done: &mut Done) -> bool {
        self.waits_for_its_end(done).await;
        loop {
            let answers = match Connection::to(socket).await {
                Ok(by) => by.filter(|by| Some(by.hello.pid) != done.gone),
                // The opening says why.
                Err(_) => return true,
            };
            let is_over = done.end.is_some_and(|end| Instant::now() >= end);
            if answers.is_none() && done.had_end == Some(Keeper::Nobody) && !done.has_started {
                // The last one is at its end still, or another that follows it is at its
                // start.
                if lock::is_running(&self.state) {
                    if is_over {
                        return true;
                    }
                    tokio::time::sleep(LOOKS_EVERY).await;
                    continue;
                }
            }
            let answered = answers.as_ref().map(|by| by.hello.version.clone());
            let was_brought_back = answered.as_deref().is_some_and(|of| self.was_asked(of));
            let is_older = answered
                .as_deref()
                .is_some_and(|of| !done.asks_none && self.reach(Some(of)) == Reach::TakeOver);
            let last_kept_by = lock::last_kept_by(&self.state);
            let step = next(&Facts {
                answers: answers.as_ref().map(|_| Answers { is_older }),
                was_brought_back,
                part: self.part,
                last_kept_by,
                may_start: self.reach(None) == Reach::Start,
                had_end: done.had_end,
                has_started: done.has_started,
                is_over,
            });
            match (step, answers) {
                (Step::AskToGiveWay, Some(by)) => return !self.asks(by, last_kept_by, done).await,
                (Step::Use | Step::AskToGiveWay, _) => {
                    let of = answered.unwrap_or_default();
                    let is_brought = done.had_end.is_some() && last_kept_by == Keeper::Service;
                    if is_older && is_brought && !was_brought_back {
                        self.keeps_the_ask(&of);
                    }
                    if is_older && (is_brought || was_brought_back) {
                        self.says(&format!(
                            "The computer's service still starts {}, which is older than {}. Update the service.",
                            named(&of),
                            self.version
                        ));
                    }
                    return true;
                }
                (Step::Wait, _) => tokio::time::sleep(LOOKS_EVERY).await,
                (Step::Start, _) => {
                    if !self.starts(done).await {
                        return true;
                    }
                }
                (Step::Alone(why), _) => {
                    self.says_why(why);
                    return true;
                }
            }
        }
    }

    fn reach(&self, answered: Option<&str>) -> Reach {
        reach(&self.state, &self.version, answered)
    }

    /// Asks the resident at the end of `by`, the last that `keeper` kept, to give way,
    /// and gives whether it ends.
    async fn asks(&self, mut by: Connection, keeper: Keeper, done: &mut Done) -> bool {
        let pid = by.hello.pid;
        let end = Instant::now() + HANDS_OVER_WITHIN;
        let keeper = match timeout_at(end, by.gives_way(&self.version, false)).await {
            Ok(Ok(GaveWay::Ends { managed: true })) => Keeper::Service,
            Ok(Ok(GaveWay::Ends { managed: false })) => Keeper::Nobody,
            // It ends as another asked it, or for a reason of its own.
            Ok(Err(Broken::Ended)) => keeper,
            Ok(Ok(GaveWay::KnowsNone)) => {
                self.says(&format!(
                    "An older rollway host runs as process {pid}, and it cannot be asked to end. End it to have this version run your plan."
                ));
                return false;
            }
            Ok(Ok(GaveWay::Refused) | Err(Broken::Silent(_))) | Err(_) => return false,
        };
        *done = Done {
            had_end: Some(keeper),
            gone: Some(pid),
            leaves: Some(by),
            has_started: false,
            asks_none: false,
            end: Some(end),
        };
        true
    }

    /// Waits until the resident that this command had end let its connection go.
    async fn waits_for_its_end(&self, done: &mut Done) {
        if let (Some(mut by), Some(end)) = (done.leaves.take(), done.end) {
            let _ = timeout_at(end, by.ends()).await;
        }
    }

    /// Has a resident start, and gives whether to look again.
    async fn starts(&self, done: &mut Done) -> bool {
        done.end = Some(Instant::now() + COMES_UP_WITHIN);
        // Also where another's came up, so that each command waits for one at most.
        done.has_started = true;
        match comes_up(&self.state, self.starts.clone(), COMES_UP_WITHIN).await {
            Came::Up { .. } => true,
            Came::Silent => {
                self.says_why(Reason::DidNotComeUp);
                false
            }
            Came::Refused(Refused { by, why }) => {
                self.says(&format!(
                    "No rollway host runs, and {by} did not start one: {why}. Start it: rollway host"
                ));
                false
            }
        }
    }

    /// Says why the command goes on by itself.
    fn says_why(&self, why: Reason) {
        match why {
            Reason::Quiet => {}
            Reason::NoneRuns => self.says(NONE_RUNS),
            Reason::NoneOfTheService => self.says(NONE_OF_THE_SERVICE),
            Reason::ServiceStartedNone => self.says(&format!(
                "The computer's service started no new rollway host in {} seconds. Look at the service.",
                HANDS_OVER_WITHIN.as_secs()
            )),
            Reason::TooOld => {
                if let Reach::StartNone(refused) = self.reach(None) {
                    self.says(&format!(
                        "No rollway host runs, and this rollway starts none: {refused}"
                    ));
                }
            }
            Reason::DidNotComeUp => self.says(&format!(
                "rollway host was started and did not answer in {} seconds. Its log: {}",
                COMES_UP_WITHIN.as_secs(),
                start::log(&self.state).display()
            )),
        }
    }

    /// Whether a command of this version had a resident of the version `of` end within
    /// the last hour, and a service brought that version back. A file that does not read
    /// says nothing.
    fn was_asked(&self, of: &str) -> bool {
        let text = std::fs::read_to_string(self.state.join(ASKED)).unwrap_or_default();
        let Ok(asked) = serde_json::from_str::<Asked>(&text) else {
            return false;
        };
        let Ok(at) = OffsetDateTime::parse(&asked.asked_at, &Rfc3339) else {
            return false;
        };
        let since = (self.clock)() - at;
        // A clock that was set back says nothing.
        let is_recent = !since.is_negative() && since < ASKS_AGAIN_AFTER;
        is_recent && asked.by == self.version && asked.of == of
    }

    /// Keeps that a service brought the version `of` back. One that is not kept has the
    /// next command ask again.
    fn keeps_the_ask(&self, of: &str) {
        let Ok(asked_at) = (self.clock)().format(&Rfc3339) else {
            return;
        };
        let asked = Asked {
            by: self.version.clone(),
            of: of.to_owned(),
            asked_at,
        };
        if let Ok(text) = serde_json::to_string(&asked) {
            let _ = std::fs::write(self.state.join(ASKED), format!("{text}\n"));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::time::Duration;

    use serde_json::{json, Value};
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::commands::support::{self, approved, id, no_bolt};
    use crate::drive::local;
    use crate::resident::drive::tests::stores;
    use crate::resident::lock::tests::{has_run, held_by, lets_go};
    use crate::resident::stand_in::{Does, Seen, StandIn};
    use crate::resident::start::tests::Made;
    use crate::store::through::clock::stands_while_connected;

    const OLD: &str = "0.8.0";
    const NEW: &str = "0.9.0";

    /// A computer whose commands a test runs: its state folder and its clock.
    struct Computer {
        folder: tempfile::TempDir,
        now: Arc<Mutex<OffsetDateTime>>,
    }

    impl Computer {
        /// One on which each version of `run` has run as the resident.
        fn that_ran(run: &[&str]) -> Computer {
            stands_while_connected(true);
            let folder = tempfile::tempdir().unwrap();
            for version in run {
                has_run(folder.path(), version);
            }
            let now = OffsetDateTime::from_unix_timestamp(1_796_115_600).unwrap();
            let now = Arc::new(Mutex::new(now));
            Computer { folder, now }
        }

        fn state(&self) -> &Path {
            self.folder.path()
        }

        /// A resident at work on it.
        fn runs(&self, of: (&str, u32), keeper: Keeper, does: Does) -> StandIn {
            StandIn::starts(self.state(), of, keeper, does, None)
        }

        /// The last resident, which `keeper` kept, has ended.
        fn has_run_one_of(&self, keeper: Keeper) {
            lets_go(&held_by(self.state(), 5, keeper, None));
        }

        /// A starter whose resident of `version` comes up at once.
        fn starter(&self, version: &'static str) -> Arc<Made<impl Fn() -> Result<(), Refused>>> {
            let state = self.state().to_path_buf();
            Made::new(move || {
                let of = (version, 9);
                StandIn::starts(&state, of, Keeper::Nobody, Does::Refuses, None);
                Ok(())
            })
        }

        /// The way of a command, and the lines that it tells.
        fn command(
            &self,
            version: &str,
            part: Part,
            starts: Arc<dyn Starts>,
        ) -> (Way, Arc<Mutex<Vec<String>>>) {
            let told: Arc<Mutex<Vec<String>>> = Arc::default();
            let (tells, now) = (told.clone(), self.now.clone());
            let way = Way::of(Reaching {
                state: self.state().to_path_buf(),
                version: version.to_owned(),
                part,
                starts,
                clock: Arc::new(move || *now.lock().unwrap()),
                tells: Some(Arc::new(move |words: &str| {
                    tells.lock().unwrap().push(words.to_owned());
                })),
            });
            (way, told)
        }

        /// Has a command go its way, twice, as its second opening does, and gives what it
        /// told, with the state folder by a fixed name.
        async fn goes(&self, version: &str, part: Part, starts: Arc<dyn Starts>) -> String {
            let (way, told) = self.command(version, part, starts);
            let first = way.goes().await;
            assert_eq!(way.clone().goes().await, first);
            let told = told.lock().unwrap().join("\n");
            told.replace(self.state().to_str().unwrap(), "<state>")
        }
    }

    /// The ask of a command of [`NEW`].
    fn asked_once() -> Vec<Value> {
        vec![json!({"ask": "give_way", "version": NEW, "managed": false})]
    }

    /// The end of `first`, after which the service starts one of `version` `after`
    /// seconds later. The lock was free at no moment.
    async fn follows(state: &Path, first: StandIn, version: &str, after: u64) -> (Seen, StandIn) {
        let heard = first.asks_later();
        let lock = first.ends().await;
        tokio::time::sleep(Duration::from_secs(after)).await;
        let of = (version, 8);
        let next = StandIn::starts(state, of, Keeper::Service, Does::GivesWay, Some(lock));
        (heard, next)
    }

    /// An older one that a command started ends, and the command starts the next, a
    /// read too.
    #[test]
    fn an_update() {
        for part in [Part::Reads, Part::Changes] {
            kit::run(Setup::default(), move |_kit| async move {
                let computer = Computer::that_ran(&[OLD]);
                let first = computer.runs((OLD, 7), Keeper::Nobody, Does::GivesWay);
                let first = first.frees_its_lock();
                let starts = computer.starter(NEW);
                assert_eq!(computer.goes(NEW, part, starts.clone()).await, "");
                assert_eq!(first.asks(), asked_once());
                assert_eq!(starts.starts(), 1);
            });
        }
    }

    /// A command of an older version and one of none use the resident as it is.
    #[test]
    fn an_older_command_beside_a_resident() {
        kit::run(Setup::default(), |_kit| async move {
            let computer = Computer::that_ran(&[NEW]);
            let resident = computer.runs((NEW, 7), Keeper::Nobody, Does::GivesWay);
            let starts = computer.starter(OLD);
            for version in [OLD, "", NEW] {
                for part in [Part::Reads, Part::Changes] {
                    assert_eq!(computer.goes(version, part, starts.clone()).await, "");
                }
            }
            assert_eq!((resident.asks(), starts.starts()), (vec![], 0));
        });
    }

    /// One that refuses, and one that knows no such ask, are asked once and used.
    #[test]
    fn one_that_runs_on() {
        for does in [Does::Refuses, Does::KnowsNone] {
            kit::run(Setup::default(), move |_kit| async move {
                let computer = Computer::that_ran(&[OLD]);
                let resident = computer.runs((OLD, 123), Keeper::Nobody, does);
                let starts = computer.starter(NEW);
                let told = computer.goes(NEW, Part::Changes, starts.clone()).await;
                assert_eq!((resident.asks(), starts.starts()), (asked_once(), 0));
                if does == Does::KnowsNone {
                    insta::assert_snapshot!("it-knows-no-such-ask", told);
                } else {
                    assert_eq!(told, "");
                }
            });
        }
    }

    /// A process that Rollway started by itself asks an older one nothing, and starts
    /// none where none runs.
    #[test]
    fn a_process_of_its_own() {
        kit::run(Setup::default(), |_kit| async move {
            let computer = Computer::that_ran(&[OLD]);
            let starts = computer.starter(NEW);
            assert_eq!(computer.goes(NEW, Part::Own, starts.clone()).await, "");
            let resident = computer.runs((OLD, 7), Keeper::Nobody, Does::GivesWay);
            assert_eq!(computer.goes(NEW, Part::Own, starts.clone()).await, "");
            assert_eq!((resident.connections(), starts.starts()), (0, 0));
        });
    }

    /// The service's next one is waited for, and after 2 seconds the command says so.
    #[test]
    fn the_service_starts_the_next_one() {
        for after in [1, 4] {
            kit::run(Setup::default(), move |_kit| async move {
                let computer = Computer::that_ran(&[OLD]);
                let first = computer.runs((OLD, 7), Keeper::Service, Does::GivesWay);
                let starts = computer.starter(NEW);
                let goes = computer.goes(NEW, Part::Reads, starts.clone());
                let next = follows(computer.state(), first, NEW, after);
                let (told, (first, next)) = tokio::join!(goes, next);
                assert_eq!(first.asks(), asked_once());
                assert_eq!((next.asks(), starts.starts()), (vec![], 0));
                assert_eq!(told, if after > 2 { WAITS } else { "" });
            });
        }
    }

    #[test]
    fn the_service_starts_none() {
        kit::run(Setup::default(), |_kit| async move {
            let computer = Computer::that_ran(&[OLD]);
            let first = computer.runs((OLD, 7), Keeper::Service, Does::GivesWay);
            first.frees_its_lock();
            let starts = computer.starter(NEW);
            let begun = Instant::now();
            let told = computer.goes(NEW, Part::Reads, starts.clone()).await;
            assert!(begun.elapsed() >= HANDS_OVER_WITHIN);
            assert_eq!(starts.starts(), 0);
            insta::assert_snapshot!("the-service-started-none", told);
        });
    }

    /// The service brings the older version back: ten more commands ask it nothing, and
    /// each says to update the service. After an hour one asks again.
    #[test]
    fn a_service_that_was_not_updated() {
        kit::run(Setup::default(), |_kit| async move {
            let computer = Computer::that_ran(&[OLD]);
            let first = computer.runs((OLD, 7), Keeper::Service, Does::GivesWay);
            let starts = computer.starter(NEW);
            let goes = computer.goes(NEW, Part::Changes, starts.clone());
            let next = follows(computer.state(), first, OLD, 1);
            let (told, (first, next)) = tokio::join!(goes, next);
            assert_eq!(first.asks(), asked_once());
            insta::assert_snapshot!("the-service-still-starts-the-older-version", told);
            let kept = std::fs::read_to_string(computer.state().join(ASKED)).unwrap();
            let kept: Value = serde_json::from_str(&kept).unwrap();
            let at = "2026-12-01T09:00:00Z";
            assert_eq!(kept, json!({"by": NEW, "of": OLD, "asked_at": at}));

            for part in [Part::Reads, Part::Changes].repeat(5) {
                *computer.now.lock().unwrap() += time::Duration::minutes(5);
                assert_eq!(computer.goes(NEW, part, starts.clone()).await, told);
            }
            assert_eq!(next.asks(), Vec::<Value>::new());
            *computer.now.lock().unwrap() += time::Duration::minutes(10);
            let heard = next.frees_its_lock();
            computer.goes(NEW, Part::Reads, starts.clone()).await;
            assert_eq!((heard.asks(), starts.starts()), (asked_once(), 0));
        });
    }

    /// An ask of another pair of versions, one of a later moment and a file that does not
    /// read say nothing of this one.
    #[test]
    fn an_ask_that_says_nothing() {
        for kept in [
            r#"{"by":"0.9.1","of":"0.8.0","asked_at":"2026-12-01T09:00:00Z"}"#,
            r#"{"by":"0.9.0","of":"0.7.0","asked_at":"2026-12-01T09:00:00Z"}"#,
            r#"{"by":"0.9.0","of":"0.8.0","asked_at":"2026-12-01T09:00:01Z"}"#,
            r#"{"by":"0.9.0","of":"0.8.0","asked_at":"today"}"#,
            "{",
        ] {
            kit::run(Setup::default(), move |_kit| async move {
                let computer = Computer::that_ran(&[OLD]);
                std::fs::write(computer.state().join(ASKED), kept).unwrap();
                let resident = computer.runs((OLD, 7), Keeper::Nobody, Does::Refuses);
                let starts = computer.starter(NEW);
                assert_eq!(computer.goes(NEW, Part::Reads, starts).await, "");
                assert_eq!(resident.asks(), asked_once(), "{kept}");
            });
        }
    }

    /// With none running, one that can change something starts one, also where the last
    /// one was a command's. One that only reads starts none, and says that none runs
    /// until one does.
    #[test]
    fn the_first_that_changes_something() {
        kit::run(Setup::default(), |_kit| async move {
            let computer = Computer::that_ran(&[]);
            let starts = computer.starter(NEW);
            let told = computer.goes(NEW, Part::Reads, starts.clone()).await;
            assert_eq!(starts.starts(), 0);
            insta::assert_snapshot!("a-read-and-none-runs", told);
            let (way, told) = computer.command(NEW, Part::Changes, starts.clone());
            assert!(way.goes().await.opens_until.is_some());
            assert_eq!(starts.starts(), 1);
            assert_eq!(*told.lock().unwrap(), Vec::<String>::new());
            let (way, _) = computer.command(NEW, Part::Changes, starts.clone());
            assert_eq!(way.goes().await.opens_until, None, "it ran before");
            assert_eq!(computer.goes(NEW, Part::Reads, starts.clone()).await, "");
            assert_eq!(starts.starts(), 1);
        });
    }

    /// The last one, which nobody kept, has ended, as one does for being idle: each read
    /// says at once that none runs, and starts none.
    #[test]
    fn a_read_after_the_last_one_ended() {
        kit::run(Setup::default(), |_kit| async move {
            let computer = Computer::that_ran(&[NEW]);
            computer.has_run_one_of(Keeper::Nobody);
            let starts = computer.starter(NEW);
            for _ in 0..2 {
                let begun = Instant::now();
                let told = computer.goes(NEW, Part::Reads, starts.clone()).await;
                assert!(begun.elapsed() < LOOKS_EVERY, "it waits for none");
                insta::assert_snapshot!("a-read-and-none-runs", told);
            }
            assert_eq!(starts.starts(), 0);
        });
    }

    #[test]
    fn two_commands_at_once() {
        kit::run(Setup::default(), |_kit| async move {
            let computer = Computer::that_ran(&[]);
            let starts = computer.starter(NEW);
            let goes = || computer.goes(NEW, Part::Changes, starts.clone());
            let told = tokio::join!(goes(), goes());
            assert_eq!(told, (String::new(), String::new()));
            assert_eq!(starts.starts(), 1);
        });
    }

    #[test]
    fn one_that_does_not_come_up() {
        kit::run(Setup::default(), |_kit| async move {
            let computer = Computer::that_ran(&[]);
            let starts = Made::new(|| Ok(()));
            let told = computer.goes(NEW, Part::Changes, starts.clone()).await;
            assert_eq!(starts.starts(), 1);
            insta::assert_snapshot!("it-did-not-come-up", told);
        });
    }

    #[test]
    fn a_service_manager_that_refuses() {
        kit::run(Setup::default(), |_kit| async move {
            let computer = Computer::that_ran(&[]);
            let starts = Made::new(|| {
                Err(Refused {
                    by: "launchd",
                    why: "Bootstrap failed: 1: Operation not permitted".to_owned(),
                })
            });
            let told = computer.goes(NEW, Part::Changes, starts.clone()).await;
            assert_eq!(starts.starts(), 1);
            insta::assert_snapshot!("launchd-refused", told);
        });
    }

    /// A service kept the last one, and none answers: nothing is started, and each
    /// command says so at once, a read too. After one of a person's, commands start one again.
    #[test]
    fn none_beside_a_service() {
        kit::run(Setup::default(), |_kit| async move {
            let computer = Computer::that_ran(&[NEW]);
            computer.has_run_one_of(Keeper::Service);
            let starts = computer.starter(NEW);
            for part in [Part::Reads, Part::Changes] {
                let begun = Instant::now();
                let told = computer.goes(NEW, part, starts.clone()).await;
                assert!(begun.elapsed() < LOOKS_EVERY, "it waits for none");
                insta::assert_snapshot!("none-beside-a-service", told);
            }
            assert_eq!(starts.starts(), 0);

            computer.has_run_one_of(Keeper::Nobody);
            assert_eq!(computer.goes(NEW, Part::Changes, starts.clone()).await, "");
            assert_eq!(starts.starts(), 1);
        });
    }

    /// A command older than the newest that has run starts none, and one of no version
    /// where one has run. Each says why, a read too. A program that reads the answer is told nothing.
    #[test]
    fn an_older_command_with_none_running() {
        kit::run(Setup::default(), |_kit| async move {
            let computer = Computer::that_ran(&[NEW]);
            let starts = computer.starter(OLD);
            for part in [Part::Reads, Part::Changes] {
                let told = computer.goes(OLD, part, starts.clone()).await;
                insta::assert_snapshot!("it-is-too-old", told);
                let told = computer.goes("", part, starts.clone()).await;
                insta::assert_snapshot!("it-has-no-version", told);
                let (way, told) = computer.command(OLD, part, starts.clone());
                let quiet = Way::of(Reaching {
                    tells: None,
                    ..way.reaching.unwrap()
                });
                assert_eq!(quiet.goes().await.opens_until, None);
                assert_eq!(*told.lock().unwrap(), Vec::<String>::new());
            }
            assert_eq!(starts.starts(), 0);
        });
    }

    /// One that ends between its hello and its answer had its end from another: what
    /// kept it says who starts the next.
    #[test]
    fn one_that_ends_before_its_answer() {
        kit::run(Setup::default(), |_kit| async move {
            let computer = Computer::that_ran(&[OLD]);
            let first = computer.runs((OLD, 7), Keeper::Nobody, Does::Ends);
            first.frees_its_lock();
            let starts = computer.starter(NEW);
            assert_eq!(computer.goes(NEW, Part::Reads, starts.clone()).await, "");
            assert_eq!(starts.starts(), 1);
        });
        kit::run(Setup::default(), |_kit| async move {
            let computer = Computer::that_ran(&[OLD]);
            let first = computer.runs((OLD, 7), Keeper::Service, Does::Ends);
            let starts = computer.starter(NEW);
            let goes = computer.goes(NEW, Part::Reads, starts.clone());
            let next = follows(computer.state(), first, NEW, 1);
            let (told, _next) = tokio::join!(goes, next);
            assert_eq!((told.as_str(), starts.starts()), ("", 0));
        });
    }

    /// One that says that it ends and stands still has no other started beside it.
    #[test]
    fn one_that_hangs_at_its_end() {
        kit::run(Setup::default(), |_kit| async move {
            let computer = Computer::that_ran(&[OLD]);
            let _first = computer.runs((OLD, 7), Keeper::Nobody, Does::Hangs);
            let starts = computer.starter(NEW);
            let begun = Instant::now();
            let told = computer.goes(NEW, Part::Changes, starts.clone()).await;
            assert!(begun.elapsed() >= HANDS_OVER_WITHIN);
            assert_eq!((told.as_str(), starts.starts()), (WAITS, 0));
        });
    }

    /// Whether a resident answers after the write of a command whose way is `way`. No
    /// connection is left open, which would hold the test's clock still.
    async fn wakes(kit: &Kit, way: Way) -> bool {
        let store = stores(kit)(&local(), &Default::default()).by_way(way);
        let wakes = store.wakes().await;
        let begun = Instant::now();
        tokio::time::sleep(LOOKS_EVERY).await;
        assert!(begun.elapsed() >= LOOKS_EVERY);
        wakes
    }

    /// One that answers is used as it is, whatever its version.
    #[test]
    fn wakes_none_beside_one_that_answers() {
        for version in [OLD, NEW, "0.10.0"] {
            kit::run(Setup::default(), move |kit| async move {
                let computer = Computer::that_ran(&[version]);
                let resident = computer.runs((version, 7), Keeper::Nobody, Does::GivesWay);
                let starts = computer.starter(NEW);
                let (way, told) = computer.command(NEW, Part::Changes, starts.clone());
                assert!(wakes(&kit, way).await);
                assert_eq!((resident.asks(), resident.connections()), (vec![], 1));
                assert_eq!(starts.starts(), 0);
                assert_eq!(*told.lock().unwrap(), Vec::<String>::new());
            });
        }
    }

    /// The one that came up for the first look ended since, as one does for being idle
    /// while a key waits: one more is started, and an older one that another starts at
    /// that moment is asked nothing.
    #[test]
    fn wakes_one_more_after_the_first_ended() {
        for version in [NEW, OLD] {
            kit::run(Setup::default(), move |kit| async move {
                let computer = Computer::that_ran(&[]);
                let state = computer.state().to_path_buf();
                let seen: Arc<Mutex<Vec<Seen>>> = Arc::default();
                let kept = seen.clone();
                let starts = Made::new(move || {
                    let mut kept = kept.lock().unwrap();
                    let of = if kept.is_empty() { NEW } else { version };
                    let one =
                        StandIn::starts(&state, (of, 9), Keeper::Nobody, Does::GivesWay, None);
                    kept.push(one.frees_its_lock());
                    Ok(())
                });
                let (way, told) = computer.command(NEW, Part::Changes, starts.clone());
                way.goes().await;
                let mut by = Connection::to(way.socket()).await.unwrap().unwrap();
                assert!(by.gives_way("1.0.0", false).await.is_ok());
                drop(by);
                tokio::time::sleep(Duration::from_secs(15 * 60)).await;
                assert_eq!(starts.starts(), 1);

                assert!(wakes(&kit, way).await);
                assert_eq!(starts.starts(), 2);
                assert_eq!(seen.lock().unwrap()[1].asks(), Vec::<Value>::new());
                assert_eq!(*told.lock().unwrap(), Vec::<String>::new());
            });
        }
    }

    /// One that let its socket go and holds its lock still counts as none, and the next
    /// one is started once the lock is free.
    #[test]
    fn wakes_the_next_of_one_that_is_about_to_end() {
        kit::run(Setup::default(), |kit| async move {
            let computer = Computer::that_ran(&[NEW]);
            let held = held_by(computer.state(), 5, Keeper::Nobody, None);
            let ends = Duration::from_secs(2);
            tokio::spawn(async move {
                tokio::time::sleep(ends).await;
                lets_go(&held);
            });
            let starts = computer.starter(NEW);
            let (way, _) = computer.command(NEW, Part::Changes, starts.clone());
            let begun = Instant::now();
            assert!(wakes(&kit, way).await);
            assert!(begun.elapsed() >= ends);
            assert_eq!(starts.starts(), 1);
        });
    }

    /// A starter that refuses at the first look and after the write is told of once.
    #[test]
    fn wakes_none_where_the_service_manager_refuses() {
        kit::run(Setup::default(), |kit| async move {
            let computer = Computer::that_ran(&[]);
            let starts = Made::new(|| {
                Err(Refused {
                    by: "launchd",
                    why: "Bootstrap failed: 1: Operation not permitted".to_owned(),
                })
            });
            let (way, told) = computer.command(NEW, Part::Changes, starts.clone());
            way.goes().await;
            assert!(!wakes(&kit, way).await);
            assert_eq!(starts.starts(), 2);
            insta::assert_snapshot!("launchd-refused", told.lock().unwrap().join("\n"));
        });
    }

    /// None is started beside a service that is stopped, by a version that is too old,
    /// and by a command that takes the resident as it is or has no way to one.
    #[test]
    fn wakes_none_where_it_may_start_none() {
        kit::run(Setup::default(), |kit| async move {
            let computer = Computer::that_ran(&[NEW]);
            let starts = computer.starter(NEW);
            let (too_old, _) = computer.command(OLD, Part::Changes, starts.clone());
            let as_it_is = Way::as_it_is(led::socket(computer.state()));
            for way in [too_old, as_it_is.clone()] {
                assert!(!wakes(&kit, way).await);
            }
            assert!(!stores(&kit)(&local(), &Default::default()).wakes().await);

            computer.has_run_one_of(Keeper::Service);
            let (way, told) = computer.command(NEW, Part::Changes, starts.clone());
            let begun = Instant::now();
            assert!(!wakes(&kit, way).await);
            assert!(
                begun.elapsed() < Duration::from_secs(1),
                "it waits for none"
            );
            assert_eq!(*told.lock().unwrap(), Vec::<String>::new());
            assert_eq!(starts.starts(), 0);

            let _resident = computer.runs((NEW, 7), Keeper::Service, Does::Refuses);
            assert!(wakes(&kit, as_it_is).await);
        });
    }

    async fn reads(kit: &Kit, way: Way) -> Duration {
        let store = stores(kit)(&local(), &Default::default()).by_way(way);
        let begun = Instant::now();
        store.reading(|reading| reading.newest_yes()).await.unwrap();
        begun.elapsed()
    }

    /// One that came up just now has its moment to open the store that is there, and
    /// then the command opens it by itself. A drive with no store waits for none, and
    /// neither does a command beside one that ran before.
    #[test]
    fn one_that_does_not_hold_the_store_yet() {
        for has_store in [true, false] {
            kit::run(Setup::default(), move |kit| async move {
                let computer = Computer::that_ran(&[]);
                if has_store {
                    let host = support::host(&kit, "");
                    approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
                }
                let starts = computer.starter(NEW);
                let (way, _) = computer.command(NEW, Part::Changes, starts.clone());
                let took = reads(&kit, way).await;
                assert_eq!(took >= COMES_UP_WITHIN, has_store, "{took:?}");
                let (way, _) = computer.command(NEW, Part::Changes, starts.clone());
                assert!(reads(&kit, way).await < COMES_UP_WITHIN);
                assert_eq!(starts.starts(), 1);
            });
        }
    }
}

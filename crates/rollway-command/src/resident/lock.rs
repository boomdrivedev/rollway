//! The lock that the one resident of a user holds while it runs, `host.lock` in
//! Rollway's state folder, with its process ID in it, and in a second line what keeps
//! it. The system frees it at the end of the process in whatever way, so nothing judges
//! by the ID whether it runs. The file stays, so it says what kept the last one
//! (the-service-manager-starts-each-resident).
//!
//! The start of a service has a command's resident end, unless that is newer: it asks
//! each holder once, on the socket.

use std::collections::BTreeSet;
use std::fs::{File, OpenOptions, TryLockError};
use std::io::{self, Read as _, Seek as _, SeekFrom, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rollway_rules::reach::Keeper;
use tokio::time::{timeout, Instant};
use weir_resident::version::{reach, Reach, Version};

use super::NAME;
use crate::store::led;
use crate::store::through::{Connection, GaveWay};

/// How long a start tries before it counts the lock as held: a command that only
/// looks at it shares it for a moment.
const TAKES_FOR: Duration = Duration::from_secs(1);

/// How long one resident has to follow another: from an ask to give way that was taken,
/// and at the start of a service, until the next one runs. A stop takes 12 seconds at
/// most, and a service can hold a job back for 10.
pub const HANDS_OVER_WITHIN: Duration = Duration::from_secs(30);

/// How often it tries.
const TRIES_EVERY: Duration = Duration::from_millis(100);

/// The second line of a resident that a service keeps.
const SERVICE: &str = "service";

/// The second line of any other, which a command or a person started.
const COMMAND: &str = "command";

/// The resident's lock, held until it is dropped.
#[derive(Debug)]
pub struct Lock(File);

impl Drop for Lock {
    fn drop(&mut self) {
        // A child that starts at this moment holds a copy of the file until it runs
        // its program.
        let _ = self.0.unlock();
    }
}

fn path(state: &Path) -> PathBuf {
    state.join("host.lock")
}

/// Takes the lock in the state folder `state`, which stands, for a resident of
/// `version`, or of none where that is empty, and writes this process's ID into it, and
/// that `keeper` keeps it; or says which process holds it. One that a service keeps has
/// the holder end first, where that may be.
pub async fn take(state: &Path, version: &str, keeper: Keeper) -> Result<Lock, String> {
    let path = path(state);
    let failed = |error: io::Error| format!("{}: {error}", path.display());
    let mut options = OpenOptions::new();
    let options = options.read(true).write(true).create(true).truncate(false);
    let mut file = options.mode(0o600).open(&path).map_err(failed)?;
    let mut holder = (keeper == Keeper::Service).then(|| Holder::of(state, version));
    let within = holder.as_ref().map_or(TAKES_FOR, |_| HANDS_OVER_WITHIN);
    let mut end = Instant::now() + within;
    loop {
        match file.try_lock() {
            Ok(()) => break,
            Err(TryLockError::WouldBlock) if Instant::now() < end => {
                if let Some(holder) = &mut holder {
                    let asked = Instant::now();
                    if holder.gives_way(end - asked).await {
                        end = asked + within;
                    }
                }
                tokio::time::sleep(TRIES_EVERY).await;
            }
            Err(TryLockError::WouldBlock) => return Err(runs_already(&mut file)),
            Err(TryLockError::Error(error)) => return Err(failed(error)),
        }
    }
    let lock = Lock(file);
    let mut file = &lock.0;
    file.set_len(0).map_err(failed)?;
    file.seek(SeekFrom::Start(0)).map_err(failed)?;
    let kept_by = match keeper {
        Keeper::Service => SERVICE,
        Keeper::Nobody => COMMAND,
    };
    // In one write, so that a reader never finds the ID alone.
    let lines = format!("{}\n{kept_by}\n", std::process::id());
    file.write_all(lines.as_bytes()).map_err(failed)?;
    Ok(lock)
}

/// Who holds the lock, as the start of a service knows it.
struct Holder<'a> {
    socket: PathBuf,
    version: &'a str,
    /// Whether this start may have a holder end: it gives a version, and no newer one
    /// has run, as each resident of a version records its own.
    may_ask: bool,
    /// The connection to the holder: while it is open, it is the same one.
    by: Option<Connection>,
    /// The process of each that was asked.
    asked: BTreeSet<u32>,
}

impl<'a> Holder<'a> {
    fn of(state: &Path, version: &'a str) -> Holder<'a> {
        let may_start = matches!(reach(state, version, None), Reach::Start);
        Holder {
            socket: led::socket(state),
            version,
            may_ask: may_start && Version::parse(version).is_some(),
            by: None,
            asked: BTreeSet::new(),
        }
    }

    /// Looks at the holder, and asks one that was not asked yet to give way. Gives
    /// whether it said that it does, within `left`.
    async fn gives_way(&mut self, left: Duration) -> bool {
        if !self.may_ask {
            return false;
        }
        if let Some(by) = &mut self.by {
            let is_the_same = tokio::select! {
                biased;
                () = by.ends() => false,
                () = std::future::ready(()) => true,
            };
            if is_the_same {
                return false;
            }
            self.by = None;
        }
        let asks = async {
            // It is at its start or at its end.
            let mut by = Connection::to(&self.socket).await.ok()??;
            let answer = match self.asked.insert(by.hello.pid) {
                true => by.gives_way(self.version, true).await.ok()?,
                false => return None,
            };
            Some((by, answer))
        };
        let Ok(Some((by, answer))) = timeout(left, asks).await else {
            return false;
        };
        self.by = Some(by);
        matches!(answer, GaveWay::Ends { .. })
    }
}

/// The refusal of a second resident, whose first one holds `file`.
fn runs_already(file: &mut File) -> String {
    let mut lines = String::new();
    let _ = file.read_to_string(&mut lines);
    let who = match lines.lines().next().unwrap_or_default().trim() {
        "" => String::new(),
        id => format!(" as process {id}"),
    };
    format!("{NAME} runs already{who}, and keeps each drive of this computer")
}

/// What keeps the resident that runs on the state folder `state`, or kept the last one:
/// nothing where none has run, and where the file names nothing, as one of an earlier
/// version does not.
pub fn last_kept_by(state: &Path) -> Keeper {
    let lines = std::fs::read_to_string(path(state)).unwrap_or_default();
    match lines.lines().nth(1).map(str::trim) {
        Some(SERVICE) => Keeper::Service,
        _ => Keeper::Nobody,
    }
}

/// Whether a resident runs on the state folder `state`. It makes nothing, and a lock
/// that does not read means that none does.
pub fn is_running(state: &Path) -> bool {
    let Ok(file) = File::open(path(state)) else {
        return false;
    };
    let is_held = matches!(file.try_lock_shared(), Err(TryLockError::WouldBlock));
    if !is_held {
        let _ = file.unlock();
    }
    is_held
}

#[cfg(test)]
pub(crate) mod tests {
    use std::os::unix::fs::PermissionsExt as _;

    use serde_json::{json, Value};
    use weir_resident::kit::{self, Setup};
    use weir_resident::version::Newest;

    use super::super::stand_in::{Does, StandIn};
    use super::*;
    use crate::store::through::clock::stands_while_connected;

    /// The lock in `state` as the made-up resident of the process `pid` holds it, which
    /// `keeper` keeps: by `lock`, which another held, or taken now.
    pub(crate) fn held_by(state: &Path, pid: u32, keeper: Keeper, lock: Option<File>) -> File {
        let lock = lock.unwrap_or_else(|| {
            let mut options = OpenOptions::new();
            let options = options.read(true).write(true).create(true).truncate(false);
            let file = options.open(path(state)).unwrap();
            file.try_lock().unwrap();
            file
        });
        let kept_by = match keeper {
            Keeper::Service => SERVICE,
            Keeper::Nobody => COMMAND,
        };
        std::fs::write(path(state), format!("{pid}\n{kept_by}\n")).unwrap();
        lock
    }

    /// Frees `lock`, as the end of its holder does.
    pub(crate) fn lets_go(lock: &File) {
        lock.unlock().unwrap();
    }

    /// The version `version` as the newest that has run in `state`.
    pub(crate) fn has_run(state: &Path, version: &str) {
        let version = Version::parse(version).unwrap();
        let newest = Newest {
            version,
            program: None,
        };
        newest.raise(state).unwrap();
    }

    /// The ask of the start of a service of 0.9.0.
    fn asks_for_a_service() -> Vec<Value> {
        vec![json!({"ask": "give_way", "version": "0.9.0", "managed": true})]
    }

    /// A state folder of a short path, which a socket needs, in which 0.9.0 has run.
    fn of_0_9_0() -> tempfile::TempDir {
        stands_while_connected(true);
        let state = tempfile::tempdir().unwrap();
        has_run(state.path(), "0.9.0");
        state
    }

    /// The start of a service of the version that a command started has that one end,
    /// asked once, and takes its place.
    #[test]
    fn a_service_takes_the_place_of_a_commands() {
        kit::run(Setup::default(), |_kit| async move {
            let folder = of_0_9_0();
            let state = folder.path();
            let of = ("0.9.0", 7);
            let first = StandIn::starts(state, of, Keeper::Nobody, Does::GivesWay, None);
            let first = first.frees_its_lock();
            let held = take(state, "0.9.0", Keeper::Service).await.unwrap();
            assert_eq!(first.asks(), asks_for_a_service());
            assert_eq!(last_kept_by(state), Keeper::Service);
            drop(held);
        });
    }

    /// A start of a service of an older version or of none asks nothing, and is refused
    /// after its time with the process of the resident.
    #[test]
    fn a_service_asks_no_newer_one_and_nothing_without_a_version() {
        for version in ["0.8.0", ""] {
            kit::run(Setup::default(), move |_kit| async move {
                let folder = of_0_9_0();
                let state = folder.path();
                let of = ("0.9.0", 7);
                let holder = StandIn::starts(state, of, Keeper::Nobody, Does::GivesWay, None);
                let start = Instant::now();
                let refused = take(state, version, Keeper::Service).await.unwrap_err();
                assert!(start.elapsed() >= HANDS_OVER_WITHIN);
                assert!(refused.contains("as process 7, "), "{refused}");
                assert_eq!((holder.asks(), holder.connections()), (vec![], 0));
            });
        }
    }

    /// Without a version it asks nothing, also where no version has run.
    #[test]
    fn a_service_of_no_version_beside_one_of_none() {
        kit::run(Setup::default(), |_kit| async move {
            stands_while_connected(true);
            let folder = tempfile::tempdir().unwrap();
            let state = folder.path();
            let holder = StandIn::starts(state, ("", 7), Keeper::Nobody, Does::GivesWay, None);
            let refused = take(state, "", Keeper::Service).await.unwrap_err();
            assert!(refused.contains("as process 7, "), "{refused}");
            assert_eq!(holder.asks(), Vec::<Value>::new());
        });
    }

    /// A holder that refuses is asked no second time, whatever keeps it, and the start
    /// says after its time which process it is.
    #[test]
    fn a_service_asks_one_that_refuses_once() {
        for (keeper, does) in [
            (Keeper::Service, Does::Refuses),
            (Keeper::Nobody, Does::Refuses),
            (Keeper::Nobody, Does::KnowsNone),
        ] {
            kit::run(Setup::default(), move |_kit| async move {
                let folder = of_0_9_0();
                let state = folder.path();
                let holder = StandIn::starts(state, ("0.9.0", 7), keeper, does, None);
                let start = Instant::now();
                let refused = take(state, "0.9.0", Keeper::Service).await.unwrap_err();
                assert!(start.elapsed() >= HANDS_OVER_WITHIN);
                assert!(refused.contains("as process 7, "), "{refused}");
                assert_eq!(holder.asks(), asks_for_a_service());
                assert_eq!(holder.connections(), 1);
            });
        }
    }

    /// Where another that a command started takes the place first, it is asked once too.
    #[test]
    fn a_service_asks_the_second_holder_too() {
        kit::run(Setup::default(), |_kit| async move {
            let folder = of_0_9_0();
            let state = folder.path();
            let of = |pid| ("0.9.0", pid);
            let first = StandIn::starts(state, of(7), Keeper::Nobody, Does::GivesWay, None);
            let follows = async {
                let heard = first.asks_later();
                // The lock was free at no moment.
                let lock = Some(first.ends().await);
                let second = StandIn::starts(state, of(8), Keeper::Nobody, Does::GivesWay, lock);
                (heard, second.frees_its_lock())
            };
            let takes = take(state, "0.9.0", Keeper::Service);
            let (taken, (first, second)) = tokio::join!(takes, follows);
            taken.unwrap();
            assert_eq!(first.asks(), asks_for_a_service());
            assert_eq!(second.asks(), asks_for_a_service());
        });
    }

    /// The time begins again at an ask that was taken: a holder that says that it ends
    /// and does not is named that long after it.
    #[test]
    fn a_service_waits_from_its_ask() {
        kit::run(Setup::default(), |_kit| async move {
            let folder = of_0_9_0();
            let state = folder.path();
            let late = Duration::from_secs(20);
            let lock = held_by(state, 7, Keeper::Nobody, None);
            let answers = async {
                tokio::time::sleep(late).await;
                let of = ("0.9.0", 7);
                StandIn::starts(state, of, Keeper::Nobody, Does::Hangs, Some(lock))
            };
            let start = Instant::now();
            let takes = take(state, "0.9.0", Keeper::Service);
            let (refused, holder) = tokio::join!(takes, answers);
            let refused = refused.unwrap_err();
            assert!(refused.contains("as process 7, "), "{refused}");
            assert!(start.elapsed() >= late + HANDS_OVER_WITHIN);
            assert_eq!(holder.asks(), asks_for_a_service());
        });
    }

    /// A start by a command or a person asks nothing.
    #[test]
    fn a_commands_start_asks_nothing() {
        kit::run(Setup::default(), |_kit| async move {
            let folder = of_0_9_0();
            let state = folder.path();
            let of = ("0.8.0", 7);
            let holder = StandIn::starts(state, of, Keeper::Nobody, Does::GivesWay, None);
            let start = Instant::now();
            take(state, "0.9.0", Keeper::Nobody).await.unwrap_err();
            assert!(start.elapsed() < HANDS_OVER_WITHIN);
            assert_eq!(holder.connections(), 0);
        });
    }

    /// A second one is refused with the process ID of the first, after its second of
    /// tries, and the end of the first lets the next one in.
    #[test]
    fn a_second_resident() {
        kit::run(Setup::default(), |kit| async move {
            let state = kit.state();
            assert!(!is_running(state));
            assert!(!path(state).exists(), "a look makes nothing");
            std::fs::write(path(state), "an older and longer ID").unwrap();
            assert!(!is_running(state), "a file that nobody holds says nothing");

            let first = take(state, "", Keeper::Nobody).await.unwrap();
            assert!(is_running(state));
            let id = std::process::id();
            let written = std::fs::read_to_string(path(state)).unwrap();
            assert_eq!(written, format!("{id}\ncommand\n"));

            let start = Instant::now();
            let refused = take(state, "", Keeper::Nobody).await.unwrap_err();
            assert!(start.elapsed() >= TAKES_FOR);
            assert_eq!(
                refused,
                format!("rollway host runs already as process {id}, and keeps each drive of this computer")
            );
            assert!(is_running(state), "the first goes on");

            drop(first);
            assert!(!is_running(state));
            drop(take(state, "", Keeper::Nobody).await.unwrap());
        });
    }

    /// The file says what kept the last resident, also once that ended. One with a
    /// single line, as an earlier version wrote it, with no line and no file at all name
    /// no service, and a second resident is refused with the ID alone.
    #[test]
    fn what_kept_the_last_one() {
        kit::run(Setup::default(), |kit| async move {
            let state = kit.state();
            assert_eq!(last_kept_by(state), Keeper::Nobody);
            for keeper in [Keeper::Service, Keeper::Nobody, Keeper::Service] {
                let held = take(state, "", keeper).await.unwrap();
                assert_eq!(last_kept_by(state), keeper);
                let refused = take(state, "", Keeper::Nobody).await.unwrap_err();
                let id = std::process::id();
                let who = format!("as process {id}, and keeps each drive");
                assert!(refused.contains(&who), "{refused}");
                drop(held);
                assert_eq!(last_kept_by(state), keeper);
            }
            for lines in ["", "123", "123\n", "123\ncommand\n"] {
                std::fs::write(path(state), lines).unwrap();
                assert_eq!(last_kept_by(state), Keeper::Nobody, "{lines:?}");
                let holder = File::open(path(state)).unwrap();
                holder.try_lock().unwrap();
                let refused = take(state, "", Keeper::Nobody).await.unwrap_err();
                let who = match lines {
                    "" => "runs already, and keeps",
                    _ => "runs already as process 123, and keeps",
                };
                assert!(refused.contains(who), "{refused}");
            }
        });
    }

    #[test]
    fn a_new_lock_is_its_users_alone() {
        kit::run(Setup::default(), |kit| async move {
            let _held = take(kit.state(), "", Keeper::Nobody).await.unwrap();
            let mode = std::fs::metadata(path(kit.state())).unwrap().permissions();
            assert_eq!(mode.mode() & 0o777, 0o600);
        });
    }

    /// A command that looks at the lock at the moment of a start holds it back for
    /// that moment alone.
    #[test]
    fn a_look_at_the_moment_of_a_start() {
        kit::run(Setup::default(), |kit| async move {
            let state = kit.state();
            drop(take(state, "", Keeper::Nobody).await.unwrap());
            let look = File::open(path(state)).unwrap();
            look.try_lock_shared().unwrap();
            assert!(!is_running(state), "another look is no resident");
            let ends = async {
                tokio::time::sleep(TRIES_EVERY * 3).await;
                look.unlock().unwrap();
            };
            let (taken, ()) = tokio::join!(take(state, "", Keeper::Nobody), ends);
            assert!(taken.is_ok(), "{taken:?}");
        });
    }
}

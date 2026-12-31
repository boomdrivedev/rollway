//! The lock that the one resident of a user holds while it runs, `host.lock` in
//! Rollway's state folder, with its process ID in it, and in a second line what keeps
//! it. The system frees it at the end of the process in whatever way, so nothing judges
//! by the ID whether it runs. The file stays, so it says what kept the last one
//! (the-service-manager-starts-each-resident).

use std::fs::{File, OpenOptions, TryLockError};
use std::io::{self, Read as _, Seek as _, SeekFrom, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rollway_rules::reach::Keeper;
use tokio::time::Instant;

use super::NAME;

/// How long a start tries before it counts the lock as held: a command that only
/// looks at it shares it for a moment.
const TAKES_FOR: Duration = Duration::from_secs(1);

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

/// Takes the lock in the state folder `state`, which stands, and writes this
/// process's ID into it, and that `keeper` keeps it; or says which process holds it.
pub async fn take(state: &Path, keeper: Keeper) -> Result<Lock, String> {
    let path = path(state);
    let failed = |error: io::Error| format!("{}: {error}", path.display());
    let mut options = OpenOptions::new();
    let options = options.read(true).write(true).create(true).truncate(false);
    let mut file = options.mode(0o600).open(&path).map_err(failed)?;
    let end = Instant::now() + TAKES_FOR;
    loop {
        match file.try_lock() {
            Ok(()) => break,
            Err(TryLockError::WouldBlock) if Instant::now() < end => {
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
mod tests {
    use std::os::unix::fs::PermissionsExt as _;

    use weir_resident::kit::{self, Setup};

    use super::*;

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

            let first = take(state, Keeper::Nobody).await.unwrap();
            assert!(is_running(state));
            let id = std::process::id();
            let written = std::fs::read_to_string(path(state)).unwrap();
            assert_eq!(written, format!("{id}\ncommand\n"));

            let start = Instant::now();
            let refused = take(state, Keeper::Nobody).await.unwrap_err();
            assert!(start.elapsed() >= TAKES_FOR);
            assert_eq!(
                refused,
                format!("rollway host runs already as process {id}, and keeps each drive of this computer")
            );
            assert!(is_running(state), "the first goes on");

            drop(first);
            assert!(!is_running(state));
            drop(take(state, Keeper::Nobody).await.unwrap());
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
                let held = take(state, keeper).await.unwrap();
                assert_eq!(last_kept_by(state), keeper);
                let refused = take(state, Keeper::Nobody).await.unwrap_err();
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
                let refused = take(state, Keeper::Nobody).await.unwrap_err();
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
            let _held = take(kit.state(), Keeper::Nobody).await.unwrap();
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
            drop(take(state, Keeper::Nobody).await.unwrap());
            let look = File::open(path(state)).unwrap();
            look.try_lock_shared().unwrap();
            assert!(!is_running(state), "another look is no resident");
            let ends = async {
                tokio::time::sleep(TRIES_EVERY * 3).await;
                look.unlock().unwrap();
            };
            let (taken, ()) = tokio::join!(take(state, Keeper::Nobody), ends);
            assert!(taken.is_ok(), "{taken:?}");
        });
    }
}

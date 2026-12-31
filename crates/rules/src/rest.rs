//! Whether a resident that no service keeps may end for being idle: only where a new
//! event of Rollway's store alone takes a plan further, since the command that writes
//! one starts the next resident. It reads no clock: its caller says how long ago
//! something last happened.

use std::time::Duration;

/// How long nobody asks a resident and nothing happens before it ends for being idle.
pub const IDLE_FOR: Duration = Duration::from_secs(10 * 60);

/// What a drive's plan has for a run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Work {
    #[default]
    Nothing,
    /// Something is due.
    Due,
    /// Something is due that the last run settled, so that no run starts for it before
    /// something changes, in flume too, which only a resident hears.
    Settled,
}

/// How one drive stands. The default is a drive at rest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Drive {
    pub work: Work,
    /// Whether a run is at work there.
    pub runs: bool,
    /// Whether the next start of its run waits for its time.
    pub start_waits: bool,
    /// Whether new work may not start, as the drive joins a cloud.
    pub joins: bool,
    /// Whether a file or a store that says how the drive stands does not read.
    pub is_unread: bool,
    /// How many events of its store wait for the cloud.
    pub waiting: usize,
}

/// Whether a resident of `drives` may end, `since_last` after the last ask, event or
/// end of a run.
pub fn may_rest(drives: &[Drive], since_last: Duration) -> bool {
    since_last >= IDLE_FOR && drives.iter().all(|drive| *drive == Drive::default())
}

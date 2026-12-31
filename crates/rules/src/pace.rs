//! How long the next run of a drive waits after runs that ended soon: 1, 2, 4, 8
//! and then 10 minutes, from the end of the last one, so that a run that dies at its
//! start costs little however long its cause stands. It reads no clock: its caller
//! says how long each run stood and what it left.

use std::time::Duration;

/// How long a run stands, at least, that did not end soon.
pub const SOON: Duration = Duration::from_secs(10 * 60);

/// The wait after the first of the runs that ended soon.
const FIRST: Duration = Duration::from_secs(60);

/// The longest wait.
const LONGEST: Duration = Duration::from_secs(10 * 60);

/// How a run of a drive ended, as far as the next start asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ended {
    /// How long it stood from its start.
    pub stood: Duration,
    /// Whether nothing that it left goes on before the store holds a new event.
    pub is_settled: bool,
    /// Whether the store holds another newest yes than at this run's start.
    pub has_new_yes: bool,
}

impl Ended {
    /// Whether the runs that ended soon before it, and it, count no more.
    fn is_reset(&self) -> bool {
        self.stood >= SOON || self.is_settled || self.has_new_yes
    }
}

/// How long the next start waits from the end of the last of `ends`, the runs of one
/// drive in their order: nothing where that one did not end soon.
pub fn next_start(ends: &[Ended]) -> Duration {
    let soon = ends.iter().rev().take_while(|end| !end.is_reset()).count();
    let Some(before) = soon.checked_sub(1) else {
        return Duration::ZERO;
    };
    let times = u32::try_from(before).ok();
    let times = times.and_then(|before| 2_u32.checked_pow(before));
    let wait = times.and_then(|times| FIRST.checked_mul(times));
    wait.map_or(LONGEST, |wait| wait.min(LONGEST))
}

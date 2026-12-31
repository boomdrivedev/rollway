//! What a person's `rollway run --follow` does next. It only shows the work of a
//! drive with no cloud: it prints the lines of the run at work, waits for one that the
//! resident is about to start, or says why none comes. This decides which by the facts
//! that its caller read. It reads no clock: its caller says how long ago something last
//! held the drive's lock.

use std::time::Duration;

/// How long after something last held the drive's lock a run of the resident may take
/// to begin.
pub const BEGINS_WITHIN: Duration = Duration::from_secs(30);

/// How a drive stands at one look. The default is a drive with nothing in work and no
/// resident.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// Whether anything holds the drive's lock.
    pub is_held: bool,
    /// Whether the file of the run's lines ends in the middle of a run.
    pub is_amid_a_run: bool,
    /// Whether the store stands where the last run left it with nothing to go on with,
    /// and new work is held back as it was then.
    pub is_settled: bool,
    /// Whether a unit or a bolt of the plan is in work.
    pub is_left: bool,
    /// Whether a run would take anything further.
    pub is_due: bool,
    /// Whether the drive joins a cloud, or it is not known whether it does.
    pub joins: bool,
    /// Whether the computer's resident runs.
    pub has_resident: bool,
    /// Whether the resident says why it starts no run of the drive.
    pub is_held_back: bool,
    /// How long nothing has held the drive's lock, as far as the caller saw.
    pub free_for: Duration,
}

/// What the follow does next. Each but the first two ends it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// It prints the lines of the run at work.
    Show,
    /// It looks again in a moment.
    Wait,
    /// It gives the last run's own last words.
    LastWords,
    /// Nothing of the plan is left to run.
    Done,
    /// Nothing new starts while the drive joins a cloud.
    Joins,
    /// Only a person takes what is left further.
    WaitsForThePerson,
    /// Something is due and no resident runs.
    NoneRuns,
    /// Something is due, and the resident says why it starts no run.
    HeldBack,
    /// Something is due, and no run began in time.
    NotBegun,
}

/// What a person's follow does next where the drive stands by `facts`.
pub fn next(facts: &Facts) -> Step {
    if facts.is_held {
        // A single pass writes no lines, and a run that has just begun keeps its first.
        return if facts.is_amid_a_run {
            Step::Show
        } else {
            Step::Wait
        };
    }
    if facts.is_settled {
        return Step::LastWords;
    }
    if !facts.is_left {
        return Step::Done;
    }
    if !facts.is_due {
        return if facts.joins {
            Step::Joins
        } else {
            Step::WaitsForThePerson
        };
    }
    if !facts.has_resident {
        return Step::NoneRuns;
    }
    if facts.is_held_back {
        return Step::HeldBack;
    }
    if facts.free_for >= BEGINS_WITHIN {
        Step::NotBegun
    } else {
        Step::Wait
    }
}

//! Whether Rollway's run itself answers what a place waits on: the retry of a
//! stage that a restart of the computer or a sign-out cut off
//! (rollway-has-a-resident-rollway-host), and when such a retry is left to
//! the person after all (each-wait-names-whom-or-what-it-waits-on). flume
//! alone says what cut a stage off, so no other word of its status decides.

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// How often in a row flume refuses a retry before it is the person's. One
/// refusal tells nothing: flume can still be at work on an ask before it whose
/// answer never came.
const REFUSALS: u32 = 2;

/// How long after the first ask a question that still stands is the person's.
const STANDS_FOR: Duration = Duration::from_secs(30 * 60);

/// What cut a stage off, in flume's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CutOff {
    ComputerStopped,
    UserSignedOut,
}

/// What a place waits on, as far as this decision needs it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wait<'a> {
    /// The move that it waits for, in flume's word.
    pub act: &'a str,
    /// The stage that the move is of, or none.
    pub stage: Option<&'a str>,
    pub cut_off_by: Option<CutOff>,
    /// Whether somebody holds the move.
    pub is_held: bool,
}

/// Whether Rollway's run answers `wait`: a retry of a stage that a stop cut
/// off and that nobody holds.
pub fn is_the_runs(wait: &Wait<'_>) -> bool {
    let is_of_a_stage = wait.stage.is_some_and(|stage| !stage.is_empty());
    wait.act == "retry" && is_of_a_stage && wait.cut_off_by.is_some() && !wait.is_held
}

/// The asks for the retry of one question so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    /// How many of the last ones flume refused, one after the other.
    pub refused_in_a_row: u32,
    /// How long ago the first one was.
    pub for_: Duration,
}

/// Whether the question of `asked` is left to the person.
pub fn is_the_persons(asked: &Asked) -> bool {
    asked.refused_in_a_row >= REFUSALS || asked.for_ >= STANDS_FOR
}

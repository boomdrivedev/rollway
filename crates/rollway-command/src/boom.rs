//! What Rollway asks of Boom's command `boom` to draw a sheet: the
//! statement of a claim at the version that a proposal names. An ask reads
//! the claims that stand for a repository in [`crate::commands::ask`].

use std::process::Command;

use serde_json::Value;
use weir_bounded::{Halt, TRY_FOR};
use weir_resident::children::{Call, Run};

use crate::drive::LOCAL;
use crate::programs;

/// Why Boom gave no statement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unsaid {
    /// It answered, and gives none for this claim.
    Refused(String),
    /// It did not run or did not answer in time, so it answers for no other.
    NoAnswer(String),
}

/// The options that name Rollway's drive `drive` to `boom`: none for
/// [`LOCAL`], so that Boom answers from the drive that it reads by default
/// on the host, which can have another name.
pub fn drive_options(drive: &str) -> Vec<&str> {
    if drive == LOCAL {
        Vec::new()
    } else {
        vec!["--drive", drive]
    }
}

/// The statement of the claim `claim`, `<name>@<version>`, that Boom holds
/// for Rollway's drive `drive`.
pub fn statement(run: &dyn Run, claim: &str, drive: &str) -> Result<String, Unsaid> {
    let mut command = Command::new("boom");
    command
        .args(["show", claim])
        .args(drive_options(drive))
        .arg("--json");
    let ended = run
        .output(Call::new("boom show", command, TRY_FOR), &Halt::default())
        .map_err(|error| Unsaid::NoAnswer(format!("boom does not run: {error}")))?;
    if ended.stopped.is_some() {
        let words = format!("`boom show {claim}` did not answer in time");
        return Err(Unsaid::NoAnswer(words));
    }
    let answer: Value = serde_json::from_slice(&ended.stdout).unwrap_or_default();
    if let Some(statement) = answer["statement"].as_str() {
        return Ok(statement.to_owned());
    }
    let why = programs::reason(&answer).map_or_else(
        || String::from_utf8_lossy(&ended.stderr).trim().to_owned(),
        str::to_owned,
    );
    Err(Unsaid::Refused(format!("`boom show {claim}`: {why}")))
}

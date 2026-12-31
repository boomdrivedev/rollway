//! `rollway host`, Rollway's one resident for each user of a computer, which the
//! computer's service manager keeps running
//! (rollway-has-a-resident-rollway-host, the-service-manager-starts-each-resident).
//! On each drive with no cloud it starts the drive's run as its child where
//! something is due and nothing runs it, as after a restart of the computer.

pub mod drive;
pub mod lock;
pub mod log;

/// The resident's name in its log and its refusals.
const NAME: &str = "rollway host";

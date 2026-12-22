//! A planning run's brief, composed and read by one library. The command
//! line runs it built for the machine
//! (rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run).
//!
//! It does no I/O: its caller gives it JSON text and keeps what it gives.

mod compose;
mod read;

pub use compose::{compose, BOUND};
pub use read::{read, Brief, Claim, ClaimIntent, DueIntent, IntentState, Reason, Repository};

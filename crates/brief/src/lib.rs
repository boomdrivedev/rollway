//! A planning run's brief, composed and read by one library. The command
//! line runs it built for the machine, and the cloud runs it as a WebAssembly
//! module
//! (rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run).
//!
//! It does no I/O: its caller gives it JSON text and keeps what it gives.

mod compose;
mod read;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub use compose::{compose, BOUND};
pub use read::{
    is_repository, read, Brief, Claim, ClaimIntent, DueIntent, IntentState, Reason, Repository,
};

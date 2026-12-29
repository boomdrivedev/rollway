//! A planning run's brief, composed and read by one library. The command
//! line runs it built for the machine, and the cloud runs it as a WebAssembly
//! module
//! (rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run).
//!
//! The module gives a cloud one function more, [`waiting`], which says the
//! rules that wait for a plan: the rules' crate owns its one file, and this
//! crate compiles it and takes nothing else of that crate.
//!
//! It does no I/O: its caller gives it JSON text and keeps what it gives.

mod compose;
mod read;
#[path = "../../rules/src/waiting.rs"]
pub mod waiting;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub use compose::{compose, BOUND};
pub use read::{
    is_repository, read, Brief, Claim, ClaimIntent, DueIntent, IntentState, Reason, Repository,
};

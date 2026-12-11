//! Rollway's rules: the one library that judges each act on a drive's plan
//! or on a waiting proposal against the plan and its proposals as they
//! stand. The command line runs it, and the page and the cloud run its
//! build for the browser
//! (rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci;
//! rollways-rules-judge-each-act-against-the-plan-as-it-stands).
//!
//! The planning objects of the plan, a bolt, a unit and a proposal, and the
//! state machine of each, are fixed here in code
//! (planning-objects-are-fixed-in-code). The crate holds no table and opens
//! no database: its host keeps the standing, gives it to the judge with
//! each act, and keeps what the judge gives back.

pub mod act;
#[cfg(feature = "generate")]
pub mod generate;
mod json;
mod judge;
pub mod plan;
pub mod proposal;
mod proposing;
pub mod verdict;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub use act::{Act, Unreadable};
pub use json::judge_json;
pub use judge::{judge, verdict};
pub use plan::{Bolt, BoltState, NewUnit, Plan, Standing, Unit, UnitState};
pub use proposal::{
    Change, Does, NumberedChange, Proposal, ProposalState, Proposed, ProposedBolt, ProposedUnit,
};
pub use verdict::{Refusal, Rule, Verdict};

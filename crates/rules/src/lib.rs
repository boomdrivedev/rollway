//! Rollway's rules: the one library that judges each act on a drive's
//! plan, on a waiting proposal, on an intent's next elaboration or on a
//! bolt's owner against the plan, its proposals, the next elaborations and
//! the owners as they stand. The command line runs it, and the page and
//! the cloud run its build for the browser
//! (rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci;
//! rollways-rules-judge-each-act-against-the-plan-as-it-stands).
//!
//! The planning objects, a bolt, a unit, a proposal and an intent's next
//! elaboration, and the state machine of each, are fixed here in code
//! (planning-objects-are-fixed-in-code). The crate holds no table and opens
//! no database: its host keeps the standing, gives it to the judge with
//! each act, and keeps what the judge gives back.
//!
//! It holds the store's events as weir's generator writes them from the
//! published schemas that the devenv shell pins, by which the rules and the
//! command line name each event
//! (each-stores-events-have-one-schema-and-one-generator;
//! a-reader-names-each-event-by-its-stores-generated-definition).

pub mod act;
// The Rust that `weir schema gen "$ROLLWAY_PUBLISHED_SCHEMAS/stores/rollway"
// --rust crates/rules/src/events` writes. The command line's `lib.rs` gives
// this module as its own `events`. command:schema-generated checks it byte for byte, so
// neither rustfmt nor a person edits it
// (each-stores-events-have-one-schema-and-one-generator).
#[rustfmt::skip]
pub mod events;
#[cfg(feature = "generate")]
pub mod generate;
mod json;
mod judge;
mod parts;
pub mod plan;
pub mod proposal;
mod proposing;
mod turns;
pub mod verdict;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub use act::{Act, Unreadable};
pub use json::{judge_json, part_standings_json, proposed_json};
pub use judge::{judge, verdict};
pub use plan::{
    Approval, Bolt, BoltState, Elaboration, ElaborationState, NewUnit, Owner, OwnerSource, Plan,
    Policy, Standing, Unit, UnitState,
};
pub use proposal::{
    Change, Does, NumberedChange, Part, PartAnswer, PartStanding, PartState, PartsSet, Proposal,
    ProposalPart, ProposalState, Proposed, ProposedBolt, ProposedUnit,
};
pub use turns::turns;
pub use verdict::{Refusal, Rule, Verdict};

//! Rollway's rules: the one library that judges each act on a drive's
//! plan, on a waiting proposal, on an elaboration or on a
//! bolt's owner against the plan, its proposals, the elaborations and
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
mod again;
pub mod amendments;
mod answering;
mod brief;
mod changes;
pub mod changing;
pub mod counted;
pub mod cut_off;
mod due;
pub mod elaborations;
// The Rust that `weir schema gen "$ROLLWAY_PUBLISHED_SCHEMAS/stores/rollway"
// --rust crates/rules/src/events` writes. The command line's `lib.rs` gives
// this module as its own `events`. command:test checks it byte for byte, so
// neither rustfmt nor a person edits it
// (each-stores-events-have-one-schema-and-one-generator).
#[rustfmt::skip]
pub mod events;
#[cfg(feature = "generate")]
pub mod generate;
pub mod joining;
mod json;
mod judge;
pub mod long_waits;
pub mod milestones;
mod missing;
mod order;
pub mod owners;
pub mod pace;
mod parts;
pub mod plan;
pub mod proposal;
mod proposing;
pub mod reach;
mod reasons;
pub mod records;
pub mod rest;
pub mod secret;
mod shares;
pub mod shows;
pub mod signed;
pub mod since;
pub mod starts;
pub mod targets;
pub mod tries;
mod turns;
pub mod verdict;
pub mod waiting;
#[cfg(target_arch = "wasm32")]
mod wasm;
mod withdrawing;
mod written;

pub use act::{Act, Unreadable};
pub use again::{why_dropped, AmendedTry, GoesOn, Newest};
pub use amendments::{amendments_json, rests_on, rests_on_json, RestsOn};
pub use brief::{quoted, unit_brief, unit_brief_with, Serves};
pub use changes::{
    BoltChange, BoltIs, BoltWas, CameFrom, MovesTo, Replaced, Stays, UnitChange, UnitIs,
};
pub use due::{
    due, for_a_run, is_of_the_plan, waits_for_approval, BoltPlace, BoltStage, Due, ForARun,
};
pub use json::{
    check_act_json, due_json, elaboration_launch_json, judge_at_json, judge_event_json, judge_json,
    made_act_json, milestones_json, owners_json, part_standings_json, proposed_json,
    since_made_json, starts_json, unit_brief_json, Unmade,
};
pub use judge::{judge, judge_at, verdict};
pub use milestones::{
    Milestone, MilestonePlace, MilestoneStanding, MilestoneState, Offered, Target,
};
pub use missing::{missing, with_missing, MISSING};
pub use order::InOrder;
pub use parts::{parts_to_set, Given, OwnedIntent};
pub use plan::{
    Approval, Bolt, BoltState, ClosedBy, Elaboration, ElaborationState, Ended, HandedOn,
    IntentOutcome, NewUnit, NewWork, Owner, OwnerSource, Plan, Policy, Standing, Unit, UnitState,
    Wait,
};
pub use proposal::{
    Change, Does, How, NumberedChange, Part, PartAnswer, PartStanding, PartState, PartsSet,
    Proposal, ProposalPart, ProposalState, Proposed, ProposedBolt, ProposedUnit, Settled, Share,
    ShareYes,
};
pub use reasons::{LookedAt, NoWork};
pub use shares::{BoltOwner, NotNamed, WaitingBolt, WaitingBolts, WorkBolt};
pub use targets::{Amended, Runs, Stands, Step, TargetState, Why, Work};
pub use tries::{closed_with, launch_id, ClosedBolt, Try, TryEnd};
pub use turns::{held_back, turns};
pub use verdict::{Refusal, Rule, Verdict};
pub use withdrawing::{ClaimThere, Withdrawn};
pub use written::{Note, On, Written};

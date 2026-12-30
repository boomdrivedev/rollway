//! A planning run's code: the walk from the brief that its launch gives it
//! and the plan to one question for each thing touched, the check of the
//! models' answers, and the acts that the run writes into Rollway's store
//! (a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets;
//! planning-plans-each-repository-from-what-does-not-hold-there). The brief
//! is read by the crate `rollway-brief`.

pub mod acts;
pub mod answered;
pub mod answers;
pub mod change;
pub mod commit;
pub mod find;
pub mod given;
pub mod kinds;
pub mod open;
pub mod paths;
pub mod reasons;
pub mod started;
pub mod walk;

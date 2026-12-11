//! A planning run's code: the brief that its launch gives it, the walk
//! from the brief and the plan to one question for each thing touched, the
//! check of the models' answers, and the acts that the run writes into
//! Rollway's store (a-planning-run-is-one-kind-whose-stages-climb-the-ladder;
//! planning-plans-each-repository-from-what-does-not-hold-there).

pub mod acts;
pub mod answers;
pub mod brief;
pub mod commit;
pub mod walk;

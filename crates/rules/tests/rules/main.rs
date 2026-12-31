//! The rules' integration tests, one program, so that a change links
//! them once: each file is a module of it.
//!
//! The tests share a process and run side by side, so a test gives what it
//! sets of a process to the child that it starts. A test that must own its
//! whole process is a program of its own, which says why at its head.

mod acts;
mod amendments;
mod brief;
mod cases;
mod changes;
mod counted;
mod due;
mod elaborations;
mod joining;
mod milestones;
mod order;
mod owners;
mod properties;
mod readings;
mod reasons;
mod signed;
mod since;
mod starts;
mod tries;
mod waiting;
mod waits;
mod withdrawing;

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
mod changing;
mod counted;
mod cut_off;
mod due;
mod elaborations;
mod joining;
mod long_waits;
mod milestones;
mod new_work;
mod order;
mod owners;
mod pace;
mod properties;
mod reach;
mod readings;
mod reasons;
mod rest;
mod shows;
mod signed;
mod since;
mod some_bolts;
mod starts;
mod targets;
mod tries;
mod waiting;
mod waits;
mod withdrawing;

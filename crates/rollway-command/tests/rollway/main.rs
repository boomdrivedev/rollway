//! The command line's integration tests, one program, so that a change links
//! them once: each file is a module of it. None starts the built
//! `rollway`: `tests/end_to_end/` holds those that do
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).
//!
//! The tests share a process and run side by side, so a test gives what it
//! sets of a process to the child that it starts. A test that must own its
//! whole process is a program of its own, which says why at its head.

mod answers;
mod drafts;
mod drives;
mod milestones;
mod properties;
mod settings;

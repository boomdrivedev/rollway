//! The command line's end-to-end tests, which start the built `rollway`, one
//! program, so that a change links them once: each file is a module of it
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).
//!
//! The tests share a process and run side by side, so a test gives what it
//! sets of a process to the child that it starts. A test that must own its
//! whole process is a program of its own, which says why at its head.

mod background;
mod binary;
mod members;
mod passphrase;
mod resident;

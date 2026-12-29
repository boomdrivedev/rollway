//! The command line as a program with a build's name of its own, which the
//! library's tests start in place of `rollway`, whose own is another at
//! each commit. It counts each member's act by the tests' own ledger.

use std::process::ExitCode;
use std::sync::Arc;

#[path = "../tests/end_to_end/members.rs"]
mod members;

fn main() -> ExitCode {
    let build = rollway_command::Build {
        tree: "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
        built_by: "rustc 0.0.0 for a-test",
    };
    rollway_command::main_by_ledger(build, Arc::new(members::Members))
}

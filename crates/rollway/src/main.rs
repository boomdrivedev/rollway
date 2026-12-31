//! The `rollway` program: the name of its build, which this package's build
//! script gives, handed to the library that holds the command line. A commit
//! compiles this package again, so it holds nothing else
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).

use std::process::ExitCode;

fn main() -> ExitCode {
    let build = rollway_command::Build {
        tree: env!("ROLLWAY_TREE"),
        built_by: env!("ROLLWAY_BUILD"),
    };
    rollway_command::main(build, true)
}

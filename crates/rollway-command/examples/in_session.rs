//! Runs a program in a session of its own, for a test: at the terminal that the
//! first argument names, as its standard input and error too, or at none where
//! that is `none`. The program and its arguments follow.

use std::fs::OpenOptions;
use std::os::unix::process::CommandExt as _;
use std::process::Command;

fn main() {
    let mut given = std::env::args_os().skip(1);
    let terminal = given.next().expect("a terminal, or none");
    let mut runs = Command::new(given.next().expect("a program"));
    runs.args(given);
    rustix::process::setsid().expect("a session of its own");
    if terminal != "none" {
        let opened = OpenOptions::new().read(true).write(true).open(terminal);
        let opened = opened.expect("the terminal opens");
        rustix::process::ioctl_tiocsctty(&opened).expect("the session's terminal");
        runs.stdin(opened.try_clone().expect("the terminal"));
        runs.stderr(opened);
    }
    panic!("it does not run: {}", runs.exec());
}

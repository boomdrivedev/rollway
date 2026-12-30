//! A program that starts a run in the background as an approval does, and
//! ends: the approval itself needs a person's key. Its arguments are the
//! program of the run, the drive, Rollway's state folder and the number of
//! the yes.

use std::path::Path;

use rollway_command::background::{begin, Folder};
use rollway_command::store::open::DriveId;

fn main() {
    let given: Vec<String> = std::env::args().skip(1).collect();
    let [program, drive, state, yes] = &given[..] else {
        panic!("it takes a program, a drive, a state folder and a yes: {given:?}");
    };
    let drive = DriveId::new(drive).expect("a drive");
    let folder = Folder::of(Path::new(state), &drive);
    let yes = yes.parse().expect("the number of a yes");
    begin(Path::new(program), &drive, &folder, yes).expect("the run starts");
}

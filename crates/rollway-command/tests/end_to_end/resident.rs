//! `rollway host` as a process, for its signals and its death, which no made-up child
//! shows (logic-is-tested-as-units-and-few-tests-run-the-binary): it starts the run of
//! the scratch folder's drive as its child, with the stand-in `flume` of
//! [`crate::background`].

use std::path::PathBuf;
use std::process::{Child, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use rustix::process::{kill_process, kill_process_group, test_kill_process, Pid, Signal};
use serde_json::json;

use crate::background::{until, Runs};
use crate::binary::program;

/// How long the resident has to end.
const ENDS_WITHIN: Duration = Duration::from_secs(12);

/// The runs that a resident of a scratch folder has started, by their records.
struct Records(PathBuf);

impl Records {
    fn of(runs: &Runs) -> Records {
        Records(runs.home.path().join("state/rollway/children"))
    }

    /// The process of each run that has a record. It leads its process group.
    fn runs(&self) -> Vec<Pid> {
        let files = std::fs::read_dir(&self.0).into_iter().flatten().flatten();
        let is_run = |file: &std::fs::DirEntry| {
            let record = std::fs::read_to_string(file.path()).unwrap_or_default();
            record.lines().any(|line| line == "what: run")
        };
        let ids = files
            .filter(is_run)
            .filter_map(|file| file.file_name().to_str()?.parse().ok());
        ids.filter_map(Pid::from_raw).collect()
    }
}

/// A resident that a test started. It ends with the test, and its runs with it, also
/// where the test fails.
struct Resident {
    process: Child,
    records: Records,
}

impl Drop for Resident {
    fn drop(&mut self) {
        // First, so that it starts no other.
        let _ = self.process.kill();
        let _ = self.process.wait();
        for run in self.records.runs().into_iter().filter(|run| lives(*run)) {
            let _ = kill_process_group(run, Signal::KILL);
        }
    }
}

fn lives(process: Pid) -> bool {
    test_kill_process(process).is_ok()
}

/// The file that takes the lines of each resident of the folder of `runs`.
fn log(runs: &Runs) -> PathBuf {
    runs.home.path().join("host.log")
}

fn logged(runs: &Runs) -> String {
    std::fs::read_to_string(log(runs)).unwrap()
}

impl Resident {
    fn starts(runs: &Runs) -> Resident {
        let mut options = std::fs::OpenOptions::new();
        let log = options.create(true).append(true).open(log(runs)).unwrap();
        let mut command = runs.command(&program());
        let command = command.arg("host").stdin(Stdio::null()).stderr(log);
        Resident {
            process: command.spawn().unwrap(),
            records: Records::of(runs),
        }
    }

    /// Waits until its one run is at work, other than `before`, and gives the run's
    /// process.
    fn runs_one(&self, runs: &Runs, before: Option<Pid>) -> Pid {
        let run = until("the resident's run is at work", || {
            let started = self.records.runs();
            let mut started = started.into_iter().filter(|run| Some(*run) != before);
            started.next().filter(|_| runs.folder().is_held())
        });
        runs.first_works();
        assert_eq!(self.records.runs(), [run]);
        run
    }

    /// Sends it `signal`, and gives its end and how long that took.
    fn ends(&mut self, signal: Signal) -> (ExitStatus, Duration) {
        let start = Instant::now();
        kill_process(Pid::from_child(&self.process), signal).unwrap();
        let ended = until("the resident ends", || self.process.try_wait().unwrap());
        (ended, start.elapsed())
    }
}

/// SIGTERM while its run follows a unit ends the resident in time, with its line and
/// its run. A second start takes the unit and its bolt to main, with one launch of
/// each.
#[test]
fn a_resident_that_is_told_to_stop() {
    let runs = Runs::new();
    let mut resident = Resident::starts(&runs);
    let run = resident.runs_one(&runs, None);
    let (ended, took) = resident.ends(Signal::TERM);
    assert!(ended.success(), "{ended}: {}", logged(&runs));
    assert!(took < ENDS_WITHIN, "{took:?}");
    let log = logged(&runs);
    let last = log.lines().last().unwrap();
    assert!(last.contains(" rollway host: ends: "), "{log}");
    assert!(!lives(run), "its run goes on");
    assert!(!runs.folder().is_held());

    runs.lands("first");
    let _resident = Resident::starts(&runs);
    assert_eq!(runs.ended()["done"], json!(true));
    assert_eq!(runs.merged(), "the-bolt");
    assert_eq!(runs.launched(), ["the-bolt", "first"]);
}

/// SIGKILL twice while its run is at work: each start ends the run that the killed one
/// left, and has one of its own at work, and flume holds one launch of each.
#[test]
fn a_resident_that_is_killed_twice() {
    let runs = Runs::new();
    let mut resident = Resident::starts(&runs);
    let mut run = resident.runs_one(&runs, None);
    for _ in 0..2 {
        resident.ends(Signal::KILL);
        // The next one takes the lock, and says that this one left no line.
        let next = Resident::starts(&runs);
        let left = std::mem::replace(&mut resident, next);
        std::mem::forget(left);
        let anew = resident.runs_one(&runs, Some(run));
        assert!(!lives(run), "the run of the killed one goes on");
        run = anew;
    }
    let log = logged(&runs);
    assert_eq!(log.matches("ended with no line").count(), 2, "{log}");
    runs.lands("first");
    assert_eq!(runs.ended()["done"], json!(true));
    assert_eq!(runs.merged(), "the-bolt");
    assert_eq!(runs.launched(), ["the-bolt", "first"]);
}

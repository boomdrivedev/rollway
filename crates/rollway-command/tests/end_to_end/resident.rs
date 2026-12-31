//! `rollway host` as a process, for its signals and its death, which no made-up child
//! shows (logic-is-tested-as-units-and-few-tests-run-the-binary): it starts the run of
//! the scratch folder's drive as its child, with the stand-in `flume` of
//! [`crate::background`].

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use rollway_command::flume;
use rollway_command::store::led;
use rustix::process::{kill_process, kill_process_group, test_kill_process, Pid, Signal};
use serde_json::{json, Value};

use crate::background::{until, Runs};
use crate::binary::{draft, printed, program, rollway, scratch, stand_in};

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
        Resident::starts_by(runs, runs.command(&program()))
    }

    /// The same, which `command` starts.
    fn starts_by(runs: &Runs, mut command: Command) -> Resident {
        let mut options = std::fs::OpenOptions::new();
        let log = options.create(true).append(true).open(log(runs)).unwrap();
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

/// A caller that hears the news of the store `rollway_local` on `socket`.
struct Caller(BufReader<UnixStream>);

impl Caller {
    fn of(socket: &Path) -> Caller {
        let stream = until("the resident's socket answers", || {
            UnixStream::connect(socket).ok()
        });
        let minute = Some(Duration::from_secs(60));
        stream.set_read_timeout(minute).unwrap();
        let mut caller = Caller(BufReader::new(stream));
        caller.says(&json!({"hello": "a-test/1.0.0"}));
        assert!(caller.hears()["hello"].is_object());
        caller
    }

    fn says(&mut self, line: &Value) {
        writeln!(self.0.get_mut(), "{line}").unwrap();
    }

    fn hears(&mut self) -> Value {
        let mut line = String::new();
        self.0.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap_or_else(|error| panic!("{error}: {line:?}"))
    }
}

/// The resident holds the store while flume takes its call and says nothing: a write
/// and a read of the program go through its socket, and a caller hears of the write.
/// SIGTERM ends it in time with that caller there, and the program then answers by
/// itself.
#[test]
fn a_resident_that_serves_the_store() {
    let runs = Runs::new();
    let home = runs.home.path();
    let state = home.join("state");
    std::fs::create_dir_all(state.join("flume")).unwrap();
    // A short path, which a socket needs.
    let scratch = tempfile::tempdir().unwrap();
    let of_flume = flume::host_socket(|name| match name {
        "XDG_STATE_HOME" => Some(state.clone()),
        "FLUME_USER_SCRATCH" => Some(scratch.path().to_owned()),
        _ => None,
    });
    let silent = UnixListener::bind(of_flume.unwrap()).unwrap();
    silent.set_nonblocking(true).unwrap();
    let mut command = runs.command(&program());
    command.env("FLUME_USER_SCRATCH", scratch.path());
    let mut resident = Resident::starts_by(&runs, command);
    let _called = until("the resident calls flume", || silent.accept().ok());

    let mut caller = Caller::of(&led::socket(&state.join("rollway")));
    let news = json!({"ask": "news", "store": "rollway_local"});
    caller.says(&news);
    assert_eq!(caller.hears(), json!({"news": {}}));
    let run = resident.runs_one(&runs, None);
    // It answers this of a store that it holds alone.
    let mut reads = Caller::of(&led::socket(&state.join("rollway")));
    let settles = json!({"ask": "settle", "store": "rollway_local", "within_ms": 0});
    reads.says(&settles);
    assert_eq!(reads.hears(), json!({"settled": {"waiting": 0}}));

    let made = rollway(home, &["--json", "propose"], &draft("another-plan"));
    assert_eq!(made.status.code(), Some(0), "{made:?}");
    let proposal = printed(&made)["proposal"].clone();
    // What the run wrote is news too.
    assert_eq!(caller.hears(), json!({"news": {}}));
    let is_told = || {
        let plan = rollway(home, &["--json", "plan"], "");
        assert_eq!(plan.status.code(), Some(0), "{plan:?}");
        let listed = printed(&rollway(home, &["--json", "proposals"], ""));
        assert_eq!(listed["proposals"][0]["proposal"], proposal, "{listed}");
        printed(&plan)
    };
    let through = is_told();
    reads.says(&settles);
    assert_eq!(reads.hears(), json!({"settled": {"waiting": 0}}));

    let (ended, took) = resident.ends(Signal::TERM);
    assert!(ended.success(), "{ended}: {}", logged(&runs));
    assert!(took < ENDS_WITHIN, "{took:?}");
    assert!(!lives(run), "its run goes on");
    assert_eq!(is_told()["repositories"], through["repositories"]);
}

/// No timber is on its socket, and a stand-in that keeps each of its starts is the one
/// on `PATH`: the resident opens the store of a drive with nothing due, by the stores
/// that the program itself builds, and never starts it. A command, which may, does.
#[test]
fn a_resident_starts_no_timber() {
    let runs = Runs { home: scratch() };
    let home = runs.home.path();
    // What waits for the person starts no run, whose own ask would be kept too.
    let made = rollway(home, &["--json", "propose"], &draft("a-plan"));
    assert_eq!(made.status.code(), Some(0), "{made:?}");
    let bin = home.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let starts = bin.join("starts");
    let script = format!("#!/bin/sh\necho \"$*\" >> '{}'\nexit 1\n", starts.display());
    stand_in(&bin, "timber", &script);

    let asks_timber = || {
        let mut command = runs.command(&program());
        command.env("ROLLWAY_TESTS_TIMBER", "1");
        command
    };
    let mut resident = Resident::starts_by(&runs, asks_timber());
    let socket = led::socket(&home.join("state/rollway"));
    // It asks for the ledger before it opens the store.
    until("the resident holds the store", || {
        let mut caller = Caller::of(&socket);
        caller.says(&json!({"ask": "settle", "store": "rollway_local", "within_ms": 0}));
        caller.hears().get("settled").is_some().then_some(())
    });
    let (ended, _) = resident.ends(Signal::TERM);
    assert!(ended.success(), "{ended}: {}", logged(&runs));
    let started = std::fs::read_to_string(&starts).unwrap_or_default();
    assert_eq!(started, "", "the resident started timber");

    let plan = asks_timber().args(["--json", "plan"]).output().unwrap();
    assert_eq!(plan.status.code(), Some(0), "{plan:?}");
    let started = std::fs::read_to_string(&starts).unwrap_or_default();
    assert!(started.contains("ledger entries --json"), "{started:?}");
}

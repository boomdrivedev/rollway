//! `rollway host` as a process, for its signals and its death, which no made-up child
//! shows (logic-is-tested-as-units-and-few-tests-run-the-binary): it starts the run of
//! the scratch folder's drive as its child, with the stand-in `flume` of
//! [`crate::background`].

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::symlink;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use rollway_command::flume;
use rollway_command::sign::fingerprint;
use rollway_command::store::led;
use rustix::process::{getsid, kill_process, kill_process_group, test_kill_process, Pid, Signal};
use serde_json::{json, Value};

use crate::background::{until, Runs};
use crate::binary::{draft, example, printed, program, rollway, scratch, stand_in, waiting_plan};
use crate::members::key;

/// How long the resident has to end.
const ENDS_WITHIN: Duration = Duration::from_secs(12);

/// The runs that a resident of a scratch folder has started, by their records.
pub struct Records(PathBuf);

impl Records {
    fn of(runs: &Runs) -> Records {
        Records(runs.home.path().join("state/rollway/children"))
    }

    /// The process of each run that has a record. It leads its process group.
    pub fn runs(&self) -> Vec<Pid> {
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
pub struct Resident {
    pub process: Child,
    pub records: Records,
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

pub fn lives(process: Pid) -> bool {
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
    pub fn starts(runs: &Runs) -> Resident {
        Resident::starts_by(runs, runs.command(&program()))
    }

    /// The same, which `command` starts.
    pub fn starts_by(runs: &Runs, mut command: Command) -> Resident {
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
    pub fn runs_one(&self, runs: &Runs, before: Option<Pid>) -> Pid {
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
    pub fn ends(&mut self, signal: Signal) -> (ExitStatus, Duration) {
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

/// Two programs of one build in folders of their own, as an installer writes each
/// version of Rollway, and the residents that their commands start. Each that holds the
/// lock is ended by its process ID with the test, and its runs with it, also where the
/// test fails.
struct Versions {
    runs: Runs,
}

impl Drop for Versions {
    fn drop(&mut self) {
        // A start that is at work can bring one more up, so it looks until none is left.
        let start = Instant::now();
        let mut free_since = Instant::now();
        while start.elapsed() < ENDS_WITHIN && free_since.elapsed() < Duration::from_secs(1) {
            if let Some(resident) = self.resident() {
                let _ = kill_process(resident, Signal::KILL);
                free_since = Instant::now();
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let left = Records::of(&self.runs).runs();
        for run in left.into_iter().filter(|run| lives(*run)) {
            let _ = kill_process_group(run, Signal::KILL);
        }
    }
}

const OLD: &str = "0.8.0";
const NEW: &str = "0.9.0";

impl Versions {
    fn of(runs: Runs) -> Versions {
        for version in [OLD, NEW] {
            let folder = Versions::folder(&runs, version);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::copy(program(), folder.join("rollway")).unwrap();
            std::fs::write(folder.join("rollway.version"), format!("{version}\n")).unwrap();
        }
        Versions { runs }
    }

    fn folder(runs: &Runs, version: &str) -> PathBuf {
        runs.home.path().join("versions").join(version)
    }

    /// The program of `version`, whose commands start the resident.
    fn command(&self, version: &str) -> Command {
        let program = Versions::folder(&self.runs, version).join("rollway");
        let mut command = self.runs.command(&program);
        command
            .env("ROLLWAY_TESTS_RESIDENT", "1")
            .env("ROLLWAY_DRIVE", "local")
            .env_remove("FLUME_PLACE")
            .env_remove("FLUME_PLACE_ID");
        command
    }

    /// Runs `arguments` with the program of `version`, which exits 0, and gives its
    /// answer and what it said on standard error.
    fn says(&self, version: &str, arguments: &[&str], stdin: &str) -> (String, String) {
        let mut command = self.command(version);
        let mut child = command
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = child.stdin.take().unwrap();
        input.write_all(stdin.as_bytes()).unwrap();
        drop(input);
        let output = child.wait_with_output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let text = |bytes| String::from_utf8(bytes).unwrap();
        (text(output.stdout), text(output.stderr))
    }

    fn state(&self) -> PathBuf {
        self.runs.home.path().join("state/rollway")
    }

    /// The process that holds the resident's lock.
    fn resident(&self) -> Option<Pid> {
        let file = std::fs::File::open(self.state().join("host.lock")).ok()?;
        if file.try_lock_shared().is_ok() {
            let _ = file.unlock();
            return None;
        }
        let lines = std::fs::read_to_string(self.state().join("host.lock")).ok()?;
        Pid::from_raw(lines.lines().next()?.parse().ok()?)
    }

    /// The version and the process of the resident that answers on the socket.
    fn answers(&self) -> (String, Pid) {
        let hello = until("a resident answers", || {
            let stream = UnixStream::connect(led::socket(&self.state())).ok()?;
            let mut caller = Caller(BufReader::new(stream));
            writeln!(caller.0.get_mut(), "{}", json!({"hello": "a-test/1.0.0"})).ok()?;
            let mut line = String::new();
            caller.0.read_line(&mut line).ok()?;
            let hello: Value = serde_json::from_str(&line).ok()?;
            Some(hello["hello"].clone())
        });
        let pid = i32::try_from(hello["pid"].as_i64().unwrap()).unwrap();
        let version = hello["version"].as_str().unwrap().to_owned();
        (version, Pid::from_raw(pid).unwrap())
    }

    /// The lines of the residents that commands started.
    fn logged(&self) -> String {
        std::fs::read_to_string(self.state().join("host.log")).unwrap_or_default()
    }

    /// Waits until a run of the resident's is at work at the first unit.
    fn is_at_work(&self) {
        until("a run is at work", || {
            let runs = Records::of(&self.runs).runs();
            let is_one = runs.len() == 1 && self.runs.folder().is_held();
            is_one.then_some(())
        });
        self.runs.first_works();
    }

    /// Takes the unit and its bolt to main, with one launch of each.
    fn ends_the_plan(&self) {
        self.runs.lands("first");
        assert_eq!(self.runs.ended()["done"], json!(true));
        assert_eq!(self.runs.merged(), "the-bolt");
        assert_eq!(self.runs.launched(), ["the-bolt", "first"]);
    }
}

/// A read of 0.9.0 has the resident of 0.8.0 end while its run is at work, and starts
/// one of its own in another session, which goes on with the plan. A command of 0.8.0
/// is then answered by that one.
#[test]
fn a_newer_command_takes_over() {
    let of = Versions::of(Runs::new());
    // Its input is taken from the terminal of nobody, and its lines go to a file.
    let log = std::fs::File::create(of.runs.home.path().join("old.log")).unwrap();
    let mut old = of.command(OLD);
    let mut old = old
        .arg("host")
        .stdin(Stdio::null())
        .stderr(log)
        .spawn()
        .unwrap();
    assert_eq!(of.answers(), (OLD.to_owned(), Pid::from_child(&old)));
    of.is_at_work();
    let before = Records::of(&of.runs).runs();

    let (plan, _) = of.says(NEW, &["--json", "plan"], "");
    let plan: Value = serde_json::from_str(&plan).unwrap();
    assert!(plan["run"]["resident"].is_object(), "{plan}");
    let ended = until("the older one ends", || old.try_wait().unwrap());
    let said = std::fs::read_to_string(of.runs.home.path().join("old.log")).unwrap();
    assert!(ended.success(), "{ended}: {said}");
    let last = said.lines().last().unwrap();
    assert!(
        last.contains(" rollway host: ends: ") && last.contains(NEW),
        "{said}"
    );
    assert!(before.into_iter().all(|run| !lives(run)), "its run goes on");

    let (version, new) = of.answers();
    assert_eq!((version.as_str(), Some(new)), (NEW, of.resident()));
    assert_eq!(getsid(Some(new)).unwrap(), new, "{}", of.logged());
    assert_ne!(getsid(None).unwrap(), new);

    let (_, said) = of.says(OLD, &["--json", "plan"], "");
    assert_eq!(said, "");
    assert_eq!(of.answers(), (NEW.to_owned(), new));
    of.is_at_work();
    of.ends_the_plan();
}

/// The program that gives the passphrase of the tests' key.
const GIVES: &str = "#!/bin/sh\ncase \"$1\" in *passphrase*) echo only-for-this-test ;; esac\n";

/// What a read says where none runs.
const NONE_RUNS: &str = "No rollway host runs. The next command that changes something starts one.";

/// None runs, and each command that only reads, a person's follow among them, says so and
/// starts none. A member's yes, signed by a stand-in for a security key, starts one, whose
/// child is the only run, and its unit has one launch.
#[test]
fn a_first_yes_starts_the_resident() {
    let of = Versions::of(Runs::of_no_plan());
    let home = of.runs.home.path();
    let proposal = waiting_plan(home);
    symlink(example("touches"), of.runs.bin("ssh-keygen")).unwrap();
    stand_in(&of.runs.bin(""), "gives", GIVES);
    let file = key().write(home, "id_ed25519_sk", "a test's key");
    names_the_key(&of.runs, &file);

    let reads = [
        &["proposals"][..],
        &["show"],
        &["plan"],
        &["status"],
        &["run", "--follow"],
    ];
    for read in reads {
        let (answer, said) = of.says(NEW, read, "");
        assert!(!answer.trim().is_empty(), "{read:?} has no answer");
        assert_eq!(said.matches(NONE_RUNS).count(), 1, "{read:?}: {said}");
        assert_eq!(of.resident(), None, "{read:?}: {}", of.logged());
    }
    let (plan, said) = of.says(NEW, &["--json", "plan"], "");
    assert_eq!(said, "", "it says nothing beside JSON");
    let plan: Value = serde_json::from_str(&plan).unwrap();
    assert_eq!(plan["run"].get("resident"), Some(&Value::Null), "{plan}");
    assert!(!of.state().join("host.log").exists(), "a read started one");

    let (answer, said) = of.says(NEW, &["--json", "approve", &proposal], "");
    let answer: Value = serde_json::from_str(&answer).unwrap();
    assert_eq!(answer["state"], "approved", "{answer}");
    assert!(!said.contains("rollway host"), "{said}");
    let (version, resident) = of.answers();
    assert_eq!((version.as_str(), Some(resident)), (NEW, of.resident()));
    assert_eq!(getsid(Some(resident)).unwrap(), resident);
    let (_, said) = of.says(NEW, &["plan"], "");
    assert!(!said.contains(NONE_RUNS), "{said}");
    of.is_at_work();
    of.ends_the_plan();
    assert_eq!(of.answers(), (NEW.to_owned(), resident));
    let starts = of.logged().matches(" rollway host: starts").count();
    assert_eq!(starts, 1, "{}", of.logged());
}

/// Has a stand-in `timber` name the tests' key in `file`.
fn names_the_key(runs: &Runs, file: &Path) {
    let public = key().public_key();
    let answer = json!({"answer": "ok", "version": 1, "value": {
        "name": "the member's key",
        "file": file,
        "touch": false,
        "key": public.to_openssh().unwrap(),
        "fingerprint": fingerprint(&public),
        "askpass": runs.bin("gives"),
    }});
    std::fs::write(runs.bin("signing"), answer.to_string()).unwrap();
    // No here-document, which needs a temporary file of the shell's own.
    let script = format!(
        "#!/bin/sh\n[ \"$1 $2\" = 'keys signing' ] || exit 1\nexec /bin/cat '{}'\n",
        runs.bin("signing").display()
    );
    stand_in(&runs.bin(""), "timber", &script);
}

/// The start of a service has the resident of a command end and takes its place. A
/// newer command has that one end, starts none, and is answered by the one that the
/// service starts next, whose place the test takes.
#[test]
fn the_services_resident_takes_the_place_of_a_commands() {
    let of = Versions::of(Runs::new());
    let managed = |version: &str| {
        let mut options = std::fs::OpenOptions::new();
        let log = options.create(true).append(true);
        let log = log.open(of.runs.home.path().join("service.log")).unwrap();
        let mut service = of.command(version);
        let service = service.args(["host", "--managed"]);
        service.stdin(Stdio::null()).stderr(log).spawn().unwrap()
    };
    of.says(OLD, &["--json", "propose"], &draft("another-plan"));
    let (version, of_a_command) = of.answers();
    assert_eq!(version, OLD);

    let mut first = managed(OLD);
    until("the service's one has the lock", || {
        (of.resident() == Some(Pid::from_child(&first))).then_some(())
    });
    assert_eq!(of.answers(), (OLD.to_owned(), Pid::from_child(&first)));
    until("the command's one is gone", || {
        (!lives(of_a_command)).then_some(())
    });
    assert!(
        of.logged().contains(" rollway host: ends: "),
        "{}",
        of.logged()
    );

    let mut next = std::thread::scope(|scope| {
        let reads = scope.spawn(|| of.says(NEW, &["--json", "plan"], ""));
        let ended = until("the service's older one ends", || first.try_wait().unwrap());
        assert!(ended.success(), "{ended}");
        let next = managed(NEW);
        let (plan, said) = reads.join().unwrap();
        let plan: Value = serde_json::from_str(&plan).unwrap();
        assert!(plan["run"]["resident"].is_object(), "{plan}");
        assert_eq!(said, "", "it says nothing beside JSON");
        next
    });
    assert_eq!(of.answers(), (NEW.to_owned(), Pid::from_child(&next)));
    let starts = of.logged().matches(" rollway host: starts").count();
    assert!(starts <= 1, "a command started another: {}", of.logged());
    of.runs.first_works();
    of.ends_the_plan();
    kill_process(Pid::from_child(&next), Signal::TERM).unwrap();
    assert!(next.wait().unwrap().success());
}

//! The run of a drive as a process of its own: started in the background as
//! an approval starts it, with a stand-in `flume` that takes each place to
//! main by the steps that a test lets go
//! (logic-is-tested-as-units-and-few-tests-run-the-binary). A [`Runs`] ends
//! each `rollway` that a test started, also where the test fails.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use rollway_command::background::{Folder, Line, Reader};
use rollway_command::drive::local;
use rustix::process::{getpid, getsid, kill_process, kill_process_group, Pid, Signal};
use serde_json::{json, Value};

use crate::binary::{
    approve, approved_plan, example, printed, program, rollway, scratch, stand_in, write, ROLLWAY,
};

/// The stand-in `flume`: it keeps each call's arguments in `asked`, and its
/// store in `records`, a record a line. A place lands once `lands--<name>`
/// lies beside it, which a test puts there for a unit, and the ask for its
/// merge for a bolt.
const FLUME: &str = r#"#!/bin/sh
here=$(dirname "$0")
echo "$*" | head -n 1 >> "$here/asked"
env | grep -E '^(FLUME_|HERDR_)' >> "$here/window"
records="$here/records"
touch "$records"
next() { echo $(($(wc -l < "$records") + 1)); }
refuses() { echo "{\"refused\": {\"refusal\": {\"reason\": \"$1\"}}}"; exit 1; }
lands() {
  for place in "$here"/place--*; do
    name=${place##*--}
    if [ -e "$here/lands--$name" ] && [ -e "$place" ]; then
      echo "{\"number\": $(next), \"place\": \"$(cat "$place")\", \"end\": {\"outcome\": \"landed\", \"commit\": \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\", \"ended_at\": \"2026-12-12T11:00:00Z\"}}" >> "$records"
      rm "$place"
    fi
  done
}
act=$1
of=${2##*--}
case "$act" in
clone) echo '{"clone": {"folder": "/clones/rollway"}}' ;;
launch)
  base=main
  id=null
  while [ $# -gt 0 ]; do
    case "$1" in
    --kind) kind=$2 ;;
    --name) name=$2 ;;
    --base) base=$2 ;;
    --id) id="\"$2\"" ;;
    --recipient) echo "$2" >> "$here/recipients" ;;
    esac
    shift
  done
  case "$kind" in */*) ;; *) kind="flume/$kind" ;; esac
  held=$(grep "\"launch_id\": \"" "$records" | grep "\"launch_id\": $id" | sed 's/.*"place": "\([0-9]*\)".*/\1/')
  if [ -n "$held" ]; then
    echo "{\"already_launched\": {\"launch_id\": $id, \"place\": \"$held\", \"end\": null}}"
    exit 0
  fi
  number=$(next)
  place=$(printf '%032d' "$number")
  echo "{\"number\": $number, \"place\": \"$place\", \"launch\": {\"name\": \"$name\", \"kind\": \"$kind@1\", \"repository\": \"boomdrivedev/rollway\", \"base\": \"$base\", \"launched_at\": \"2026-12-12T10:00:00Z\", \"launch_id\": $id}}" >> "$records"
  echo "$place" > "$here/place--$name"
  echo "{\"launched\": {\"place\": {\"place\": \"$place\"}}}"
  ;;
launches)
  lands
  while [ "$1" != --after ]; do shift; done
  listed=$(tail -n "+$(($2 + 1))" "$records" | paste -s -d , -)
  echo "{\"launches\": {\"launches\": [$listed], \"last\": $(($(next) - 1))}}"
  ;;
status)
  if [ "$2" = --binding ]; then
    echo '{"status": {"repositories": [{"binding": {"read": {"branch": "main"}}, "kinds": []}]}}'
    exit 0
  fi
  [ -e "$here/place--$of" ] || refuses "no place $of stands on this host"
  if [ "$3" = --line ]; then
    state=working
    if [ "$of" = the-bolt ] && [ ! -e "$here/lands--$of" ]; then state='1 on its branch · open'; fi
    echo "{\"lines\": {\"lines\": [{\"stage\": \"code\", \"run\": 1, \"tasks\": null, \"state\": \"$state\"}]}}"
  elif [ "$of" = the-bolt ] && [ ! -e "$here/lands--$of" ]; then
    echo '{"status": {"places": [{"head": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "waiting_on": {"act": "retry", "why": "unsubmitted"}}]}}'
  else
    echo '{"status": {"places": [{"current": "code", "stages": [{"name": "code", "state": "begun", "starts": 1}], "agent": {"program": "claude", "started": "yes"}}]}}'
  fi
  ;;
# A flume that knows no `flume merge`, whose store so names no request.
store) echo '{"stores": [{"store": "flume_local", "drive": "local"}], "closed": []}' ;;
retry)
  touch "$here/lands--$of"
  echo '{"acted": {}}'
  ;;
*) refuses "$act was asked" ;;
esac
"#;

/// The stand-in `git` of the clone that the stand-in `flume` names, in which
/// each head holds each landing. Of any other folder the real one answers.
const GIT: &str = r#"#!/bin/sh
if [ "$1" = -C ] && [ "$2" = /clones/rollway ]; then exit 0; fi
PATH=${PATH#*:}
exec git "$@"
"#;

/// The runs of a scratch folder whose plan is that of `approved_plan`, or another.
pub struct Runs {
    pub home: tempfile::TempDir,
}

impl Drop for Runs {
    fn drop(&mut self) {
        for pid in self.pids().into_iter().filter(|pid| is_alive(*pid)) {
            let _ = kill_process(pid, Signal::KILL);
        }
    }
}

impl Runs {
    pub fn new() -> Runs {
        let runs = Runs::of_no_plan();
        approved_plan(runs.home.path());
        runs
    }

    /// The same, before anything is planned.
    pub fn of_no_plan() -> Runs {
        let runs = Runs { home: scratch() };
        std::fs::create_dir_all(runs.bin("")).unwrap();
        stand_in(&runs.bin(""), "flume", FLUME);
        stand_in(&runs.bin(""), "git", GIT);
        // It says its process's number, which the program then keeps.
        let (pids, program) = (runs.bin("pids"), program());
        let script = format!(
            "#!/bin/sh\necho $$ >> '{}'\nexec '{}' \"$@\"\n",
            pids.display(),
            program.display()
        );
        stand_in(&runs.bin(""), "rollway", &script);
        runs
    }

    /// The file `name` beside the stand-in `flume`.
    pub fn bin(&self, name: &str) -> PathBuf {
        self.home.path().join("bin").join(name)
    }

    pub fn folder(&self) -> Folder {
        Folder::of(&self.home.path().join("state/rollway"), &local())
    }

    /// `program` with the variables of the scratch folder, and the stand-ins
    /// first on its `PATH`.
    pub fn command(&self, program: &Path) -> Command {
        let home = self.home.path();
        let path = std::env::var_os("PATH").unwrap_or_default();
        let path = std::iter::once(self.bin("")).chain(std::env::split_paths(&path));
        let mut command = Command::new(program);
        command
            .env("PATH", std::env::join_paths(path).unwrap())
            .env("HOME", home)
            .env("XDG_DATA_HOME", home.join("data"))
            .env("XDG_STATE_HOME", home.join("state"))
            .env("XDG_CONFIG_HOME", home.join("config"))
            .env_remove("ROLLWAY_DRIVE")
            .env_remove("WEIR_RESIDENT_OWNER");
        command
    }

    /// Starts the run for the yes `yes` from a program that then ends, and
    /// gives its process, once it has left that program's session.
    fn begin(&self, yes: i64) -> Pid {
        let before = self.pids().len();
        let state = self.home.path().join("state/rollway");
        let mut begins = self.command(&example("begins"));
        begins.arg(self.bin("rollway")).arg("local").arg(state);
        // The window that it starts in.
        begins
            .env("FLUME_PLACE", self.home.path())
            .env("FLUME_RECIPIENT", "a-window")
            .env("HERDR_PANE_ID", "w1:p1");
        std::os::unix::process::CommandExt::process_group(&mut begins, 0);
        let mut begins = begins.arg(yes.to_string()).spawn().unwrap();
        let group = Pid::from_child(&begins);
        assert!(begins.wait().unwrap().success());
        until("the run is in a session of its own", || {
            let run = *self.pids().get(before)?;
            // One that has ended already was in its own.
            let session = getsid(Some(run)).ok();
            session.is_none_or(|session| session == run).then_some(run)
        });
        // None of the group is left, or it is ended here.
        let _ = kill_process_group(group, Signal::KILL);
        self.pids()[before]
    }

    /// The process of each `rollway` that was started through the script.
    fn pids(&self) -> Vec<Pid> {
        let pids = std::fs::read_to_string(self.bin("pids")).unwrap_or_default();
        let pids = pids.lines().filter_map(|pid| pid.parse().ok());
        pids.filter_map(Pid::from_raw).collect()
    }

    /// The names of the places that `flume` was asked to launch.
    pub fn launched(&self) -> Vec<String> {
        let asked = std::fs::read_to_string(self.bin("asked")).unwrap_or_default();
        let launches = asked.lines().filter(|line| line.starts_with("launch "));
        let names = launches.filter_map(|line| line.split(" --name ").nth(1)?.split(' ').next());
        names.map(str::to_owned).collect()
    }

    /// Waits until an agent works at the unit `first`.
    pub fn first_works(&self) {
        until("the first unit works", || {
            let asked = std::fs::read_to_string(self.bin("asked")).ok()?;
            asked.contains("status change--first").then_some(())
        });
    }

    pub fn lands(&self, name: &str) {
        std::fs::write(self.bin(&format!("lands--{name}")), "").unwrap();
    }

    /// Waits until the run ended, and gives its last value as a window prints it: with
    /// no `shown`, which holds what the run left settled for the resident.
    pub fn ended(&self) -> Value {
        until("the run ends", || {
            let last = Reader::of(&self.folder()).new_lines().pop();
            match last {
                Some(Line::Last(mut value)) if !self.folder().is_held() => {
                    let shown = value.as_object_mut()?.remove("shown");
                    assert!(shown.is_some_and(|shown| shown["settled"].is_object()));
                    Some(value)
                }
                _ => None,
            }
        })
    }

    /// The state of each unit in work and the bolts that merged, as
    /// `rollway plan` gives them.
    pub fn merged(&self) -> Value {
        let plan = printed(&rollway(self.home.path(), &["--json", "plan"], ""));
        assert_eq!(plan["run"]["next"], json!([]), "{plan}");
        plan["repositories"][0]["merged"][0]["name"].clone()
    }
}

/// Whether the process `pid` is a run in the background still, which leads a
/// session. `ps` runs as root, which a sandbox refuses.
fn is_alive(pid: Pid) -> bool {
    getsid(Some(pid)) == Ok(pid)
}

/// Waits until `found` gives something, for a minute.
pub fn until<T>(what: &str, mut found: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = found() {
            return found;
        }
        assert!(start.elapsed() < Duration::from_secs(60), "not yet: {what}");
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Writes a second proposal, of the unit `second`, and its yes.
fn second_yes(home: &Path) {
    let (proposal, unit) = ("a2".repeat(16), "c2".repeat(16));
    let at = "2026-12-10T09:00:00Z";
    let made = json!({
        "proposal": proposal,
        "repositories": [ROLLWAY],
        "place": null,
        "point": 0,
        "reasons": [{"why": "asked", "link": null}],
        "bolts": [],
        "units": [{
            "does": "add",
            "id": unit,
            "repository": ROLLWAY,
            "bolt": null,
            "name": "second",
            "kind": "chore",
            "words": "The second unit.",
            "points": 1,
            "claims": [],
            "waits": [],
        }],
        "at": at,
    });
    write(home, &[("v1.ProposalMade", made)]);
    approve(home, &proposal);
}

/// The program that started the run has ended, and its process group is
/// killed: the run is in another session, takes the unit and its bolt to
/// main, and ends. flume gets nothing of the window, and the drive as the
/// recipient of each place.
#[test]
fn a_closed_window_ends_no_run() {
    let runs = Runs::new();
    let run = runs.begin(2);
    runs.first_works();
    assert_eq!(getsid(Some(run)).unwrap(), run);
    assert_ne!(getsid(Some(getpid())).unwrap(), run);
    runs.lands("first");
    assert_eq!(runs.ended(), json!({"done": true}));
    assert_eq!(runs.merged(), "the-bolt");
    assert_eq!(runs.launched(), ["the-bolt", "first"]);
    let window = std::fs::read_to_string(runs.bin("window")).unwrap();
    assert_eq!(window, "", "flume has the variables of the window");
    let recipients = std::fs::read_to_string(runs.bin("recipients")).unwrap();
    assert_eq!(recipients, "local\nlocal\n");
    until("the process ends", || (!is_alive(run)).then_some(()));
}

/// A run killed while its unit works frees the lock, the plan says so, and
/// the next run goes on with what flume holds.
#[test]
fn a_killed_run_loses_nothing() {
    let runs = Runs::new();
    let run = runs.begin(2);
    runs.first_works();
    assert!(runs.folder().is_held());
    kill_process(run, Signal::KILL).unwrap();
    until("the lock is free", || {
        (!runs.folder().is_held()).then_some(())
    });
    let plan = rollway(runs.home.path(), &["plan"], "");
    let text = String::from_utf8(plan.stdout).unwrap();
    // The words wrap at the width, so they are compared on one line.
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(text.starts_with("Your plan 1 at work"), "{text}");
    let (_, line) = text
        .split_once("Nothing runs on this drive since ")
        .unwrap_or_else(|| panic!("{text}"));
    assert!(line.contains("and 1 unit waits for it"), "{text}");
    assert!(line.contains("rollway run --follow"), "{text}");

    runs.lands("first");
    let mut again = runs.command(&runs.bin("rollway"));
    let again = again.args(["run", "--follow"]).output().unwrap();
    assert_eq!(again.status.code(), Some(0), "{again:?}");
    let said = String::from_utf8(again.stdout).unwrap();
    assert!(
        said.ends_with("done: nothing of the plan is left to run\n"),
        "{said}"
    );
    assert_eq!(runs.merged(), "the-bolt");
    assert_eq!(runs.launched(), ["the-bolt", "first"]);
}

/// A second yes while the first unit works: the run at work has its unit
/// launched within one look, and the run that was started for it ends.
#[test]
fn a_second_yes_is_the_same_runs() {
    let runs = Runs::new();
    let first = runs.begin(2);
    runs.first_works();
    second_yes(runs.home.path());
    let start = Instant::now();
    let second = runs.begin(4);
    until("the second unit is launched", || {
        (runs.launched().len() == 3).then_some(())
    });
    // One look, and a pass on a computer that does more than this.
    let took = start.elapsed();
    assert!(took < Duration::from_secs(20), "{took:?}");
    until("the second run ends", || (!is_alive(second)).then_some(()));
    assert!(is_alive(first));
    for name in ["first", "second"] {
        runs.lands(name);
    }
    assert_eq!(runs.ended(), json!({"done": true}));
    assert_eq!(runs.launched(), ["the-bolt", "first", "second"]);
}

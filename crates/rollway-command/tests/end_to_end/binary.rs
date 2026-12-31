//! The command line as a program, run as a member or an agent runs it, with `HOME`,
//! `XDG_DATA_HOME`, `XDG_STATE_HOME` and `XDG_CONFIG_HOME` in a scratch
//! folder: a draft proposed and read back, a second that joins it, one that the rules
//! refuse, an answer refused for a key that is no security key, the errors
//! of a command line, its usage among them, one planning run in a scratch git worktree, an ask through programs in place
//! of `boom` and `flume` whose parameters the walk then takes, one pass
//! with a stand-in `flume` first on the `PATH`, a start in an agent's
//! session, and the tree and the build
//! that `--version` names
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

use std::io::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Arc;

use rollway_command::drive::local;
use rollway_command::events::Event;
use rollway_command::sign::NAMESPACE;
use rollway_command::store::drive_store::Reading;
use rollway_command::store::{open, DriveStore};
use rollway_rules::act::WorkType;
use rollway_rules::{launch_id, signed};
use serde_json::{json, Value};
use weir_sign::soft::{Made, SoftKey};

use crate::members::{key, Members};

pub const ROLLWAY: &str = "boomdrivedev/rollway";

/// The command line as a program, the example `rollway`, which cargo builds
/// in the folder beside the tests' own. Its build's name is a fixed one, so
/// a commit builds no test again
/// (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
pub fn program() -> PathBuf {
    example("rollway")
}

/// The example named `name`.
pub fn example(name: &str) -> PathBuf {
    let tests = std::env::current_exe().unwrap();
    let examples = tests.ancestors().nth(2).unwrap().join("examples");
    let program = examples.join(name);
    assert!(program.is_file(), "{} is not built", program.display());
    program
}

/// A scratch home, whose `host.toml` lists the drives `local`, the default,
/// and `d1`, so no test reads a file of the computer's home
/// (a-test-reads-no-file-of-its-hosts-home).
pub fn scratch() -> tempfile::TempDir {
    let home = tempfile::TempDir::new().unwrap();
    lists(
        home.path(),
        "default_drive = \"local\"\n[[drives]]\nid = \"local\"\n[[drives]]\nid = \"d1\"\n",
    );
    home
}

/// Writes `drives` as the `host.toml` of the scratch folder `home`.
fn lists(home: &Path, drives: &str) {
    let folder = home.join("config/flume");
    std::fs::create_dir_all(&folder).unwrap();
    let text = format!("format = \"weir-host-drives/1\"\n{drives}");
    std::fs::write(folder.join("host.toml"), text).unwrap();
}

/// Runs `rollway` with `arguments`, `stdin` on standard input, and the
/// variables of the scratch folder `home`, on the drive `local`. Its `PATH`
/// is the folder `bin` there alone, so it asks no `flume` of the computer,
/// and holds no git, so `ROLLWAY_DRIVE` names the drive.
pub fn rollway(home: &Path, arguments: &[&str], stdin: &str) -> Output {
    let mut child = Command::new(program())
        .args(arguments)
        .env("PATH", home.join("bin"))
        .env("HOME", home)
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("ROLLWAY_DRIVE", "local")
        .env_remove("FLUME_PLACE_ID")
        .env_remove("FLUME_PLACE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("rollway runs");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

/// The JSON that `output` printed on standard output.
pub fn printed(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "standard output is no JSON: {error}\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

/// A draft of one new bolt of `ROLLWAY` named `bolt`, with one unit.
pub fn draft(bolt: &str) -> String {
    json!({
        "reasons": [{"why": "asked", "link": null}],
        "bolts": [{"repository": ROLLWAY, "name": bolt, "goal": "A drive plans."}],
        "units": [{
            "repository": ROLLWAY,
            "bolt": bolt,
            "name": format!("{bolt}-first"),
            "kind": "change",
            "words": "The first unit.",
            "points": 3,
        }],
    })
    .to_string()
}

#[test]
fn a_proposal_read_back_refused_and_answered_with_no_security_key() {
    let home = scratch();
    let home = home.path();

    let made = rollway(home, &["--json", "propose"], &draft("a-drive-plans"));
    assert_eq!(made.status.code(), Some(0), "{made:?}");
    let id = printed(&made)["proposal"].as_str().unwrap().to_owned();
    assert_eq!(id.len(), 32, "{id}");

    let shown = rollway(home, &["--json", "show", &id], "");
    assert_eq!(shown.status.code(), Some(0), "{shown:?}");
    let sheet = printed(&shown);
    assert_eq!(sheet["proposal"], json!(id));
    assert_eq!(sheet["state"], "waiting");
    assert_eq!(sheet["sections"][0]["bolts"][0]["name"], "a-drive-plans");

    let listed = rollway(home, &["--json", "proposals"], "");
    assert_eq!(listed.status.code(), Some(0), "{listed:?}");
    assert_eq!(printed(&listed)["proposals"][0]["proposal"], json!(id));

    let joined = rollway(home, &["--json", "propose"], &draft("another-plan"));
    assert_eq!(joined.status.code(), Some(0), "{joined:?}");
    let answer = printed(&joined);
    assert_eq!(answer["proposal"], json!(id));
    assert_eq!(answer["proposals"][0]["new"], false);
    assert_eq!(answer["proposals"][0]["added"], 1);

    let mut across: Value = serde_json::from_str(&draft("a-third-plan")).unwrap();
    across["units"][0]["waits"] = json!(["another-plan-first"]);
    let refused = rollway(home, &["--json", "propose"], &across.to_string());
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    let refusal = printed(&refused);
    let error = &refusal["error"];
    assert_eq!(error["kind"], "refused");
    assert_eq!(error["rule"], "wait-across-bolts");
    assert_eq!(error["next"], json!(["rollway plan --drive local"]));
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("a-third-plan-first"),
        "{refusal}"
    );

    // A plain `ssh-ed25519` key, made in software
    // (no-credential-in-the-repository): its public half alone is read.
    let key = SoftKey::new(Made::Plain, 1).write(home, "id_ed25519", "a test's key");
    let approved = rollway(home, &["approve", &id, "--key", key.to_str().unwrap()], "");
    assert_eq!(approved.status.code(), Some(1), "{approved:?}");
    let words = String::from_utf8_lossy(&approved.stderr);
    assert!(words.contains("ssh-ed25519"), "{words}");

    let still = rollway(home, &["--json", "proposals"], "");
    assert_eq!(printed(&still)["proposals"][0]["state"], "waiting");
    // Its commands start no resident, whose process would outlive the test.
    assert!(!home.join("state/rollway/host.log").exists());
}

/// The errors of a command line with `--json`: one that does not read
/// prints its usage as text and exits 2, a drive of no drive's form is
/// `invalid_input`, and a proposal that nothing has is `not_found` with the
/// command that shows the proposals of the drive that `--drive` named.
#[test]
fn errors_of_a_command_line() {
    let home = scratch();
    let home = home.path();

    let usage = rollway(home, &["--json", "plan", "--no-such-option"], "");
    assert_eq!(usage.status.code(), Some(2), "{usage:?}");
    assert!(usage.stdout.is_empty(), "{usage:?}");
    let words = String::from_utf8_lossy(&usage.stderr);
    assert!(words.contains("--no-such-option"), "{words}");
    assert!(words.contains("Usage: rollway"), "{words}");

    let formless = rollway(home, &["--json", "--drive", "a/b", "plan"], "");
    assert_eq!(formless.status.code(), Some(1), "{formless:?}");
    let error = &printed(&formless)["error"];
    assert_eq!(error["kind"], "invalid_input");
    assert_eq!(error["next"], json!([]));

    let unknown = rollway(home, &["--json", "--drive", "d1", "show", "ffff"], "");
    assert_eq!(unknown.status.code(), Some(1), "{unknown:?}");
    assert!(unknown.stderr.is_empty(), "{unknown:?}");
    let error = &printed(&unknown)["error"];
    assert_eq!(error["kind"], "not_found");
    assert_eq!(error["next"], json!(["rollway proposals --all --drive d1"]));
}

/// Runs `program` with `arguments` in `folder`, with the variables of the
/// scratch folder `home`, on no drive and in no place of the environment's.
fn run_in(home: &Path, folder: &Path, program: &str, arguments: &[&str]) -> Output {
    Command::new(program)
        .args(arguments)
        .current_dir(folder)
        .env("HOME", home)
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env_remove("ROLLWAY_DRIVE")
        .env_remove("FLUME_PLACE_ID")
        .env_remove("FLUME_PLACE")
        .output()
        .unwrap_or_else(|error| panic!("{program} does not run: {error}"))
}

/// The drive `d1` keeps `example/crew`, and `d2` is the default. A command
/// that names no drive reaches `d1` in a clone of that repository, whatever
/// the case of its letters, and `d2` in a folder of no repository; and
/// `--drive d9`, which no file lists, is refused. Each makes the store of its
/// own drive alone, and the last none.
#[test]
fn a_command_takes_the_drive_of_its_folder() {
    let home = scratch();
    let home = home.path();
    lists(
        home,
        "default_drive = \"d2\"\n[[drives]]\nid = \"d1\"\nrepositories = [\"example/crew\"]\n[[drives]]\nid = \"d2\"\n",
    );
    let clone = worktree(home);
    let origin = "git@github.com:Example/Crew.git";
    git(home, &clone, &["remote", "add", "origin", origin]);
    let elsewhere = home.join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    let file = home.join("draft.json");
    std::fs::write(&file, draft("a-drive-plans")).unwrap();
    let (binary, file) = (program(), file.to_str().unwrap().to_owned());
    let binary = binary.to_str().unwrap();
    // The stores that stand once `rollway propose` ran in `folder`.
    let proposes = |folder: &Path, options: &[&str]| {
        let arguments = [&["--json"], options, &["propose", &file]].concat();
        let proposed = run_in(home, folder, binary, &arguments);
        let mut stores = Vec::new();
        for tools in ["data", "state"] {
            let made = std::fs::read_dir(home.join(tools).join("rollway/stores"));
            let made = made.into_iter().flatten();
            stores.extend(made.map(|store| store.unwrap().file_name().into_string().unwrap()));
        }
        stores.sort();
        (proposed, stores)
    };

    let (refused, stores) = proposes(&clone, &["--drive", "d9"]);
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    assert_eq!(printed(&refused)["error"]["kind"], "not_found");
    assert_eq!(stores, [""; 0]);

    let (of_repository, stores) = proposes(&clone, &[]);
    assert_eq!(of_repository.status.code(), Some(0), "{of_repository:?}");
    assert_eq!(stores, ["rollway_d1"]);

    let (by_default, stores) = proposes(&elsewhere, &[]);
    assert_eq!(by_default.status.code(), Some(0), "{by_default:?}");
    assert_eq!(stores, ["rollway_d1", "rollway_d2"]);
}

/// Runs `git` with `arguments` in `folder`, and gives what it printed.
fn git(home: &Path, folder: &Path, arguments: &[&str]) -> String {
    let output = run_in(home, folder, "git", arguments);
    assert!(output.status.success(), "git {arguments:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

/// A scratch git worktree in `home`, with one commit, whose own settings
/// name its committer and sign nothing.
fn worktree(home: &Path) -> PathBuf {
    let place = home.join("place");
    std::fs::create_dir_all(&place).unwrap();
    git(home, &place, &["init", "--quiet", "--initial-branch=plan"]);
    for (key, value) in [
        ("user.name", "Rollway's tests"),
        ("user.email", "tests@rollway.invalid"),
        ("commit.gpgsign", "false"),
    ] {
        git(home, &place, &["config", key, value]);
    }
    git(
        home,
        &place,
        &["commit", "--quiet", "--allow-empty", "-m", "chore: start"],
    );
    place
}

/// The built `rollway` through one planning run in a scratch git worktree:
/// the walk on a brief of one due repository with one claim, an answer to
/// its one question committed as the small model commits it, then the
/// proposal; each exits 0, the branch holds the three files' commits, and
/// the brief's drive lists one proposal waiting.
#[test]
fn a_planning_run_end_to_end() {
    let home = scratch();
    let home = home.path();
    let place = worktree(home);

    let claim = "members-sign-every-act@0c1d2e3f4a5b";
    let brief = home.join("params.json");
    let given = json!({
        "drive": "local",
        "place": null,
        "kinds": ["change", "chore"],
        "repositories": [{
            "repository": ROLLWAY,
            "owner": "mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40",
            "reasons": [{"why": "not-holding", "link": claim}],
            "claims": [{
                "claim": claim,
                "statement": "Each act of a member is signed by their key.",
                "held": false,
                "intents": [],
            }],
        }],
        "intents": [],
    });
    std::fs::write(&brief, given.to_string()).unwrap();
    let brief = brief.to_str().unwrap();
    let binary = program();
    let binary = binary.to_str().unwrap();

    let walked = run_in(home, &place, binary, &["planning", "walk", brief]);
    assert_eq!(walked.status.code(), Some(0), "{walked:?}");
    let questions: Value = serde_json::from_slice(
        &std::fs::read(place.join(".rollway-planning/questions.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(questions["questions"][0]["question"], 1);
    assert_eq!(questions["questions"][0]["ask"], "place");

    let answers = json!({"answers": [{
        "question": 1,
        "unit": "sign-each-act",
        "bolt": "acts-are-signed",
        "goal": "Each act is signed.",
        "kind": "change",
        "words": "Each act of a member is signed by their key.",
        "points": 3,
        "waits": [],
    }]});
    std::fs::write(
        place.join(".rollway-planning/answers.json"),
        answers.to_string(),
    )
    .unwrap();
    git(
        home,
        &place,
        &["add", "--", ".rollway-planning/answers.json"],
    );
    git(
        home,
        &place,
        &[
            "commit",
            "--quiet",
            "-m",
            "chore(planning): answer the questions",
            "--",
            ".rollway-planning/answers.json",
        ],
    );

    let proposed = run_in(home, &place, binary, &["planning", "propose", brief]);
    assert_eq!(proposed.status.code(), Some(0), "{proposed:?}");

    let files = git(
        home,
        &place,
        &[
            "log",
            "--format=",
            "--name-only",
            "--reverse",
            "HEAD~3..HEAD",
        ],
    );
    let files: Vec<&str> = files.lines().filter(|line| !line.is_empty()).collect();
    assert_eq!(
        files,
        [
            ".rollway-planning/questions.json",
            ".rollway-planning/answers.json",
            ".rollway-planning/proposed.json",
        ]
    );

    let listed = rollway(home, &["--json", "--drive", "local", "proposals"], "");
    assert_eq!(listed.status.code(), Some(0), "{listed:?}");
    let proposals = printed(&listed)["proposals"].clone();
    assert_eq!(proposals.as_array().map(Vec::len), Some(1), "{proposals}");
    assert_eq!(proposals[0]["state"], "waiting");
    let named: Value = serde_json::from_slice(
        &std::fs::read(place.join(".rollway-planning/proposed.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(named["proposal"], proposals[0]["proposal"]);
}

/// Writes `script` as the program `name` of the folder `bin`.
pub fn stand_in(bin: &Path, name: &str, script: &str) {
    let file = bin.join(name);
    std::fs::write(&file, script).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// The built `rollway ask` for one claim, by its name alone, with programs
/// first on `PATH` that answer as `boom` and `flume` do, the second keeping
/// the file of `--params-file`; then the walk of the run on the file kept,
/// with the place that flume gives it. Each exits 0, the ask makes no store,
/// and the walk asks one question, of the claim asked.
#[test]
fn an_ask_end_to_end() {
    let home = scratch();
    let home = home.path();
    let place = worktree(home);
    let name = "members-sign-every-act";
    let claim = format!("{name}@0c1d2e3f4a5b");
    let id = "7c1e09b47c1e09b47c1e09b47c1e09b4";

    let bin = home.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let kept = home.join("params.json");
    let answers = |file: &str, answer: Value| {
        let file = home.join(file);
        std::fs::write(&file, answer.to_string()).unwrap();
        file.display().to_string()
    };
    let registered = answers(
        "repositories.json",
        json!({"repositories": [
            {"name": "rollway", "remote": "github.com/boomdrivedev/rollway"},
        ]}),
    );
    let standing = answers(
        "claims.json",
        json!({"claims": [{
            "name": name,
            "kind": "invariant",
            "version": "0c1d2e3f4a5b",
            "statement": "Each act of a member is signed by their key.",
        }]}),
    );
    let intent = "members-trust-the-plan";
    let shown = answers(
        "claim.json",
        json!({"statement": "Each act of a member is signed by their key.", "intents": [{
            "intent": intent,
            "version": "5e6f7a8b9c0d",
            "subject": "Members trust the plan.",
            "state": "in_progress",
        }]}),
    );
    let cloned = answers("clone.json", json!({"clone": {"folder": place}}));
    let bound = answers(
        "bound.json",
        json!({"status": {"repositories": [{"kinds": [
            {"kind": "flume/change@13", "lands": true},
        ]}]}}),
    );
    let launched = answers(
        "launched.json",
        json!({"launched": {"place": {
            "place": place,
            "store_id": id,
            "identity": "rollway/plan@9",
        }}}),
    );
    stand_in(
        &bin,
        "boom",
        &format!(
            "#!/bin/sh\ncase $1 in\nrepo) cat '{registered}' ;;\nquery) cat '{standing}' ;;\nshow) cat '{shown}' ;;\n*) exit 2 ;;\nesac\n"
        ),
    );
    stand_in(
        &bin,
        "flume",
        &format!(
            "#!/bin/sh\ncase $1 in\nclone) cat '{cloned}' ;;\nlist) echo '{{\"list\": {{\"places\": []}}}}' ;;\nstatus) cat '{bound}' ;;\nlaunch)\n  while [ \"$1\" != --params-file ]; do shift; done\n  cp \"$2\" '{}'\n  cat '{launched}'\n  ;;\n*) exit 2 ;;\nesac\n",
            kept.display()
        ),
    );
    let mut path = vec![bin];
    path.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));

    // `rollway` with `arguments` in the place, with the two programs first
    // on `PATH`, and `FLUME_PLACE_ID` set to `flumes` or not there.
    let run = |arguments: &[&str], flumes: Option<&str>| {
        let mut command = Command::new(program());
        command
            .args(arguments)
            .current_dir(&place)
            .env("HOME", home)
            .env("XDG_DATA_HOME", home.join("data"))
            .env("XDG_STATE_HOME", home.join("state"))
            .env("XDG_CONFIG_HOME", home.join("config"))
            .env("PATH", std::env::join_paths(&path).unwrap())
            .env_remove("ROLLWAY_DRIVE")
            .env_remove("FLUME_PLACE_ID")
            .env_remove("FLUME_PLACE");
        if let Some(flumes) = flumes {
            command.env("FLUME_PLACE_ID", flumes);
        }
        command.output().unwrap()
    };

    let asked = run(&["--json", "ask", ROLLWAY, name], None);
    assert_eq!(asked.status.code(), Some(0), "{asked:?}");
    let answer = printed(&asked);
    assert_eq!(answer["claims"], json!([claim]));
    assert_eq!(answer["already"], json!([]));
    assert_eq!(answer["already_unread"], Value::Null);
    let served = &answer["brief"]["repositories"][0]["claims"][0]["intents"][0];
    assert_eq!(served["intent"], format!("{intent}@5e6f7a8b9c0d"));
    assert_eq!(answer["kind"], "rollway/plan@9");
    assert_eq!(answer["id"], id);
    for folder in ["data", "state"] {
        let stores = home.join(folder).join("rollway/stores");
        assert!(!stores.exists(), "{} is made", stores.display());
    }

    let walked = run(&["planning", "walk", kept.to_str().unwrap()], Some(id));
    assert_eq!(walked.status.code(), Some(0), "{walked:?}");
    let questions: Value = serde_json::from_slice(
        &std::fs::read(place.join(".rollway-planning/questions.json")).unwrap(),
    )
    .unwrap();
    let questions = questions["questions"].as_array().unwrap();
    assert_eq!(questions.len(), 1, "{questions:?}");
    assert_eq!(questions[0]["claim"], json!(claim));
}

/// The stand-in `flume`, which keeps the arguments of each call, a line
/// each, and answers as flume does: one clone, a launch taken, and the
/// launch in its store once it is taken, by its id; and none twice for one id.
const FLUME: &str = r#"#!/bin/sh
here=$(dirname "$0")
echo "$*" | head -n 1 >> "$here/asked"
place=0af7651916cd43dd8448eb211c80319c
case "$1" in
clone) echo '{"clone": {"repository": "boomdrivedev/rollway", "folder": "/clones/rollway", "fetched": null, "copies": null}}' ;;
status) echo '{"status": {"repositories": [{"binding": {"read": {"branch": "main"}}, "kinds": []}]}}' ;;
launch)
  id=null
  while [ $# -gt 0 ]; do
    case "$1" in
    --name) name=$2 ;;
    --id) id="\"$2\"" ;;
    esac
    shift
  done
  if [ "$id" != null ] && [ "$(cat "$here/launched--$name" 2>/dev/null)" = "$id" ]; then
    echo "{\"already_launched\": {\"launch_id\": $id, \"place\": \"$place\", \"end\": null}}"
    exit 0
  fi
  echo "$id" > "$here/launched--$name"
  echo "{\"launched\": {\"place\": {\"place\": \"$place\"}}}"
  ;;
launches)
  records=
  if [ -e "$here/launched--first" ]; then
    id=$(cat "$here/launched--first")
    records="{\"number\": 20, \"place\": \"$place\", \"launch\": {\"name\": \"first\", \"kind\": \"flume/change@5\", \"repository\": \"boomdrivedev/rollway\", \"branch\": \"change/first\", \"base\": \"bolt/the-bolt\", \"launched_at\": \"2026-12-12T10:00:00Z\", \"stream\": null, \"priority\": null, \"launch_id\": $id}}"
  fi
  echo "{\"launches\": {\"drive\": \"local\", \"after\": 0, \"launches\": [$records], \"last\": 20}}"
  ;;
esac
"#;

/// Writes a plan of one unit, `first`, of the bolt `the-bolt`, approved, to
/// the drive `local`'s store of the scratch folder `home`.
pub fn approved_plan(home: &Path) {
    let proposal = waiting_plan(home);
    approve(home, &proposal);
}

/// The same, which waits for its answer, and gives its proposal.
pub fn waiting_plan(home: &Path) -> String {
    let (proposal, bolt, unit) = ("a1".repeat(16), "b1".repeat(16), "c1".repeat(16));
    let at = "2026-12-10T09:00:00Z";
    let events = [(
        "v1.ProposalMade",
        json!({
            "proposal": proposal,
            "repositories": [ROLLWAY],
            "place": null,
            "point": 0,
            "no_work": [],
            "milestones": {"new": [], "places": []},
            "reasons": [{"why": "asked", "link": null}],
            "bolts": [{
                "bolt": bolt,
                "repository": ROLLWAY,
                "name": "the-bolt",
                "goal": "A drive runs its plan.",
                "new": true,
            }],
            "units": [{
                "does": "add",
                "id": unit,
                "repository": ROLLWAY,
                "bolt": bolt,
                "name": "first",
                "kind": "change",
                "words": "The first unit.",
                "points": 3,
                "claims": [],
                "waits": [],
            }],
            "at": at,
        }),
    )];
    write(home, &events);
    proposal
}

/// Writes `events`, each by its name and its arguments, to the drive
/// `local`'s store of the scratch folder `home`.
pub fn write(home: &Path, events: &[(&str, Value)]) {
    let events: Vec<Event> = events
        .iter()
        .map(|(name, args)| Event::read(name, args.clone()).unwrap())
        .collect();
    runtime().block_on(store(home).write_all(&events)).unwrap();
}

/// Approves the whole proposal `proposal` of the drive `local`'s store of the
/// scratch folder `home`, signed by the key of the tests' member.
pub fn approve(home: &Path, proposal: &str) {
    let read = |reading: &Reading<'_>| Ok((reading.standing()?, reading.acts()?));
    let (standing, acts) = runtime().block_on(store(home).reading(read)).unwrap();
    let own = json!({
        "proposal": proposal,
        "answer": "approved",
        "changes": 0,
        "units": standing.yes_units(proposal, 0).unwrap(),
        "notes": "",
        "at": "2026-12-10T09:00:00Z",
    });
    let maker = acts.maker(Some(&key().public_key()));
    let mut yes = signed::made(&standing, "ProposalAnswered", own, &maker).unwrap();
    yes["signature"] = json!(key().sign(NAMESPACE, &signed::signed_bytes(&yes)));
    write(home, &[("v1.ProposalAnswered", yes)]);
}

/// The drive `local`'s store of the scratch folder `home`.
fn store(home: &Path) -> DriveStore {
    DriveStore::new(
        Some(home.join("data/rollway")),
        Some(home.join("state/rollway")),
        local(),
        None,
        open::Build::new("a-test", "a-test"),
    )
    .by_ledger(Arc::new(Members))
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
}

/// The built `rollway run` over a store whose approved plan has one unit,
/// with a stand-in `flume` first on its `PATH`: it exits 0, having asked for
/// the records, the folder, the default branch, the two launches and the records
/// again, each through weir-resident's child call, whose folder of records is
/// empty again. The log holds the bolt's start, whose branch and launch flume was
/// asked by, and `rollway plan` gives the unit started.
#[test]
fn a_pass_with_a_stand_in_flume() {
    let home = scratch();
    let home = home.path();
    approved_plan(home);
    let bin = home.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    stand_in(&bin, "flume", FLUME);
    let path = std::env::var_os("PATH").unwrap_or_default();
    let path = std::iter::once(bin.clone()).chain(std::env::split_paths(&path));

    let passed = Command::new(program())
        .args([
            "--json",
            "run",
            "--recipient",
            "boomdrive/planner",
            "--priority",
            "5",
        ])
        .env("PATH", std::env::join_paths(path).unwrap())
        .env("HOME", home)
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env_remove("ROLLWAY_DRIVE")
        .env_remove("FLUME_PLACE_ID")
        .env_remove("FLUME_PLACE")
        .env_remove("WEIR_RESIDENT_OWNER")
        .output()
        .unwrap();
    assert_eq!(passed.status.code(), Some(0), "{passed:?}");
    let answer = printed(&passed);
    assert_eq!(answer["started"][0]["name"], "first", "{answer}");
    assert_eq!(answer["started"][0]["number"], 20);

    let asked = std::fs::read_to_string(bin.join("asked")).unwrap();
    let id = launch_id("local", WorkType::Bolt, &"b1".repeat(16), 1);
    let of_the_bolt = format!("launch --json --drive local --repository /clones/rollway --kind rollway/bolt --name the-bolt --title=A drive runs its plan --base main --recipient boomdrive/planner --priority 5 --id {id}");
    assert_eq!(
            asked.lines().collect::<Vec<_>>(),
            [
                "launches --json --drive local --after 0",
                "clone --json boomdrivedev/rollway",
                "status --binding --json --repository /clones/rollway",
                &of_the_bolt,
                "launch --json --drive local --repository /clones/rollway --kind change --name first --title=first --base bolt/the-bolt --brief=The first unit.",
                "launches --json --drive local --after 20",
            ]
        );
    let start = |reading: &Reading<'_>| reading.event("v1.WorkAttemptStarted", "launch", &id);
    let start = runtime().block_on(store(home).reading(start)).unwrap();
    let start = start.expect("the bolt's start");
    let bolt = json!({"type": "bolt", "id": "b1".repeat(16)});
    assert_eq!(
        (&start["work"], &start["attempt"], &start["branch"]),
        (&bolt, &json!(1), &json!("main"))
    );
    let children = std::fs::read_dir(home.join("state/rollway/children")).unwrap();
    assert_eq!(children.count(), 0);

    let plan = rollway(home, &["--json", "plan"], "");
    assert_eq!(plan.status.code(), Some(0), "{plan:?}");
    let unit = &printed(&plan)["repositories"][0]["bolts"][0]["units"][0];
    assert_eq!(unit["name"], "first");
    assert_eq!(unit["state"], "started");
}

/// The built `rollway start` in a session that holds `FLUME_PLACE` and no
/// id, as an agent's of flume's does, with a stand-in `flume` first on its
/// `PATH`: it exits 0 with one line of JSON, the proposal waits, and flume
/// was asked to launch nothing.
#[test]
fn an_agents_start_only_proposes() {
    let home = scratch();
    let home = home.path();
    let bin = home.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    stand_in(&bin, "flume", FLUME);
    let path = std::env::var_os("PATH").unwrap_or_default();
    let path = std::iter::once(bin.clone()).chain(std::env::split_paths(&path));
    let words = "Fix the typo in the README";

    let started = Command::new(program())
        .args(["--json", "start", "flume/chore", ROLLWAY, words])
        .env("PATH", std::env::join_paths(path).unwrap())
        .env("HOME", home)
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("FLUME_PLACE", home)
        .env_remove("FLUME_PLACE_ID")
        .env_remove("ROLLWAY_DRIVE")
        .output()
        .unwrap();
    assert_eq!(started.status.code(), Some(0), "{started:?}");
    let lines = started.stdout.iter().filter(|byte| **byte == b'\n');
    assert_eq!(lines.count(), 1, "{started:?}");
    let answer = printed(&started);
    let id = answer["proposal"].as_str().unwrap();
    assert_eq!(answer["next"], json!([format!("rollway approve {id}")]));

    let listed = rollway(home, &["--json", "proposals"], "");
    assert_eq!(listed.status.code(), Some(0), "{listed:?}");
    let proposals = printed(&listed)["proposals"].clone();
    assert_eq!(proposals.as_array().map(Vec::len), Some(1), "{proposals}");
    assert_eq!(proposals[0]["proposal"], json!(id));
    assert_eq!(proposals[0]["state"], "waiting");
    let asked = std::fs::read_to_string(bin.join("asked")).unwrap();
    let launched = asked.lines().any(|line| line.starts_with("launch "));
    assert!(!launched, "{asked}");
}

/// `--version` and `-V` print the tree and the build that the program hands
/// the library, and no version where no installer wrote one beside it.
#[test]
fn the_version_names_the_tree_and_the_build() {
    let home = scratch();
    for flag in ["--version", "-V"] {
        let asked = rollway(home.path(), &[flag], "");
        assert_eq!(asked.status.code(), Some(0), "{asked:?}");
        assert_eq!(
            String::from_utf8(asked.stdout).unwrap(),
            "rollway tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904, built by rustc 0.0.0 for a-test\n"
        );
    }
}

//! The built `rollway`, run as a member or an agent runs it, with `HOME`,
//! `XDG_DATA_HOME`, `XDG_STATE_HOME` and `XDG_CONFIG_HOME` in a scratch
//! folder: a draft proposed and read back, a proposal that the rules
//! refuse, an answer refused for a key that is no security key, one
//! planning run in a scratch git worktree, and the revision that
//! `--version` names
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use serde_json::{json, Value};
use ssh_key::public::{Ed25519PublicKey, KeyData};
use ssh_key::PublicKey;

const ROLLWAY: &str = "boomdrivedev/rollway";

/// Runs `rollway` with `arguments`, `stdin` on standard input, and the
/// variables of the scratch folder `home`, on the drive `local`.
fn rollway(home: &Path, arguments: &[&str], stdin: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rollway"))
        .args(arguments)
        .env("HOME", home)
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env_remove("ROLLWAY_DRIVE")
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
fn printed(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "standard output is no JSON: {error}\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

/// A draft of one new bolt of `ROLLWAY` named `bolt`, with one unit.
fn draft(bolt: &str) -> String {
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
    let home = tempfile::TempDir::new().unwrap();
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

    let refused = rollway(home, &["--json", "propose"], &draft("another-plan"));
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    let refusal = printed(&refused);
    assert_eq!(refusal["refused"]["rule"], "repository-waits");
    assert!(
        refusal["refused"]["words"].as_str().unwrap().contains(&id),
        "{refusal}"
    );

    // A plain `ssh-ed25519` key, made when the test runs
    // (no-credential-in-the-repository): its public half alone is read.
    let mut secret = [0u8; 32];
    getrandom::fill(&mut secret).unwrap();
    let verifying = ed25519_dalek::SigningKey::from_bytes(&secret).verifying_key();
    let public = PublicKey::new(
        KeyData::Ed25519(Ed25519PublicKey(verifying.to_bytes())),
        "a test's key",
    );
    let key = home.join("id_ed25519");
    std::fs::write(
        home.join("id_ed25519.pub"),
        public.to_openssh().unwrap() + "\n",
    )
    .unwrap();
    let approved = rollway(home, &["approve", &id, "--key", key.to_str().unwrap()], "");
    assert_eq!(approved.status.code(), Some(1), "{approved:?}");
    let words = String::from_utf8_lossy(&approved.stderr);
    assert!(words.contains("ssh-ed25519"), "{words}");

    let still = rollway(home, &["--json", "proposals"], "");
    assert_eq!(printed(&still)["proposals"][0]["state"], "waiting");
}

/// Runs `program` with `arguments` in `folder`, with the variables of the
/// scratch folder `home`, on no drive of the environment's.
fn run_in(home: &Path, folder: &Path, program: &str, arguments: &[&str]) -> Output {
    Command::new(program)
        .args(arguments)
        .current_dir(folder)
        .env("HOME", home)
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env_remove("ROLLWAY_DRIVE")
        .output()
        .unwrap_or_else(|error| panic!("{program} does not run: {error}"))
}

/// Runs `git` with `arguments` in `folder`, and gives what it printed.
fn git(home: &Path, folder: &Path, arguments: &[&str]) -> String {
    let output = run_in(home, folder, "git", arguments);
    assert!(output.status.success(), "git {arguments:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

/// The built `rollway` through one planning run in a scratch git worktree:
/// the walk on a brief of one due repository with one claim, an answer to
/// its one question committed as the small model commits it, then the
/// proposal; each exits 0, the branch holds the three files' commits, and
/// the brief's drive lists one proposal waiting.
#[test]
fn a_planning_run_end_to_end() {
    let home = tempfile::TempDir::new().unwrap();
    let home = home.path();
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
    let binary = env!("CARGO_BIN_EXE_rollway");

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

/// `--version` names the revision the binary was built from, this
/// checkout's HEAD, and the compiler that built it, never a version
/// (rollway-is-released-as-millpond-is).
#[test]
fn the_version_names_the_revision_and_the_build() {
    let head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("git runs");
    assert!(head.status.success(), "{head:?}");
    let head = String::from_utf8(head.stdout).unwrap();

    let home = tempfile::tempdir().unwrap();
    let asked = rollway(home.path(), &["--version"], "");
    assert_eq!(asked.status.code(), Some(0), "{asked:?}");
    let said = String::from_utf8(asked.stdout).unwrap();
    let expected = format!("rollway revision {}, built by rustc ", head.trim());
    assert!(said.starts_with(&expected), "{said}");
    assert!(said.trim_end().contains(" for "), "{said}");
}

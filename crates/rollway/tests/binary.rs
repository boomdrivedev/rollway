//! The built `rollway`, run as a member or an agent runs it, with `HOME`,
//! `XDG_STATE_HOME` and `XDG_CONFIG_HOME` in a scratch folder: a draft
//! proposed and read back, a proposal that the rules refuse, and an answer
//! refused for a key that is no security key, and the revision that
//! `--version` names (logic-is-tested-as-units-and-few-tests-run-the-binary).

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

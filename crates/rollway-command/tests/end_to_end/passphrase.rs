//! `rollway approve` with the key that timber names, whose passphrase a program
//! gives: a plain key by the real `ssh-keygen`, and a security key by a stand-in
//! that asks for a touch as OpenSSH does
//! (rollway-signs-with-the-key-that-timber-names). `PATH` holds stand-ins
//! alone, so no `flume` and no `timber` of the computer is asked.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use rollway_command::background::Folder;
use rollway_command::drive::local;
use rollway_command::sign::fingerprint;
use serde_json::json;
use weir_sign::PublicKey;

use crate::background::until;
use crate::binary::{draft, example, printed, program, rollway, stand_in};
use crate::members::key;

/// The passphrase of each key here, which the example `touches` holds too.
const PASSPHRASE: &str = "only-for-this-test";

/// The program for the passphrase: it keeps the kind of each question, `asks`
/// or `none` for a notice, which it answers with a yes and then fails.
const GIVES: &str = r#"#!/bin/sh
echo "${SSH_ASKPASS_PROMPT:-asks}" >> "$0.asked"
if [ "$SSH_ASKPASS_PROMPT" = none ]; then echo yes; exit 1; fi
echo only-for-this-test
"#;

/// A scratch folder with a waiting proposal and the programs of a `PATH`.
struct Home {
    folder: tempfile::TempDir,
    proposal: String,
}

impl Home {
    fn new() -> Home {
        let folder = tempfile::TempDir::new().unwrap();
        let home = folder.path();
        let made = rollway(home, &["--json", "propose"], &draft("a-drive-plans"));
        let proposal = printed(&made)["proposal"].as_str().unwrap().to_owned();
        std::fs::create_dir(home.join("bin")).unwrap();
        stand_in(&home.join("bin"), "flume", "#!/bin/sh\nexit 1\n");
        stand_in(&home.join("bin"), "gives", GIVES);
        Home { folder, proposal }
    }

    fn bin(&self, name: &str) -> PathBuf {
        self.folder.path().join("bin").join(name)
    }

    /// Makes `timber` name the key in `file`, whose public half is `public`,
    /// with the program `askpass`.
    fn names(&self, file: &Path, public: &PublicKey, askpass: &Path) {
        let answer = json!({"answer": "ok", "version": 1, "value": {
            "name": "the owner's key",
            "file": file,
            "touch": false,
            "key": public.to_openssh().unwrap(),
            "fingerprint": fingerprint(public),
            "askpass": askpass,
        }});
        let script = format!(
            "#!/bin/sh\n[ \"$1 $2\" = 'keys signing' ] || exit 1\n/bin/cat <<'END'\n{answer}\nEND\n"
        );
        stand_in(&self.bin(""), "timber", &script);
    }

    /// Runs `rollway approve` with no `--key` and nothing on standard input.
    fn approves(&self, owner: Option<&PublicKey>) -> Output {
        let home = self.folder.path();
        let mut approves = Command::new(program());
        approves
            .args(["--json", "approve", &self.proposal])
            .env("PATH", self.bin(""))
            .env("HOME", home)
            .env("XDG_DATA_HOME", home.join("data"))
            .env("XDG_STATE_HOME", home.join("state"))
            .env("XDG_CONFIG_HOME", home.join("config"));
        for name in ["ROLLWAY_DRIVE", "FLUME_PLACE", "FLUME_PLACE_ID", "DISPLAY"] {
            approves.env_remove(name);
        }
        for name in ["SSH_ASKPASS", "SSH_ASKPASS_REQUIRE", "SSH_ASKPASS_PROMPT"] {
            approves.env_remove(name);
        }
        if let Some(owner) = owner {
            approves.env("ROLLWAY_TESTS_OWNER", owner.to_openssh().unwrap());
        }
        approves.stdin(Stdio::null()).output().unwrap()
    }

    /// Waits for the end of the run that the yes started, which the stand-in
    /// `flume` refuses each ask of.
    fn run_ends(&self) {
        let run = Folder::of(&self.folder.path().join("state/rollway"), &local());
        until("the run ends", || (!run.is_held()).then_some(()));
    }

    /// The kind of each question that the program for the passphrase got.
    fn asked(&self) -> Vec<String> {
        let asked = std::fs::read_to_string(self.bin("gives.asked")).unwrap_or_default();
        asked.lines().map(str::to_owned).collect()
    }

    fn state(&self) -> serde_json::Value {
        let shown = rollway(self.folder.path(), &["--json", "show", &self.proposal], "");
        printed(&shown)["state"].clone()
    }
}

/// What `output` wrote on standard error, which holds no passphrase and asks
/// for none.
fn told(output: &Output) -> String {
    let out = String::from_utf8_lossy(&output.stdout);
    let told = String::from_utf8_lossy(&output.stderr).into_owned();
    for text in [&*out, &told] {
        assert!(!text.contains(PASSPHRASE), "{text}");
        assert!(!text.contains("Enter passphrase"), "{text}");
    }
    told
}

/// The real `ssh-keygen` on this computer's `PATH`.
fn ssh_keygen() -> PathBuf {
    let path = std::env::var_os("PATH").unwrap();
    let mut programs = std::env::split_paths(&path).map(|folder| folder.join("ssh-keygen"));
    programs.find(|program| program.is_file()).unwrap()
}

/// A plain key with a passphrase: a program that is not there is refused by its
/// name, and the one that gives the passphrase, asked once, makes a yes that
/// counts.
#[test]
fn a_yes_by_a_key_whose_passphrase_a_program_gives() {
    let home = Home::new();
    std::os::unix::fs::symlink(ssh_keygen(), home.bin("ssh-keygen")).unwrap();
    let file = home.folder.path().join("owner");
    let mut makes = Command::new(ssh_keygen());
    makes.args([
        "-q",
        "-t",
        "ed25519",
        "-C",
        "a test's own",
        "-N",
        PASSPHRASE,
    ]);
    assert!(makes.arg("-f").arg(&file).status().unwrap().success());
    let public = std::fs::read_to_string(file.with_extension("pub")).unwrap();
    let public = PublicKey::from_openssh(public.trim()).unwrap();

    home.names(&file, &public, &home.bin("missing"));
    let refused = home.approves(Some(&public));
    told(&refused);
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    let words = printed(&refused)["error"]["message"].clone();
    let is = format!(
        "{} gives its passphrase, and it is not there",
        home.bin("missing").display()
    );
    assert!(words.as_str().unwrap().contains(&is), "{words}");
    assert_eq!(home.state(), "waiting");

    home.names(&file, &public, &home.bin("gives"));
    let approved = home.approves(Some(&public));
    told(&approved);
    assert_eq!(approved.status.code(), Some(0), "{approved:?}");
    assert_eq!(printed(&approved)["state"], "approved", "{approved:?}");
    assert_eq!(home.asked(), ["asks"]);
    home.run_ends();
}

/// A security key with a passphrase: the program fails at the notice of the
/// touch, and Rollway's own line asks for it. A yes that no touch signed is
/// refused, whatever the program answered; a touched one counts.
#[test]
fn a_yes_by_a_key_that_has_a_passphrase_and_asks_for_a_touch() {
    let home = Home::new();
    std::os::unix::fs::symlink(example("touches"), home.bin("ssh-keygen")).unwrap();
    let file = key().write(home.folder.path(), "id_ed25519_sk", "a test's key");
    home.names(&file, &key().public_key(), &home.bin("gives"));

    let untouched = home.folder.path().join("id_ed25519_sk.untouched");
    std::fs::write(&untouched, "").unwrap();
    let refused = home.approves(None);
    told(&refused);
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    assert_eq!(home.asked(), ["asks", "none"]);

    std::fs::remove_file(&untouched).unwrap();
    let approved = home.approves(None);
    let told = told(&approved);
    assert!(told.contains("Touch your key to approve."), "{told}");
    assert_eq!(approved.status.code(), Some(0), "{approved:?}");
    assert_eq!(printed(&approved)["state"], "approved", "{approved:?}");
    assert_eq!(home.asked(), ["asks", "none", "asks", "none"]);
    home.run_ends();
}

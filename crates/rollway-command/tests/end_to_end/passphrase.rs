//! `rollway approve` with the key that timber names, whose passphrase a program
//! gives: a plain key by the real `ssh-keygen`, and a security key by a stand-in
//! that asks for a touch as OpenSSH does, each at a terminal and at none
//! (rollway-signs-with-the-key-that-timber-names). `PATH` holds stand-ins
//! alone, so no `flume` and no `timber` of the computer is asked.

use std::fs::{File, OpenOptions};
use std::io::Read as _;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use rollway_command::background::Folder;
use rollway_command::drive::local;
use rollway_command::sign::fingerprint;
use rustix::pty::{grantpt, openpt, ptsname, unlockpt, OpenptFlags};
use serde_json::json;
use weir_sign::PublicKey;

use crate::background::until;
use crate::binary::{draft, example, printed, program, rollway, scratch, stand_in};
use crate::members::key;

/// The passphrase of each key here, which the example `touches` holds too.
const PASSPHRASE: &str = "only-for-this-test";

/// A program for the passphrase that answers a question which holds the word
/// "passphrase" and is silent to any other. It keeps each question's words.
const GIVES: &str = r#"#!/bin/sh
echo "$1" >> "$0.asked"
case "$1" in *passphrase*) echo only-for-this-test ;; esac
"#;

/// One that answers the notice of a touch with a yes, and then fails.
const SAYS_YES: &str = r#"#!/bin/sh
if [ "$SSH_ASKPASS_PROMPT" = none ]; then echo yes; exit 1; fi
echo only-for-this-test
"#;

/// Where a command runs.
#[derive(Clone, Copy, Debug)]
enum At {
    /// A session with a terminal, which is its standard input and error too.
    Terminal,
    /// A session with none.
    None,
}

/// A scratch folder with a waiting proposal and the programs of a `PATH`.
struct Home {
    folder: tempfile::TempDir,
    proposal: String,
}

impl Home {
    fn new() -> Home {
        let folder = scratch();
        let home = folder.path();
        let made = rollway(home, &["--json", "propose"], &draft("a-drive-plans"));
        let proposal = printed(&made)["proposal"].as_str().unwrap().to_owned();
        std::fs::create_dir(home.join("bin")).unwrap();
        stand_in(&home.join("bin"), "flume", "#!/bin/sh\nexit 1\n");
        stand_in(&home.join("bin"), "gives", GIVES);
        stand_in(&home.join("bin"), "says-yes", SAYS_YES);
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

    /// Runs `rollway approve` with no `--key`, `at` a terminal where nobody
    /// types, or at none. What the terminal showed is its standard error.
    fn approves(&self, at: At, owner: Option<&PublicKey>) -> Output {
        let home = self.folder.path();
        let shown = matches!(at, At::Terminal).then(Shown::new);
        let mut approves = Command::new(example("in_session"));
        match &shown {
            Some(shown) => approves.arg(&shown.path),
            None => approves.arg("none"),
        };
        approves
            .arg(program())
            .args(["--json", "approve", &self.proposal])
            .env("PATH", self.bin(""))
            .env("HOME", home)
            .env("XDG_DATA_HOME", home.join("data"))
            .env("XDG_STATE_HOME", home.join("state"))
            .env("XDG_CONFIG_HOME", home.join("config"))
            // The `PATH` holds no git.
            .env("ROLLWAY_DRIVE", "local");
        for name in ["FLUME_PLACE", "FLUME_PLACE_ID", "DISPLAY"] {
            approves.env_remove(name);
        }
        for name in ["SSH_ASKPASS", "SSH_ASKPASS_REQUIRE", "SSH_ASKPASS_PROMPT"] {
            approves.env_remove(name);
        }
        if let Some(owner) = owner {
            approves.env("ROLLWAY_TESTS_OWNER", owner.to_openssh().unwrap());
        }
        let mut output = approves.stdin(Stdio::null()).output().unwrap();
        if let Some(shown) = shown {
            output.stderr.extend(shown.whole());
        }
        output
    }

    /// Waits for the end of the run that the yes started, which the stand-in
    /// `flume` refuses each ask of.
    fn run_ends(&self) {
        let run = Folder::of(&self.folder.path().join("state/rollway"), &local());
        until("the run ends", || (!run.is_held()).then_some(()));
    }

    /// The words of each question that the program for the passphrase got.
    fn asked(&self) -> Vec<String> {
        let asked = std::fs::read_to_string(self.bin("gives.asked")).unwrap_or_default();
        asked.lines().map(str::to_owned).collect()
    }

    fn state(&self) -> serde_json::Value {
        let shown = rollway(self.folder.path(), &["--json", "show", &self.proposal], "");
        printed(&shown)["state"].clone()
    }
}

/// A terminal, with all that it shows read as it comes.
struct Shown {
    path: PathBuf,
    /// Its own end, held open so that the reading ends only with it.
    own: File,
    reads: std::thread::JoinHandle<Vec<u8>>,
}

impl Shown {
    fn new() -> Shown {
        let other = openpt(OpenptFlags::RDWR | OpenptFlags::NOCTTY).unwrap();
        grantpt(&other).unwrap();
        unlockpt(&other).unwrap();
        let path = ptsname(&other, Vec::new()).unwrap();
        let path = PathBuf::from(path.into_string().unwrap());
        // It is no terminal of the tests' own process.
        let no_terminal = rustix::fs::OFlags::NOCTTY.bits().cast_signed();
        let mut own = OpenOptions::new();
        let own = own.read(true).write(true).custom_flags(no_terminal);
        let own = own.open(&path).unwrap();
        let reads = std::thread::spawn(move || {
            let mut shown = Vec::new();
            // Linux ends the reading of a closed terminal with an error.
            let _ = File::from(other).read_to_end(&mut shown);
            shown
        });
        Shown { path, own, reads }
    }

    /// All that it showed, once every program at it ended.
    fn whole(self) -> Vec<u8> {
        drop(self.own);
        self.reads.join().unwrap()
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
/// name, and the one that gives the passphrase, asked once in `ssh-keygen`'s own
/// words, makes a yes that counts.
fn a_plain_key(at: At) {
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

    let missing = home.bin("missing");
    home.names(&file, &public, &missing);
    let refused = home.approves(at, Some(&public));
    told(&refused);
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    let words = printed(&refused)["error"]["message"].clone();
    let is = format!(
        "{} gives its passphrase, and it is not there",
        missing.display()
    );
    assert!(words.as_str().unwrap().contains(&is), "{words}");
    assert_eq!(home.state(), "waiting");

    home.names(&file, &public, &home.bin("gives"));
    let approved = home.approves(at, Some(&public));
    let told = told(&approved);
    assert!(told.contains("asks for no touch"), "{at:?}: {told}");
    assert_eq!(approved.status.code(), Some(0), "{approved:?}");
    assert_eq!(printed(&approved)["state"], "approved", "{approved:?}");
    let asks = format!("Enter passphrase for \"{}\": ", file.display());
    assert_eq!(home.asked(), [asks]);
    home.run_ends();
}

#[test]
fn a_yes_by_a_key_whose_passphrase_a_program_gives() {
    a_plain_key(At::None);
}

#[test]
fn a_yes_at_a_terminal_by_a_key_whose_passphrase_a_program_gives() {
    a_plain_key(At::Terminal);
}

/// A security key with a passphrase: Rollway's own line asks for the touch. A
/// yes that no touch signed is refused, though the program answered the notice
/// with one. A touched one counts, though the program is silent to the notice.
fn a_security_key(at: At) {
    let home = Home::new();
    std::os::unix::fs::symlink(example("touches"), home.bin("ssh-keygen")).unwrap();
    let file = key().write(home.folder.path(), "id_ed25519_sk", "a test's key");

    let untouched = home.folder.path().join("id_ed25519_sk.untouched");
    std::fs::write(&untouched, "").unwrap();
    home.names(&file, &key().public_key(), &home.bin("says-yes"));
    let refused = home.approves(at, None);
    told(&refused);
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    assert_eq!(home.state(), "waiting");

    std::fs::remove_file(&untouched).unwrap();
    home.names(&file, &key().public_key(), &home.bin("gives"));
    let approved = home.approves(at, None);
    let told = told(&approved);
    assert!(
        told.contains("Touch your key to approve."),
        "{at:?}: {told}"
    );
    assert_eq!(approved.status.code(), Some(0), "{approved:?}");
    assert_eq!(printed(&approved)["state"], "approved", "{approved:?}");
    let asks = format!("Enter passphrase for \"{}\": ", file.display());
    assert_eq!(home.asked(), [&*asks, "Confirm user presence for key"]);
    home.run_ends();
}

#[test]
fn a_yes_by_a_key_that_has_a_passphrase_and_asks_for_a_touch() {
    a_security_key(At::None);
}

#[test]
fn a_yes_at_a_terminal_by_a_key_that_has_a_passphrase_and_asks_for_a_touch() {
    a_security_key(At::Terminal);
}

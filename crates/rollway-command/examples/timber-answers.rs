//! Writes `tests/timber/answers.json`, what timber's own program answers to
//! each thing that Rollway asks of it, by its command and on the socket of its
//! serving process, byte for byte. Rollway's reader is tested over that file,
//! so the two are held against each other.
//!
//! Its arguments are timber's program, a clone of timber's repository, and the
//! commit that the program was built from, which goes into the file: the tree
//! that the program names is held to the commit's. It runs the program in
//! homes of its own in a temporary folder, with keys that `ssh-keygen` makes
//! for them and none of this process's environment but `PATH`. Each home's path
//! is written as `/home/owner`, the one change to timber's bytes, so no path,
//! name or key of the computer reaches the file. `timber serve` answers at one
//! address on a computer, so none may run there already.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use rollway_command::timber::StoreHead;
use serde_json::{json, Value};
use weir_tree::{chain_of, Document, Event};

/// How a home's path is written in the file.
const HOME: &str = "/home/owner";

/// How long the serving process has to answer on its socket.
const SERVES_WITHIN: Duration = Duration::from_secs(30);

fn main() {
    let given: Vec<String> = std::env::args().skip(1).collect();
    let [program, clone, commit] = &given[..] else {
        panic!("it takes timber's program, a clone of timber and a commit: {given:?}");
    };
    let program = fs::canonicalize(program).expect("timber's program");
    let commit = built_from(&program, clone, commit);
    let homes = tempfile::tempdir().expect("a folder for the homes");
    // Its links resolved, so that timber names no other path of it.
    let folder = fs::canonicalize(homes.path()).expect("the folder of the homes");
    let mut cases = Vec::new();
    for by in ["command", "socket"] {
        for state in [State::NoLedger, State::Ledger, State::Unreadable] {
            // The path of a socket holds about a hundred characters.
            let home = folder.join(&by[..1]).join(state.word());
            let home = Home::new(&home, &program, state);
            let mut asks: Box<dyn Asks> = match by {
                "command" => Box::new(ByCommand(&home)),
                _ => Box::new(BySocket::new(&home)),
            };
            cases.extend(answers(state, by, &home, asks.as_mut()));
        }
    }
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/timber/answers.json");
    let written = json!({
        "timber": commit,
        "made_by": "sluice exec main -- moon run command:timber-answers -- <timber's program> <a clone of timber> <the commit>",
        "cases": cases,
    });
    fs::create_dir_all(file.parent().expect("a folder")).expect("the folder is made");
    let text = serde_json::to_string_pretty(&written).expect("JSON is written");
    fs::write(&file, text + "\n").expect("the file is written");
    println!("{} holds {} answers", file.display(), cases.len());
}

/// The whole id of `commit` in `clone`, whose tree `program` names as its own.
fn built_from(program: &Path, clone: &str, commit: &str) -> String {
    let id = |what: String| {
        let mut git = Command::new("git");
        git.args(["-C", clone, "rev-parse", "--verify", &what]);
        output(git).1.trim().to_owned()
    };
    let tree = id(format!("{commit}^{{tree}}"));
    let mut version = Command::new(program);
    version.arg("--version");
    let named = output(version).1;
    assert!(
        named.contains(&format!("tree {tree}")),
        "the program is of another tree than {commit}, {tree}: {named}"
    );
    id(format!("{commit}^{{commit}}"))
}

/// The exit code and the standard output of `command`, which reads nothing.
fn output(mut command: Command) -> (Option<i32>, String) {
    let ended = command.stdin(Stdio::null()).output();
    let ended = ended.unwrap_or_else(|error| panic!("{command:?} did not run: {error}"));
    if !ended.stderr.is_empty() {
        eprintln!("{}", String::from_utf8_lossy(&ended.stderr));
    }
    let printed = String::from_utf8(ended.stdout).expect("UTF-8");
    (ended.status.code(), printed)
}

/// What a home holds of a ledger.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    NoLedger,
    /// The one that `timber init` makes.
    Ledger,
    /// A file where the folder of the ledger goes.
    Unreadable,
}

impl State {
    fn word(self) -> &'static str {
        match self {
            State::NoLedger => "none",
            State::Ledger => "made",
            State::Unreadable => "unreadable",
        }
    }
}

/// A computer of its own for timber.
struct Home<'a> {
    folder: PathBuf,
    program: &'a Path,
}

impl Home<'_> {
    fn new<'a>(folder: &Path, program: &'a Path, state: State) -> Home<'a> {
        let home = Home {
            folder: folder.to_owned(),
            program,
        };
        for part in ["home", "config/timber", "state", "cache", "data", "keys"] {
            fs::create_dir_all(folder.join(part)).expect("the home is made");
        }
        // The computer's key is a file that the settings name: with none, timber
        // would keep one in the key store of the computer that runs this.
        let computer = home.key("computer");
        let settings = format!("[signing]\nsigner = \"computer\"\nkey = {computer:?}\n");
        fs::write(folder.join("config/timber/config.toml"), settings).expect("the settings");
        match state {
            State::NoLedger => {}
            State::Ledger => {
                let owner = home.key("owner");
                let mut init = home.timber(&["init", "--name", "the owner's key", "--key"]);
                init.arg(owner);
                let (exit, printed) = output(init);
                assert_eq!(exit, Some(0), "timber init: {printed}");
            }
            State::Unreadable => {
                let ledger = folder.join("data/timber/ledger");
                fs::create_dir_all(ledger.parent().expect("a folder")).expect("the data folder");
                fs::write(ledger, "").expect("a file in the ledger's place");
            }
        }
        home
    }

    /// `command` with this home's environment alone.
    fn sealed(&self, mut command: Command) -> Command {
        command.env_clear().current_dir(&self.folder);
        command.env("PATH", std::env::var_os("PATH").unwrap_or_default());
        for (name, part) in [
            ("HOME", "home"),
            ("XDG_CONFIG_HOME", "config"),
            ("XDG_STATE_HOME", "state"),
            ("XDG_CACHE_HOME", "cache"),
            ("XDG_DATA_HOME", "data"),
        ] {
            command.env(name, self.folder.join(part));
        }
        command
    }

    fn timber(&self, arguments: &[&str]) -> Command {
        let mut command = self.sealed(Command::new(self.program));
        command.args(arguments);
        command
    }

    /// `text` of timber's, with this home's path as the file writes it.
    fn as_written(&self, text: &str) -> String {
        text.replace(self.folder.to_str().expect("a path in UTF-8"), HOME)
    }

    /// The file of a new plain SSH key called `name`, with no passphrase.
    fn key(&self, name: &str) -> PathBuf {
        let file = self.folder.join("keys").join(name);
        let mut makes = self.sealed(Command::new("ssh-keygen"));
        makes.args(["-q", "-t", "ed25519", "-N", "", "-C", name, "-f"]);
        makes.arg(&file);
        let (exit, printed) = output(makes);
        assert_eq!(exit, Some(0), "ssh-keygen: {printed}");
        file
    }
}

/// One way to ask timber.
trait Asks {
    /// What timber printed to `asked`, after the member of a case that says how
    /// it did: the command's exit code, or the socket's greeting.
    fn ask(&mut self, asked: &Asked) -> ((&'static str, Value), String);
}

/// What is asked.
enum Asked {
    Ledger,
    SigningKey,
    Head(StoreHead),
    /// The versions of a repository, for which timber has no command.
    Versions,
}

/// Each answer of timber in `home`, of the state `state`, asked by `asks`, which
/// a case names `by`.
fn answers(state: State, by: &str, home: &Home, asks: &mut dyn Asks) -> Vec<Value> {
    let mut asked = match state {
        State::Ledger => vec![
            ("head", "ok", Asked::Head(head(1))),
            ("head", "ok-after-the-last", Asked::Head(head(2))),
            // A head that says nothing of the last one.
            ("head", "refused-with-a-last", Asked::Head(alone(head(3)))),
            ("head", "refused-with-no-last", Asked::Head(empty())),
            ("ledger", "ok", Asked::Ledger),
            ("signing-key", "ok", Asked::SigningKey),
        ],
        State::NoLedger | State::Unreadable => {
            let answer = match state {
                State::NoLedger => "absent",
                _ => "unreadable",
            };
            vec![
                ("head", answer, Asked::Head(head(1))),
                ("ledger", answer, Asked::Ledger),
                ("signing-key", answer, Asked::SigningKey),
            ]
        }
    };
    if by == "socket" {
        // No home publishes anything, so timber holds no version in any.
        asked.push(("versions", "absent", Asked::Versions));
    }
    let cases = asked.into_iter().map(|(name, answer, asked)| {
        let mut case = json!({"by": by, "asked": name, "answer": answer});
        let (how, printed) = asks.ask(&asked);
        let case_of = case.as_object_mut().expect("a case");
        case_of.insert(how.0.to_owned(), how.1);
        case_of.insert("printed".to_owned(), json!(home.as_written(&printed)));
        case
    });
    cases.collect()
}

/// The head of the first `size` events of a store of Rollway's, as Rollway
/// gives it where the ledger holds the head one event before.
fn head(size: u64) -> StoreHead {
    let events = (1..=size).map(|number| Event {
        number,
        parent: number - 1,
        name: "v1.Example".to_owned(),
        args: json!({"number": number}),
        client: "client".to_owned(),
        session: "session".to_owned(),
    });
    let mut events: Vec<Event> = events.collect();
    let roots = chain_of(&Document {
        store: "local".to_owned(),
        class: "rollway".to_owned(),
        events: events.clone(),
        heads: Vec::new(),
        before: Vec::new(),
        consistency: Vec::new(),
        included: Vec::new(),
    })
    .roots;
    // The one subtree before the second event is the first event's leaf.
    let before = match size {
        2 => vec![roots[&1]],
        _ => Vec::new(),
    };
    events.drain(..before.len());
    StoreHead {
        store: "rollway".to_owned(),
        drive: "local".to_owned(),
        size,
        root: STANDARD.encode(roots[&size].0),
        before,
        events,
    }
}

/// `head` with none of its events.
fn alone(head: StoreHead) -> StoreHead {
    StoreHead {
        events: Vec::new(),
        ..head
    }
}

/// A head of no event, of a store that the ledger holds no head of.
fn empty() -> StoreHead {
    StoreHead {
        drive: "another".to_owned(),
        size: 0,
        ..alone(head(1))
    }
}

/// timber's command, run for each ask.
struct ByCommand<'a>(&'a Home<'a>);

impl Asks for ByCommand<'_> {
    fn ask(&mut self, asked: &Asked) -> ((&'static str, Value), String) {
        let (arguments, given) = match asked {
            Asked::Ledger => (["ledger", "entries", "--json"], String::new()),
            Asked::SigningKey => (["keys", "signing", "--json"], String::new()),
            Asked::Head(head) => (["ledger", "head", "--json"], json!(head).to_string()),
            Asked::Versions => panic!("no command of timber's prints a repository's versions"),
        };
        let mut command = self.0.timber(&arguments);
        command.stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut child = command.spawn().expect("timber runs");
        let mut input = child.stdin.take().expect("its input");
        // One that reads no input can end before it.
        let _ = input.write_all(given.as_bytes());
        drop(input);
        let ended = child.wait_with_output().expect("timber ends");
        let printed = String::from_utf8(ended.stdout).expect("UTF-8");
        (("exit", json!(ended.status.code())), printed)
    }
}

/// timber's serving process, ended with this.
struct BySocket {
    process: Child,
    socket: PathBuf,
}

impl BySocket {
    fn new(home: &Home) -> BySocket {
        let mut serve = home.timber(&["serve"]);
        serve.stdin(Stdio::null()).stdout(Stdio::inherit());
        let mut serves = BySocket {
            process: serve.spawn().expect("timber serve runs"),
            socket: home.folder.join("state/timber/drive-store.sock"),
        };
        let started = Instant::now();
        while UnixStream::connect(&serves.socket).is_err() {
            let ended = serves.process.try_wait().expect("timber serve is there");
            assert!(
                ended.is_none() && started.elapsed() < SERVES_WITHIN,
                "timber serve does not answer, as where another runs on this computer: {ended:?}"
            );
            thread::sleep(Duration::from_millis(50));
        }
        serves
    }
}

impl Asks for BySocket {
    fn ask(&mut self, asked: &Asked) -> ((&'static str, Value), String) {
        let asked = match asked {
            Asked::Ledger => json!({"question": "ledger"}),
            Asked::SigningKey => json!({"question": "signing_key"}),
            Asked::Head(head) => json!({"store_head": head}),
            Asked::Versions => json!({
                "question": "versions",
                "drive": "local",
                "repository": {"owner": "acme", "name": "site"},
            }),
        };
        let stream = UnixStream::connect(&self.socket).expect("the socket");
        stream
            .set_read_timeout(Some(SERVES_WITHIN))
            .expect("a limit");
        let mut lines = BufReader::new(stream);
        let line = |lines: &mut BufReader<UnixStream>| {
            let mut line = String::new();
            lines.read_line(&mut line).expect("a line of timber's");
            line
        };
        let hello = line(&mut lines);
        writeln!(lines.get_mut(), "{asked}").expect("the ask is written");
        (("hello", json!(hello)), line(&mut lines))
    }
}

impl Drop for BySocket {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

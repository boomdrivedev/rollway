//! What Rollway asks of timber, the one tool that opens this computer's own
//! ledger: the ledger's entries, and the key that signs for the person here
//! (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself;
//! rollway-signs-with-the-key-that-timber-names;
//! timbers-key-store-decides-which-key-signs).
//!
//! It asks timber's serving process on its socket, and where none answers
//! there, or one of an older protocol does, timber's command, which prints
//! the same document. timber judges none of the entries, and neither does
//! this module: [`crate::ledger`] does, through weir's reader. An answer that
//! does not come, or does not read, says why and is never read as "there is
//! none" (absent-refused-and-unreadable-are-three-answers). The resident asks
//! the socket alone and starts no program, and takes an answer that a command
//! got and handed over ([`HandedOver`]).
//!
//! timber's process also says which version each channel of a repository is at
//! and which one each installation runs
//! (timber-answers-what-runs-where-and-rollways-rules-take-the-answer). That
//! is asked on the socket alone, since no command prints the answer. Which
//! channels and installations a component has at all, its command says, asked in
//! the repository's clone.
//!
//! It also gives timber the head of Rollway's store, in the same two ways,
//! which timber checks, signs and writes into that ledger
//! ([`crate::heads`]).

use std::io::{self, BufReader, Read, Write as _};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use weir_bounded::{Halt, Stopped, TRY_FOR};
use weir_resident::children::{Call, Ended, Run};
use weir_tree::{Event, TreeHash};

use crate::programs::Programs;

/// The program.
const TIMBER: &str = "timber";

/// The socket of timber's serving process, under the folder of the tools'
/// state.
const SOCKET: &str = "timber/drive-store.sock";

/// The first protocol of the socket whose answers have the form that this
/// build reads, to the two questions and to a store's head.
const PROTOCOL: u64 = 15;

/// The command that says which channels and installations a component has, as a
/// person writes it.
const STATUS: &str = "timber status";

/// The command that takes a store's head, as a person writes it.
const HEAD: &str = "timber ledger head";

/// The version of the document that this build reads. A field can be added
/// within it, and none is taken away. The document is timber's one answer
/// form: `answer`, `"ok"`, with its `value`, or `error`, whose `kind` says
/// which of timber's three it is and whose `message` says why
/// (every-tool-prints-an-error-in-one-json-form).
const VERSION: u64 = 1;

/// How long the socket has for its whole answer, before the command is asked.
const SOCKET_FOR: Duration = Duration::from_secs(5);

/// How long timber's process has for its whole answer on a repository's versions.
/// It can read for longer the first time, and a list is not worth that wait.
const VERSIONS_FOR: Duration = Duration::from_secs(10);

/// What is asked there, in the words of a call that was stopped.
const VERSIONS: &str = "the question which versions timber knows of";

/// How often a wait for the socket's answer looks at its caller's halt.
const LOOKS_AT_THE_HALT: Duration = Duration::from_millis(100);

/// Why timber gave no answer to a caller that starts no program.
const NOT_ON_SOCKET: &str = "timber's process on this computer gave no answer on its socket";

/// Why it gave none where its process took the connection and said nothing.
const SILENT: &str =
    "timber's process on this computer took the connection on its socket and gave no answer";

/// How long timber has to take a head, by each way: it can wait half a minute
/// for its ledger while another process holds it.
const TAKES_FOR: Duration = Duration::from_secs(60);

/// The remote, in the words of a call that was stopped.
const HOST: &str = "this computer";

/// What Rollway asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Question {
    /// Every entry of the computer's own ledger, from the first.
    Ledger,
    /// The key that signs for the person.
    SigningKey,
}

impl Question {
    /// The question's word on the socket.
    fn word(self) -> &'static str {
        match self {
            Question::Ledger => "ledger",
            Question::SigningKey => "signing_key",
        }
    }

    /// The arguments of the command that answers it.
    fn arguments(self) -> [&'static str; 3] {
        match self {
            Question::Ledger => ["ledger", "entries", "--json"],
            Question::SigningKey => ["keys", "signing", "--json"],
        }
    }

    /// The command, as a person writes it.
    fn command(self) -> &'static str {
        match self {
            Question::Ledger => "timber ledger entries",
            Question::SigningKey => "timber keys signing",
        }
    }
}

/// timber's answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// What was asked for.
    Given(Value),
    /// The computer has no ledger, or no key that signs, in timber's words.
    Absent(String),
    /// timber did not answer, refused, or could not read it, with why. There
    /// may be one.
    Unread(String),
}

impl Answer {
    /// Whether timber's process took the connection of a caller that starts no
    /// program, and said nothing.
    pub fn is_silence(&self) -> bool {
        matches!(self, Answer::Unread(why) if why == SILENT)
    }
}

/// The seam through which a command asks timber.
pub trait Ask: Send + Sync {
    /// timber's answer to `question`.
    fn ask(&self, question: Question) -> Answer;

    /// What timber's process knows of the versions of `repository`,
    /// `<owner>/<name>`, in `drive`. It is asked on its socket alone, since no
    /// command prints this answer.
    fn versions(&self, _drive: &str, _repository: &str) -> Answer {
        Answer::Unread(NO_VERSIONS.to_owned())
    }

    /// The channels and the installations that `component` has by the landed
    /// policy of the repository whose clone is `folder`, in `drive`. Each timber
    /// says it for itself, so that one that wraps another never answers that
    /// nobody was asked.
    fn declared(&self, drive: &str, folder: &Path, component: &str) -> Answer;
}

/// What a timber says of versions that is not asked for any.
const NO_VERSIONS: &str = "timber was not asked for its versions here";

/// timber as one answer that another process got from it: the answer to
/// [`Question::Ledger`], whose entries are judged here from the first as if
/// timber had given them here
/// (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself).
pub struct HandedOver(pub Answer);

impl Ask for HandedOver {
    fn ask(&self, question: Question) -> Answer {
        match question {
            Question::Ledger => self.0.clone(),
            Question::SigningKey => {
                Answer::Unread("the answer that was handed over names no key that signs".to_owned())
            }
        }
    }

    fn versions(&self, _: &str, _: &str) -> Answer {
        Answer::Unread("the ledger that was handed over says nothing of versions".to_owned())
    }

    fn declared(&self, _: &str, _: &Path, _: &str) -> Answer {
        Answer::Unread("the ledger that was handed over says nothing of a policy".to_owned())
    }
}

/// A head of Rollway's store that timber's ledger holds.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct HeldHead {
    /// How many of the store's events it covers.
    pub size: u64,
    /// The root of the store's tree there, in base64.
    pub root: String,
}

/// The head of Rollway's store as timber takes it, with no signature: timber
/// signs it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StoreHead {
    pub store: String,
    pub drive: String,
    pub size: u64,
    /// The root of the store's tree, in base64.
    pub root: String,
    /// The edge of the tree at the last head that the ledger holds, and each
    /// event since; both empty for the store's first head.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub before: Vec<TreeHash>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<Event>,
}

/// timber's answer to a head.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Taken {
    /// The ledger holds it.
    Held,
    /// The computer has no ledger to hold it.
    NoLedger,
    /// timber does not take it, with why, and the store's last head in the
    /// ledger, from which one goes on.
    Refused { why: String, last: Option<HeldHead> },
    /// timber did not answer, or could not read its ledger, with why.
    Unread(String),
}

/// The seam through which the store's head is given to timber.
pub trait Give: Send + Sync {
    /// timber's answer to `head`.
    fn give(&self, head: &StoreHead) -> Taken;
}

/// timber on this computer.
pub struct OnHost {
    /// The socket of its serving process, or none where the folder of the
    /// tools' state is unknown.
    socket: Option<PathBuf>,
    /// What runs its command where the socket gives no answer, or none for a
    /// caller that starts no program.
    run: Option<Box<dyn Run>>,
    /// Ends the wait on the socket.
    halt: Halt,
}

impl OnHost {
    /// timber beside Rollway's state folder `state`: its socket lies in the
    /// folder that holds the state of each tool.
    pub fn beside(state: Option<&Path>) -> OnHost {
        let run = Programs::new(state.map(Path::to_path_buf));
        OnHost::at(socket_beside(state), Box::new(run))
    }

    /// timber's process alone, asked on its socket beside the state folder
    /// `state`: it starts no program, and its wait ends at `halt`.
    pub fn socket_alone(state: Option<&Path>, halt: &Halt) -> OnHost {
        OnHost {
            socket: socket_beside(state),
            run: None,
            halt: halt.clone(),
        }
    }

    /// timber whose process serves on `socket` and whose command `run` runs.
    fn at(socket: Option<PathBuf>, run: Box<dyn Run>) -> OnHost {
        OnHost {
            socket,
            run: Some(run),
            halt: Halt::default(),
        }
    }

    /// What timber's process answers to the line `asked` within `within`.
    fn on_socket(&self, asked: &Value, within: Duration) -> Result<Value, NoLine> {
        let socket = self.socket.as_deref().ok_or(NoLine::NotThere)?;
        on_socket(socket, asked, within, &self.halt)
    }

    /// Why the socket alone, which gave `line`, gave no answer to what a person
    /// asks by `what`.
    fn not_on_socket(&self, what: &str, line: &Result<Value, NoLine>) -> String {
        if self.halt.halted() {
            return weir_bounded::halted(what, HOST);
        }
        match line {
            Err(NoLine::Silent) => SILENT.to_owned(),
            Ok(_) | Err(NoLine::NotThere) => NOT_ON_SOCKET.to_owned(),
        }
    }
}

/// The socket of timber's process beside Rollway's state folder `state`.
fn socket_beside(state: Option<&Path>) -> Option<PathBuf> {
    Some(state?.parent()?.join(SOCKET))
}

impl Ask for OnHost {
    fn ask(&self, question: Question) -> Answer {
        let asked = json!({"question": question.word()});
        let line = self.on_socket(&asked, SOCKET_FOR);
        let answer = line.as_ref().ok().and_then(read);
        answer.unwrap_or_else(|| match &self.run {
            Some(run) => by_command(&**run, question),
            None => Answer::Unread(self.not_on_socket(question.command(), &line)),
        })
    }

    /// It starts no program, also where it has one to run.
    fn versions(&self, drive: &str, repository: &str) -> Answer {
        let (owner, name) = repository.split_once('/').unwrap_or(("", repository));
        let asked = json!({
            "question": "versions",
            "drive": drive,
            "repository": {"owner": owner, "name": name},
        });
        let line = self.on_socket(&asked, VERSIONS_FOR);
        let answer = line.as_ref().ok().and_then(read_unversioned);
        answer.unwrap_or_else(|| Answer::Unread(self.not_on_socket(VERSIONS, &line)))
    }

    /// Its command alone says this, by the folder that it runs in.
    fn declared(&self, drive: &str, folder: &Path, component: &str) -> Answer {
        let Some(run) = &self.run else {
            return Answer::Unread(format!(
                "`{STATUS}` is not run here, and it alone says what a repository declares"
            ));
        };
        let asked = [
            "status",
            "--json",
            "--component",
            component,
            "--drive",
            drive,
        ];
        let mut command = timber(&asked);
        command.current_dir(folder);
        by(&**run, STATUS, command, read_unversioned)
    }
}

impl Give for OnHost {
    /// The same head given twice is one entry of the ledger, so the command
    /// takes it where the socket's answer did not come.
    fn give(&self, head: &StoreHead) -> Taken {
        let asked = json!({"store_head": head});
        let line = self.on_socket(&asked, TAKES_FOR);
        let answer = line.as_ref().ok().and_then(taken);
        answer.unwrap_or_else(|| match &self.run {
            Some(run) => given_to_command(&**run, head),
            None => Taken::Unread(self.not_on_socket(HEAD, &line)),
        })
    }
}

/// timber's command, run by `run`, given `head` on its standard input.
fn given_to_command(run: &dyn Run, head: &StoreHead) -> Taken {
    let input = serde_json::to_vec(head).expect("a head's JSON is always written");
    let ended = ended(
        run,
        HEAD,
        timber(&["ledger", "head", "--json"]),
        input,
        TAKES_FOR,
    );
    let ended = match ended {
        Ok(ended) => ended,
        Err(why) => return Taken::Unread(why),
    };
    let answer = serde_json::from_slice(&ended.stdout).ok();
    let answer = answer.as_ref().and_then(taken);
    answer.unwrap_or_else(|| Taken::Unread(no_answer(HEAD, &ended)))
}

/// A connection each of whose reads ends by one moment, or at its halt.
struct Until {
    stream: UnixStream,
    ends: Instant,
    halt: Halt,
}

impl Read for Until {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        loop {
            let left = self.ends.saturating_duration_since(Instant::now());
            if left.is_zero() || self.halt.halted() {
                return Err(io::ErrorKind::TimedOut.into());
            }
            let look = left.min(LOOKS_AT_THE_HALT);
            match self.stream.set_read_timeout(Some(look)) {
                // macOS sets none on a connection that the other end closed. What
                // it wrote before is still there, and no read waits for more.
                Err(error) if error.kind() == io::ErrorKind::InvalidInput => {}
                set => set?,
            }
            match self.stream.read(into) {
                Err(error)
                    if [io::ErrorKind::WouldBlock, io::ErrorKind::TimedOut]
                        .contains(&error.kind()) => {}
                read => return read,
            }
        }
    }
}

/// Why no line came from a socket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NoLine {
    /// Nothing listens there that speaks [`PROTOCOL`].
    NotThere,
    /// What listens there took the connection, and it or the halt ended it, or
    /// its time passed, before the line came.
    Silent,
}

/// What the process that serves on `socket` answers to the line `asked`
/// within `within`, its greeting counted in, or why no line came.
fn on_socket(socket: &Path, asked: &Value, within: Duration, halt: &Halt) -> Result<Value, NoLine> {
    let started = Instant::now();
    let stream = UnixStream::connect(socket).map_err(|_| NoLine::NotThere)?;
    let silent = |_: io::Error| NoLine::Silent;
    stream.set_write_timeout(Some(within)).map_err(silent)?;
    let ends = started + within.min(SOCKET_FOR);
    let halt = halt.clone();
    let mut lines = BufReader::new(Until { stream, ends, halt });
    let hello = line(&mut lines).ok_or(NoLine::Silent)?;
    let protocol = hello["protocol"].as_u64();
    if hello["hello"] != TIMBER || protocol.is_none_or(|protocol| protocol < PROTOCOL) {
        return Err(NoLine::NotThere);
    }
    writeln!(lines.get_mut().stream, "{asked}").map_err(silent)?;
    lines.get_mut().ends = started + within;
    line(&mut lines).ok_or(NoLine::Silent)
}

/// The next line of `lines` as JSON; none where it did not come whole or is
/// none.
fn line(lines: &mut impl io::BufRead) -> Option<Value> {
    let mut line = Vec::new();
    lines.read_until(b'\n', &mut line).ok()?;
    if line.last() != Some(&b'\n') {
        return None;
    }
    serde_json::from_slice(&line).ok()
}

/// The answer of timber's command, run by `run`.
fn by_command(run: &dyn Run, question: Question) -> Answer {
    by(run, question.command(), timber(&question.arguments()), read)
}

/// The answer of `command`, which a person writes as `what` and `run` runs, as
/// `read` reads its document.
fn by(run: &dyn Run, what: &str, command: Command, read: fn(&Value) -> Option<Answer>) -> Answer {
    let ended = match ended(run, what, command, Vec::new(), TRY_FOR) {
        Ok(ended) => ended,
        Err(why) => return Answer::Unread(why),
    };
    let answer = serde_json::from_slice(&ended.stdout).ok();
    let answer = answer.as_ref().and_then(read);
    answer.unwrap_or_else(|| Answer::Unread(no_answer(what, &ended)))
}

/// timber's command of `arguments`.
fn timber(arguments: &[&str]) -> Command {
    let mut command = Command::new(TIMBER);
    command.args(arguments);
    command
}

/// How timber's `command`, which a person writes as `what`, ended within
/// `within`, given `input`; or why it did not run to its end.
fn ended(
    run: &dyn Run,
    what: &str,
    command: Command,
    input: Vec<u8>,
    within: Duration,
) -> Result<Ended, String> {
    let mut call = Call::new(what, command, within);
    if !input.is_empty() {
        call = call.with_input(input);
    }
    let ended = run.output(call, &Halt::default()).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            "timber, which keeps it, is not on this computer's PATH: install timber".to_owned()
        } else {
            format!("{what} did not run: {error}")
        }
    })?;
    match ended.stopped {
        Some(Stopped::AtLimit) => Err(weir_bounded::stopped(what, HOST, within)),
        Some(Stopped::Halted) => Err(weir_bounded::halted(what, HOST)),
        None => Ok(ended),
    }
}

/// Why the command `what`, which `ended`, gave no answer that reads.
fn no_answer(what: &str, ended: &Ended) -> String {
    let errors = String::from_utf8_lossy(&ended.stderr);
    // clap's words for a command that this timber does not have.
    if ["unrecognized subcommand", "unexpected argument"]
        .iter()
        .any(|unknown| errors.contains(unknown))
    {
        return format!("this computer's timber is too old to answer `{what}`: update timber");
    }
    match plain(errors.trim()).as_str() {
        "" => format!("`{what}` gave no answer that Rollway reads"),
        said => format!("`{what}` gave no answer that Rollway reads: {said}"),
    }
}

/// `text` as one line that a terminal shows as it is: each end of a line and
/// tab a space, and each other character that controls a terminal or turns
/// the direction of the text as its escape. timber quotes what an entry of
/// the ledger, a file or another program says, and nothing proves those words.
pub fn plain(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\n' | '\r' | '\t' | '\u{2028}' | '\u{2029}' => plain.push(' '),
            '\u{61c}'
            | '\u{200e}'
            | '\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2066}'..='\u{2069}' => plain.extend(c.escape_default()),
            c if c.is_control() => plain.extend(c.escape_default()),
            c => plain.push(c),
        }
    }
    plain
}

/// A document of timber's, by its one answer form.
enum Form<'a> {
    Given(&'a Value),
    /// An error of the kind `kind`, with timber's words.
    Not {
        kind: &'a str,
        words: String,
    },
    /// A document of another version, with what the person does.
    OtherVersion(String),
}

/// The form of `document`, or none where it is no answer of timber's. Only
/// what it says decides, and no exit code does.
fn form(document: &Value) -> Option<Form<'_>> {
    let version = document["version"].as_u64()?;
    if version != VERSION {
        return Some(Form::OtherVersion(format!(
            "this computer's timber answers in version {version} of its form, and this Rollway reads version {VERSION}: update Rollway"
        )));
    }
    unversioned(document)
}

/// The form of `document` whatever version of it timber names, or none where
/// it is no answer of timber's.
fn unversioned(document: &Value) -> Option<Form<'_>> {
    if let Some(error) = document.get("error") {
        return Some(Form::Not {
            kind: error["kind"].as_str()?,
            words: one_line(error["message"].as_str()?),
        });
    }
    if document["answer"] != "ok" {
        return None;
    }
    document.get("value").map(Form::Given)
}

/// timber's words as one line: its own reason, and after a colon the words of
/// the source that it asked, which it gives from the second line on.
fn one_line(words: &str) -> String {
    plain(&words.trim_end().replacen('\n', ": ", 1))
}

/// The answer that `document` holds, or none where it is no answer of
/// timber's. A kind that this build does not know is no absence.
fn read(document: &Value) -> Option<Answer> {
    form(document).map(answer_of)
}

/// The answer on a repository's versions, or on what it declares, that
/// `document` holds, or none where it is no answer of timber's. These two name no
/// version of their form.
fn read_unversioned(document: &Value) -> Option<Answer> {
    unversioned(document).map(answer_of)
}

fn answer_of(form: Form<'_>) -> Answer {
    match form {
        Form::Given(value) => Answer::Given(value.clone()),
        Form::Not {
            kind: "absent",
            words,
        } => Answer::Absent(words),
        Form::Not { words, .. } | Form::OtherVersion(words) => Answer::Unread(words),
    }
}

/// The answer to a head that `document` holds, or none where it is no answer
/// of timber's. Beside its `error`, timber gives a `warning` that says for the
/// person why the head is not in the ledger, and as `last` the ledger's newest
/// head of the store, where it holds one.
fn taken(document: &Value) -> Option<Taken> {
    let (kind, words) = match form(document)? {
        Form::Given(_) => return Some(Taken::Held),
        Form::OtherVersion(why) => return Some(Taken::Unread(why)),
        Form::Not { kind, words } => (kind, words),
    };
    let why = document["warning"].as_str().map_or(words, plain);
    Some(match kind {
        "absent" => Taken::NoLedger,
        "refused" => Taken::Refused {
            why,
            last: HeldHead::deserialize(&document["last"]).ok(),
        },
        _ => Taken::Unread(why),
    })
}

/// Whether `why`, timber's words on a head that it did not take, say that this
/// computer has no key of its own in the ledger. timber gives this refusal no
/// code, so it is known by its words, and words that are not known say no.
pub fn has_no_own_key(why: &str) -> bool {
    [
        "stands for no machine of the domain",
        "has no key to sign it",
    ]
    .iter()
    .any(|phrase| why.contains(phrase))
}

/// The key that signs for the person on this computer, as timber names it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SigningKey {
    /// The person's name for it.
    pub name: String,
    /// The private key file, which `ssh-keygen` signs with.
    pub file: PathBuf,
    /// The key's OpenSSH line.
    pub key: String,
    /// The program that gives the key's passphrase, where the person named one
    /// to timber.
    #[serde(default)]
    pub askpass: Option<PathBuf>,
}

/// The key that `timber` names, or why it names none. The words of timber's
/// `absent` say what the person does.
pub fn signing_key(timber: &dyn Ask) -> Result<SigningKey, String> {
    match timber.ask(Question::SigningKey) {
        Answer::Given(value) => serde_json::from_value(value)
            .map_err(|error| format!("timber's answer on which key signs does not read: {error}")),
        Answer::Absent(why) => Err(format!(
            "timber names no key that signs for you on this computer: {why}"
        )),
        Answer::Unread(why) => Err(format!(
            "which key signs for you on this computer is not known: {why}"
        )),
    }
}

/// timber as a test scripts it.
#[cfg(test)]
pub(crate) mod script {
    use std::collections::BTreeMap;
    use std::os::unix::net::UnixListener;
    use std::sync::{Arc, Mutex};

    use super::*;
    use crate::sign::PublicKey;

    /// Its answer to each question, which a test changes, and what it was
    /// asked for.
    #[derive(Clone)]
    pub(crate) struct Script(Arc<Mutex<Says>>);

    struct Says {
        ledger: Answer,
        key: Answer,
        versions: Answer,
        /// What the repository of each clone declares, by the clone's folder.
        declared: BTreeMap<PathBuf, Answer>,
        /// How often it was asked for the ledger.
        asked: usize,
        /// The repository of each ask for versions.
        asked_versions: Vec<String>,
        /// The folder and the component of each ask for what is declared.
        asked_declared: Vec<(PathBuf, String)>,
    }

    impl Default for Script {
        /// A computer with no ledger and no key, where no process of timber's
        /// serves.
        fn default() -> Script {
            let none = || {
                Answer::Absent("there is none; name yours with timber init --key <file>".to_owned())
            };
            Script(Arc::new(Mutex::new(Says {
                ledger: none(),
                key: none(),
                versions: Answer::Unread(NOT_ON_SOCKET.to_owned()),
                declared: BTreeMap::new(),
                asked: 0,
                asked_versions: Vec::new(),
                asked_declared: Vec::new(),
            })))
        }
    }

    impl Script {
        /// Answers with `answer` when asked for the ledger.
        pub(crate) fn ledger(&self, answer: Answer) {
            self.0.lock().unwrap().ledger = answer;
        }

        /// Answers with `answer` when asked for a repository's versions.
        pub(crate) fn gives_versions(&self, answer: Answer) {
            self.0.lock().unwrap().versions = answer;
        }

        /// The repository of each ask for versions so far.
        pub(crate) fn asked_versions(&self) -> Vec<String> {
            self.0.lock().unwrap().asked_versions.clone()
        }

        /// Answers with `answer` when asked what the clone `folder` declares.
        pub(crate) fn declares(&self, folder: &Path, answer: Answer) {
            let mut held = self.0.lock().unwrap();
            held.declared.insert(folder.to_path_buf(), answer);
        }

        /// The folder and the component of each ask for what is declared so far.
        pub(crate) fn asked_declared(&self) -> Vec<(PathBuf, String)> {
            self.0.lock().unwrap().asked_declared.clone()
        }

        /// Names the key in `file`, whose public half is `key`.
        pub(crate) fn names(&self, file: &Path, key: &PublicKey) {
            self.names_with(file, key, None);
        }

        /// The same as [`Script::names`], with the program `askpass` for the
        /// key's passphrase, which timber leaves out where there is none.
        pub(crate) fn names_with(&self, file: &Path, key: &PublicKey, askpass: Option<&Path>) {
            let mut value = json!({
                "name": "the test's key",
                "file": file,
                "touch": false,
                "key": key.to_openssh().unwrap(),
                "fingerprint": crate::sign::fingerprint(key),
            });
            if let Some(askpass) = askpass {
                value["askpass"] = json!(askpass);
            }
            self.0.lock().unwrap().key = Answer::Given(value);
        }

        /// How often it was asked for the ledger.
        pub(crate) fn asked(&self) -> usize {
            self.0.lock().unwrap().asked
        }
    }

    impl Ask for Script {
        fn ask(&self, question: Question) -> Answer {
            let mut held = self.0.lock().unwrap();
            match question {
                Question::Ledger => {
                    held.asked += 1;
                    held.ledger.clone()
                }
                Question::SigningKey => held.key.clone(),
            }
        }

        fn versions(&self, _: &str, repository: &str) -> Answer {
            let mut held = self.0.lock().unwrap();
            held.asked_versions.push(repository.to_owned());
            held.versions.clone()
        }

        fn declared(&self, _: &str, folder: &Path, component: &str) -> Answer {
            let mut held = self.0.lock().unwrap();
            let asked = (folder.to_path_buf(), component.to_owned());
            held.asked_declared.push(asked);
            let answer = held.declared.get(folder).cloned();
            answer.unwrap_or_else(|| Answer::Unread("the repository has no policy".to_owned()))
        }
    }

    /// timber's process on a socket of its own, which takes each connection and says
    /// nothing.
    pub(crate) struct Silent {
        folder: tempfile::TempDir,
        listener: UnixListener,
        /// Each connection that it took, which stands as long as this.
        taken: Vec<UnixStream>,
    }

    impl Silent {
        pub(crate) fn new() -> Silent {
            // A short path, which a socket needs.
            let folder = tempfile::tempdir().unwrap();
            let socket = folder.path().join(SOCKET);
            std::fs::create_dir_all(socket.parent().unwrap()).unwrap();
            let listener = UnixListener::bind(&socket).unwrap();
            listener.set_nonblocking(true).unwrap();
            Silent {
                folder,
                listener,
                taken: Vec::new(),
            }
        }

        /// Rollway's state folder beside its socket.
        pub(crate) fn state(&self) -> PathBuf {
            self.folder.path().join("rollway")
        }

        /// Whether a call came.
        pub(crate) fn is_called(&mut self) -> bool {
            self.calls() > 0
        }

        /// How many calls came.
        pub(crate) fn calls(&mut self) -> usize {
            while let Ok((stream, _)) = self.listener.accept() {
                self.taken.push(stream);
            }
            self.taken.len()
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::BufRead as _;
    use std::os::unix::net::UnixListener;
    use std::os::unix::process::ExitStatusExt as _;
    use std::process::ExitStatus;
    use std::thread;

    use super::*;

    /// A child call that answers each call with one exit, output and errors,
    /// or finds no program.
    struct Says(Option<(i32, &'static str, &'static str)>);

    impl Run for Says {
        fn output(&self, call: Call, _: &Halt) -> io::Result<Ended> {
            assert_eq!(call.command().get_program(), TIMBER);
            let (exit, stdout, stderr) = self.0.ok_or(io::ErrorKind::NotFound)?;
            Ok(Ended {
                status: Some(ExitStatus::from_raw(exit << 8)),
                stdout: stdout.into(),
                stderr: stderr.into(),
                stopped: None,
                stdout_cut: false,
                stderr_cut: false,
            })
        }
    }

    const NONE: &str =
        r#"{"version":1,"error":{"kind":"absent","message":"it has none","next":[]}}"#;

    /// A command that ends with no answer that reads: why there is none, and
    /// never that there is no ledger, whatever its exit code says.
    #[test]
    fn each_end_of_the_command_with_no_answer() {
        const NO_ANSWER: &str = "`timber ledger entries` gave no answer that Rollway reads";
        let cases = [
            (
                Some((0, r#"{"version":2,"answer":"ok","value":{}}"#, "")),
                "this computer's timber answers in version 2 of its form, and this Rollway reads version 1: update Rollway",
            ),
            (
                Some((2, "", "error: unrecognized subcommand 'entries'\n")),
                "this computer's timber is too old to answer `timber ledger entries`: update timber",
            ),
            (
                Some((1, "{\"version\":1,", "it broke\n")),
                "`timber ledger entries` gave no answer that Rollway reads: it broke",
            ),
            (Some((4, "", "")), NO_ANSWER),
            (Some((0, r#"{"version":1,"answer":"ok"}"#, "")), NO_ANSWER),
            (
                Some((4, r#"{"version":1,"error":{"kind":"absent"}}"#, "")),
                NO_ANSWER,
            ),
            (
                Some((4, r#"{"version":1,"error":{"kind":"moved","message":"why"}}"#, "")),
                "why",
            ),
            (
                None,
                "timber, which keeps it, is not on this computer's PATH: install timber",
            ),
        ];
        for (says, why) in cases {
            let answer = by_command(&Says(says), Question::Ledger);
            assert_eq!(answer, Answer::Unread(why.to_owned()), "{says:?}");
        }
        // The document decides against an exit code that says another thing.
        let absent = by_command(&Says(Some((0, NONE, ""))), Question::Ledger);
        assert_eq!(absent, Answer::Absent("it has none".to_owned()));
    }

    /// timber's words reach a terminal as one line that controls nothing,
    /// whether they come in its document or as the command's errors.
    #[test]
    fn timbers_words_control_no_terminal() {
        for (kind, is_absent) in [("absent", true), ("unreadable", false)] {
            let message = "entry\u{1b}[2J 2\na\nb\u{202e}c\u{7}";
            let document = json!({"version": 1, "error": {"kind": kind, "message": message}});
            let words = r"entry\u{1b}[2J 2: a b\u{202e}c\u{7}".to_owned();
            let expected = match is_absent {
                true => Answer::Absent(words),
                false => Answer::Unread(words),
            };
            assert_eq!(read(&document), Some(expected));
        }
        let error = json!({"kind": "refused", "message": "no"});
        let refused = json!({"version": 1, "error": error, "warning": "not in it: \u{1b}no"});
        let why = r"not in it: \u{1b}no".to_owned();
        assert_eq!(taken(&refused), Some(Taken::Refused { why, last: None }));

        let errors = Says(Some((1, "", "it broke\u{1b}[31m\nat once\n")));
        let Answer::Unread(why) = by_command(&errors, Question::Ledger) else {
            panic!("a command that broke gave an answer");
        };
        assert!(why.ends_with(r"it broke\u{1b}[31m at once"), "{why}");
    }

    /// What timber's own program printed, which the task
    /// `command:timber-answers` writes and no hand does.
    #[derive(Deserialize)]
    struct Printed {
        cases: Vec<Case>,
    }

    #[derive(Deserialize)]
    struct Case {
        by: String,
        asked: String,
        answer: String,
        /// The greeting before an answer on the socket.
        hello: Option<String>,
        /// The exit code of the command.
        exit: Option<i32>,
        printed: String,
    }

    impl Case {
        /// timber on a computer where it answers as it did then: its process
        /// on the socket with no program on the `PATH`, or its command with no
        /// process. `then` asks it.
        fn timber<T>(&self, then: impl FnOnce(&OnHost) -> T) -> T {
            let printed = self.printed.clone();
            let Some(hello) = self.hello.clone() else {
                let exit = self.exit.expect("a command's exit code");
                return then(&OnHost::at(
                    None,
                    Box::new(Says(Some((exit, printed.leak(), "")))),
                ));
            };
            let folder = tempfile::tempdir().unwrap();
            let socket = folder.path().join("s");
            let listener = UnixListener::bind(&socket).unwrap();
            let serves = thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                stream.write_all(hello.as_bytes()).unwrap();
                let mut asked = String::new();
                let _ = BufReader::new(&stream).read_line(&mut asked);
                let _ = stream.write_all(printed.as_bytes());
            });
            let answered = then(&OnHost::at(Some(socket), Box::new(Says(None))));
            serves.join().unwrap();
            answered
        }

        /// That Rollway reads the answer of `timber` as what it is.
        fn is_read(&self, timber: &OnHost) {
            let name = format!("{}: {}: {}", self.by, self.asked, self.answer);
            match self.asked.as_str() {
                "ledger" => {
                    is_of_the_ledger(&self.answer, timber.ask(Question::Ledger), &name);
                }
                "signing-key" => is_of_the_key(&self.answer, signing_key(timber), &name),
                "head" => is_of_a_head(&self.answer, timber.give(&a_head()), &name),
                "versions" => {
                    let given = timber.versions("local", "acme/site");
                    is_of_the_versions(&self.answer, given, &name);
                }
                _ => panic!("{name}"),
            }
        }
    }

    /// Each answer that timber's own program printed, by its command and on its
    /// socket, is read as what it is, and none is missing but the socket's on
    /// versions, which a file of before that question lacks.
    #[test]
    fn each_answer_that_timber_printed() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/timber/answers.json");
        let printed = std::fs::read_to_string(file).unwrap();
        let printed: Printed = serde_json::from_str(&printed).unwrap();
        for case in &printed.cases {
            case.timber(|timber| case.is_read(timber));
        }
        for by in ["command", "socket"] {
            let cases = printed.cases.iter().filter(|case| case.by == by);
            let cases = cases.filter(|case| case.asked != "versions");
            let mut read: Vec<_> = cases.map(|case| (&*case.asked, &*case.answer)).collect();
            read.sort_unstable();
            assert_eq!(
                read,
                [
                    ("head", "absent"),
                    ("head", "ok"),
                    ("head", "ok-after-the-last"),
                    ("head", "refused-with-a-last"),
                    ("head", "refused-with-no-last"),
                    ("head", "unreadable"),
                    ("ledger", "absent"),
                    ("ledger", "ok"),
                    ("ledger", "unreadable"),
                    ("signing-key", "absent"),
                    ("signing-key", "ok"),
                    ("signing-key", "unreadable"),
                ],
                "{by}"
            );
        }
    }

    /// The ledger of the examples holds the owner's key, the machine's and
    /// two heads of Rollway's store, and Rollway counts by it.
    fn is_of_the_ledger(answer: &str, given: Answer, name: &str) {
        match (answer, given) {
            ("ok", given @ Answer::Given(_)) => {
                let sizes = crate::ledger::tests::sizes_of_own_heads(given);
                assert_eq!(sizes, [1, 2], "{name}");
            }
            ("absent", Answer::Absent(why)) => {
                assert!(why.contains("timber init --key"), "{name}: {why}");
            }
            ("unreadable", Answer::Unread(why)) => is_timbers(&why, name),
            (_, given) => panic!("{name}: {given:?}"),
        }
    }

    fn is_of_the_versions(answer: &str, given: Answer, name: &str) {
        match (answer, given) {
            ("absent", Answer::Absent(why)) => is_timbers(&why, name),
            (_, given) => panic!("{name}: {given:?}"),
        }
    }

    fn is_of_the_key(answer: &str, key: Result<SigningKey, String>, name: &str) {
        match (answer, key) {
            ("ok", Ok(key)) => {
                assert_eq!(key.name, "the owner's key", "{name}");
                assert!(key.file.is_absolute(), "{name}: {key:?}");
                let public = crate::sign::PublicKey::from_openssh(&key.key);
                assert!(public.is_ok(), "{name}: {key:?}");
            }
            ("absent", Err(why)) => {
                assert!(why.starts_with("timber names no key"), "{name}: {why}");
                assert!(why.contains("timber init --key"), "{name}: {why}");
            }
            ("unreadable", Err(why)) => {
                assert!(why.contains("is not known"), "{name}: {why}");
                is_timbers(&why, name);
            }
            (_, key) => panic!("{name}: {key:?}"),
        }
    }

    fn is_of_a_head(answer: &str, taken: Taken, name: &str) {
        match (answer, taken) {
            ("ok" | "ok-after-the-last", Taken::Held) | ("absent", Taken::NoLedger) => {}
            ("refused-with-a-last", Taken::Refused { why, last }) => {
                assert!(why.contains("is not in the ledger: "), "{name}: {why}");
                assert_eq!(last.map(|last| last.size), Some(2), "{name}");
            }
            ("refused-with-no-last", Taken::Refused { why, last }) => {
                assert!(why.contains("is not in the ledger: "), "{name}: {why}");
                assert_eq!(last, None, "{name}");
            }
            ("unreadable", Taken::Unread(why)) => is_timbers(&why, name),
            (_, taken) => panic!("{name}: {taken:?}"),
        }
    }

    /// `why` is timber's own reason, and not Rollway's for an answer that did
    /// not come or did not read.
    fn is_timbers(why: &str, name: &str) {
        for ours in ["install timber", "update", "gave no answer"] {
            assert!(!why.contains(ours), "{name}: {why}");
        }
    }

    /// What answers on a socket that says `hello` and then answers the
    /// question with `answer`, with the command's own answer behind it.
    fn asked(hello: &'static str, answer: &'static str) -> Answer {
        let folder = tempfile::tempdir().unwrap();
        let socket = folder.path().join("s");
        let listener = UnixListener::bind(&socket).unwrap();
        let serves = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.write_all(hello.as_bytes()).unwrap();
            let mut question = String::new();
            let _ = BufReader::new(&stream).read_line(&mut question);
            if !question.is_empty() {
                assert_eq!(question, "{\"question\":\"ledger\"}\n");
                let _ = stream.write_all(answer.as_bytes());
            }
        });
        let timber = OnHost::at(Some(socket), Box::new(Says(Some((4, NONE, "")))));
        let answered = timber.ask(Question::Ledger);
        serves.join().unwrap();
        answered
    }

    /// timber's process at a socket of its own beside a state folder, which
    /// answers a connection by `answers`, and the folder that holds both.
    fn served(answers: impl FnOnce(UnixStream) + Send + 'static) -> (tempfile::TempDir, PathBuf) {
        let folder = tempfile::tempdir().unwrap();
        let socket = folder.path().join(SOCKET);
        std::fs::create_dir_all(socket.parent().unwrap()).unwrap();
        let listener = UnixListener::bind(&socket).unwrap();
        thread::spawn(move || answers(listener.accept().unwrap().0));
        let state = folder.path().join("rollway");
        (folder, state)
    }

    /// Asked on its socket alone, timber answers there, and where it does not,
    /// the answer is unread, so that nothing takes it for "there is none".
    #[test]
    fn socket_alone_that_answers_or_is_not_there() {
        let (_folder, state) = served(|mut stream| {
            writeln!(stream, r#"{{"hello":"timber","protocol":15}}"#).unwrap();
            let mut asked = String::new();
            BufReader::new(&stream).read_line(&mut asked).unwrap();
            writeln!(stream, r#"{{"version":1,"answer":"ok","value":7}}"#).unwrap();
        });
        let timber = OnHost::socket_alone(Some(&state), &Halt::default());
        assert_eq!(timber.ask(Question::Ledger), Answer::Given(json!(7)));

        let nowhere = tempfile::tempdir().unwrap();
        let state = nowhere.path().join("rollway");
        for state in [Some(&*state), None] {
            let timber = OnHost::socket_alone(state, &Halt::default());
            let answer = timber.ask(Question::Ledger);
            assert_eq!(answer, Answer::Unread(NOT_ON_SOCKET.to_owned()));
            let taken = timber.give(&a_head());
            assert_eq!(taken, Taken::Unread(NOT_ON_SOCKET.to_owned()));
        }
    }

    /// A process that takes the connection and says nothing has 5 seconds.
    #[test]
    fn socket_alone_that_says_nothing() {
        let (ends, ended) = std::sync::mpsc::channel::<()>();
        let (_folder, state) = served(move |stream| {
            let _ = ended.recv();
            drop(stream);
        });
        let started = Instant::now();
        let timber = OnHost::socket_alone(Some(&state), &Halt::default());
        let answer = timber.ask(Question::Ledger);
        assert!(answer.is_silence(), "{answer:?}");
        assert!(started.elapsed() >= Duration::from_secs(5));
        drop(ends);
    }

    /// The halt ends the wait for such a process, which the halt's own words
    /// show, since the end of the 5 seconds has others.
    #[test]
    fn socket_alone_until_the_halt() {
        let halt = Halt::default();
        let (ends, ended) = std::sync::mpsc::channel::<()>();
        let (_folder, state) = served({
            let halt = halt.clone();
            move |stream| {
                // The connection stands by now, so the ask waits on it.
                halt.halt();
                let _ = ended.recv();
                drop(stream);
            }
        });
        let timber = OnHost::socket_alone(Some(&state), &halt);
        let answer = timber.ask(Question::Ledger);
        let halted = weir_bounded::halted("timber ledger entries", HOST);
        assert_eq!(answer, Answer::Unread(halted));
        drop(ends);
    }

    /// A child call that fails the test where a program is started.
    struct StartsNone;

    impl Run for StartsNone {
        fn output(&self, call: Call, _: &Halt) -> io::Result<Ended> {
            panic!("a program was started: {:?}", call.command());
        }
    }

    /// timber whose process serves at the socket of `folder`, with a command that
    /// must not run, and whose wait ends at `halt`.
    fn with_a_command(folder: &Path, halt: &Halt) -> OnHost {
        OnHost {
            socket: Some(folder.join(SOCKET)),
            run: Some(Box::new(StartsNone)),
            halt: halt.clone(),
        }
    }

    /// What is read of the line `answer` of timber's process to the question for
    /// the versions of `acme/site` in the drive `local`.
    fn versions_by(answer: &'static str) -> Answer {
        let (folder, _) = served(move |mut stream| {
            writeln!(stream, r#"{{"hello":"timber","protocol":15}}"#).unwrap();
            let mut asked = String::new();
            BufReader::new(&stream).read_line(&mut asked).unwrap();
            let asked: Value = serde_json::from_str(&asked).unwrap();
            let question = json!({
                "question": "versions", "drive": "local",
                "repository": {"owner": "acme", "name": "site"},
            });
            // A question of another form gets no line, which the test then shows.
            if asked == question {
                writeln!(stream, "{answer}").unwrap();
            }
        });
        with_a_command(folder.path(), &Halt::default()).versions("local", "acme/site")
    }

    /// timber's answer on versions names no version of its form, and is read all
    /// the same. Each other line says why there is none, and starts no program.
    #[test]
    fn versions_as_the_socket_answers_them() {
        let silent = Answer::Unread(SILENT.to_owned());
        for (answer, expected) in [
            (
                r#"{"answer":"ok","value":{"drive":"local","repositories":[]}}"#,
                Answer::Given(json!({"drive": "local", "repositories": []})),
            ),
            (
                r#"{"error":{"kind":"absent","message":"it holds no acme/site","next":[]}}"#,
                Answer::Absent("it holds no acme/site".to_owned()),
            ),
            (
                r#"{"error":{"kind":"unreadable","message":"its store is\nbroken","next":[]}}"#,
                Answer::Unread("its store is: broken".to_owned()),
            ),
            ("no line of timber's", silent),
            (r#"{"value":7}"#, Answer::Unread(NOT_ON_SOCKET.to_owned())),
        ] {
            assert_eq!(versions_by(answer), expected, "{answer}");
        }
        let handed_over = HandedOver(Answer::Given(json!(7)));
        let of_it = handed_over.versions("local", "acme/site");
        assert!(matches!(&of_it, Answer::Unread(why) if why.contains("versions")));
    }

    /// Where nothing listens there is no answer, and no program is started.
    #[test]
    fn versions_where_nothing_listens() {
        let nowhere = tempfile::tempdir().unwrap();
        let timber = with_a_command(nowhere.path(), &Halt::default());
        let answer = timber.versions("local", "acme/site");
        assert_eq!(answer, Answer::Unread(NOT_ON_SOCKET.to_owned()));
    }

    /// The halt ends the wait for a process that says nothing.
    #[test]
    fn versions_until_the_halt() {
        let halt = Halt::default();
        let (ends, ended) = std::sync::mpsc::channel::<()>();
        let (folder, _) = served({
            let halt = halt.clone();
            move |stream| {
                // The connection stands by now, so the ask waits on it.
                halt.halt();
                let _ = ended.recv();
                drop(stream);
            }
        });
        let timber = with_a_command(folder.path(), &halt);
        let answer = timber.versions("local", "acme/site");
        let halted = weir_bounded::halted(VERSIONS, HOST);
        assert_eq!(answer, Answer::Unread(halted));
        drop(ends);
    }

    /// A head with one event since the last.
    fn a_head() -> StoreHead {
        StoreHead {
            store: "rollway".to_owned(),
            drive: "local".to_owned(),
            size: 3,
            root: "AA==".to_owned(),
            before: vec![TreeHash([10; 32])],
            events: vec![Event {
                number: 3,
                parent: 2,
                name: "v1.A".to_owned(),
                args: json!({}),
                client: "c".to_owned(),
                session: "s".to_owned(),
            }],
        }
    }

    /// A head goes to the socket as one line with no signature, from the
    /// protocol that takes one. An older process is asked for nothing, and the
    /// command takes the head.
    #[test]
    fn a_head_on_the_socket_then_the_command() {
        for (protocol, expected) in [(15, Taken::Held), (14, Taken::NoLedger)] {
            let folder = tempfile::tempdir().unwrap();
            let socket = folder.path().join("s");
            let listener = UnixListener::bind(&socket).unwrap();
            let serves = thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                writeln!(stream, r#"{{"hello":"timber","protocol":{protocol}}}"#).unwrap();
                let mut asked = String::new();
                let _ = BufReader::new(&stream).read_line(&mut asked);
                let _ = writeln!(stream, r#"{{"version":1,"answer":"ok","value":{{}}}}"#);
                asked
            });
            let timber = OnHost::at(Some(socket), Box::new(Says(Some((4, NONE, "")))));
            assert_eq!(timber.give(&a_head()), expected);
            let asked = serves.join().unwrap();
            if protocol == 14 {
                assert_eq!(asked, "");
                continue;
            }
            let asked: Value = serde_json::from_str(&asked).unwrap();
            let head = json!({
                "store": "rollway", "drive": "local", "size": 3, "root": "AA==",
                "before": ["0a".repeat(32)],
                "events": [{
                    "number": 3, "parent": 2, "name": "v1.A", "args": {},
                    "client": "c", "session": "s",
                }],
            });
            assert_eq!(asked, json!({"store_head": head}));
        }
    }

    /// An answer whose process closed the connection before it was read is read
    /// whole.
    #[test]
    fn an_answer_before_the_end_of_its_connection() {
        let (stream, mut timbers) = UnixStream::pair().unwrap();
        writeln!(timbers, "7").unwrap();
        drop(timbers);
        let ends = Instant::now() + SOCKET_FOR;
        let halt = Halt::default();
        let mut lines = BufReader::new(Until { stream, ends, halt });
        assert_eq!(line(&mut lines), Some(json!(7)));
        assert_eq!(line(&mut lines), None);
    }

    /// The time of a socket's answer counts from the start of the ask, so a
    /// process that is slow to greet takes none beyond it.
    #[test]
    fn the_time_of_a_socket_holds_its_greeting() {
        let folder = tempfile::tempdir().unwrap();
        let socket = folder.path().join("s");
        let listener = UnixListener::bind(&socket).unwrap();
        let serves = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            thread::sleep(Duration::from_millis(300));
            let _ = writeln!(stream, r#"{{"hello":"timber","protocol":15}}"#);
            let mut asked = String::new();
            let _ = BufReader::new(&stream).read_line(&mut asked);
            thread::sleep(Duration::from_millis(300));
            let _ = writeln!(stream, r#"{{"version":1,"answer":"ok","value":7}}"#);
        });
        let within = Duration::from_millis(500);
        let answer = on_socket(
            &socket,
            &json!({"question": "ledger"}),
            within,
            &Halt::default(),
        );
        assert_eq!(answer, Err(NoLine::Silent));
        serves.join().unwrap();
    }

    /// The serving process answers where its protocol holds the question. The
    /// command does for an older one, for one that ends in place of an answer
    /// or in the middle of it, and where nothing listens.
    #[test]
    fn the_socket_then_the_command() {
        const HELLO: &str = "{\"hello\":\"timber\",\"protocol\":15}\n";
        const GIVEN: &str = "{\"version\":1,\"answer\":\"ok\",\"value\":7}\n";
        let of_the_command = Answer::Absent("it has none".to_owned());
        assert_eq!(asked(HELLO, GIVEN), Answer::Given(json!(7)));
        for (hello, answer) in [
            ("{\"hello\":\"timber\",\"protocol\":14}\n", GIVEN),
            ("{\"hello\":\"another\",\"protocol\":15}\n", GIVEN),
            (HELLO, "{\"ends\":true}\n"),
            (HELLO, "{\"version\":1,\"answer\":\"ok\""),
            (HELLO, ""),
        ] {
            assert_eq!(asked(hello, answer), of_the_command, "{hello} {answer}");
        }
        let nothing_listens = OnHost::at(
            Some(PathBuf::from("/nowhere/s")),
            Box::new(Says(Some((4, NONE, "")))),
        );
        assert_eq!(nothing_listens.ask(Question::Ledger), of_the_command);
    }

    /// One call: its arguments and the folder that it runs in.
    type Kept = (Vec<String>, Option<PathBuf>);

    /// A child call that keeps the arguments and the folder of each call, and
    /// answers as another one.
    struct Keeps {
        says: Says,
        calls: std::sync::Arc<std::sync::Mutex<Vec<Kept>>>,
    }

    impl Run for Keeps {
        fn output(&self, call: Call, halt: &Halt) -> io::Result<Ended> {
            let command = call.command();
            let arguments = command.get_args();
            let arguments = arguments.map(|one| one.to_string_lossy().into_owned());
            let folder = command.get_current_dir().map(Path::to_path_buf);
            let asked = (arguments.collect(), folder);
            self.calls.lock().unwrap().push(asked);
            self.says.output(call, halt)
        }
    }

    /// What a repository declares is asked of timber's command alone, in the
    /// repository's clone, for the one component and in the drive.
    #[test]
    fn declared_is_asked_in_the_clone() {
        let calls = std::sync::Arc::<std::sync::Mutex<Vec<_>>>::default();
        let keeps = Keeps {
            says: Says(Some((
                0,
                r#"{"answer":"ok","value":{"branch":"main"},"drive":"local"}"#,
                "",
            ))),
            calls: calls.clone(),
        };
        let timber = OnHost::at(None, Box::new(keeps));
        let answer = timber.declared("local", Path::new("/clones/acme/client"), "client");
        assert_eq!(answer, Answer::Given(json!({"branch": "main"})));
        let asked = [
            "status",
            "--json",
            "--component",
            "client",
            "--drive",
            "local",
        ];
        assert_eq!(
            *calls.lock().unwrap(),
            [(
                asked.map(str::to_owned).to_vec(),
                Some(PathBuf::from("/clones/acme/client"))
            )]
        );
    }

    /// An error of timber's, a timber that is not there and one that no program
    /// of this process asks each say why there is no answer, and none reads as a
    /// repository that declares nothing.
    #[test]
    fn declared_says_why_there_is_no_answer() {
        let error = r#"{"error":{"kind":"unreadable","message":"the policy\ndoes not read"}}"#;
        let table = [
            (Some((4, error, "")), "the policy: does not read"),
            (
                Some((1, "", "it broke\n")),
                "`timber status` gave no answer that Rollway reads: it broke",
            ),
            (
                None,
                "timber, which keeps it, is not on this computer's PATH: install timber",
            ),
        ];
        for (says, why) in table {
            let timber = OnHost::at(None, Box::new(Says(says)));
            let answer = timber.declared("local", Path::new("/clones/acme/client"), "client");
            assert_eq!(answer, Answer::Unread(why.to_owned()), "{says:?}");
        }
        let alone = OnHost::socket_alone(None, &Halt::default());
        let handed = HandedOver(Answer::Given(json!({})));
        for timber in [&alone as &dyn Ask, &handed] {
            let answer = timber.declared("local", Path::new("/clones/acme/client"), "client");
            assert!(matches!(answer, Answer::Unread(_)), "{answer:?}");
        }
    }
}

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
//! none" (absent-refused-and-unreadable-are-three-answers).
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

/// The first protocol of the socket that answers the two questions.
const PROTOCOL: u64 = 12;

/// The first protocol of the socket that takes a store's head.
const TAKES_HEADS: u64 = 13;

/// The command that takes a store's head, as a person writes it.
const HEAD: &str = "timber ledger head";

/// The version of the document that this build reads. A field can be added
/// within it, and none is taken away.
const VERSION: u64 = 1;

/// How long the socket has for its whole answer, before the command is asked.
const SOCKET_FOR: Duration = Duration::from_secs(5);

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
    /// timber did not answer, or could not read it, with why. There may be
    /// one.
    Unread(String),
}

/// The seam through which a command asks timber.
pub trait Ask: Send + Sync {
    /// timber's answer to `question`.
    fn ask(&self, question: Question) -> Answer;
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
    run: Box<dyn Run>,
}

impl OnHost {
    /// timber beside Rollway's state folder `state`: its socket lies in the
    /// folder that holds the state of each tool.
    pub fn beside(state: Option<&Path>) -> OnHost {
        let tools = state.and_then(Path::parent);
        OnHost {
            socket: tools.map(|tools| tools.join(SOCKET)),
            run: Box::new(Programs::new(state.map(Path::to_path_buf))),
        }
    }
}

impl Ask for OnHost {
    fn ask(&self, question: Question) -> Answer {
        let socket = self.socket.as_deref();
        socket
            .and_then(|socket| by_socket(socket, question))
            .unwrap_or_else(|| by_command(&*self.run, question))
    }
}

impl Give for OnHost {
    /// The same head given twice is one entry of the ledger, so the command
    /// takes it where the socket's answer did not come.
    fn give(&self, head: &StoreHead) -> Taken {
        let asked = json!({"store_head": head});
        let socket = self.socket.as_deref();
        socket
            .and_then(|socket| on_socket(socket, TAKES_HEADS, &asked, TAKES_FOR))
            .and_then(|document| taken(&document))
            .unwrap_or_else(|| given_to_command(&*self.run, head))
    }
}

/// timber's command, run by `run`, given `head` on its standard input.
fn given_to_command(run: &dyn Run, head: &StoreHead) -> Taken {
    let input = serde_json::to_vec(head).expect("a head's JSON is always written");
    let ended = ended(run, HEAD, &["ledger", "head", "--json"], input, TAKES_FOR);
    let ended = match ended {
        Ok(ended) => ended,
        Err(why) => return Taken::Unread(why),
    };
    let answer = serde_json::from_slice(&ended.stdout).ok();
    let answer = answer.as_ref().and_then(taken);
    answer.unwrap_or_else(|| Taken::Unread(no_answer(HEAD, &ended)))
}

/// A connection each of whose reads ends by one moment.
struct Until {
    stream: UnixStream,
    ends: Instant,
}

impl Read for Until {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let left = self.ends.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        self.stream.set_read_timeout(Some(left))?;
        self.stream.read(into)
    }
}

/// The answer of the process that serves on `socket`, or none where no such
/// answer came.
fn by_socket(socket: &Path, question: Question) -> Option<Answer> {
    let asked = json!({"question": question.word()});
    read(&on_socket(socket, PROTOCOL, &asked, SOCKET_FOR)?)
}

/// What the process that serves on `socket` answers to the line `asked`
/// within `within`, its greeting counted in, or none where nothing listens
/// there, its protocol is older than `protocol`, or it ended first.
fn on_socket(socket: &Path, protocol: u64, asked: &Value, within: Duration) -> Option<Value> {
    let started = Instant::now();
    let stream = UnixStream::connect(socket).ok()?;
    stream.set_write_timeout(Some(within)).ok()?;
    let ends = started + within.min(SOCKET_FOR);
    let mut lines = BufReader::new(Until { stream, ends });
    let hello = line(&mut lines)?;
    if hello["hello"] != TIMBER || hello["protocol"].as_u64()? < protocol {
        return None;
    }
    writeln!(lines.get_mut().stream, "{asked}").ok()?;
    lines.get_mut().ends = started + within;
    line(&mut lines)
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
    let what = question.command();
    let ended = match ended(run, what, &question.arguments(), Vec::new(), TRY_FOR) {
        Ok(ended) => ended,
        Err(why) => return Answer::Unread(why),
    };
    let answer = serde_json::from_slice(&ended.stdout).ok();
    let answer = answer.as_ref().and_then(read);
    answer.unwrap_or_else(|| Answer::Unread(no_answer(what, &ended)))
}

/// How timber's command of `arguments`, which a person writes as `what`, ended
/// within `within`, given `input`; or why it did not run to its end.
fn ended(
    run: &dyn Run,
    what: &str,
    arguments: &[&str],
    input: Vec<u8>,
    within: Duration,
) -> Result<Ended, String> {
    let mut command = Command::new(TIMBER);
    command.args(arguments);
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

/// The answer that `document` holds, or none where it is no answer of
/// timber's.
fn read(document: &Value) -> Option<Answer> {
    let answer = document["answer"].as_str()?;
    if let Some(why) = of_another_version(document["version"].as_u64()?) {
        return Some(Answer::Unread(why));
    }
    let words = words_of(document, answer);
    Some(match answer {
        "ok" => Answer::Given(document["value"].clone()),
        "absent" => Answer::Absent(words),
        _ => Answer::Unread(words),
    })
}

/// The answer to a head that `document` holds, or none where it is no answer
/// of timber's.
fn taken(document: &Value) -> Option<Taken> {
    let answer = document["answer"].as_str()?;
    if let Some(why) = of_another_version(document["version"].as_u64()?) {
        return Some(Taken::Unread(why));
    }
    let why = || {
        let warning = document["warning"].as_str().map(plain);
        warning.unwrap_or_else(|| words_of(document, answer))
    };
    Some(match answer {
        "ok" => Taken::Held,
        "absent" => Taken::NoLedger,
        "refused" => Taken::Refused {
            why: why(),
            last: HeldHead::deserialize(&document["last"]).ok(),
        },
        _ => Taken::Unread(why()),
    })
}

/// Why a document of the version `version` does not read, or none where it
/// does.
fn of_another_version(version: u64) -> Option<String> {
    (version != VERSION).then(|| {
        format!(
            "this computer's timber answers in version {version} of its form, and this Rollway reads version {VERSION}: update Rollway"
        )
    })
}

/// The words of the answer `answer` that `document` holds.
fn words_of(document: &Value, answer: &str) -> String {
    let why = &document[answer];
    let words = why["what"].as_str().map_or_else(
        || format!("timber answers {answer}"),
        |what| match why["said"].as_str() {
            Some(said) => format!("{what}: {said}"),
            None => what.to_owned(),
        },
    );
    plain(&words)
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
    use std::sync::{Arc, Mutex};

    use super::*;
    use crate::sign::PublicKey;

    /// Its answer to each question, which a test changes, and how often it
    /// was asked for the ledger.
    #[derive(Clone)]
    pub(crate) struct Script(Arc<Mutex<(Answer, Answer, usize)>>);

    impl Default for Script {
        /// A computer with no ledger and no key.
        fn default() -> Script {
            let none = || {
                Answer::Absent("there is none; name yours with timber init --key <file>".to_owned())
            };
            Script(Arc::new(Mutex::new((none(), none(), 0))))
        }
    }

    impl Script {
        /// Answers with `answer` when asked for the ledger.
        pub(crate) fn ledger(&self, answer: Answer) {
            self.0.lock().unwrap().0 = answer;
        }

        /// Names the key in `file`, whose public half is `key`.
        pub(crate) fn names(&self, file: &Path, key: &PublicKey) {
            self.0.lock().unwrap().1 = Answer::Given(json!({
                "name": "the test's key",
                "file": file,
                "touch": false,
                "key": key.to_openssh().unwrap(),
                "fingerprint": crate::sign::fingerprint(key),
            }));
        }

        /// How often it was asked for the ledger.
        pub(crate) fn asked(&self) -> usize {
            self.0.lock().unwrap().2
        }
    }

    impl Ask for Script {
        fn ask(&self, question: Question) -> Answer {
            let mut held = self.0.lock().unwrap();
            match question {
                Question::Ledger => {
                    held.2 += 1;
                    held.0.clone()
                }
                Question::SigningKey => held.1.clone(),
            }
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

    const NONE: &str = r#"{"version":1,"answer":"absent","absent":{"what":"it has none"}}"#;

    /// Each way that timber's command can end: its answer, or why there is
    /// none, and only timber's own `absent` says that there is no ledger.
    #[test]
    fn each_end_of_the_command() {
        let unread = |why: &str| Answer::Unread(why.to_owned());
        let cases = [
            (
                Some((0, r#"{"version":1,"answer":"ok","value":{"entries":[]},"more":1}"#, "")),
                Answer::Given(json!({"entries": []})),
            ),
            (Some((4, NONE, "")), Answer::Absent("it has none".to_owned())),
            (
                Some((
                    3,
                    r#"{"version":1,"answer":"unreadable","unreadable":{"what":"the ledger","said":"it holds no entry"}}"#,
                    "",
                )),
                unread("the ledger: it holds no entry"),
            ),
            (
                Some((0, r#"{"version":2,"answer":"ok","value":{}}"#, "")),
                unread("this computer's timber answers in version 2 of its form, and this Rollway reads version 1: update Rollway"),
            ),
            (
                Some((2, "", "error: unrecognized subcommand 'entries'\n")),
                unread("this computer's timber is too old to answer `timber ledger entries`: update timber"),
            ),
            (
                Some((1, "{\"version\":1,", "it broke\n")),
                unread("`timber ledger entries` gave no answer that Rollway reads: it broke"),
            ),
            (
                None,
                unread("timber, which keeps it, is not on this computer's PATH: install timber"),
            ),
        ];
        for (says, expected) in cases {
            assert_eq!(by_command(&Says(says), Question::Ledger), expected);
        }
    }

    /// timber's words reach a terminal as one line that controls nothing,
    /// whether they come in its document or as the command's errors.
    #[test]
    fn timbers_words_control_no_terminal() {
        let told = |document: &str| read(&serde_json::from_str(document).unwrap()).unwrap();
        let what = r#"{"what":"entry\u001b[2J 2","said":"a\nb\u202ec\u0007"}"#;
        let words = r"entry\u{1b}[2J 2: a b\u{202e}c\u{7}".to_owned();
        let absent = format!(r#"{{"version":1,"answer":"absent","absent":{what}}}"#);
        assert_eq!(told(&absent), Answer::Absent(words.clone()));
        let unread = format!(r#"{{"version":1,"answer":"unreadable","unreadable":{what}}}"#);
        assert_eq!(told(&unread), Answer::Unread(words));

        let errors = Says(Some((1, "", "it broke\u{1b}[31m\nat once\n")));
        let Answer::Unread(why) = by_command(&errors, Question::Ledger) else {
            panic!("a command that broke gave an answer");
        };
        assert!(why.ends_with(r"it broke\u{1b}[31m at once"), "{why}");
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
        let timber = OnHost {
            socket: Some(socket),
            run: Box::new(Says(Some((4, NONE, "")))),
        };
        let answered = timber.ask(Question::Ledger);
        serves.join().unwrap();
        answered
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

    /// Each end of the command that takes a head: taken, no ledger, refused
    /// with the last head, unreadable, a timber that knows no such command, and
    /// no timber.
    #[test]
    fn each_answer_to_a_head() {
        let refused = r#"{"version":1,"answer":"refused","refused":{"said":"no"},"warning":"it is not in the ledger: \u001bno","last":{"entry":7,"size":2,"root":"Bw=="}}"#;
        let last = HeldHead {
            size: 2,
            root: "Bw==".to_owned(),
        };
        let unread = |why: &str| Taken::Unread(why.to_owned());
        let cases = [
            (
                Some((0, r#"{"version":1,"answer":"ok","value":{"entry":9}}"#, "")),
                Taken::Held,
            ),
            (Some((4, NONE, "")), Taken::NoLedger),
            (
                Some((1, refused, "")),
                Taken::Refused {
                    why: r"it is not in the ledger: \u{1b}no".to_owned(),
                    last: Some(last),
                },
            ),
            (
                Some((
                    3,
                    r#"{"version":1,"answer":"unreadable","unreadable":{"what":"the ledger"}}"#,
                    "",
                )),
                unread("the ledger"),
            ),
            (
                Some((2, "", "error: unrecognized subcommand 'head'\n")),
                unread("this computer's timber is too old to answer `timber ledger head`: update timber"),
            ),
            (
                None,
                unread("timber, which keeps it, is not on this computer's PATH: install timber"),
            ),
        ];
        for (says, expected) in cases {
            assert_eq!(given_to_command(&Says(says), &a_head()), expected);
        }
    }

    /// A head goes to the socket as one line with no signature, from the
    /// protocol that takes one. An older process is asked for nothing, and the
    /// command takes the head.
    #[test]
    fn a_head_on_the_socket_then_the_command() {
        for (protocol, expected) in [(13, Taken::Held), (12, Taken::NoLedger)] {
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
            let timber = OnHost {
                socket: Some(socket),
                run: Box::new(Says(Some((4, NONE, "")))),
            };
            assert_eq!(timber.give(&a_head()), expected);
            let asked = serves.join().unwrap();
            if protocol == 12 {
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
            let _ = writeln!(stream, r#"{{"hello":"timber","protocol":12}}"#);
            let mut asked = String::new();
            let _ = BufReader::new(&stream).read_line(&mut asked);
            thread::sleep(Duration::from_millis(300));
            let _ = writeln!(stream, r#"{{"version":1,"answer":"ok","value":7}}"#);
        });
        let within = Duration::from_millis(500);
        let answer = on_socket(&socket, PROTOCOL, &json!({"question": "ledger"}), within);
        assert_eq!(answer, None);
        serves.join().unwrap();
    }

    /// The serving process answers where its protocol holds the question. The
    /// command does for an older one, for one that ends in place of an answer
    /// or in the middle of it, and where nothing listens.
    #[test]
    fn the_socket_then_the_command() {
        const HELLO: &str = "{\"hello\":\"timber\",\"protocol\":12}\n";
        const GIVEN: &str = "{\"version\":1,\"answer\":\"ok\",\"value\":7}\n";
        let of_the_command = Answer::Absent("it has none".to_owned());
        assert_eq!(asked(HELLO, GIVEN), Answer::Given(json!(7)));
        for (hello, answer) in [
            ("{\"hello\":\"timber\",\"protocol\":11}\n", GIVEN),
            ("{\"hello\":\"another\",\"protocol\":12}\n", GIVEN),
            (HELLO, "{\"ends\":true}\n"),
            (HELLO, "{\"version\":1,\"answer\":\"ok\""),
            (HELLO, ""),
        ] {
            assert_eq!(asked(hello, answer), of_the_command, "{hello} {answer}");
        }
        let nothing_listens = OnHost {
            socket: Some(PathBuf::from("/nowhere/s")),
            run: Box::new(Says(Some((4, NONE, "")))),
        };
        assert_eq!(nothing_listens.ask(Question::Ledger), of_the_command);
    }
}

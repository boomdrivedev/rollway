//! What Rollway asks flume, and the reading of flume's answers: the launches
//! and ends of a drive's store past a number, the folder of a repository's
//! clone, and the launch of a place. Each is the program `flume` of the
//! `PATH` with `--json`, run through weir-resident's seam [`Run`]
//! (each-process-a-tool-starts-goes-through-weir-residents-child-call), and
//! flume's store is read through flume alone
//! (a-reader-keeps-its-own-position).
//!
//! Each read has the family's limit for a try. The launch has none, since a
//! launch that is killed partway can leave a place that no answer names.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;
use serde_json::Value;
use weir_bounded::{Stopped, TRY_FOR};
use weir_resident::children::{Call, Ended, Run};

use crate::programs;

/// The program.
pub const FLUME: &str = "flume";

/// The launches and ends of one read, in the order of flume's store.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Records {
    /// The number of the last event read, launch or end or not.
    pub last: i64,
    #[serde(rename = "launches")]
    pub records: Vec<Record>,
}

/// One launch or end, by its number in flume's store of the drive, with the
/// place that it is of.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Record {
    pub number: i64,
    pub place: String,
    #[serde(flatten)]
    pub fact: Fact,
}

/// What a record says of its place.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Fact {
    Launch(Launched),
    End(End),
}

/// A place's launch, as flume's store holds it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Launched {
    pub name: String,
    /// The kind, `<source>/<name>@<version>`.
    pub kind: String,
    /// The repository, `<owner>/<name>`.
    pub repository: String,
    /// The branch that the place was cut from.
    pub base: String,
    /// When it was launched, in RFC 3339.
    pub launched_at: String,
}

/// A place's end, as flume's store holds it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct End {
    /// `landed`, `dropped`, `done` or `refused`.
    pub outcome: String,
    /// The commit that landed, or none.
    pub commit: Option<String>,
    /// When it ended, in RFC 3339.
    pub ended_at: String,
}

/// What a launch asks of flume.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Launch {
    pub drive: String,
    /// The folder of the repository's clone.
    pub repository: PathBuf,
    /// The kind, whose version flume picks where it names none.
    pub kind: String,
    pub name: String,
    /// The branch to start from, or none for the repository's default
    /// branch.
    pub base: Option<String>,
    pub brief: String,
    /// The recipient of the place's ends, or none for the one that flume
    /// finds.
    pub recipient: Option<String>,
}

/// The launches and ends of `drive`'s store past the number `after`.
pub fn launches(run: &dyn Run, drive: &str, after: i64) -> Result<Records, String> {
    #[derive(Deserialize)]
    struct Answer {
        launches: Records,
    }
    let mut command = Command::new(FLUME);
    command
        .args(["launches", "--json", "--drive", drive, "--after"])
        .arg(after.to_string());
    let answer = asked(
        run,
        Call::new("flume launches", command).with_limit(TRY_FOR),
    )?;
    read::<Answer>("flume launches", answer).map(|answer| answer.launches)
}

/// The folder of the host's clone of `repository`, `<owner>/<name>`, or none
/// where flume knows none (a-rule-two-tools-apply-has-one-owner).
pub fn clone(run: &dyn Run, repository: &str) -> Result<Option<PathBuf>, String> {
    #[derive(Deserialize)]
    struct Answer {
        clone: Found,
    }
    #[derive(Deserialize)]
    struct Found {
        folder: Option<PathBuf>,
    }
    let mut command = Command::new(FLUME);
    command.args(["clone", "--json", repository]);
    let answer = asked(run, Call::new("flume clone", command).with_limit(TRY_FOR))?;
    read::<Answer>("flume clone", answer).map(|answer| answer.clone.folder)
}

/// Asks flume for `launch`, and gives the id of the place that it launched.
/// Where flume took the launch and its answer does not read, the words say
/// so, since the place then stands.
pub fn launch(run: &dyn Run, launch: &Launch) -> Result<String, String> {
    let mut command = Command::new(FLUME);
    command
        .args(["launch", "--json", "--drive", &launch.drive])
        .arg("--repository")
        .arg::<&Path>(&launch.repository)
        .args(["--kind", &launch.kind, "--name", &launch.name]);
    if let Some(base) = &launch.base {
        command.args(["--base", base]);
    }
    // In one argument, so that a brief that begins with a hyphen is no
    // option.
    command.arg(format!("--brief={}", launch.brief));
    if let Some(recipient) = &launch.recipient {
        command.args(["--recipient", recipient]);
    }
    let answer = asked(run, Call::new("flume launch", command))?;
    answer["launched"]["place"]["place"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| {
            format!("flume launched the place, and its answer does not name it: {answer}")
        })
}

/// The JSON that flume answers `call` with, or why there is none: flume did
/// not run or did not end within the call's limit, or it refused, in its own
/// words.
fn asked(run: &dyn Run, call: Call) -> Result<Value, String> {
    let (what, limit) = (call.what().to_owned(), call.limit().unwrap_or_default());
    let ended = run
        .output(call)
        .map_err(|error| format!("{what} did not run: {error}"))?;
    match ended.stopped {
        Some(Stopped::AtLimit) => return Err(weir_bounded::stopped(&what, "the host", limit)),
        Some(Stopped::Halted) => return Err(weir_bounded::halted(&what, "the host")),
        None => {}
    }
    let answer = serde_json::from_slice::<Value>(&ended.stdout);
    if ended.status.is_some_and(|status| status.success()) {
        return answer.map_err(|error| format!("{what}'s answer is no JSON: {error}"));
    }
    Err(refusal(&what, &ended, answer.ok()))
}

/// flume's words for its refusal of the call `what`: the reason of its
/// JSON, in each form that [`programs::reason`] reads, else its answer
/// where that has none, else what it printed on standard error, else
/// how it exited.
fn refusal(what: &str, ended: &Ended, answer: Option<Value>) -> String {
    if let Some(answer) = answer {
        return programs::reason(&answer).map_or_else(|| answer.to_string(), str::to_owned);
    }
    let errors = String::from_utf8_lossy(&ended.stderr);
    match (errors.trim(), ended.status) {
        ("", Some(status)) => format!("{what} said nothing, and ended with {status}"),
        ("", None) => format!("{what} said nothing"),
        (words, _) => words.to_owned(),
    }
}

/// The answer of `what` read as `T`, each field that Rollway does not read
/// passed over.
fn read<T: serde::de::DeserializeOwned>(what: &str, answer: Value) -> Result<T, String> {
    serde_json::from_value(answer)
        .map_err(|error| format!("{what}'s answer does not read: {error}"))
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::time::Duration;

    use serde_json::json;
    use weir_resident::kit::{Answer, Scripted};

    use super::*;

    const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";

    /// A `Run` that gives `answer` to each call.
    fn answering(answer: Answer) -> impl Run {
        struct Any(Answer);
        impl Run for Any {
            fn output(&self, call: Call) -> std::io::Result<Ended> {
                let script = Scripted::default();
                let arguments: Vec<String> = call
                    .command()
                    .get_args()
                    .map(|argument| argument.to_string_lossy().into_owned())
                    .collect();
                let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
                script.script(FLUME, &arguments, self.0.clone());
                script.output(call)
            }
        }
        Any(answer)
    }

    fn a_launch() -> Launch {
        Launch {
            drive: "d1".into(),
            repository: "/clones/rollway".into(),
            kind: "change".into(),
            name: "the-unit".into(),
            base: Some("bolt/the-bolt".into()),
            brief: "--The words.".into(),
            recipient: Some("boomdrive/planner".into()),
        }
    }

    /// The arguments of each call, as flume's command line takes them: a
    /// launch with every field, and one with no base and no recipient.
    #[test]
    fn the_arguments_of_each_call() {
        let script = Scripted::default();
        // Nothing is scripted, so each call fails once it is kept.
        launches(&script, "d1", 31).unwrap_err();
        clone(&script, "boomdrivedev/rollway").unwrap_err();
        launch(&script, &a_launch()).unwrap_err();
        let plain = Launch {
            base: None,
            recipient: None,
            ..a_launch()
        };
        launch(&script, &plain).unwrap_err();
        let calls = script.calls();
        assert!(calls.iter().all(|call| call.program == "flume"));
        assert!(calls.iter().all(|call| call.input.is_none()));
        let arguments: Vec<Vec<&str>> = calls
            .iter()
            .map(|call| call.arguments.iter().map(String::as_str).collect())
            .collect();
        let start = [
            "launch",
            "--json",
            "--drive",
            "d1",
            "--repository",
            "/clones/rollway",
            "--kind",
            "change",
            "--name",
            "the-unit",
        ];
        let whole = [
            "--base",
            "bolt/the-bolt",
            "--brief=--The words.",
            "--recipient",
            "boomdrive/planner",
        ];
        assert_eq!(
            arguments,
            [
                vec!["launches", "--json", "--drive", "d1", "--after", "31"],
                vec!["clone", "--json", "boomdrivedev/rollway"],
                [&start[..], &whole].concat(),
                [&start[..], &["--brief=--The words."]].concat(),
            ]
        );
    }

    /// flume's answer of a launch and an end, each with its number and its
    /// place, and the number of the last event read.
    #[test]
    fn launches_and_ends_read() {
        let commit = "a".repeat(40);
        let answer = json!({"launches": {
            "drive": "d1",
            "after": 19,
            "launches": [
                {"number": 20, "place": PLACE, "launch": {
                    "name": "the-unit",
                    "kind": "flume/change@5",
                    "repository": "boomdrivedev/rollway",
                    "branch": "change/the-unit",
                    "base": "bolt/the-bolt",
                    "launched_at": "2026-12-12T10:00:00Z",
                    "stream": null,
                    "priority": null,
                }},
                {"number": 31, "place": PLACE, "end": {
                    "outcome": "landed",
                    "commit": commit,
                    "ended_at": "2026-12-12T11:00:00Z",
                }},
            ],
            "last": 33,
        }});
        let run = answering(Answer::code(0).stdout(answer.to_string()));
        assert_eq!(
            launches(&run, "d1", 19),
            Ok(Records {
                last: 33,
                records: vec![
                    Record {
                        number: 20,
                        place: PLACE.into(),
                        fact: Fact::Launch(Launched {
                            name: "the-unit".into(),
                            kind: "flume/change@5".into(),
                            repository: "boomdrivedev/rollway".into(),
                            base: "bolt/the-bolt".into(),
                            launched_at: "2026-12-12T10:00:00Z".into(),
                        }),
                    },
                    Record {
                        number: 31,
                        place: PLACE.into(),
                        fact: Fact::End(End {
                            outcome: "landed".into(),
                            commit: Some(commit),
                            ended_at: "2026-12-12T11:00:00Z".into(),
                        }),
                    },
                ],
            })
        );
        let run = answering(Answer::code(0).stdout(r#"{"launches": {"last": 3}}"#));
        let why = launches(&run, "d1", 0).unwrap_err();
        assert!(
            why.contains("flume launches's answer does not read"),
            "{why}"
        );
    }

    #[test]
    fn a_clone_with_a_folder_and_with_none() {
        let answer = |folder: Value| {
            let answer = json!({"clone": {
                "repository": "boomdrivedev/rollway",
                "folder": folder,
                "fetched": null,
                "copies": null,
            }});
            answering(Answer::code(0).stdout(answer.to_string()))
        };
        assert_eq!(
            clone(&answer(json!("/clones/rollway")), "boomdrivedev/rollway"),
            Ok(Some(PathBuf::from("/clones/rollway")))
        );
        assert_eq!(
            clone(&answer(Value::Null), "boomdrivedev/rollway"),
            Ok(None)
        );
    }

    /// A launch taken gives its place's id; one whose answer names no place
    /// says that flume launched it.
    #[test]
    fn a_launch_taken() {
        let answer = json!({"launched": {"place": {"place": PLACE, "store_id": "flume_d1"}}});
        let run = answering(Answer::code(0).stdout(answer.to_string()));
        assert_eq!(launch(&run, &a_launch()), Ok(PLACE.to_owned()));
        let run = answering(Answer::code(0).stdout("{}"));
        let why = launch(&run, &a_launch()).unwrap_err();
        assert!(why.starts_with("flume launched the place"), "{why}");
    }

    /// A refusal is flume's reason alone, in the one form and in today's; in
    /// JSON with no reason, the whole of it; with no JSON, its standard error; with
    /// neither, how it ended; and a program that does not run says so.
    #[test]
    fn flumes_refusal_in_its_words() {
        let reason = "the base bolt/the-bolt does not stand";
        let refused = json!({"refused": {"refusal": {"reason": reason}}}).to_string();
        let said = |answer: Answer| launch(&answering(answer), &a_launch()).unwrap_err();
        assert_eq!(said(Answer::code(1).stdout(refused)), reason);
        let error = json!({"error": {
            "kind": "not_found",
            "message": reason,
            "next": ["flume status --json"],
        }});
        assert_eq!(said(Answer::code(1).stdout(error.to_string())), reason);
        let formless = json!({"error": {"kind": "failed"}}).to_string();
        assert_eq!(said(Answer::code(1).stdout(formless.clone())), formless);
        assert_eq!(
            said(Answer::code(2).stderr("error: unexpected argument\n")),
            "error: unexpected argument"
        );
        let silent = said(Answer::code(3));
        assert!(silent.contains("exit status: 3"), "{silent}");
        let absent = launch(&Scripted::default(), &a_launch()).unwrap_err();
        assert!(absent.starts_with("flume launch did not run: "), "{absent}");
    }

    /// Each read has the family's limit, the launch none; and a read that is
    /// stopped at its limit names the read and the limit.
    #[test]
    fn the_limit_of_each_call() {
        #[derive(Default)]
        struct Stopping(Mutex<Vec<Option<Duration>>>);
        impl Run for Stopping {
            fn output(&self, call: Call) -> std::io::Result<Ended> {
                self.0.lock().unwrap().push(call.limit());
                Ok(Ended {
                    status: None,
                    stopped: Some(Stopped::AtLimit),
                    stdout: Vec::new(),
                    stderr: Vec::new(),
                    stdout_cut: false,
                    stderr_cut: false,
                })
            }
        }
        let run = Stopping::default();
        let why = launches(&run, "d1", 0).unwrap_err();
        assert!(
            why.contains("flume launches") && why.contains("30s"),
            "{why}"
        );
        clone(&run, "boomdrivedev/rollway").unwrap_err();
        launch(&run, &a_launch()).unwrap_err();
        assert_eq!(*run.0.lock().unwrap(), [Some(TRY_FOR), Some(TRY_FOR), None]);
    }
}

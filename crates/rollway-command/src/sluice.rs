//! What Rollway asks of sluice, the merge queue: which checks failed a
//! submission, which flume says in one line of words, and that it takes a bolt's
//! submission out of the queue, once a unit joined the bolt after the ask
//! for its merge. flume takes back an ask that it holds by a number
//! ([`crate::flume::merge`]). Rollway asks the queue itself only for one that
//! flume holds by none: of a flume that knows no `flume merge`, of a place
//! launched with no id, or by a person's own `flume retry`. It then reads
//! from flume's store that the submission is out.

use std::path::Path;
use std::process::Command;

use serde_json::Value;
use weir_bounded::{Halt, TRY_FOR};
use weir_resident::children::{Call, Run};

use crate::flume::{self, FailedCheck};

/// The program.
pub const SLUICE: &str = "sluice";

/// Asks sluice to withdraw the submission `id` to `branch`, or to the one
/// branch that holds the number, of the repository in `folder`. sluice takes
/// it of one that is withdrawn already too, and refuses one that has landed.
pub fn withdraw(
    run: &dyn Run,
    folder: &Path,
    id: &str,
    branch: Option<&str>,
) -> Result<(), String> {
    let mut command = Command::new(SLUICE);
    command
        .args(["withdraw", id, "--as", "planner", "--json"])
        .current_dir(folder);
    if let Some(branch) = branch {
        command.args(["--branch", branch]);
    }
    flume::asked(run, Call::new("sluice withdraw", command, TRY_FOR)).map(|_| ())
}

/// The checks that failed the submission `id` to `branch` of the repository in
/// `folder`, each with why where sluice says so, until the caller's `halt`.
/// None of one that conflicts, and none where sluice gives no answer or none
/// that names them: flume's words of the failure then stand.
pub fn failed(
    run: &dyn Run,
    halt: &Halt,
    folder: &Path,
    id: &str,
    branch: Option<&str>,
) -> Vec<FailedCheck> {
    let mut command = Command::new(SLUICE);
    command.args(["status", id]);
    if let Some(branch) = branch {
        command.args(["--branch", branch]);
    }
    command.arg("--json").current_dir(folder);
    let answer = flume::asked_until(run, Call::new("sluice status", command, TRY_FOR), halt);
    let answer = answer.unwrap_or_default();
    let failed = answer["failed"].as_array();
    failed.into_iter().flatten().filter_map(check).collect()
}

/// The check that `given`, one of sluice's `failed`, names.
fn check(given: &Value) -> Option<FailedCheck> {
    let names = given["failed_by"].as_array();
    let names: Vec<&str> = names
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let why = match (given["not_run"].as_str(), &names[..]) {
        (Some(words), _) => Some(format!("could not run, {words}")),
        (None, []) => None,
        (None, names) => Some(format!("{} failed, which it needs", names.join(", "))),
    };
    Some(FailedCheck {
        check: given["task"].as_str()?.to_owned(),
        why,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use weir_resident::kit::{Answer, Scripted};

    use super::*;

    const ASKS: [&str; 5] = ["status", "7", "--branch", "main", "--json"];

    fn asked(answer: Answer) -> Vec<(String, Option<String>)> {
        let run = Scripted::default();
        run.script(SLUICE, &ASKS, answer);
        let halt = Halt::default();
        let checks = failed(&run, &halt, Path::new("/clones/kit"), "7", Some("main"));
        let checks = checks.into_iter().map(|each| (each.check, each.why));
        checks.collect()
    }

    /// Each check by its name, with why where sluice gives it: it could not
    /// run, or one that it needs failed. A conflict and an answer without the
    /// field name none.
    #[test]
    fn the_checks_that_failed() {
        for (given, expected) in [
            (
                json!({"failed": [{"task": "check-openspec", "not_run": "the host has no room"}]}),
                vec![(
                    "check-openspec",
                    Some("could not run, the host has no room"),
                )],
            ),
            (
                json!({"failed": [{"task": "check-fast", "failed_by": ["cli:test"]}]}),
                vec![("check-fast", Some("cli:test failed, which it needs"))],
            ),
            (
                json!({"failed": [{"task": "check-static", "log": "/logs/static.log"}]}),
                vec![("check-static", None)],
            ),
            (json!({"result": "conflict", "failed": []}), vec![]),
            (json!({"result": "failed"}), vec![]),
        ] {
            let expected: Vec<(String, Option<String>)> = expected
                .into_iter()
                .map(|(check, why): (&str, Option<&str>)| (check.into(), why.map(str::to_owned)))
                .collect();
            let answer = Answer::code(0).stdout(given.to_string());
            assert_eq!(asked(answer), expected, "{given}");
        }
    }

    /// A sluice that refuses or prints no JSON names no check.
    #[test]
    fn a_sluice_that_does_not_answer() {
        assert_eq!(asked(Answer::code(1).stderr("no submission 7")), vec![]);
        assert_eq!(asked(Answer::code(0).stdout("not JSON")), vec![]);
    }
}

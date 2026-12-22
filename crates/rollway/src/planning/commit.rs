//! A planning run's files, each under `.rollway-planning/` of the folder
//! that a command runs in, the place's tree: a command writes its one file
//! and commits it alone, so that its run delivers with a commit and the
//! place's branch holds the run's record in order. Each file is the run's
//! working paper, not a record that Rollway keeps: what the run proposes is
//! events of Rollway's store
//! (every-tools-records-for-a-drive-are-its-livestore-store).

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;

/// The folder of a run's files, in the place's tree.
pub const FOLDER: &str = ".rollway-planning";
/// The walk's questions.
pub const QUESTIONS: &str = "questions.json";
/// The small model's answers.
pub const ANSWERS: &str = "answers.json";
/// The larger model's settled answers.
pub const SETTLED: &str = "settled.json";
/// The answers that clash, for the larger model.
pub const CLASHES: &str = "clashes.json";
/// What the run proposed.
pub const PROPOSED: &str = "proposed.json";

/// The path of the run's file `file`, from the place's tree.
pub fn path(file: &str) -> String {
    format!("{FOLDER}/{file}")
}

/// The text of the run's file `file` of `folder`, or none where it is not
/// there.
pub fn read(folder: &Path, file: &str) -> Result<Option<String>, String> {
    match std::fs::read_to_string(folder.join(FOLDER).join(file)) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{} is not read: {error}", path(file))),
    }
}

/// Writes `value` as the run's file `file` of `folder`, pretty JSON, and
/// commits that file alone with `git`, with `git add -- <file>` and
/// `git commit -m "chore(planning): <what>" -- <file>`. The subject is a
/// Conventional Commit, since the place's repository may hold a hook that
/// refuses another. It gives the file's path from the place's tree, or why
/// it was not written or committed, in git's words.
pub fn committed(
    git: &Path,
    folder: &Path,
    file: &str,
    value: &impl Serialize,
    what: &str,
) -> Result<String, String> {
    let named = path(file);
    let written: PathBuf = folder.join(FOLDER);
    std::fs::create_dir_all(&written)
        .map_err(|error| format!("{FOLDER} is not made in {}: {error}", folder.display()))?;
    let mut text =
        serde_json::to_string_pretty(value).expect("a planning run's file is always written");
    text.push('\n');
    std::fs::write(written.join(file), text)
        .map_err(|error| format!("{named} is not written: {error}"))?;
    run(git, folder, &["add", "--", &named])?;
    run(
        git,
        folder,
        &[
            "commit",
            "--quiet",
            "-m",
            &format!("chore(planning): {what}"),
            "--",
            &named,
        ],
    )?;
    Ok(named)
}

/// Runs `git` with `args` in `folder`, or gives why it failed.
fn run(git: &Path, folder: &Path, args: &[&str]) -> Result<(), String> {
    let output = Command::new(git)
        .arg("-C")
        .arg(folder)
        .args(args)
        .output()
        .map_err(|error| format!("{} does not run: {error}", git.display()))?;
    if output.status.success() {
        return Ok(());
    }
    let words = String::from_utf8_lossy(&output.stderr);
    let words = if words.trim().is_empty() {
        String::from_utf8_lossy(&output.stdout)
    } else {
        words
    };
    Err(format!(
        "git {} fails in {}: {}",
        args.first().copied().unwrap_or_default(),
        folder.display(),
        words.trim()
    ))
}

//! A planning run's files, each under `.rollway-planning/` of the folder
//! that a command runs in, the place's tree: a command writes its one file
//! and commits it alone, so that its run delivers with a commit and the
//! place's branch holds the run's record in order. Each file is the run's
//! working paper, not a record that Rollway keeps: what the run proposes is
//! events of Rollway's store
//! (every-tools-records-for-a-drive-are-its-livestore-store).

use std::collections::BTreeMap;
use std::path::Path;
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

/// All that the session of version 3 is given, as text.
pub const GIVEN: &str = "given.md";
/// What the find sorted and marked.
pub const FOUND: &str = "found.json";
/// The new work and where it goes in the plan, by the session.
pub const PLAN: &str = "plan.json";
/// Each choice of the run's plan that it wrote, with its reason.
pub const PLANNED: &str = "planned.json";
/// What code refused of the session's file.
pub const REFUSED: &str = "refused.json";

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
/// commits that file alone, as [`committed_all`] does. It gives the file's
/// path from the place's tree, or why it was not written or committed, in
/// git's words.
pub fn committed(
    git: &Path,
    folder: &Path,
    file: &str,
    value: &impl Serialize,
    what: &str,
) -> Result<String, String> {
    committed_all(git, folder, &[(file, pretty(value))], what)?;
    Ok(path(file))
}

/// `value` as a run's file holds it: pretty JSON.
pub fn pretty(value: &impl Serialize) -> String {
    let mut text =
        serde_json::to_string_pretty(value).expect("a planning run's file is always written");
    text.push('\n');
    text
}

/// Writes `text` as the run's file `file` of `folder`, and commits nothing.
/// It gives the file's path from the place's tree.
pub fn put(folder: &Path, file: &str, text: &str) -> Result<String, String> {
    std::fs::create_dir_all(folder.join(FOLDER))
        .map_err(|error| format!("{FOLDER} is not made in {}: {error}", folder.display()))?;
    let path = path(file);
    std::fs::write(folder.join(&path), text)
        .map_err(|error| format!("{path} is not written: {error}"))?;
    Ok(path)
}

/// The git hash of what each of the run's files `files` holds in `folder`,
/// by its name; one that is not there has none.
pub fn hashes(
    git: &Path,
    folder: &Path,
    files: &[&str],
) -> Result<BTreeMap<String, String>, String> {
    let mut hashes = BTreeMap::new();
    for file in files {
        let path = path(file);
        if !folder.join(&path).is_file() {
            continue;
        }
        let hash = printed(git, folder, &["hash-object", "--no-filters", "--", &path])
            .ok_or_else(|| format!("git gives no hash of {path}"))?;
        hashes.insert((*file).to_owned(), hash.trim().to_owned());
    }
    Ok(hashes)
}

/// Writes each of `files`, a run's file and its text, in `folder`, and
/// commits them alone, in one commit that is made also where none of them
/// differs, so that a stage which runs again and writes the same delivers.
/// The subject is a Conventional Commit, since the place's repository may
/// hold a hook that refuses another. It gives their paths.
pub fn committed_all(
    git: &Path,
    folder: &Path,
    files: &[(&str, String)],
    what: &str,
) -> Result<Vec<String>, String> {
    let mut named = Vec::new();
    for (file, text) in files {
        named.push(put(folder, file, text)?);
    }
    let paths: Vec<&str> = named.iter().map(String::as_str).collect();
    run(git, folder, &[&["add", "--"], paths.as_slice()].concat())?;
    let subject = format!("chore(planning): {what}");
    let commit = ["commit", "--quiet", "--allow-empty", "-m", &subject, "--"];
    run(git, folder, &[&commit, paths.as_slice()].concat())?;
    Ok(named)
}

/// What `git` prints for `args` in `folder`, or none where it fails.
pub fn printed(git: &Path, folder: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new(git)
        .arg("-C")
        .arg(folder)
        .args(args)
        .output()
        .ok()?;
    let printed = String::from_utf8_lossy(&output.stdout).into_owned();
    output.status.success().then_some(printed)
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

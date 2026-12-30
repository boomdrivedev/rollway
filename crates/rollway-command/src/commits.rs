//! The new commits of a branch, by their hashes and their subjects, which a
//! follow says of an agent. They are read with the program `git` of the
//! `PATH` in the host's clone, whose objects each of its places shares,
//! through weir-resident's seam [`Run`]
//! (each-process-a-tool-starts-goes-through-weir-residents-child-call), each
//! call with the family's limit for a try.

use std::path::Path;
use std::process::Command;

use weir_bounded::{Halt, TRY_FOR};
use weir_resident::children::{Call, Run};

/// The program.
pub const GIT: &str = "git";

/// A commit of a branch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    pub hash: String,
    /// Its first line, with no control character, since it is another's text.
    pub subject: String,
}

/// The commits of a branch up to `head`: those past `from`, the head of an
/// earlier look, or with none past the branch that it was cut from alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub from: Option<String>,
    pub head: String,
}

/// The commits of `span` in the clone at `folder`, oldest first, with no
/// merge and none of `base`, the branch that the span's own was cut from.
/// None where they are unknown: git gives no answer, or the clone knows no
/// commit of `base`, whose history would else count as the branch's own.
pub fn new(run: &dyn Run, folder: &Path, base: &str, span: &Span) -> Option<Vec<Commit>> {
    let local = format!("refs/heads/{base}");
    let origins = format!("refs/remotes/origin/{base}");
    let arguments = ["for-each-ref", "--format=%(objectname)", &local, &origins];
    let bases = asked(run, folder, "git for-each-ref", &arguments)?;
    if bases.trim().is_empty() {
        return None;
    }
    let mut arguments = vec![
        "log",
        "--no-show-signature",
        "--first-parent",
        "--no-merges",
        "--reverse",
        "--format=%H%x00%s",
        &span.head,
        "--not",
    ];
    arguments.extend(span.from.as_deref());
    arguments.extend(bases.lines());
    arguments.push("--");
    let log = asked(run, folder, "git log", &arguments)?;
    log.lines()
        .map(|line| {
            let (hash, subject) = line.split_once('\0')?;
            Some(Commit {
                hash: hash.to_owned(),
                subject: subject.chars().filter(|c| !c.is_control()).collect(),
            })
        })
        .collect()
}

/// The head of the branch `branch` in the clone at `folder`, or none where it
/// holds none or git gives no answer.
pub fn head(run: &dyn Run, folder: &Path, branch: &str) -> Option<String> {
    let local = format!("refs/heads/{branch}");
    let arguments = ["for-each-ref", "--format=%(objectname)", &local];
    let head = asked(run, folder, "git for-each-ref", &arguments)?;
    head.lines().next().map(str::to_owned)
}

/// Whether the commit `head` holds each commit of `landings`, by the clone at
/// `folder`; none where git gives no answer, as where the clone lacks one of
/// them.
pub fn holds(run: &dyn Run, folder: &Path, head: &str, landings: &[&str]) -> Option<bool> {
    if landings.is_empty() {
        return Some(true);
    }
    let mut arguments = vec!["rev-list", "--max-count=1"];
    arguments.extend(landings);
    arguments.extend(["--not", head, "--"]);
    let past = asked(run, folder, "git rev-list", &arguments)?;
    Some(past.trim().is_empty())
}

/// What git prints for `arguments` in `folder`, or none where it does not
/// run, does not end in time, fails, or prints more than a call keeps.
fn asked(run: &dyn Run, folder: &Path, what: &str, arguments: &[&str]) -> Option<String> {
    let mut command = Command::new(GIT);
    command.arg("-C").arg(folder).args(arguments);
    let ended = run
        .output(Call::new(what, command, TRY_FOR), &Halt::default())
        .ok()?;
    let is_whole = ended.stopped.is_none() && !ended.stdout_cut;
    let is_done = is_whole && ended.status.is_some_and(|status| status.success());
    is_done.then(|| String::from_utf8_lossy(&ended.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;
    use weir_resident::children::Direct;

    use super::*;

    /// A repository in a scratch folder, on the branch `main` with one
    /// commit, and the child call that runs git in it.
    struct Repository {
        folder: TempDir,
        _state: TempDir,
        run: Direct,
    }

    impl Repository {
        fn new() -> Repository {
            let state = TempDir::new().unwrap();
            let run = Direct::new(state.path()).unwrap();
            let repository = Repository {
                folder: TempDir::new().unwrap(),
                _state: state,
                run,
            };
            repository.git(&["init", "--quiet", "--initial-branch=main"]);
            repository.commits("chore: begin");
            repository
        }

        /// Runs git with no settings of the host's, and gives what it prints.
        fn git(&self, arguments: &[&str]) -> String {
            let output = Command::new(GIT)
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .arg("-C")
                .arg(self.folder.path())
                .args(["-c", "user.name=A", "-c", "user.email=a@example.com"])
                .args(arguments)
                .output()
                .unwrap();
            assert!(output.status.success(), "{arguments:?}: {output:?}");
            String::from_utf8(output.stdout).unwrap().trim().to_owned()
        }

        /// Commits `subject`, and gives the commit's hash.
        fn commits(&self, subject: &str) -> String {
            self.git(&["commit", "--quiet", "--allow-empty", "-m", subject]);
            self.git(&["rev-parse", "HEAD"])
        }

        /// The subjects past `from` up to the branch's head.
        fn since(&self, from: Option<&str>, base: &str) -> Option<Vec<String>> {
            let span = Span {
                from: from.map(str::to_owned),
                head: self.git(&["rev-parse", "HEAD"]),
            };
            let commits = new(&self.run, self.folder.path(), base, &span)?;
            Some(commits.into_iter().map(|each| each.subject).collect())
        }
    }

    #[test]
    fn the_commits_oldest_first() {
        let repository = Repository::new();
        repository.git(&["switch", "--quiet", "--create", "change/a"]);
        let first = repository.commits("test: greet a friend");
        let second = repository.commits("feat: say hello friend");
        let span = Span {
            from: None,
            head: second.clone(),
        };
        let commit = |hash: &str, subject: &str| Commit {
            hash: hash.to_owned(),
            subject: subject.to_owned(),
        };
        assert_eq!(
            new(&repository.run, repository.folder.path(), "main", &span),
            Some(vec![
                commit(&first, "test: greet a friend"),
                commit(&second, "feat: say hello friend"),
            ])
        );
        let past = repository.since(Some(&first), "main");
        assert_eq!(past.unwrap(), ["feat: say hello friend"]);
    }

    /// A merge of the base brings two commits of another unit, and the
    /// agent then makes one: the agent's alone is new.
    #[test]
    fn a_merge_of_the_base() {
        let repository = Repository::new();
        repository.git(&["switch", "--quiet", "--create", "change/a"]);
        let from = repository.commits("feat: before");
        repository.git(&["switch", "--quiet", "main"]);
        repository.commits("feat: another's first");
        repository.commits("feat: another's second");
        repository.git(&["switch", "--quiet", "change/a"]);
        repository.git(&["merge", "--quiet", "--no-ff", "-m", "Merge main", "main"]);
        assert_eq!(repository.since(Some(&from), "main").unwrap(), [""; 0]);
        repository.commits("feat: its own");
        let past = repository.since(Some(&from), "main");
        assert_eq!(past.unwrap(), ["feat: its own"]);
    }

    #[test]
    fn a_base_that_only_origin_has_and_one_that_none_has() {
        let repository = Repository::new();
        repository.git(&["update-ref", "refs/remotes/origin/bolt/b", "HEAD"]);
        repository.commits("feat: say hello");
        let since = |base: &str| repository.since(None, base);
        assert_eq!(since("bolt/b").unwrap(), ["feat: say hello"]);
        assert_eq!(since("bolt/unknown"), None);
    }

    /// A branch set back to its first landing holds that one and not the
    /// second, and git does not answer for a commit that the clone lacks.
    #[test]
    fn the_landings_that_a_head_holds() {
        let repository = Repository::new();
        let first = repository.commits("feat: first");
        let second = repository.commits("feat: second");
        let holds = |head: &str, landings: &[&str]| {
            super::holds(&repository.run, repository.folder.path(), head, landings)
        };
        assert_eq!(holds(&second, &[&first, &second]), Some(true));
        assert_eq!(holds(&first, &[&first]), Some(true));
        assert_eq!(holds(&first, &[&first, &second]), Some(false));
        assert_eq!(holds(&first, &[]), Some(true));
        assert_eq!(holds(&first, &[&"a".repeat(40)]), None);
    }

    #[test]
    fn a_subject_with_an_escape_sequence() {
        let repository = Repository::new();
        let from = repository.commits("feat: before");
        repository.git(&["branch", "base", "HEAD"]);
        repository.commits("feat: \u{1b}[31mred\u{7}");
        let past = repository.since(Some(&from), "base");
        assert_eq!(past.unwrap(), ["feat: [31mred"]);
    }
}

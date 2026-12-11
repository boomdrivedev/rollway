//! `rollway planning walk` and `rollway planning propose`: a planning run's
//! two command stages, each on the brief that its launch gives as its
//! parameters' file (a-planning-run-is-one-kind-whose-stages-climb-the-ladder;
//! a-planning-launch-reads-the-drive-only-through-its-brief). Each takes
//! its drive from the brief alone, reads the drive's store once, and
//! commits its one file in the folder that it runs in.

use std::path::{Path, PathBuf};

use serde_json::json;
use time::OffsetDateTime;
use weir_resident::store::DriveId;

use super::{Answer, Outcome, Refused};
use crate::planning::brief::{self, Brief};
use crate::planning::commit::{self, QUESTIONS};
use crate::planning::walk;
use crate::store::DriveStore;

/// What a planning command reads from the host beside its brief.
pub struct Planning {
    /// The folder that the command runs in, the place's tree.
    pub folder: PathBuf,
    /// The store of the drive that a brief names, made once the brief
    /// reads.
    pub stores: Box<dyn Fn(DriveId) -> DriveStore>,
    /// The clock: the moment now, in UTC.
    pub clock: Box<dyn Fn() -> OffsetDateTime>,
    /// The source of the ids that Rollway gives.
    pub ids: Box<dyn FnMut() -> Result<String, String>>,
    /// The git that commits a run's file.
    pub git: PathBuf,
}

/// The brief of the file `file`, and the store of the drive that it names.
fn briefed(planning: &Planning, file: &Path) -> Result<(Brief, DriveStore), Refused> {
    let text = std::fs::read_to_string(file).map_err(|error| {
        Refused::Words(format!("the brief {} is not read: {error}", file.display()))
    })?;
    let brief = brief::read(&text).map_err(Refused::Words)?;
    let drive = DriveId::new(&brief.drive)
        .map_err(|error| Refused::Words(format!("the brief's drive: {error}")))?;
    let store = (planning.stores)(drive);
    Ok((brief, store))
}

/// `count` of `one`, with its plural where it is not 1.
fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// Walks the brief of the file `file` over the plan that its drive's store
/// holds, and commits the questions, the next elaborations, the claims
/// unplanned and the units in flight to `.rollway-planning/questions.json`.
pub async fn walk(planning: &mut Planning, file: &Path) -> Outcome {
    let (brief, store) = briefed(planning, file)?;
    let (standing, count) = store
        .reading(|reading| Ok((reading.standing()?, reading.count()?)))
        .await
        .map_err(Refused::Words)?;
    let walked = walk::walk(&brief, &standing, count);
    let asked = counted(walked.questions.len(), "question", "questions");
    let committed = commit::committed(
        &planning.git,
        &planning.folder,
        QUESTIONS,
        &walked,
        &format!("ask {asked} of the plan"),
    )
    .map_err(Refused::Words)?;

    let mut text = String::new();
    let mut repositories = Vec::new();
    for repository in &brief.repositories {
        let name = &repository.repository;
        let asked = walked
            .questions
            .iter()
            .filter(|question| question.repository == *name)
            .count();
        text.push_str(&format!(
            "asked {} of {name}\n",
            counted(asked, "question", "questions")
        ));
        repositories.push(json!({"repository": name, "questions": asked}));
    }
    for due in &walked.elaborations {
        text.push_str(&format!(
            "next elaboration of {}, run as {}\n",
            due.intent, due.kind
        ));
    }
    for unplanned in &walked.unplanned {
        text.push_str(&format!(
            "unplanned in {}: {}, as {}\n",
            unplanned.repository, unplanned.claim, unplanned.why
        ));
    }
    for unit in &walked.in_flight {
        text.push_str(&format!(
            "in flight in {}: unit {} names {}, not {}\n",
            unit.repository, unit.unit, unit.names, unit.claim
        ));
    }
    text.push_str(&format!("committed {committed}\n"));
    Ok(Answer {
        text,
        json: json!({
            "repositories": repositories,
            "elaborations": walked.elaborations,
            "unplanned": walked.unplanned,
            "in_flight": walked.in_flight,
            "committed": committed,
        }),
    })
}

/// Proposes from the answers to the walk's questions of the brief of the
/// file `file`.
pub async fn propose(planning: &mut Planning, file: &Path) -> Outcome {
    let (_brief, _store) = briefed(planning, file)?;
    Err(Refused::Words(
        "rollway planning propose writes nothing yet".to_owned(),
    ))
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::process::Command;
    use std::rc::Rc;

    use serde_json::Value;
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::commands::printed;
    use crate::commands::support::{self, NOW};
    use crate::planning::walk::Questions;

    const ROLLWAY: &str = "boomdrivedev/rollway";
    const SIGNS: &str = "members-sign-every-act@0c1d2e3f4a5b";
    const TRUSTS: &str = "a-drive-trusts-its-acts@5e6f7a8b9c0d";

    /// Runs `git` with `args` in `folder`, and gives what it printed.
    fn git(folder: &Path, args: &[&str]) -> String {
        let output = Command::new("git")
            .arg("-C")
            .arg(folder)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }

    /// A scratch git worktree in the kit's state folder, with one commit,
    /// whose own settings name its committer and sign nothing.
    fn worktree(kit: &Kit) -> PathBuf {
        let folder = kit.state().join("place");
        std::fs::create_dir_all(&folder).unwrap();
        git(&folder, &["init", "--quiet", "--initial-branch=plan"]);
        for (key, value) in [
            ("user.name", "Rollway's tests"),
            ("user.email", "tests@rollway.invalid"),
            ("commit.gpgsign", "false"),
        ] {
            git(&folder, &["config", key, value]);
        }
        git(
            &folder,
            &["commit", "--quiet", "--allow-empty", "-m", "chore: start"],
        );
        folder
    }

    /// How many commits the worktree's branch holds.
    fn commits(folder: &Path) -> u32 {
        git(folder, &["rev-list", "--count", "HEAD"])
            .trim()
            .parse()
            .unwrap()
    }

    /// The files of the branch's last commit.
    fn last_files(folder: &Path) -> Vec<String> {
        git(folder, &["show", "--name-only", "--format=", "HEAD"])
            .lines()
            .map(str::to_owned)
            .collect()
    }

    /// The planning host of a test: the worktree `folder`, each drive's
    /// store in the kit's state folder, counting how many it made, the
    /// tests' clock and ids from a counter from `0xe0`.
    fn planning(kit: &Kit, folder: &Path, made: Rc<Cell<u32>>) -> Planning {
        let state = kit.state().to_path_buf();
        let counter = Rc::new(Cell::new(0xe0u32));
        Planning {
            folder: folder.to_path_buf(),
            stores: Box::new(move |drive| {
                made.set(made.get() + 1);
                DriveStore::new(Some(state.clone()), drive, None)
            }),
            clock: Box::new(|| {
                OffsetDateTime::parse(NOW, &time::format_description::well_known::Rfc3339).unwrap()
            }),
            ids: Box::new(move || {
                let n = counter.get();
                counter.set(n + 1);
                Ok(format!("{n:032x}"))
            }),
            git: PathBuf::from("git"),
        }
    }

    /// A brief of the drive `local` with one due repository, `ROLLWAY`,
    /// with one claim that no unit names, and one intent due.
    fn brief() -> Value {
        json!({
            "drive": "local",
            "place": support::PLACE,
            "kinds": ["change", "chore"],
            "repositories": [{
                "repository": ROLLWAY,
                "reasons": [{"why": "not-holding", "link": SIGNS}],
                "claims": [{
                    "claim": SIGNS,
                    "statement": "Each act of a member is signed by their key.",
                    "held": false,
                    "intents": [{"intent": TRUSTS, "state": "in-progress"}],
                }],
            }],
            "intents": [{"intent": TRUSTS, "state": "in-progress", "kind": "research"}],
        })
    }

    /// Writes `brief` as the launch's parameters' file in the kit's state
    /// folder, beside the worktree.
    fn params(kit: &Kit, brief: &Value) -> PathBuf {
        let file = kit.state().join("params.json");
        std::fs::write(&file, brief.to_string()).unwrap();
        file
    }

    /// The walk in a git worktree on a brief with one due repository: one
    /// new commit, which holds `.rollway-planning/questions.json` alone,
    /// the questions that it holds, and exit 0.
    #[test]
    fn the_questions_committed() {
        kit::run(Setup::default(), |kit| async move {
            let folder = worktree(&kit);
            let made = Rc::new(Cell::new(0));
            let mut host = planning(&kit, &folder, made.clone());
            let file = params(&kit, &brief());
            let outcome = walk(&mut host, &file).await;
            let shown = printed(&outcome, false);
            assert_eq!(shown.exit, 0, "{shown:?}");
            assert_eq!(
                shown.stdout,
                format!(
                    "asked 1 question of {ROLLWAY}\n\
                     next elaboration of {TRUSTS}, run as research\n\
                     committed .rollway-planning/questions.json\n"
                )
            );
            assert_eq!(made.get(), 1);
            assert_eq!(commits(&folder), 2);
            assert_eq!(last_files(&folder), [".rollway-planning/questions.json"]);
            let subject = git(&folder, &["log", "-1", "--format=%s"]);
            assert_eq!(
                subject.trim(),
                "chore(planning): ask 1 question of the plan"
            );
            let questions: Questions = serde_json::from_str(
                &std::fs::read_to_string(folder.join(".rollway-planning/questions.json")).unwrap(),
            )
            .unwrap();
            assert_eq!(questions.drive, "local");
            assert_eq!(questions.questions.len(), 1);
            assert_eq!(questions.questions[0].claim, SIGNS);
            assert_eq!(questions.elaborations.len(), 1);
            assert_eq!(git(&folder, &["status", "--porcelain"]), "");
        });
    }

    /// A brief that names no drive: exit 1 naming `drive`, no store made,
    /// and no new commit.
    #[test]
    fn a_brief_that_names_no_drive() {
        kit::run(Setup::default(), |kit| async move {
            let folder = worktree(&kit);
            let made = Rc::new(Cell::new(0));
            let mut host = planning(&kit, &folder, made.clone());
            let mut nameless = brief();
            nameless.as_object_mut().unwrap().remove("drive");
            let file = params(&kit, &nameless);
            let outcome = walk(&mut host, &file).await;
            let shown = printed(&outcome, false);
            assert_eq!(shown.exit, 1);
            assert!(shown.stderr.contains("`drive`"), "{}", shown.stderr);
            assert_eq!(made.get(), 0);
            assert_eq!(commits(&folder), 1);
            assert!(!folder.join(".rollway-planning").exists());
        });
    }
}

//! What the commands read of the resident on one drive: why it starts no run now, in
//! `host.json` of the drive's run folder. The file stands while the drive's runs end
//! soon, or while a `host.toml` of the computer does not read, and goes once runs go
//! well. What a killed resident left says nothing: a reader looks first whether one
//! runs ([`super::lock::is_running`]), and a new one begins by putting the file right.

use std::io;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use super::log::told;
use crate::background::Folder;
use crate::commands::moment;

/// Why the resident starts no run on a drive now, each moment in RFC 3339 in UTC.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Note {
    /// Since when: the start of the first run that ended soon, or the first look that
    /// found a file that does not read.
    pub since_at: Option<String>,
    /// Why the last run ended, or which file does not read and why.
    pub why: Option<String>,
    /// When the next run is started, or none where a file holds each start back.
    pub next_at: Option<String>,
}

impl Note {
    /// The note that nothing goes on since `since` for the reason `why`, which another
    /// program or a file gave, until `next`.
    pub fn of(since: OffsetDateTime, why: &str, next: Option<OffsetDateTime>) -> Note {
        Note {
            since_at: Some(moment(since)),
            why: Some(told(why)),
            next_at: next.map(moment),
        }
    }

    fn file(folder: &Folder) -> PathBuf {
        folder.path().join("host.json")
    }

    /// The note in `folder`, or none where there is none or it does not read.
    pub fn read(folder: &Folder) -> Option<Note> {
        let kept = std::fs::read(Note::file(folder)).ok()?;
        serde_json::from_slice(&kept).ok()
    }

    /// Writes `note` in `folder`, beside its file first, so that no reader sees half of
    /// it; or takes the file away where there is none.
    pub fn keep(folder: &Folder, note: Option<&Note>) -> io::Result<()> {
        let file = Note::file(folder);
        let Some(note) = note else {
            return match std::fs::remove_file(file) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            };
        };
        std::fs::create_dir_all(folder.path())?;
        let beside = file.with_extension("json.new");
        std::fs::write(&beside, serde_json::to_vec(note)?)?;
        std::fs::rename(&beside, &file)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::{json, Value};
    use tokio::sync::watch;
    use weir_resident::kit::{self, Kit, Setup};

    use super::*;
    use crate::commands::follow::world::{Step, World};
    use crate::commands::support::{self, approved, id, no_bolt};
    use crate::drive::local;
    use crate::resident::drive::tests::{hosting, of_status, Kept, Runs, FAILED};

    fn folder(kit: &Kit) -> Folder {
        Folder::of(kit.state(), &local())
    }

    /// The file as it stands, or null where there is none.
    fn written(kit: &Kit) -> Value {
        let file = std::fs::read(Note::file(&folder(kit)));
        file.map_or(Value::Null, |file| serde_json::from_slice(&file).unwrap())
    }

    async fn has_work(kit: &Kit) {
        let host = support::host(kit, "");
        approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
    }

    async fn seconds(seconds: u64) {
        tokio::time::sleep(Duration::from_secs(seconds)).await;
    }

    #[test]
    fn a_note_is_read_as_it_was_written() {
        let scratch = tempfile::tempdir().unwrap();
        let folder = Folder::of(scratch.path(), &local());
        Note::keep(&folder, None).unwrap();
        assert!(!folder.path().exists(), "no note makes no folder");
        assert_eq!(Note::read(&folder), None);

        let since = OffsetDateTime::from_unix_timestamp(1_796_115_600).unwrap();
        let next = since + Duration::from_secs(600);
        let secret = format!("401 with ghp_{}", "a1B2".repeat(9));
        for (why, kept) in [
            ("git is\nnot there", "git is not there"),
            (&*secret, "its reason holds a secret"),
        ] {
            let note = Note::of(since, why, Some(next));
            Note::keep(&folder, Some(&note)).unwrap();
            assert_eq!(Note::read(&folder), Some(note));
            let text = std::fs::read_to_string(Note::file(&folder)).unwrap();
            let text: Value = serde_json::from_str(&text).unwrap();
            let expected = json!({
                "since_at": "2026-12-01T09:00:00Z", "why": kept, "next_at": "2026-12-01T09:10:00Z",
            });
            assert_eq!(text, expected);
        }
        let files = std::fs::read_dir(folder.path()).unwrap();
        assert_eq!(files.count(), 1, "nothing stays beside it");

        std::fs::write(Note::file(&folder), "{\"since_at\": ").unwrap();
        assert_eq!(Note::read(&folder), None);
        Note::keep(&folder, None).unwrap();
        assert!(!Note::file(&folder).exists());
    }

    /// Runs that end soon have a note since the start of the first, with the last
    /// one's reason and the next start; one that goes well takes it away, and so does a
    /// new resident with what an older one left.
    #[test]
    fn the_note_of_runs_that_end_soon() {
        kit::run(Setup::default(), |kit| async move {
            has_work(&kit).await;
            let stale = Note::of(kit.clock().now(), "an older one", None);
            Note::keep(&folder(&kit), Some(&stale)).unwrap();
            let world = World::default();
            let ends = Runs::of(&kit, &world);
            let runs = ends
                .clone()
                .doing(move |runs, drive| match runs.drives().len() {
                    1 => Ok(of_status(9, "")),
                    2 | 3 => Ok(of_status(FAILED, "git is not there")),
                    _ => runs.follows(drive),
                });
            world.goes("chore--tidy", &[Step::Done]);
            let (_reads, unread) = watch::channel(Vec::new());
            let start = kit.clock().now();
            let at = |seconds: u64| moment(start + Duration::from_secs(seconds));
            let quit = kit.tasks().token().child_token();
            let keeps = hosting(&kit, &runs, &Kept::default()).await;
            let keeps = keeps.keep(local(), unread, quit);
            kit.tasks().spawn(|_| keeps);
            seconds(1).await;
            let first = json!({
                "since_at": at(0), "why": "it was ended by signal 9", "next_at": at(60),
            });
            assert_eq!(written(&kit), first);
            seconds(60).await;
            let second = json!({
                "since_at": at(0), "why": "git is not there", "next_at": at(180),
            });
            assert_eq!(written(&kit), second);
            seconds(120).await;
            assert_eq!(written(&kit)["next_at"], at(420));
            seconds(240).await;
            assert_eq!(runs.drives().len(), 4);
            assert_eq!(written(&kit), Value::Null);
        });
    }

    /// While a `host.toml` does not read, the note names it since the first look, with
    /// no next start, and goes at its mend. A drive with no store gets none.
    #[test]
    fn the_note_of_a_file_that_does_not_read() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::default();
            let runs = Runs::of(&kit, &world);
            let why = "/a/host.toml does not read: no `=`";
            let (reads, unread) = watch::channel(vec![why.to_owned()]);
            let hosting = hosting(&kit, &runs, &Kept::default()).await;
            let start = moment(kit.clock().now());
            for has_store in [false, true] {
                if has_store {
                    has_work(&kit).await;
                }
                let quit = kit.tasks().token().child_token();
                let keeps = hosting.clone().keep(local(), unread.clone(), quit.clone());
                let keeps = kit.tasks().spawn(|_| keeps);
                seconds(1).await;
                if has_store {
                    // Its clock begins at the second round.
                    let since = written(&kit)["since_at"].clone();
                    assert_ne!(since, json!(start));
                    seconds(120).await;
                    let expected = json!({"since_at": since, "why": why, "next_at": null});
                    assert_eq!(written(&kit), expected);
                    world.goes("chore--tidy", &[Step::Done]);
                    reads.send(Vec::new()).unwrap();
                    seconds(1).await;
                    assert_eq!(written(&kit), Value::Null);
                    assert_eq!(runs.drives(), ["local"]);
                } else {
                    assert!(!folder(&kit).path().exists());
                }
                quit.cancel();
                keeps.await.unwrap();
            }
        });
    }
}

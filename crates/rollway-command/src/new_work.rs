//! Whether new work may start in a drive: the one question that Rollway asks of the
//! computer, and the words of each answer but yes. While a drive joins a cloud, its
//! work under way finishes first, and nothing new starts
//! (a-drive-joins-the-cloud-by-turning-on-its-sync). Weir owns the answer, so Rollway
//! reads no mark in a `host.toml` itself
//! (every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use rollway_rules::{held_back, NewWork, Standing, Unit};
use serde_json::{json, Value};
use time::{OffsetDateTime, UtcOffset};
use weir_resident::store::DriveId;

use crate::commands::{moment, when};
use crate::resident::log::told;

/// Says whether new work may start in a drive.
pub type AskNewWork = Arc<dyn Fn(&DriveId) -> NewWork + Send + Sync>;

/// The answer of this computer, whose `host.toml` files lie in `folder`.
pub fn of_computer(folder: PathBuf) -> AskNewWork {
    Arc::new(move |drive| answer(&folder, drive))
}

fn answer(_folder: &Path, _drive: &DriveId) -> NewWork {
    NewWork::Starts // The line that Weir's answer replaces.
}

/// The moment that a person reads, and the offset of their time of day.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Now {
    pub(crate) at: OffsetDateTime,
    pub(crate) offset: Option<UtcOffset>,
}

impl Now {
    fn says(self, since: OffsetDateTime) -> String {
        when(since, self.at, self.offset)
    }
}

/// `why` as a person reads it within a sentence. A file or another program gave it, so
/// it is repeated with no secret (no-tool-repeats-a-secret-or-a-private-name).
fn reason(why: &str) -> String {
    told(why).trim_end_matches('.').to_owned()
}

/// Why a command that would start new work is refused, or none where it may start.
pub(crate) fn refusal(new_work: &NewWork) -> Option<String> {
    match new_work {
        NewWork::Starts => None,
        NewWork::Joining { .. } => {
            Some("This drive is joining a cloud. New work starts there.".to_owned())
        }
        NewWork::Unknown { why } => Some(format!(
            "It is not known whether this drive is joining a cloud, so nothing new starts: {}.",
            reason(why)
        )),
    }
}

/// What the plan and the status say of the drive, or none where new work may start.
pub(crate) fn of_drive(new_work: &NewWork, now: Now) -> Option<String> {
    match new_work {
        NewWork::Starts => None,
        NewWork::Joining { since } => Some(format!(
            "This drive is joining a cloud since {}. What has started goes on, and nothing new starts here.",
            now.says(*since)
        )),
        NewWork::Unknown { why } => Some(format!(
            "What has started goes on, and nothing new starts here: it is not known whether this drive is joining a cloud: {}.",
            reason(why)
        )),
    }
}

/// What a unit says that waits for the answer alone, or none where new work may start.
pub(crate) fn wait(new_work: &NewWork) -> Option<String> {
    match new_work {
        NewWork::Starts => None,
        NewWork::Joining { .. } => Some("waits for this drive to join a cloud".to_owned()),
        NewWork::Unknown { why } => Some(format!(
            "waits until it is known whether this drive is joining a cloud: {}",
            reason(why)
        )),
    }
}

/// [`wait`] of `unit` of `standing`, or none where it waits for something else, or for
/// nothing.
pub(crate) fn why_waits(standing: &Standing, unit: &Unit) -> Option<String> {
    let mut held = held_back(standing).into_iter();
    held.find(|each| each.id == unit.id)?;
    wait(&standing.new_work)
}

/// What a yes says that starts nothing yet, or none where new work may start.
pub(crate) fn not_yet(new_work: &NewWork, now: Now) -> Option<String> {
    let why = held(new_work, now)?;
    Some(format!("Nothing new starts yet: {why}."))
}

/// Why nothing new starts, as a part of a sentence, or none where it may.
pub(crate) fn held(new_work: &NewWork, now: Now) -> Option<String> {
    match new_work {
        NewWork::Starts => None,
        NewWork::Joining { since } => Some(format!(
            "this drive is joining a cloud since {}",
            now.says(*since)
        )),
        NewWork::Unknown { why } => Some(format!(
            "it is not known whether this drive is joining a cloud: {}",
            reason(why)
        )),
    }
}

/// The answer as JSON.
pub(crate) fn json(new_work: &NewWork) -> Value {
    let (since, why) = match new_work {
        NewWork::Starts => (None, None),
        NewWork::Joining { since } => (Some(moment(since.to_offset(UtcOffset::UTC))), None),
        NewWork::Unknown { why } => (None, Some(told(why))),
    };
    json!({
        "starts": *new_work == NewWork::Starts,
        "joining_since_at": since,
        "why": why,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use time::format_description::well_known::Rfc3339;
    use weir_resident::kit::{self, Setup};

    use super::*;
    use crate::commands::support;
    use crate::drive::local;
    use crate::store::open::tests::{accounts, attach, build, ROLLWAYS};
    use crate::store::DriveStore;

    fn at(moment: &str) -> OffsetDateTime {
        OffsetDateTime::parse(moment, &Rfc3339).unwrap()
    }

    /// Two hours east of UTC, at noon there.
    fn noon() -> Now {
        Now {
            at: at("2026-12-10T10:00:00Z"),
            offset: Some(UtcOffset::from_hms(2, 0, 0).unwrap()),
        }
    }

    #[test]
    fn where_new_work_may_start_there_are_no_words() {
        let starts = NewWork::Starts;
        assert_eq!(refusal(&starts), None);
        assert_eq!(of_drive(&starts, noon()), None);
        assert_eq!(wait(&starts), None);
        assert_eq!(not_yet(&starts, noon()), None);
        assert_eq!(held(&starts, noon()), None);
        let json = json(&starts);
        assert_eq!(
            json,
            json!({"starts": true, "joining_since_at": null, "why": null})
        );
    }

    #[test]
    fn a_join_of_today_and_one_of_another_day() {
        for (since, words) in [
            ("2026-12-10T07:15:00Z", "9:15 AM"),
            ("2026-12-09T07:15:00Z", "9:15 AM on 9 December"),
        ] {
            let joining = NewWork::Joining { since: at(since) };
            assert_eq!(
                refusal(&joining).unwrap(),
                "This drive is joining a cloud. New work starts there."
            );
            assert_eq!(
                of_drive(&joining, noon()).unwrap(),
                format!("This drive is joining a cloud since {words}. What has started goes on, and nothing new starts here.")
            );
            assert_eq!(
                wait(&joining).unwrap(),
                "waits for this drive to join a cloud"
            );
            assert_eq!(
                not_yet(&joining, noon()).unwrap(),
                format!("Nothing new starts yet: this drive is joining a cloud since {words}.")
            );
            assert_eq!(
                json(&joining),
                json!({"starts": false, "joining_since_at": since, "why": null})
            );
        }
    }

    /// The JSON gives the time in UTC, whatever offset the answer has.
    #[test]
    fn a_time_of_another_offset() {
        let joining = NewWork::Joining {
            since: at("2026-12-10T09:15:00+02:00"),
        };
        assert_eq!(json(&joining)["joining_since_at"], "2026-12-10T07:15:00Z");
    }

    #[test]
    fn an_answer_that_is_not_known_says_why_and_no_secret() {
        let unknown = |why: &str| NewWork::Unknown {
            why: why.to_owned(),
        };
        let all = |new_work: &NewWork| {
            [
                refusal(new_work).unwrap(),
                of_drive(new_work, noon()).unwrap(),
                wait(new_work).unwrap(),
                not_yet(new_work, noon()).unwrap(),
                held(new_work, noon()).unwrap(),
                json(new_work)["why"].as_str().unwrap().to_owned(),
            ]
        };
        for words in all(&unknown("host.toml does not read.")) {
            assert!(words.contains("host.toml does not read"), "{words}");
            assert!(!words.contains(".."), "{words}");
        }
        let secret = format!("ghp_{}", "a1B2".repeat(9));
        for words in all(&unknown(&format!("401 with {secret}"))) {
            assert!(words.contains("its reason holds a secret"), "{words}");
            assert!(!words.contains(&secret), "{words}");
        }
    }

    /// The broker of a drive with the cloud starts its work, so nobody is asked there.
    #[test]
    fn a_drive_with_the_cloud_asks_nobody() {
        kit::run(Setup::default(), |kit| async move {
            let asked = Arc::new(AtomicUsize::new(0));
            let counts = asked.clone();
            let mut host = support::host(&kit, "");
            host.new_work = Arc::new(move |_| {
                counts.fetch_add(1, Ordering::Relaxed);
                NewWork::Joining { since: noon().at }
            });
            assert_ne!(host.new_work(), NewWork::Starts);
            assert_eq!(asked.load(Ordering::Relaxed), 1);

            let folder = kit.state().join("accounts");
            attach(&folder, "acc-a", &[(local().as_str(), ROLLWAYS)]);
            let (data, state) = (kit.data().to_path_buf(), kit.state().to_path_buf());
            let accounts = Some(accounts(&folder));
            host.store = DriveStore::new(Some(data), Some(state), local(), accounts, build());
            assert!(host.store.syncing().is_some());
            assert_eq!(host.new_work(), NewWork::Starts);
            assert_eq!(asked.load(Ordering::Relaxed), 1);
        });
    }
}

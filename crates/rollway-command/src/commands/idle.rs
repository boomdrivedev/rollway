//! What each command that reads the drive says first where approved work is
//! left and nothing runs it, as after a restart of the computer or the
//! death of the drive's run ([`crate::background`]): since when nothing
//! runs, how much waits for a run, and the command that starts the resident,
//! which starts one. The plan
//! gives it as the first of what waits for the person, and the plan and the
//! list of the proposals give the same as JSON.
//!
//! A run that dies says nothing, so the moment is the last at which its
//! lock was seen in use.

use rollway_rules::{for_a_run, Standing};
use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::{OffsetDateTime, UtcOffset};
use weir_terminal::Weight;

use super::amendments;
use super::follow::{Change, What};
use super::{is_kept, moment, time_of_day, Host, Refused, RESIDENT};
use crate::pages;
use crate::resident::note::Note;

/// Whether a run is at work on the drive, and the approved work that waits
/// for one.
pub(super) struct Idle {
    at_work: bool,
    /// When something last ran on the drive, or none where nothing did, or
    /// where a run is at work.
    since: Option<OffsetDateTime>,
    /// How many queued units have their turn.
    with_turn: usize,
    /// How many units have started and not ended.
    started: usize,
    /// How many bolts have ended units and a merge that is let through.
    merges: usize,
    /// What the resident says of the drive, which goes on with what is left by itself:
    /// none where no resident runs, and an empty note where the drive's runs go well.
    resident: Option<Note>,
}

impl Idle {
    /// What runs on the drive of `host`, whose plan is that of `standing`:
    /// None on a drive with the cloud, which runs its work itself.
    pub(super) fn of(host: &Host, standing: &Standing) -> Option<Idle> {
        if host.store.syncing().is_some() {
            return None;
        }
        let folder = host.store.run().ok();
        let at_work = folder.as_ref().is_some_and(|folder| folder.is_held());
        let last = folder.filter(|_| !at_work);
        let resident = is_kept(host).then(|| {
            let note = last.as_ref().and_then(Note::read);
            note.unwrap_or_default()
        });
        // These three turn on no place: any approval of a manual bolt counts.
        let left = for_a_run(standing, &[]);
        Some(Idle {
            at_work,
            since: last.and_then(|folder| folder.last_held()),
            with_turn: left.with_turn,
            started: left.started,
            merges: left.merges,
            resident,
        })
    }

    /// [`Idle::of`] the plan as the host's store holds it now.
    pub(super) async fn read(host: &Host) -> Result<Option<Idle>, Refused> {
        if host.store.syncing().is_some() {
            return Ok(None);
        }
        let read = host.store.reading(|reading| reading.standing());
        let standing = read.await.map_err(Refused::Words)?;
        let known = amendments::known(host, &standing).await?;
        Ok(Idle::of(host, &known.standing))
    }

    /// Whether approved work is left and nothing runs it.
    fn is_left(&self) -> bool {
        !self.at_work && self.with_turn + self.started + self.merges > 0
    }

    /// Whether a person is to start what is left.
    fn waits_for_a_person(&self) -> bool {
        self.is_left() && self.resident.is_none()
    }

    /// That nothing runs and what waits for a run, with no full stop, or none
    /// where a run is at work, no approved work is left or the resident runs.
    pub(super) fn words(&self, host: &Host) -> Option<String> {
        if !self.waits_for_a_person() {
            return None;
        }
        let since = self.since.map(|since| {
            let since = when(since, (host.clock)(), host.offset);
            format!(" since {since}")
        });
        let units = self.with_turn + self.started;
        let wait = if units + self.merges == 1 {
            "waits"
        } else {
            "wait"
        };
        Some(format!(
            "Nothing runs on this drive{}, and {} {wait} for it",
            since.unwrap_or_default(),
            self.left()
        ))
    }

    /// How many units and bolts are left, such as `2 units and 1 bolt`.
    fn left(&self) -> String {
        let of = |count: usize, one: &str| match count {
            0 => None,
            1 => Some(format!("1 {one}")),
            more => Some(format!("{more} {one}s")),
        };
        let units = self.with_turn + self.started;
        let left = [of(units, "unit"), of(self.merges, "bolt")];
        let left: Vec<String> = left.into_iter().flatten().collect();
        left.join(" and ")
    }

    /// The first record of a run that the resident starts, which goes on with this
    /// after a pause: since when nothing ran, and with how much the run goes on.
    /// None where no approved work is left, and where nothing ever ran.
    pub(super) fn went_on(&self, host: &Host) -> Option<Change> {
        let since = self.since.filter(|_| self.is_left())?;
        let now = (host.clock)();
        let mut change = Change::of("", "", What::WentOn).with_words(format!(
            "Nothing ran on this drive since {}. Rollway went on with {} by itself.",
            when(since, now, host.offset),
            self.left()
        ));
        change.since_at = Some(moment(since));
        change.shown.at = Some(moment(now));
        Some(change)
    }

    /// Tells the person at once where approved work is left and nothing runs
    /// it, with the command that starts the resident.
    pub(super) fn tell(&self, host: &Host) {
        if let Some(words) = self.words(host) {
            let start = pages::command(&format!("{words}. Start it: "), RESIDENT);
            (host.warn)(&pages::one(start.label_weight(Weight::Bold)));
        }
    }

    pub(super) fn json(&self) -> Value {
        let next: Vec<&str> = self
            .waits_for_a_person()
            .then_some(RESIDENT)
            .into_iter()
            .collect();
        json!({
            "at_work": self.at_work,
            "since_at": self.since.map(moment),
            "with_turn": self.with_turn,
            "started": self.started,
            "merges": self.merges,
            "next": next,
            "resident": self.resident,
        })
    }

    /// Why the resident starts no run now, as sentences: since when and why each run
    /// ends at once, with the next try, or which file is to read first. None where no
    /// resident runs, a run is at work or the drive's runs go well.
    pub(super) fn held_back(&self, host: &Host) -> Option<String> {
        words_of(self.resident.as_ref()?, host)
    }
}

/// [`Idle::held_back`] of the drive of `host`, for a command that does not read the plan.
pub(super) fn held_back(host: &Host) -> Option<String> {
    let folder = host.store.run().ok()?;
    if folder.is_held() || !is_kept(host) {
        return None;
    }
    words_of(&Note::read(&folder)?, host)
}

/// What `note` says, or none where it says nothing.
fn words_of(note: &Note, host: &Host) -> Option<String> {
    let why = note.why.as_deref()?.trim_end_matches('.');
    let time = |at: &Option<String>| {
        let at = OffsetDateTime::parse(at.as_deref()?, &Rfc3339).ok()?;
        Some(when(at, (host.clock)(), host.offset))
    };
    Some(match (time(&note.since_at), time(&note.next_at)) {
        (Some(since), Some(next)) => {
            format!("Rollway's run ends at once since {since}: {why}. The next try is at {next}.")
        }
        _ => format!("Rollway starts nothing until this file reads: {why}."),
    })
}

/// The time of day of `at` on a clock at `offset`, with its day where that
/// is not the day of `now`.
pub(crate) fn when(at: OffsetDateTime, now: OffsetDateTime, offset: Option<UtcOffset>) -> String {
    let time = time_of_day(at, offset);
    let day = |of: OffsetDateTime| of.to_offset(offset.unwrap_or(UtcOffset::UTC)).date();
    let date = day(at);
    if date == day(now) {
        time
    } else {
        format!("{time} on {} {}", date.day(), date.month())
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use weir_resident::kit::{self, Setup};

    use super::*;
    use crate::commands::proposals::proposals;
    use crate::commands::status::status;
    use crate::commands::support::{self, id, no_bolt};

    /// The line begins with `Nothing` in each look: bold with its command
    /// where the look has color, and with no code where it has none.
    #[test]
    fn the_line_that_nothing_runs_has_no_color() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let units = [no_bolt(&id(0xc1), "tidy"), no_bolt(&id(0xc2), "sweep")];
            support::approved(&host, id(0xa1), &[], &units).await;
            let told = Rc::new(RefCell::new(Vec::new()));
            let kept = Rc::clone(&told);
            host.warn = Box::new(move |page| kept.borrow_mut().push(page.clone()));
            let idle = Idle::read(&host).await.unwrap().unwrap();
            idle.tell(&host);
            let told = told.take();
            let words = "Nothing runs on this drive, and 2 units wait for it.";
            let start = "rollway host";
            assert_eq!(
                support::tagged(&told, 96),
                format!(" <bold>{words} Start it: </><cyan>{start}</>\n")
            );
            let plain = support::plain(&told);
            assert!(plain.starts_with(" Nothing runs"), "{plain}");
            assert!(!plain.contains('\u{1b}'), "{plain:?}");
        });
    }

    /// The resident goes on with each drive of the computer, so its command names none
    /// where the command that says it was given one.
    #[test]
    fn nothing_runs_on_a_named_drive() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            support::approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            host.store = host.store.clone().naming(Some(crate::drive::local()));
            let follow = crate::commands::next_command(&host, crate::commands::FOLLOW);
            assert!(follow.contains("--drive"), "{follow}");
            let warned = support::warned(&mut host);
            let idle = Idle::read(&host).await.unwrap().unwrap();
            idle.tell(&host);
            let words = "Nothing runs on this drive, and 1 unit waits for it.";
            assert_eq!(warned.take(), format!("{words} Start it: rollway host\n"));
            assert_eq!(idle.json()["next"], json!(["rollway host"]));
        });
    }

    /// Work that nothing runs waits for no person where the resident goes on with it.
    #[test]
    fn nothing_is_said_of_a_run_while_the_resident_runs() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            support::approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let warned = support::warned(&mut host);
            for is_kept in [false, true] {
                let _resident = match is_kept {
                    true => Some(support::resident(&host).await),
                    false => None,
                };
                let idle = Idle::read(&host).await.unwrap().unwrap();
                idle.tell(&host);
                let words = "Nothing runs on this drive, and 1 unit waits for it.";
                let start = format!("{words} Start it: rollway host\n");
                assert_eq!(warned.take(), if is_kept { "" } else { &start });
                let json = idle.json();
                let next: &[&str] = if is_kept { &[] } else { &["rollway host"] };
                assert_eq!(json["next"], json!(next));
                assert_eq!(
                    (&json["at_work"], &json["with_turn"]),
                    (&json!(false), &json!(1))
                );
            }
        });
    }

    /// The status of a drive that joins says so first, with the day where the join began
    /// on another. Its unit waits for the join and not for a run.
    #[test]
    fn a_status_whose_unit_waits_for_a_join() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let units = [
                no_bolt(&id(0xc1), "tidy"),
                support::unit(&id(0xc2), None, "next", &[&id(0xc1)]),
            ];
            support::approved(&host, id(0xa1), &[], &units).await;
            let warned = support::warned(&mut host);
            for (new_work, since) in [
                (support::joining(), "8:15 AM UTC"),
                (
                    support::joining_since(support::JOINED_BEFORE),
                    "8:15 AM UTC on 10 December",
                ),
            ] {
                support::new_work(&mut host, new_work);
                let shown = status(&mut host).await.unwrap();
                assert_eq!(
                    shown.text(),
                    format!(
                        "This drive is joining a cloud since {since}. What has started goes on, \
                         and nothing new starts here. nothing came back \
                         waited tidy since 9:00 AM UTC on 10 December, for the drive's join to a cloud \
                         waited next since 9:00 AM UTC on 10 December, for tidy \
                         queued tidy waits for this drive to join a cloud \
                         queued next waits for tidy"
                    )
                );
                assert_eq!(warned.take(), "");
                assert_eq!(shown.json["run"]["with_turn"], 0);
                assert_eq!(shown.json["run"]["next"], json!([]));
                let queued = &shown.json["queued"];
                assert_eq!(queued[0]["waits_for_join"], true);
                assert_eq!(queued[0]["waits"], json!([]));
                assert_eq!(queued[1]["waits_for_join"], false);
                assert_eq!(queued[1]["waits"], json!(["tidy"]));
            }
        });
    }

    /// What the resident noted of the drive, as a sentence and as the JSON of the
    /// status and the proposals; and nothing of it with no resident or beside a run.
    #[test]
    fn a_drive_whose_run_ends_soon() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            support::approved(&host, id(0xa1), &[], &[no_bolt(&id(0xc1), "tidy")]).await;
            let folder = host.store.run().unwrap();
            let at = |text: &str| OffsetDateTime::parse(text, &Rfc3339).unwrap();
            let since = at("2026-12-11T08:51:00Z");
            let none = json!({"since_at": null, "why": null, "next_at": null});
            let file = "/a/host.toml: it is not TOML";
            let cases = [
                (None, None, none.clone()),
                (
                    Some(Note::of(
                        since,
                        "git is not there",
                        Some(at("2026-12-11T09:01:00Z")),
                    )),
                    Some(
                        "Rollway's run ends at once since 8:51 AM UTC: git is not there. \
                         The next try is at 9:01 AM UTC.",
                    ),
                    json!({
                        "since_at": "2026-12-11T08:51:00Z",
                        "why": "git is not there",
                        "next_at": "2026-12-11T09:01:00Z",
                    }),
                ),
                (
                    Some(Note::of(since, file, None)),
                    Some(
                        "Rollway starts nothing until this file reads: \
                         /a/host.toml: it is not TOML.",
                    ),
                    json!({"since_at": "2026-12-11T08:51:00Z", "why": file, "next_at": null}),
                ),
            ];
            for (note, words, expected) in cases {
                Note::keep(&folder, note.as_ref()).unwrap();
                // What a resident left that has ended is nothing that holds now.
                let idle = Idle::read(&host).await.unwrap().unwrap();
                assert_eq!(idle.held_back(&host), None);
                assert_eq!(idle.json()["resident"], json!(null));

                let resident = support::resident(&host).await;
                let idle = Idle::read(&host).await.unwrap().unwrap();
                assert_eq!(idle.held_back(&host).as_deref(), words);
                assert_eq!(idle.json()["resident"], expected);
                let shown = status(&mut host).await.unwrap();
                assert_eq!(shown.json["run"]["resident"], expected);
                let listed = proposals(&mut host, false).await.unwrap();
                assert_eq!(listed.json["run"]["resident"], expected);

                let held = folder.take().await.unwrap();
                let idle = Idle::read(&host).await.unwrap().unwrap();
                assert_eq!(idle.held_back(&host), None);
                assert_eq!(idle.json()["resident"], none);
                drop((held, resident));
            }
        });
    }

    #[test]
    fn a_time_of_today_and_of_another_day() {
        let of = |text: &str| OffsetDateTime::parse(text, &Rfc3339).unwrap();
        let at = of("2026-12-26T20:51:00Z");
        let east = UtcOffset::from_hms(-5, 0, 0).ok();
        assert_eq!(when(at, of("2026-12-27T04:59:00Z"), east), "3:51 PM");
        assert_eq!(
            when(at, of("2026-12-27T05:00:00Z"), east),
            "3:51 PM on 26 December"
        );
        assert_eq!(
            when(at, of("2026-12-27T00:00:00Z"), None),
            "8:51 PM UTC on 26 December"
        );
    }

    /// How much a run went on with, in each of its forms, and nothing of a drive on
    /// which nothing ever ran, or with nothing left.
    #[test]
    fn how_much_a_run_went_on_with() {
        kit::run(Setup::default(), |kit| async move {
            let host = support::host(&kit, "");
            let since = OffsetDateTime::parse(support::NOW, &Rfc3339).unwrap();
            let idle = |with_turn, started, merges| Idle {
                at_work: false,
                since: Some(since),
                with_turn,
                started,
                merges,
                // It is the resident's run that says so.
                resident: Some(Note::default()),
            };
            for (idle, left) in [
                (idle(1, 0, 0), "1 unit"),
                (idle(1, 1, 0), "2 units"),
                (idle(0, 0, 1), "1 bolt"),
                (idle(0, 2, 1), "2 units and 1 bolt"),
            ] {
                let words = idle.went_on(&host).unwrap().words.unwrap();
                let end = format!(". Rollway went on with {left} by itself.");
                assert!(words.ends_with(&end), "{words}");
            }
            assert_eq!(idle(0, 0, 0).went_on(&host), None);
            let never = Idle {
                since: None,
                ..idle(1, 0, 0)
            };
            assert_eq!(never.went_on(&host), None);
        });
    }
}

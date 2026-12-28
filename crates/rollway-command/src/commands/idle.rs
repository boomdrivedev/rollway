//! What each command that reads the drive says first where approved work is
//! left and nothing runs it, as after a restart of the computer or the
//! death of the drive's run ([`crate::background`]): since when nothing
//! runs, how much waits for a run, and the command that starts one. The plan
//! gives it as the first of what waits for the person, and the plan and the
//! list of the proposals give the same as JSON.
//!
//! A run that dies says nothing, so the moment is the last at which its
//! lock was seen in use.

use rollway_rules::{turns, Bolt, Policy, Standing, UnitState};
use serde_json::{json, Value};
use time::{OffsetDateTime, UtcOffset};
use weir_terminal::{Weight, Words};

use super::{moment, next_command, time_of_day, Host, Refused, FOLLOW};
use crate::pages;
use crate::store::acts::Acts;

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
}

impl Idle {
    /// What runs on the drive of `host`, whose plan is that of `standing`:
    /// `acts` says which approvals verify. None on a drive with the cloud,
    /// which runs its work itself.
    pub(super) fn of(host: &Host, standing: &Standing, acts: &Acts) -> Option<Idle> {
        if host.store.syncing().is_some() {
            return None;
        }
        let folder = host.store.run().ok();
        let at_work = folder.as_ref().is_some_and(|folder| folder.is_held());
        let last = folder.filter(|_| !at_work);
        let plan = &standing.plan;
        let is_merged_next = |bolt: &&Bolt| {
            let is_let_through = bolt.policy != Some(Policy::Manual)
                || bolt
                    .approvals
                    .iter()
                    .any(|yes| acts.is_approved(&bolt.bolt, &yes.artifact, &yes.approver));
            bolt.is_open() && !bolt.held && plan.has_ended_units(&bolt.bolt) && is_let_through
        };
        let with_turn = turns(standing).into_iter();
        let started = plan.units.iter();
        Some(Idle {
            at_work,
            since: last.and_then(|folder| folder.last_held()),
            with_turn: with_turn
                .filter(|unit| acts.unverified_unit(&unit.id).is_none())
                .count(),
            started: started
                .filter(|unit| unit.state == UnitState::Started)
                .count(),
            merges: plan.bolts.iter().filter(is_merged_next).count(),
        })
    }

    /// [`Idle::of`] the plan as the host's store holds it now.
    pub(super) async fn read(host: &Host) -> Result<Option<Idle>, Refused> {
        if host.store.syncing().is_some() {
            return Ok(None);
        }
        let read = host.store.reading(|reading| {
            let (standing, acts) = (reading.standing()?, reading.acts()?);
            Ok(Idle::of(host, &standing, &acts))
        });
        read.await.map_err(Refused::Words)
    }

    /// Whether approved work is left and nothing runs it.
    fn is_left(&self) -> bool {
        !self.at_work && self.with_turn + self.started + self.merges > 0
    }

    /// That nothing runs and what waits for a run, with no full stop, or none
    /// where a run is at work or no approved work is left.
    pub(super) fn words(&self, host: &Host) -> Option<String> {
        if !self.is_left() {
            return None;
        }
        let since = self.since.map(|since| {
            let since = when(since, (host.clock)(), host.offset);
            format!(" since {since}")
        });
        let of = |count: usize, one: &str| match count {
            0 => None,
            1 => Some(format!("1 {one}")),
            more => Some(format!("{more} {one}s")),
        };
        let units = self.with_turn + self.started;
        let left = [of(units, "unit"), of(self.merges, "bolt")];
        let left: Vec<String> = left.into_iter().flatten().collect();
        let wait = if units + self.merges == 1 {
            "waits"
        } else {
            "wait"
        };
        Some(format!(
            "Nothing runs on this drive{}, and {} {wait} for it",
            since.unwrap_or_default(),
            left.join(" and ")
        ))
    }

    /// Tells the person at once where approved work is left and nothing runs
    /// it, with the command that starts a run.
    pub(super) fn tell(&self, host: &Host) {
        if let Some(words) = self.words(host) {
            let next = next_command(host, FOLLOW);
            let start = pages::command(&format!("{words}. Start it: "), &next);
            (host.warn)(&pages::one(start.label_weight(Weight::Bold)));
        }
    }

    /// The same, of a command that now runs the work itself.
    pub(super) fn tell_that_it_goes_on(&self, host: &Host) {
        if let Some(words) = self.words(host) {
            let words = format!("{words}. This goes on with it.");
            (host.warn)(&pages::one(Words::new(Weight::Bold, words)));
        }
    }

    pub(super) fn json(&self, host: &Host) -> Value {
        let next = self.is_left().then(|| next_command(host, FOLLOW));
        let next: Vec<String> = next.into_iter().collect();
        json!({
            "at_work": self.at_work,
            "since_at": self.since.map(moment),
            "with_turn": self.with_turn,
            "started": self.started,
            "merges": self.merges,
            "next": next,
        })
    }
}

/// The time of day of `at` on a clock at `offset`, with its day where that
/// is not the day of `now`.
fn when(at: OffsetDateTime, now: OffsetDateTime, offset: Option<UtcOffset>) -> String {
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

    use time::format_description::well_known::Rfc3339;
    use weir_resident::kit::{self, Setup};

    use super::*;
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
            idle.tell_that_it_goes_on(&host);
            let told = told.take();
            let words = "Nothing runs on this drive, and 2 units wait for it.";
            let start = "rollway run --follow";
            assert_eq!(
                support::tagged(&told[..1], 96),
                format!(" <bold>{words} Start it: </><cyan>{start}</>\n")
            );
            assert_eq!(
                support::tagged(&told[1..], 96),
                format!(" <bold>{words} This goes on with it.</>\n")
            );
            let plain = support::plain(&told);
            assert!(plain.starts_with(" Nothing runs"), "{plain}");
            assert!(!plain.contains('\u{1b}'), "{plain:?}");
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
}

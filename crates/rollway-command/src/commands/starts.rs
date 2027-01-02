//! What a yes starts: the units that it gives their turn, and those that a
//! member approved before and that nothing started. The run that a yes
//! starts takes up both, so the person reads the second kind by name before
//! their key signs, whichever command asks for the yes.

use std::collections::BTreeSet;

use rollway_rules::{held_back, turns, Standing};
use serde_json::{json, Value};
use weir_terminal::{Page, Weight, Words};

use super::answer::units;
use super::Host;
use crate::new_work;
use crate::sheet;

/// A unit that was approved before the yes that starts it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Earlier {
    unit: String,
    repository: String,
    name: String,
    title: String,
}

/// The units that start with a yes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Starts {
    /// How many of them the yes made work.
    own: usize,
    earlier: Vec<Earlier>,
    /// That nothing new starts yet, where a unit would start but for the drive's join to
    /// a cloud.
    not_yet: Option<String>,
}

impl Starts {
    /// What the yes that leaves `after` of `before` starts, `proposal`
    /// being the one that it approves, or none. A unit whose turn had come
    /// already starts with it only where nothing runs the plan now, neither a
    /// run at work nor the cloud.
    pub(super) fn of(
        host: &Host,
        (before, after): (&Standing, &Standing),
        proposal: Option<&str>,
    ) -> Starts {
        let is_run =
            host.store.syncing().is_some() || host.store.run().is_ok_and(|folder| folder.is_held());
        let running = if is_run { turns(before) } else { Vec::new() };
        let waits = |standing: &Standing, id: &str| -> Option<BTreeSet<String>> {
            let proposal = standing.proposal(id)?;
            let units = proposal
                .waits()
                .then(|| standing.proposed(id, proposal.last_change()));
            let units = units.flatten().map(|proposed| proposed.units);
            Some(units.into_iter().flatten().map(|unit| unit.id).collect())
        };
        // What waited before the yes and waits no more. A proposal that one write makes
        // and approves is in no standing before it, and each of its units is the yes's.
        let waited = proposal.and_then(|id| {
            waits(before, id).or_else(|| {
                let proposed = after.proposed(id, after.proposal(id)?.last_change())?;
                Some(proposed.units.into_iter().map(|unit| unit.id).collect())
            })
        });
        let still = proposal.and_then(|id| waits(after, id)).unwrap_or_default();
        let own = |id: &str| {
            let waited = waited.as_ref().is_some_and(|waited| waited.contains(id));
            waited && !still.contains(id)
        };
        let is_held = !held_back(after).is_empty();
        let not_yet = is_held.then(|| new_work::not_yet(&after.new_work, host.now()));
        let mut starts = Starts {
            not_yet: not_yet.flatten(),
            ..Starts::default()
        };
        for unit in turns(after) {
            if running.iter().any(|each| each.id == unit.id) {
                continue;
            }
            if own(&unit.id) {
                starts.own += 1;
            } else {
                starts.earlier.push(Earlier {
                    unit: unit.id.clone(),
                    repository: unit.repository.clone(),
                    name: unit.name.clone(),
                    title: sheet::title_of(&unit.words, &unit.name),
                });
            }
        }
        starts
    }

    pub(super) fn count(&self) -> usize {
        self.own + self.earlier.len()
    }

    /// That nothing new starts yet, or none where no unit waits for the drive's join to
    /// a cloud alone.
    pub(super) fn not_yet(&self) -> Option<&str> {
        self.not_yet.as_deref()
    }

    /// Adds to `page` the words before the key signs: that nothing new starts yet, and
    /// those that name the earlier units, each where it is so.
    pub(super) fn ask(&self, page: &mut Page) {
        if let Some(words) = &self.not_yet {
            page.push(Words::new(Weight::Plain, words));
        }
        if self.earlier.is_empty() {
            return;
        }
        let titles: Vec<&str> = self.earlier.iter().map(|each| &*each.title).collect();
        let words = format!(
            "This also starts {} that you approved before: {}.",
            units(titles.len()),
            titles.join(", ")
        );
        page.push(Words::new(Weight::Plain, words));
    }

    /// How many of the units are from before, after the words that count
    /// them all, or nothing where none is.
    pub(super) fn words_of_earlier(&self) -> String {
        match (self.own, self.earlier.len()) {
            (_, 0) => String::new(),
            (0, 1) => ", from before".to_owned(),
            (0, _) => ", all from before".to_owned(),
            (_, earlier) => format!(", {earlier} of them from before"),
        }
    }

    /// The earlier units as JSON.
    pub(super) fn json(&self) -> Value {
        let unit = |each: &Earlier| json!({"unit": each.unit, "repository": each.repository, "name": each.name});
        self.earlier.iter().map(unit).collect()
    }
}

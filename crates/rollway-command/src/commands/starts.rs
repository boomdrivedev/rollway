//! What a yes starts: the pieces that it gives their turn, and those that a
//! member approved before and that nothing started. The run that a yes
//! starts takes up both, so the person reads the second kind by name before
//! their key signs, whichever command asks for the yes.

use rollway_rules::{turns, Standing};
use serde_json::{json, Value};

use super::answer::pieces;
use super::Host;
use crate::sheet;
use crate::store::acts::Acts;

/// A piece that was approved before the yes that starts it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Earlier {
    unit: String,
    repository: String,
    name: String,
    title: String,
}

/// The pieces that start with a yes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Starts {
    /// How many of them the yes's own proposal names.
    own: usize,
    earlier: Vec<Earlier>,
}

impl Starts {
    /// What the yes that leaves `after` of `before` starts, `acts` being the
    /// signed acts before it, and `proposal` the one that it approves, or
    /// none. A piece whose turn had come already starts with it only where
    /// nothing runs the plan now, neither a run at work nor the cloud. An
    /// earlier piece whose approval does not verify starts with nothing.
    pub(super) fn of(
        host: &Host,
        (before, after): (&Standing, &Standing),
        acts: &Acts,
        proposal: Option<&str>,
    ) -> Starts {
        let is_run =
            host.store.syncing().is_some() || host.store.run().is_ok_and(|folder| folder.is_held());
        let running = if is_run { turns(before) } else { Vec::new() };
        let proposed = proposal.and_then(|id| {
            let changes = after.proposal(id)?.last_change();
            after.proposed(id, changes)
        });
        let own = |id: &str| {
            let mut units = proposed.iter().flat_map(|proposed| &proposed.units);
            units.any(|unit| unit.id == id)
        };
        let mut starts = Starts::default();
        for unit in turns(after) {
            if running.iter().any(|each| each.id == unit.id) {
                continue;
            }
            if own(&unit.id) {
                starts.own += 1;
            } else if acts.unverified_unit(&unit.id).is_none() {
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

    /// The line that names the earlier pieces before the key signs, broken
    /// at `width` columns, or nothing where there are none.
    pub(super) fn asked(&self, width: usize) -> String {
        if self.earlier.is_empty() {
            return String::new();
        }
        let titles: Vec<&str> = self.earlier.iter().map(|each| &*each.title).collect();
        let words = format!(
            "Your yes also starts {} that you approved before: {}.",
            pieces(titles.len()),
            titles.join(", ")
        );
        sheet::under("", &words, width)
    }

    /// How many of the pieces are from before, after the words that count
    /// them all, or nothing where none is.
    pub(super) fn words_of_earlier(&self) -> String {
        match (self.own, self.earlier.len()) {
            (_, 0) => String::new(),
            (0, 1) => ", from before".to_owned(),
            (0, _) => ", all from before".to_owned(),
            (_, earlier) => format!(", {earlier} of them from before"),
        }
    }

    /// The earlier pieces as JSON.
    pub(super) fn json(&self) -> Value {
        let piece = |each: &Earlier| json!({"unit": each.unit, "repository": each.repository, "name": each.name});
        self.earlier.iter().map(piece).collect()
    }
}

//! What agents' changes brought into a waiting proposal since it was made:
//! each unit that they added or left other than they found it, and each that
//! they took out, for whoever shows the proposal
//! (a-repository-is-in-at-most-one-waiting-proposal).
//!
//! The changes are read as runs of unsigned ones, each ended by a signed one,
//! and only the difference that a whole run leaves counts: a wait that a
//! run takes off and puts back leaves none. A member's change gives no mark
//! and takes none away.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::plan::{Plan, Standing};
use crate::proposal::{Does, ProposedBolt, ProposedUnit};
use crate::proposing::{proposed, View};

/// What agents' changes did to a unit since its proposal was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SinceMade {
    Added,
    Changed,
}

/// What came into a proposal since it was made.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Since {
    /// The mark of each unit that has one, by its id.
    pub marks: BTreeMap<String, SinceMade>,
    /// Each unit that agents' changes took out and that the proposal does not
    /// hold now, once each, as it was before it last went, in the order in
    /// which they last went.
    pub taken_out: Vec<ProposedUnit>,
}

impl Since {
    /// The id of each bolt of `bolts` that the proposal makes and that a unit
    /// taken out left empty, in their order: a yes makes no such bolt. `bolts`
    /// and `units` are the proposal's as its changes leave them.
    pub fn emptied_bolts(&self, bolts: &[ProposedBolt], units: &[ProposedUnit]) -> Vec<String> {
        let is_emptied = |bolt: &&ProposedBolt| {
            let was_in = |unit: &ProposedUnit| unit.bolt.as_ref() == Some(&bolt.bolt);
            bolt.new && self.taken_out.iter().any(was_in) && !units.iter().any(was_in)
        };
        let emptied = bolts.iter().filter(is_emptied);
        emptied.map(|bolt| bolt.bolt.clone()).collect()
    }
}

/// One unit through the changes of a proposal, whatever id it has.
struct Line {
    /// Its id, or the last one that it had.
    id: String,
    /// Whether the proposal held it as made.
    is_made: bool,
    /// Whether an unsigned change added it.
    is_added: bool,
    /// Whether a run left it other than it found it.
    is_changed: bool,
}

/// `unit` of `view`, or of `plan` where the proposal does not touch it.
fn held(view: &View, plan: &Plan, unit: &str) -> Option<ProposedUnit> {
    let touched = view.units.get(unit).cloned();
    touched.or_else(|| plan.unit(unit).map(|unit| proposed(unit, Does::Change)))
}

/// Whether two readings of a unit are one: whether it is dropped, and each
/// field, but not whether the proposal changes it or moves it.
fn is_same(one: &ProposedUnit, other: &ProposedUnit) -> bool {
    let is_dropped = |unit: &ProposedUnit| unit.does == Does::Drop;
    let alike = ProposedUnit {
        does: other.does,
        ..one.clone()
    };
    is_dropped(one) == is_dropped(other) && alike == *other
}

/// Reads one run of unsigned changes over `plan`, which found the proposal as
/// `before` and left it as `after`, into `lines` and `taken_out`.
fn read_run(
    lines: &mut Vec<Line>,
    taken_out: &mut Vec<ProposedUnit>,
    plan: &Plan,
    (before, after): (&View, &View),
) {
    // A unit that came back since it was taken out can go again.
    taken_out.retain(|unit| !before.units.contains_key(&unit.id));
    let line_of = |lines: &[Line], id: &str| lines.iter().rposition(|line| line.id == id);
    let is_new = |unit: &&ProposedUnit| !before.units.contains_key(&unit.id);
    let mut came: Vec<&ProposedUnit> = after.units.values().filter(is_new).collect();
    for (id, was) in &before.units {
        let Some(at) = line_of(lines, id) else {
            continue;
        };
        if let Some(is) = after.units.get(id) {
            lines[at].is_changed |= !is_same(was, is);
            continue;
        }
        // A planning run gives a unit that it writes again a new id.
        let again = came.iter().position(|unit| {
            unit.does == Does::Add && unit.repository == was.repository && unit.name == was.name
        });
        if let Some(again) = again {
            let line = &mut lines[at];
            line.id.clone_from(&came.remove(again).id);
            line.is_added = true;
            line.is_changed = true;
        } else {
            taken_out.push(was.clone());
        }
    }
    for unit in came {
        let is_added = unit.does == Does::Add;
        let is_changed =
            is_added || !held(before, plan, &unit.id).is_some_and(|was| is_same(&was, unit));
        match line_of(lines, &unit.id) {
            Some(at) => {
                lines[at].is_added |= is_added;
                lines[at].is_changed |= is_changed;
            }
            None => lines.push(Line {
                id: unit.id.clone(),
                is_made: false,
                is_added,
                is_changed,
            }),
        }
    }
}

/// What came into the proposal `proposal` of `standing` since it was made, by
/// the numbers `signed` of its changes that a member signed. A bolt or a unit that
/// became work is none that the proposal put in, until a later change joins it
/// again. Nothing where no such proposal waits.
pub fn since_made(standing: &Standing, proposal: &str, signed: &[u64]) -> Since {
    let waiting = standing.proposal(proposal).filter(|held| held.waits());
    let Some(waiting) = waiting else {
        return Since::default();
    };
    let plan = &standing.plan;
    let mut view = View::first(waiting);
    let made = view.units.keys().map(|id| Line {
        id: id.clone(),
        is_made: true,
        is_added: false,
        is_changed: false,
    });
    let mut lines: Vec<Line> = made.collect();
    let mut taken_out = Vec::new();
    // The proposal as the run that is open found it.
    let mut found = view.clone();
    for change in &waiting.changes {
        let is_signed = signed.contains(&change.number);
        if is_signed {
            read_run(&mut lines, &mut taken_out, plan, (&found, &view));
        }
        view.step(waiting, plan, change);
        // No agent took out what became work, or what a member dropped.
        for settled in waiting.settled_at(change.number) {
            for id in &settled.units {
                found.units.remove(id);
                lines.retain(|line| line.id != *id);
            }
        }
        if !is_signed {
            continue;
        }
        for id in view.units.keys() {
            if !lines.iter().any(|line| line.id == *id) {
                lines.push(Line {
                    id: id.clone(),
                    is_made: false,
                    is_added: false,
                    is_changed: false,
                });
            }
        }
        found.clone_from(&view);
    }
    read_run(&mut lines, &mut taken_out, plan, (&found, &view));

    let is_here = |id: &String| view.units.contains_key(id);
    taken_out.retain(|unit| !is_here(&unit.id));
    let mut marks = BTreeMap::new();
    for line in lines.into_iter().filter(|line| is_here(&line.id)) {
        if line.is_added && !line.is_made {
            marks.insert(line.id, SinceMade::Added);
        } else if line.is_changed {
            marks.insert(line.id, SinceMade::Changed);
        }
    }
    Since { marks, taken_out }
}

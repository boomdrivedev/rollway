//! A unit that is tried again after a try whose place took an amendment. The
//! branch that its next try takes up holds work by the amendment's words, and
//! the plan holds the older ones. So the unit waits until planning has answered
//! for it, and its plan's own words rest on the rules in force
//! (a-changed-claim-reaches-work-in-flight-as-an-amendment;
//! a-unit-that-came-back-is-tried-again-or-dropped).
//!
//! What says that planning has answered is the plan: the unit names no version
//! any more that such an amendment replaced. So the answer rests on no order of
//! the events, and planning can answer with the same words.

use serde::{Deserialize, Serialize};

use crate::events::v1::UnitAmendment;
use crate::plan::{Standing, Unit, UnitState};

/// An amendment that the place of a launch took, as the drive's records of its
/// places say it. What an amendment says of itself proves nothing.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Taken {
    /// The launch, by its id.
    pub launch: String,
    pub amendment: UnitAmendment,
}

impl Standing {
    /// Each amendment of `taken` that a try of `unit` took which ended with
    /// nothing merged, in their order, until planning has answered for them:
    /// while the unit names in the plan a version that one of them replaced. None
    /// once it names no such version.
    pub fn unanswered<'a>(&self, unit: &Unit, taken: &'a [Taken]) -> Vec<&'a Taken> {
        let tries = self.tries(&unit.id);
        let is_of_it = |one: &&Taken| tries.iter().any(|each| each.launch == one.launch);
        let of_it: Vec<&Taken> = taken.iter().filter(is_of_it).collect();
        let mut pairs = of_it.iter().flat_map(|one| &one.amendment.claims);
        if pairs.any(|pair| unit.claims.contains(&pair.replaces)) {
            of_it
        } else {
            Vec::new()
        }
    }

    /// Whether `unit` is queued again and waits for planning, where `taken` are
    /// the amendments that the places of ended tries took.
    pub fn waits_for_planning(&self, unit: &Unit, taken: &[Taken]) -> bool {
        unit.state == UnitState::Queued && !self.unanswered(unit, taken).is_empty()
    }
}

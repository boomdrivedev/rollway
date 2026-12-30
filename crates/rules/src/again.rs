//! A unit that is tried again after a try that had an amendment. The branch that
//! its next try takes up can hold work by the amendment's words, the plan holds
//! the older ones, and planning counts the rule as answered. So the unit waits
//! until planning has answered for it, and its plan's own words rest on the rules
//! in force (a-changed-claim-reaches-work-in-flight-as-an-amendment;
//! a-unit-that-came-back-is-tried-again-or-dropped).
//!
//! It makes no difference whether a place took the amendment: one whose launch was
//! refused, or whose place ended before it, is lost in the same way.
//!
//! What says that planning has answered is the plan: the unit names no version
//! any more that such an amendment replaced. So the answer rests on no order of
//! the events, and planning can answer with the same words.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::changes::claim_name;
use crate::events::v1::{UnitAmendment, WorkAttemptAmended};
use crate::judge::unit_words;
use crate::plan::{Standing, Unit, UnitState};
use crate::verdict::{Refusal, Rule};

/// An amendment of a try, by the try's launch.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AmendedTry {
    /// The launch, by its id.
    pub launch: String,
    pub amendment: UnitAmendment,
}

impl PartialEq for AmendedTry {
    fn eq(&self, other: &AmendedTry) -> bool {
        // The generated type of an amendment has no equality of its own.
        let text = |one: &AmendedTry| serde_json::to_value(&one.amendment).ok();
        self.launch == other.launch && text(self) == text(other)
    }
}

impl Eq for AmendedTry {}

impl Standing {
    /// The standing with `amended` as what its host knows of the amendments of
    /// ended tries.
    pub fn with_amended(&self, amended: &[AmendedTry]) -> Standing {
        Standing {
            amended: amended.to_vec(),
            ..self.clone()
        }
    }

    /// Each amendment of `written`, those of a store in its order, that a try had
    /// which ended with nothing merged, of a unit that came back or is queued
    /// again and for which planning has not answered. `refused` are the ids of
    /// those that were refused for what they are, `follows`, `claims` or
    /// `made_by`: they don't count, since anything that writes the store can write
    /// one.
    pub fn amended_tries(
        &self,
        written: &[WorkAttemptAmended],
        refused: &BTreeSet<String>,
    ) -> Vec<AmendedTry> {
        let mut seen = BTreeSet::new();
        let is_ended = |one: &&WorkAttemptAmended| {
            let mut tries = self.tries(&one.unit.0).iter();
            tries.any(|each| each.launch == one.launch.0)
        };
        let ended = written.iter().filter(is_ended);
        let ended = ended.filter(|one| !refused.contains(&one.amendment.id));
        let ended = ended.filter(|one| seen.insert(&one.amendment.id));
        let ended = ended.map(|one| AmendedTry {
            launch: one.launch.0.clone(),
            amendment: one.amendment.clone(),
        });
        let ended: Vec<AmendedTry> = ended.collect();
        let units = self.plan.units.iter();
        let again =
            units.filter(|unit| matches!(unit.state, UnitState::Queued | UnitState::CameBack));
        let unanswered = again.flat_map(|unit| self.unanswered_of(unit, &ended));
        unanswered.cloned().collect()
    }

    /// Each amendment that [`Standing::amended`] gives of a try of `unit` that
    /// ended with nothing merged, in their order, until planning has answered for
    /// them: while the unit names in the plan a version that one of them replaced.
    /// None once it names no such version.
    pub fn unanswered(&self, unit: &Unit) -> Vec<&AmendedTry> {
        self.unanswered_of(unit, &self.amended)
    }

    fn unanswered_of<'a>(&self, unit: &Unit, amended: &'a [AmendedTry]) -> Vec<&'a AmendedTry> {
        let tries = self.tries(&unit.id);
        let is_of_it = |one: &&AmendedTry| tries.iter().any(|each| each.launch == one.launch);
        let of_it: Vec<&AmendedTry> = amended.iter().filter(is_of_it).collect();
        let mut pairs = of_it.iter().flat_map(|one| &one.amendment.claims);
        if pairs.any(|pair| unit.claims.contains(&pair.replaces)) {
            of_it
        } else {
            Vec::new()
        }
    }

    /// Whether `unit` is queued again and waits for planning before it starts.
    pub fn waits_for_planning(&self, unit: &Unit) -> bool {
        unit.state == UnitState::Queued && !self.unanswered(unit).is_empty()
    }

    /// The command by which a member asks for the plan of each rule that `unit`
    /// waits for, or none where a proposal waits in its repository, which is
    /// answered first.
    pub fn ask_for(&self, unit: &Unit) -> Option<String> {
        let mut proposals = self.proposals.iter();
        if proposals.any(|each| each.waits() && each.covers(&unit.repository)) {
            return None;
        }
        let amended = self.unanswered(unit).into_iter();
        let pairs = amended.flat_map(|one| &one.amendment.claims);
        let rules: BTreeSet<&str> = pairs.map(|pair| claim_name(&pair.claim)).collect();
        let rules: Vec<&str> = rules.into_iter().collect();
        Some(format!(
            "rollway ask {} {}",
            unit.repository,
            rules.join(" ")
        ))
    }
}

/// That the unit `id` of `standing` does not wait for planning, so that it can
/// start. The refusal names the command that lets the unit go on.
pub(crate) fn is_answered(standing: &Standing, id: &str) -> Result<(), Refusal> {
    match standing.plan.unit(id) {
        Some(unit) if standing.waits_for_planning(unit) => Err(Refusal {
            next: standing.ask_for(unit),
            ..Refusal::new(
                Rule::UnitWaitsForPlanning,
                format!(
                    "{} waits for planning, since a rule of it changed while an earlier try had its work",
                    unit_words(unit)
                ),
            )
        }),
        _ => Ok(()),
    }
}

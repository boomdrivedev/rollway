//! A queued unit with a rule that was replaced. It waits until planning has
//! answered for it, so that no agent starts on words that no longer bind
//! (a-changed-claim-reaches-work-in-flight-as-an-amendment). Two things say that a
//! rule was replaced:
//!
//! - which version is in force in the place of each that the unit names, as the
//!   host knows it. The unit can be one that was never tried;
//! - an amendment of an ended try of a unit that is tried again. The branch that
//!   its next try takes up can hold work by the amendment's words, the plan holds
//!   the older ones, and planning counts the rule as answered
//!   (a-unit-that-came-back-is-tried-again-or-dropped). It makes no difference
//!   whether a place took the amendment: one whose launch was refused, or whose
//!   place ended before it, is lost in the same way.
//!
//! What says that planning has answered is the plan: the unit names no version
//! any more that was replaced. So the answer rests on no order of the events, and
//! planning can answer with the same words.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::changes::claim_name;
use crate::events::v1::{UnitAmendment, WorkAttemptAmended};
use crate::judge::unit_words;
use crate::plan::{present, Standing, Unit, UnitState};
use crate::verdict::{Refusal, Rule};
use crate::waiting::behind;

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

/// What is in force in the place of a version of a rule.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Newest {
    /// The version, `<name>@<version>`, as a unit names it.
    pub claim: String,
    /// The accepted version of the same rule, or of one that superseded it,
    /// `<name>@<version>`, or none where nothing is in force in its place.
    #[serde(deserialize_with = "present")]
    pub in_force: Option<String>,
}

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

    /// The entry of [`Standing::newest`] of each version that `unit` names and
    /// that another took the place of. None for one that is in force, for one with
    /// nothing in force in its place, and for one that no entry tells of.
    pub fn replaced(&self, unit: &Unit) -> Vec<&Newest> {
        let newest = self.newest.iter().flatten();
        let of_it = newest.filter(|one| unit.claims.contains(&one.claim));
        let is_replaced = |one: &&Newest| {
            let older = [claim_name(&one.claim).to_owned()];
            let cited = std::slice::from_ref(&one.claim);
            let in_force = one.in_force.as_ref();
            in_force.is_some_and(|rule| !behind(rule, &older, cited).is_empty())
        };
        of_it.filter(is_replaced).collect()
    }

    /// Each version that the queued `unit` names and that [`Standing::newest`]
    /// says nothing of. None where the host gave no such list.
    pub fn not_known<'a>(&self, unit: &'a Unit) -> Vec<&'a str> {
        let Some(newest) = &self.newest else {
            return Vec::new();
        };
        if unit.state != UnitState::Queued {
            return Vec::new();
        }
        let is_told = |claim: &&String| newest.iter().any(|one| one.claim == **claim);
        let missing = unit.claims.iter().filter(|claim| !is_told(claim));
        missing.map(String::as_str).collect()
    }

    /// Whether `unit` is queued and waits for planning before it starts, tried
    /// before or not.
    pub fn waits_for_planning(&self, unit: &Unit) -> bool {
        unit.state == UnitState::Queued
            && !(self.unanswered(unit).is_empty() && self.replaced(unit).is_empty())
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
        let amended = pairs.map(|pair| &pair.claim);
        let replaced = self.replaced(unit).into_iter();
        let in_force = replaced.filter_map(|one| one.in_force.as_ref());
        let rules: BTreeSet<&str> = amended.chain(in_force).map(|one| claim_name(one)).collect();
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
                    "{} waits for planning, since a rule of it changed",
                    unit_words(unit)
                ),
            )
        }),
        _ => Ok(()),
    }
}

/// That the host of `standing` told which version is in force in the place of each
/// that the unit `id` names, where it gives such a list: no start rests on a guess.
/// Each caller asks it after every other check of the start.
pub(crate) fn is_told(standing: &Standing, id: &str) -> Result<(), Refusal> {
    let unit = standing.plan.unit(id);
    let missing = unit.map(|unit| (unit, standing.not_known(unit)));
    match missing {
        Some((unit, missing)) if !missing.is_empty() => Err(Refusal::new(
            Rule::RuleNotKnown,
            format!(
                "{} does not start, since nothing says which version is in force in the place of {}",
                unit_words(unit),
                missing.join(" and ")
            ),
        )),
        _ => Ok(()),
    }
}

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
    /// Whether nothing is in force since a person took the rule, or the last one
    /// that superseded it, out of force with nothing in its place. It is left out
    /// of the text where it is false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deprecated: bool,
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

    /// The entry of [`Standing::newest`] of each version that `unit` names and
    /// that a person took out of force with nothing in its place.
    fn deprecated(&self, unit: &Unit) -> Vec<&Newest> {
        let newest = self.newest.iter().flatten();
        let of_it = newest.filter(|one| unit.claims.contains(&one.claim));
        of_it
            .filter(|one| one.deprecated && one.in_force.is_none())
            .collect()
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
    /// before or not. So does one on a rule that a person took out of force with
    /// nothing in its place, which only a drop takes further.
    pub fn waits_for_planning(&self, unit: &Unit) -> bool {
        unit.state == UnitState::Queued
            && !(self.unanswered(unit).is_empty()
                && self.replaced(unit).is_empty()
                && self.deprecated(unit).is_empty())
    }

    /// What lets `unit`, which waits for planning, go on, by a command that is taken.
    ///
    /// Each version that the unit names and that was replaced gives the rule that is in
    /// force in its place now, by [`Standing::newest`]. Where the host doesn't say
    /// that, it gives the last rule that the amendments put in its place. Where one of
    /// them has no rule that stands for the repository, no plan of the others lets the
    /// unit start, so a drop alone does.
    pub fn goes_on(&self, unit: &Unit) -> GoesOn {
        let mut proposals = self.proposals.iter();
        if proposals.any(|each| each.waits() && each.covers(&unit.repository)) {
            return GoesOn::Proposal;
        }
        let amended = self.unanswered(unit).into_iter();
        let pairs: Vec<_> = amended.flat_map(|one| &one.amendment.claims).collect();
        let replaced = self.replaced(unit);
        let deprecated = self.deprecated(unit);
        let stands_for = self.stands_for.get(&unit.repository);
        let mut rules = BTreeSet::new();
        let mut lost = BTreeSet::new();
        let mut ended = BTreeSet::new();
        for claim in &unit.claims {
            if deprecated.iter().any(|one| one.claim == *claim) {
                ended.insert(claim_name(claim));
                continue;
            }
            let is_amended = pairs.iter().any(|pair| pair.replaces == *claim);
            if !is_amended && !replaced.iter().any(|one| one.claim == *claim) {
                continue;
            }
            let mut newest = self.newest.iter().flatten();
            let told = newest.find(|one| one.claim == *claim);
            let rule = match told.map(|one| one.in_force.as_ref()) {
                Some(Some(rule)) if rule != claim => Some(rule),
                Some(None) => None,
                _ => Some(pairs.iter().fold(claim, |last, pair| {
                    if pair.replaces == *last {
                        &pair.claim
                    } else {
                        last
                    }
                })),
            };
            let rule = rule.map(|rule| claim_name(rule));
            let stands = |rule: &&str| stands_for.is_none_or(|all| all.contains(*rule));
            match rule.filter(stands) {
                Some(rule) => rules.insert(rule),
                None => lost.insert(claim_name(claim)),
            };
        }
        if !(lost.is_empty() && ended.is_empty()) {
            return GoesOn::Drop {
                command: format!("rollway drop --unit {}", self.named_as(unit)),
                lost: lost.into_iter().map(str::to_owned).collect(),
                deprecated: ended.into_iter().map(str::to_owned).collect(),
            };
        }
        let rules: Vec<&str> = rules.into_iter().collect();
        GoesOn::Ask(format!(
            "rollway ask {} {}",
            unit.repository,
            rules.join(" ")
        ))
    }

    /// `unit` as a command names it: its name, with its repository where a unit
    /// in work of another has the same.
    pub fn named_as(&self, unit: &Unit) -> String {
        let mut others = self.plan.units.iter();
        let is_shared = others.any(|each| {
            each.in_work() && each.name == unit.name && each.repository != unit.repository
        });
        if is_shared {
            format!("{} --repository {}", unit.name, unit.repository)
        } else {
            unit.name.clone()
        }
    }
}

/// What lets a unit that waits for planning go on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GoesOn {
    /// The answer to the proposal that waits in its repository, which comes first.
    Proposal,
    /// The command by which a member asks for the plan of each rule that it waits for.
    Ask(String),
    /// The command that drops it, since no rule stands for its repository in the place
    /// of `lost`, or since a person took `deprecated` out of force with nothing in
    /// their place, each rules of it by their names.
    Drop {
        command: String,
        lost: Vec<String>,
        deprecated: Vec<String>,
    },
}

/// Why only a drop takes a unit of `repository` further, by what
/// [`GoesOn::Drop`] gives of its rules. The words end with those of `lost`, where
/// there is one.
pub fn why_dropped(repository: &str, lost: &[String], deprecated: &[String]) -> String {
    let mut why = Vec::new();
    if !deprecated.is_empty() {
        let their = if deprecated.len() == 1 {
            "its"
        } else {
            "their"
        };
        let names = deprecated.join(" and ");
        why.push(format!(
            "a person took {names} out of force with nothing in {their} place"
        ));
    }
    if !lost.is_empty() {
        let names = lost.join(" and ");
        why.push(format!(
            "no rule stands for {repository} in the place of {names}"
        ));
    }
    why.join(", and ")
}

/// That the unit `id` of `standing` does not wait for planning, so that it can
/// start. The refusal names the command that lets the unit go on.
pub(crate) fn is_answered(standing: &Standing, id: &str) -> Result<(), Refusal> {
    match standing.plan.unit(id) {
        Some(unit) if standing.waits_for_planning(unit) => {
            let mut words = format!(
                "{} waits for planning, since a rule of it changed",
                unit_words(unit)
            );
            let next = match standing.goes_on(unit) {
                GoesOn::Proposal => None,
                GoesOn::Ask(command) => Some(command),
                GoesOn::Drop {
                    command,
                    lost,
                    deprecated,
                } => {
                    let why = why_dropped(&unit.repository, &lost, &deprecated);
                    words.push_str(&format!(", and {why}"));
                    Some(command)
                }
            };
            Err(Refusal {
                next,
                ..Refusal::new(Rule::UnitWaitsForPlanning, words)
            })
        }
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

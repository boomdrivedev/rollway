//! A drive's milestones: what each lists, the acts that change them, and
//! what a proposal offers them
//! (a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once;
//! a-target-in-words-ends-by-the-word-of-the-member-it-names;
//! a-proposal-offers-each-claim-it-plans-a-place-in-a-milestone).
//!
//! That a target which names a claim is met is no event: the caller asks
//! where the claim's work runs, and [`Standing::milestone_standings`] works
//! out from its answer what is left.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::act::{ChangeMilestones, EndTarget, ReachMilestone};
use crate::plan::{intent_name, present, Standing};
use crate::proposal::{Proposal, ProposedUnit};
use crate::signed::{canonical, milestones_unchanged};
use crate::verdict::{Refusal, Rule};

/// One target of a milestone: the store's `target`, by its tag `type`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Target {
    /// That the work of a claim is on a channel.
    Channel {
        id: String,
        /// The claim, by its version.
        claim: String,
        repository: String,
        component: String,
        channel: String,
    },
    /// That an installation runs the work of a claim.
    Installation {
        id: String,
        /// The claim, by its version.
        claim: String,
        repository: String,
        component: String,
        installation: String,
    },
    /// A sentence that the member `by` ends by their signed word.
    Words {
        id: String,
        words: String,
        by: String,
    },
}

impl Target {
    /// Its id.
    pub fn id(&self) -> &str {
        match self {
            Target::Channel { id, .. }
            | Target::Installation { id, .. }
            | Target::Words { id, .. } => id,
        }
    }

    /// Whether both ask one thing: the work of one claim, at any version, on
    /// one channel or one installation, or one sentence of one member.
    pub fn asks_as(&self, other: &Target) -> bool {
        match (self, other) {
            (
                Target::Channel {
                    claim,
                    repository,
                    component,
                    channel,
                    ..
                },
                Target::Channel {
                    claim: other_claim,
                    repository: other_repository,
                    component: other_component,
                    channel: other_channel,
                    ..
                },
            ) => {
                intent_name(claim) == intent_name(other_claim)
                    && (repository, component, channel)
                        == (other_repository, other_component, other_channel)
            }
            (
                Target::Installation {
                    claim,
                    repository,
                    component,
                    installation,
                    ..
                },
                Target::Installation {
                    claim: other_claim,
                    repository: other_repository,
                    component: other_component,
                    installation: other_installation,
                    ..
                },
            ) => {
                intent_name(claim) == intent_name(other_claim)
                    && (repository, component, installation)
                        == (other_repository, other_component, other_installation)
            }
            (
                Target::Words { words, by, .. },
                Target::Words {
                    words: other_words,
                    by: other_by,
                    ..
                },
            ) => (words, by) == (other_words, other_by),
            _ => false,
        }
    }
}

/// A milestone whole, as a member makes it: the store's `milestone`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewMilestone {
    pub milestone: String,
    pub name: String,
    pub says: String,
    pub targets: Vec<Target>,
}

/// A milestone of the drive as it stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Milestone {
    pub milestone: String,
    pub name: String,
    /// What it is, in one sentence.
    pub says: String,
    /// Its targets, each as the event that set it has it.
    pub targets: Vec<Target>,
    pub state: MilestoneState,
    /// The targets in words that their members ended, by their ids, in the
    /// order of the ids. Left out of the text where there is none.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub ended: BTreeSet<String>,
}

/// Where a milestone stands: open until it is reached, once and for good, or
/// dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MilestoneState {
    Open,
    Reached,
    Dropped,
}

/// One change of the drive's milestones, by its tag `act`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "act", rename_all = "kebab-case")]
pub enum MilestoneChange {
    Make {
        milestone: NewMilestone,
        /// The milestone that it stands after, or none for the first place.
        #[serde(deserialize_with = "present")]
        after: Option<String>,
    },
    Describe {
        milestone: String,
        name: String,
        says: String,
    },
    AddTarget {
        milestone: String,
        target: Target,
    },
    RemoveTarget {
        milestone: String,
        target: String,
    },
    Move {
        milestone: String,
        /// The milestone that it stands after, or none for the first place.
        #[serde(deserialize_with = "present")]
        after: Option<String>,
    },
    Drop {
        milestone: String,
    },
}

/// What a proposal offers the drive's milestones: the store's `milestones`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offered {
    /// The milestones that the yes makes, each last in the drive's order, so
    /// the order of this list is the order that they get. The targets of each
    /// are its places.
    pub new: Vec<OfferedMilestone>,
    pub places: Vec<MilestonePlace>,
}

/// A milestone that a proposal makes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferedMilestone {
    pub milestone: String,
    pub name: String,
    pub says: String,
}

/// The place in a milestone that a proposal offers a claim that it plans, or
/// why the claim gets none, by its tag `type`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum MilestonePlace {
    Channel {
        claim: String,
        milestone: String,
        /// The id that the target has once the proposal has its yes.
        target: String,
        repository: String,
        component: String,
        channel: String,
    },
    Installation {
        claim: String,
        milestone: String,
        /// The id that the target has once the proposal has its yes.
        target: String,
        repository: String,
        component: String,
        installation: String,
    },
    None {
        claim: String,
        why: String,
    },
}

impl MilestonePlace {
    /// The claim, by its version.
    pub fn claim(&self) -> &str {
        match self {
            MilestonePlace::Channel { claim, .. }
            | MilestonePlace::Installation { claim, .. }
            | MilestonePlace::None { claim, .. } => claim,
        }
    }

    /// The milestone that it is in, or none.
    pub fn milestone(&self) -> Option<&str> {
        match self {
            MilestonePlace::Channel { milestone, .. }
            | MilestonePlace::Installation { milestone, .. } => Some(milestone),
            MilestonePlace::None { .. } => None,
        }
    }

    /// The target that the yes gives its milestone, or none.
    pub fn target(&self) -> Option<Target> {
        match self.clone() {
            MilestonePlace::Channel {
                claim,
                target: id,
                repository,
                component,
                channel,
                ..
            } => Some(Target::Channel {
                id,
                claim,
                repository,
                component,
                channel,
            }),
            MilestonePlace::Installation {
                claim,
                target: id,
                repository,
                component,
                installation,
                ..
            } => Some(Target::Installation {
                id,
                claim,
                repository,
                component,
                installation,
            }),
            MilestonePlace::None { .. } => None,
        }
    }
}

impl Offered {
    /// Whether it offers nothing.
    pub fn is_empty(&self) -> bool {
        self.new.is_empty() && self.places.is_empty()
    }

    /// Whether one of its places is in the milestone `milestone`.
    fn fills(&self, milestone: &str) -> bool {
        let mut places = self.places.iter();
        places.any(|place| place.milestone() == Some(milestone))
    }

    /// Takes out each place of a claim that none of `units` names, and each
    /// new milestone that then has no place, whose targets are its places.
    pub(crate) fn keep_for<'a>(&mut self, units: impl Iterator<Item = &'a ProposedUnit>) {
        let claims: BTreeSet<&str> = units
            .flat_map(|unit| unit.claims.iter().map(String::as_str))
            .collect();
        self.places.retain(|place| claims.contains(place.claim()));
        let kept = self.clone();
        self.new.retain(|new| kept.fills(&new.milestone));
    }

    /// What it offers the claims of `units`: their places, and the new
    /// milestones that those name.
    pub(crate) fn of_units(&self, units: &[ProposedUnit]) -> Offered {
        let mut own = self.clone();
        own.keep_for(units.iter());
        own
    }

    /// Takes out what `taken` gave the drive's milestones: its places, and the
    /// milestones that it made.
    pub(crate) fn take_out(&mut self, taken: &Offered) {
        self.places.retain(|place| !taken.places.contains(place));
        let is_made = |new: &OfferedMilestone| {
            let mut made = taken.new.iter();
            made.any(|made| made.milestone == new.milestone)
        };
        self.new.retain(|new| !is_made(new));
    }

    /// It as a hash holds it: the new milestones in the order of the event's
    /// own list, which nobody sorts, since a yes gives them that order and so
    /// decides which work goes first; and the places in the order of their
    /// claims and then of the bytes of each one's own RFC 8785 JSON.
    pub(crate) fn in_order(&self) -> Offered {
        let mut offered = self.clone();
        offered
            .places
            .sort_by_cached_key(|place| (place.claim().to_owned(), canonical(&json!(place))));
        offered
    }
}

/// A milestone as whoever shows it reads it, with what is left.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MilestoneStanding {
    pub milestone: String,
    pub name: String,
    pub says: String,
    pub state: MilestoneState,
    /// How many of its targets are not met. An open one with none left is to
    /// be written as reached.
    pub left: usize,
    pub targets: Vec<TargetStanding>,
}

/// A target with whether it is met.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TargetStanding {
    pub target: Target,
    pub met: bool,
}

impl Standing {
    /// The milestone whose id is `id`, a dropped one too.
    pub fn milestone(&self, id: &str) -> Option<&Milestone> {
        self.milestones.iter().find(|held| held.milestone == id)
    }

    /// Each milestone that is not dropped, in the drive's order, with what is
    /// left of it. `met` holds the ids of the targets which name a claim whose
    /// work runs where they ask, as the caller found. A target in words is met
    /// once its member ended it, and each target of a reached milestone is.
    pub fn milestone_standings(&self, met: &BTreeSet<String>) -> Vec<MilestoneStanding> {
        let held = self.milestones.iter().filter(|held| !held.is_dropped());
        held.map(|held| {
            let targets: Vec<TargetStanding> = held
                .targets
                .iter()
                .map(|target| TargetStanding {
                    target: target.clone(),
                    met: held.state == MilestoneState::Reached
                        || match target {
                            Target::Words { id, .. } => held.ended.contains(id),
                            _ => met.contains(target.id()),
                        },
                })
                .collect();
            MilestoneStanding {
                milestone: held.milestone.clone(),
                name: held.name.clone(),
                says: held.says.clone(),
                state: held.state,
                left: targets.iter().filter(|target| !target.met).count(),
                targets,
            }
        })
        .collect()
    }

    /// The places of `offered` whose milestone was reached or dropped, which
    /// the proposal's yes leaves out.
    pub(crate) fn closed_places(&self, offered: &Offered) -> Vec<MilestonePlace> {
        let is_closed = |place: &&MilestonePlace| {
            let held = place.milestone().and_then(|id| self.milestone(id));
            held.is_some_and(|held| !held.is_open())
        };
        offered.places.iter().filter(is_closed).cloned().collect()
    }
}

impl Milestone {
    /// The milestone that `new` makes.
    fn made(new: &NewMilestone) -> Milestone {
        Milestone {
            milestone: new.milestone.clone(),
            name: new.name.clone(),
            says: new.says.clone(),
            targets: new.targets.clone(),
            state: MilestoneState::Open,
            ended: BTreeSet::new(),
        }
    }

    pub fn is_open(&self) -> bool {
        self.state == MilestoneState::Open
    }

    pub fn is_dropped(&self) -> bool {
        self.state == MilestoneState::Dropped
    }

    fn target(&self, id: &str) -> Option<&Target> {
        self.targets.iter().find(|target| target.id() == id)
    }

    fn words(&self) -> String {
        format!("milestone {} ({})", self.milestone, self.name)
    }
}

/// The milestone `id` of `standing` that is not dropped, to change.
fn held<'a>(standing: &'a mut Standing, id: &str) -> Result<&'a mut Milestone, Refusal> {
    let mut milestones = standing.milestones.iter_mut();
    let found = milestones.find(|held| held.milestone == id && !held.is_dropped());
    found.ok_or_else(|| {
        Refusal::new(
            Rule::MilestoneUnknown,
            format!("milestone {id} is none of the drive's milestones"),
        )
    })
}

/// The refusal of an act on `milestone`, which was reached.
fn reached(milestone: &Milestone) -> Refusal {
    Refusal::new(
        Rule::MilestoneReached,
        format!("{} was reached, once and for good", milestone.words()),
    )
}

/// The open milestone `id` of `standing`, to change.
fn open<'a>(standing: &'a mut Standing, id: &str) -> Result<&'a mut Milestone, Refusal> {
    let held = held(standing, id)?;
    if held.is_open() {
        Ok(held)
    } else {
        Err(reached(held))
    }
}

/// That no two of the targets of `milestone` have one id.
fn each_its_own(milestone: &Milestone) -> Result<(), Refusal> {
    let mut ids = BTreeSet::new();
    let twice = milestone
        .targets
        .iter()
        .find(|target| !ids.insert(target.id()));
    twice.map_or(Ok(()), |target| {
        Err(Refusal::new(
            Rule::TargetExists,
            format!(
                "{} has two targets with the id {}",
                milestone.words(),
                target.id()
            ),
        ))
    })
}

/// The refusal of the target `target`, which `milestone` does not have.
fn no_target(milestone: &Milestone, target: &str) -> Refusal {
    Refusal::new(
        Rule::TargetUnknown,
        format!("{} has no target {target}", milestone.words()),
    )
}

/// Puts `milestone` in the drive's order after the milestone `after`, or
/// first.
fn put(
    standing: &mut Standing,
    milestone: Milestone,
    after: Option<&String>,
) -> Result<(), Refusal> {
    let at = match after {
        None => 0,
        Some(after) if *after == milestone.milestone => {
            return Err(Refusal::new(
                Rule::LineAfterItself,
                format!("{} is put after itself", milestone.words()),
            ));
        }
        Some(after) => {
            held(standing, after)?;
            let mut milestones = standing.milestones.iter();
            let place = milestones.position(|held| held.milestone == *after);
            place.map_or(standing.milestones.len(), |place| place + 1)
        }
    };
    standing.milestones.insert(at, milestone);
    Ok(())
}

/// One change of the drive's milestones, after those before it.
fn apply(standing: &mut Standing, change: &MilestoneChange) -> Result<(), Refusal> {
    match change {
        MilestoneChange::Make { milestone, after } => {
            if let Some(existing) = standing.milestone(&milestone.milestone) {
                return Err(exists(&milestone.milestone, &milestone.name, existing));
            }
            put(standing, Milestone::made(milestone), after.as_ref())
        }
        MilestoneChange::Describe {
            milestone,
            name,
            says,
        } => {
            let held = held(standing, milestone)?;
            held.name.clone_from(name);
            held.says.clone_from(says);
            Ok(())
        }
        MilestoneChange::AddTarget { milestone, target } => {
            open(standing, milestone)?.targets.push(target.clone());
            Ok(())
        }
        MilestoneChange::RemoveTarget { milestone, target } => {
            let held = open(standing, milestone)?;
            if held.target(target).is_none() {
                return Err(no_target(held, target));
            }
            held.targets.retain(|each| each.id() != target);
            held.ended.remove(target);
            Ok(())
        }
        MilestoneChange::Move { milestone, after } => {
            let moved = held(standing, milestone)?.clone();
            standing
                .milestones
                .retain(|held| held.milestone != *milestone);
            put(standing, moved, after.as_ref())
        }
        MilestoneChange::Drop { milestone } => {
            held(standing, milestone)?.state = MilestoneState::Dropped;
            Ok(())
        }
    }
}

/// The refusal of a milestone made under the id of `existing`.
fn exists(id: &str, name: &str, existing: &Milestone) -> Refusal {
    Refusal::new(
        Rule::MilestoneExists,
        format!(
            "milestone {id} ({name}) names {}, which the drive holds",
            existing.words()
        ),
    )
}

/// A member's changes of the drive's milestones, each after the one before
/// it, and all of them or none. A milestone is left with one target or more,
/// no two with one id, and a reached one gains and loses none.
pub(crate) fn change(standing: &mut Standing, change: &ChangeMilestones) -> Result<(), Refusal> {
    milestones_unchanged(standing, &change.milestones_hash)?;
    for each in &change.changes {
        apply(standing, each)?;
        for held in &standing.milestones {
            each_its_own(held)?;
        }
    }
    let mut left = standing.milestones.iter().filter(|held| !held.is_dropped());
    match left.find(|held| held.targets.is_empty()) {
        None => Ok(()),
        Some(held) => Err(Refusal::new(
            Rule::MilestoneWithNoTarget,
            format!(
                "{} is left with no target: add one, or drop it",
                held.words()
            ),
        )),
    }
}

/// The word of the member that a target in words names, which ends it once.
/// [`crate::counted`] checks that the member signed it.
pub(crate) fn end_target(standing: &mut Standing, end: &EndTarget) -> Result<(), Refusal> {
    milestones_unchanged(standing, &end.milestones_hash)?;
    let held = open(standing, &end.milestone)?;
    match held.target(&end.target) {
        None => Err(no_target(held, &end.target)),
        Some(Target::Words { .. }) if held.ended.contains(&end.target) => Err(Refusal::new(
            Rule::TargetEnded,
            format!("target {} of {} has ended", end.target, held.words()),
        )),
        Some(Target::Words { .. }) => {
            held.ended.insert(end.target.clone());
            Ok(())
        }
        Some(_) => Err(Refusal::new(
            Rule::TargetUnknown,
            format!(
                "target {} of {} names a claim, which is met by where its work runs and by nobody's word",
                end.target,
                held.words()
            ),
        )),
    }
}

/// An open milestone reached: the act names exactly the targets that it has,
/// each asking the same, and the member of each target in words ended it. The
/// milestone keeps its targets as the events that set them have them.
pub(crate) fn reach(standing: &mut Standing, reach: &ReachMilestone) -> Result<(), Refusal> {
    let held = open(standing, &reach.milestone)?;
    let named: BTreeSet<&str> = reach.targets.iter().map(Target::id).collect();
    let differ = |words: String| Err(Refusal::new(Rule::TargetsDiffer, words));
    if named.len() != reach.targets.len() || named.len() != held.targets.len() {
        return differ(format!(
            "{} has {} targets, and the act names {} of them",
            held.words(),
            held.targets.len(),
            named.len()
        ));
    }
    for target in &reach.targets {
        let Some(own) = held.target(target.id()) else {
            return differ(no_target(held, target.id()).words);
        };
        if !own.asks_as(target) {
            return differ(format!(
                "target {} of {} asks another thing than the act says",
                target.id(),
                held.words()
            ));
        }
        if matches!(own, Target::Words { .. }) && !held.ended.contains(own.id()) {
            return Err(Refusal::new(
                Rule::TargetNotMet,
                format!(
                    "target {} of {} waits for the word of the member that it names",
                    own.id(),
                    held.words()
                ),
            ));
        }
    }
    held.state = MilestoneState::Reached;
    Ok(())
}

/// That a proposal of the units `units`, which stay, may offer `offered` as
/// the drive's milestones stand: nothing where none is open, each place for a
/// claim that a unit names and in an open milestone or one that it makes, and
/// each milestone that it makes with a place and under an id of its own.
pub(crate) fn may_offer<'a>(
    standing: &Standing,
    offered: &Offered,
    units: impl Iterator<Item = &'a ProposedUnit>,
) -> Result<(), Refusal> {
    if offered.is_empty() {
        return Ok(());
    }
    if !standing.milestones.iter().any(Milestone::is_open) {
        return Err(Refusal::new(
            Rule::NoMilestoneOpen,
            "the drive has no open milestone, so a proposal offers no place in one: a member makes the first",
        ));
    }
    let mut made = BTreeSet::new();
    for new in &offered.new {
        if let Some(existing) = standing.milestone(&new.milestone) {
            return Err(exists(&new.milestone, &new.name, existing));
        }
        let named = format!("milestone {} ({})", new.milestone, new.name);
        if !made.insert(new.milestone.as_str()) {
            return Err(Refusal::new(
                Rule::NamedTwice,
                format!("the proposal makes {named} twice"),
            ));
        }
        if !offered.fills(&new.milestone) {
            return Err(Refusal::new(
                Rule::MilestoneWithNoTarget,
                format!("the proposal makes {named} and gives no claim a place in it"),
            ));
        }
    }
    let claims: BTreeSet<&str> = units
        .flat_map(|unit| unit.claims.iter().map(String::as_str))
        .collect();
    let mut targets = BTreeSet::new();
    for place in &offered.places {
        if !claims.contains(place.claim()) {
            return Err(Refusal::new(
                Rule::PlaceWithNoWork,
                format!(
                    "the proposal gives {} a place, and none of its units names it",
                    place.claim()
                ),
            ));
        }
        let (Some(milestone), Some(target)) = (place.milestone(), place.target()) else {
            continue;
        };
        let held = standing.milestone(milestone);
        let is_taken = held.is_some_and(|held| held.target(target.id()).is_some());
        if is_taken || !targets.insert((milestone, target.id().to_owned())) {
            return Err(Refusal::new(
                Rule::TargetExists,
                format!(
                    "the place of {} takes the id of a target, {}",
                    place.claim(),
                    target.id()
                ),
            ));
        }
        match held {
            Some(held) if held.is_open() => {}
            Some(held) if !held.is_dropped() => return Err(reached(held)),
            None if made.contains(milestone) => {}
            _ => {
                return Err(Refusal::new(
                    Rule::MilestoneUnknown,
                    format!(
                        "the place of {} is in milestone {milestone}, which is none of the drive's and none that the proposal makes",
                        place.claim()
                    ),
                ));
            }
        }
    }
    Ok(())
}

/// What a proposal offers again, whole, after changes that dropped units and
/// added them again: the places of `before`, its offer before them, that they
/// took out of `after`, its offer now, though one of `units`, which stay, names
/// the claim. None where they took none, or none that the drive's milestones
/// take as they stand.
pub(crate) fn kept_offer<'a>(
    standing: &Standing,
    before: &Offered,
    after: &Offered,
    units: impl Iterator<Item = &'a ProposedUnit>,
) -> Option<Offered> {
    if !standing.milestones.iter().any(Milestone::is_open) {
        return None;
    }
    let mut kept = before.clone();
    kept.new
        .retain(|new| standing.milestone(&new.milestone).is_none());
    kept.places.retain(|place| {
        let (Some(milestone), Some(target)) = (place.milestone(), place.target()) else {
            return true;
        };
        match standing.milestone(milestone) {
            Some(held) => held.is_open() && held.target(target.id()).is_none(),
            None => kept.new.iter().any(|new| new.milestone == milestone),
        }
    });
    kept.keep_for(units);
    let is_taken = |place: &MilestonePlace| !after.places.contains(place);
    kept.places.iter().any(is_taken).then_some(kept)
}

/// Gives the drive's milestones what `offered`, a proposal's offer at its yes,
/// gives them: each new milestone last, and each place as a target where its
/// milestone has none that asks the same. It gives each place that it leaves
/// out, as its milestone was reached or dropped since.
pub(crate) fn take_offer(standing: &mut Standing, offered: &Offered) -> Vec<MilestonePlace> {
    let left_out = standing.closed_places(offered);
    for new in &offered.new {
        if standing.milestone(&new.milestone).is_none() {
            standing.milestones.push(Milestone::made(&NewMilestone {
                milestone: new.milestone.clone(),
                name: new.name.clone(),
                says: new.says.clone(),
                targets: Vec::new(),
            }));
        }
    }
    for place in &offered.places {
        let (Some(milestone), Some(target)) = (place.milestone(), place.target()) else {
            continue;
        };
        let Ok(held) = open(standing, milestone) else {
            continue;
        };
        let has = |own: &Target| own.asks_as(&target) || own.id() == target.id();
        if !held.targets.iter().any(has) {
            held.targets.push(target);
        }
    }
    left_out
}

impl Standing {
    /// The places of `proposal`, which offers `offered`, that its yes leaves
    /// out or left out.
    pub(crate) fn left_out(&self, proposal: &Proposal, offered: &Offered) -> Vec<MilestonePlace> {
        if proposal.waits() {
            self.closed_places(offered)
        } else {
            proposal.left_out.clone()
        }
    }
}

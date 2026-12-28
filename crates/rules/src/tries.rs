//! The tries of the plan's work: how a launch ends, and the one answer that
//! work which came back waits for, to try it again or to remove it
//! (a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged;
//! a-unit-that-came-back-is-tried-again-or-dropped).
//!
//! A unit whose launch ended with nothing merged comes back: it is neither
//! finished nor queued, so its bolt waits and so does each unit that waits
//! for it. A retry queues it again, and its next launch is another try. A
//! member's removal drops it with each queued unit that waits for it.
//!
//! The rules keep no try of a bolt, whose places its host reads from flume.
//! They take a removal of a bolt alone.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::act::{FinishTry, Outcome, Remove, Retry, Work, WorkType};
use crate::judge::{
    bolt_open, bolt_words, known_unit, not_queued, turn_has_come, unit_state_words, unit_words,
};
use crate::plan::{Bolt, BoltState, Plan, Standing, Unit, UnitState};
use crate::proposing::View;
use crate::signed::{canonical, sha256};
use crate::verdict::{Refusal, Rule};

/// A launch of a unit that ended with nothing merged.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Try {
    /// The launch, by its id.
    pub launch: String,
    pub outcome: TryEnd,
    /// The words of its end, or none.
    pub words: Option<String>,
    /// The head of the branch that flume kept, or none.
    pub head: Option<String>,
    /// The words that the retry after it gave for the next try, or none.
    pub asked: Option<String>,
}

impl Try {
    /// How it ended, in words, with those that its end gave.
    pub fn said(&self) -> String {
        let ended = match self.outcome {
            TryEnd::Dropped => "its place was dropped",
            TryEnd::Refused => "its launch was refused",
            TryEnd::Canceled => "its launch was canceled",
        };
        let words = self.words.as_deref().unwrap_or_default().trim();
        if words.is_empty() {
            ended.to_owned()
        } else {
            format!("{ended}: {words}")
        }
    }
}

/// How a launch ended that merged nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TryEnd {
    Dropped,
    Refused,
    Canceled,
}

/// The id of the launch of the work `id` of `drive`, which is its try
/// number `attempt`, from 1.
pub fn launch_id(drive: &str, work: WorkType, id: &str, attempt: usize) -> String {
    let work = match work {
        WorkType::Unit => "unit",
        WorkType::Bolt => "bolt",
    };
    let hash = sha256(format!("{work}:{drive}:{id}:{attempt}").as_bytes());
    format!("lch-{}", &hash[..32])
}

impl Standing {
    /// The tries of the unit `unit` that merged nothing, in their order.
    pub fn tries(&self, unit: &str) -> &[Try] {
        self.tries.get(unit).map_or(&[], Vec::as_slice)
    }

    /// The try that brought the unit `unit` back, where it waits for an
    /// answer.
    pub fn came_back(&self, unit: &str) -> Option<&Try> {
        let held = self.plan.unit(unit)?;
        let last = self.tries(unit).last();
        last.filter(|_| held.state == UnitState::CameBack)
    }

    /// Each unit that a removal of `work` takes with it, by its id, in
    /// their order: for a unit each queued unit that waits for it, directly
    /// or through others, and for a bolt each of its units that is queued or
    /// came back.
    pub fn dependents(&self, work: &Work) -> Vec<String> {
        let units = &self.plan.units;
        let mut found = BTreeSet::new();
        match work.kind {
            WorkType::Bolt => {
                let of_it = units.iter().filter(|unit| {
                    unit.bolt.as_ref() == Some(&work.id)
                        && matches!(unit.state, UnitState::Queued | UnitState::CameBack)
                });
                found.extend(of_it.map(|unit| unit.id.clone()));
            }
            WorkType::Unit => {
                let mut from = vec![&work.id];
                while let Some(waited) = from.pop() {
                    let waits = units.iter().filter(|unit| {
                        unit.state == UnitState::Queued && unit.waits.contains(waited)
                    });
                    for unit in waits {
                        if unit.id != work.id && found.insert(unit.id.clone()) {
                            from.push(&unit.id);
                        }
                    }
                }
            }
        }
        found.into_iter().collect()
    }

    /// The hash of `work` as the plan holds it, with each unit that a
    /// removal of it takes: none where the plan does not hold it.
    pub fn work_hash(&self, work: &Work) -> Option<String> {
        let held = match work.kind {
            WorkType::Unit => whole(self.plan.unit(&work.id)?),
            WorkType::Bolt => {
                let bolt = self.plan.bolt(&work.id)?;
                json!({
                    "bolt": bolt.bolt,
                    "repository": bolt.repository,
                    "name": bolt.name,
                    "goal": bolt.goal,
                })
            }
        };
        let dependents = self.dependents(work);
        let dependents = dependents.iter().filter_map(|id| self.plan.unit(id));
        Some(sha256(&canonical(&json!({
            "format": "rollway-work/1",
            "type": work.kind,
            "work": held,
            "dependents": dependents.map(whole).collect::<Vec<_>>(),
        }))))
    }
}

/// `unit` as the hash of a removal holds it.
fn whole(unit: &Unit) -> Value {
    let sorted = |texts: &[String]| {
        let mut texts = texts.to_vec();
        texts.sort();
        texts
    };
    json!({
        "id": unit.id,
        "repository": unit.repository,
        "bolt": unit.bolt,
        "name": unit.name,
        "kind": unit.kind,
        "words": unit.words,
        "points": unit.points,
        "claims": sorted(&unit.claims),
        "waits": sorted(&unit.waits),
    })
}

/// The end of a launch. A unit whose place landed, or had nothing left to
/// do, has merged. Any other end brings it back, and so does the refusal of
/// a launch that never started it. The end of a bolt's launch changes
/// nothing of the plan.
pub(crate) fn finish(standing: &mut Standing, end: &FinishTry) -> Result<(), Refusal> {
    let id = &end.work.id;
    if end.work.kind == WorkType::Bolt {
        return known_bolt(&standing.plan, id);
    }
    let outcome = match end.outcome {
        Outcome::Landed | Outcome::Done => return merge(standing, id),
        Outcome::Dropped => TryEnd::Dropped,
        Outcome::Refused => TryEnd::Refused,
        Outcome::Canceled => TryEnd::Canceled,
    };
    let unit = known_unit(&standing.plan, id)?;
    match unit.state {
        UnitState::Started => {}
        UnitState::Queued => turn_has_come(&standing.plan, unit)?,
        _ => return Err(not_started(unit)),
    }
    if standing
        .tries(id)
        .iter()
        .any(|each| each.launch == end.launch)
    {
        return Err(Refusal::new(
            Rule::LaunchNotLast,
            format!(
                "the plan holds the end of the launch {} of {} already",
                end.launch,
                unit_words(unit)
            ),
        ));
    }
    standing.tries.entry(id.clone()).or_default().push(Try {
        launch: end.launch.clone(),
        outcome,
        words: end.words.clone(),
        head: end.head.clone(),
        asked: None,
    });
    set(&mut standing.plan, id, UnitState::CameBack);
    Ok(())
}

/// A unit merged: one that runs, and one that came back since, or that was
/// queued again, where an earlier try of it landed.
pub(crate) fn merge(standing: &mut Standing, id: &str) -> Result<(), Refusal> {
    let unit = known_unit(&standing.plan, id)?;
    let has_run = match unit.state {
        UnitState::Started | UnitState::CameBack => true,
        UnitState::Queued => !standing.tries(id).is_empty(),
        UnitState::Merged | UnitState::Dropped => false,
    };
    if !has_run {
        return Err(not_started(unit));
    }
    set(&mut standing.plan, id, UnitState::Merged);
    Ok(())
}

/// A unit that came back queued again, where its bolt still takes work. A bolt's place starts again with no
/// change of the plan.
pub(crate) fn retry(standing: &mut Standing, retry: &Retry) -> Result<(), Refusal> {
    let id = &retry.work.id;
    if retry.work.kind == WorkType::Bolt {
        return bolt_open(&standing.plan, id).map(|_| ());
    }
    let unit = known_unit(&standing.plan, id)?;
    if unit.state != UnitState::CameBack {
        return Err(Refusal::new(
            Rule::UnitNotCameBack,
            format!(
                "{} is {}, so no try of it waits for an answer",
                unit_words(unit),
                unit_state_words(unit.state)
            ),
        ));
    }
    answers_last(standing, unit, Some(&retry.launch))?;
    if let Some(bolt) = &unit.bolt {
        bolt_open(&standing.plan, bolt)?;
    }
    if let Some(last) = standing
        .tries
        .get_mut(id)
        .and_then(|tries| tries.last_mut())
    {
        last.asked.clone_from(&retry.words);
    }
    set(&mut standing.plan, id, UnitState::Queued);
    Ok(())
}

/// Work removed from the plan with each unit that goes with it. A bolt that
/// this leaves with nothing to do and nothing merged is dropped with it.
pub(crate) fn remove(standing: &mut Standing, remove: &Remove) -> Result<(), Refusal> {
    let id = &remove.work.id;
    let (named, bolt) = match remove.work.kind {
        WorkType::Unit => {
            let unit = known_unit(&standing.plan, id)?;
            if !matches!(unit.state, UnitState::Queued | UnitState::CameBack) {
                return Err(not_queued(unit));
            }
            answers_last(standing, unit, remove.launch.as_ref())?;
            (unit_words(unit), unit.bolt.clone())
        }
        WorkType::Bolt => {
            let bolt = bolt_open(&standing.plan, id)?;
            let mut units = standing.plan.units.iter();
            let runs = units
                .find(|unit| unit.bolt.as_ref() == Some(id) && unit.state == UnitState::Started);
            if let Some(unit) = runs {
                return Err(Refusal::new(
                    Rule::BoltHasWork,
                    format!(
                        "{} holds {}, which is started",
                        bolt_words(bolt),
                        unit_words(unit)
                    ),
                ));
            }
            (bolt_words(bolt), Some(id.clone()))
        }
    };
    let dependents = as_read(standing, &named, remove)?;
    for unit in &dependents {
        set(&mut standing.plan, unit, UnitState::Dropped);
    }
    if remove.work.kind == WorkType::Unit {
        set(&mut standing.plan, id, UnitState::Dropped);
    }
    let bolt = bolt.filter(|bolt| remove.work.kind == WorkType::Bolt || is_empty(standing, bolt));
    if let Some(bolt) = bolt {
        drop_bolt(&mut standing.plan, &bolt);
    }
    Ok(())
}

/// The units that go with the work of `remove`, named by `named`, where the
/// act names just those and its maker read them and the work as they stand.
fn as_read(standing: &Standing, named: &str, remove: &Remove) -> Result<Vec<String>, Refusal> {
    let dependents = standing.dependents(&remove.work);
    let mut given = remove.dependents.clone();
    given.sort();
    if given != dependents {
        let names = dependents.iter().filter_map(|id| standing.plan.unit(id));
        let names: Vec<String> = names.map(unit_words).collect();
        let names = if names.is_empty() {
            "no unit".to_owned()
        } else {
            names.join(", ")
        };
        return Err(Refusal::new(
            Rule::DependentsDiffer,
            format!(
                "a removal of {named} takes {names} with it, and this one does not name just that"
            ),
        ));
    }
    let held = standing.work_hash(&remove.work).unwrap_or_default();
    if held != remove.work_hash {
        return Err(Refusal::new(
            Rule::WorkChangedSince,
            format!(
                "{named} is not as the maker of this act read it: the act names it by the hash {}, and its hash is {held}; read it again",
                remove.work_hash
            ),
        ));
    }
    Ok(dependents)
}

/// That the maker of `remove` read its work as `standing` holds it.
pub(crate) fn unchanged(standing: &Standing, remove: &Remove) -> Result<(), Refusal> {
    let named = match remove.work.kind {
        WorkType::Unit => unit_words(known_unit(&standing.plan, &remove.work.id)?),
        WorkType::Bolt => bolt_words(bolt_open(&standing.plan, &remove.work.id)?),
    };
    as_read(standing, &named, remove).map(|_| ())
}

/// Whether nothing of the open bolt `bolt` is left to do and nothing of it
/// merged, with no waiting proposal that puts work in it.
fn is_empty(standing: &Standing, bolt: &str) -> bool {
    if !standing.plan.bolt(bolt).is_some_and(Bolt::is_open) {
        return false;
    }
    let mut units = standing.plan.units.iter();
    let mut waiting = standing
        .proposals
        .iter()
        .filter(|proposal| proposal.waits());
    units.all(|unit| unit.bolt.as_deref() != Some(bolt) || unit.state == UnitState::Dropped)
        && !waiting.any(|proposal| {
            let view = View::of(proposal, &standing.plan, proposal.last_change());
            let is_in = view
                .staying()
                .any(|unit| unit.bolt.as_deref() == Some(bolt));
            is_in
        })
}

fn drop_bolt(plan: &mut Plan, id: &str) {
    let Some(bolt) = plan.bolt_mut(id) else {
        return;
    };
    bolt.state = BoltState::Dropped;
    bolt.held = false;
    let repository = bolt.repository.clone();
    plan.dequeue(&repository, id);
}

fn set(plan: &mut Plan, id: &str, state: UnitState) {
    if let Some(unit) = plan.unit_mut(id) {
        unit.state = state;
    }
}

fn known_bolt(plan: &Plan, id: &str) -> Result<(), Refusal> {
    let unknown = || {
        Refusal::new(
            Rule::BoltNotOpen,
            format!("bolt {id} is no bolt of the plan"),
        )
    };
    plan.bolt(id).map(|_| ()).ok_or_else(unknown)
}

/// That an answer about `unit` names its last launch that ended, or none
/// where none has.
fn answers_last(standing: &Standing, unit: &Unit, named: Option<&String>) -> Result<(), Refusal> {
    let last = standing.tries(&unit.id).last().map(|last| &last.launch);
    if last == named {
        return Ok(());
    }
    let words = |launch: Option<&String>| launch.map_or("no launch".to_owned(), String::clone);
    Err(Refusal::new(
        Rule::LaunchNotLast,
        format!(
            "this answers {}, and the last launch of {} that ended is {}",
            words(named),
            unit_words(unit),
            words(last)
        ),
    ))
}

/// The refusal of an end of `unit`, which does not run.
pub(crate) fn not_started(unit: &Unit) -> Refusal {
    Refusal::new(
        Rule::UnitNotStarted,
        format!(
            "{} is {}, not started",
            unit_words(unit),
            unit_state_words(unit.state)
        ),
    )
}

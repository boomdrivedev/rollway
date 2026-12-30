//! The units that have started, each as its present attempt leaves it: the
//! versions and the words that it rests on, by the one function of the rules
//! ([`rests_on`]), so that planning and the judge of the amendments never
//! differ (a-changed-claim-reaches-work-in-flight-as-an-amendment;
//! a-rule-two-tools-apply-has-one-owner).

use std::collections::{BTreeMap, BTreeSet};

use rollway_rules::act::WorkType;
use rollway_rules::amendments::rests_on;
use rollway_rules::records;
use rollway_rules::{launch_id, Standing, Taken, TryEnd, UnitState};

use super::reasons::Left;
use super::walk::{newer, Questions};
use crate::events::v1::{UnitAmendment, WorkAttemptAmended};

/// A unit that has started, as its present attempt leaves it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Started {
    /// The unit, by its id.
    pub unit: String,
    pub repository: String,
    pub name: String,
    /// The launch of its attempt.
    pub launch: String,
    /// The id of each amendment of the attempt, also of one that does not
    /// count, in the store's order.
    pub amended: Vec<String>,
    /// The versions that it rests on.
    pub claims: Vec<String>,
    /// Its present words: those of the last amendment that counts, else the
    /// plan's.
    pub words: String,
    /// The last amendment that counts, by its id, or none.
    pub last: Option<String>,
}

/// Each started unit of `standing`, the plan of `drive`, where `starts` has the
/// last start of each unit, `amended` are the amendments of the drive's store in
/// its order and `refused` the ids of those that were refused, as the run's brief
/// names them.
///
/// The plan alone says that a unit has started, so one whose launch flume does
/// not hold yet is as any other
/// (a-unit-starts-in-the-plan-before-its-launch-is-asked-for). Its attempt is
/// that of the launch that its start names. A `v1.UnitStarted` names none, and
/// the launch is then the one that the rules make for its try.
pub fn started(
    drive: &str,
    (standing, starts): (&Standing, &BTreeMap<String, records::Started>),
    amended: &[WorkAttemptAmended],
    refused: &BTreeSet<String>,
) -> Vec<Started> {
    let units = standing.plan.units.iter();
    let units = units.filter(|unit| unit.state == UnitState::Started);
    units
        .map(|unit| {
            let named = starts.get(&unit.id).and_then(|start| start.launch.clone());
            let launch = named.unwrap_or_else(|| {
                let attempt = standing.tries(&unit.id).len() + 1;
                launch_id(drive, WorkType::Unit, &unit.id, attempt)
            });
            let of_attempt = amended.iter();
            let of_attempt =
                of_attempt.filter(|one| one.unit.0 == unit.id && one.launch.0 == launch);
            let written: Vec<UnitAmendment> = of_attempt.map(|one| one.amendment.clone()).collect();
            let rests_on = rests_on(&unit.claims, &written, refused);
            let mut each = written.iter();
            let last = each.find(|one| Some(&one.id) == rests_on.last.as_ref());
            Started {
                unit: unit.id.clone(),
                repository: unit.repository.clone(),
                name: unit.name.clone(),
                launch,
                amended: written.iter().map(|one| one.id.clone()).collect(),
                claims: rests_on.claims,
                words: last.map_or(&unit.words, |one| &one.words).clone(),
                last: rests_on.last,
            }
        })
        .collect()
}

/// Each amendment of `amended`, those of the drive's store in its order, that a
/// place of an ended try took, as far as the store says it, and for which
/// planning has not answered in `standing`: its try had a place, and `refused`,
/// the ids of those that no place took, does not name it. Each is of a unit that
/// came back or is queued again, which waits for planning before it starts
/// ([`Standing::waits_for_planning`]).
pub fn taken_before(
    standing: &Standing,
    amended: &[WorkAttemptAmended],
    refused: &BTreeSet<String>,
) -> Vec<Taken> {
    // A launch that was refused or canceled made no place.
    let had_place = |one: &&WorkAttemptAmended| {
        let mut tries = standing.tries(&one.unit.0).iter();
        tries.any(|each| each.launch == one.launch.0 && each.outcome == TryEnd::Dropped)
    };
    let mut seen = BTreeSet::new();
    let of_ended = amended.iter().filter(had_place);
    let of_ended = of_ended.filter(|one| !refused.contains(&one.amendment.id));
    let of_ended = of_ended.filter(|one| seen.insert(&one.amendment.id));
    let taken = of_ended.map(|one| Taken {
        launch: one.launch.0.clone(),
        amendment: one.amendment.clone(),
    });
    let taken: Vec<Taken> = taken.collect();
    let units = standing.plan.units.iter();
    let units = units.filter(|unit| matches!(unit.state, UnitState::Queued | UnitState::CameBack));
    let unanswered = units.flat_map(|unit| standing.unanswered(unit, &taken));
    unanswered.cloned().collect()
}

/// Each unit of `walked` that had started at the find and that is not as the
/// find read it, by the number of its question, where `started` are the started
/// units now. Its answer is of other work than the unit has now, so the run
/// writes nothing of it, and its rules wait for another run.
pub fn left(walked: &Questions, started: &[Started]) -> Vec<(u32, Left)> {
    let begun = walked.questions.iter().filter(|question| question.begun);
    let left = begun.filter_map(|question| {
        let name = question.unit.as_ref().map_or("", |unit| unit.name.as_str());
        let mut units = started.iter();
        let now = units.find(|one| one.repository == question.repository && one.name == name);
        let why = match now {
            None => "it is not at work any more",
            Some(now) if question.launch.as_ref() != Some(&now.launch) => {
                "its work began again since the run read it"
            }
            Some(now) if now.amended.iter().any(|id| !question.amended.contains(id)) => {
                "it was amended since the run read it"
            }
            Some(_) => return None,
        };
        let left = Left {
            repository: question.repository.clone(),
            unit: name.to_owned(),
            rules: newer(&question.rules)
                .into_iter()
                .map(str::to_owned)
                .collect(),
            why: why.to_owned(),
        };
        Some((question.question, left))
    });
    left.collect()
}

/// `standing` with the claims and the words of each unit of `started` as its
/// attempt leaves them, for what reads the plan and writes nothing by it.
pub fn resting(standing: &Standing, started: &[Started]) -> Standing {
    let mut standing = standing.clone();
    for one in started {
        let mut units = standing.plan.units.iter_mut();
        if let Some(unit) = units.find(|unit| unit.id == one.unit) {
            unit.claims.clone_from(&one.claims);
            unit.words.clone_from(&one.words);
        }
    }
    standing
}

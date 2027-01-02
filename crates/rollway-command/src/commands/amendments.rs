//! The amendments of the work in flight, on a drive with no cloud
//! (a-changed-claim-reaches-work-in-flight-as-an-amendment). An amendment in
//! Rollway's store proves nothing of itself, so [`looked`] reads what stands
//! behind it: the plan and the ledger from Rollway's store, the planning runs,
//! the ends and what each place took from flume, and the claims from Boom. The
//! one function of the rules then judges it ([`rollway_rules::amendments`]).
//!
//! `rollway status` gives what a look judges ([`Look::given`]), and a pass of
//! `rollway run` hands over by the same look ([`Look::handed_over`]), so the
//! two never differ. Rollway keeps no record of an answer: the same records
//! give the same answer again. The store is shut for each call of another
//! program (a-rollway-command-opens-its-store-only-to-read-or-write-it).
//!
//! [`amended_to`] says by the same judge which units count for a milestone's
//! target by an amendment.
//!
//! What does not read makes an amendment wait and never refuses it, since a
//! refusal is final to whoever wrote it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;

use rollway_rules::act::{Act, OnUnit, WorkType};
use rollway_rules::amendments::{
    amendments, put_on, Answer, Attempt as Of, Given, Is, PlanningRun, Reason, Stands, Version,
    Written,
};
use rollway_rules::owners::BoomEntry;
use rollway_rules::records::Places;
use rollway_rules::{
    judge, launch_id, why_dropped, AmendedTry, Does, GoesOn, Rule, Standing, Unit, UnitState,
};
use serde::Serialize;
use serde_json::{json, Value};
use weir_resident::children::Run;

use super::ask::{Amendments, KIND};
use super::bolts::Bolts;
use super::run::{Clones, Named};
use super::{next_command, Host, Refused, WAITING};
use crate::boom;
use crate::events::v1::{UnitAmendment, WorkAttemptAmended};
use crate::flume::{self, Amended, Fault, Over};
use crate::ledger::Ledger;
use crate::new_work;
use crate::planning::find::same_rule;
use crate::planning::started::{present_launch, started};
use crate::planning::walk::awaited;
use crate::store::drive_store::Ran;
use crate::store::DriveStore;

/// Why an amendment is refused whose launch Rollway never made.
const NO_ATTEMPT: &str = "its launch is of no attempt of a unit of the plan";

/// What became of an amendment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Became {
    /// flume keeps it now.
    HandedOver,
    /// The next pass hands it over.
    Due,
    Waits,
    Refused,
    /// flume does not keep it, for a fault of its own.
    NotKept,
}

/// An amendment that no place took before the look, with its answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Judged {
    pub(super) unit: Named,
    pub(super) launch: String,
    pub(super) id: String,
    pub(super) answer: Became,
    /// The published word of a refusal, or flume's of one that it does not
    /// keep.
    pub(super) reason: Option<String>,
    pub(super) words: Option<String>,
}

impl Judged {
    pub(super) fn json(&self) -> Value {
        self.unit.json(json!({
            "launch": self.launch,
            "amendment_id": self.id,
            "answer": self.answer,
            "reason": self.reason,
            "words": self.words,
        }))
    }

    /// The amendment and what is said of it, on one line.
    pub(super) fn told(&self) -> String {
        let words = self.words.as_deref().map(flume::plainly);
        let words = words.map_or_else(String::new, |words| format!(": {words}"));
        format!("the amendment {}{words}", self.id)
    }

    /// Whether it was refused for what it is, and not since its work was over.
    fn cannot_stand(&self) -> bool {
        let reasons = [Reason::Follows, Reason::Claims, Reason::MadeBy];
        let mut reasons = reasons.iter().map(word_of);
        self.answer == Became::Refused && reasons.any(|one| self.reason.as_ref() == Some(&one))
    }

    /// What became of it, in words.
    pub(super) fn word(&self) -> &'static str {
        match self.answer {
            Became::HandedOver => "handed over",
            Became::Due => "due",
            Became::Waits => "waits",
            Became::Refused => "refused",
            Became::NotKept => "not kept",
        }
    }
}

/// The attempts that have an amendment, with what was read of each.
pub(super) struct Look {
    attempts: Vec<Attempt>,
    /// The ledger, as the look's one read of the store has it.
    ledger: Option<Arc<dyn Ledger>>,
}

/// One attempt of a unit, with what was read of it.
struct Attempt {
    unit: Named,
    launch: String,
    /// Whether the plan has it.
    is_known: bool,
    /// The location of its open place.
    place: Option<PathBuf>,
    given: Given,
    /// Why nothing of it is judged now.
    unread: Option<String>,
    /// Why the claims of an amendment did not read, by its id.
    claims_unread: BTreeMap<String, String>,
    /// Each version of an amendment that Boom answered that it does not hold.
    not_held: BTreeSet<String>,
}

/// Where an attempt stands, by the plan and by flume's records.
#[derive(Clone, Debug, PartialEq, Eq)]
struct At {
    is_known: bool,
    stands: Stands,
    /// The id of its place in flume's store.
    place: Option<String>,
}

/// Where the attempt of `unit` stands whose launch is `launch`, where `ran`
/// gives the launch and the place of each of the unit's attempts in their order.
/// An attempt is the unit's by the launch that its start names, and by the one
/// that the rules make for its try where no start named any
/// (a-launch-belongs-to-the-unit-whose-start-names-its-id). One that is over
/// stays so, whatever a later one of the same name does. A unit that has started
/// and whose launch flume does not hold has no place yet.
fn stands(
    (drive, standing): (&str, &Standing),
    unit: Option<&Unit>,
    launch: &str,
    ran: &[Ran],
    places: &Places,
) -> At {
    let current = unit.map_or(0, |unit| standing.tries(&unit.id).len() + 1);
    // A unit's row names its last start until the next one, so that start is of
    // an attempt before it where that attempt has its launch or its place.
    let named = |number: usize| {
        let own = ran.get(number - 1)?;
        let mut earlier = ran[..number - 1].iter();
        let is_earlier = earlier.any(|each| {
            own.launch.is_some() && each.launch == own.launch
                || own.place.is_some() && each.place == own.place
        });
        (!is_earlier).then_some(own)
    };
    let is_it = |unit: &Unit, number| match named(number).and_then(|own| own.launch.as_ref()) {
        Some(named) => named == launch,
        None => launch_id(drive, WorkType::Unit, &unit.id, number) == launch,
    };
    let found = unit.and_then(|unit| {
        let number = (1..=current).find(|number| is_it(unit, *number))?;
        Some((unit, number))
    });
    let Some((unit, number)) = found else {
        return At {
            is_known: false,
            stands: Stands::Ended,
            place: None,
        };
    };
    let place = named(number).and_then(|own| {
        let of_launch = || places.made_by(own.launch.as_deref()?);
        own.place.as_deref().or_else(of_launch).map(str::to_owned)
    });
    let end = place.as_deref().and_then(|place| places.end_of(place));
    let end = end.map(|end| end.outcome.as_str());
    let is_current = number == current;
    let stands = match (unit.state, end) {
        (UnitState::Merged, _) if is_current => Stands::Landed,
        (_, Some("landed")) => Stands::Landed,
        (_, Some(_)) => Stands::Ended,
        (UnitState::Started, None) if is_current && place.is_some() => Stands::Open,
        (UnitState::Started, None) if is_current => Stands::NoPlace,
        (UnitState::Queued, None) if is_current => Stands::NoPlace,
        _ => Stands::Ended,
    };
    At {
        is_known: true,
        stands,
        place,
    }
}

fn is_over(stands: Stands) -> bool {
    matches!(stands, Stands::Landed | Stands::Ended)
}

/// Reads what stands behind each amendment of the host's store that no place
/// took, and judges nothing yet. It keeps no store open while it asks flume and
/// Boom, and asks neither where the store holds no amendment.
///
/// `bolts` gives flume's records where this command read them from their
/// start, and else takes them; and it keeps what each attempt that is over
/// took, so that a follow asks for it once.
pub(super) async fn looked(
    (store, run): (&DriveStore, &dyn Run),
    clones: &mut Clones,
    bolts: &mut Bolts,
) -> Result<Look, String> {
    let read = store.reading(|reading| {
        let amended = reading.amendments()?;
        if amended.is_empty() {
            return Ok(None);
        }
        let plan = (reading.standing()?, reading.attempts()?);
        Ok(Some((amended, plan, reading.ledger())))
    });
    let Some((amended, plan, ledger)) = read.await? else {
        return Ok(Look {
            attempts: Vec::new(),
            ledger: None,
        });
    };
    let of = (store.drive().as_str(), run);
    let attempts = attempts(of, amended, &plan, clones, bolts, Judges::AsItEnded);
    Ok(Look {
        attempts,
        ledger: Some(ledger),
    })
}

/// How a look judges the amendments of an attempt that is over.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Judges {
    /// Each is refused, since that work takes no more.
    AsItEnded,
    /// Each by what it is, as if the attempt's place were open still.
    AsItWorked,
}

/// Each attempt of `amended`, the amendments of the drive's store in its order,
/// with what flume and Boom say of it, where the plan gives where each attempt
/// ran.
fn attempts(
    (drive, run): (&str, &dyn Run),
    amended: Vec<WorkAttemptAmended>,
    (standing, ran): &(Standing, BTreeMap<String, Vec<Ran>>),
    clones: &mut Clones,
    bolts: &mut Bolts,
    judges: Judges,
) -> Vec<Attempt> {
    let records_unread = records(run, drive, bolts).err();
    let planning_runs = bolts.places.all_of(KIND).map(|place| PlanningRun {
        place: place.to_owned(),
        host: None,
    });
    let planning_runs: Vec<PlanningRun> = planning_runs.collect();

    let mut boom = Boom::default();
    let mut attempts = Vec::new();
    for ((unit_id, launch), written) in by_attempt(amended) {
        let unit = standing.plan.unit(&unit_id);
        let ran = ran.get(&unit_id).map_or(&[][..], Vec::as_slice);
        let at = stands((drive, standing), unit, &launch, ran, &bolts.places);
        let mut attempt = Attempt {
            unit: unit.map_or_else(|| unknown(&unit_id), Named::of),
            is_known: at.is_known,
            place: None,
            given: Given {
                attempt: Of {
                    stands: at.stands,
                    claims: unit.map(|unit| unit.claims.clone()).unwrap_or_default(),
                    taken: Vec::new(),
                },
                amendments: written,
                planning_runs: planning_runs.clone(),
                versions: Vec::new(),
                accepts: Vec::new(),
            },
            // Only flume's records say which place a launch made, and so what
            // the place of work that is over took. They say too which planning
            // runs there are.
            unread: records_unread.clone().filter(|_| {
                judges == Judges::AsItWorked
                    || !is_over(at.stands)
                    || at.is_known && at.place.is_none()
            }),
            claims_unread: BTreeMap::new(),
            not_held: BTreeSet::new(),
            launch,
        };
        if attempt.unread.is_none() {
            match taken((drive, run), unit, &at, &attempt.launch, clones, bolts) {
                Ok((taken, place)) => {
                    attempt.given.attempt.taken = taken;
                    attempt.place = place;
                }
                Err(why) => attempt.unread = Some(why),
            }
        }
        let as_it_worked = judges == Judges::AsItWorked && at.is_known;
        if as_it_worked {
            attempt.works_again();
        }
        if attempt.unread.is_none() && !is_over(attempt.given.attempt.stands) {
            boom.reads(run, drive, &mut attempt);
        }
        if as_it_worked {
            attempt.is_settled();
        }
        attempts.push(attempt);
    }
    attempts
}

/// Gives `bolts` flume's records from their start, where it does not have them,
/// or says why they do not read.
fn records(run: &dyn Run, drive: &str, bolts: &mut Bolts) -> Result<(), String> {
    if !bolts.read {
        let records = flume::launches(run, drive, 0)?;
        let mut places = Places::default();
        places.take(&records.records);
        (bolts.places, bolts.read) = (places, true);
    }
    Ok(())
}

/// The id of each amendment of an ended try that was refused for what it is,
/// `follows`, `claims` or `made_by`, of a unit that came back or is queued again. One
/// of a version that Boom answers that it does not hold, or holds as proposed, is among
/// them: no member accepted it, and planning writes none such.
/// Each other one has its unit wait for planning before it starts again
/// ([`Standing::amended_tries`]), whether or not a place took it: one whose
/// launch was refused, or whose place ended before it, is lost in the same way.
///
/// Each is judged as if its try worked still. What does not read refuses nothing,
/// so that no unit starts on words that its branch may be past. On a drive with
/// the cloud the broker judges them, so there none is given. flume and Boom are
/// asked only where such a unit has an amendment, and the store is shut meanwhile.
/// `bolts` keeps what each place took, so that a follow asks for it once, and
/// flume's store as it was read, so that the pass's look after it asks for no more.
pub(super) async fn refused_before(
    (store, run): (&DriveStore, &dyn Run),
    clones: &mut Clones,
    bolts: &mut Bolts,
) -> Result<BTreeSet<String>, String> {
    if store.syncing().is_some() {
        return Ok(BTreeSet::new());
    }
    let read = store.reading(|reading| {
        let mut amended = reading.amendments()?;
        if amended.is_empty() {
            return Ok(None);
        }
        let standing = reading.standing()?;
        let ended = standing.amended_tries(&amended, &BTreeSet::new());
        if ended.is_empty() {
            return Ok(None);
        }
        let is_of = |one: &WorkAttemptAmended| ended.iter().any(|try_| try_.launch == one.launch.0);
        amended.retain(is_of);
        let plan = (standing, reading.attempts()?);
        Ok(Some((amended, plan, reading.ledger())))
    });
    let Some((amended, plan, ledger)) = read.await? else {
        return Ok(BTreeSet::new());
    };
    let of = (store.drive().as_str(), run);
    let look = Look {
        attempts: attempts(of, amended, &plan, clones, bolts, Judges::AsItWorked),
        ledger: Some(ledger),
    };
    Ok(look.cannot_stand())
}

/// Why nobody on this computer can judge an amendment of a drive with the cloud.
const CLOUD_JUDGES: &str = "the cloud judges its amendment";

/// What the amendments of the host's store say of the units that one of them would
/// put on a claim of `wanted`, each `<name>@<version>`, that the unit does not name
/// in the plan (a-milestones-state-is-worked-out-and-only-its-reaching-is-stored).
/// flume and Boom are asked only where there is such a unit, with the store shut.
///
/// An amendment counts by no word of its own. The judge of a look answers each: for
/// work that merged, the amendments that its place took count; for a unit at work,
/// each that the judge does not refuse, as its attempt rests on them; and for one that
/// came back or is queued again, each for which it waits for planning. Where the
/// place of work that merged does not read, and on a drive with the cloud, whose
/// broker judges them, nobody here can say it.
pub(super) async fn amended_to(
    (store, run): (&DriveStore, &dyn Run),
    wanted: &BTreeSet<String>,
    clones: &mut Clones,
    bolts: &mut Bolts,
) -> Result<rollway_rules::Amended, String> {
    let mut said = rollway_rules::Amended::default();
    if wanted.is_empty() {
        return Ok(said);
    }
    let read = store.reading(|reading| {
        let amended = reading.amendments()?;
        if amended.is_empty() {
            return Ok(None);
        }
        let standing = reading.standing()?;
        let amended = of_attempts_on(amended, &standing, wanted);
        if amended.is_empty() {
            return Ok(None);
        }
        let plan = (standing, reading.attempts()?);
        Ok(Some((amended, plan, reading.starts()?, reading.ledger())))
    });
    let Some((amended, plan, starts, ledger)) = read.await? else {
        return Ok(said);
    };
    let standing = &plan.0;
    if store.syncing().is_some() {
        for ((id, _), written) in by_attempt(amended) {
            let Some(unit) = standing.plan.unit(&id) else {
                continue;
            };
            let versions = put_on(&unit.claims, &whole(&written), &BTreeSet::new());
            let nobody = || (BTreeSet::new(), CLOUD_JUDGES.to_owned());
            let held = said.not_judged.entry(id).or_insert_with(nobody);
            held.0.extend(versions);
        }
        return Ok(said);
    }

    let drive = store.drive().as_str();
    let is_merged = |id: &str| {
        let unit = standing.plan.unit(id);
        unit.is_some_and(|unit| unit.state == UnitState::Merged)
    };
    let is_present = |one: &&WorkAttemptAmended| {
        let unit = standing.plan.unit(&one.unit.0);
        let unit = unit.filter(|unit| matches!(unit.state, UnitState::Started | UnitState::Merged));
        unit.is_some_and(|unit| present_launch(drive, (standing, &starts), unit) == one.launch.0)
    };
    let present: Vec<WorkAttemptAmended> = amended.iter().filter(is_present).cloned().collect();
    // Units that are queued or came back, whose tries with an amendment are over.
    let ended = standing.amended_tries(&amended, &BTreeSet::new());
    let is_ended =
        |one: &&WorkAttemptAmended| ended.iter().any(|ended| ended.launch == one.launch.0);
    let ended: Vec<WorkAttemptAmended> = amended.iter().filter(is_ended).cloned().collect();

    if !present.is_empty() {
        let judges = Judges::AsItEnded;
        for attempt in attempts((drive, run), present, &plan, clones, bolts, judges) {
            let answers = attempt.judged(&*ledger);
            let refused = answers.iter().filter(|each| each.answer == Is::Refuse);
            let refused = refused.map(|each| each.amendment_id.clone()).collect();
            let given = &attempt.given;
            let versions = put_on(&given.attempt.claims, &whole(&given.amendments), &refused);
            let unit = attempt.unit.unit.clone();
            // Landed work has each amendment that its place did not take refused, so
            // one that waits is of a place that does not read.
            let waits = answers.into_iter().find(|each| each.answer == Is::Wait);
            match waits.filter(|_| is_merged(&unit)) {
                Some(waits) => {
                    let why = waits.words.unwrap_or_default();
                    said.not_judged.insert(unit, (versions, why));
                }
                None => drop(said.gives.insert(unit, versions)),
            }
        }
    }
    if !ended.is_empty() {
        let judges = Judges::AsItWorked;
        let look = Look {
            attempts: attempts((drive, run), ended.clone(), &plan, clones, bolts, judges),
            ledger: Some(ledger),
        };
        let tries = standing.amended_tries(&ended, &look.cannot_stand());
        let standing = standing.with_amended(&tries);
        for unit in &standing.plan.units {
            let unanswered = standing.unanswered(unit).into_iter();
            let pairs = unanswered.flat_map(|one| &one.amendment.claims);
            let versions: BTreeSet<String> = pairs.map(|pair| pair.claim.clone()).collect();
            if !versions.is_empty() {
                said.gives.insert(unit.id.clone(), versions);
            }
        }
    }
    Ok(said)
}

/// Those of `amended` whose attempt has one that puts its unit on a claim of
/// `wanted` which the unit does not name in the plan of `standing`. An attempt is
/// kept whole, since what an amendment follows stands before it.
fn of_attempts_on(
    amended: Vec<WorkAttemptAmended>,
    standing: &Standing,
    wanted: &BTreeSet<String>,
) -> Vec<WorkAttemptAmended> {
    let puts_on = |one: &&WorkAttemptAmended| {
        let unit = standing.plan.unit(&one.unit.0);
        let mut pairs = one.amendment.claims.iter();
        unit.is_some_and(|unit| {
            pairs.any(|pair| wanted.contains(&pair.claim) && !unit.claims.contains(&pair.claim))
        })
    };
    let attempts: BTreeSet<(String, String)> = amended
        .iter()
        .filter(puts_on)
        .map(|one| (one.unit.0.clone(), one.launch.0.clone()))
        .collect();
    let of_one =
        |one: &WorkAttemptAmended| attempts.contains(&(one.unit.0.clone(), one.launch.0.clone()));
    amended.into_iter().filter(of_one).collect()
}

/// The amendments of `written`, in their order.
fn whole(written: &[Written]) -> Vec<UnitAmendment> {
    let each = written.iter();
    each.map(|written| written.amendment.clone()).collect()
}

/// Why Boom did not say which version is in force in the place of each version, by
/// that version.
pub(super) type Unread = BTreeMap<String, String>;

/// A plan with what else says which of its units wait before they start.
#[derive(Clone, Debug, Default)]
pub(super) struct Known {
    /// The plan with the amendments of ended tries for which planning has not
    /// answered, with the versions in force, and with whether new work may start.
    pub(super) standing: Standing,
    pub(super) unread: Unread,
}

impl Known {
    /// `standing`, another plan of the same store, with what this one knows.
    pub(super) fn given_to(&self, standing: &Standing) -> Standing {
        Standing {
            newest: self.standing.newest.clone(),
            stands_for: self.standing.stands_for.clone(),
            new_work: self.standing.new_work.clone(),
            ..standing.with_amended(&self.standing.amended)
        }
    }

    /// Why `unit` waits for planning, for Boom or for the drive's join to a cloud before
    /// it starts, or none where it waits for none of them.
    pub(super) fn why_waits(&self, host: &Host, unit: &Unit) -> Option<String> {
        let for_planning = waits_for_planning(host, &self.standing, unit);
        let why = for_planning.or_else(|| waits_for_boom(&self.standing, &self.unread, unit));
        why.or_else(|| new_work::why_waits(&self.standing, unit))
    }

    /// Whether `unit` would have its turn but for the drive's join to a cloud.
    pub(super) fn waits_for_join(&self, unit: &Unit) -> bool {
        new_work::why_waits(&self.standing, unit).is_some()
    }

    /// Why Boom did not say which version is in force of a rule of the queued
    /// `unit`, or none.
    pub(super) fn rules_unread(&self, unit: &Unit) -> Option<String> {
        rules_unread(&self.standing, &self.unread, unit)
    }
}

/// Each version that a queued unit of `standing` names.
pub(super) fn named_by_queued(standing: &Standing) -> BTreeSet<String> {
    named_by(standing.plan.units.iter())
}

/// Each version that a queued one of `units` names.
fn named_by<'a>(units: impl Iterator<Item = &'a Unit>) -> BTreeSet<String> {
    let queued = units.filter(|unit| unit.state == UnitState::Queued);
    queued
        .flat_map(|unit| unit.claims.iter().cloned())
        .collect()
}

/// The same as [`named_by_queued`], and each version of a unit that a waiting proposal adds or changes,
/// which its yes would queue.
fn named_to_start(standing: &Standing) -> BTreeSet<String> {
    let mut named = named_by_queued(standing);
    let waiting = standing.proposals.iter().filter(|each| each.waits());
    let waiting = waiting.filter_map(|each| standing.proposed(&each.proposal, each.last_change()));
    let to_come = waiting.flat_map(|proposed| proposed.units);
    let to_come = to_come.filter(|unit| matches!(unit.does, Does::Add | Does::Change));
    named.extend(to_come.flat_map(|unit| unit.claims));
    named
}

/// `standing` with what is in force in the place of each version that a queued unit
/// of `repository` names, for the drive `drive`, and why Boom does not say it of
/// one, in its words.
pub(super) fn with_newest_in(
    run: &dyn Run,
    standing: Standing,
    repository: &str,
    drive: &str,
) -> (Standing, Option<String>) {
    let of_it = standing.plan.units.iter();
    let of_it = of_it.filter(|unit| unit.repository == repository);
    let in_force = boom::in_force(run, &named_by(of_it), drive);
    // One silence of Boom is why of each version that is left.
    let why: BTreeSet<String> = in_force.unread.into_values().collect();
    let why: Vec<String> = why.into_iter().collect();
    let standing = Standing {
        newest: Some(in_force.newest),
        ..standing
    };
    (standing, (!why.is_empty()).then(|| why.join("; ")))
}

/// `standing`, the plan of the host's store, as a command knows it that knows
/// nothing of the drive's places yet. The rules then start no unit that waits for
/// planning, none on a version of which Boom does not say whether it is in
/// force, and none while the drive joins a cloud. flume and Boom are asked with the store shut.
pub(super) async fn known(host: &Host, standing: &Standing) -> Result<Known, Refused> {
    let (mut clones, mut bolts) = (Clones::default(), Bolts::default());
    let refused = refused_before((&host.store, &*host.run), &mut clones, &mut bolts);
    let refused = refused.await.map_err(Refused::Words)?;
    let read = host.store.reading(|reading| reading.amendments()).await;
    let written = read.map_err(Refused::Words)?;
    let drive = host.store.drive();
    let in_force = boom::in_force(&*host.run, &named_to_start(standing), drive.as_str());
    let mut standing = Standing {
        newest: Some(in_force.newest),
        new_work: host.new_work(),
        ..standing.with_amended(&standing.amended_tries(&written, &refused))
    };
    if in_force.silent.is_none() {
        for repository in waits_for_an_ask(&standing) {
            // Where Boom does not say it, the line gives the ask, and no drop.
            if let Ok(rules) = boom::rules_for(&*host.run, &repository, drive.as_str()) {
                standing.stands_for.insert(repository, rules);
            }
        }
    }
    Ok(Known {
        standing,
        unread: in_force.unread,
    })
}

/// Each repository with a unit of `standing` that waits for planning and for no
/// proposal: what its line gives turns on which rules stand there.
pub(super) fn waits_for_an_ask(standing: &Standing) -> BTreeSet<String> {
    let units = standing.plan.units.iter();
    let waits = units.filter(|unit| {
        standing.waits_for_planning(unit) && standing.goes_on(unit) != GoesOn::Proposal
    });
    waits.map(|unit| unit.repository.clone()).collect()
}

/// What the line of a unit says that waits for planning before it starts.
pub(super) const WAITS_FOR_PLANNING: &str = "waits for planning: a rule of it changed";

/// What lets `unit` of `standing`, which waits for planning, go on, in words, and
/// the command of that: the answer to the proposal that waits in its repository, or
/// a member's ask for the plan of each rule that it waits for, which plans them
/// whatever the state of their intents, or the drop, where no rule stands for the
/// repository in the place of one of them, or a person took one out of force. On a
/// drive with the cloud, `is_cloud`, a planning run starts by itself where an intent of
/// the rule is in progress.
pub(super) fn goes_on(standing: &Standing, unit: &Unit, is_cloud: bool) -> (String, String) {
    match standing.goes_on(unit) {
        GoesOn::Proposal => (
            "after the proposal that waits".to_owned(),
            WAITING.to_owned(),
        ),
        GoesOn::Ask(command) if is_cloud => (
            "where no intent of the rule is in progress, ask for its plan".to_owned(),
            command,
        ),
        GoesOn::Ask(command) => ("ask for the rule's plan".to_owned(), command),
        GoesOn::Drop {
            command,
            lost,
            deprecated,
        } => {
            let why = why_dropped(&unit.repository, &lost, &deprecated);
            let any_more = if lost.is_empty() { "" } else { " any more" };
            (format!("{why}{any_more}, so drop the unit"), command)
        }
    }
}

/// Why `unit` of `standing` does not start again, and what lets it go on, with the
/// command, where it waits for planning; none where it does not. Nobody is to try
/// it again.
pub(super) fn waits_for_planning(host: &Host, standing: &Standing, unit: &Unit) -> Option<String> {
    if !standing.waits_for_planning(unit) {
        return None;
    }
    let (words, command) = goes_on(standing, unit, host.store.syncing().is_some());
    let command = next_command(host, &command);
    // One that only a drop takes further starts by no plan.
    let starts = if matches!(standing.goes_on(unit), GoesOn::Drop { .. }) {
        ""
    } else {
        "it starts by itself once its plan rests on the rule as it stands; "
    };
    Some(format!("{WAITS_FOR_PLANNING}; {starts}{words}: {command}"))
}

/// What the line of a unit says that would start, but that Boom does not say which
/// version of a rule of it is in force.
pub(super) const WAITS_FOR_BOOM: &str =
    "waits for Boom: it does not say whether a rule of it changed";

/// Whether `unit` of `standing` waits for Boom: whether nothing refuses its start but
/// that a version in force is not known. One that waits for another unit, or whose
/// bolt came back, waits for that first.
pub(super) fn is_for_boom(standing: &Standing, unit: &Unit) -> bool {
    let bolt = unit.bolt.as_deref().and_then(|id| standing.plan.bolt(id));
    if bolt.is_some_and(|bolt| bolt.came_back) || standing.not_known(unit).is_empty() {
        return false;
    }
    let start = Act::StartUnit(OnUnit {
        unit: unit.id.clone(),
    });
    judge(&mut standing.clone(), &start).is_err_and(|refusal| refusal.rule == Rule::RuleNotKnown)
}

/// Why Boom did not say which version is in force in the place of one that the
/// queued `unit` of `standing` names, by `unread`; none where it said it of each.
pub(super) fn rules_unread(standing: &Standing, unread: &Unread, unit: &Unit) -> Option<String> {
    let missing = standing.not_known(unit).into_iter();
    let mut said: Vec<&str> = Vec::new();
    for why in missing.filter_map(|claim| unread.get(claim)) {
        if !said.contains(&why.as_str()) {
            said.push(why);
        }
    }
    (!said.is_empty()).then(|| said.join("; "))
}

/// Why `unit` of `standing` waits for Boom, with Boom's words by `unread`, or none
/// where it does not.
pub(super) fn waits_for_boom(standing: &Standing, unread: &Unread, unit: &Unit) -> Option<String> {
    if !is_for_boom(standing, unit) {
        return None;
    }
    let why = rules_unread(standing, unread, unit);
    let why = why.map_or_else(String::new, |why| format!("; {why}"));
    Some(format!("{WAITS_FOR_BOOM}{why}"))
}

/// The id of each amendment that was refused, of the present attempts of the
/// started units of `repository` and of the ended tries of its units that are to
/// start again, for the brief of a planning run of a drive with
/// no cloud (a-planning-launch-reads-the-drive-only-through-its-brief). So the
/// run takes a unit to rest on what `rollway status` does.
///
/// One of a present attempt that is refused since its work landed or ended is
/// not given: that work takes no other amendment. One that does not read waits, so
/// it is not given either. On a drive with the cloud the broker says which it refused, in the
/// briefs that it composes, and none is given here. A drive with no store has
/// none, and none is made. flume and Boom are asked only where one of the units
/// has an amendment.
pub(crate) async fn refused_in(
    store: &DriveStore,
    run: &dyn Run,
    repository: &str,
) -> Result<Vec<String>, String> {
    if store.syncing().is_some() || !store.is_there() {
        return Ok(Vec::new());
    }
    let read = store.reading(|reading| {
        let plan = (reading.standing()?, reading.starts()?);
        Ok((plan, reading.amendments()?))
    });
    let ((standing, starts), amended) = read.await?;
    let started = started(
        store.drive().as_str(),
        (&standing, &starts),
        &amended,
        &BTreeSet::new(),
    );
    let of_repository = started.iter().filter(|one| one.repository == repository);
    let present: BTreeSet<&String> = of_repository.flat_map(|one| &one.amended).collect();
    let ended = standing.amended_tries(&amended, &BTreeSet::new());
    let is_of_repository = |one: &AmendedTry| {
        let units = standing.plan.units.iter();
        let mut units = units.filter(|unit| unit.repository == repository);
        units.any(|unit| {
            let mut tries = standing.tries(&unit.id).iter();
            tries.any(|each| each.launch == one.launch)
        })
    };
    let ended = ended.into_iter().filter(is_of_repository);
    let ended: Vec<String> = ended.map(|one| one.amendment.id).collect();
    let (mut clones, mut bolts) = (Clones::default(), Bolts::default());
    let mut refused = Vec::new();
    if !present.is_empty() {
        let look = looked((store, run), &mut clones, &mut bolts).await?;
        let given = look.given().into_iter();
        let given = given.filter(|each| each.cannot_stand() && present.contains(&each.id));
        refused.extend(given.map(|each| each.id));
    }
    if !ended.is_empty() {
        let before = refused_before((store, run), &mut clones, &mut bolts).await?;
        refused.extend(ended.into_iter().filter(|id| before.contains(id)));
    }
    Ok(refused)
}

/// What an ask in `repository` reads of its units: the amendments that were refused,
/// for its brief, and the rules for whose plan a unit waits before it starts, with
/// why Boom does not say it of each. A drive with no store has none of them, and
/// none is made.
pub(crate) async fn asked_in(
    store: &DriveStore,
    run: &dyn Run,
    repository: &str,
) -> Result<Amendments, String> {
    if !store.is_there() {
        return Ok(Amendments::default());
    }
    let refused = refused_in(store, run, repository).await?;
    let read = store.reading(|reading| Ok((reading.standing()?, reading.amendments()?)));
    let (standing, written) = read.await?;
    let known = standing.amended_tries(&written, &refused.iter().cloned().collect());
    let standing = standing.with_amended(&known);
    let (standing, unread) = with_newest_in(run, standing, repository, store.drive().as_str());
    Ok(Amendments {
        refused,
        awaited: awaited(&standing, repository),
        unread,
    })
}

/// The unit `id`, which the plan does not have.
fn unknown(id: &str) -> Named {
    Named {
        unit: id.to_owned(),
        repository: String::new(),
        name: id.to_owned(),
    }
}

/// The amendments `amended` by their unit and launch, each in the store's
/// order.
fn by_attempt(amended: Vec<WorkAttemptAmended>) -> Vec<((String, String), Vec<Written>)> {
    let mut attempts: Vec<((String, String), Vec<Written>)> = Vec::new();
    for each in amended {
        let of = (each.unit.0, each.launch.0);
        let written = Written {
            host: each.host,
            amendment: each.amendment,
        };
        match attempts.iter_mut().find(|(held, _)| *held == of) {
            Some((_, held)) => held.push(written),
            None => attempts.push((of, vec![written])),
        }
    }
    attempts
}

/// The amendments that the place of an attempt took, with the location of one
/// that is open, or why nobody knows. The status of a place counts only where
/// it is this attempt's, since a later attempt's place has the same name.
/// flume's store has a place that is over after its removal
/// (flumes-store-keeps-each-place-after-its-document-goes), and `bolts` holds
/// that store once it was read, so that the two looks of a pass ask for it once.
fn taken(
    (drive, run): (&str, &dyn Run),
    unit: Option<&Unit>,
    at: &At,
    launch: &str,
    clones: &mut Clones,
    bolts: &mut Bolts,
) -> Result<(Vec<UnitAmendment>, Option<PathBuf>), String> {
    let (Some(unit), Some(place)) = (unit, &at.place) else {
        return Ok((Vec::new(), None));
    };
    let is_over = is_over(at.stands);
    if let Some(taken) = bolts.over.get(launch).filter(|_| is_over) {
        return Ok((taken.clone(), None));
    }
    let name = flume::place_name(&unit.kind, &unit.name);
    let status = clones
        .folder(run, &unit.repository)
        .and_then(|folder| flume::status(run, &folder, &name));
    let held = status.map(|held| held.filter(|held| held.store_id.as_ref() == Some(place)));
    let (taken, location) = match held {
        Ok(Some(held)) => (held.amendments()?, held.place),
        Err(why) if !is_over => return Err(why),
        Ok(None) if !is_over => {
            return Err(format!(
                "flume holds the place {name} no more, or another one"
            ));
        }
        _ => {
            let kept = &mut bolts.kept;
            let kept = kept.get_or_insert_with(|| flume::kept_places(run, drive));
            let kept = kept.as_ref().map_err(Clone::clone)?;
            let held = kept.get(place).cloned();
            let held = held.unwrap_or_else(|| {
                Err("flume's store does not hold its place, so nothing says which amendments it took".to_owned())
            });
            (held?, None)
        }
    };
    if is_over {
        bolts.over.insert(launch.to_owned(), taken.clone());
    }
    Ok((taken, location))
}

/// What Boom said in one look: its log is several megabytes, so it is read
/// once, and only where an amendment needs it.
#[derive(Default)]
struct Boom {
    accepts: Option<Result<Vec<BoomEntry>, String>>,
    versions: BTreeMap<(String, String), Result<Vec<Version>, String>>,
}

impl Boom {
    /// Reads into `attempt` the versions and the accepts behind the claims of
    /// each amendment that a planning run made and that its place did not
    /// take. The rest are answered with no claim read, so nothing forged costs
    /// a read.
    fn reads(&mut self, run: &dyn Run, drive: &str, attempt: &mut Attempt) {
        let given = &mut attempt.given;
        let taken = |id: &str| given.attempt.taken.iter().any(|one| one.id == id);
        let made = |written: &Written| {
            let by = written.amendment.made_by.as_ref();
            let mut runs = given.planning_runs.iter();
            written.host.is_none() && runs.any(|run| Some(&run.place) == by)
        };
        let needs = given.amendments.iter();
        let needs = needs.filter(|written| made(written) && !taken(&written.amendment.id));
        let needs: Vec<UnitAmendment> = needs.map(|written| written.amendment.clone()).collect();
        let mut found: BTreeMap<String, Version> = BTreeMap::new();
        let mut named = BTreeSet::new();
        for amendment in needs {
            let accepts = self
                .accepts
                .get_or_insert_with(|| boom::accepts(run, drive));
            if let Err(why) = accepts {
                attempt.claims_unread.insert(amendment.id, why.clone());
                continue;
            }
            for pair in amendment.claims {
                let of = (pair.claim, pair.replaces);
                let versions = self
                    .versions
                    .entry(of.clone())
                    .or_insert_with(|| boom::versions(run, &of.0, &of.1, drive));
                match versions {
                    Ok(versions) => {
                        for version in versions.iter() {
                            // One that was read whole says what it superseded.
                            let held = found
                                .entry(version.claim.clone())
                                .or_insert_with(|| version.clone());
                            if held.supersedes.is_empty() {
                                held.supersedes.clone_from(&version.supersedes);
                            }
                        }
                        if !versions.iter().any(|version| version.claim == of.0) {
                            attempt.not_held.insert(of.0.clone());
                        }
                    }
                    Err(why) => {
                        let unread = &mut attempt.claims_unread;
                        unread.entry(amendment.id.clone()).or_insert(why.clone());
                    }
                }
                named.extend(of.0.split_once('@').map(|(_, version)| version.to_owned()));
            }
        }
        given.versions = found.into_values().collect();
        if let Some(Ok(accepts)) = &self.accepts {
            let is_of = |entry: &&BoomEntry| named.iter().any(|one| entry.signed.contains(one));
            given.accepts = accepts.iter().filter(is_of).cloned().collect();
        }
    }
}

impl Attempt {
    /// Has it judged as if its place were open still. The plan can have answered
    /// for one rule of an amendment and not for another, so the unit rests again
    /// on each version of a rule of it that one of the amendments replaced.
    fn works_again(&mut self) {
        let attempt = &mut self.given.attempt;
        attempt.stands = Stands::Open;
        let written = self.given.amendments.iter();
        let pairs = written.flat_map(|written| &written.amendment.claims);
        let rests: Vec<String> = pairs.map(|pair| pair.replaces.clone()).collect();
        for replaced in rests {
            let mut held = attempt.claims.iter();
            if held.any(|claim| same_rule(claim, &replaced)) && !attempt.claims.contains(&replaced)
            {
                attempt.claims.push(replaced);
            }
        }
    }

    /// Has each version of its amendments judged as it settled for a try that is over:
    /// one that a later one replaced since, or that a person took out of force, was in
    /// force, and one that is only proposed, or that Boom answered that it does not hold,
    /// bound nothing.
    fn is_settled(&mut self) {
        const BOUND_NOTHING: &str = "withdrawn";
        let versions = &mut self.given.versions;
        for version in versions.iter_mut() {
            match version.status.as_str() {
                "superseded" | "deprecated" => "accepted".clone_into(&mut version.status),
                "proposed" => BOUND_NOTHING.clone_into(&mut version.status),
                _ => {}
            }
        }
        let not_held = std::mem::take(&mut self.not_held).into_iter();
        versions.extend(not_held.map(|claim| Version {
            claim,
            status: BOUND_NOTHING.to_owned(),
            base: None,
            supersedes: Vec::new(),
        }));
    }

    /// The answer to each of its amendments that its place did not take. Where
    /// something did not read, an amendment that needs it waits with those
    /// words.
    fn judged(&self, ledger: &dyn Ledger) -> Vec<Answer> {
        let Some(why) = &self.unread else {
            let mut answers = self.by_the_rules(ledger);
            let not_known = answers.iter_mut().filter(|_| !self.is_known);
            not_known.for_each(|each| each.words = Some(NO_ATTEMPT.to_owned()));
            return answers;
        };
        let mut seen = BTreeSet::new();
        let written = self.given.amendments.iter();
        let written = written.filter(|written| seen.insert(&written.amendment.id));
        let waits = written.map(|written| Answer {
            amendment_id: written.amendment.id.clone(),
            answer: Is::Wait,
            reason: None,
            words: Some(why.clone()),
        });
        waits.collect()
    }

    /// The answers of the rules, where an amendment whose claims did not all
    /// read is judged with nothing of Boom. What was read of it can lack the
    /// line to a version that it replaced, and the rules would take that for a
    /// line that is not there. So it waits, and those after it wait for it,
    /// unless it is refused for what no read of Boom can change.
    fn by_the_rules(&self, ledger: &dyn Ledger) -> Vec<Answer> {
        let judged = |given: &Given| amendments(given, &|key| ledger.holder(key));
        let mut answers = judged(&self.given);
        // Those that did not read, and whose answer needs nothing of Boom.
        let mut settled = BTreeSet::new();
        loop {
            let unread = |each: &Answer| {
                let why = self.claims_unread.get(&each.amendment_id)?;
                let needs_boom = matches!(each.reason, None | Some(Reason::Claims));
                (needs_boom && !settled.contains(&each.amendment_id)).then_some(why)
            };
            let mut each = answers.iter().enumerate();
            let first = each.find(|(_, each)| each.answer == Is::Wait || unread(each).is_some());
            let Some((at, why)) = first.and_then(|(at, each)| Some((at, unread(each)?))) else {
                return answers;
            };
            let before = &answers[..at];
            let is_before = |id: &str| before.iter().any(|each| each.amendment_id == id);
            let mut given = self.given.clone();
            given.versions.clear();
            for each in before.iter().filter(|each| each.answer == Is::HandOver) {
                let mut written = self.given.amendments.iter();
                let written = written.find(|one| one.amendment.id == each.amendment_id);
                let taken = &mut given.attempt.taken;
                taken.extend(written.map(|written| written.amendment.clone()));
            }
            let left = &mut given.amendments;
            left.retain(|written| !is_before(&written.amendment.id));
            let mut rest = judged(&given);
            match rest.first_mut() {
                Some(first) if first.answer == Is::Wait => {
                    first.words = Some(format!("Boom does not say how its claims stand: {why}"));
                    answers.truncate(at);
                    answers.extend(rest);
                    return answers;
                }
                _ => settled.insert(answers[at].amendment_id.clone()),
            };
        }
    }

    /// `answer` as what became of its amendment, where one that is to be handed
    /// over is `due`.
    fn gives(&self, answer: Answer) -> Judged {
        let became = match answer.answer {
            Is::HandOver => Became::Due,
            Is::Wait => Became::Waits,
            Is::Refuse => Became::Refused,
        };
        let reason = answer.reason.map(|reason| word_of(&reason));
        self.became(answer.amendment_id, became, reason, answer.words)
    }

    fn became(
        &self,
        id: String,
        answer: Became,
        reason: Option<String>,
        words: Option<String>,
    ) -> Judged {
        Judged {
            unit: self.unit.clone(),
            launch: self.launch.clone(),
            id,
            answer,
            reason,
            words,
        }
    }

    /// Hands over each amendment that the rules let through, in their order,
    /// and gives what became of each. One that flume does not keep is left
    /// out, and one that finds the work over ends the attempt, so the rest is
    /// judged again. After an answer that says neither, nobody knows what
    /// flume holds, so the rest waits for the next pass.
    fn handed_over(mut self, run: &dyn Run, ledger: &dyn Ledger) -> Vec<Judged> {
        let mut said: Vec<Judged> = Vec::new();
        'judged: loop {
            let answers = self.judged(ledger);
            let mut answers = answers.into_iter();
            while let Some(answer) = answers.next() {
                if answer.answer != Is::HandOver {
                    said.push(self.gives(answer));
                    continue;
                }
                let id = answer.amendment_id;
                let written = self.given.amendments.iter();
                let mut written = written.map(|written| &written.amendment);
                let Some(amendment) = written.find(|one| one.id == id).cloned() else {
                    continue;
                };
                let place = self.place.as_deref();
                let place =
                    place.ok_or("flume's status does not say where the place is".to_owned());
                match place.and_then(|place| flume::amend(run, place, &amendment)) {
                    Ok(Amended::Kept { queued }) => {
                        self.given.attempt.taken.push(amendment);
                        let words = queued.then(|| QUEUED.to_owned());
                        said.push(self.became(id, Became::HandedOver, None, words));
                    }
                    Ok(Amended::Refused { reason }) => {
                        let (reason, stands, words) = match reason {
                            Over::Landed => (Reason::Landed, Stands::Landed, "landed"),
                            Over::Ended => (Reason::Ended, Stands::Ended, "ended"),
                        };
                        let words = Some(format!("the unit's work {words}"));
                        let reason = Some(word_of(&reason));
                        said.push(self.became(id, Became::Refused, reason, words));
                        self.given.attempt.stands = stands;
                        self.leaves_out(&said);
                        continue 'judged;
                    }
                    Ok(Amended::NotKept { reason }) => {
                        let words = Some(format!("Flume does not keep it: {}", fault(reason)));
                        let reason = Some(word_of(&reason));
                        said.push(self.became(id, Became::NotKept, reason, words));
                        self.leaves_out(&said);
                        continue 'judged;
                    }
                    Err(why) => {
                        let behind = format!("it waits for the amendment {id} before it");
                        said.push(self.became(id, Became::Waits, None, Some(why)));
                        said.extend(answers.map(|answer| match answer.reason {
                            // That rests on nothing that flume answers.
                            Some(Reason::MadeBy) => self.gives(answer),
                            _ => {
                                let words = Some(behind.clone());
                                self.became(answer.amendment_id, Became::Waits, None, words)
                            }
                        }));
                        break 'judged;
                    }
                }
            }
            break;
        }
        said
    }

    /// Leaves out of what is judged each amendment that `said` has.
    fn leaves_out(&mut self, said: &[Judged]) {
        let is_said = |id: &str| said.iter().any(|each| each.id == id);
        let written = &mut self.given.amendments;
        written.retain(|written| !is_said(&written.amendment.id));
    }
}

/// What is said of an amendment that flume kept for work that waits to merge.
const QUEUED: &str = "the work is in the merge queue, so it can land without it";

/// The published word of `reason`.
fn word_of(reason: &impl Serialize) -> String {
    let word = serde_json::to_value(reason).unwrap_or_default();
    word.as_str().unwrap_or_default().to_owned()
}

/// What `fault` of an amendment means, with none of what flume found.
fn fault(fault: Fault) -> &'static str {
    match fault {
        Fault::SecretInWords => "its words hold what reads as a secret",
        Fault::SecretInChange => "what it says to change holds what reads as a secret",
        Fault::PathInWords => "its words name a path of a computer",
        Fault::PathInChange => "what it says to change names a path of a computer",
        Fault::NoAgent => "the place runs no agent that could take it",
        Fault::Follows => "it does not follow the last amendment that the place took",
        Fault::Other => "it has a fault that Flume gives no word for",
    }
}

impl Look {
    /// The answer to each amendment, with none handed over.
    pub(super) fn given(&self) -> Vec<Judged> {
        let Some(ledger) = &self.ledger else {
            return Vec::new();
        };
        let attempts = self.attempts.iter();
        let answers = attempts.flat_map(|attempt| {
            let answers = attempt.judged(&**ledger).into_iter();
            answers.map(|answer| attempt.gives(answer))
        });
        answers.collect()
    }

    /// The id of each amendment that is refused for what it is.
    fn cannot_stand(&self) -> BTreeSet<String> {
        let refused = self.given().into_iter().filter(Judged::cannot_stand);
        refused.map(|each| each.id).collect()
    }

    /// The same as [`Look::given`], once each amendment that is due is handed to
    /// flume.
    pub(super) fn handed_over(self, run: &dyn Run) -> Vec<Judged> {
        let Some(ledger) = self.ledger else {
            return Vec::new();
        };
        let attempts = self.attempts.into_iter();
        attempts
            .flat_map(|attempt| attempt.handed_over(run, &*ledger))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use rollway_rules::signed::milestones_hash;
    use rollway_rules::{NewWork, Newest};
    use weir_bounded::Halt;
    use weir_resident::children::{Call, Ended};
    use weir_resident::kit::{self, Kit, Scripted, Setup};

    use super::*;
    use crate::commands::ask::{ask, Asked, Asking};
    use crate::commands::back;
    use crate::commands::follow::world::{follows, screen};
    use crate::commands::follow::{passed, Told, What};
    use crate::commands::idle::Idle;
    use crate::commands::milestones::milestones;
    use crate::commands::plan::plan;
    use crate::commands::run::{pass, run, scripts::plan_now, scripts::says_yes};
    use crate::commands::show::show;
    use crate::commands::start::Session;
    use crate::commands::status::status;
    use crate::commands::support::{
        self, a_key, approved, by_ledger, commit, flat, id, logged, unit, with_a_silent_cloud,
        write, AT, ROLLWAY, SIGNATURE,
    };
    use crate::commands::{Host, Refused};
    use crate::planning::acts::{self, Amending};
    use crate::planning::answers::{Checked, ToAmend, Work};
    use crate::planning::started::Started;
    use crate::planning::walk::ChangedRule;
    use crate::sign::soft::{Made, SoftKeys};
    use crate::store::open::tests::folders;

    /// A planning run of the drive, by the id of its place.
    const RUN: &str = "4bf92f3577b34da6a3ce929d0e0e4736";

    /// The claim numbered `n` at its version `at`.
    fn claim(n: u8, at: u8) -> String {
        format!("a-rule-of-{n}@{}", at.to_string().repeat(12))
    }

    /// The id of the place of the unit `0xc0 + n`, at its try `attempt`.
    fn place(n: u8, attempt: u8) -> String {
        format!("{:032x}", 0x1000 * u32::from(attempt) + 0xd0 + u32::from(n))
    }

    /// The launch of the unit `0xc0 + n` at its try `attempt`.
    fn launch(n: u8, attempt: usize) -> String {
        launch_id("local", WorkType::Unit, &id(0xc0 + n), attempt)
    }

    /// The names of the units, by their number.
    fn name(n: u8) -> String {
        format!("unit-{n}")
    }

    /// What a test does to the stand-in once, while flume launches.
    type AtLaunch = Box<dyn FnOnce(&mut State) + Send>;

    /// The hosts's other programs of a test, flume and Boom, as a state that
    /// their calls change.
    #[derive(Clone, Default)]
    struct Programs(Arc<Mutex<State>>);

    #[derive(Default)]
    struct State {
        /// flume's records of launches and ends.
        records: Vec<Value>,
        /// The status of each place that the host holds, by the place's name.
        statuses: BTreeMap<String, Value>,
        /// The places of flume's store.
        store: Vec<Value>,
        /// flume's answer to an amendment, by its id, with the exit code; one
        /// that has none is kept.
        answers: BTreeMap<String, (i32, Value)>,
        /// The amendments that flume was asked to keep, whole.
        amended: Vec<Value>,
        /// The status of the newest version of a claim in Boom, by the claim's
        /// name, where that is not `accepted`.
        stands: BTreeMap<String, &'static str>,
        /// The number of the version of a claim that is in force in Boom, by the
        /// claim's name, where that is not the first.
        in_force: BTreeMap<String, u8>,
        /// The claim that superseded another, by the other's name: that one has no
        /// version in force.
        superseded_by: BTreeMap<String, String>,
        /// The claims whose accept Boom's log does not hold.
        not_accepted: Vec<String>,
        /// The versions of other claims that a version supersedes.
        supersedes: BTreeMap<String, Vec<String>>,
        /// The claims that a person took out of force with nothing in their place.
        deprecated: Vec<String>,
        /// The versions that Boom does not show when it is asked for them.
        not_shown: Vec<String>,
        /// The claims that Boom answers that it does not hold, by their names.
        not_held: Vec<String>,
        /// The claims that stand for no repository, though one can be in force.
        binds_nothing: Vec<String>,
        /// Whether Boom gives no answer.
        is_boom_down: bool,
        /// Whether flume does not run where a launch is asked of it.
        is_launch_down: bool,
        /// Why flume refuses each launch, where it does.
        refuses_launch: Option<&'static str>,
        /// The arguments of each launch that flume was asked for.
        launched: Vec<Vec<String>>,
        /// Each call, by its program and its first arguments.
        calls: Vec<String>,
        /// What a test does at each call.
        at_each: Option<Box<dyn Fn() + Send>>,
        /// What a test does at the next launch that flume is asked for.
        at_launch: Option<AtLaunch>,
    }

    impl Programs {
        fn state(&self) -> std::sync::MutexGuard<'_, State> {
            self.0.lock().unwrap()
        }

        /// The calls made since the last look, whose words begin with `begin`.
        fn calls(&self, begin: &str) -> Vec<String> {
            let state = self.state();
            let calls = state.calls.iter().filter(|call| call.starts_with(begin));
            calls.cloned().collect()
        }

        fn forgets_calls(&self) {
            self.state().calls.clear();
        }

        /// flume holds the place of the unit `n` at its try `attempt`, which
        /// took `amendments`.
        fn holds(&self, n: u8, attempt: u8, amendments: &[Value]) {
            let name = format!("change--{}", name(n));
            let status = json!({
                "store_id": place(n, attempt),
                "place": format!("/places/{name}"),
                "amendments": amendments,
            });
            self.state().statuses.insert(name, status);
        }

        /// flume's store holds the place of the unit `n` at its try `attempt`,
        /// and the host does no more.
        fn removes(&self, n: u8, attempt: u8, amendments: Option<&[Value]>) {
            let mut held = json!({"id": place(n, attempt)});
            if let Some(amendments) = amendments {
                held["amendments"] = json!(amendments);
            }
            let mut state = self.state();
            state.statuses.remove(&format!("change--{}", name(n)));
            state.store.push(held);
        }

        /// flume's records gain the launch of the place `id`, of `kind`.
        fn launches(&self, id: &str, kind: &str, name: &str) {
            let mut state = self.state();
            let number = state.records.len() + 1;
            state
                .records
                .push(json!({"number": number, "place": id, "launch": {
                    "name": name, "kind": kind, "repository": ROLLWAY,
                    "branch": format!("change/{name}"), "base": "main",
                    "launched_at": "2026-12-12T10:00:00Z", "stream": null, "priority": null,
                }}));
        }

        /// They gain the launch of the unit `n` at its try `attempt`, by the id
        /// that its start names, and flume holds its place.
        fn takes(&self, n: u8, attempt: u8) {
            self.launches(&place(n, attempt), "flume/change@5", &name(n));
            let id = json!(launch(n, attempt.into()));
            let last = self.state().records.len() - 1;
            self.state().records[last]["launch"]["launch_id"] = id;
            self.holds(n, attempt, &[]);
        }

        /// They gain the end of the place `id` with `outcome`.
        fn ends(&self, id: &str, outcome: &str) {
            let commit = (outcome == "landed").then(|| "a".repeat(40));
            let mut state = self.state();
            let number = state.records.len() + 1;
            state
                .records
                .push(json!({"number": number, "place": id, "end": {
                    "outcome": outcome, "commit": commit, "ended_at": "2026-12-12T11:00:00Z",
                }}));
        }
    }

    impl State {
        fn flume(&mut self, arguments: &[&str]) -> (i32, Value) {
            let refused = |why: String| (1, json!({"refused": {"refusal": {"reason": why}}}));
            match arguments[..] {
                ["launches", .., after] => {
                    let after: usize = after.parse().unwrap();
                    let records: Vec<_> = self.records.iter().skip(after).collect();
                    let last = self.records.len();
                    (0, json!({"launches": {"launches": records, "last": last}}))
                }
                ["clone", ..] => (0, json!({"clone": {"folder": "/clones/rollway"}})),
                ["status", "--binding", ..] => {
                    let kinds = json!([{"kind": "flume/change@5", "lands": true}]);
                    let held = json!({"binding": {"read": {"branch": "main"}}, "kinds": kinds});
                    (0, json!({"status": {"repositories": [held]}}))
                }
                ["launch", ..] => self.launch(arguments),
                ["status", place, "--line", ..] => {
                    let line =
                        json!({"name": place, "stage": null, "state": "working", "run": null});
                    (0, json!({"lines": {"lines": [line]}}))
                }
                ["status", place, ..] => match self.statuses.get(place) {
                    Some(status) => (0, json!({"status": {"places": [status]}})),
                    None => refused(format!("no place {place} stands on this host")),
                },
                ["store", "--json"] => {
                    let store = json!({"drive": "local", "places": self.store});
                    (0, json!({"stores": [store], "closed": []}))
                }
                ["amend", place, "--amendment", file, "--json"] => {
                    let given = std::fs::read(file).unwrap();
                    let given: Value = serde_json::from_slice(&given).unwrap();
                    self.amended.push(given.clone());
                    let id = given["id"].as_str().unwrap();
                    if let Some(answer) = self.answers.get(id) {
                        return answer.clone();
                    }
                    let name = place.trim_start_matches("/places/");
                    let status = self.statuses.get_mut(name).unwrap();
                    status["amendments"].as_array_mut().unwrap().push(given);
                    (0, json!({"answer": "kept", "queued": false}))
                }
                _ => panic!("flume {arguments:?} was asked"),
            }
        }

        /// flume's answer to a launch, whose place it makes where it refuses
        /// none.
        fn launch(&mut self, arguments: &[&str]) -> (i32, Value) {
            let given = arguments.iter().map(|&each| each.to_owned());
            self.launched.push(given.collect());
            if let Some(at_launch) = self.at_launch.take() {
                at_launch(self);
            }
            if let Some(why) = self.refuses_launch {
                return (1, json!({"refused": {"refusal": {"reason": why}}}));
            }
            let after = |option: &str| {
                let at = arguments.iter().position(|each| *each == option);
                arguments[at.unwrap() + 1]
            };
            let (name, number) = (after("--name"), self.records.len() + 1);
            let place = format!("{number:032x}");
            if after("--kind") == KIND {
                return (
                    0,
                    json!({"launched": {"place": {
                        "place": format!("/places/{name}"), "store_id": place,
                        "identity": "rollway/plan@9",
                    }}}),
                );
            }
            self.records
                .push(json!({"number": number, "place": place, "launch": {
                    "name": name, "kind": "flume/change@5", "repository": ROLLWAY,
                    "branch": format!("change/{name}"), "base": after("--base"),
                    "launched_at": "2026-12-12T10:00:00Z", "stream": null, "priority": null,
                    "launch_id": after("--id"),
                }}));
            let status = json!({
                "store_id": place, "place": format!("/places/change--{name}"), "amendments": [],
            });
            self.statuses.insert(format!("change--{name}"), status);
            (0, json!({"launched": {"place": {"place": place}}}))
        }

        fn boom(&self, arguments: &[&str]) -> Value {
            match arguments[..] {
                ["log", "--json"] => {
                    let of = (1..=9).map(|n| claim(n, 2));
                    let of = of.filter(|claim| !self.not_accepted.contains(claim));
                    let entries = of.map(|claim| {
                        let (name, version) = claim.split_once('@').unwrap();
                        let signed = json!({"format": "boom-entry/1", "act": "accepted",
                            "actor": {"person": "ada"}, "name": name, "version": version});
                        let signed = signed.to_string();
                        json!({"number": 7, "act": "accepted", "counted": true,
                            "signature": a_key().sign("boom", signed.as_bytes()),
                            "signed": signed})
                    });
                    json!({"format": "boom-log/2", "entries": entries.collect::<Vec<_>>()})
                }
                ["show", cited, "--json"] if cited.contains('@') => {
                    let older = self.supersedes.get(cited).into_iter().flatten();
                    let older = older.filter_map(|older| older.split_once('@'));
                    let older = older.map(|(name, at)| json!({"claim": name, "version": at}));
                    let older: Vec<Value> = older.collect();
                    json!({"format": "boom-show/4", "supersedes": older, "intents": []})
                }
                ["repo", "show", "--json"] => json!({"repositories": [
                    {"name": "rollway", "remote": format!("github.com/{ROLLWAY}")},
                ]}),
                ["query", "--repository", "rollway", "--json"] => {
                    let names = (1..=9).map(|n| format!("a-rule-of-{n}"));
                    let stands = names.filter(|name| {
                        !self.superseded_by.contains_key(name)
                            && !self.binds_nothing.contains(name)
                            && !self.deprecated.contains(name)
                    });
                    let claims = stands.map(|name| {
                        let version = self.in_force.get(&name).unwrap_or(&1).to_string();
                        json!({"name": name, "kind": "decision", "version": version.repeat(12),
                            "statement": "The words of a rule."})
                    });
                    json!({"format": "boom-query/3", "claims": claims.collect::<Vec<_>>()})
                }
                ["show", name, "--json"] => {
                    let status = self.stands.get(name).unwrap_or(&"accepted");
                    if support::CLAIM.starts_with(name) {
                        return support::boom_shows(&[support::CLAIM], name).1;
                    }
                    let held = [2, 1].map(|at: u8| format!("{name}@{}", at.to_string().repeat(12)));
                    let held = [held[0].as_str(), held[1].as_str()];
                    let (_, mut shown) = support::boom_shows(&held, name);
                    let in_force = self.in_force.get(name).unwrap_or(&1);
                    shown["accepted"] = json!(in_force.to_string().repeat(12));
                    shown["versions"][0]["status"] = json!(status);
                    if self.deprecated.iter().any(|one| one == name) {
                        shown["accepted"] = Value::Null;
                        shown["versions"][0]["status"] = json!("deprecated");
                    }
                    if let Some(by) = self.superseded_by.get(name) {
                        shown["accepted"] = Value::Null;
                        shown["superseded_by"] = json!([{
                            "claim": by, "version": "1".repeat(12), "status": "superseded",
                            "meant": null,
                        }]);
                    }
                    shown
                }
                _ => panic!("boom {arguments:?} was asked"),
            }
        }
    }

    impl Run for Programs {
        fn output(&self, call: Call, _: &Halt) -> io::Result<Ended> {
            let command = call.command();
            let arguments = command.get_args().map(|each| each.to_str().unwrap());
            let arguments: Vec<&str> = arguments.collect();
            let program = command.get_program().to_str().unwrap();
            let mut state = self.state();
            state
                .calls
                .push(format!("{program} {}", arguments[..2].join(" ")));
            if let Some(at_each) = &state.at_each {
                at_each();
            }
            let (code, answer) = match program {
                "flume" if state.is_launch_down && arguments[0] == "launch" => {
                    return Err(io::ErrorKind::NotFound.into())
                }
                "flume" => state.flume(&arguments),
                "boom" if state.is_boom_down => return Err(io::ErrorKind::NotFound.into()),
                "boom" if state.not_shown.iter().any(|one| one == arguments[1]) => {
                    return Err(io::ErrorKind::NotFound.into())
                }
                "boom" if state.not_held.iter().any(|one| one == arguments[1]) => {
                    support::boom_shows(&[], arguments[1])
                }
                "boom" => (0, state.boom(&arguments)),
                // This host has no clone whose commits a follow reads.
                "git" => return Err(io::ErrorKind::NotFound.into()),
                other => panic!("{other} was asked"),
            };
            Ok(Ended {
                status: Some(ExitStatus::from_raw(code << 8)),
                stopped: None,
                stdout: answer.to_string().into_bytes(),
                stderr: Vec::new(),
                stdout_cut: false,
                stderr_cut: false,
            })
        }
    }

    /// The host of a test whose plan has the units `1..=units`, each with the
    /// claims 1 to 3 at their first version. The first of them are started, as
    /// many as `started` says, and the rest wait for the first. flume holds
    /// each started place, with no amendment, and the planning run [`RUN`],
    /// which ended.
    async fn planned(kit: &Kit, started: u8, units: u8) -> (Host, Programs) {
        let mut host = support::host(kit, "");
        let programs = Programs::default();
        host.run = Box::new(programs.clone());
        let first = id(0xc1);
        let units = (1..=units).map(|n| {
            let waits = if n <= started {
                vec![]
            } else {
                vec![first.as_str()]
            };
            let mut unit = unit(&id(0xc0 + n), None, &name(n), &waits);
            unit["claims"] = json!([claim(1, 1), claim(2, 1), claim(3, 1)]);
            unit
        });
        let units: Vec<Value> = units.collect();
        if !units.is_empty() {
            approved(&host, id(0xa1), &[], &units).await;
        }
        programs.launches(RUN, "rollway/plan@9", "ask-1");
        programs.ends(RUN, "done");
        for n in 1..=started {
            starts(&host, &programs, n, 1).await;
        }
        (host, programs)
    }

    /// Starts the unit `n` at its try `attempt`, in flume and in the plan.
    async fn starts(host: &Host, programs: &Programs, n: u8, attempt: u8) {
        let id_of = place(n, attempt);
        programs.launches(&id_of, "flume/change@5", &name(n));
        programs.holds(n, attempt, &[]);
        let seq = programs.state().records.len();
        let start = json!({
            "unit": id(0xc0 + n), "place": id_of, "branch": "main", "at": AT, "seq": seq,
        });
        write(host, "v1.UnitStarted", start).await;
    }

    /// Writes the start of the unit `n` at its try `attempt` by its launch, as a
    /// pass does before it asks flume for that launch.
    async fn starts_in_the_plan(host: &Host, n: u8, attempt: u8) {
        let start = json!({
            "work": {"type": "unit", "id": id(0xc0 + n)}, "launch": launch(n, attempt.into()),
            "attempt": attempt, "branch": "main", "at": AT,
        });
        write(host, "v1.WorkAttemptStarted", start).await;
    }

    /// The host of a plan whose one unit, 1, has started in the plan alone: a
    /// pass stopped before flume had its launch. The unit has the claims 1 to 3 at
    /// their first version, and the amendment 1, which planning made for that
    /// launch. flume holds the planning run [`RUN`], and does not run where a
    /// launch is asked of it.
    async fn not_confirmed(kit: &Kit) -> (Host, Programs) {
        let mut host = support::host(kit, "");
        let programs = Programs::default();
        host.run = Box::new(programs.clone());
        let mut unit = unit(&id(0xc1), None, &name(1), &[]);
        unit["claims"] = json!([claim(1, 1), claim(2, 1), claim(3, 1)]);
        approved(&host, id(0xa1), &[], &[unit]).await;
        programs.launches(RUN, "rollway/plan@9", "ask-1");
        programs.ends(RUN, "done");
        programs.state().is_launch_down = true;
        starts_in_the_plan(&host, 1, 1).await;
        amends(kit, 1, 1, &amendment(1, None, 1)).await;
        accepts(&programs, 1);
        (host, programs)
    }

    /// Ends the try `attempt` of the unit `n` with `outcome`, in flume and in
    /// the plan.
    async fn ends(host: &Host, programs: &Programs, n: u8, attempt: u8, outcome: &str) {
        programs.ends(&place(n, attempt), outcome);
        let seq = programs.state().records.len();
        let unit = id(0xc0 + n);
        if outcome == "landed" {
            let merged = json!({
                "unit": unit, "branch": "main", "revision": "a".repeat(40), "at": AT, "seq": seq,
            });
            return write(host, "v1.UnitMerged", merged).await;
        }
        let finished = json!({
            "work": {"type": "unit", "id": unit}, "launch": launch(n, attempt.into()),
            "outcome": outcome, "branch": null, "revision": null, "words": null, "head": null,
            "seq": seq, "at": AT,
        });
        write(host, "v1.WorkAttemptFinished", finished).await;
    }

    /// Has the unit `n`, which came back from its try `attempt`, tried again.
    async fn retried(host: &Host, n: u8, attempt: u8) {
        let retry = json!({
            "work": {"type": "unit", "id": id(0xc0 + n)}, "launch": launch(n, attempt.into()),
            "words": null, "member": null, "place": RUN, "request_number": null, "at": AT,
        });
        write(host, "v1.WorkRetryRequested", retry).await;
    }

    /// The amendment numbered `n`, which the planning run made, changes the
    /// claim numbered `of` from its first version to its second, and follows
    /// the amendment numbered `follows`.
    fn amendment(n: u8, follows: Option<u8>, of: u8) -> Value {
        json!({
            "id": id(0x60 + n),
            "follows": follows.map(|n| id(0x60 + n)),
            "made_by": RUN,
            "claims": [{"claim": claim(of, 2), "replaces": claim(of, 1)}],
            "words": format!("The new words of {n}."),
            "change": "What to change.",
        })
    }

    /// Writes `amendment` for the launch of the unit `unit` at its try
    /// `attempt`, as anything that holds the store can.
    async fn amends(kit: &Kit, unit: u8, attempt: usize, amendment: &Value) {
        let amended = json!({
            "unit": id(0xc0 + unit), "launch": launch(unit, attempt), "host": null,
            "amendment": amendment, "at": AT,
        });
        commit(kit, "v1.WorkAttemptAmended", amended).await;
    }

    /// Each amendment of `json`, by its number, its answer and its reason.
    fn answers(json: &Value) -> Vec<(u8, &str, Option<&str>)> {
        let each = json["amendments"].as_array().unwrap().iter();
        let each = each.map(|one| {
            let id = one["amendment_id"].as_str().unwrap();
            let number = u8::from_str_radix(&id[30..], 16).unwrap() - 0x60;
            (
                number,
                one["answer"].as_str().unwrap(),
                one["reason"].as_str(),
            )
        });
        each.collect()
    }

    fn words(json: &Value, at: usize) -> &str {
        json["amendments"][at]["words"].as_str().unwrap_or_default()
    }

    /// Where an attempt stands: one case for each row of the design's table,
    /// and one of an earlier attempt while a later one works in a place of the
    /// same name.
    #[test]
    fn how_the_attempt_of_a_launch_stands() {
        kit::run(Setup::default(), |kit| async move {
            let (host, programs) = planned(&kit, 6, 7).await;
            // 1 works. 2 merged in the plan, 3 and 4 ended in flume alone.
            ends(&host, &programs, 2, 1, "landed").await;
            programs.ends(&place(3, 1), "landed");
            programs.ends(&place(4, 1), "dropped");
            // 5 came back, and 6 was tried again and works.
            ends(&host, &programs, 5, 1, "dropped").await;
            ends(&host, &programs, 6, 1, "dropped").await;
            retried(&host, 6, 1).await;
            starts(&host, &programs, 6, 2).await;
            let read = host
                .store
                .reading(|reading| Ok((reading.standing()?, reading.attempts()?)));
            let (standing, ran) = read.await.unwrap();
            let mut places = Places::default();
            places.take(&flume::launches(&programs, "local", 0).unwrap().records);
            for (n, attempt, stood, of) in [
                (1, 1, Stands::Open, Some(place(1, 1))),
                (2, 1, Stands::Landed, Some(place(2, 1))),
                (3, 1, Stands::Landed, Some(place(3, 1))),
                (4, 1, Stands::Ended, Some(place(4, 1))),
                (5, 1, Stands::Ended, Some(place(5, 1))),
                (5, 2, Stands::Ended, None),
                (6, 1, Stands::Ended, Some(place(6, 1))),
                (6, 2, Stands::Open, Some(place(6, 2))),
                (7, 1, Stands::NoPlace, None),
            ] {
                let unit = id(0xc0 + n);
                let held = standing.plan.unit(&unit);
                let ran = &ran[&unit];
                let plan = ("local", &standing);
                let at = stands(plan, held, &launch(n, attempt), ran, &places);
                let expected = At {
                    is_known: true,
                    stands: stood,
                    place: of,
                };
                assert_eq!(at, expected, "the try {attempt} of {n}");
            }
            let no_attempt = At {
                is_known: false,
                stands: Stands::Ended,
                place: None,
            };
            let plan = ("local", &standing);
            let first = standing.plan.unit(&id(0xc1));
            for (unit, launch) in [(first, launch(1, 2)), (None, launch(9, 1))] {
                assert_eq!(stands(plan, unit, &launch, &[], &places), no_attempt);
            }
        });
    }

    /// Where the attempt of a start that names its launch stands: it has no place
    /// until flume holds that launch, whatever a launch by hand of the same name
    /// did, and it ends with the place that the launch made. A next start has
    /// nothing of the attempt before it.
    #[test]
    fn how_the_attempt_of_a_start_stands_by_its_launch() {
        /// Where the try `attempt` of the unit 1 stands, by the plan and by
        /// flume's records.
        async fn at(host: &Host, programs: &Programs, attempt: usize) -> (Stands, Option<String>) {
            let read = host
                .store
                .reading(|reading| Ok((reading.standing()?, reading.attempts()?)));
            let (standing, ran) = read.await.unwrap();
            let mut places = Places::default();
            places.take(&flume::launches(programs, "local", 0).unwrap().records);
            let unit = id(0xc1);
            let held = standing.plan.unit(&unit);
            let plan = ("local", &standing);
            let at = stands(plan, held, &launch(1, attempt), &ran[&unit], &places);
            assert!(at.is_known);
            (at.stands, at.place)
        }
        kit::run(Setup::default(), |kit| async move {
            let (host, programs) = not_confirmed(&kit).await;
            assert_eq!(at(&host, &programs, 1).await, (Stands::NoPlace, None));
            programs.launches(&place(9, 1), "flume/change@5", &name(1));
            let by_hand = "a launch by hand of its name";
            assert_eq!(
                at(&host, &programs, 1).await,
                (Stands::NoPlace, None),
                "{by_hand}"
            );
            programs.takes(1, 1);
            let first = Some(place(1, 1));
            let open = (Stands::Open, first.clone());
            assert_eq!(at(&host, &programs, 1).await, open);
            ends(&host, &programs, 1, 1, "dropped").await;
            let ended = (Stands::Ended, first);
            assert_eq!(at(&host, &programs, 1).await, ended);
            retried(&host, 1, 1).await;
            assert_eq!(at(&host, &programs, 2).await, (Stands::NoPlace, None));
            starts_in_the_plan(&host, 1, 2).await;
            assert_eq!(at(&host, &programs, 1).await, ended);
            assert_eq!(at(&host, &programs, 2).await, (Stands::NoPlace, None));
            programs.takes(1, 2);
            let second = Some(place(1, 2));
            assert_eq!(
                at(&host, &programs, 2).await,
                (Stands::Open, second.clone())
            );
            ends(&host, &programs, 1, 2, "landed").await;
            assert_eq!(at(&host, &programs, 2).await, (Stands::Landed, second));
        });
    }

    /// An amendment of a unit whose start is in the plan and whose launch flume
    /// has not confirmed waits, in a pass and in the status, and no ask names it as
    /// refused. The pass whose launch flume takes hands it over, once.
    #[test]
    fn an_amendment_waits_until_flume_confirms_the_launch() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = not_confirmed(&kit).await;
            for _ in 0..2 {
                let answer = run(&mut host, None).await.unwrap();
                assert_eq!(answers(&answer.json), [(1, "waits", None)]);
                assert_eq!(words(&answer.json, 0), "it waits for the unit's place");
            }
            let shown = status(&mut host).await.unwrap();
            assert_eq!(answers(&shown.json), [(1, "waits", None)]);
            let refused = refused_in(&host.store, &*host.run, ROLLWAY).await;
            assert_eq!(refused.unwrap(), Vec::<String>::new());
            assert_eq!(programs.state().amended, Vec::<Value>::new());

            programs.state().is_launch_down = false;
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["started"][0]["name"], name(1));
            assert_eq!(answers(&answer.json), [(1, "handed_over", None)]);
            let next = run(&mut host, None).await.unwrap();
            assert_eq!(next.json["amendments"], json!([]));
            assert_eq!(programs.state().amended, [amendment(1, None, 1)]);
            assert_eq!(programs.state().launched.len(), 1);
        });
    }

    /// flume refuses the launch that an amendment waits for: the unit comes back,
    /// and the amendment is of a try that ended. Tried again, the unit waits for
    /// planning and says so with its command. Once planning has answered it starts,
    /// with the words and the rules of that answer and nothing of the amendment.
    #[test]
    fn an_amendment_whose_launch_flume_refuses() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = not_confirmed(&kit).await;
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answers(&answer.json), [(1, "waits", None)]);
            programs.state().is_launch_down = false;
            programs.state().refuses_launch = Some("the disk is full");
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["came_back"][0]["unit"], name(1));
            let ended = [(1, "refused", Some("ended"))];
            assert_eq!(answers(&answer.json), ended);

            programs.state().refuses_launch = None;
            programs.state().launched.clear();
            retried(&host, 1, 1).await;
            let answer = run(&mut host, None).await.unwrap();
            is_held_back(&answer.json, &programs);
            assert_eq!(answers(&answer.json), ended);

            planning_answers(&host, "The words that the plan has now.").await;
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["started"][0]["name"], name(1));
            assert_eq!(answer.json["not_started"], json!([]));
            assert_eq!(answers(&answer.json), ended);
            let brief = launched_again(&programs);
            assert!(
                brief.contains("The words that the plan has now."),
                "{brief}"
            );
            assert!(!brief.contains("The new words of 1."), "{brief}");
            assert_eq!(programs.state().amended, Vec::<Value>::new());
        });
    }

    /// That the pass whose answer is `json` started nothing and asked flume for no
    /// launch, and names the unit 1 as one that waits for planning, with the ask that
    /// lets it go on.
    fn is_held_back(json: &Value, programs: &Programs) {
        assert_eq!(json["started"], json!([]));
        assert_eq!(json["not_started"][0]["name"], name(1));
        let why = json["not_started"][0]["why"].as_str().unwrap();
        assert!(why.starts_with(WAITS_FOR_PLANNING), "{why}");
        let ask = format!("rollway ask {ROLLWAY} a-rule-of-1");
        assert!(why.ends_with(&ask), "{why}");
        assert_eq!(programs.state().launched, Vec::<Vec<String>>::new());
    }

    /// Planning answers for the unit 1 with `words`, on the claim 1 at its second
    /// version, and a member approves it.
    async fn planning_answers(host: &Host, words: &str) {
        let mut changed = unit(&id(0xc1), None, &name(1), &[]);
        changed["does"] = json!("change");
        changed["words"] = json!(words);
        changed["claims"] = json!([claim(1, 2), claim(2, 1), claim(3, 1)]);
        approved(host, id(0xa2), &[], &[changed]).await;
    }

    /// The brief of the one launch that flume was asked for, which is of the
    /// unit's second try and names the claim 1 at its second version.
    fn launched_again(programs: &Programs) -> String {
        let state = programs.state();
        let [asked] = &state.launched[..] else {
            panic!("flume was asked for one launch: {:?}", state.launched);
        };
        let after = |option: &str| {
            let at = asked.iter().position(|each| each == option).unwrap();
            asked[at + 1].clone()
        };
        assert_eq!(after("--id"), launch(1, 2));
        assert_eq!(after("--rule"), claim(1, 2));
        let brief = asked.iter().find(|each| each.starts_with("--brief="));
        brief.unwrap().clone()
    }

    /// The host of a plan whose one unit, 1, was tried again after its first try
    /// ended with nothing merged. Planning wrote the amendment 1 for that try,
    /// and a pass handed it to flume before the end where `is_taken`, and else the
    /// place ended before it.
    async fn tried_again(kit: &Kit, is_taken: bool) -> (Host, Programs) {
        let (mut host, programs) = planned(kit, 1, 1).await;
        if is_taken {
            amends(kit, 1, 1, &amendment(1, None, 1)).await;
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answers(&answer.json), [(1, "handed_over", None)]);
        }
        ends(&host, &programs, 1, 1, "dropped").await;
        if !is_taken {
            amends(kit, 1, 1, &amendment(1, None, 1)).await;
        }
        retried(&host, 1, 1).await;
        accepts(&programs, 1);
        (host, programs)
    }

    /// A unit whose ended try had an amendment is tried again: no pass starts it,
    /// and each command that shows the plan says that it waits for planning. Once a
    /// plan that answers for it is approved it starts by itself, with that plan's
    /// words and none that it had before.
    #[test]
    fn a_unit_tried_again_waits_until_planning_answered() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = tried_again(&kit, true).await;
            let ask = format!("rollway ask {ROLLWAY} a-rule-of-1");
            for _ in 0..2 {
                let answer = run(&mut host, None).await.unwrap();
                assert_eq!(answer.json["started"], json!([]));
                assert_eq!(answer.json["not_started"][0]["name"], name(1));
                let why = answer.json["not_started"][0]["why"].as_str().unwrap();
                assert!(why.starts_with(WAITS_FOR_PLANNING), "{why}");
                assert!(why.ends_with(&ask), "{why}");
            }
            assert_eq!(programs.state().launched, Vec::<Vec<String>>::new());

            let shown = status(&mut host).await.unwrap();
            let queued = &shown.json["queued"][0];
            assert_eq!(queued["waits"], json!(["planning"]));
            assert_eq!(queued["waits_for_planning"], json!(true));
            assert_eq!(shown.json["waiting"], json!([]), "nobody is asked again");
            let text = flat(&shown.text());
            assert!(text.contains(WAITS_FOR_PLANNING), "{text}");
            assert!(text.contains(&ask), "{text}");
            let shown = plan(&mut host, false).await.unwrap();
            let of_plan = &shown.json["repositories"][0]["no_bolt"][0];
            assert_eq!(of_plan["waits_for_planning"], json!(true));
            let text = flat(&shown.text());
            assert!(text.contains(WAITS_FOR_PLANNING), "{text}");
            assert!(text.contains(&ask), "{text}");
            let asked = asked_in(&host.store, &*host.run, ROLLWAY).await.unwrap();
            assert_eq!(asked.refused, Vec::<String>::new());
            assert_eq!(asked.awaited, BTreeSet::from(["a-rule-of-1".to_owned()]));
            let shown = show(&mut host, Some("unit-1"), false).await.unwrap();
            assert_eq!(shown.json["unit"]["waits_for_planning"], json!(true));
            let idle = Idle::read(&host).await.unwrap().unwrap();
            assert_eq!(idle.words(&host), None, "nothing waits for a run");

            let mut changed = unit(&id(0xc1), None, &name(1), &[]);
            changed["does"] = json!("change");
            changed["words"] = json!("The words that planning answered with.");
            changed["claims"] = json!([claim(1, 2), claim(2, 1), claim(3, 1)]);
            approved(&host, id(0xa2), &[], &[changed]).await;
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["started"][0]["name"], name(1));
            assert_eq!(answer.json["not_started"], json!([]));
            let brief = launched_again(&programs);
            let words = "The words that planning answered with.";
            assert!(brief.contains(words), "{brief}");
            assert!(!brief.contains("The words of unit-1."), "{brief}");
            assert!(!brief.contains("The new words of 1."), "{brief}");
        });
    }

    /// Planning answers with the same words: the unit's versions alone change, and
    /// it starts.
    #[test]
    fn planning_answers_with_the_same_words() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = tried_again(&kit, true).await;
            let mut kept = unit(&id(0xc1), None, &name(1), &[]);
            kept["does"] = json!("change");
            kept["claims"] = json!([claim(1, 2), claim(2, 1), claim(3, 1)]);
            approved(&host, id(0xa2), &[], &[kept]).await;
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["started"][0]["name"], name(1));
            let brief = launched_again(&programs);
            assert!(brief.contains("The words of unit-1."), "{brief}");
        });
    }

    /// The unit `0xc0 + n` with no bolt, on the claim `rule`, which a proposal
    /// `does`.
    fn on(n: u8, rule: &str, does: &str) -> Value {
        let mut unit = unit(&id(0xc0 + n), None, &name(n), &[]);
        unit["does"] = json!(does);
        unit["claims"] = json!([rule]);
        unit
    }

    /// A command that shows the plan asks Boom for the rules of each queued unit
    /// and of each that a waiting proposal adds or changes, once for each name, and
    /// for none of a started unit, with the store shut. One of a plan with no rule
    /// asks nothing.
    #[test]
    fn what_a_command_knows_of_the_versions_in_force() {
        async fn read(host: &Host) -> Known {
            let read = host.store.reading(|reading| reading.standing()).await;
            known(host, &read.unwrap()).await.unwrap()
        }
        let newest = |of: &str, in_force: &str| Newest {
            claim: of.to_owned(),
            in_force: Some(in_force.to_owned()),
            deprecated: false,
        };
        kit::run(Setup::default(), |kit| async move {
            let (host, programs) = planned(&kit, 0, 0).await;
            let units = [1, 2, 3].map(|n| on(n, &claim(n, 1), "add"));
            approved(&host, id(0xa1), &[], &units).await;
            starts(&host, &programs, 1, 1).await;
            let units = [on(3, &claim(4, 1), "change"), on(4, &claim(5, 1), "add")];
            support::made(&host, &id(0xa2), &[], &units).await;
            let folders = folders(&kit);
            {
                let mut state = programs.state();
                state.in_force.insert("a-rule-of-2".to_owned(), 2);
                state.not_shown.push("a-rule-of-5".to_owned());
                state.at_each = Some(Box::new(move || {
                    assert_eq!(plan_now(&folders).plan.units.len(), 3);
                }));
            }
            programs.forgets_calls();

            let known = read(&host).await;
            let in_force = [
                newest(&claim(2, 1), &claim(2, 2)),
                newest(&claim(3, 1), &claim(3, 1)),
                newest(&claim(4, 1), &claim(4, 1)),
            ];
            assert_eq!(known.standing.newest.as_deref(), Some(&in_force[..]));
            let unread: Vec<&String> = known.unread.keys().collect();
            assert_eq!(unread, [&claim(5, 1)]);
            let calls = [2, 3, 4, 5].map(|n| format!("boom show a-rule-of-{n}"));
            assert_eq!(programs.calls(""), calls);
            assert!(known
                .standing
                .waits_for_planning(&known.standing.plan.units[1]));
            assert!(!known
                .standing
                .waits_for_planning(&known.standing.plan.units[2]));
        });
        kit::run(Setup::default(), |kit| async move {
            let (host, programs) = planned(&kit, 0, 0).await;
            let unit = support::no_bolt(&id(0xc1), &name(1));
            approved(&host, id(0xa1), &[], &[unit]).await;
            programs.forgets_calls();
            let known = read(&host).await;
            assert_eq!(known.standing.newest, Some(Vec::new()));
            assert!(known.unread.is_empty());
            assert_eq!(programs.calls(""), Vec::<String>::new());
        });
    }

    /// A unit that never started and whose rule was replaced waits for planning
    /// wherever the plan is shown, with the command that lets it go on. Where Boom
    /// does not say which version is in force, one that would start waits for Boom,
    /// with Boom's words, and one that waits for another unit says that. None of
    /// them counts among what waits for a run.
    #[test]
    fn how_the_plan_shows_a_unit_on_a_replaced_rule() {
        /// What each command says of the units: the text of `plan`, `status` and
        /// `show` of the first, the JSON of the first unit by each, and that of the
        /// second by `plan`.
        async fn shown(host: &mut Host) -> ([String; 3], [Value; 3], Value) {
            let by_plan = plan(host, false).await.unwrap();
            let by_status = status(host).await.unwrap();
            let by_show = show(host, Some("unit-1"), false).await.unwrap();
            let texts = [&by_plan, &by_status, &by_show].map(|each| flat(&each.text()));
            let units = &by_plan.json["repositories"][0]["no_bolt"];
            let first = [
                units[0].clone(),
                by_status.json["queued"][0].clone(),
                by_show.json["unit"].clone(),
            ];
            (texts, first, units[1].clone())
        }
        /// Unit 1 on the claim 1, and unit 2 on the claim 2, which waits for it.
        async fn two(kit: &Kit) -> (Host, Programs) {
            let (host, programs) = planned(kit, 0, 0).await;
            let mut second = on(2, &claim(2, 1), "add");
            second["waits"] = json!([{"type": "merged", "unit": id(0xc1)}]);
            let units = [on(1, &claim(1, 1), "add"), second];
            approved(&host, id(0xa1), &[], &units).await;
            (host, programs)
        }
        async fn waits_for_a_run(host: &Host) -> bool {
            let idle = Idle::read(host).await.unwrap().unwrap();
            idle.words(host).is_some()
        }
        let replaced = |programs: &Programs| {
            let in_force = ("a-rule-of-1".to_owned(), 2);
            programs.state().in_force.extend([in_force]);
        };
        let ask = || format!("rollway ask {ROLLWAY} a-rule-of-1");

        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = two(&kit).await;
            let (texts, first, _) = shown(&mut host).await;
            for text in texts {
                assert!(!text.contains("waits for planning"), "{text}");
                assert!(!text.contains("waits for Boom"), "{text}");
            }
            for unit in first {
                assert_eq!(unit["waits_for_planning"], json!(false));
                assert_eq!(unit["rules_unread"], json!(null));
            }
            assert!(waits_for_a_run(&host).await, "an unchanged rule");

            replaced(&programs);
            let (texts, first, second) = shown(&mut host).await;
            for text in texts {
                assert!(text.contains(WAITS_FOR_PLANNING), "{text}");
                assert!(text.contains(&ask()), "{text}");
            }
            for unit in first {
                assert_eq!(unit["waits_for_planning"], json!(true));
                assert_eq!(unit["rules_unread"], json!(null));
            }
            assert_eq!(second["waits_for_planning"], json!(false));
            assert!(!waits_for_a_run(&host).await, "a replaced rule");

            let more = on(3, &claim(3, 1), "add");
            support::made(&host, &id(0xa2), &[], &[more]).await;
            let (texts, _, _) = shown(&mut host).await;
            for text in texts {
                assert!(text.contains(WAITS_FOR_PLANNING), "{text}");
                assert!(text.contains(WAITING) && !text.contains(&ask()), "{text}");
            }
        });

        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = two(&kit).await;
            programs.state().is_boom_down = true;
            let (texts, first, second) = shown(&mut host).await;
            let words = first[0]["rules_unread"].as_str().unwrap();
            for unit in &first {
                assert_eq!(unit["waits_for_planning"], json!(false));
                assert_eq!(unit["rules_unread"], json!(words));
            }
            assert_eq!(second["waits_for_planning"], json!(false));
            assert_eq!(second["rules_unread"], json!(words));
            assert_eq!(first[1]["waits"], json!(["boom"]));
            for text in &texts {
                assert!(text.contains(WAITS_FOR_BOOM), "{text}");
                assert!(!text.contains("rollway ask"), "{text}");
            }
            assert!(!texts[0].contains(words), "{}", texts[0]);
            assert!(texts[1].contains(&flat(words)), "{}", texts[1]);
            assert!(texts[2].contains(&flat(words)), "{}", texts[2]);
            // The second unit says which unit it comes after.
            assert_eq!(texts[0].matches(WAITS_FOR_BOOM).count(), 1, "{}", texts[0]);
            assert!(texts[0].contains("after "), "{}", texts[0]);
            let by_show = show(&mut host, Some("unit-2"), false).await.unwrap();
            assert!(!flat(&by_show.text()).contains(WAITS_FOR_BOOM));
            assert!(!waits_for_a_run(&host).await, "Boom away");
        });

        for is_boom_down in [false, true] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, programs) = two(&kit).await;
                starts(&host, &programs, 1, 1).await;
                ends(&host, &programs, 1, 1, "dropped").await;
                replaced(&programs);
                programs.state().is_boom_down = is_boom_down;
                let session = Session::Place(Some(RUN.to_owned()));
                let named = back::Named::Unit("unit-1");
                let tried = back::retry(&mut host, &session, named, None, None).await;
                let text = flat(&tried.unwrap().answer.text());
                if is_boom_down {
                    assert!(
                        text.contains(&format!("Now it {WAITS_FOR_BOOM}; ")),
                        "{text}"
                    );
                } else {
                    assert!(
                        text.contains(&format!("Now it {WAITS_FOR_PLANNING}")),
                        "{text}"
                    );
                    assert!(text.contains(&ask()), "{text}");
                }
            });
        }
    }

    /// The host of a plan with no unit yet, whose Boom has the first version of each
    /// claim in force.
    async fn with_no_unit(kit: &Kit) -> (Host, Programs) {
        planned(kit, 0, 0).await
    }

    /// The second version of the claim `n` is in force in Boom from now on.
    fn accepts(programs: &Programs, n: u8) {
        let name = format!("a-rule-of-{n}");
        programs.state().in_force.insert(name, 2);
    }

    /// The names that the pass whose answer is `json` gives as started.
    fn started_by(json: &Value) -> Vec<&str> {
        let started = json["started"].as_array().unwrap().iter();
        started.map(|unit| unit["name"].as_str().unwrap()).collect()
    }

    /// The names of the units that it did not start, each with why.
    fn not_started_by(json: &Value) -> Vec<(&str, &str)> {
        let left = json["not_started"].as_array().unwrap().iter();
        left.map(|unit| {
            (
                unit["name"].as_str().unwrap(),
                unit["why"].as_str().unwrap(),
            )
        })
        .collect()
    }

    /// A unit that never started and whose rule was replaced since it was queued is
    /// not started, whether the newer version came before or after the yes, or is of
    /// another claim. It names the ask that lets it go on, and starts once planning
    /// put it on the version in force.
    #[test]
    fn a_queued_unit_whose_rule_was_replaced_waits() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = with_no_unit(&kit).await;
            let queued = on(1, &claim(1, 1), "add");
            approved(&host, id(0xa1), &[], &[queued]).await;
            accepts(&programs, 1);
            let answer = run(&mut host, None).await.unwrap();
            is_held_back(&answer.json, &programs);

            let kept = on(1, &claim(1, 2), "change");
            approved(&host, id(0xa2), &[], &[kept]).await;
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(started_by(&answer.json), [name(1)]);
            assert_eq!(not_started_by(&answer.json), []);
            let [asked] = &programs.state().launched[..] else {
                panic!("flume is asked for one launch");
            };
            let brief = asked.iter().find(|each| each.starts_with("--brief="));
            let brief = brief.unwrap();
            assert!(brief.contains("The words of unit-1."), "{brief}");
            assert!(brief.contains(&claim(1, 2)), "{brief}");
            assert!(!brief.contains(&claim(1, 1)), "{brief}");
        });
        // The rule is replaced while the proposal waits for its yes.
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = with_no_unit(&kit).await;
            accepts(&programs, 1);
            let queued = on(1, &claim(1, 1), "add");
            approved(&host, id(0xa1), &[], &[queued]).await;
            let answer = run(&mut host, None).await.unwrap();
            is_held_back(&answer.json, &programs);
        });
        // The claim 2 superseded the claim 1, and its second version is in force.
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = with_no_unit(&kit).await;
            let queued = on(1, &claim(1, 1), "add");
            approved(&host, id(0xa1), &[], &[queued]).await;
            let by = ("a-rule-of-1".to_owned(), "a-rule-of-2".to_owned());
            programs.state().superseded_by.extend([by]);
            accepts(&programs, 2);
            let answer = run(&mut host, None).await.unwrap();
            let [(unit, why)] = not_started_by(&answer.json)[..] else {
                panic!("one unit waits: {}", answer.json);
            };
            assert_eq!(unit, name(1));
            assert!(why.starts_with(WAITS_FOR_PLANNING), "{why}");
            let ask = format!("rollway ask {ROLLWAY} a-rule-of-2");
            assert!(why.ends_with(&ask), "{why}");
            assert!(programs.state().launched.is_empty());
        });
    }

    /// The names of the claims that Boom was asked for by their names since the last
    /// look, which only the versions in force need, in order.
    fn asked_in_force(programs: &Programs) -> Vec<String> {
        let calls = programs.calls("boom show ").into_iter();
        let of_a_name = calls.filter(|call| !call.contains('@'));
        of_a_name
            .map(|call| call.trim_start_matches("boom show ").to_owned())
            .collect()
    }

    /// While flume is asked for the first launch, a member accepts a newer version of
    /// the second unit's rule, and approves a proposal that queues a third unit. The
    /// pass starts the first alone, says that the second waits for planning, and
    /// asks Boom for the third's rule. The store is shut at each call.
    #[test]
    fn an_accept_while_an_earlier_launch_is_made() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = with_no_unit(&kit).await;
            let units = [1, 2].map(|n| on(n, &claim(n, 1), "add"));
            approved(&host, id(0xa1), &[], &units).await;
            let third = on(3, &claim(3, 1), "add");
            support::made(&host, &id(0xa2), &[], &[third]).await;
            let read = Arc::new(Mutex::new(0));
            let (count, at_each) = (Arc::clone(&read), folders(&kit));
            let at_launch = folders(&kit);
            {
                let mut state = programs.state();
                state.at_each = Some(Box::new(move || {
                    assert!(plan_now(&at_each).plan.units.len() >= 2);
                    *count.lock().unwrap() += 1;
                }));
                state.at_launch = Some(Box::new(move |state| {
                    state.in_force.insert("a-rule-of-2".to_owned(), 2);
                    says_yes(&at_launch, id(0xa2));
                }));
            }
            programs.forgets_calls();

            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(started_by(&answer.json), [name(1)]);
            let [(unit, why)] = not_started_by(&answer.json)[..] else {
                panic!("one unit waits: {}", answer.json);
            };
            assert_eq!(unit, name(2));
            assert!(why.starts_with(WAITS_FOR_PLANNING), "{why}");
            assert_eq!(programs.state().launched.len(), 1);
            let of = [1, 2, 1, 2, 3].map(|n| format!("a-rule-of-{n}"));
            assert_eq!(asked_in_force(&programs), of);
            assert_eq!(*read.lock().unwrap(), programs.calls("").len());

            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(started_by(&answer.json), [name(3)]);
        });
    }

    /// With no answer of Boom a pass starts each unit with no rule, and asks flume
    /// again for the launch of a started one. It names each unit with a rule as one
    /// that waits for Boom, with why, and asks Boom for no more versions in force
    /// after the first call with no answer, also where that is right before a start.
    /// The next pass, with Boom back, starts them.
    #[test]
    fn a_pass_with_boom_away() {
        /// Units 1 and 2 on a rule each, unit 3 on none, and unit 4, whose start the
        /// plan holds and whose launch flume does not.
        async fn four(kit: &Kit) -> (Host, Programs) {
            let (host, programs) = with_no_unit(kit).await;
            let mut units = vec![on(4, &claim(4, 1), "add")];
            units.extend([1, 2].map(|n| on(n, &claim(n, 1), "add")));
            units.push(support::no_bolt(&id(0xc3), &name(3)));
            approved(&host, id(0xa1), &[], &units).await;
            starts_in_the_plan(&host, 4, 1).await;
            programs.forgets_calls();
            (host, programs)
        }
        /// Runs a pass that starts unit 3, asks for the launch of unit 4 and has the
        /// units 1 and 2 wait for Boom, then one with Boom back, which starts them.
        async fn passes(mut host: Host, programs: &Programs, asked: &[u8]) {
            let answer = run(&mut host, None).await.unwrap();
            let started = started_by(&answer.json);
            assert!(started.contains(&"unit-3"), "{started:?}");
            for waits in ["unit-1", "unit-2"] {
                assert!(!started.contains(&waits), "{started:?}");
            }
            let mut left = not_started_by(&answer.json);
            left.sort_unstable();
            let left_units: Vec<&str> = left.iter().map(|(unit, _)| *unit).collect();
            assert_eq!(left_units, [name(1), name(2)]);
            for (_, why) in left {
                let words = why.strip_prefix(WAITS_FOR_BOOM);
                assert!(words.is_some_and(|words| words.starts_with("; ")), "{why}");
                assert!(words.unwrap().contains("boom"), "{why}");
            }
            assert_eq!(launched_names(programs), [name(4), name(3)]);
            let asked = asked.iter().map(|n| format!("a-rule-of-{n}"));
            assert_eq!(asked_in_force(programs), asked.collect::<Vec<_>>());

            programs.state().is_boom_down = false;
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(started_by(&answer.json), [name(1), name(2)]);
            assert_eq!(not_started_by(&answer.json), []);
        }
        /// The name of each launch that flume was asked for.
        fn launched_names(programs: &Programs) -> Vec<String> {
            let state = programs.state();
            let name = |asked: &Vec<String>| {
                let at = asked.iter().position(|each| each == "--name").unwrap();
                asked[at + 1].clone()
            };
            state.launched.iter().map(name).collect()
        }

        kit::run(Setup::default(), |kit| async move {
            let (host, programs) = four(&kit).await;
            programs.state().is_boom_down = true;
            passes(host, &programs, &[1]).await;
        });
        // Boom stops answering between the first read and the first start.
        kit::run(Setup::default(), |kit| async move {
            let (host, programs) = four(&kit).await;
            let stops: Box<dyn FnOnce(&mut State) + Send> =
                Box::new(|state| state.is_boom_down = true);
            programs.state().at_launch = Some(stops);
            passes(host, &programs, &[1, 2, 1]).await;
        });
        // Boom answers, and does not hold the version that the first unit names.
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _) = with_no_unit(&kit).await;
            let units = [on(1, &claim(1, 7), "add"), on(2, &claim(2, 1), "add")];
            approved(&host, id(0xa1), &[], &units).await;
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(started_by(&answer.json), [name(2)]);
            let [(unit, why)] = not_started_by(&answer.json)[..] else {
                panic!("one unit waits: {}", answer.json);
            };
            assert_eq!(unit, name(1));
            assert!(why.starts_with(WAITS_FOR_BOOM), "{why}");
            assert!(why.contains(&"7".repeat(12)), "{why}");
        });
    }

    /// Whether the unit 1 of the host's plan waits for planning.
    async fn waits(host: &Host) -> bool {
        let read = host.store.reading(|reading| reading.standing()).await;
        let standing = known(host, &read.unwrap()).await.unwrap().standing;
        standing.waits_for_planning(standing.plan.unit(&id(0xc1)).unwrap())
    }

    /// A unit whose ended try had an amendment that no place took waits as one
    /// whose place took it: the place ended first, or flume refused the launch.
    /// The amendment isn't named to planning as refused. The unit says what lets it go
    /// on, and starts once planning has answered.
    #[test]
    fn a_unit_tried_again_whose_amendment_no_place_took() {
        async fn is_held(mut host: Host, programs: &Programs) {
            assert!(waits(&host).await);
            let refused = refused_in(&host.store, &*host.run, ROLLWAY).await;
            assert_eq!(refused.unwrap(), Vec::<String>::new());
            programs.state().launched.clear();
            let answer = run(&mut host, None).await.unwrap();
            is_held_back(&answer.json, programs);

            planning_answers(&host, "The words that planning answered with.").await;
            assert!(!waits(&host).await);
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["started"][0]["name"], name(1));
            assert_eq!(answer.json["not_started"], json!([]));
            let brief = launched_again(programs);
            let words = "The words that planning answered with.";
            assert!(brief.contains(words), "{brief}");
            assert!(!brief.contains("The new words of 1."), "{brief}");
        }
        kit::run(Setup::default(), |kit| async move {
            let (host, programs) = tried_again(&kit, false).await;
            is_held(host, &programs).await;
        });
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = not_confirmed(&kit).await;
            programs.state().is_launch_down = false;
            programs.state().refuses_launch = Some("the disk is full");
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["came_back"][0]["unit"], name(1));
            programs.state().refuses_launch = None;
            retried(&host, 1, 1).await;
            is_held(host, &programs).await;
        });
    }

    /// The rules' refusal of the start of a unit that waits for planning names the
    /// command that the unit's line gives: the ask for its rule, and where a proposal
    /// waits in the repository, the one that shows it.
    #[test]
    fn the_refused_start_of_a_unit_that_waits_for_planning() {
        /// The refusal's error, and the command of the unit's line.
        async fn refused(host: &Host) -> ((String, Value), String) {
            let read = host.store.reading(|reading| reading.standing()).await;
            let mut standing = known(host, &read.unwrap()).await.unwrap().standing;
            let unit = standing.plan.unit(&id(0xc1)).unwrap();
            let (_, line) = goes_on(&standing, unit, false);
            let start = json!({
                "work": {"type": "unit", "id": id(0xc1)}, "launch": launch(1, 2),
                "attempt": 2, "branch": "main", "at": AT,
            });
            let act = Act::from_event("v1.WorkAttemptStarted", start).unwrap();
            let refusal = judge(&mut standing, &act).unwrap_err();
            assert_eq!(refusal.rule, Rule::UnitWaitsForPlanning);
            (support::kind(Err::<(), _>(Refused::Rules(refusal))), line)
        }
        kit::run(Setup::default(), |kit| async move {
            let (host, _) = tried_again(&kit, false).await;
            let ask = format!("rollway ask {ROLLWAY} a-rule-of-1");
            let error = ("refused".to_owned(), json!([ask]));
            assert_eq!(refused(&host).await, (error, ask));

            let more = unit(&id(0xc2), None, &name(2), &[]);
            support::made(&host, &id(0xa2), &[], &[more]).await;
            let error = ("refused".to_owned(), json!([WAITING]));
            assert_eq!(refused(&host).await, (error, WAITING.to_owned()));
        });
    }

    /// A version that a later one replaced since the amendment was written was in
    /// force, so the amendment counts.
    #[test]
    fn a_unit_tried_again_whose_amendment_is_of_a_replaced_version() {
        kit::run(Setup::default(), |kit| async move {
            let (host, programs) = tried_again(&kit, false).await;
            let of = claim(1, 2).split_once('@').unwrap().0.to_owned();
            programs.state().stands.insert(of, "superseded");
            assert!(waits(&host).await);
        });
    }

    /// An amendment that was refused for what it is holds no unit back, so the unit
    /// starts at once, and planning is told of it as refused: one that no planning
    /// run made, one that does not follow the last, one of a claim that no
    /// member accepted, and one of a version that Boom answers that it does not hold,
    /// by its claim's name or among that claim's versions, or holds as proposed.
    #[test]
    fn a_unit_tried_again_whose_amendment_was_refused() {
        type Case = (fn(&mut Value), fn(&mut State));
        let cases: [Case; 6] = [
            (|one| one["made_by"] = json!("0".repeat(32)), |_| ()),
            (|one| one["follows"] = json!(id(0x69)), |_| ()),
            (|one| one["claims"][0]["claim"] = json!(claim(2, 2)), |_| ()),
            (|one| one["claims"][0]["claim"] = json!(claim(1, 7)), |_| ()),
            (
                |one| one["claims"][0]["claim"] = json!(claim(8, 1)),
                |state| state.not_held.push("a-rule-of-8".to_owned()),
            ),
            (
                |_| (),
                |state| {
                    state.stands.insert("a-rule-of-1".to_owned(), "proposed");
                },
            ),
        ];
        for (change, in_boom) in cases {
            let mut written = amendment(1, None, 1);
            change(&mut written);
            kit::run(Setup::default(), |kit| async move {
                let (mut host, programs) = planned(&kit, 1, 1).await;
                in_boom(&mut programs.state());
                amends(&kit, 1, 1, &written).await;
                ends(&host, &programs, 1, 1, "dropped").await;
                retried(&host, 1, 1).await;
                assert!(!waits(&host).await, "{written}");
                let refused = refused_in(&host.store, &*host.run, ROLLWAY).await;
                assert_eq!(refused.unwrap(), [id(0x61)], "{written}");
                let answer = run(&mut host, None).await.unwrap();
                assert_eq!(answer.json["started"][0]["name"], name(1), "{written}");
            });
        }
    }

    /// Where Boom gives no answer of the version of an ended try's amendment, the unit
    /// waits, and planning is told of no refusal.
    #[test]
    fn a_unit_tried_again_whose_amendment_boom_does_not_answer_for() {
        kit::run(Setup::default(), |kit| async move {
            let (host, programs) = tried_again(&kit, false).await;
            programs.state().not_shown.push("a-rule-of-1".to_owned());
            assert!(waits(&host).await);
            let refused = refused_in(&host.store, &*host.run, ROLLWAY).await;
            assert_eq!(refused.unwrap(), Vec::<String>::new());
        });
    }

    /// The commands that let the unit 1 go on, as `rollway status`, `plan`, `show`, a
    /// pass and the rules' refusal of its start give it, which is one, with what
    /// the status says before it.
    async fn goes_on_by(host: &mut Host) -> (String, String) {
        let shown = status(host).await.unwrap().text();
        let line = shown.split("queued unit-1 ").nth(1).unwrap();
        assert!(line.starts_with(WAITS_FOR_PLANNING), "{line}");
        let (words, command) = line.split_once(": rollway ").unwrap();
        let command = command.split(" refused ").next().unwrap().trim();
        let command = format!("rollway {command}");
        let answer = run(host, None).await.unwrap();
        let why = answer.json["not_started"][0]["why"].as_str().unwrap();
        assert!(why.ends_with(&format!(": {command}")), "{why}");
        for shown in [
            plan(host, false).await.unwrap(),
            show(host, Some("unit-1"), false).await.unwrap(),
        ] {
            assert!(shown.text().contains(&command), "{}", shown.text());
        }
        let read = host.store.reading(|reading| reading.standing()).await;
        let mut standing = known(host, &read.unwrap()).await.unwrap().standing;
        let start = json!({
            "work": {"type": "unit", "id": id(0xc1)}, "launch": launch(1, 2),
            "attempt": 2, "branch": "main", "at": AT,
        });
        let act = Act::from_event("v1.WorkAttemptStarted", start).unwrap();
        let refusal = judge(&mut standing, &act).unwrap_err();
        assert_eq!(refusal.next.as_ref(), Some(&command));
        (words.to_owned(), command)
    }

    /// That the `rollway ask` of `command` is taken: a planning run is launched for
    /// each rule that it names.
    async fn ask_is_taken(host: &Host, programs: &Programs, command: &str) {
        let mut words = command.strip_prefix("rollway ask ").unwrap().split(' ');
        let asked = Asked {
            repository: words.next().unwrap().to_owned(),
            claims: words.map(str::to_owned).collect(),
            ..Asked::default()
        };
        let read = asked_in(&host.store, &*host.run, &asked.repository).await;
        let read = read.unwrap();
        let mut asking = Asking {
            drive: host.store.drive().clone(),
            run: Box::new(programs.clone()),
            ids: Box::new(|| Ok(id(0xee))),
            new_work: Arc::new(|_| NewWork::Starts),
            refused: Box::new(move |_| Ok(read.clone())),
        };
        let taken = ask(&mut asking, &asked);
        let (answer, _) = taken.unwrap_or_else(|why| panic!("{command}: {why:?}"));
        let claims = answer.json["claims"].as_array().unwrap();
        assert_eq!(claims.len(), asked.claims.len());
    }

    /// Another rule took the place of the one that the ended try was amended to, so
    /// the unit's line names that one alone, and the ask is taken.
    #[test]
    fn a_unit_tried_again_whose_amended_rule_was_superseded() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = tried_again(&kit, false).await;
            {
                let mut state = programs.state();
                let by = ("a-rule-of-1".to_owned(), "a-rule-of-4".to_owned());
                state.superseded_by.extend([by]);
                state.stands.insert("a-rule-of-1".to_owned(), "superseded");
            }
            let (_, command) = goes_on_by(&mut host).await;
            assert_eq!(command, format!("rollway ask {ROLLWAY} a-rule-of-4"));
            ask_is_taken(&host, &programs, &command).await;
        });
    }

    /// Where no rule stands for the repository in the place of the unit's, whether the
    /// one in force binds others alone or none is in force, the line says so and gives
    /// the drop, which is taken. So it is where another rule of the unit was replaced
    /// too and still stands, since the unit could not start by its plan.
    #[test]
    fn a_unit_that_waits_for_a_rule_that_no_longer_stands() {
        let binds_others: fn(&mut State) = |state| {
            state.binds_nothing.push("a-rule-of-1".to_owned());
        };
        let not_in_force: fn(&mut State) = |state| {
            let by = ("a-rule-of-1".to_owned(), "a-rule-of-1".to_owned());
            state.superseded_by.extend([by]);
            state.stands.insert("a-rule-of-1".to_owned(), "superseded");
        };
        let with_another: fn(&mut State) = |state| {
            state.binds_nothing.push("a-rule-of-1".to_owned());
            state.in_force.insert("a-rule-of-2".to_owned(), 2);
        };
        for in_boom in [binds_others, not_in_force, with_another] {
            kit::run(Setup::default(), |kit| async move {
                let (mut host, programs) = tried_again(&kit, false).await;
                in_boom(&mut programs.state());
                let (words, command) = goes_on_by(&mut host).await;
                let says = format!("no rule stands for {ROLLWAY} in the place of a-rule-of-1");
                assert!(words.contains(&says), "{words}");
                assert!(!words.contains("starts by itself"), "{words}");
                assert_eq!(command, "rollway drop --unit unit-1");

                let keys = SoftKeys::default();
                let key = kit.state().join("id_ed25519_sk");
                keys.make(&key, Made::Ed25519Sk);
                host.keys = Box::new(keys);
                let named = back::Named::Unit("unit-1");
                let dropped = back::drop(&mut host, named, None, Some(&key)).await;
                dropped.unwrap_or_else(|why| panic!("{why:?}"));
                let read = host.store.reading(|reading| reading.standing()).await;
                assert_eq!(read.unwrap().plan.units[0].state, UnitState::Dropped);
            });
        }
    }

    /// A rule that a person took out of force with nothing in its place is said as that
    /// wherever the plan is shown, with the drop, and a pass starts no unit on it, tried
    /// before or not.
    #[test]
    fn a_unit_on_a_rule_that_was_taken_out_of_force() {
        let taken_out = |programs: &Programs| {
            let mut state = programs.state();
            state.deprecated.push("a-rule-of-1".to_owned());
        };
        let says = "person took a-rule-of-1 out of force with nothing in its place, so drop \
                    the unit";
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = with_no_unit(&kit).await;
            let queued = on(1, &claim(1, 1), "add");
            approved(&host, id(0xa1), &[], &[queued]).await;
            taken_out(&programs);
            for shown in [
                plan(&mut host, false).await.unwrap(),
                status(&mut host).await.unwrap(),
                show(&mut host, Some("unit-1"), false).await.unwrap(),
            ] {
                let text = flat(&shown.text());
                assert!(text.contains(says), "{text}");
                assert!(text.contains("rollway drop --unit unit-1"), "{text}");
                assert!(!text.contains("starts by itself"), "{text}");
            }
            let answer = run(&mut host, None).await.unwrap();
            let [(unit, why)] = not_started_by(&answer.json)[..] else {
                panic!("one unit waits: {}", answer.json);
            };
            assert_eq!(unit, name(1));
            assert!(why.contains(says), "{why}");
            assert!(programs.state().launched.is_empty());
        });
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = tried_again(&kit, false).await;
            taken_out(&programs);
            let (words, command) = goes_on_by(&mut host).await;
            assert!(words.contains(says), "{words}");
            assert_eq!(command, "rollway drop --unit unit-1");
        });
    }

    /// Where Boom does not say which rules stand for the repository, the line gives the
    /// ask, and tells nobody to drop work.
    #[test]
    fn a_unit_that_waits_while_boom_does_not_say_what_stands() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = tried_again(&kit, false).await;
            {
                let mut state = programs.state();
                state.binds_nothing.push("a-rule-of-1".to_owned());
                state.not_shown.push("--repository".to_owned());
            }
            let (_, command) = goes_on_by(&mut host).await;
            assert_eq!(command, format!("rollway ask {ROLLWAY} a-rule-of-1"));
        });
    }

    /// The line of a unit that came back names the amendment of its ended try, with
    /// what it put the work on, beside the try and the drop, which are both taken. One
    /// that was refused for what it is isn't named.
    #[test]
    fn a_unit_that_came_back_from_a_try_with_an_amendment() {
        async fn came_back(kit: &Kit) -> (Host, Programs) {
            let (host, programs) = planned(kit, 1, 1).await;
            amends(kit, 1, 1, &amendment(1, None, 1)).await;
            ends(&host, &programs, 1, 1, "dropped").await;
            accepts(&programs, 1);
            (host, programs)
        }
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _) = came_back(&kit).await;
            let shown = status(&mut host).await.unwrap().text();
            let line = shown.split("came back unit-1").nth(1).unwrap();
            for part in [
                format!("the amendment {}", id(0x61)),
                format!("{} in the place of {}", claim(1, 2), claim(1, 1)),
                "try it again: rollway retry unit-1".to_owned(),
                "drop it: rollway drop --unit unit-1".to_owned(),
            ] {
                assert!(line.contains(&part), "{part}: {line}");
            }
            let session = Session::Place(Some(RUN.to_owned()));
            let named = back::Named::Unit("unit-1");
            let tried = back::retry(&mut host, &session, named, None, None).await;
            let text = tried.unwrap().answer.text();
            assert!(text.contains(WAITS_FOR_PLANNING), "{text}");
        });
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = came_back(&kit).await;
            programs
                .state()
                .stands
                .insert("a-rule-of-1".to_owned(), "proposed");
            let shown = status(&mut host).await.unwrap().text();
            let line = shown.split("came back unit-1").nth(1).unwrap();
            let line = line.split("rollway drop").next().unwrap();
            assert!(!line.contains("amendment"), "{line}");
        });
    }

    /// Where flume does not say what is behind the amendment of an ended try, it
    /// counts, so the unit waits. A drive with no such amendment asks flume
    /// nothing.
    #[test]
    fn what_is_behind_an_ended_trys_amendment_does_not_read() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _) = tried_again(&kit, false).await;
            host.run = Box::new(Scripted::default());
            assert!(waits(&host).await);
        });
        kit::run(Setup::default(), |kit| async move {
            let (host, programs) = planned(&kit, 1, 1).await;
            ends(&host, &programs, 1, 1, "dropped").await;
            retried(&host, 1, 1).await;
            programs.forgets_calls();
            assert!(!waits(&host).await);
            assert_eq!(programs.calls("flume"), Vec::<String>::new());
        });
    }

    /// A member drops the unit between its start and flume's answer: the drop
    /// takes the launch back, so the next pass asks flume for no launch, also once
    /// flume answers, and refuses the amendment, whose attempt ended.
    #[test]
    fn a_drop_between_a_start_and_its_launch() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = not_confirmed(&kit).await;
            let keys = SoftKeys::default();
            let key = kit.state().join("id_ed25519_sk");
            keys.make(&key, Made::Ed25519Sk);
            host.keys = Box::new(keys.clone());
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answers(&answer.json), [(1, "waits", None)]);
            let named = back::Named::Unit("unit-1");
            let dropped = back::drop(&mut host, named, None, Some(&key)).await;
            dropped.unwrap();
            assert_eq!(keys.signatures(), 1);
            let (standing, _) = host.store.read().await.unwrap();
            let unit = standing.plan.unit(&id(0xc1)).unwrap();
            assert_eq!(unit.state, UnitState::Dropped);

            programs.state().is_launch_down = false;
            programs.forgets_calls();
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answers(&answer.json), [(1, "refused", Some("ended"))]);
            assert_eq!(programs.calls("flume launch "), Vec::<String>::new());
        });
    }

    /// Where flume's records do not read, nobody knows the place of work that
    /// landed by its launch, so nothing says what that place took and the
    /// amendment waits.
    #[test]
    fn an_amendment_of_landed_work_whose_place_is_not_read() {
        kit::run(Setup::default(), |kit| async move {
            let (host, programs) = not_confirmed(&kit).await;
            programs.takes(1, 1);
            let took = amendment(1, None, 1);
            programs.holds(1, 1, std::slice::from_ref(&took));
            ends(&host, &programs, 1, 1, "landed").await;
            let silent = Scripted::default();
            for (run, expected) in [
                (&silent as &dyn Run, vec![Became::Waits]),
                (&*host.run, vec![]),
            ] {
                let (mut clones, mut bolts) = (Clones::default(), Bolts::default());
                let look = looked((&host.store, run), &mut clones, &mut bolts).await;
                let given = look.unwrap().given();
                let given: Vec<Became> = given.iter().map(|each| each.answer).collect();
                assert_eq!(given, expected);
            }
        });
    }

    /// The first started unit of `host`, where the amendments `refused` were
    /// refused.
    async fn rests(host: &Host, refused: &[String]) -> Started {
        let read = host.store.reading(|reading| {
            let plan = (reading.standing()?, reading.starts()?);
            Ok((plan, reading.amendments()?))
        });
        let ((standing, starts), amended) = read.await.unwrap();
        let refused = refused.iter().cloned().collect();
        started("local", (&standing, &starts), &amended, &refused).remove(0)
    }

    /// What a started unit rests on: the plan's versions and words where its
    /// attempt has no amendment, and also after one that was refused; those of an
    /// amendment that counts; and the plan's again at a second attempt.
    #[test]
    fn what_a_started_unit_rests_on() {
        kit::run(Setup::default(), |kit| async move {
            let (host, programs) = planned(&kit, 1, 1).await;
            let of_plan = || Started {
                unit: id(0xc1),
                repository: ROLLWAY.to_owned(),
                name: name(1),
                launch: launch(1, 1),
                amended: Vec::new(),
                claims: vec![claim(1, 1), claim(2, 1), claim(3, 1)],
                words: "The words of unit-1.".to_owned(),
                last: None,
            };
            assert_eq!(rests(&host, &[]).await, of_plan());

            amends(&kit, 1, 1, &amendment(1, None, 1)).await;
            let with_one = Started {
                amended: vec![id(0x61)],
                ..of_plan()
            };
            assert_eq!(rests(&host, &[id(0x61)]).await, with_one, "refused");
            let amended = Started {
                claims: vec![claim(1, 2), claim(2, 1), claim(3, 1)],
                words: "The new words of 1.".to_owned(),
                last: Some(id(0x61)),
                ..with_one
            };
            assert_eq!(rests(&host, &[]).await, amended, "it counts");

            ends(&host, &programs, 1, 1, "dropped").await;
            retried(&host, 1, 1).await;
            starts(&host, &programs, 1, 2).await;
            let second = Started {
                launch: launch(1, 2),
                ..of_plan()
            };
            assert_eq!(rests(&host, &[]).await, second, "a second attempt");
        });
    }

    /// Each amendment that an ask names in its brief as refused: one of a started
    /// unit's present attempt in the asked repository alone. One that waits is
    /// not, nor any on a drive with the cloud, whose broker says it, and there and
    /// where no unit has one no program is asked.
    #[test]
    fn the_refused_amendments_of_a_repository() {
        async fn refused(host: &Host, repository: &str) -> Vec<String> {
            refused_in(&host.store, &*host.run, repository)
                .await
                .unwrap()
        }
        let none = Vec::<String>::new;

        kit::run(Setup::default(), |kit| async move {
            let host = support::host(&kit, "");
            assert_eq!(refused(&host, ROLLWAY).await, none(), "no store");
            assert!(!host.store.is_there());
        });
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 2, 2).await;
            assert_eq!(refused(&host, ROLLWAY).await, none(), "no amendment");
            assert_eq!(programs.calls(""), none());

            let mut of_no_rule = amendment(1, None, 1);
            of_no_rule["claims"] = json!([{"claim": claim(1, 2), "replaces": claim(9, 1)}]);
            amends(&kit, 1, 1, &of_no_rule).await;
            amends(&kit, 2, 1, &amendment(2, None, 2)).await;
            assert_eq!(refused(&host, ROLLWAY).await, [id(0x61)], "for claims");
            let elsewhere = refused(&host, "boomdrivedev/another").await;
            assert_eq!(elsewhere, none(), "another repository");
            programs.state().is_boom_down = true;
            let waits = "one waits for Boom, and one replaces no version of its unit";
            assert_eq!(refused(&host, ROLLWAY).await, [id(0x61)], "{waits}");
            programs.state().is_boom_down = false;

            ends(&host, &programs, 1, 1, "dropped").await;
            retried(&host, 1, 1).await;
            starts(&host, &programs, 1, 2).await;
            assert_eq!(refused(&host, ROLLWAY).await, none(), "an earlier attempt");

            let asked = programs.calls("").len();
            with_a_silent_cloud(&kit, &mut host);
            assert_eq!(refused(&host, ROLLWAY).await, none(), "a cloud");
            assert_eq!(programs.calls("").len(), asked);
        });
    }

    /// What a planning run writes of a started unit, a pass hands to flume whole
    /// and once: the run made it, and a member's signed accept is behind its
    /// claim.
    #[test]
    fn an_amendment_that_planning_wrote_is_handed_over() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 1, 1).await;
            let brief = json!({
                "drive": "local", "place": RUN, "kinds": ["change"], "intents": [],
                "repositories": [{
                    "repository": ROLLWAY, "owner": null, "reasons": [],
                    "claims": [{
                        "claim": claim(1, 2), "statement": "The newer words.",
                        "held": false, "intents": [],
                    }],
                }],
            });
            let brief = rollway_brief::read(&brief.to_string()).unwrap();
            let unit = rests(&host, &[]).await;
            let to_amend = ToAmend {
                unit: unit.unit.clone(),
                name: unit.name.clone(),
                launch: unit.launch.clone(),
                rules: vec![ChangedRule {
                    names: claim(1, 1),
                    claim: claim(1, 2),
                    statement: "The newer words.".to_owned(),
                    differs: Vec::new(),
                }],
                words: Some("The new words of 1.".to_owned()),
                change: Some("What to change.".to_owned()),
                question: 1,
            };
            let checked = Checked {
                work: vec![Work {
                    repository: ROLLWAY.to_owned(),
                    to_amend: vec![to_amend],
                    ..Work::default()
                }],
            };
            let amending = Amending {
                started: &[unit],
                host: host.store.host_id(),
                at: AT,
                ids: &mut || Ok(id(0x61)),
            };
            let composed = acts::amendments(&brief, &checked, amending).unwrap();
            host.store.write(&composed[0].event).await.unwrap();

            let first = run(&mut host, None).await.unwrap();
            assert_eq!(answers(&first.json), [(1, "handed_over", None)]);
            assert_eq!(programs.state().amended, [amendment(1, None, 1)]);
            let second = run(&mut host, None).await.unwrap();
            assert_eq!(second.json["amendments"], json!([]));
        });
    }

    /// A good amendment goes to flume whole and once, and a next pass, which
    /// finds it with the place, says nothing of it.
    #[test]
    fn an_amendment_is_handed_over_once() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 1, 1).await;
            let given = amendment(1, None, 1);
            amends(&kit, 1, 1, &given).await;
            let first = run(&mut host, None).await.unwrap();
            assert_eq!(answers(&first.json), [(1, "handed_over", None)]);
            let once = std::slice::from_ref(&given);
            assert_eq!(programs.state().amended, once);

            let second = run(&mut host, None).await.unwrap();
            assert_eq!(second.json["amendments"], json!([]));
            assert_eq!(programs.state().amended, once);
        });
    }

    /// On a drive with no amendment a pass asks Boom for nothing, and flume for
    /// the status of no place.
    #[test]
    fn no_amendment_reads_nothing_more() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 1, 1).await;
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answer.json["amendments"], json!([]));
            assert_eq!(programs.calls(""), ["flume launches --json"]);
        });
    }

    /// Who made an amendment is what flume's records say: a planning run that
    /// ended before the last pass read them made it, and no place of another
    /// kind, no name of none, and nothing with a host.
    #[test]
    fn who_made_an_amendment() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 5, 5).await;
            let position = host.store.reading(|reading| reading.position()).await;
            assert!(position.unwrap() > 2, "the run's end is read already");
            let made = |n: u8, by: Value| {
                let mut amendment = amendment(n, None, 1);
                amendment["made_by"] = by;
                amendment
            };
            amends(&kit, 1, 1, &made(1, json!(RUN))).await;
            amends(&kit, 2, 1, &made(2, json!(place(2, 1)))).await;
            amends(&kit, 3, 1, &made(3, json!("0".repeat(32)))).await;
            amends(&kit, 4, 1, &made(4, Value::Null)).await;
            let with_a_host = json!({
                "unit": id(0xc5), "launch": launch(5, 1),
                "host": "hst-0123456789abcdef0123456789abcdef",
                "amendment": made(5, json!(RUN)), "at": AT,
            });
            commit(&kit, "v1.WorkAttemptAmended", with_a_host).await;
            let answer = run(&mut host, None).await.unwrap();
            let refused = |n| (n, "refused", Some("made_by"));
            let expected = [
                (1, "handed_over", None),
                refused(2),
                refused(3),
                refused(4),
                refused(5),
            ];
            assert_eq!(answers(&answer.json), expected);
            assert_eq!(programs.state().amended.len(), 1);
        });
    }

    /// What stops an amendment, by examples of flume's answers that are made
    /// after its plan `a-places-agent-gets-each-amendment` at its commit
    /// e90a2acead. Each case has two units, and what stops the first unit's
    /// amendments leaves the second's alone where that needs none of it.
    #[test]
    fn what_stops_an_amendment_by_flumes_plan() {
        type Case = (
            &'static str,
            Box<dyn Fn(&mut State)>,
            Vec<(u8, &'static str, Option<&'static str>)>,
            &'static str,
        );
        /// flume answers the amendment numbered 1 with `code` and `answer`.
        fn first(code: i32, answer: Value) -> Box<dyn Fn(&mut State)> {
            Box::new(move |state| {
                state.answers.insert(id(0x61), (code, answer.clone()));
            })
        }
        const KEPT: &str = "handed_over";
        const REFUSED: &str = "refused";
        const WAITS: &str = "waits";
        let landed = json!({"answer": "refused", "reason": "landed"});
        let behind = json!({"refused": {"refusal": {"reason": "the store is behind"}}});
        let mut cases: Vec<Case> = vec![
            (
                "queued",
                first(0, json!({"answer": "kept", "queued": true})),
                vec![
                    (1, KEPT, None),
                    (2, KEPT, None),
                    (3, REFUSED, Some("follows")),
                    (4, KEPT, None),
                ],
                "it can land without it",
            ),
            (
                "landed",
                first(1, landed),
                vec![
                    (1, REFUSED, Some("landed")),
                    (2, REFUSED, Some("landed")),
                    (3, REFUSED, Some("landed")),
                    (4, KEPT, None),
                ],
                "landed",
            ),
            (
                "no answer to the first",
                first(1, behind),
                vec![
                    (1, WAITS, None),
                    (2, WAITS, None),
                    (3, WAITS, None),
                    (4, KEPT, None),
                ],
                "the store is behind",
            ),
            (
                "no answer of Boom",
                Box::new(|state| state.is_boom_down = true),
                vec![
                    (1, WAITS, None),
                    (2, WAITS, None),
                    (3, WAITS, None),
                    (4, WAITS, None),
                ],
                "Boom does not say",
            ),
            (
                "a status without amendments",
                Box::new(|state| {
                    let status = state.statuses.get_mut("change--unit-1").unwrap();
                    status.as_object_mut().unwrap().remove("amendments");
                }),
                vec![
                    (1, WAITS, None),
                    (2, WAITS, None),
                    (3, WAITS, None),
                    (4, KEPT, None),
                ],
                "this flume takes no amendments",
            ),
        ];
        for (reason, says) in [
            ("secret_in_words", "its words hold"),
            ("secret_in_change", "what it says to change holds"),
            ("path_in_words", "its words name a path"),
            ("path_in_change", "what it says to change names a path"),
            ("no_agent", "no agent"),
            ("follows", "does not follow"),
            ("other", "no word for"),
        ] {
            let answer = json!({"answer": "not_kept", "reason": reason});
            // The second follows the one that is left out, the third none.
            let expected = vec![
                (1, "not_kept", Some(reason)),
                (2, REFUSED, Some("follows")),
                (3, KEPT, None),
                (4, KEPT, None),
            ];
            cases.push((reason, first(1, answer), expected, says));
        }
        for (named, sets, expected, says) in cases {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, programs) = planned(&kit, 2, 2).await;
                amends(&kit, 1, 1, &amendment(1, None, 1)).await;
                amends(&kit, 1, 1, &amendment(2, Some(1), 2)).await;
                amends(&kit, 1, 1, &amendment(3, None, 3)).await;
                amends(&kit, 2, 1, &amendment(4, None, 1)).await;
                sets(&mut programs.state());
                let answer = run(&mut host, None).await.unwrap();
                assert_eq!(answers(&answer.json), expected, "{named}");
                let words = words(&answer.json, 0);
                assert!(words.contains(says), "{named}: {words}");
                let kept = expected.iter().filter(|each| each.1 == KEPT);
                let asked = programs.state().amended.len();
                let is_answered = !matches!(expected[0].1, KEPT)
                    && says != "this flume takes no amendments"
                    && !words.starts_with("Boom");
                assert_eq!(asked, kept.count() + usize::from(is_answered), "{named}");
            });
        }
    }

    /// Boom gives the versions of a claim, and does not say what the newer one
    /// supersedes. The amendment that needs it waits, also where another one or
    /// another pair of its own read that same version, and is refused only for
    /// what Boom does not change. Once Boom says it, a pass hands over the rest.
    #[test]
    fn a_line_that_does_not_read_refuses_no_amendment() {
        type Answers = Vec<(u8, &'static str, Option<&'static str>)>;
        // The first claim's newer version for the older one of the claim `of`.
        let pair = |of| json!({"claim": claim(1, 2), "replaces": claim(of, 1)});
        let of = |n, follows, claims: &[Value]| {
            let mut amendment = amendment(n, follows, 3);
            amendment["claims"] = json!(claims);
            amendment
        };
        let cases: [(&str, Vec<Value>, Answers, usize, Answers); 3] = [
            (
                "one with both pairs",
                vec![of(1, None, &[pair(1), pair(2)]), amendment(2, Some(1), 3)],
                vec![(1, "waits", None), (2, "waits", None)],
                0,
                vec![(1, "handed_over", None), (2, "handed_over", None)],
            ),
            (
                "two with one pair each",
                vec![
                    of(1, None, &[pair(1)]),
                    of(2, Some(1), &[pair(2)]),
                    amendment(3, Some(2), 3),
                ],
                vec![
                    (1, "handed_over", None),
                    (2, "waits", None),
                    (3, "waits", None),
                ],
                1,
                vec![(2, "handed_over", None), (3, "handed_over", None)],
            ),
            (
                "one for a version that the unit does not rest on",
                vec![of(1, None, &[pair(9)]), amendment(2, None, 3)],
                vec![(1, "refused", Some("claims")), (2, "handed_over", None)],
                0,
                vec![(1, "refused", Some("follows"))],
            ),
        ];
        for (named, written, first, at, second) in cases {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, programs) = planned(&kit, 1, 1).await;
                for amendment in &written {
                    amends(&kit, 1, 1, amendment).await;
                }
                let newer = claim(1, 2);
                let older = (newer.clone(), vec![claim(2, 1)]);
                programs.state().supersedes.extend([older]);
                programs.state().not_shown.push(newer);
                let answer = run(&mut host, None).await.unwrap();
                assert_eq!(answers(&answer.json), first, "{named}");
                if first[at].1 == "waits" {
                    let said = words(&answer.json, at);
                    assert!(said.starts_with("Boom does not say"), "{named}: {said}");
                    let behind = format!("it waits for the amendment {}", id(0x61 + at as u8));
                    let said = words(&answer.json, at + 1);
                    assert!(said.starts_with(&behind), "{named}: {said}");
                }

                programs.state().not_shown.clear();
                let answer = run(&mut host, None).await.unwrap();
                assert_eq!(answers(&answer.json), second, "{named}");
            });
        }
    }

    /// One version of a rule took the place of several claims of a started unit, and the
    /// amendments that put the unit on it are handed over, in one or in two.
    #[test]
    fn one_rule_takes_the_place_of_several_of_a_unit() {
        let pair = |of| json!({"claim": claim(1, 2), "replaces": claim(of, 1)});
        let of = |n, follows, claims: &[Value]| {
            let mut amendment = amendment(n, follows, 3);
            amendment["claims"] = json!(claims);
            amendment
        };
        for written in [
            vec![of(1, None, &[pair(2), pair(3)])],
            vec![of(1, None, &[pair(2)]), of(2, Some(1), &[pair(3)])],
        ] {
            kit::run(Setup::default(), |kit| async move {
                let (mut host, programs) = planned(&kit, 1, 1).await;
                for amendment in &written {
                    amends(&kit, 1, 1, amendment).await;
                }
                let older = (claim(1, 2), vec![claim(2, 1), claim(3, 1)]);
                programs.state().supersedes.extend([older]);
                let answer = run(&mut host, None).await.unwrap();
                let each = (1..).take(written.len());
                let expected: Vec<_> = each.map(|n| (n, "handed_over", None)).collect();
                assert_eq!(answers(&answer.json), expected);
            });
        }
    }

    /// A ledger that does not say whose a key is makes the amendment wait, and
    /// the store's own plan goes on.
    #[test]
    fn a_ledger_that_does_not_read_makes_an_amendment_wait() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 1, 1).await;
            amends(&kit, 1, 1, &amendment(1, None, 1)).await;
            let (mut clones, mut bolts) = (Clones::default(), Bolts::default());
            let read = (&host.store, &*host.run);
            let look = looked(read, &mut clones, &mut bolts).await;
            let mut look = look.unwrap();
            look.ledger = Some(Arc::new(NotRead));
            let [waits] = &look.handed_over(&*host.run)[..] else {
                panic!("one amendment has one answer");
            };
            assert_eq!(waits.answer, Became::Waits);
            let words = waits.words.as_deref().unwrap();
            assert!(words.contains("its head was refused"), "{words}");
            assert_eq!(programs.state().amended, Vec::<Value>::new());
            // The same drive with a ledger that reads.
            by_ledger(&mut host, &[]);
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answers(&answer.json), [(1, "handed_over", None)]);
        });
    }

    /// A ledger whose read failed.
    struct NotRead;

    impl Ledger for NotRead {
        fn named(&self) -> String {
            "not read".to_owned()
        }

        fn holder(
            &self,
            _: &crate::sign::PublicKey,
        ) -> Result<Option<rollway_rules::counted::Holder>, String> {
            Err(support::NOT_READ.to_owned())
        }

        fn checked(
            &self,
            _: &Standing,
            _: &str,
            _: &Value,
            _: &rollway_rules::counted::Place,
        ) -> Option<rollway_rules::counted::Checked> {
            None
        }
    }

    /// The answer of a pass that hands one over, finds one that waits and
    /// refuses one, as text and as JSON; and no event of any of them.
    #[test]
    fn the_amendments_of_a_pass() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 3, 3).await;
            amends(&kit, 1, 1, &amendment(1, None, 1)).await;
            amends(&kit, 2, 1, &amendment(2, None, 2)).await;
            amends(&kit, 3, 1, &amendment(3, None, 9)).await;
            programs.state().not_accepted.push(claim(2, 2));
            let before = logged(&kit).await;
            let answer = run(&mut host, None).await.unwrap();
            let of = |n: u8, answer: &str, reason: Value, words: Value| {
                json!({
                    "unit": id(0xc0 + n), "repository": ROLLWAY, "name": name(n),
                    "launch": launch(n, 1), "amendment_id": id(0x60 + n),
                    "answer": answer, "reason": reason, "words": words,
                })
            };
            let waits = format!(
                "it waits for the signed accept of {}, which was not read yet",
                claim(2, 2)
            );
            let refused = format!("the unit does not rest on {}", claim(9, 1));
            let expected = json!([
                of(1, "handed_over", Value::Null, Value::Null),
                of(2, "waits", Value::Null, json!(waits)),
                of(3, "refused", json!("claims"), json!(refused)),
            ]);
            assert_eq!(answer.json["amendments"], expected);
            let said = format!(
                "handed over {ROLLWAY} unit-1: the amendment {}\n\
                 waits {ROLLWAY} unit-2: the amendment {}: {waits}\n\
                 refused {ROLLWAY} unit-3: the amendment {}: {refused}\n",
                id(0x61),
                id(0x62),
                id(0x63)
            );
            assert_eq!(answer.text(), support::flat(&said));
            assert_eq!(logged(&kit).await, before);
        });
    }

    /// Another opening of the store reads the plan at each call of flume and of
    /// Boom that an amendment needs.
    #[test]
    fn the_store_is_shut_while_an_amendment_is_read_and_handed_over() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 1, 1).await;
            amends(&kit, 1, 1, &amendment(1, None, 1)).await;
            let read = Arc::new(Mutex::new(0));
            let (count, folders) = (Arc::clone(&read), folders(&kit));
            programs.state().at_each = Some(Box::new(move || {
                assert_eq!(plan_now(&folders).plan.units.len(), 1);
                *count.lock().unwrap() += 1;
            }));
            let answer = run(&mut host, None).await.unwrap();
            assert_eq!(answers(&answer.json), [(1, "handed_over", None)]);
            let calls = programs.calls("");
            assert_eq!(*read.lock().unwrap(), calls.len());
            for call in ["flume status", "boom log", "boom show", "flume amend"] {
                assert!(calls.iter().any(|each| each.starts_with(call)), "{calls:?}");
            }
        });
    }

    /// A follow says a refusal that stays once over three passes, and asks for
    /// the place of work that is over once. It keeps two amendments of one unit
    /// apart, and says the second again once it is handed over.
    #[test]
    fn a_follow_says_an_amendment_once() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 2, 2).await;
            // Of the first unit one is refused and one waits.
            amends(&kit, 1, 1, &amendment(1, None, 9)).await;
            amends(&kit, 1, 1, &amendment(2, None, 2)).await;
            programs.state().not_accepted.push(claim(2, 2));
            // The second landed before its amendment came.
            ends(&host, &programs, 2, 1, "landed").await;
            amends(&kit, 2, 1, &amendment(3, None, 1)).await;
            let (mut clones, mut bolts) = (Clones::default(), Bolts::default());
            let mut told: BTreeMap<String, Told> = BTreeMap::new();
            let mut said = Vec::new();
            for turn in 0..3 {
                if turn == 2 {
                    programs.state().not_accepted.clear();
                }
                let made = pass(&mut host, None, &mut clones, &mut bolts).await;
                let made = made.unwrap_or_else(|_| panic!("the pass {turn} was not made"));
                let changes = passed(&host, &made, &mut told).into_iter();
                let changes = changes.filter_map(|change| {
                    let amendment = change.amendment?;
                    Some((amendment.id, change.change, amendment.reason))
                });
                said.push(changes.collect::<Vec<_>>());
            }
            let refused = |n: u8, reason: &str| {
                (
                    id(0x60 + n),
                    What::AmendmentRefused,
                    Some(reason.to_owned()),
                )
            };
            let expected = [
                vec![
                    refused(1, "claims"),
                    (id(0x62), What::AmendmentWaits, None),
                    refused(3, "landed"),
                ],
                vec![],
                vec![(id(0x62), What::Amended, None)],
            ];
            assert_eq!(said, expected);
            let of_the_second = programs.calls("flume status change--unit-2");
            assert_eq!(of_the_second.len(), 1);
        });
    }

    /// A follow whose unit works on hands over an amendment whose accept comes
    /// meanwhile, though nothing else changes.
    #[test]
    fn a_follow_looks_again_while_an_amendment_waits() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 1, 1).await;
            amends(&kit, 1, 1, &amendment(1, None, 1)).await;
            programs.state().not_accepted.push(claim(1, 2));
            let accepted = programs.clone();
            let (mut screen, told) = screen(async move {
                tokio::time::sleep(Duration::from_secs(20)).await;
                accepted.state().not_accepted.clear();
                tokio::time::sleep(Duration::from_secs(100)).await;
            });
            follows(&mut host, None, &mut screen).await.unwrap();
            let told = told.lock().unwrap();
            let said = told
                .iter()
                .filter(|said| said.json.get("amendment").is_some());
            let said: Vec<_> = said
                .map(|said| said.json["change"].as_str().unwrap())
                .collect();
            assert_eq!(said, ["amendment_waits", "amended"]);
        });
    }

    /// A plan with one amendment refused for each of the five reasons, by the
    /// amendments 1 to 5 of the units 1 to 5, and one that waits, the sixth.
    async fn one_of_each(kit: &Kit) -> (Host, Programs) {
        let (host, programs) = planned(kit, 6, 6).await;
        ends(&host, &programs, 1, 1, "landed").await;
        ends(&host, &programs, 2, 1, "dropped").await;
        amends(kit, 1, 1, &amendment(1, None, 1)).await;
        amends(kit, 2, 1, &amendment(2, None, 1)).await;
        amends(kit, 3, 1, &amendment(3, Some(9), 1)).await;
        amends(kit, 4, 1, &amendment(4, None, 9)).await;
        let mut made_by_none = amendment(5, None, 1);
        made_by_none["made_by"] = Value::Null;
        amends(kit, 5, 1, &made_by_none).await;
        amends(kit, 6, 1, &amendment(6, None, 2)).await;
        programs.state().not_accepted.push(claim(2, 2));
        (host, programs)
    }

    /// The answers of [`one_of_each`].
    const ONE_OF_EACH: [(u8, &str, Option<&str>); 6] = [
        (1, "refused", Some("landed")),
        (2, "refused", Some("ended")),
        (3, "refused", Some("follows")),
        (4, "refused", Some("claims")),
        (5, "refused", Some("made_by")),
        (6, "waits", None),
    ];

    #[test]
    fn a_next_pass_gives_the_same_answers() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = one_of_each(&kit).await;
            let first = run(&mut host, None).await.unwrap();
            assert_eq!(answers(&first.json), ONE_OF_EACH);
            let before = logged(&kit).await;
            let second = run(&mut host, None).await.unwrap();
            assert_eq!(second.json["amendments"], first.json["amendments"]);
            assert_eq!(logged(&kit).await, before);
            assert_eq!(programs.state().amended, Vec::<Value>::new());
        });
    }

    /// Work that is over stays answered once flume removed its place, by an
    /// example of flume's store that is made after the same plan of flume's, in
    /// a pass and in the status: work that landed, work that ended, one that
    /// the place took, an attempt whose name a later one's place has, and a
    /// store that does not say which amendments a place took.
    #[test]
    fn an_amendment_of_a_removed_place_stays_answered_by_flumes_plan() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 5, 5).await;
            let took = amendment(1, None, 1);
            amends(&kit, 1, 1, &took).await;
            amends(&kit, 1, 1, &amendment(2, Some(1), 2)).await;
            for n in [2, 3, 4, 5] {
                amends(&kit, n, 1, &amendment(n + 1, None, 1)).await;
            }
            programs.holds(1, 1, std::slice::from_ref(&took));
            for (n, outcome) in [
                (1, "landed"),
                (2, "landed"),
                (3, "dropped"),
                (4, "dropped"),
                (5, "landed"),
            ] {
                ends(&host, &programs, n, 1, outcome).await;
            }
            let held = run(&mut host, None).await.unwrap();
            let expected = [
                (2, "refused", Some("landed")),
                (3, "refused", Some("landed")),
                (4, "refused", Some("ended")),
                (5, "refused", Some("ended")),
                (6, "refused", Some("landed")),
            ];
            assert_eq!(answers(&held.json), expected);

            programs.removes(1, 1, Some(&[took]));
            for n in [2, 3, 4] {
                programs.removes(n, 1, Some(&[]));
            }
            programs.removes(5, 1, None);
            retried(&host, 4, 1).await;
            starts(&host, &programs, 4, 2).await;
            programs.forgets_calls();
            let gone = run(&mut host, None).await.unwrap();
            let same = held.json["amendments"].as_array().unwrap();
            let now = gone.json["amendments"].as_array().unwrap();
            assert_eq!(now[..4], same[..4]);
            assert_eq!(answers(&gone.json)[4], (6, "waits", None));
            assert!(words(&gone.json, 4).contains("does not say which amendments"));
            assert_eq!(programs.calls("flume store").len(), 1);

            let shown = status(&mut host).await.unwrap();
            assert_eq!(shown.json["amendments"], gone.json["amendments"]);
            assert_eq!(programs.state().amended, Vec::<Value>::new());
        });
    }

    /// The status names each amendment that no place took by the same look,
    /// and hands none over.
    #[test]
    fn the_status_names_each_amendment_not_taken() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = one_of_each(&kit).await;
            // The sixth unit's place took one, and the fifth's could take one.
            let took = amendment(7, None, 3);
            programs.holds(6, 1, std::slice::from_ref(&took));
            amends(&kit, 6, 1, &took).await;
            amends(&kit, 5, 1, &amendment(8, None, 1)).await;
            let shown = status(&mut host).await.unwrap();
            let mut expected = ONE_OF_EACH.to_vec();
            // It follows none, and the place took one.
            expected[5] = (6, "refused", Some("follows"));
            expected.insert(5, (8, "due", None));
            assert_eq!(answers(&shown.json), expected);
            let text = shown.text();
            for part in [
                format!("due unit-5 the amendment {}", id(0x68)),
                format!(
                    "refused unit-4 the amendment {}: the unit does not rest on",
                    id(0x64)
                ),
            ] {
                assert!(support::flat(&text).contains(&part), "{text}");
            }

            // One that waits for its accept, on the unit that took none.
            programs.holds(6, 1, &[]);
            let shown = status(&mut host).await.unwrap();
            let sixth: Vec<_> = answers(&shown.json).split_off(6);
            assert_eq!(sixth, [(6, "waits", None), (7, "waits", None)]);
            assert_eq!(programs.calls("flume amend"), Vec::<String>::new());
        });
    }

    /// A drive with the cloud has its amendments answered by the broker, so the
    /// status gives none and asks for none, nor where a unit stands; and one with no
    /// amendment gives an empty list, and asks flume only where its started unit stands.
    #[test]
    fn a_status_that_judges_no_amendment() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 1, 1).await;
            let shown = status(&mut host).await.unwrap();
            assert_eq!(shown.json["amendments"], json!([]));
            let asked = programs.calls("flume status");
            assert_eq!(asked.len(), 1, "{asked:?}");
            amends(&kit, 1, 1, &amendment(1, None, 1)).await;
            with_a_silent_cloud(&kit, &mut host);
            let shown = status(&mut host).await.unwrap();
            assert_eq!(shown.json["amendments"], Value::Null);
            assert_eq!(programs.calls("boom"), Vec::<String>::new());
            assert_eq!(programs.calls("flume status"), asked);
        });
    }

    /// Makes a milestone in the store of `host` whose one target names the second
    /// version of the claim 1, which no unit of [`planned`] names in the plan.
    async fn with_a_milestone(host: &Host) {
        let standing = host.store.reading(|reading| reading.standing()).await;
        let made = json!({
            "milestones_hash": milestones_hash(&standing.unwrap()),
            "changes": [{"act": "make", "after": null, "milestone": {
                "milestone": id(0xd1), "name": "the-rule-binds", "says": "The rule binds.",
                "targets": [{
                    "type": "channel", "id": id(0xe1), "claim": claim(1, 2),
                    "repository": ROLLWAY, "component": "rollway", "channel": "stable",
                }],
            }}],
            "signature": SIGNATURE, "at": AT,
        });
        write(host, "v1.MilestonesChanged", made).await;
    }

    /// The target of [`with_a_milestone`] as `rollway milestones` gives it.
    async fn target(host: &mut Host) -> Value {
        let listed = milestones(host).await.unwrap();
        listed.json["milestones"][0]["targets"][0].clone()
    }

    /// The names of the units of `target` under `field`.
    fn named<'a>(target: &'a Value, field: &str) -> Vec<&'a str> {
        let units = target[field].as_array().unwrap().iter();
        units.map(|unit| unit["name"].as_str().unwrap()).collect()
    }

    /// That no unit counts for `target`, and that one is for another version.
    fn is_for_another_version(target: &Value) {
        assert_eq!(target["state"], "no-work", "{target}");
        assert_eq!(target["why"], "1 unit is for another version of it");
        assert_eq!(named(target, "units"), Vec::<&str>::new());
        assert_eq!(named(target, "not_judged"), Vec::<&str>::new());
    }

    /// A unit at work counts at the version that planning amended it to, and the
    /// store is shut at each call of another program.
    #[test]
    fn milestones_count_a_unit_at_work_that_was_amended() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 1, 1).await;
            with_a_milestone(&host).await;
            amends(&kit, 1, 1, &amendment(1, None, 1)).await;
            programs.forgets_calls();
            let folders = folders(&kit);
            programs.state().at_each = Some(Box::new(move || {
                assert_eq!(plan_now(&folders).plan.units.len(), 1);
            }));
            let target = target(&mut host).await;
            assert_eq!(target["state"], "left", "{target}");
            assert_eq!(target["why"], "0 of 1 units landed");
            assert_eq!(named(&target, "units"), ["unit-1"]);
            assert_eq!(programs.calls("boom log").len(), 1);
            assert_eq!(programs.calls("flume amend"), Vec::<String>::new());
        });
    }

    /// A unit that planning kept with its words counts once it landed, where its
    /// place took the amendment, also once flume's store alone holds the place.
    #[test]
    fn milestones_count_a_kept_unit_that_landed() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 1, 1).await;
            with_a_milestone(&host).await;
            let mut keeps = amendment(1, None, 1);
            keeps["words"] = json!("The words of unit-1.");
            amends(&kit, 1, 1, &keeps).await;
            programs.holds(1, 1, std::slice::from_ref(&keeps));
            ends(&host, &programs, 1, 1, "landed").await;
            for is_removed in [false, true] {
                if is_removed {
                    programs.removes(1, 1, Some(std::slice::from_ref(&keeps)));
                }
                let target = target(&mut host).await;
                assert_ne!(target["state"], "no-work", "{target}");
                assert_eq!(named(&target, "units"), ["unit-1"]);
                assert_eq!(target["units"][0]["landed"], true);
                assert_eq!(named(&target, "not_judged"), Vec::<&str>::new());
            }
        });
    }

    /// An amendment proves nothing of itself: one that no planning run of the drive
    /// made has no unit count.
    #[test]
    fn milestones_count_no_amendment_that_was_refused() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _) = planned(&kit, 1, 1).await;
            with_a_milestone(&host).await;
            let mut forged = amendment(1, None, 1);
            forged["made_by"] = json!("0".repeat(32));
            amends(&kit, 1, 1, &forged).await;
            is_for_another_version(&target(&mut host).await);
        });
    }

    /// Work that landed before its amendment reached its place has nothing behind
    /// planning's answer.
    #[test]
    fn milestones_count_no_work_that_landed_before_its_amendment() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 1, 1).await;
            with_a_milestone(&host).await;
            amends(&kit, 1, 1, &amendment(1, None, 1)).await;
            ends(&host, &programs, 1, 1, "landed").await;
            is_for_another_version(&target(&mut host).await);
        });
    }

    /// Where flume gives no answer about the place of landed work, nobody can judge
    /// its amendment. The command says it and answers.
    #[test]
    fn milestones_say_that_a_place_does_not_read() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 1, 1).await;
            with_a_milestone(&host).await;
            amends(&kit, 1, 1, &amendment(1, None, 1)).await;
            ends(&host, &programs, 1, 1, "landed").await;
            host.run = Box::new(Scripted::default());
            let target = target(&mut host).await;
            assert_eq!(target["state"], "not-known", "{target}");
            assert_eq!(named(&target, "units"), Vec::<&str>::new());
            assert_eq!(named(&target, "not_judged"), ["unit-1"]);
            let why = target["not_judged"][0]["why"].as_str().unwrap();
            assert!(!why.is_empty());
            assert!(target["why"].as_str().unwrap().contains(why), "{target}");
        });
    }

    /// A unit that is queued again counts by the amendment of its ended try, for
    /// which it waits.
    #[test]
    fn milestones_count_a_unit_queued_again_that_was_amended() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _) = tried_again(&kit, false).await;
            with_a_milestone(&host).await;
            let target = target(&mut host).await;
            assert_eq!(target["state"], "left", "{target}");
            assert_eq!(target["why"], "0 of 1 units landed");
            assert_eq!(named(&target, "units"), ["unit-1"]);
        });
    }

    /// On a drive with the cloud the broker judges each amendment, so nobody here
    /// can tell, and no program is asked.
    #[test]
    fn milestones_leave_an_amendment_to_the_cloud() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 1, 1).await;
            with_a_milestone(&host).await;
            amends(&kit, 1, 1, &amendment(1, None, 1)).await;
            with_a_silent_cloud(&kit, &mut host);
            programs.forgets_calls();
            let target = target(&mut host).await;
            assert_eq!(target["state"], "not-known", "{target}");
            assert_eq!(named(&target, "not_judged"), ["unit-1"]);
            assert_eq!(target["not_judged"][0]["why"], CLOUD_JUDGES);
            assert_eq!(programs.calls("flume"), Vec::<String>::new());
            assert_eq!(programs.calls("boom"), Vec::<String>::new());
        });
    }

    /// An amendment to a claim that no target names is not looked at.
    #[test]
    fn milestones_ask_nothing_of_an_amendment_to_another_claim() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 1, 1).await;
            with_a_milestone(&host).await;
            amends(&kit, 1, 1, &amendment(1, None, 2)).await;
            programs.forgets_calls();
            is_for_another_version(&target(&mut host).await);
            assert_eq!(programs.calls("flume"), Vec::<String>::new());
            assert_eq!(programs.calls("boom"), Vec::<String>::new());
        });
    }

    /// The status counts the amended unit of the first open milestone, and reads
    /// flume's records once for it and for the amendments below it.
    #[test]
    fn milestones_status_counts_an_amended_unit() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, programs) = planned(&kit, 1, 1).await;
            with_a_milestone(&host).await;
            amends(&kit, 1, 1, &amendment(1, None, 1)).await;
            programs.forgets_calls();
            let shown = status(&mut host).await.unwrap();
            let text = shown.text();
            let line = "the-rule-binds: 1 of 1 targets left";
            assert!(flat(&text).contains(line), "{text}");
            // Left, and not for want of an answer.
            assert_eq!(shown.json["milestone"]["not_known"], 0);
            assert_eq!(answers(&shown.json), [(1, "due", None)]);
            assert_eq!(programs.calls("flume launches").len(), 1);
        });
    }
}

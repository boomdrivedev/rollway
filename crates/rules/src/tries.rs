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
//! A bolt whose own launch was refused, dropped or canceled comes back too. It
//! stays open, and its units wait on with it: none has its turn until a
//! member's retry starts the bolt again, or a member's removal drops it. No
//! agent answers for a bolt. A retry that names a request to merge answers
//! the merge queue and no launch, and changes nothing here.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::act::{FinishTry, Outcome, Remove, Retry, StartTry, Work, WorkType};
use crate::again::{is_answered, is_told};
use crate::judge::{
    bolt_open, bolt_words, known_unit, not_queued, start_unit, turn_has_come, unit_state_words,
    unit_words,
};
use crate::plan::{Bolt, BoltState, Plan, Standing, Unit, UnitState};
use crate::proposing::View;
use crate::records::base;
use crate::signed::{canonical, sha256, waits_of};
use crate::verdict::{Refusal, Rule};

/// A launch of a unit or a bolt that ended with nothing merged.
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
    /// The member who asked for that retry, by their id, or none where an
    /// agent did, or where a standing's text is from before the rules kept it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked_member: Option<String>,
    /// The place of the agent that asked for it, or none as above.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked_place: Option<String>,
}

impl Try {
    /// Keeps what the retry `retry`, which answers this try, asks of the next,
    /// and who asked.
    fn answered(&mut self, retry: &Retry) {
        self.asked.clone_from(&retry.words);
        self.asked_member.clone_from(&retry.member);
        self.asked_place.clone_from(&retry.place);
    }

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

    /// The tries of the bolt `bolt` that merged nothing, in their order.
    pub fn bolt_tries(&self, bolt: &str) -> &[Try] {
        self.bolt_tries.get(bolt).map_or(&[], Vec::as_slice)
    }

    /// The try that brought the open bolt `bolt` back, where it waits for a
    /// member's answer.
    pub fn bolt_came_back(&self, bolt: &str) -> Option<&Try> {
        let held = self.plan.bolt(bolt)?;
        let last = self.bolt_tries(bolt).last();
        last.filter(|_| held.is_open() && held.came_back)
    }

    /// Each unit that a removal of `work` takes with it, by its id, in
    /// their order: for a unit each queued unit that waits for it, directly
    /// or through others, and for a bolt each of its units that is queued or
    /// came back, with each queued unit outside it that waits for one of its
    /// units, directly or through others.
    pub fn dependents(&self, work: &Work) -> Vec<String> {
        let units = &self.plan.units;
        let mut found: BTreeSet<&str> = BTreeSet::new();
        let mut from: Vec<&str> = match work.kind {
            WorkType::Unit => vec![&work.id],
            WorkType::Bolt => {
                let of_it = || {
                    let mut all = units.iter();
                    std::iter::from_fn(move || {
                        all.find(|unit| unit.bolt.as_ref() == Some(&work.id))
                    })
                };
                let goes =
                    |unit: &&Unit| matches!(unit.state, UnitState::Queued | UnitState::CameBack);
                found.extend(of_it().filter(goes).map(|unit| unit.id.as_str()));
                of_it().map(|unit| unit.id.as_str()).collect()
            }
        };
        while let Some(waited) = from.pop() {
            let waits = units
                .iter()
                .filter(|unit| unit.state == UnitState::Queued && unit.waits_for(waited));
            for unit in waits {
                if unit.id != work.id && found.insert(&unit.id) {
                    from.push(&unit.id);
                }
            }
        }
        found.into_iter().map(str::to_owned).collect()
    }

    /// The hash of the bolt `id` as the plan holds it, by which a move of it
    /// and a unit added to it name what their maker read: that of
    /// [`Standing::work_hash`] with no dependents, since neither act takes a
    /// unit with it. None where the plan holds no such bolt.
    pub fn bolt_hash(&self, id: &str) -> Option<String> {
        self.plan.bolt(id).map(hash_of_bolt)
    }

    /// The hash of the unit `id` as the plan holds it, by which an act that
    /// sets its waits names what its maker read: that of
    /// [`Standing::work_hash`] with no dependents, since the act takes no unit
    /// with it. None where the plan holds no such unit.
    pub fn unit_hash(&self, id: &str) -> Option<String> {
        self.plan.unit(id).map(hash_of_unit)
    }

    /// The hash of `work` as the plan holds it, with each unit that a
    /// removal of it takes: none where the plan does not hold it.
    pub fn work_hash(&self, work: &Work) -> Option<String> {
        let held = match work.kind {
            WorkType::Unit => whole(self.plan.unit(&work.id)?),
            WorkType::Bolt => whole_bolt(self.plan.bolt(&work.id)?),
        };
        let dependents = self.dependents(work);
        let dependents = dependents.iter().filter_map(|id| self.plan.unit(id));
        Some(hash(work.kind, held, dependents.map(whole).collect()))
    }
}

/// The hash of the work `held` of the type `kind` with its `dependents`, in
/// the form `rollway-work/1`.
fn hash(kind: WorkType, held: Value, dependents: Vec<Value>) -> String {
    sha256(&canonical(&json!({
        "format": "rollway-work/1",
        "type": kind,
        "work": held,
        "dependents": dependents,
    })))
}

/// The hash of `bolt` with no dependents.
fn hash_of_bolt(bolt: &Bolt) -> String {
    hash(WorkType::Bolt, whole_bolt(bolt), Vec::new())
}

/// The hash of `unit` with no dependents.
fn hash_of_unit(unit: &Unit) -> String {
    hash(WorkType::Unit, whole(unit), Vec::new())
}

/// `bolt` as the hash of an act on it holds it.
fn whole_bolt(bolt: &Bolt) -> Value {
    json!({
        "bolt": bolt.bolt,
        "repository": bolt.repository,
        "name": bolt.name,
        "goal": bolt.goal,
    })
}

/// That the maker of an act that names `bolt` by the hash `named` read it as
/// the plan holds it.
pub(crate) fn bolt_unchanged(bolt: &Bolt, named: &str) -> Result<(), Refusal> {
    changed_since(&bolt_words(bolt), named, &hash_of_bolt(bolt))
}

/// That the maker of an act that names the unit `id` by the hash `named` read
/// it as the plan holds it.
pub(crate) fn unit_unchanged(standing: &Standing, id: &str, named: &str) -> Result<(), Refusal> {
    let unit = known_unit(&standing.plan, id)?;
    changed_since(&unit_words(unit), named, &hash_of_unit(unit))
}

/// That the work `words`, which an act names by the hash `named`, still has
/// that hash: `held` is its hash now.
fn changed_since(words: &str, named: &str, held: &str) -> Result<(), Refusal> {
    if named == held {
        return Ok(());
    }
    Err(Refusal::new(
        Rule::WorkChangedSince,
        format!(
            "{words} is not as the maker of this act read it: the act names it by the hash {named}, and its hash is {held}; read it again"
        ),
    ))
}

/// `unit` as the hash of a removal holds it.
fn whole(unit: &Unit) -> Value {
    let mut claims = unit.claims.clone();
    claims.sort();
    json!({
        "id": unit.id,
        "repository": unit.repository,
        "bolt": unit.bolt,
        "name": unit.name,
        "kind": unit.kind,
        "words": unit.words,
        "points": unit.points,
        "claims": claims,
        "waits": waits_of(&unit.waits),
    })
}

/// The start of a try of a unit or a bolt, which names its launch, its number
/// and its branch before the launch is asked for: a unit that was moved since
/// its maker read the plan starts from another branch
/// (a-unit-starts-in-the-plan-before-its-launch-is-asked-for).
pub(crate) fn start(standing: &mut Standing, start: &StartTry) -> Result<(), Refusal> {
    let id = &start.work.id;
    if start.work.kind == WorkType::Bolt {
        return start_bolt(standing, start);
    }
    is_answered(standing, id)?;
    let before = standing.clone();
    start_unit(&mut standing.plan, id)?;
    let unit = known_unit(&before.plan, id)?;
    let named = unit_words(unit);
    is_next(before.tries(id), start, &named)?;
    let from = base(&before, unit);
    let is_from = match &from {
        Some(from) => *from == start.branch,
        None => !start.branch.starts_with("bolt/"),
    };
    if is_from {
        return is_told(&before, id);
    }
    let from = from.unwrap_or_else(|| "its repository's default branch, as it has no bolt".into());
    Err(Refusal::new(
        Rule::WorkChangedSince,
        format!(
            "this starts {named} from {}, and it starts from {from}; read it again",
            start.branch
        ),
    ))
}

/// The start of an open bolt's next try, which has not started and waits for
/// no answer. A bolt starts from its repository's default branch, which flume
/// names, so from no bolt's.
fn start_bolt(standing: &mut Standing, start: &StartTry) -> Result<(), Refusal> {
    let id = &start.work.id;
    let bolt = bolt_open(&standing.plan, id)?;
    let named = bolt_words(bolt);
    let not_last = |words| Err(Refusal::new(Rule::LaunchNotLast, words));
    if let Some(last) = standing.bolt_came_back(id) {
        return not_last(format!(
            "{named} came back from the launch {}, and a member's retry of it comes before its next start",
            last.launch
        ));
    }
    if bolt.started {
        return not_last(format!("the next try of {named} has started already"));
    }
    is_next(standing.bolt_tries(id), start, &named)?;
    if start.branch.starts_with("bolt/") {
        return Err(Refusal::new(
            Rule::WorkChangedSince,
            format!(
                "this starts {named} from {}, and it starts from its repository's default branch; read it again",
                start.branch
            ),
        ));
    }
    if let Some(bolt) = standing.plan.bolt_mut(id) {
        bolt.started = true;
    }
    Ok(())
}

/// That `start` is of the next try of the work `named`, whose tries that ended
/// are `tries`, by a launch that none of them had.
fn is_next(tries: &[Try], start: &StartTry, named: &str) -> Result<(), Refusal> {
    let next = tries.len() as u64 + 1;
    if start.attempt != next {
        return Err(Refusal::new(
            Rule::LaunchNotLast,
            format!(
                "this starts the try {} of {named}, and its next is {next}",
                start.attempt
            ),
        ));
    }
    not_held(tries, &start.launch, named)
}

/// The end of a launch. A unit whose place landed, or had nothing left to
/// do, has merged. Any other end brings it back, and so does the refusal of
/// a launch that never started it.
pub(crate) fn finish(standing: &mut Standing, end: &FinishTry) -> Result<(), Refusal> {
    let id = &end.work.id;
    if end.work.kind == WorkType::Bolt {
        return finish_bolt(standing, end);
    }
    let Some(outcome) = nothing_merged(end.outcome) else {
        return merge(standing, id);
    };
    let unit = known_unit(&standing.plan, id)?;
    match unit.state {
        UnitState::Started => {}
        UnitState::Queued => turn_has_come(&standing.plan, unit)?,
        _ => return Err(not_started(unit)),
    }
    not_held(standing.tries(id), &end.launch, &unit_words(unit))?;
    let tries = standing.tries.entry(id.clone()).or_default();
    tries.push(ended(end, outcome));
    set(&mut standing.plan, id, UnitState::CameBack);
    Ok(())
}

/// The end of a bolt's launch. One that merged nothing brings the open bolt
/// back. One that landed asks nothing, and the bolt's close says that it
/// merged: the bolt stays started until then, so that nothing starts it a
/// second time. Of a bolt that is no longer open it changes nothing.
fn finish_bolt(standing: &mut Standing, end: &FinishTry) -> Result<(), Refusal> {
    let id = &end.work.id;
    let bolt = known_bolt(&standing.plan, id)?;
    if !bolt.is_open() {
        return Ok(());
    }
    let outcome = nothing_merged(end.outcome);
    if let Some(outcome) = outcome {
        not_held(standing.bolt_tries(id), &end.launch, &bolt_words(bolt))?;
        let tries = standing.bolt_tries.entry(id.clone()).or_default();
        tries.push(ended(end, outcome));
    }
    set_back(&mut standing.plan, id, outcome.is_some());
    Ok(())
}

/// How a launch that ended by `outcome` merged nothing, or none where it left
/// its work merged.
fn nothing_merged(outcome: Outcome) -> Option<TryEnd> {
    match outcome {
        Outcome::Landed | Outcome::Done => None,
        Outcome::Dropped => Some(TryEnd::Dropped),
        Outcome::Refused => Some(TryEnd::Refused),
        Outcome::Canceled => Some(TryEnd::Canceled),
    }
}

/// The try that `end` ended by `outcome`.
fn ended(end: &FinishTry, outcome: TryEnd) -> Try {
    Try {
        launch: end.launch.clone(),
        outcome,
        words: end.words.clone(),
        head: end.head.clone(),
        asked: None,
        asked_member: None,
        asked_place: None,
    }
}

/// That `tries`, those of the work `named`, do not hold the end of `launch`.
fn not_held(tries: &[Try], launch: &str, named: &str) -> Result<(), Refusal> {
    if !tries.iter().any(|each| each.launch == launch) {
        return Ok(());
    }
    Err(Refusal::new(
        Rule::LaunchNotLast,
        format!("the plan holds the end of the launch {launch} of {named} already"),
    ))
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

/// A unit that came back queued again, where its bolt still takes work.
pub(crate) fn retry(standing: &mut Standing, retry: &Retry) -> Result<(), Refusal> {
    let id = &retry.work.id;
    if retry.work.kind == WorkType::Bolt {
        return retry_bolt(standing, retry);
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
    answers_last(standing.tries(id), &unit_words(unit), Some(&retry.launch))?;
    if let Some(bolt) = &unit.bolt {
        bolt_open(&standing.plan, bolt)?;
    }
    if let Some(last) = standing
        .tries
        .get_mut(id)
        .and_then(|tries| tries.last_mut())
    {
        last.answered(retry);
    }
    set(&mut standing.plan, id, UnitState::Queued);
    Ok(())
}

/// A bolt that came back to be started again, by a member. A retry that names
/// a request to merge answers the merge queue, whose launch has not ended, so
/// it changes nothing.
fn retry_bolt(standing: &mut Standing, retry: &Retry) -> Result<(), Refusal> {
    let id = &retry.work.id;
    let bolt = bolt_open(&standing.plan, id)?;
    if retry.request_number.is_some() {
        return Ok(());
    }
    let named = bolt_words(bolt);
    if let Some(place) = &retry.place {
        return Err(Refusal::new(
            Rule::BoltRetryNotAMembers,
            format!("the place {place} asks to try {named} again, and only a member can"),
        ));
    }
    if !bolt.came_back {
        let why = if standing.bolt_tries(id).is_empty() {
            "no launch of it ended with nothing merged"
        } else {
            "its last launch that ended has its answer already"
        };
        return Err(Refusal::new(
            Rule::BoltNotCameBack,
            format!("{named} did not come back, so no try of it waits for an answer: {why}"),
        ));
    }
    answers_last(standing.bolt_tries(id), &named, Some(&retry.launch))?;
    let last = standing.bolt_tries.get_mut(id);
    if let Some(last) = last.and_then(|tries| tries.last_mut()) {
        last.answered(retry);
    }
    set_back(&mut standing.plan, id, false);
    Ok(())
}

/// Work removed from the plan with each unit that goes with it. Each bolt that
/// a unit goes from, and that this leaves with nothing to do and nothing
/// merged, is dropped with it, as a yes drops it ([`drop_empty`]). A
/// removal of a bolt is taken whichever launch it names: logs hold removals
/// that count a bolt's launches from flume's records, and one passed over
/// would bring its bolt back into the plan.
pub(crate) fn remove(standing: &mut Standing, remove: &Remove) -> Result<(), Refusal> {
    let id = &remove.work.id;
    let named = match remove.work.kind {
        WorkType::Unit => {
            let unit = known_unit(&standing.plan, id)?;
            if !matches!(unit.state, UnitState::Queued | UnitState::CameBack) {
                return Err(not_queued(unit));
            }
            let launch = remove.launch.as_ref();
            answers_last(standing.tries(id), &unit_words(unit), launch)?;
            unit_words(unit)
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
            bolt_words(bolt)
        }
    };
    let mut goes = as_read(standing, &named, remove)?;
    match remove.work.kind {
        WorkType::Unit => goes.push(id.clone()),
        WorkType::Bolt => drop_bolt(&mut standing.plan, id),
    }
    for unit in &goes {
        set(&mut standing.plan, unit, UnitState::Dropped);
    }
    let units = goes.iter().filter_map(|unit| standing.plan.unit(unit));
    let takes_from = units.filter_map(|unit| unit.bolt.clone()).collect();
    drop_empty(standing, &takes_from);
    Ok(())
}

/// A bolt that closed with a yes or a removal, since that left nothing of it, or
/// that stays open only for its merged work.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ClosedBolt {
    pub bolt: String,
    pub repository: String,
    pub name: String,
}

/// Each bolt that the removal of `work` closed, as [`closed`] gives it: none is
/// the bolt that the removal itself is of. The command line and the browser's
/// module name them by this.
pub fn closed_with(before: &Standing, after: &Standing, work: &Work) -> Vec<ClosedBolt> {
    let mut closed = closed(before, after);
    closed.retain(|bolt| work.kind != WorkType::Bolt || bolt.bolt != work.id);
    closed
}

/// Each bolt that was open in the plan of `before` and is dropped in that of
/// `after`, which one act left, in the plan's order.
pub(crate) fn closed(before: &Standing, after: &Standing) -> Vec<ClosedBolt> {
    let was_open = |id: &str| before.plan.bolt(id).is_some_and(Bolt::is_open);
    let bolts = after.plan.bolts.iter();
    let closed = bolts.filter(|bolt| bolt.state == BoltState::Dropped && was_open(&bolt.bolt));
    closed.map(named).collect()
}

fn named(bolt: &Bolt) -> ClosedBolt {
    ClosedBolt {
        bolt: bolt.bolt.clone(),
        repository: bolt.repository.clone(),
        name: bolt.name.clone(),
    }
}

/// Each bolt that is open in the plan of `before` and of `after`, had a unit in
/// work before the act between them, and after it holds merged work alone, with no
/// work that a waiting proposal still puts into it.
pub(crate) fn left_merged(before: &Standing, after: &Standing) -> Vec<ClosedBolt> {
    let has = |plan: &Plan, bolt: &Bolt, is: fn(&Unit) -> bool| {
        let mut units = plan.units.iter();
        units.any(|unit| unit.bolt.as_ref() == Some(&bolt.bolt) && is(unit))
    };
    let bolts = after.plan.bolts.iter().filter(|bolt| {
        bolt.is_open()
            && before.plan.bolt(&bolt.bolt).is_some_and(Bolt::is_open)
            && has(&before.plan, bolt, Unit::in_work)
            && !has(&after.plan, bolt, Unit::in_work)
            && has(&after.plan, bolt, |unit| unit.state == UnitState::Merged)
    });
    let mut left: Vec<&String> = bolts.map(|bolt| &bolt.bolt).collect();
    spare_those_with_work_to_come(after, &mut left);
    let left = left.into_iter().filter_map(|bolt| after.plan.bolt(bolt));
    left.map(named).collect()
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
    changed_since(named, &remove.work_hash, &held)?;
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

/// Drops each of `bolts` that is open and holds nothing to do and nothing
/// merged, once a yes or a removal took units out of them. It alone decides
/// that; [`closed`] says which bolts those are.
pub(crate) fn drop_empty(standing: &mut Standing, bolts: &BTreeSet<String>) {
    let plan = &standing.plan;
    let mut empty: Vec<&String> = bolts.iter().filter(|bolt| is_empty(plan, bolt)).collect();
    if empty.is_empty() {
        return;
    }
    spare_those_with_work_to_come(standing, &mut empty);
    let empty: Vec<String> = empty.into_iter().cloned().collect();
    for bolt in empty {
        drop_bolt(&mut standing.plan, &bolt);
    }
}

/// Takes out of `bolts` each that a waiting proposal of `standing` still puts work
/// into.
fn spare_those_with_work_to_come(standing: &Standing, bolts: &mut Vec<&String>) {
    if bolts.is_empty() {
        return;
    }
    for proposal in standing.proposals.iter().filter(|each| each.waits()) {
        let view = View::waiting(proposal, &standing.plan, proposal.last_change());
        let gets_work = |bolt: &str| {
            let mut staying = view.staying();
            staying.any(|unit| unit.bolt.as_deref() == Some(bolt))
        };
        bolts.retain(|bolt| !gets_work(bolt));
    }
}

/// Whether nothing of the open bolt `bolt` of `plan` is left to do and nothing of it
/// merged.
fn is_empty(plan: &Plan, bolt: &str) -> bool {
    let mut units = plan.units.iter();
    plan.bolt(bolt).is_some_and(Bolt::is_open)
        && units.all(|unit| unit.bolt.as_deref() != Some(bolt) || unit.state == UnitState::Dropped)
}

fn drop_bolt(plan: &mut Plan, id: &str) {
    let Some(bolt) = plan.bolt_mut(id) else {
        return;
    };
    bolt.state = BoltState::Dropped;
    bolt.came_back = false;
    bolt.started = false;
    let repository = bolt.repository.clone();
    plan.dequeue(&repository, id);
}

fn set(plan: &mut Plan, id: &str, state: UnitState) {
    if let Some(unit) = plan.unit_mut(id) {
        unit.state = state;
    }
}

/// Has the bolt `id` wait for a member's answer, or no more. A bolt that waits
/// has not started: its launch ended.
fn set_back(plan: &mut Plan, id: &str, came_back: bool) {
    if let Some(bolt) = plan.bolt_mut(id) {
        bolt.came_back = came_back;
        bolt.started &= !came_back;
    }
}

fn known_bolt<'a>(plan: &'a Plan, id: &str) -> Result<&'a Bolt, Refusal> {
    let unknown = || {
        Refusal::new(
            Rule::BoltNotOpen,
            format!("bolt {id} is no bolt of the plan"),
        )
    };
    plan.bolt(id).ok_or_else(unknown)
}

/// That an answer about `work`, whose tries are `tries`, names its last launch
/// that ended, or none where none has.
fn answers_last(tries: &[Try], work: &str, named: Option<&String>) -> Result<(), Refusal> {
    let last = tries.last().map(|last| &last.launch);
    if last == named {
        return Ok(());
    }
    let words = |launch: Option<&String>| launch.map_or("no launch".to_owned(), String::clone);
    Err(Refusal::new(
        Rule::LaunchNotLast,
        format!(
            "this answers {}, and the last launch of {work} that ended is {}",
            words(named),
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

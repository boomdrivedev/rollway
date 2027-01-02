//! The walk: from a brief and the plan as the drive's store holds it, one
//! short question for each thing touched, the next elaborations that are
//! due, the claims left unplanned and the units in flight. Code decides all
//! that code can, and a question gives one small model what it needs and
//! no more (code-finds-a-cheap-model-answers-and-a-larger-model-takes-what-clashes).
//!
//! A claim is planned as its intents' states steer it
//! (an-intents-state-steers-what-planning-plans). A planned claim that a
//! unit already makes hold at the brief's version asks nothing; a queued
//! unit that names it at another version asks once what becomes of the unit,
//! with each of its rules that changed, since its answer moves it to them all,
//! and one that started or came back is listed in flight
//! (a-changed-claim-reaches-work-in-flight-as-an-amendment); any other
//! asks which unit makes it hold, and in which bolt.
//!
//! A part of a waiting proposal whose send back stands is planned again whole.
//! A unit that it adds covers no claim, so its claim asks for a unit again. A
//! queued unit that it changes, moves or drops stands as the plan holds it,
//! and asks what becomes of it. Each such question gives the part's owner, its
//! units that the question is about and the send back's note
//! (a-proposal-takes-a-yes-for-each-owners-part).

use std::collections::BTreeSet;

use rollway_brief::{Brief, Claim, IntentState, Repository};
use rollway_rules::{Does, PartState, ProposedUnit, Standing, Unit, UnitState, Wait};
use serde::{Deserialize, Serialize};

use super::kinds::LeftOut;
use super::open::OpenPlan;
use crate::store::tables::PartAnswerColumns;

/// What the walk gives, which `questions.json` holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Questions {
    /// The drive whose plan the walk read.
    pub drive: String,
    /// How many events of the store's log the walk read.
    pub point: u64,
    /// Each question, numbered from 1 in the order of the brief's
    /// repositories and claims.
    pub questions: Vec<Question>,
    /// The next elaborations that are due.
    pub elaborations: Vec<DueElaboration>,
    /// The claims that are not planned, with why.
    pub unplanned: Vec<Unplanned>,
    /// The units that have started, or that came back, and name a claim of the
    /// brief at another version.
    pub in_flight: Vec<InFlight>,
    /// For the packets of version 3, each part that was sent back and whose
    /// units they ask of, whole and once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sent_back: Vec<BackPart>,
}

/// A part of a waiting proposal that was sent back, whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackPart {
    /// The member whose part it is, or none for the part of no owner.
    pub owner: Option<String>,
    /// The member who sent it back, or none where nothing says who.
    pub by: Option<String>,
    /// What they wrote, word for word.
    pub note: String,
    pub units: Vec<BackUnit>,
}

/// A unit of a part that was sent back.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackUnit {
    pub does: Does,
    /// The unit as it stands in the plan, or none for one that the part adds.
    pub was: Option<WholeUnit>,
    /// The unit as the part had it, or none for one that it drops.
    pub now: Option<WholeUnit>,
}

/// One short question for a small model.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    pub question: u32,
    pub repository: String,
    pub ask: Ask,
    /// For `place`, the claim by the brief's version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim: Option<String>,
    /// For `place`, the claim's words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statement: Option<String>,
    /// For `version`, each rule of the unit that has changed. None where a
    /// sent-back part's note alone asks of the unit, and for `place`.
    #[serde(default)]
    pub rules: Vec<ChangedRule>,
    /// For `version`, the unit whole. One that has started has the claims and
    /// the words that its attempt rests on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<WholeUnit>,
    /// The repository's open bolts, in its line's order, and for `version`
    /// then those that its waiting proposal makes, to which a unit can move;
    /// none for a unit that has started, which nothing moves.
    pub bolts: Vec<BoltLine>,
    /// The repository's queued and started units, by name.
    pub units: Vec<UnitLine>,
    /// The kinds that a unit may name.
    pub kinds: Vec<String>,
    /// For a packet of version 3, each kind of the brief that can't run in
    /// the repository, with why.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_out: Vec<LeftOut>,
    /// Each sent-back part that the question is about, with its notes and its
    /// units: for `place`, those that alone named the claim, and for
    /// `version`, the question's own unit. Absent where none, and in a packet
    /// of version 3, whose parts are in `sent_back`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub back: Vec<Back>,
    /// For a packet of version 3, why the change of one of its rules crosses a
    /// context's edge, so that the larger model answers it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crosses: Option<String>,
    /// For a packet of version 3, whether the unit has started, so that an
    /// answer amends its work and changes nothing of the plan.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub begun: bool,
    /// For a unit that has started, the launch of its attempt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch: Option<String>,
    /// For a unit that has started, each amendment of its attempt that the
    /// find read, by its id.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub amended: Vec<String>,
    /// For a queued unit whose work began before and came back, what the
    /// amendments of its ended tries said, the oldest first: its branch can hold work
    /// by them, and the plan does not. The unit starts again once the plan rests on
    /// the rules in force, and an answer can keep to these words.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub amended_before: Vec<AmendedBefore>,
}

/// An amendment that an ended try of a unit had, whether or not its place took it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AmendedBefore {
    /// Each claim that it put the work on, by its version.
    pub claims: Vec<String>,
    /// The unit's words by it.
    pub words: String,
    /// What it told the agent to change.
    pub change: String,
}

/// A rule of a unit that stands at another version in the brief.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangedRule {
    /// The rule at the version that the unit names, or in a packet of version 3
    /// the claim of another name that the rule superseded.
    pub names: String,
    /// The rule by the brief's version.
    pub claim: String,
    /// Its words at the brief's version.
    pub statement: String,
    /// For a packet of version 3, the lines that differ between the two
    /// versions, `- ` and `+ ` before each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub differs: Vec<String>,
}

/// Each rule of `rules` by its new version, once, also where it takes the place
/// of two versions.
pub fn newer(rules: &[ChangedRule]) -> Vec<&str> {
    let mut newer: Vec<&str> = Vec::new();
    for rule in rules {
        if !newer.contains(&rule.claim.as_str()) {
            newer.push(&rule.claim);
        }
    }
    newer
}

/// A part of a waiting proposal whose send back stands: its owner, the member
/// who sent it back where that is known, the names of its units that the
/// question is about, and the send back's notes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Back {
    pub owner: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    pub units: Vec<String>,
    pub notes: String,
}

/// What a question asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Ask {
    /// Which unit makes the claim hold, and in which bolt.
    Place,
    /// Whether to keep, amend, move, split or cancel a queued unit that names the
    /// claim at another version, or to keep or amend one that has started.
    Version,
}

/// An open bolt, as its name and goal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoltLine {
    pub name: String,
    pub goal: String,
}

/// A unit in work, on one line: its name, its bolt by name or none where it
/// has no bolt, its kind and its claims.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnitLine {
    pub name: String,
    pub bolt: Option<String>,
    pub kind: String,
    pub claims: Vec<String>,
    /// Whether its work has begun, so that nothing moves it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub begun: bool,
}

/// A queued unit whole, its bolt and its waits by name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WholeUnit {
    pub name: String,
    pub bolt: Option<String>,
    pub kind: String,
    pub words: String,
    pub points: u32,
    pub claims: Vec<String>,
    pub waits: Vec<String>,
}

/// A next elaboration that is due: its subject, the intents that it covers,
/// each by its version, and the kind that runs it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DueElaboration {
    pub subject: String,
    pub intents: Vec<String>,
    pub kind: String,
}

/// A claim that the walk leaves unplanned.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unplanned {
    pub repository: String,
    pub claim: String,
    pub why: String,
}

/// A unit that has started, or that came back, and names a claim of the brief
/// at another version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InFlight {
    pub repository: String,
    /// The unit, by name.
    pub unit: String,
    /// The claim at the version that the unit names.
    pub names: String,
    /// The claim at the brief's version.
    pub claim: String,
}

/// The name of a claim or an intent that Boom cites, without its version.
pub fn record_name(cited: &str) -> &str {
    cited.rsplit_once('@').map_or(cited, |(name, _)| name)
}

/// A part of a waiting proposal whose send back stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SentBack {
    /// The units that it adds.
    pub units: Vec<ProposedUnit>,
    /// The units of the plan that it changes, moves or drops, as it has them.
    pub touched: Vec<ProposedUnit>,
    /// The part whole, as a model is given it.
    pub whole: BackPart,
}

impl SentBack {
    /// The part with its units named `units`, as a question gives it.
    pub fn about(&self, units: Vec<String>) -> Back {
        Back {
            owner: self.whole.owner.clone(),
            by: self.whole.by.clone(),
            units,
            notes: self.whole.note.clone(),
        }
    }
}

/// The ids of the queued units of `standing` that a part of `back` changes,
/// moves or drops. Each stands as the plan holds it, and its run says what
/// becomes of it.
pub fn stands_again(standing: &Standing, back: &[SentBack]) -> BTreeSet<String> {
    let touched = back.iter().flat_map(|part| &part.touched);
    let is_queued = |unit: &&ProposedUnit| {
        let held = standing.plan.unit(&unit.id);
        held.is_some_and(|held| held.state == UnitState::Queued)
    };
    let queued = touched.filter(is_queued);
    queued.map(|unit| unit.id.clone()).collect()
}

/// The claim of `repository`, one of the brief, at which the one question about
/// `unit`, which a sent-back part touches, is asked: the first planned one that the
/// unit names at another version, else the first that it names. `awaited` are the
/// rules that [`awaited`] gives.
pub fn asked_at<'a>(
    repository: &'a Repository,
    awaited: &BTreeSet<String>,
    unit: &Unit,
) -> Option<&'a str> {
    let claims = repository.claims.iter();
    let planned = || {
        let claims = claims.clone();
        claims.filter(|claim| unplanned_in(repository, awaited, claim).is_none())
    };
    let names = |claim: &&Claim| {
        let mut cited = unit.claims.iter();
        cited.any(|cited| record_name(cited) == record_name(&claim.claim))
    };
    let another = |claim: &&Claim| names(claim) && !unit.claims.contains(&claim.claim);
    let first = planned().find(another).or_else(|| planned().find(names));
    first.map(|claim| claim.claim.as_str())
}

/// Each claim of `claims`, those of one repository of the brief, that `unit`
/// names at another version alone. An answer about the unit moves it to each
/// of them, so also to one that is not planned or that another unit covers.
fn changed(claims: &[Claim], unit: &Unit) -> Vec<ChangedRule> {
    let news = claims
        .iter()
        .filter(|claim| !unit.claims.contains(&claim.claim));
    news.filter_map(|claim| {
        let mut cited = unit.claims.iter();
        let names = cited.find(|cited| record_name(cited) == record_name(&claim.claim))?;
        Some(ChangedRule {
            names: names.clone(),
            claim: claim.claim.clone(),
            statement: claim.statement.clone(),
            differs: Vec::new(),
        })
    })
    .collect()
}

/// Each part of the proposal `proposal` of `standing`, as its last change
/// leaves it, whose send back stands, with its notes as `answers`, the
/// store's rows of the parts' answers, hold them.
pub fn sent_back(
    standing: &Standing,
    proposal: &str,
    answers: &[PartAnswerColumns],
) -> Vec<SentBack> {
    let Some(held) = standing.proposal(proposal) else {
        return Vec::new();
    };
    let left = standing.proposed(proposal, held.last_change());
    let bolt_name = |id: &String| {
        let mut bolts = left.iter().flat_map(|left| &left.bolts);
        let named = bolts.find(|bolt| bolt.bolt == *id);
        let named = named.map(|bolt| bolt.name.clone());
        let open = || standing.plan.bolt(id).map(|bolt| bolt.name.clone());
        named.or_else(open).unwrap_or_else(|| id.clone())
    };
    let unit_name = |id: &str| {
        let mut units = left.iter().flat_map(|left| &left.units);
        let added = units.find(|unit| unit.id == *id);
        let in_plan = standing.plan.unit(id).map(|unit| unit.name.clone());
        in_plan
            .or_else(|| added.map(|unit| unit.name.clone()))
            .unwrap_or_else(|| id.to_owned())
    };
    let whole = |unit: &ProposedUnit| WholeUnit {
        name: unit.name.clone(),
        bolt: unit.bolt.as_ref().map(bolt_name),
        kind: unit.kind.clone(),
        words: unit.words.clone(),
        points: unit.points,
        claims: unit.claims.clone(),
        waits: (unit.waits.iter())
            .map(|wait| wait.words(&unit_name(wait.unit())))
            .collect(),
    };
    standing
        .part_standings(proposal, held.last_change())
        .unwrap_or_default()
        .into_iter()
        .filter(|part| part.state == PartState::SentBack)
        .map(|part| {
            let is_of = |row: &&PartAnswerColumns| {
                row.proposal == proposal
                    && row.owner == part.part.owner
                    && row.answer == "sent-back"
            };
            let answer = answers.iter().rfind(is_of);
            let of_part = part.part.units.iter().map(|unit| BackUnit {
                does: unit.does,
                was: match unit.does {
                    Does::Add => None,
                    _ => standing
                        .plan
                        .unit(&unit.id)
                        .map(|held| whole(&of_plan(held))),
                },
                now: (unit.does != Does::Drop).then(|| whole(unit)),
            });
            let whole = BackPart {
                units: of_part.collect(),
                by: answer.and_then(|row| row.by.clone()),
                note: answer.and_then(|row| row.notes.clone()).unwrap_or_default(),
                owner: part.part.owner,
            };
            let units = part.part.units.into_iter();
            let (units, touched) = units.partition(|unit| unit.does == Does::Add);
            SentBack {
                units,
                touched,
                whole,
            }
        })
        .collect()
}

/// `unit` of the plan, as a proposal that changes nothing of it gives it.
pub fn of_plan(unit: &Unit) -> ProposedUnit {
    ProposedUnit {
        does: Does::Change,
        id: unit.id.clone(),
        repository: unit.repository.clone(),
        bolt: unit.bolt.clone(),
        name: unit.name.clone(),
        kind: unit.kind.clone(),
        words: unit.words.clone(),
        points: unit.points,
        claims: unit.claims.clone(),
        waits: unit.waits.clone(),
    }
}

/// Each unit of `repository` that is in work, by name.
fn in_work<'a>(standing: &'a Standing, repository: &str) -> Vec<&'a Unit> {
    let units = standing.plan.units.iter();
    let units = units.filter(|unit| unit.repository == repository && unit.in_work());
    let mut units: Vec<&Unit> = units.collect();
    units.sort_by(|a, b| a.name.cmp(&b.name));
    units
}

/// The name of the bolt of `unit`, or none where it has no bolt.
fn bolt_name(standing: &Standing, unit: &Unit) -> Option<String> {
    let id = unit.bolt.as_ref()?;
    let bolt = standing.plan.bolt(id);
    Some(bolt.map_or_else(|| id.clone(), |bolt| bolt.name.clone()))
}

/// Each unit of `repository` that is in work, on one line.
pub fn unit_lines(standing: &Standing, repository: &str) -> Vec<UnitLine> {
    let units = in_work(standing, repository).into_iter();
    units
        .map(|unit| UnitLine {
            name: unit.name.clone(),
            bolt: bolt_name(standing, unit),
            kind: unit.kind.clone(),
            claims: unit.claims.clone(),
            begun: unit.state != UnitState::Queued,
        })
        .collect()
}

/// Each bolt of `repository` into which a unit can move, those that its
/// waiting proposal makes last.
pub fn bolts_into(standing: &Standing, repository: &str) -> Vec<BoltLine> {
    let open = OpenPlan::of(standing, repository, &[]).bolts.into_iter();
    open.map(|bolt| BoltLine {
        name: bolt.name,
        goal: bolt.goal,
    })
    .collect()
}

/// `unit` of the plan whole, as a question gives it.
pub fn whole_unit(standing: &Standing, unit: &Unit) -> WholeUnit {
    let words = |wait: &Wait| {
        let waited = standing.plan.unit(wait.unit());
        wait.words(waited.map_or(wait.unit(), |waited| &waited.name))
    };
    WholeUnit {
        name: unit.name.clone(),
        bolt: bolt_name(standing, unit),
        kind: unit.kind.clone(),
        words: unit.words.clone(),
        points: unit.points,
        claims: unit.claims.clone(),
        waits: unit.waits.iter().map(words).collect(),
    }
}

/// Walks `brief` over `standing`, the plan that the store held after
/// `point` events, with `answers`, the rows of the store's parts' answers.
pub fn walk(
    brief: &Brief,
    standing: &Standing,
    point: u64,
    answers: &[PartAnswerColumns],
) -> Questions {
    let mut walked = Questions {
        drive: brief.drive.clone(),
        point,
        questions: Vec::new(),
        elaborations: Vec::new(),
        unplanned: Vec::new(),
        in_flight: Vec::new(),
        sent_back: Vec::new(),
    };
    for repository in &brief.repositories {
        let name = repository.repository.as_str();
        let waits = standing
            .proposals
            .iter()
            .find(|proposal| proposal.waits() && proposal.covers(name));
        let in_work = in_work(standing, name);
        let bolts: Vec<BoltLine> = standing
            .plan
            .lines
            .get(name)
            .into_iter()
            .flatten()
            .filter_map(|id| standing.plan.bolt(id))
            .map(|bolt| BoltLine {
                name: bolt.name.clone(),
                goal: bolt.goal.clone(),
            })
            .collect();
        let units = unit_lines(standing, name);
        let into = bolts_into(standing, name);
        // The units that a waiting proposal touches in a part whose send back
        // stands: as the proposal has them, they cover no claim.
        let backs = waits.map_or_else(Vec::new, |proposal| {
            sent_back(standing, &proposal.proposal, answers)
        });
        let back_ids: BTreeSet<&str> = backs
            .iter()
            .flat_map(|part| part.units.iter().chain(&part.touched))
            .map(|unit| unit.id.as_str())
            .collect();
        let again = stands_again(standing, &backs);
        let awaited = awaited(standing, name);
        // The claims that a waiting proposal's other units add or change, as
        // its changes leave it.
        let proposed: BTreeSet<String> = waits
            .and_then(|proposal| standing.proposed(&proposal.proposal, proposal.last_change()))
            .map(|proposed| {
                proposed
                    .units
                    .into_iter()
                    .filter(|unit| matches!(unit.does, Does::Add | Does::Change))
                    .filter(|unit| !back_ids.contains(unit.id.as_str()))
                    .flat_map(|unit| unit.claims)
                    .collect()
            })
            .unwrap_or_default();
        let mut asked_of: BTreeSet<&str> = BTreeSet::new();

        for claim in &repository.claims {
            if let Some(why) = unplanned_in(repository, &awaited, claim) {
                walked.unplanned.push(Unplanned {
                    repository: name.to_owned(),
                    claim: claim.claim.clone(),
                    why: why.to_owned(),
                });
                continue;
            }
            let is_asked_here = |unit: &Unit| {
                again.contains(&unit.id)
                    && asked_at(repository, &awaited, unit) == Some(claim.claim.as_str())
            };
            let covered = proposed.contains(&claim.claim)
                || in_work
                    .iter()
                    .any(|unit| unit.claims.contains(&claim.claim) && !is_asked_here(unit));
            let claim_name = record_name(&claim.claim);
            let other_version = |unit: &Unit| {
                unit.claims
                    .iter()
                    .find(|cited| record_name(cited) == claim_name && **cited != claim.claim)
                    .cloned()
            };
            let mut elsewhere = false;
            for unit in &in_work {
                let is_back = is_asked_here(unit);
                if covered && !is_back {
                    continue;
                }
                let same = is_back.then(|| claim.claim.clone());
                let Some(names) = other_version(unit).or(same) else {
                    continue;
                };
                elsewhere = true;
                if unit.state != UnitState::Queued {
                    walked.in_flight.push(InFlight {
                        repository: name.to_owned(),
                        unit: unit.name.clone(),
                        names,
                        claim: claim.claim.clone(),
                    });
                } else if (waits.is_none() || is_back) && asked_of.insert(unit.id.as_str()) {
                    let touches = |part: &&SentBack| {
                        let mut touched = part.touched.iter();
                        touched.any(|touched| touched.id == unit.id)
                    };
                    let back = backs.iter().filter(touches);
                    let back = back.map(|part| part.about(vec![unit.name.clone()]));
                    let number = next(&walked);
                    walked.questions.push(Question {
                        question: number,
                        repository: name.to_owned(),
                        ask: Ask::Version,
                        claim: None,
                        statement: None,
                        rules: changed(&repository.claims, unit),
                        unit: Some(whole_unit(standing, unit)),
                        bolts: into.clone(),
                        units: units.clone(),
                        kinds: brief.kinds.clone(),
                        left_out: Vec::new(),
                        back: back.collect(),
                        crosses: None,
                        begun: false,
                        launch: None,
                        amended: Vec::new(),
                        amended_before: Vec::new(),
                    });
                }
            }
            if covered || elsewhere {
                continue;
            }
            let back = backs
                .iter()
                .filter_map(|part| {
                    let units = part.units.iter().chain(&part.touched);
                    let named: Vec<String> = units
                        .filter(|unit| unit.claims.contains(&claim.claim))
                        .map(|unit| unit.name.clone())
                        .collect();
                    (!named.is_empty()).then(|| part.about(named))
                })
                .collect();
            let number = next(&walked);
            walked.questions.push(Question {
                question: number,
                repository: name.to_owned(),
                ask: Ask::Place,
                claim: Some(claim.claim.clone()),
                statement: Some(claim.statement.clone()),
                rules: Vec::new(),
                unit: None,
                bolts: bolts.clone(),
                units: units.clone(),
                kinds: brief.kinds.clone(),
                left_out: Vec::new(),
                back,
                crosses: None,
                begun: false,
                launch: None,
                amended: Vec::new(),
                amended_before: Vec::new(),
            });
        }
    }

    // Each intent in progress is due the elaboration that the brief names. The
    // rules say whether its name is free once the run proposes it
    // (rollway-takes-each-elaboration-of-an-intent-with-its-own-answer).
    for intent in &brief.intents {
        if intent.state == IntentState::InProgress {
            walked.elaborations.push(DueElaboration {
                subject: intent.subject.clone(),
                intents: vec![intent.intent.clone()],
                kind: intent.kind.clone(),
            });
        }
    }
    walked
}

/// The number of the next question.
fn next(walked: &Questions) -> u32 {
    u32::try_from(walked.questions.len()).map_or(u32::MAX, |asked| asked + 1)
}

/// The rules, each by its name, for whose plan a unit of `repository` in
/// `standing` waits before it starts: those of each amendment of its ended tries
/// that planning has not answered for, and those of each version that it names
/// and that another took the place of, both the one replaced and the one in force.
pub fn awaited(standing: &Standing, repository: &str) -> BTreeSet<String> {
    let units = standing.plan.units.iter();
    let units = units.filter(|unit| unit.repository == repository);
    let units = units.filter(|unit| standing.waits_for_planning(unit));
    let mut names = BTreeSet::new();
    for unit in units {
        let amended = standing.unanswered(unit).into_iter();
        let pairs = amended.flat_map(|one| &one.amendment.claims);
        names.extend(pairs.flat_map(|pair| [&pair.claim, &pair.replaces]));
        let replaced = standing.replaced(unit).into_iter();
        names.extend(
            replaced
                .flat_map(|one| [Some(&one.claim), one.in_force.as_ref()])
                .flatten(),
        );
    }
    let names = names.into_iter();
    names.map(|cited| record_name(cited).to_owned()).collect()
}

/// Why `claim` of `repository`, one of the brief, is not planned, or none where it
/// is: as [`unplanned`] says, but that the run which a member asked for plans one
/// that `awaited` names, whatever its intents. A unit waits for that plan, and
/// nothing else would let it go on but a drop.
pub fn unplanned_in(
    repository: &Repository,
    awaited: &BTreeSet<String>,
    claim: &Claim,
) -> Option<&'static str> {
    if is_asked(repository) && awaited.contains(record_name(&claim.claim)) {
        return None;
    }
    unplanned(claim)
}

/// The reason of a repository that is due because a member asked.
const ASKED: &str = "asked";

/// Whether `repository`, one of a brief, is due because a member asked.
pub fn is_asked(repository: &Repository) -> bool {
    repository.reasons.iter().any(|reason| reason.why == ASKED)
}

/// Why `claim` is not planned by the states of its intents, or none where it is:
/// it is planned where it held before, names no intent, or has an intent in
/// progress.
pub fn unplanned(claim: &Claim) -> Option<&'static str> {
    let in_progress = claim
        .intents
        .iter()
        .any(|intent| intent.state == IntentState::InProgress);
    if claim.held || claim.intents.is_empty() || in_progress {
        return None;
    }
    let ended = claim
        .intents
        .iter()
        .all(|intent| matches!(intent.state, IntentState::Done | IntentState::Canceled));
    Some(if ended {
        "its intents are all done or canceled"
    } else {
        "no intent of it is in progress"
    })
}

#[cfg(test)]
mod tests {
    use rollway_brief::{ClaimIntent, DueIntent, Repository};
    use rollway_rules::act::Answer;
    use rollway_rules::{
        Bolt, BoltState, Elaboration, ElaborationState, Part, PartAnswer, PartsSet, Plan, Proposal,
        ProposalState, ProposedBolt,
    };

    use super::*;

    const ROLLWAY: &str = "boomdrivedev/rollway";
    const SIGNS: &str = "members-sign-every-act@0c1d2e3f4a5b";
    const SIGNS_BEFORE: &str = "members-sign-every-act@0a0a0a0a0a0a";
    const TRUSTS: &str = "a-drive-trusts-its-acts@5e6f7a8b9c0d";

    fn id(n: u8) -> String {
        format!("{n:032x}")
    }

    /// A claim of the brief, by `claim`, with `held` and its intents.
    fn claim(claim: &str, held: bool, intents: &[IntentState]) -> Claim {
        Claim {
            claim: claim.to_owned(),
            statement: format!("The words of {}.", record_name(claim)),
            held,
            intents: intents
                .iter()
                .enumerate()
                .map(|(at, state)| ClaimIntent {
                    intent: format!("intent-{at}@5e6f7a8b9c0d"),
                    state: *state,
                    owner: None,
                })
                .collect(),
        }
    }

    /// A brief of `ROLLWAY` with `claims`, and `intents` due.
    fn brief(claims: Vec<Claim>, intents: Vec<DueIntent>) -> Brief {
        Brief {
            drive: "local".to_owned(),
            place: None,
            kinds: vec!["change".to_owned(), "chore".to_owned()],
            repositories: vec![Repository {
                repository: ROLLWAY.to_owned(),
                owner: None,
                reasons: Vec::new(),
                claims,
                boom_point: None,
            }],
            intents,
            refused_amendments: Vec::new(),
        }
    }

    /// A plan of one open bolt of `ROLLWAY`, `a-member-signs`, with `units`.
    fn plan(units: Vec<Unit>) -> Standing {
        Standing {
            plan: Plan {
                bolts: vec![Bolt {
                    bolt: id(0xb1),
                    repository: ROLLWAY.to_owned(),
                    name: "a-member-signs".to_owned(),
                    goal: "A member signs each answer.".to_owned(),
                    state: BoltState::Open,
                    policy: None,
                    approvals: Vec::new(),
                    came_back: false,
                    placed_by_member: false,
                    started: false,
                    entered_event: 0,
                }],
                units,
                lines: [(ROLLWAY.to_owned(), vec![id(0xb1)])].into(),
            },
            ..Standing::default()
        }
    }

    /// A unit of `ROLLWAY` in the bolt `a-member-signs`.
    fn unit(n: u8, name: &str, claims: &[&str], state: UnitState) -> Unit {
        Unit {
            id: id(n),
            repository: ROLLWAY.to_owned(),
            bolt: Some(id(0xb1)),
            name: name.to_owned(),
            kind: "change".to_owned(),
            words: format!("The words of {name}."),
            points: 3,
            claims: claims.iter().map(|claim| (*claim).to_owned()).collect(),
            waits: Vec::new(),
            state,
            waits_set: 0,
            entered_event: 0,
        }
    }

    /// Each question as the claim that it places, or the first rule of its
    /// unit that changed, and what it asks.
    fn asked(walked: &Questions) -> Vec<(&str, Ask)> {
        walked
            .questions
            .iter()
            .map(|question| {
                let changed = question.rules.first().map(|rule| rule.claim.as_str());
                let claim = question.claim.as_deref().or(changed);
                (claim.unwrap_or_default(), question.ask)
            })
            .collect()
    }

    /// A claim whose only intent is done waits unplanned; one whose only
    /// intent is done but that held before, one with no intent, and one
    /// whose intents are done and in progress are each asked of.
    #[test]
    fn claims_of_done_slipped_and_intentless_work() {
        use IntentState::{Done, InProgress};
        let claims = vec![
            claim("a-done-claim@000000000001", false, &[Done]),
            claim("a-slipped-claim@000000000002", true, &[Done]),
            claim("an-intentless-claim@000000000003", false, &[]),
            claim("a-claim-of-two@000000000004", false, &[Done, InProgress]),
        ];
        let walked = walk(&brief(claims, Vec::new()), &Standing::default(), 0, &[]);
        assert_eq!(
            asked(&walked),
            [
                ("a-slipped-claim@000000000002", Ask::Place),
                ("an-intentless-claim@000000000003", Ask::Place),
                ("a-claim-of-two@000000000004", Ask::Place),
            ]
        );
        let numbers: Vec<u32> = walked.questions.iter().map(|q| q.question).collect();
        assert_eq!(numbers, [1, 2, 3]);
        assert_eq!(
            walked.unplanned,
            [Unplanned {
                repository: ROLLWAY.to_owned(),
                claim: "a-done-claim@000000000001".to_owned(),
                why: "its intents are all done or canceled".to_owned(),
            }]
        );
    }

    /// A planned claim that a queued unit names at its version asks
    /// nothing, nor one that a waiting proposal's unit adds.
    #[test]
    fn a_claim_that_a_queued_unit_names() {
        let claims = vec![claim(SIGNS, false, &[])];
        let standing = plan(vec![unit(
            0xc1,
            "approve-signs",
            &[SIGNS],
            UnitState::Queued,
        )]);
        let walked = walk(&brief(claims.clone(), Vec::new()), &standing, 4, &[]);
        assert_eq!(walked.questions, []);
        assert_eq!(walked.point, 4);

        let mut waiting = Standing::default();
        let added = unit(0xc2, "sign-each-act", &[SIGNS], UnitState::Queued);
        waiting.proposals.push(Proposal {
            proposal: id(0xa1),
            repositories: vec![ROLLWAY.to_owned()],
            bolts: Vec::new(),
            units: vec![ProposedUnit {
                does: Does::Add,
                id: added.id,
                repository: added.repository,
                bolt: None,
                name: added.name,
                kind: added.kind,
                words: added.words,
                points: added.points,
                claims: added.claims,
                waits: Vec::new(),
            }],
            no_work: Vec::new(),
            milestones: Default::default(),
            left_out: Vec::new(),
            member_signed: false,
            withdrawn: None,
            changes: Vec::new(),
            state: ProposalState::Waiting,
            parts: Vec::new(),
            answers: Vec::new(),
            must_read: 0,
            settled: Vec::new(),
            yeses: Vec::new(),
            last_no: 0,
            found: None,
        });
        assert_eq!(
            walk(&brief(claims, Vec::new()), &waiting, 1, &[]).questions,
            []
        );
    }

    /// A planned claim that no unit names, in a repository of one open bolt
    /// with one queued unit: one question, which gives the claim, its
    /// words, the bolt's name and goal, the unit's line and the kinds.
    #[test]
    fn a_claim_with_no_unit() {
        let other = "members-sign-an-answer@1a2b3c4d5e6f";
        let standing = plan(vec![unit(
            0xc1,
            "approve-signs",
            &[other],
            UnitState::Queued,
        )]);
        let walked = walk(
            &brief(vec![claim(SIGNS, false, &[])], Vec::new()),
            &standing,
            0,
            &[],
        );
        assert_eq!(
            walked.questions,
            [Question {
                question: 1,
                repository: ROLLWAY.to_owned(),
                ask: Ask::Place,
                claim: Some(SIGNS.to_owned()),
                statement: Some("The words of members-sign-every-act.".to_owned()),
                rules: Vec::new(),
                unit: None,
                bolts: vec![BoltLine {
                    name: "a-member-signs".to_owned(),
                    goal: "A member signs each answer.".to_owned(),
                }],
                units: vec![UnitLine {
                    name: "approve-signs".to_owned(),
                    bolt: Some("a-member-signs".to_owned()),
                    kind: "change".to_owned(),
                    claims: vec![other.to_owned()],
                    begun: false,
                }],
                kinds: vec!["change".to_owned(), "chore".to_owned()],
                left_out: Vec::new(),
                back: Vec::new(),
                crosses: None,
                begun: false,
                launch: None,
                amended: Vec::new(),
                amended_before: Vec::new(),
            }]
        );
    }

    /// A queued unit, a started unit and one that came back that each name an
    /// older version of a planned claim, in a repository that no proposal
    /// waits on: one question of the queued unit, which gives it whole with
    /// the version that it names, and the other two in flight.
    #[test]
    fn a_queued_unit_and_a_started_unit_on_an_older_version() {
        let standing = plan(vec![
            unit(0xc1, "approve-signs", &[SIGNS_BEFORE], UnitState::Queued),
            unit(0xc2, "answer-signs", &[SIGNS_BEFORE], UnitState::Started),
            unit(0xc3, "drop-signs", &[SIGNS_BEFORE], UnitState::CameBack),
        ]);
        let walked = walk(
            &brief(vec![claim(SIGNS, false, &[])], Vec::new()),
            &standing,
            0,
            &[],
        );
        assert_eq!(asked(&walked), [(SIGNS, Ask::Version)]);
        let question = &walked.questions[0];
        assert_eq!(question.rules, [changed_rule(SIGNS_BEFORE, SIGNS)]);
        assert_eq!(
            question.unit,
            Some(WholeUnit {
                name: "approve-signs".to_owned(),
                bolt: Some("a-member-signs".to_owned()),
                kind: "change".to_owned(),
                words: "The words of approve-signs.".to_owned(),
                points: 3,
                claims: vec![SIGNS_BEFORE.to_owned()],
                waits: Vec::new(),
            })
        );
        let in_flight = ["answer-signs", "drop-signs"].map(|unit| InFlight {
            repository: ROLLWAY.to_owned(),
            unit: unit.to_owned(),
            names: SIGNS_BEFORE.to_owned(),
            claim: SIGNS.to_owned(),
        });
        assert_eq!(walked.in_flight, in_flight);
    }

    /// The rule `claim` of the brief, which a unit names as `names`.
    fn changed_rule(names: &str, claim: &str) -> ChangedRule {
        ChangedRule {
            names: names.to_owned(),
            claim: claim.to_owned(),
            statement: format!("The words of {}.", record_name(claim)),
            differs: Vec::new(),
        }
    }

    /// A queued unit with three rules that changed: one that is planned, one
    /// that another unit covers and one of no intent in progress. Its answer
    /// moves it to all three, so its one question gives all three, and not the
    /// rule that did not change.
    #[test]
    fn a_unit_with_several_changed_rules() {
        const TRUSTS_BEFORE: &str = "a-drive-trusts-its-acts@0b0b0b0b0b0b";
        const KEEPS: &str = "a-store-keeps-each-act@0c0c0c0c0c0c";
        const KEEPS_BEFORE: &str = "a-store-keeps-each-act@0d0d0d0d0d0d";
        const SAME: &str = "a-key-is-used@111111111111";
        let of_unit = [KEEPS_BEFORE, SAME, TRUSTS_BEFORE, SIGNS_BEFORE];
        let standing = plan(vec![
            unit(0xc1, "approve-signs", &of_unit, UnitState::Queued),
            unit(0xc2, "trust-each-act", &[TRUSTS], UnitState::Queued),
        ]);
        let claims = vec![
            claim(TRUSTS, false, &[]),
            claim(SIGNS, false, &[]),
            claim(KEEPS, false, &[IntentState::Done]),
            claim(SAME, false, &[]),
        ];
        let walked = walk(&brief(claims, Vec::new()), &standing, 0, &[]);
        assert_eq!(walked.questions.len(), 1, "{:?}", walked.questions);
        assert_eq!(
            walked.questions[0].rules,
            [
                changed_rule(TRUSTS_BEFORE, TRUSTS),
                changed_rule(SIGNS_BEFORE, SIGNS),
                changed_rule(KEEPS_BEFORE, KEEPS),
            ]
        );
    }

    /// A waiting proposal whose member A part, whose one unit adds a unit
    /// that makes hold a claim of the brief, is sent back with notes: the
    /// walk asks where the claim's unit goes, giving A, the unit's name and
    /// the notes as the store's rows of the parts' answers hold them.
    #[test]
    fn the_walk_asks_again_with_the_notes() {
        let ada = "mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40";
        let notes = "Make it a unit of the parser's bolt.";
        let (proposal, bolt) = (id(0xa1), id(0xb9));
        let added = unit(0xc9, "sign-each-act", &[SIGNS], UnitState::Queued);
        let mut standing = plan(Vec::new());
        standing.proposals.push(Proposal {
            proposal: proposal.clone(),
            repositories: vec![ROLLWAY.to_owned()],
            bolts: vec![ProposedBolt {
                bolt: bolt.clone(),
                repository: ROLLWAY.to_owned(),
                name: "acts-are-signed".to_owned(),
                goal: "Each act is signed.".to_owned(),
                new: true,
            }],
            units: vec![ProposedUnit {
                does: Does::Add,
                id: added.id.clone(),
                repository: added.repository,
                bolt: Some(bolt.clone()),
                name: added.name,
                kind: added.kind,
                words: added.words,
                points: added.points,
                claims: added.claims,
                waits: Vec::new(),
            }],
            no_work: Vec::new(),
            milestones: Default::default(),
            left_out: Vec::new(),
            member_signed: false,
            withdrawn: None,
            changes: Vec::new(),
            state: ProposalState::Waiting,
            parts: vec![PartsSet {
                change: 0,
                parts: vec![Part {
                    owner: Some(ada.to_owned()),
                    intents: Vec::new(),
                    bolts: vec![bolt],
                    units: vec![added.id],
                }],
            }],
            answers: vec![PartAnswer {
                owner: Some(ada.to_owned()),
                answer: Answer::SentBack,
                changes: 0,
                part_hash: String::new(),
            }],
            must_read: 3,
            settled: Vec::new(),
            yeses: Vec::new(),
            last_no: 0,
            found: None,
        });
        let part_hash = rollway_rules::signed::part_hash(&standing, &proposal, Some(ada));
        standing.proposals[0].answers[0].part_hash = part_hash.unwrap();
        let answers = [PartAnswerColumns {
            proposal,
            number: 3,
            owner: Some(ada.to_owned()),
            answer: "sent-back".to_owned(),
            changes: 0,
            notes: Some(notes.to_owned()),
            signature: None,
            at: None,
            by: None,
        }];
        let claims = vec![claim(SIGNS, false, &[])];
        let walked = walk(&brief(claims.clone(), Vec::new()), &standing, 5, &answers);
        assert_eq!(asked(&walked), [(SIGNS, Ask::Place)]);
        assert_eq!(
            walked.questions[0].back,
            [Back {
                owner: Some(ada.to_owned()),
                by: None,
                units: vec!["sign-each-act".to_owned()],
                notes: notes.to_owned(),
            }]
        );

        standing.proposals[0].answers[0].answer = Answer::Approved;
        let walked = walk(&brief(claims, Vec::new()), &standing, 5, &answers);
        assert_eq!(walked.questions, []);
    }

    /// Two intents in progress, the second with an elaboration of another name
    /// waiting, and one that is only proposed: the walk gives a next elaboration
    /// for each of the first two, with its subject and its kind.
    #[test]
    fn an_elaboration_of_another_name_holds_none_back() {
        let due = |intent: &str, state, kind: &str, subject: &str| DueIntent {
            intent: intent.to_owned(),
            state,
            kind: kind.to_owned(),
            subject: subject.to_owned(),
        };
        let in_progress = IntentState::InProgress;
        let signs = "members-sign-every-act@5e6f7a8b9c0d";
        let welcome = "a-reader-feels-welcome@5e6f7a8b9c0d";
        let intents = vec![
            due(TRUSTS, in_progress, "research", "How a drive trusts an act"),
            due(
                signs,
                in_progress,
                "elaboration",
                "Which acts a member signs",
            ),
            due(
                welcome,
                IntentState::Proposed,
                "research",
                "What greets a reader",
            ),
        ];
        let mut standing = Standing::default();
        standing.elaborations.push(Elaboration {
            elaboration: id(0xd1),
            subject: "Who signs what".to_owned(),
            intents: vec![
                "a-reader-feels-welcome@5e6f7a8b9c0d".to_owned(),
                "members-sign-every-act@0a1b2c3d4e5f".to_owned(),
            ],
            kind: "elaboration".to_owned(),
            based_on: Vec::new(),
            state: ElaborationState::Waiting,
            last_event: 1,
            yes: None,
            launch: None,
            ended: None,
            host: None,
            signals: Vec::new(),
        });
        let walked = walk(&brief(Vec::new(), intents), &standing, 0, &[]);
        let given = |subject: &str, intent: &str, kind: &str| DueElaboration {
            subject: subject.to_owned(),
            intents: vec![intent.to_owned()],
            kind: kind.to_owned(),
        };
        assert_eq!(
            walked.elaborations,
            [
                given("How a drive trusts an act", TRUSTS, "research"),
                given("Which acts a member signs", signs, "elaboration"),
            ]
        );
    }
}

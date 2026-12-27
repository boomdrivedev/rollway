//! What a planning run of version 3 finds before a session starts: each due
//! rule sorted as new or changed, the whole plan of each due repository,
//! the bolts that a due rule touches, and which stage runs next. Code
//! decides all that code can
//! (code-finds-a-cheap-model-answers-and-a-larger-model-takes-what-clashes;
//! a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets).

use std::collections::{BTreeMap, BTreeSet};

use rollway_brief::Brief;
use rollway_rules::{Standing, UnitState};
use serde::{Deserialize, Serialize};

use super::open::{BoltStands, OpenPlan, OpenUnit, UnitStands};
use super::paths::shares;
use super::walk::{self, record_name, Ask, DueElaboration, Questions, Unplanned};
use crate::boom::Whole;
use crate::store::tables::PartAnswerColumns;

/// What the find gives, which `found.json` holds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Found {
    /// The drive whose plan was read.
    pub drive: String,
    /// How many events of the store's log it read.
    pub point: u64,
    /// Each due rule.
    pub due: Vec<Due>,
    /// Each open bolt that a due rule touches.
    pub marked: Vec<Marked>,
    /// The paths that the branch of each bolt in progress has changed.
    pub changed: Vec<Changed>,
    pub elaborations: Vec<DueElaboration>,
    pub unplanned: Vec<Unplanned>,
}

/// A due rule of one repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Due {
    pub repository: String,
    /// The rule by the brief's version.
    pub rule: String,
    pub is: Is,
    /// The pieces that name it at another version.
    pub on: Vec<On>,
}

/// Whether a due rule is new to the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Is {
    New,
    Changed,
}

/// A piece that names a due rule at another version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct On {
    pub piece: String,
    /// Its bolt by name, or none.
    pub bolt: Option<String>,
    /// The rule at the version that it names.
    pub names: String,
    pub started: bool,
}

/// An open bolt that a due rule touches, with why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Marked {
    pub repository: String,
    pub bolt: String,
    pub why: Vec<String>,
}

/// The paths that a bolt's branch has changed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Changed {
    pub repository: String,
    pub bolt: String,
    pub paths: Vec<String>,
}

/// Which stage runs after the find.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// A rule is new: the session that cuts the work.
    Work,
    /// Changed work alone, a packet for each: the small model.
    Answer,
    /// Changed work that a packet can't answer: the session that plans.
    Plan,
    /// Nothing for a model.
    Propose,
}

impl Next {
    /// The exit that takes the run there.
    pub fn exit(self) -> u8 {
        match self {
            Next::Work => 0,
            Next::Answer => 5,
            Next::Plan => 6,
            Next::Propose => 7,
        }
    }

    pub fn words(self) -> &'static str {
        match self {
            Next::Work => "new work is due: a session cuts it next",
            Next::Answer => "changed work alone is due: a small model answers its packets next",
            Next::Plan => "changed work is due that a packet can't answer: a session plans it next",
            Next::Propose => "nothing is due for a model",
        }
    }
}

/// What Boom gives of a claim, by its version.
pub type Read = BTreeMap<String, Whole>;

/// Each due rule of `brief` over `plans`, the plan of each due repository in
/// the brief's order, with the rules that are not planned.
pub fn due(brief: &Brief, plans: &[OpenPlan]) -> (Vec<Due>, Vec<Unplanned>) {
    let (mut due, mut unplanned) = (Vec::new(), Vec::new());
    for (repository, plan) in brief.repositories.iter().zip(plans) {
        for claim in &repository.claims {
            if let Some(why) = walk::unplanned(claim) {
                unplanned.push(Unplanned {
                    repository: repository.repository.clone(),
                    claim: claim.claim.clone(),
                    why: why.to_owned(),
                });
                continue;
            }
            let covering = || plan.units.iter().filter(|held| held.covers());
            if covering().any(|held| held.unit.claims.contains(&claim.claim)) {
                continue;
            }
            let on: Vec<On> = covering()
                .filter_map(|held| {
                    let mut claims = held.unit.claims.iter();
                    let names = claims.find(|cited| same_rule(cited, &claim.claim))?;
                    let bolt = held.unit.bolt.as_ref();
                    Some(On {
                        piece: held.unit.name.clone(),
                        bolt: bolt.map(|bolt| plan.bolt_name(bolt)),
                        names: names.clone(),
                        started: held.stands == UnitStands::Started,
                    })
                })
                .collect();
            due.push(Due {
                repository: repository.repository.clone(),
                rule: claim.claim.clone(),
                is: if on.is_empty() { Is::New } else { Is::Changed },
                on,
            });
        }
    }
    (due, unplanned)
}

/// Whether two citations name one rule, at whatever version.
pub fn same_rule(one: &str, other: &str) -> bool {
    record_name(one) == record_name(other)
}

/// The packets of the changed rules: the walk's questions of what becomes
/// of a queued piece, numbered from 1, and no other.
pub fn packets(
    brief: &Brief,
    standing: &Standing,
    point: u64,
    answers: &[PartAnswerColumns],
) -> Questions {
    let mut walked = walk::walk(brief, standing, point, answers);
    walked
        .questions
        .retain(|question| question.ask == Ask::Version);
    for (at, question) in walked.questions.iter_mut().enumerate() {
        question.question = u32::try_from(at + 1).unwrap_or(u32::MAX);
    }
    walked
}

/// Which stage runs next, for `due`, with `read`, what Boom gives of each
/// due rule. A packet is for a queued piece of the plan alone, and for a
/// rule that stays in one repository and in one context.
pub fn next(due: &[Due], plans: &[OpenPlan], read: &Read) -> Next {
    if due.is_empty() {
        return Next::Propose;
    }
    if due.iter().any(|due| due.is == Is::New) {
        return Next::Work;
    }
    let is_a_packet = |one: &Due| {
        let plan = plans.iter().find(|plan| plan.repository == one.repository);
        let has_queued = plan.is_some_and(|plan| {
            let is_queued = |held: &OpenUnit| {
                held.stands == UnitStands::Queued && held.unit.state == UnitState::Queued
            };
            let mut named = one.on.iter().filter_map(|on| plan.unit_named(&on.piece));
            plan.proposal.is_none() && named.all(is_queued)
        });
        let elsewhere = due
            .iter()
            .any(|other| other.repository != one.repository && same_rule(&other.rule, &one.rule));
        let contexts = read.get(&one.rule).map_or(0, |held| held.contexts.len());
        has_queued && !elsewhere && contexts < 2
    };
    if due.iter().all(is_a_packet) {
        Next::Answer
    } else {
        Next::Plan
    }
}

/// The open bolts of `plans` that a rule of `due` touches, each with why.
/// `read` is what Boom gives of each due rule, of each rule of an open
/// piece and of each context, and `changed` the paths of each bolt's
/// branch. Only a context owns paths in Boom, so a rule touches a path by
/// its contexts, or by naming the path.
pub fn marked(due: &[Due], plans: &[OpenPlan], read: &Read, changed: &[Changed]) -> Vec<Marked> {
    let mut marked = Vec::new();
    for plan in plans {
        let due: Vec<&Due> = due
            .iter()
            .filter(|due| due.repository == plan.repository)
            .collect();
        for bolt in &plan.bolts {
            let mut why: Vec<String> = Vec::new();
            let mut say = |words: String| {
                if !why.contains(&words) {
                    why.push(words);
                }
            };
            let paths = changed
                .iter()
                .find(|each| each.repository == plan.repository && each.bolt == bolt.name)
                .map_or(&[][..], |each| &each.paths);
            for due in &due {
                let name = record_name(&due.rule);
                let whole = read.get(&due.rule);
                for held in plan.units_of(&bolt.id) {
                    for cited in &held.unit.claims {
                        if same_rule(cited, &due.rule) {
                            say(format!("its piece {} names {cited}", held.unit.name));
                            continue;
                        }
                        let Some(of_piece) = read.get(cited) else {
                            continue;
                        };
                        if of_piece.rests_on(name) {
                            say(format!(
                                "its piece {} makes {cited} hold, which rests on {name}",
                                held.unit.name
                            ));
                        }
                        let own = of_piece.context_names();
                        let shared = whole.map(|whole| whole.context_names());
                        for context in shared.unwrap_or_default() {
                            if own.contains(&context) {
                                say(format!("it shares the context {context} with {name}"));
                            }
                        }
                    }
                }
                let Some(whole) = whole else {
                    continue;
                };
                let owned: Vec<&str> = whole
                    .context_names()
                    .iter()
                    .flat_map(|context| {
                        let mut read = read.iter();
                        read.find(|(cited, _)| record_name(cited) == *context)
                    })
                    .flat_map(|(_, context)| &context.paths)
                    .filter_map(|glob| glob.split_once(':').map(|(_, pattern)| pattern))
                    .collect();
                let body = whole.body.as_deref().unwrap_or_default();
                for path in paths {
                    let is_named = whole.statement.contains(path) || body.contains(path);
                    if is_named || owned.iter().any(|pattern| shares(pattern, path)) {
                        say(format!("its branch changed {path}, which {name} binds"));
                    }
                }
            }
            if !why.is_empty() {
                marked.push(Marked {
                    repository: plan.repository.clone(),
                    bolt: bolt.name.clone(),
                    why,
                });
            }
        }
    }
    marked
}

/// Each bolt of `plan` whose branch can hold work already.
pub fn begun(plan: &OpenPlan) -> impl Iterator<Item = &str> {
    let begun = |stands| matches!(stands, BoltStands::InProgress | BoltStands::MergeAskedFor);
    let bolts = plan.bolts.iter().filter(move |bolt| begun(bolt.stands));
    bolts.map(|bolt| bolt.name.as_str())
}

/// Each version of a claim that a session is given or that a mark reads:
/// the due rules, each version of one that a piece names, whole or the run
/// stops; and each other rule of an open piece, which only marks.
pub fn cited(due: &[Due], plans: &[OpenPlan]) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut needed: BTreeSet<String> = BTreeSet::new();
    for one in due {
        needed.insert(one.rule.clone());
        needed.extend(one.on.iter().map(|on| on.names.clone()));
    }
    let of_pieces = plans
        .iter()
        .flat_map(|plan| plan.units.iter())
        .flat_map(|held| held.unit.claims.iter().cloned())
        .filter(|cited| !needed.contains(cited))
        .collect();
    (needed, of_pieces)
}

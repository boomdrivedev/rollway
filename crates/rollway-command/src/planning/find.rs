//! What a planning run of version 3 finds before a model starts: each due
//! rule sorted as new or changed, the packets of the changed ones, the
//! bolts that a due rule touches, and which stage runs next. New work goes
//! to one reasoning session, and changed work to a small model's packets.
//! Code decides all that code can
//! (code-finds-a-cheap-model-answers-and-a-larger-model-takes-what-clashes;
//! a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets).

use std::collections::{BTreeMap, BTreeSet};

use rollway_brief::Brief;
use rollway_rules::waiting::Until;
use rollway_rules::Standing;
use serde::{Deserialize, Serialize};

use super::kinds::Runs;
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
    /// Each unit on another version of a due rule that no packet asks of.
    pub held: Vec<Held>,
    pub elaborations: Vec<DueElaboration>,
    pub unplanned: Vec<Unplanned>,
    /// The kinds of the brief that can run in each repository whose due
    /// rules a model plans.
    #[serde(default)]
    pub kinds: Vec<Runs>,
}

impl Found {
    /// The kinds that can run in `repository`, or none where the find asked
    /// for none there.
    pub fn runs(&self, repository: &str) -> Option<&Runs> {
        self.kinds.iter().find(|one| one.repository == repository)
    }
}

/// A due rule of one repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Due {
    pub repository: String,
    /// The rule by the brief's version.
    pub rule: String,
    pub is: Is,
    /// The units that name it at another version, and those that name it in a
    /// part that was sent back.
    pub on: Vec<On>,
}

/// Whether a due rule is new to the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Is {
    New,
    Changed,
}

/// A unit that names a due rule at another version, or in a part that was sent
/// back.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct On {
    pub unit: String,
    /// Its bolt by name, or none.
    pub bolt: Option<String>,
    /// The rule at the version that it names in the plan.
    pub names: String,
    pub started: bool,
}

/// A unit that stays on another version of a due rule in this run, with
/// why no packet asks of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Held {
    pub repository: String,
    pub rule: String,
    pub unit: String,
    pub why: String,
    /// What the rule waits for, as `waiting` says it before a run starts; none
    /// in a file of an older Rollway.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<Until>,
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
    /// New work alone: the session that plans it.
    Plan,
    /// Changed work alone: the small model that answers its packets.
    Answer,
    /// Both: the small model, and then the session.
    Both,
    /// Nothing for a model.
    Propose,
}

impl Next {
    /// Which stage runs for `due` and `packets`.
    pub fn of(due: &[Due], packets: &Questions) -> Next {
        let is_new = due.iter().any(|due| due.is == Is::New);
        match (is_new, packets.questions.is_empty()) {
            (true, true) => Next::Plan,
            (false, false) => Next::Answer,
            (true, false) => Next::Both,
            (false, true) => Next::Propose,
        }
    }

    /// The exit that takes the run there.
    pub fn exit(self) -> u8 {
        match self {
            Next::Plan => 0,
            Next::Answer => 5,
            Next::Both => 6,
            Next::Propose => 7,
        }
    }

    pub fn words(self) -> &'static str {
        match self {
            Next::Plan => "new work is due: a session plans it next",
            Next::Answer => "planned work changed: a small model answers its packets next",
            Next::Both => {
                "planned work changed and new work is due: a small model answers the packets next, then a session plans the new work"
            }
            Next::Propose => "nothing is due for a model",
        }
    }
}

/// What Boom gives of a claim, by its version.
pub type Read = BTreeMap<String, Whole>;

/// Each due rule of `brief` over `plans`, the plan of each due repository in
/// the brief's order, with the rules that are not planned.
///
/// A unit that the waiting proposal touches counts as the proposal leaves it
/// and as the plan holds it, since either can stand once the proposal has
/// ended. One that a part sent back changes, moves or drops counts as the plan
/// holds it alone, and the run says what becomes of it, so a rule that it
/// names is changed also at the version that is due.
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
            let covering = || {
                let units = plan.units.iter().chain(&plan.until_then);
                units.filter(|held| held.covers())
            };
            let is_named = |held: &OpenUnit| held.unit.claims.contains(&claim.claim);
            // A unit of a part sent back is asked of, whatever else covers the
            // rule.
            let is_asked_here = |held: &OpenUnit| {
                plan.again.contains(&held.unit.id)
                    && walk::asked_at(&repository.claims, &held.unit) == Some(claim.claim.as_str())
            };
            let is_covered = covering().any(|held| is_named(held) && !is_asked_here(held));
            let begun = |id: &str| {
                covering().any(|held| held.unit.id == id && held.stands == UnitStands::Started)
            };
            let mut seen: BTreeSet<&str> = BTreeSet::new();
            let mut on: Vec<On> = Vec::new();
            for held in covering() {
                let mut claims = held.unit.claims.iter();
                let Some(names) = claims.find(|cited| same_rule(cited, &claim.claim)) else {
                    continue;
                };
                if is_covered && !is_asked_here(held) || !seen.insert(&held.unit.id) {
                    continue;
                }
                let bolt = held.unit.bolt.as_ref();
                on.push(On {
                    unit: held.unit.name.clone(),
                    bolt: bolt.map(|bolt| plan.bolt_name(bolt)),
                    names: names.clone(),
                    started: begun(&held.unit.id),
                });
            }
            if is_covered && on.is_empty() {
                continue;
            }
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
/// of a queued unit, those of one bolt together, numbered from 1, and no
/// other. Beside them stands each sent-back part whose units they ask of,
/// whole and once. [`compare`] then gives them what Boom says of their rules.
pub fn packets(
    brief: &Brief,
    standing: &Standing,
    point: u64,
    answers: &[PartAnswerColumns],
) -> Questions {
    let mut walked = walk::walk(brief, standing, point, answers);
    let questions = &mut walked.questions;
    questions.retain(|question| question.ask == Ask::Version);
    let order = |repository: &str| {
        let mut all = brief.repositories.iter();
        all.position(|one| one.repository == repository)
    };
    questions.sort_by_cached_key(|question| {
        let bolt = question.unit.as_ref().and_then(|unit| unit.bolt.clone());
        (order(&question.repository), bolt)
    });
    for (at, question) in questions.iter_mut().enumerate() {
        question.question = u32::try_from(at + 1).unwrap_or(u32::MAX);
    }
    let mut asked: Vec<&str> = Vec::new();
    for question in questions.iter_mut() {
        if !std::mem::take(&mut question.back).is_empty() {
            asked.push(&question.repository);
        }
    }
    let waiting = standing.proposals.iter().filter(|proposal| {
        proposal.waits() && asked.iter().any(|repository| proposal.covers(repository))
    });
    let parts = waiting.flat_map(|one| walk::sent_back(standing, &one.proposal, answers));
    walked.sent_back = parts
        .filter(|part| !part.touched.is_empty())
        .map(|part| part.whole)
        .collect();
    walked
}

/// Gives each rule of each question of `packets` the lines that differ between
/// the version that the unit was planned on and the brief's, as `read` holds
/// them, and each question why a change of it crosses a context's edge, where
/// one does.
pub fn compare(packets: &mut Questions, due: &[Due], read: &Read) {
    let text = |cited: &str| {
        read.get(cited).map_or_else(String::new, |whole| {
            let body = whole.body.as_deref().unwrap_or_default();
            format!("{}\n\n{}", whole.statement.trim(), body.trim())
        })
    };
    for question in &mut packets.questions {
        for rule in &mut question.rules {
            rule.differs = differing(&text(&rule.names), &text(&rule.claim));
        }
        let of = &question.repository;
        let rules = question.rules.iter();
        let whys: Vec<String> = rules
            .filter_map(|rule| crosses(of, &rule.claim, due, read))
            .collect();
        question.crosses = (!whys.is_empty()).then(|| whys.join("; "));
    }
}

/// Each due repository whose rules a model plans, in the order of `due`: one
/// with a new rule, or with a question of `packets`.
pub fn planned_in<'a>(due: &'a [Due], packets: &Questions) -> Vec<&'a str> {
    let mut named: Vec<&str> = Vec::new();
    for due in due {
        let repository = due.repository.as_str();
        let mut questions = packets.questions.iter();
        let mut is_asked = || questions.any(|question| question.repository == repository);
        if !named.contains(&repository) && (due.is == Is::New || is_asked()) {
            named.push(repository);
        }
    }
    named
}

/// Gives each question of `packets` the kinds that can run in its
/// repository, and those that are left out.
pub fn narrow(packets: &mut Questions, kinds: &[Runs]) {
    for question in &mut packets.questions {
        let mut all = kinds.iter();
        if let Some(runs) = all.find(|one| one.repository == question.repository) {
            question.kinds.clone_from(&runs.kinds);
            question.left_out.clone_from(&runs.left_out);
        }
    }
}

/// Why the change of `rule` under a unit of `repository` crosses a context's
/// edge, or none: it binds two contexts or more, or it changed under units of
/// another repository too.
fn crosses(repository: &str, rule: &str, due: &[Due], read: &Read) -> Option<String> {
    let name = record_name(rule);
    let whole = read.get(rule);
    let contexts = whole.map_or_else(Vec::new, |whole| whole.context_names());
    if contexts.len() > 1 {
        return Some(format!("{name} binds the contexts {}", contexts.join(", ")));
    }
    let mut due = due.iter();
    let other = due.find(|one| {
        one.is == Is::Changed && one.repository != repository && same_rule(&one.rule, rule)
    })?;
    Some(format!("units of {} name {name} too", other.repository))
}

/// Each unit on another version of a rule of `due` that no question of
/// `packets` asks of, with why.
pub fn held(due: &[Due], packets: &Questions) -> Vec<Held> {
    let asked = |repository: &str, unit: &str| {
        packets.questions.iter().any(|question| {
            let asked = question.unit.as_ref();
            question.repository == repository && asked.is_some_and(|asked| asked.name == unit)
        })
    };
    let mut held = Vec::new();
    for due in due {
        for on in &due.on {
            if asked(&due.repository, &on.unit) {
                continue;
            }
            let (stays, until) = if on.started {
                ("has started", Until::AStartedUnitHasEnded)
            } else {
                (
                    "is in a repository whose proposal needs approval",
                    Until::AWaitingProposalHasEnded,
                )
            };
            held.push(Held {
                repository: due.repository.clone(),
                rule: due.rule.clone(),
                unit: on.unit.clone(),
                why: format!("the unit {} {stays}, so it stays on {}", on.unit, on.names),
                until: Some(until),
            });
        }
    }
    held
}

/// The repositories of which `brief` holds every due rule and the run planned
/// each, with the entry of Boom's store that the brief was read after, or none
/// where there is no such repository. `due` and `unplanned` are the brief's
/// rules as [`due`] sorts them, and `walked` what the run asked.
///
/// A repository is left out where the run leaves a rule of it for later: one
/// with no intent in progress, or one whose unit stays on another version.
/// The rule would else wait for no plan again. A rule that is later and that
/// the brief does not name is its caller's to know: the brief then gives no
/// entry.
pub fn planned_whole(
    brief: &Brief,
    due: &[Due],
    unplanned: &[Unplanned],
    walked: &Questions,
) -> Option<(u64, Vec<String>)> {
    let held = held(due, walked);
    let is_placed = |held: &Held| {
        let mut questions = walked.questions.iter();
        questions.any(|question| {
            question.ask == Ask::Place
                && question.repository == held.repository
                && question.claim.as_ref() == Some(&held.rule)
        })
    };
    let is_left = |repository: &str| {
        unplanned.iter().any(|one| one.repository == repository)
            || held
                .iter()
                .any(|one| one.repository == repository && !is_placed(one))
    };
    let whole = brief.repositories.iter();
    let whole = whole.filter(|one| one.boom_point.is_some() && !is_left(&one.repository));
    // A brief gives one point.
    let point = whole.clone().find_map(|one| one.boom_point)?;
    Some((point, whole.map(|one| one.repository.clone()).collect()))
}

/// The lines that `new` takes out of `old` and those that it adds, `- ` and
/// `+ ` before each, in their order.
pub fn differing(old: &str, new: &str) -> Vec<String> {
    let (old, new): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    // How many lines the longest common run from each pair on holds.
    let mut common = vec![vec![0usize; new.len() + 1]; old.len() + 1];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            common[i][j] = if old[i] == new[j] {
                common[i + 1][j + 1] + 1
            } else {
                common[i + 1][j].max(common[i][j + 1])
            };
        }
    }
    let (mut i, mut j, mut lines) = (0, 0, Vec::new());
    while i < old.len() || j < new.len() {
        if i < old.len() && j < new.len() && old[i] == new[j] {
            (i, j) = (i + 1, j + 1);
        } else if j == new.len() || i < old.len() && common[i + 1][j] >= common[i][j + 1] {
            lines.push(format!("- {}", old[i]));
            i += 1;
        } else {
            lines.push(format!("+ {}", new[j]));
            j += 1;
        }
    }
    lines
}

/// The open bolts of `plans` that a rule of `due` touches, each with why.
/// `read` is what Boom gives of each due rule, of each rule of an open
/// unit and of each context, and `changed` the paths of each bolt's
/// branch. Only a context owns paths in Boom, so a rule touches a path by
/// its contexts, or by naming the path. A unit on another version of a
/// changed rule is a packet's, and marks nothing.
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
                            if due.is == Is::New {
                                say(format!("its unit {} names {cited}", held.unit.name));
                            }
                            continue;
                        }
                        let Some(of_unit) = read.get(cited) else {
                            continue;
                        };
                        if of_unit.rests_on(name) {
                            say(format!(
                                "its unit {} makes {cited} hold, which rests on {name}",
                                held.unit.name
                            ));
                        }
                        let own = of_unit.context_names();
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
/// the due rules, each version of one that a unit names, and both versions of
/// each rule that a question of `packets` gives, whole or the run stops; and
/// each other rule of an open unit, which only marks.
pub fn cited(
    due: &[Due],
    plans: &[OpenPlan],
    packets: &Questions,
) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut needed: BTreeSet<String> = BTreeSet::new();
    for one in due {
        needed.insert(one.rule.clone());
        needed.extend(one.on.iter().map(|on| on.names.clone()));
    }
    for rule in packets.questions.iter().flat_map(|one| &one.rules) {
        needed.extend([rule.names.clone(), rule.claim.clone()]);
    }
    let of_units = plans
        .iter()
        .flat_map(|plan| plan.units.iter())
        .flat_map(|held| held.unit.claims.iter().cloned())
        .filter(|cited| !needed.contains(cited))
        .collect();
    (needed, of_units)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_that_differ() {
        let differ = differing("a\nb\nc", "a\nx\nc\nd");
        assert_eq!(differ, ["- b", "+ x", "+ d"]);
        assert!(differing("a\nb", "a\nb").is_empty());
    }
}

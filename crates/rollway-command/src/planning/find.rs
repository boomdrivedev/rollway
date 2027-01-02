//! What a planning run of version 3 finds before a model starts: each due
//! rule sorted as new or changed, the packets of the changed ones, the
//! bolts that a due rule touches, and which stage runs next. New work goes
//! to one reasoning session, and changed work to a small model's packets.
//! Code decides all that code can
//! (code-finds-a-cheap-model-answers-and-a-larger-model-takes-what-clashes;
//! a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets).

use std::collections::{BTreeMap, BTreeSet};

use rollway_brief::{Brief, Claim};
use rollway_rules::waiting::{self, Until};
use rollway_rules::{Newest, Standing, Unit, UnitState};
use serde::{Deserialize, Serialize};

use super::kinds::Runs;
use super::open::{BoltStands, OpenPlan, OpenUnit, UnitStands};
use super::paths::shares;
use super::reasons::Left;
use super::started::Started;
use super::walk::{
    self, record_name, AmendedBefore, Ask, ChangedRule, DueElaboration, Question, Questions,
    SentBack, Unplanned,
};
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
    /// The units that name it at another version, one entry for each version
    /// whose place it takes, and those that name it in a part that was sent back.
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
    /// The rule at the version that it names in the plan, or that a started one
    /// rests on, or the claim of another name that the rule superseded.
    pub names: String,
    /// Whether its work has begun: it has started, or it came back.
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

/// The claims of other names that each due rule superseded, each at its
/// version, by the rule's version.
pub type Supersedes = BTreeMap<String, Vec<String>>;

/// Each rule of `brief` of which Boom is asked what it superseded, over `plans`
/// as [`due`] takes them: a planned one of a repository where a unit in work
/// names a claim of another name, whatever else it or another unit names. That
/// claim can be the older one. Where a member asked, it is also one with no intent
/// in progress, since what it superseded says whether a unit waits for it, and the
/// run then plans it ([`walk::unplanned_in`]).
pub fn may_supersede<'a>(brief: &'a Brief, plans: &[OpenPlan]) -> BTreeSet<&'a str> {
    let mut rules = BTreeSet::new();
    for (repository, plan) in brief.repositories.iter().zip(plans) {
        let in_work = || {
            let units = plan.units.iter().chain(&plan.until_then);
            units.filter(|held| matches!(held.stands, UnitStands::Queued | UnitStands::Started))
        };
        let planned = repository.claims.iter();
        let is_planned =
            |claim: &&Claim| walk::unplanned_in(repository, &plan.awaited, claim).is_none();
        let planned = planned.filter(|claim| walk::is_asked(repository) || is_planned(claim));
        rules.extend(planned.map(|claim| claim.claim.as_str()).filter(|rule| {
            in_work().any(|held| waiting::can_be_superseded(rule, &held.unit.claims))
        }));
    }
    rules
}

/// Each claim of `claims`, those of one repository of the brief, with each
/// version in `cited`, those that a unit names, that is behind it by the rules'
/// one function ([`waiting::behind`]). So a claim is given once for each such
/// version. Where a version is behind two rules, the one of its own name has it,
/// else the first, since an amendment replaces a version once.
fn behind<'a>(
    claims: &'a [Claim],
    cited: &'a [String],
    supersedes: &Supersedes,
) -> Vec<(&'a Claim, &'a String)> {
    let mut each: Vec<(&Claim, &String)> = Vec::new();
    for claim in claims {
        let older = supersedes.get(&claim.claim).map_or(&[][..], Vec::as_slice);
        let behind = waiting::behind(&claim.claim, older, cited);
        each.extend(behind.into_iter().map(|names| (claim, names)));
    }
    // Those of a rule's own name come first.
    each.sort_by_key(|(claim, names)| !same_rule(&claim.claim, names));
    let mut taken = BTreeSet::new();
    each.retain(|(_, names)| taken.insert(*names));
    each
}

/// The rule of `brief` that took the place of each version that a queued unit of
/// `standing` names, where one did, `supersedes` giving what the rules superseded.
/// The brief gives the accepted versions, so nobody asks Boom for them. It has no
/// entry for another version, since a find judges no start.
pub fn newest(brief: &Brief, standing: &Standing, supersedes: &Supersedes) -> Vec<Newest> {
    let mut newest: Vec<Newest> = Vec::new();
    for repository in &brief.repositories {
        let units = standing.plan.units.iter();
        let queued = units.filter(|unit| {
            unit.state == UnitState::Queued && unit.repository == repository.repository
        });
        for (claim, names) in
            queued.flat_map(|unit| behind(&repository.claims, &unit.claims, supersedes))
        {
            if !newest.iter().any(|one| one.claim == *names) {
                newest.push(Newest {
                    claim: names.clone(),
                    in_force: Some(claim.claim.clone()),
                    deprecated: false,
                });
            }
        }
    }
    newest
}

/// The ids of the units of `standing` that have not started and that each need an
/// answer of their own where a rule of them changed, as [`due`] takes them: each
/// queued one, which waits for planning until then, and each that came back.
pub fn asked_of_each(standing: &Standing) -> BTreeSet<String> {
    let units = standing.plan.units.iter();
    let waits = |unit: &&Unit| matches!(unit.state, UnitState::Queued | UnitState::CameBack);
    units.filter(waits).map(|unit| unit.id.clone()).collect()
}

/// Each due rule of `brief` over `plans`, the plan of each due repository in
/// the brief's order, with the rules that are not planned. `plans` have each
/// unit of `started` as its attempt leaves it, and `supersedes` gives what the
/// rules superseded.
///
/// Each unit of `started` that rests on another version makes the rule changed,
/// whatever else covers it, since each needs its own answer. So does each of
/// `again`, by its id ([`asked_of_each`]): one that waits for planning before it
/// starts, and one that came back, which stays until a member answers for it.
///
/// A unit that the waiting proposal touches counts as the proposal leaves it
/// and as the plan holds it, since either can stand once the proposal has
/// ended. One that a part sent back changes, moves or drops counts as the plan
/// holds it alone, and the run says what becomes of it, so a rule that it
/// names is changed also at the version that is due.
pub fn due(
    brief: &Brief,
    plans: &[OpenPlan],
    (started, again): (&[Started], &BTreeSet<String>),
    supersedes: &Supersedes,
) -> (Vec<Due>, Vec<Unplanned>) {
    let has_started = |held: &OpenUnit| started.iter().any(|one| one.unit == held.unit.id);
    let (mut due, mut unplanned) = (Vec::new(), Vec::new());
    for (repository, plan) in brief.repositories.iter().zip(plans) {
        for claim in &repository.claims {
            if let Some(why) = walk::unplanned_in(repository, &plan.awaited, claim) {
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
                    && walk::asked_at(repository, &plan.awaited, &held.unit)
                        == Some(claim.claim.as_str())
            };
            let is_covered = covering().any(|held| is_named(held) && !is_asked_here(held));
            let begun = |id: &str| {
                covering().any(|held| held.unit.id == id && held.stands == UnitStands::Started)
            };
            let mut seen: BTreeSet<&str> = BTreeSet::new();
            let mut on: Vec<On> = Vec::new();
            for held in covering() {
                let is_asked_here = is_asked_here(held);
                // What a proposal makes of a started unit changes nothing of it.
                let is_started = has_started(held);
                if is_started && held.stands != UnitStands::Started {
                    continue;
                }
                let behind = behind(&repository.claims, &held.unit.claims, supersedes);
                let behind = behind.into_iter().filter(|(one, _)| *one == claim);
                let mut names: Vec<&String> = behind.map(|(_, names)| names).collect();
                if names.is_empty() && is_asked_here {
                    names.push(&claim.claim);
                }
                let is_own = is_asked_here || is_started || again.contains(&held.unit.id);
                if names.is_empty() || is_covered && !is_own || !seen.insert(&held.unit.id) {
                    continue;
                }
                let bolt = held.unit.bolt.as_ref();
                let bolt = bolt.map(|bolt| plan.bolt_name(bolt));
                on.extend(names.into_iter().map(|names| On {
                    unit: held.unit.name.clone(),
                    bolt: bolt.clone(),
                    names: names.clone(),
                    started: begun(&held.unit.id),
                }));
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

/// What the packets ask of.
pub struct Sorted<'a> {
    /// The due rules, as [`due`] sorts them.
    pub due: &'a [Due],
    pub started: &'a [Started],
    pub supersedes: &'a Supersedes,
}

/// The packets of the changed rules: the walk's questions of what becomes
/// of a queued unit, and one of each unit of `sorted` that the walk does not
/// ask of: a started one, one that waits for planning before it starts, and
/// one on a claim that a due rule superseded. Those
/// of one bolt are together, numbered from 1. Beside them stands each
/// sent-back part whose units they ask of, whole and once. `standing` has each
/// started unit as its attempt leaves it. [`compare`] then gives them what Boom
/// says of their rules.
pub fn packets(
    brief: &Brief,
    standing: &Standing,
    point: u64,
    answers: &[PartAnswerColumns],
    sorted: &Sorted<'_>,
) -> Questions {
    let mut walked = walk::walk(brief, standing, point, answers);
    let questions = &mut walked.questions;
    questions.retain(|question| question.ask == Ask::Version);
    for repository in &brief.repositories {
        ask_more(brief, standing, answers, sorted, repository, questions);
    }
    let order = |repository: &str| {
        let mut all = brief.repositories.iter();
        all.position(|one| one.repository == repository)
    };
    for question in questions.iter_mut() {
        question.amended_before = amended_before(standing, question);
    }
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

/// What the ended tries of the queued unit of `question` were amended to, by
/// `standing`, in their order: none for a question of any other unit.
fn amended_before(standing: &Standing, question: &Question) -> Vec<AmendedBefore> {
    let Some(named) = &question.unit else {
        return Vec::new();
    };
    let mut units = standing.plan.units.iter();
    let unit = units.find(|unit| {
        unit.repository == question.repository
            && unit.name == named.name
            && unit.state == UnitState::Queued
    });
    let amended = unit.map_or_else(Vec::new, |unit| standing.unanswered(unit));
    let before = amended.into_iter().map(|one| {
        let claims = one.amendment.claims.iter();
        AmendedBefore {
            claims: claims.map(|pair| pair.claim.clone()).collect(),
            words: one.amendment.words.clone(),
            change: one.amendment.change.clone(),
        }
    });
    before.collect()
}

/// Adds to `questions` those of the units of `repository` that the walk does
/// not ask of. A started unit is asked of whatever waits there, since its
/// amendment changes no plan, and a queued one as the walk asks: where no
/// proposal waits, or a part sent back touches the unit. One that came back is
/// never asked of, as a member answers first.
fn ask_more(
    brief: &Brief,
    standing: &Standing,
    answers: &[PartAnswerColumns],
    sorted: &Sorted<'_>,
    repository: &rollway_brief::Repository,
    questions: &mut Vec<Question>,
) {
    let name = repository.repository.as_str();
    let mut proposals = standing.proposals.iter();
    let waits = proposals.find(|proposal| proposal.waits() && proposal.covers(name));
    let backs: Vec<SentBack> = waits.map_or_else(Vec::new, |proposal| {
        walk::sent_back(standing, &proposal.proposal, answers)
    });
    let again = walk::stands_again(standing, &backs);
    let mut asked: BTreeSet<&str> = BTreeSet::new();
    let due = sorted.due.iter().filter(|due| due.repository == name);
    for on in due.flat_map(|due| &due.on) {
        let mut units = standing.plan.units.iter();
        let unit =
            units.find(|unit| unit.repository == name && unit.name == on.unit && unit.in_work());
        let Some(unit) = unit.filter(|unit| asked.insert(&unit.id)) else {
            continue;
        };
        let changed = behind(&repository.claims, &unit.claims, sorted.supersedes);
        let changed = changed.into_iter().map(|(claim, names)| ChangedRule {
            names: names.clone(),
            claim: claim.claim.clone(),
            statement: claim.statement.clone(),
            differs: Vec::new(),
        });
        let mut held = questions.iter_mut();
        let held = held.find(|question| {
            let of = question.unit.as_ref();
            question.repository == name && of.is_some_and(|of| of.name == unit.name)
        });
        if let Some(held) = held {
            held.rules = changed.collect();
            continue;
        }
        let mut started = sorted.started.iter();
        let begun = started.find(|one| one.unit == unit.id);
        let is_free = waits.is_none() || again.contains(&unit.id);
        if begun.is_none() && !(unit.state == UnitState::Queued && is_free) {
            continue;
        }
        let touches = |part: &&SentBack| part.touched.iter().any(|touched| touched.id == unit.id);
        let back = backs.iter().filter(touches).filter(|_| begun.is_none());
        questions.push(Question {
            question: 0,
            repository: name.to_owned(),
            ask: Ask::Version,
            claim: None,
            statement: None,
            rules: changed.collect(),
            unit: Some(walk::whole_unit(standing, unit)),
            bolts: match begun {
                Some(_) => Vec::new(),
                None => walk::bolts_into(standing, name),
            },
            units: walk::unit_lines(standing, name),
            kinds: brief.kinds.clone(),
            left_out: Vec::new(),
            back: back
                .map(|part| part.about(vec![unit.name.clone()]))
                .collect(),
            crosses: None,
            begun: begun.is_some(),
            launch: begun.map(|one| one.launch.clone()),
            amended: begun.map(|one| one.amended.clone()).unwrap_or_default(),
            amended_before: Vec::new(),
        });
    }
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
        let rules = walk::newer(&question.rules).into_iter();
        let whys: Vec<String> = rules
            .filter_map(|rule| crosses(of, rule, due, read))
            .collect();
        question.crosses = (!whys.is_empty()).then(|| whys.join("; "));
    }
}

/// Each due repository whose rules a model gives units, in the order of `due`:
/// one with a new rule, or with a question of `packets` about a unit that has
/// not started. No answer about a started unit names a kind.
pub fn planned_in<'a>(due: &'a [Due], packets: &Questions) -> Vec<&'a str> {
    let mut named: Vec<&str> = Vec::new();
    for due in due {
        let repository = due.repository.as_str();
        let mut questions = packets.questions.iter();
        let mut is_asked =
            || questions.any(|question| question.repository == repository && !question.begun);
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
/// `packets` asks of, with why. The packets of version 3 ask of each that has
/// started, so one whose work has begun came back.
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
                (
                    "came back and waits for a member's answer",
                    Until::AStartedUnitHasEnded,
                )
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
/// with no intent in progress, one whose unit stays on another version, or one
/// of `left`, whose started unit changed since the find.
/// The rule would else wait for no plan again. A rule that is later and that
/// the brief does not name is its caller's to know: the brief then gives no
/// entry.
pub fn planned_whole(
    brief: &Brief,
    due: &[Due],
    unplanned: &[Unplanned],
    walked: &Questions,
    left: &[Left],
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
            || left.iter().any(|one| one.repository == repository)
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
    use rollway_brief::Repository;
    use rollway_rules::act::WorkType;
    use rollway_rules::{
        launch_id, Does, Plan, Proposal, ProposalState, ProposedUnit, Unit, UnitState,
    };
    use serde_json::json;

    use super::*;
    use crate::commands::support::{id, AT, PLACE};
    use crate::events::v1::WorkAttemptAmended;
    use crate::planning::started::{resting, started};

    const ROLLWAY: &str = "boomdrivedev/rollway";
    const OLDEST: &str = "a-greeting-names-its-reader@000000000000";
    const OLDER: &str = "a-greeting-names-its-reader@111111111111";
    const NEWER: &str = "a-greeting-names-its-reader@222222222222";
    /// The claim that [`NEWER`] supersedes, where a case says so.
    const BEFORE: &str = "a-mail-names-its-reader@333333333333";
    /// Another claim that it supersedes.
    const BESIDE: &str = "a-letter-names-its-reader@666666666666";

    fn unit(n: u8, name: &str, claims: &[&str], state: UnitState) -> Unit {
        Unit {
            id: id(n),
            repository: ROLLWAY.to_owned(),
            bolt: None,
            name: name.to_owned(),
            kind: "change".to_owned(),
            words: format!("The words of {name}."),
            points: 3,
            claims: claims.iter().map(|&claim| claim.to_owned()).collect(),
            waits: Vec::new(),
            state,
            waits_set: 0,
            entered_event: 0,
        }
    }

    /// A plan of `units`, with a waiting proposal that adds one more where one
    /// waits.
    fn standing(units: Vec<Unit>, a_proposal_waits: bool) -> Standing {
        let mut standing = Standing {
            plan: Plan {
                units,
                ..Plan::default()
            },
            ..Standing::default()
        };
        let beside = unit(
            0xc9,
            "send",
            &["a-mail-goes-once@444444444444"],
            UnitState::Queued,
        );
        let proposal = Proposal {
            proposal: id(0xa1),
            repositories: vec![ROLLWAY.to_owned()],
            bolts: Vec::new(),
            units: vec![ProposedUnit {
                does: Does::Add,
                id: beside.id,
                repository: beside.repository,
                bolt: beside.bolt,
                name: beside.name,
                kind: beside.kind,
                words: beside.words,
                points: beside.points,
                claims: beside.claims,
                waits: beside.waits,
            }],
            no_work: Vec::new(),
            milestones: Default::default(),
            left_out: Vec::new(),
            member_signed: false,
            withdrawn: None,
            parts: Vec::new(),
            changes: Vec::new(),
            state: ProposalState::Waiting,
            answers: Vec::new(),
            must_read: 0,
            settled: Vec::new(),
            yeses: Vec::new(),
            last_no: 0,
            found: None,
        };
        standing
            .proposals
            .extend(a_proposal_waits.then_some(proposal));
        standing
    }

    /// The amendment of the first attempt of the unit `n` that puts `claim` in
    /// the place of each version of `replaces`.
    fn amended(n: u8, claim: &str, replaces: &[&str]) -> WorkAttemptAmended {
        let pairs = replaces.iter();
        let pairs = pairs.map(|replaces| json!({"claim": claim, "replaces": replaces}));
        let amended = json!({
            "unit": id(n), "host": null, "at": AT,
            "launch": launch_id("local", WorkType::Unit, &id(n), 1),
            "amendment": {
                "id": id(0x61), "follows": null, "made_by": PLACE,
                "claims": pairs.collect::<Vec<_>>(),
                "words": "The new words.", "change": "What to change.",
            },
        });
        serde_json::from_value(amended).unwrap()
    }

    /// A brief of [`NEWER`], due in `ROLLWAY`.
    fn brief() -> Brief {
        Brief {
            drive: "local".to_owned(),
            place: Some(PLACE.to_owned()),
            kinds: vec!["change".to_owned()],
            repositories: vec![Repository {
                repository: ROLLWAY.to_owned(),
                owner: None,
                reasons: Vec::new(),
                claims: vec![Claim {
                    claim: NEWER.to_owned(),
                    statement: "A greeting names its reader.".to_owned(),
                    held: false,
                    intents: Vec::new(),
                }],
                boom_point: None,
            }],
            intents: Vec::new(),
            refused_amendments: Vec::new(),
        }
    }

    /// What a find sorts and asks over `standing`, whose attempts have
    /// `amended`, where [`NEWER`] supersedes the claims `older`. Boom is asked of
    /// that only where [`may_supersede`] says so.
    fn found(
        standing: &Standing,
        amended: &[WorkAttemptAmended],
        older: &[&str],
    ) -> (Vec<Due>, Questions) {
        let brief = brief();
        let started = started(
            "local",
            (standing, &BTreeMap::new()),
            amended,
            &BTreeSet::new(),
        );
        let standing = resting(standing, &started);
        let plans = [OpenPlan::of(&standing, ROLLWAY, &[])];
        let older: Vec<String> = older.iter().map(|&older| older.to_owned()).collect();
        let asked = may_supersede(&brief, &plans).into_iter();
        let supersedes: Supersedes = asked.map(|rule| (rule.to_owned(), older.clone())).collect();
        let (due, unplanned) = due(&brief, &plans, (&started, &BTreeSet::new()), &supersedes);
        assert_eq!(unplanned, []);
        let sorted = Sorted {
            due: &due,
            started: &started,
            supersedes: &supersedes,
        };
        let packets = packets(&brief, &standing, 7, &[], &sorted);
        (due, packets)
    }

    /// A started unit behind a rule makes the rule changed, also beside a unit on
    /// the version that is due and by a claim that the rule supersedes; and only
    /// one that came back, or that waits for a proposal, stays. Each case has the
    /// units on the rule with each version that the rule takes the place of, which
    /// the unit's question gives too, those asked of, and until when each other one
    /// stays.
    #[test]
    fn how_a_started_unit_sorts_a_rule() {
        use UnitState::{CameBack, Queued, Started};
        type Held<'a> = Vec<(&'a str, Until)>;
        type Case<'a> = (
            &'a str,
            Vec<Unit>,
            bool,
            Vec<WorkAttemptAmended>,
            Option<Is>,
            Vec<(&'a str, &'a str)>,
            Vec<&'a str>,
            Held<'a>,
        );
        let one = |claim, state| unit(0xc1, "greet", &[claim], state);
        let beside = |claim| unit(0xc2, "greet-again", &[claim], Queued);
        let of = |claims: &[&str], state| unit(0xc1, "greet", claims, state);
        let older = || vec![("greet", OLDER)];
        let cases: Vec<Case<'_>> = vec![
            (
                "behind",
                vec![one(OLDER, Started)],
                false,
                vec![],
                Some(Is::Changed),
                older(),
                vec!["greet"],
                vec![],
            ),
            (
                "behind, beside one on the due version",
                vec![one(OLDER, Started), beside(NEWER)],
                false,
                vec![],
                Some(Is::Changed),
                older(),
                vec!["greet"],
                vec![],
            ),
            (
                "behind, where a proposal waits",
                vec![one(OLDER, Started), beside(OLDER)],
                true,
                vec![],
                Some(Is::Changed),
                vec![("greet", OLDER), ("greet-again", OLDER)],
                vec!["greet"],
                vec![("greet-again", Until::AWaitingProposalHasEnded)],
            ),
            (
                "on a claim that the rule supersedes",
                vec![one(BEFORE, Started), beside(BEFORE)],
                false,
                vec![],
                Some(Is::Changed),
                vec![("greet", BEFORE), ("greet-again", BEFORE)],
                vec!["greet", "greet-again"],
                vec![],
            ),
            (
                "on a claim that the rule supersedes, beside one on the due version",
                vec![one(BEFORE, Started), beside(NEWER)],
                false,
                vec![],
                Some(Is::Changed),
                vec![("greet", BEFORE)],
                vec!["greet"],
                vec![],
            ),
            (
                "came back",
                vec![one(OLDER, CameBack)],
                false,
                vec![],
                Some(Is::Changed),
                older(),
                vec![],
                vec![("greet", Until::AStartedUnitHasEnded)],
            ),
            (
                "on the due version",
                vec![one(NEWER, Started)],
                false,
                vec![],
                None,
                vec![],
                vec![],
                vec![],
            ),
            (
                "amended to the due version",
                vec![one(OLDER, Started)],
                false,
                vec![amended(0xc1, NEWER, &[OLDER])],
                None,
                vec![],
                vec![],
                vec![],
            ),
            (
                "amended to a version between",
                vec![one(OLDEST, Started)],
                false,
                vec![amended(0xc1, OLDER, &[OLDEST])],
                Some(Is::Changed),
                older(),
                vec!["greet"],
                vec![],
            ),
            (
                "on an older version and on a claim that the rule supersedes",
                vec![of(&[OLDER, BEFORE], Started)],
                false,
                vec![],
                Some(Is::Changed),
                vec![("greet", OLDER), ("greet", BEFORE)],
                vec!["greet"],
                vec![],
            ),
            (
                "amended from both to the due version",
                vec![of(&[OLDER, BEFORE], Started)],
                false,
                vec![amended(0xc1, NEWER, &[OLDER, BEFORE])],
                None,
                vec![],
                vec![],
                vec![],
            ),
            (
                "amended from the older version alone",
                vec![of(&[OLDER, BEFORE], Started)],
                false,
                vec![amended(0xc1, NEWER, &[OLDER])],
                Some(Is::Changed),
                vec![("greet", BEFORE)],
                vec!["greet"],
                vec![],
            ),
            (
                "on two claims that the rule supersedes",
                vec![of(&[BEFORE, BESIDE], Started)],
                false,
                vec![],
                Some(Is::Changed),
                vec![("greet", BEFORE), ("greet", BESIDE)],
                vec!["greet"],
                vec![],
            ),
            (
                "amended from two claims to the due version",
                vec![of(&[BEFORE, BESIDE], Started)],
                false,
                vec![amended(0xc1, NEWER, &[BEFORE, BESIDE])],
                None,
                vec![],
                vec![],
                vec![],
            ),
            (
                "queued on an older version and on a claim that the rule supersedes",
                vec![of(&[OLDER, BEFORE], Queued)],
                false,
                vec![],
                Some(Is::Changed),
                vec![("greet", OLDER), ("greet", BEFORE)],
                vec!["greet"],
                vec![],
            ),
            (
                "queued on the due version and on a claim that the rule supersedes",
                vec![of(&[NEWER, BEFORE], Queued)],
                false,
                vec![],
                None,
                vec![],
                vec![],
                vec![],
            ),
            (
                "on another rule",
                vec![one("a-key-is-used@555555555555", Started)],
                false,
                vec![],
                Some(Is::New),
                vec![],
                vec![],
                vec![],
            ),
        ];
        for (named, units, waits, amended, is, on, asked, stays) in cases {
            let (due, packets) = found(&standing(units, waits), &amended, &[BEFORE, BESIDE]);
            assert_eq!(due.first().map(|due| due.is), is, "{named}");
            let units = due.iter().flat_map(|due| &due.on);
            let units = units.map(|on| (on.unit.as_str(), on.names.as_str()));
            assert_eq!(units.collect::<Vec<_>>(), on, "{named}");
            let units = packets.questions.iter();
            let units = units.map(|question| question.unit.as_ref().unwrap().name.as_str());
            assert_eq!(units.collect::<Vec<_>>(), asked, "{named}");
            for question in &packets.questions {
                let unit = question.unit.as_ref().unwrap().name.as_str();
                let of_unit = on.iter().filter(|(on, _)| *on == unit);
                let of_unit: Vec<&str> = of_unit.map(|(_, names)| *names).collect();
                let rules = question.rules.iter();
                let rules: Vec<&str> = rules.map(|rule| rule.names.as_str()).collect();
                assert_eq!(rules, of_unit, "{named}");
            }
            let held = held(&due, &packets);
            let held = held.iter();
            let held = held.map(|held| (held.unit.as_str(), held.until.clone().unwrap()));
            assert_eq!(held.collect::<Vec<_>>(), stays, "{named}");
        }
    }

    /// The packet of a started unit has its launch, its amendments, and the
    /// versions and the words that it rests on, and no bolt to move it to. The
    /// packet of a queued unit has none of the new fields, so a file of an older
    /// Rollway reads; and the walk of the versions before asks of a started unit
    /// nothing.
    #[test]
    fn a_packet_of_a_started_unit() {
        let units = || {
            vec![
                unit(0xc1, "greet", &[OLDEST], UnitState::Started),
                unit(0xc2, "greet-again", &[OLDER], UnitState::Queued),
            ]
        };
        for waits in [false, true] {
            let standing = standing(units(), waits);
            let between = [amended(0xc1, OLDER, &[OLDEST])];
            let (_, packets) = found(&standing, &between, &[]);
            let asked = &packets.questions;
            assert_eq!(asked.len(), if waits { 1 } else { 2 }, "{asked:?}");
            let one = asked.iter().find(|question| question.begun).unwrap();
            assert_eq!(one.ask, Ask::Version);
            let launch = launch_id("local", WorkType::Unit, &id(0xc1), 1);
            assert_eq!(one.launch, Some(launch));
            assert_eq!(one.amended, [id(0x61)]);
            assert_eq!(one.bolts, []);
            assert_eq!(one.rules.len(), 1);
            assert_eq!(one.rules[0].names, OLDER);
            assert_eq!(one.rules[0].claim, NEWER);
            let of = one.unit.as_ref().unwrap();
            assert_eq!(of.words, "The new words.");
            assert_eq!(of.claims, [OLDER]);

            for queued in asked.iter().filter(|question| !question.begun) {
                let text = serde_json::to_value(queued).unwrap();
                for field in ["begun", "launch", "amended"] {
                    assert_eq!(text.get(field), None, "{field}");
                }
                let read: Question = serde_json::from_value(text).unwrap();
                assert_eq!(read, *queued);
            }

            let walked = walk::walk(&brief(), &standing, 7, &[]);
            let begun = walked.questions.iter().filter(|question| question.begun);
            assert_eq!(begun.count(), 0);
            assert_eq!(walked.in_flight.len(), 1);
            assert_eq!(walked.in_flight[0].names, OLDEST);
        }
    }

    #[test]
    fn the_lines_that_differ() {
        let differ = differing("a\nb\nc", "a\nx\nc\nd");
        assert_eq!(differ, ["- b", "+ x", "+ d"]);
        assert!(differing("a\nb", "a\nb").is_empty());
    }
}

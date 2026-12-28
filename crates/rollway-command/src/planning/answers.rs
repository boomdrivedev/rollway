//! The answers to a walk's questions: the small model's, each in the form
//! of its question's ask, and the larger model's settled answers, each in
//! place of its question's answer. Code checks them against the questions
//! and the plan, and gives the work that they ask for in each repository,
//! or every clash at once, each with its questions, so that the larger
//! model reads only those
//! (a-planning-runs-code-writes-each-act-and-a-clash-reaches-the-larger-model;
//! code-finds-a-cheap-model-answers-and-a-larger-model-takes-what-clashes).

use std::collections::{BTreeMap, BTreeSet};

use rollway_brief::Brief;
use rollway_rules::{with_missing, Standing, Unit, UnitState};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use super::change::over;
use super::commit::{path, ANSWERS, SETTLED};
use super::kinds::why_left_out;
use super::walk::{record_name, Ask, Question, Questions};

/// An answer to a question that asks where a claim's unit goes.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Place {
    #[serde(rename = "question")]
    _question: u32,
    unit: String,
    /// An open bolt of the repository with no goal, a new bolt with its
    /// goal, or none for a unit with no bolt.
    #[serde(deserialize_with = "present")]
    bolt: Option<String>,
    #[serde(deserialize_with = "present")]
    goal: Option<String>,
    kind: String,
    words: String,
    points: u32,
    waits: Vec<String>,
}

/// An answer to a question that asks what becomes of a queued unit on
/// another version, as it is written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GivenVersion {
    #[serde(rename = "question")]
    _question: u32,
    answer: String,
    #[serde(default)]
    words: Option<String>,
    #[serde(default)]
    units: Option<Vec<Part>>,
    #[serde(default)]
    why: Option<String>,
}

/// A part of a split unit, which goes in the unit's bolt.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Part {
    unit: String,
    kind: String,
    words: String,
    points: u32,
    waits: Vec<String>,
}

/// What becomes of a queued unit on another version.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Version {
    Keep,
    Amend(String),
    Split(Vec<Part>),
    /// With why the new version leaves the unit nothing to do; none in an
    /// answer of versions 1 and 2, whose prompts ask for none.
    Cancel(Option<String>),
}

/// The most characters that the reason of a cancel has.
const LONGEST_WHY: usize = 300;

/// One answer, read in the form of its question's ask.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Given {
    Place(Place),
    Version(Version),
}

/// Reads a field that may be null but must be there.
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    Option::deserialize(deserializer)
}

/// A file of answers, as its text gives it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    answers: Vec<Value>,
}

/// What clashes, with the questions whose answers it names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clash {
    pub clash: Kind,
    pub questions: Vec<u32>,
    /// The act that the rules or the store refused, by its event's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub act: Option<String>,
    /// The rule that refused it, as one kebab-case word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    pub words: String,
}

/// Each kind of clash.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// An answers file, or an answer, that is not of its question's form.
    Unreadable,
    /// A question with no answer.
    Unanswered,
    /// A question with two answers or more.
    AnsweredTwice,
    /// A unit that two answers give another bolt, kind, words, points or
    /// waits.
    UnitDiffers,
    /// A new bolt that two answers give two goals.
    BoltDiffers,
    /// A kind that the question does not give.
    KindUnknown,
    /// A bolt with no goal that names no open bolt, or a wait or a unit
    /// that names no unit.
    NameUnknown,
    /// A bolt or a wait that names one of another of the brief's
    /// repositories.
    OtherRepository,
    /// A unit's words, or the reason of a cancel, that are longer than the run
    /// takes.
    WordsTooLong,
    /// A change that crosses a context's edge, which the larger model
    /// answers.
    CrossesContext,
    /// An act that Rollway's rules, its schema or its store refuse.
    Refused,
}

impl Clash {
    /// A clash of `kind` over `questions`, in words.
    pub fn new(kind: Kind, questions: impl IntoIterator<Item = u32>, words: String) -> Clash {
        let questions: BTreeSet<u32> = questions.into_iter().collect();
        Clash {
            clash: kind,
            questions: questions.into_iter().collect(),
            act: None,
            rule: None,
            words,
        }
    }
}

/// Where a unit goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Placement {
    /// In no bolt.
    NoBolt,
    /// A new bolt of the repository, by its name.
    New(String),
    /// An open bolt of the plan, by its id.
    Open(String),
}

/// A unit that a wait names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wait {
    /// A new unit of the repository's answers, by its name.
    New(String),
    /// A queued or started unit of the plan, by its id.
    Plan(String),
}

/// A new bolt that the answers make, with its goal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewBolt {
    pub name: String,
    pub goal: String,
    pub questions: Vec<u32>,
}

/// A new unit that the answers make, from one answer or several, or from
/// a split unit's part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewUnit {
    pub name: String,
    pub placement: Placement,
    pub kind: String,
    pub words: String,
    pub points: u32,
    pub waits: Vec<Wait>,
    /// Each claim that it makes hold, by the brief's version.
    pub claims: Vec<String>,
    pub questions: Vec<u32>,
}

/// A queued unit that an answer keeps, amends, splits or cancels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Touched {
    /// The unit, by its id.
    pub unit: String,
    /// Its claims, each of the brief's claims at the brief's version.
    pub claims: Vec<String>,
    pub question: u32,
}

/// A unit that waits and that a session's plan names: new rules that it
/// makes hold too, and what it lacks. Nothing else of it changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    /// The unit, by its id.
    pub unit: String,
    /// Each new rule that it makes hold, by the brief's version.
    pub claims: Vec<String>,
    /// Each thing that its agent needs to know and nobody has said.
    pub missing: Vec<String>,
}

/// The work that the answers ask for in one due repository.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Work {
    pub repository: String,
    pub bolts: Vec<NewBolt>,
    pub units: Vec<NewUnit>,
    /// Each amended unit, with its new words, and each kept one, with its own.
    pub amended: Vec<(Touched, String)>,
    pub split: Vec<Touched>,
    /// Each cancelled unit, with why, or no words where the answer gives none.
    pub cancelled: Vec<(Touched, String)>,
    /// Each unit that a session's plan names; the answers to questions give
    /// none.
    pub named: Vec<Named>,
    /// Each due rule that needs no work, as a session's plan says.
    pub none: Vec<String>,
    /// What each unit that has started lacks, as a session's plan says, in
    /// the words of the proposal's reason.
    pub lacks: Vec<String>,
}

impl Work {
    /// Whether the answers ask for nothing in the repository.
    pub fn is_empty(&self) -> bool {
        self.bolts.is_empty()
            && self.units.is_empty()
            && self.amended.is_empty()
            && self.split.is_empty()
            && self.cancelled.is_empty()
            && self.named.is_empty()
    }

    /// Joins to this, a session's new work, `packets`, the work that the
    /// answers to the packets of the same repository ask for. A unit that
    /// both change is one amended unit with the claims of both, and one
    /// that a packet ends while the session names it clashes.
    fn join(&mut self, packets: Work, clashes: &mut Vec<Clash>) {
        self.units.extend(packets.units);
        self.amended.extend(packets.amended);
        let cancelled = packets.cancelled.iter().map(|(touched, _)| touched);
        for touched in packets.split.iter().chain(cancelled) {
            for named in self.named.iter().filter(|named| named.unit == touched.unit) {
                let says = if named.claims.is_empty() {
                    "lacks something".to_owned()
                } else {
                    format!("makes {} hold", named.claims.join(", "))
                };
                clashes.push(Clash::new(
                    Kind::NameUnknown,
                    [touched.question],
                    format!(
                        "the answer to question {} ends a unit that the plan of the new work says {says}: keep the unit or amend it",
                        touched.question,
                    ),
                ));
            }
        }
        self.split.extend(packets.split);
        self.cancelled.extend(packets.cancelled);
        for (touched, words) in &mut self.amended {
            self.named.retain(|named| {
                let is_one = named.unit == touched.unit;
                if is_one {
                    touched.claims.extend(named.claims.iter().cloned());
                    *words = with_missing(&named.missing, words);
                }
                !is_one
            });
        }
    }
}

/// The answers checked: the work in each due repository, in the brief's
/// order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Checked {
    pub work: Vec<Work>,
}

impl Checked {
    /// This, a session's new work, with `packets`, the work that the answers
    /// to the packets ask for, in one, or each clash of the two.
    pub fn with(mut self, packets: Checked) -> Result<Checked, Vec<Clash>> {
        let mut clashes = Vec::new();
        for work in packets.work {
            let mut held = self.work.iter_mut();
            match held.find(|held| held.repository == work.repository) {
                Some(held) => held.join(work, &mut clashes),
                None => self.work.push(work),
            }
        }
        if clashes.is_empty() {
            Ok(self)
        } else {
            Err(clashes)
        }
    }
}

/// A unit as the answers give it, before its bolt and waits are resolved.
struct Draft {
    name: String,
    /// Its bolt by name, as the answers give it.
    bolt: Option<String>,
    /// Where it goes where the answers fix it: a split unit's part.
    placement: Option<Placement>,
    kind: String,
    words: String,
    points: u32,
    waits: Vec<String>,
    claims: Vec<String>,
    questions: Vec<u32>,
}

/// A repository's answers, before their names are resolved.
#[derive(Default)]
struct Drafted {
    bolts: Vec<NewBolt>,
    units: Vec<Draft>,
    amended: Vec<(Touched, String)>,
    split: Vec<Touched>,
    cancelled: Vec<(Touched, String)>,
}

/// Reads `answers`, the text of the answers file or none where it is not
/// there, and `settled`, the text of the settled answers or none, each
/// settled answer in place of its question's answers, and checks them
/// against `walked`, the questions, `brief` and `standing`.
/// Words of a unit over `longest` characters clash, where it is given, and so
/// does a cancel with no reason.
pub fn checked(
    brief: &Brief,
    walked: &Questions,
    answers: Option<&str>,
    settled: Option<&str>,
    standing: &Standing,
    longest: Option<usize>,
) -> Result<Checked, Vec<Clash>> {
    let mut clashes = Vec::new();
    let every: Vec<u32> = walked.questions.iter().map(|q| q.question).collect();
    let questions: BTreeMap<u32, &Question> = walked
        .questions
        .iter()
        .map(|question| (question.question, question))
        .collect();

    let mut given: BTreeMap<u32, Vec<Given>> = BTreeMap::new();
    let mut unreadable: BTreeSet<u32> = BTreeSet::new();
    let file = path(ANSWERS);
    match answers {
        None => {
            unreadable.extend(&every);
            clashes.push(Clash::new(
                Kind::Unreadable,
                every.clone(),
                format!("{file} is not there: it holds an answer to each question"),
            ));
        }
        Some(text) => read_file(
            text,
            &file,
            &questions,
            &mut given,
            &mut unreadable,
            &mut clashes,
        ),
    }
    let mut is_settled: BTreeSet<u32> = BTreeSet::new();
    if let Some(text) = settled {
        let file = path(SETTLED);
        let mut settled: BTreeMap<u32, Vec<Given>> = BTreeMap::new();
        read_file(
            text,
            &file,
            &questions,
            &mut settled,
            &mut unreadable,
            &mut clashes,
        );
        for (question, answers) in settled {
            is_settled.insert(question);
            given.insert(question, answers);
        }
    }
    for question in &walked.questions {
        let number = question.question;
        if let Some(why) = question
            .crosses
            .as_ref()
            .filter(|_| !is_settled.contains(&number))
        {
            clashes.push(Clash::new(
                Kind::CrossesContext,
                [number],
                format!(
                    "the change of {} in question {number} crosses a context's edge: {why}",
                    question.claim
                ),
            ));
        }
    }

    let mut one: BTreeMap<u32, &Given> = BTreeMap::new();
    for question in &every {
        match given.get(question).map(Vec::as_slice) {
            Some([answer]) => {
                one.insert(*question, answer);
            }
            Some([]) | None => {
                if !unreadable.contains(question) {
                    clashes.push(Clash::new(
                        Kind::Unanswered,
                        [*question],
                        format!("question {question} has no answer"),
                    ));
                }
            }
            Some(several) => clashes.push(Clash::new(
                Kind::AnsweredTwice,
                [*question],
                format!("question {question} has {} answers", several.len()),
            )),
        }
    }

    for (number, answer) in &one {
        let words: Vec<&String> = match answer {
            Given::Place(place) => vec![&place.words],
            Given::Version(Version::Amend(words)) => vec![words],
            Given::Version(Version::Split(parts)) => parts.iter().map(|part| &part.words).collect(),
            Given::Version(Version::Keep | Version::Cancel(_)) => Vec::new(),
        };
        if let (Given::Version(Version::Cancel(why)), Some(_)) = (answer, longest) {
            clashes.extend(why_clashes(*number, why.as_deref()));
        }
        for words in words {
            let Some((longest, count)) =
                longest.and_then(|longest| Some((longest, over(words, longest)?)))
            else {
                continue;
            };
            clashes.push(Clash::new(
                Kind::WordsTooLong,
                [*number],
                format!(
                    "the answer to question {number} gives a unit words of {count} characters: they are at most {longest}"
                ),
            ));
        }
    }

    let mut drafted: BTreeMap<&str, Drafted> = BTreeMap::new();
    for repository in &brief.repositories {
        let name = repository.repository.as_str();
        let mut work = Drafted::default();
        for question in walked.questions.iter().filter(|q| q.repository == name) {
            let Some(answer) = one.get(&question.question) else {
                continue;
            };
            draft(brief, standing, question, answer, &mut work, &mut clashes);
        }
        drafted.insert(name, work);
    }

    let mut checked = Checked::default();
    for repository in &brief.repositories {
        let name = repository.repository.as_str();
        let Some(work) = drafted.get(name) else {
            continue;
        };
        checked
            .work
            .push(resolved(standing, name, work, &drafted, &mut clashes));
    }
    if clashes.is_empty() {
        Ok(checked)
    } else {
        Err(clashes)
    }
}

/// The clash of `why`, the reason of the cancel that answers `question`, or
/// none: it is one line of at most [`LONGEST_WHY`] characters.
fn why_clashes(question: u32, why: Option<&str>) -> Option<Clash> {
    let why = why.unwrap_or_default().trim();
    let count = why.chars().count();
    if why.is_empty() || why.contains('\n') {
        return Some(Clash::new(
            Kind::Unreadable,
            [question],
            format!(
                "the answer to question {question} cancels a unit with no reason: say in `why`, in one sentence, what in the rule's new version leaves the unit nothing to do"
            ),
        ));
    }
    (count > LONGEST_WHY).then(|| {
        Clash::new(
            Kind::WordsTooLong,
            [question],
            format!(
                "the answer to question {question} gives a cancel a reason of {count} characters: it is at most {LONGEST_WHY}"
            ),
        )
    })
}

/// Reads the answers file `file`, whose text is `text`, into `given` by
/// question, each answer that does not read a clash, and its question
/// into `unreadable`.
fn read_file(
    text: &str,
    file: &str,
    questions: &BTreeMap<u32, &Question>,
    given: &mut BTreeMap<u32, Vec<Given>>,
    unreadable: &mut BTreeSet<u32>,
    clashes: &mut Vec<Clash>,
) {
    let read: File = match serde_json::from_str(text) {
        Ok(read) => read,
        Err(error) => {
            unreadable.extend(questions.keys());
            clashes.push(Clash::new(
                Kind::Unreadable,
                questions.keys().copied(),
                format!("{file} does not read: {error}"),
            ));
            return;
        }
    };
    for (at, answer) in read.answers.into_iter().enumerate() {
        let number = answer
            .get("question")
            .and_then(Value::as_u64)
            .and_then(|number| u32::try_from(number).ok());
        let Some(number) = number else {
            clashes.push(Clash::new(
                Kind::Unreadable,
                [],
                format!(
                    "answer {} of {file} names no question by its number",
                    at + 1
                ),
            ));
            continue;
        };
        let Some(question) = questions.get(&number) else {
            clashes.push(Clash::new(
                Kind::Unreadable,
                [],
                format!(
                    "answer {} of {file} answers question {number}, which the walk did not ask",
                    at + 1
                ),
            ));
            continue;
        };
        match read_answer(question.ask, answer) {
            Ok(read) => given.entry(number).or_default().push(read),
            Err(why) => {
                unreadable.insert(number);
                clashes.push(Clash::new(
                    Kind::Unreadable,
                    [number],
                    format!("the answer to question {number} in {file} does not read: {why}"),
                ));
            }
        }
    }
}

/// The answer `answer` read in the form of the ask `ask`, or why not.
fn read_answer(ask: Ask, answer: Value) -> Result<Given, String> {
    match ask {
        Ask::Place => {
            let place: Place = serde_json::from_value(answer).map_err(|e| e.to_string())?;
            if place.bolt.is_none() && place.goal.is_some() {
                return Err("a unit with no bolt has no goal".to_owned());
            }
            Ok(Given::Place(place))
        }
        Ask::Version => {
            let given: GivenVersion = serde_json::from_value(answer).map_err(|e| e.to_string())?;
            if given.why.is_some() && given.answer != "cancel" {
                return Err("only a cancel gives why".to_owned());
            }
            let version = match (given.answer.as_str(), given.words, given.units) {
                ("keep", None, None) => Version::Keep,
                ("cancel", None, None) => Version::Cancel(given.why),
                ("amend", Some(words), None) => Version::Amend(words),
                ("split", None, Some(units)) if !units.is_empty() => Version::Split(units),
                ("keep" | "cancel", _, _) => {
                    return Err(format!("{} gives no words and no units", given.answer));
                }
                ("amend", _, _) => {
                    return Err("amend gives the unit's new words alone".to_owned());
                }
                ("split", _, _) => {
                    return Err("split gives its units, one or more, alone".to_owned())
                }
                (other, _, _) => {
                    return Err(format!(
                        "the answer {other:?} is none of keep, amend, split and cancel"
                    ));
                }
            };
            Ok(Given::Version(version))
        }
    }
}

/// Each claim of `claims` that names a claim of `repository` of the brief,
/// moved to the brief's version, and every other as it is.
fn moved(brief: &Brief, repository: &str, claims: &[String]) -> Vec<String> {
    let briefed: Vec<&String> = brief
        .repositories
        .iter()
        .filter(|given| given.repository == repository)
        .flat_map(|given| given.claims.iter().map(|claim| &claim.claim))
        .collect();
    let mut moved: Vec<String> = Vec::new();
    for claim in claims {
        let to = briefed
            .iter()
            .find(|briefed| record_name(briefed) == record_name(claim))
            .map_or_else(|| claim.clone(), |briefed| (*briefed).clone());
        if !moved.contains(&to) {
            moved.push(to);
        }
    }
    moved
}

/// The queued unit of `repository` named `name`.
fn queued<'a>(standing: &'a Standing, repository: &str, name: &str) -> Option<&'a Unit> {
    standing.plan.units.iter().find(|unit| {
        unit.state == UnitState::Queued && unit.repository == repository && unit.name == name
    })
}

/// Takes the one answer `answer` to `question` into `work`.
fn draft(
    brief: &Brief,
    standing: &Standing,
    question: &Question,
    answer: &Given,
    work: &mut Drafted,
    clashes: &mut Vec<Clash>,
) {
    let number = question.question;
    let repository = question.repository.as_str();
    let known_kind = |kind: &str, unit: &str, clashes: &mut Vec<Clash>| {
        let known = question.kinds.iter().any(|named| named == kind);
        if !known {
            let why = why_left_out(&question.left_out, kind).map_or_else(
                || "which the brief does not name: it names".to_owned(),
                |why| format!("and {why}; the kinds are"),
            );
            clashes.push(Clash::new(
                Kind::KindUnknown,
                [number],
                format!(
                    "the answer to question {number} gives the unit {unit} of {repository} the kind {kind:?}, {why} {}",
                    question.kinds.join(", ")
                ),
            ));
        }
        known
    };
    match answer {
        Given::Place(place) => {
            if !known_kind(&place.kind, &place.unit, clashes) {
                return;
            }
            if let (Some(bolt), Some(goal)) = (&place.bolt, &place.goal) {
                match work.bolts.iter_mut().find(|made| made.name == *bolt) {
                    Some(made) if made.goal != *goal => clashes.push(Clash::new(
                        Kind::BoltDiffers,
                        made.questions.iter().copied().chain([number]),
                        format!(
                            "the answers to questions {} and {number} give the new bolt {bolt} of {repository} two goals: {:?} and {goal:?}",
                            listed(&made.questions),
                            made.goal
                        ),
                    )),
                    Some(made) => made.questions.push(number),
                    None => work.bolts.push(NewBolt {
                        name: bolt.clone(),
                        goal: goal.clone(),
                        questions: vec![number],
                    }),
                }
            }
            add(
                work,
                Draft {
                    name: place.unit.clone(),
                    bolt: place.bolt.clone(),
                    placement: None,
                    kind: place.kind.clone(),
                    words: place.words.clone(),
                    points: place.points,
                    waits: sorted(&place.waits),
                    claims: vec![question.claim.clone()],
                    questions: vec![number],
                },
                repository,
                clashes,
            );
        }
        Given::Version(version) => {
            let named = question.unit.as_ref().map_or("", |unit| unit.name.as_str());
            let Some(unit) = queued(standing, repository, named) else {
                clashes.push(Clash::new(
                    Kind::NameUnknown,
                    [number],
                    format!(
                        "question {number} asks of the unit {named} of {repository}, which is no queued unit of {repository} now"
                    ),
                ));
                return;
            };
            let touched = Touched {
                unit: unit.id.clone(),
                claims: moved(brief, repository, &unit.claims),
                question: number,
            };
            match version {
                // A yes too many: it goes through the proposal until Rollway has
                // an act that amends a queued unit by itself (UnitAmended,
                // version 6), which asks for no card
                // (a-changed-claim-reaches-work-in-flight-as-an-amendment).
                Version::Keep => work.amended.push((touched, unit.words.clone())),
                Version::Amend(words) => work.amended.push((touched, words.clone())),
                Version::Cancel(why) => {
                    let why = why.as_deref().unwrap_or_default().trim();
                    work.cancelled.push((touched, why.to_owned()));
                }
                Version::Split(parts) => {
                    let placement = match &unit.bolt {
                        None => Placement::NoBolt,
                        Some(bolt) => Placement::Open(bolt.clone()),
                    };
                    let bolt = unit.bolt.as_ref().map(|bolt| {
                        standing
                            .plan
                            .bolt(bolt)
                            .map_or_else(|| bolt.clone(), |open| open.name.clone())
                    });
                    for part in parts {
                        if !known_kind(&part.kind, &part.unit, clashes) {
                            continue;
                        }
                        add(
                            work,
                            Draft {
                                name: part.unit.clone(),
                                bolt: bolt.clone(),
                                placement: Some(placement.clone()),
                                kind: part.kind.clone(),
                                words: part.words.clone(),
                                points: part.points,
                                waits: sorted(&part.waits),
                                claims: touched.claims.clone(),
                                questions: vec![number],
                            },
                            repository,
                            clashes,
                        );
                    }
                    work.split.push(touched);
                }
            }
        }
    }
}

/// `waits`, sorted, each once.
fn sorted(waits: &[String]) -> Vec<String> {
    let set: BTreeSet<&String> = waits.iter().collect();
    set.into_iter().cloned().collect()
}

/// `questions` in words.
fn listed(questions: &[u32]) -> String {
    let words: Vec<String> = questions.iter().map(u32::to_string).collect();
    words.join(", ")
}

/// Adds `unit` to `work`: a unit that several answers name is one unit
/// that makes each of their claims hold, where they give it one form.
fn add(work: &mut Drafted, unit: Draft, repository: &str, clashes: &mut Vec<Clash>) {
    let Some(made) = work.units.iter_mut().find(|made| made.name == unit.name) else {
        work.units.push(unit);
        return;
    };
    let differs = [
        (
            "bolt",
            made.bolt != unit.bolt,
            format!("{:?} and {:?}", made.bolt, unit.bolt),
        ),
        (
            "kind",
            made.kind != unit.kind,
            format!("{:?} and {:?}", made.kind, unit.kind),
        ),
        (
            "words",
            made.words != unit.words,
            format!("{:?} and {:?}", made.words, unit.words),
        ),
        (
            "points",
            made.points != unit.points,
            format!("{} and {}", made.points, unit.points),
        ),
        (
            "waits",
            made.waits != unit.waits,
            format!("{:?} and {:?}", made.waits, unit.waits),
        ),
    ];
    if let Some((field, _, values)) = differs.iter().find(|(_, differs, _)| *differs) {
        clashes.push(Clash::new(
            Kind::UnitDiffers,
            made.questions.iter().chain(&unit.questions).copied(),
            format!(
                "the answers to questions {} and {} give the unit {} of {repository} two {field}: {values}",
                listed(&made.questions),
                listed(&unit.questions),
                unit.name
            ),
        ));
        return;
    }
    for claim in unit.claims {
        if !made.claims.contains(&claim) {
            made.claims.push(claim);
        }
    }
    made.questions.extend(unit.questions);
}

/// The other repository of the brief than `repository` that holds an open
/// bolt, or a new bolt of its answers, named `name`.
fn bolt_elsewhere<'a>(
    standing: &Standing,
    repository: &str,
    name: &str,
    drafted: &'a BTreeMap<&str, Drafted>,
) -> Option<&'a str> {
    drafted.iter().find_map(|(other, work)| {
        let holds =
            *other != repository
                && (work.bolts.iter().any(|bolt| bolt.name == name)
                    || standing.plan.bolts.iter().any(|bolt| {
                        bolt.is_open() && bolt.repository == *other && bolt.name == name
                    }));
        holds.then_some(*other)
    })
}

/// The other repository of the brief than `repository` that holds a unit
/// in work, or a new unit of its answers, named `name`.
fn unit_elsewhere<'a>(
    standing: &Standing,
    repository: &str,
    name: &str,
    drafted: &'a BTreeMap<&str, Drafted>,
) -> Option<&'a str> {
    drafted.iter().find_map(|(other, work)| {
        let holds =
            *other != repository
                && (work.units.iter().any(|unit| unit.name == name)
                    || standing.plan.units.iter().any(|unit| {
                        unit.in_work() && unit.repository == *other && unit.name == name
                    }));
        holds.then_some(*other)
    })
}

/// The work of `repository` whose answers `work` gives, each bolt and wait
/// resolved by its name, each that names nothing of the repository a
/// clash.
fn resolved(
    standing: &Standing,
    repository: &str,
    work: &Drafted,
    drafted: &BTreeMap<&str, Drafted>,
    clashes: &mut Vec<Clash>,
) -> Work {
    let mut units = Vec::new();
    for unit in &work.units {
        let questions = listed(&unit.questions);
        let placement = match (&unit.placement, &unit.bolt) {
            (Some(placement), _) => Some(placement.clone()),
            (None, None) => Some(Placement::NoBolt),
            (None, Some(bolt)) => {
                if work.bolts.iter().any(|made| made.name == *bolt) {
                    Some(Placement::New(bolt.clone()))
                } else if let Some(open) = standing.plan.bolts.iter().find(|open| {
                    open.is_open() && open.repository == repository && open.name == *bolt
                }) {
                    Some(Placement::Open(open.bolt.clone()))
                } else if let Some(other) = bolt_elsewhere(standing, repository, bolt, drafted) {
                    clashes.push(Clash::new(
                        Kind::OtherRepository,
                        unit.questions.iter().copied(),
                        format!(
                            "the answer to question {questions} puts the unit {} of {repository} in the bolt {bolt}, which is a bolt of {other}",
                            unit.name
                        ),
                    ));
                    None
                } else {
                    clashes.push(Clash::new(
                        Kind::NameUnknown,
                        unit.questions.iter().copied(),
                        format!(
                            "the answer to question {questions} puts the unit {} of {repository} in the bolt {bolt}, with no goal, which is no open bolt of {repository} and no new bolt of its answers",
                            unit.name
                        ),
                    ));
                    None
                }
            }
        };
        let mut waits = Vec::new();
        for wait in &unit.waits {
            if work.units.iter().any(|made| made.name == *wait) {
                waits.push(Wait::New(wait.clone()));
            } else if let Some(held) =
                standing.plan.units.iter().find(|held| {
                    held.in_work() && held.repository == repository && held.name == *wait
                })
            {
                waits.push(Wait::Plan(held.id.clone()));
            } else if let Some(other) = unit_elsewhere(standing, repository, wait, drafted) {
                clashes.push(Clash::new(
                    Kind::OtherRepository,
                    unit.questions.iter().copied(),
                    format!(
                        "the unit {} of {repository}, of question {questions}, waits for {wait}, which is a unit of {other}",
                        unit.name
                    ),
                ));
            } else {
                clashes.push(Clash::new(
                    Kind::NameUnknown,
                    unit.questions.iter().copied(),
                    format!(
                        "the unit {} of {repository}, of question {questions}, waits for {wait}, which is no unit of {repository}'s answers and no queued or started unit of {repository}",
                        unit.name
                    ),
                ));
            }
        }
        if let Some(placement) = placement {
            units.push(NewUnit {
                name: unit.name.clone(),
                placement,
                kind: unit.kind.clone(),
                words: unit.words.clone(),
                points: unit.points,
                waits,
                claims: unit.claims.clone(),
                questions: unit.questions.clone(),
            });
        }
    }
    Work {
        repository: repository.to_owned(),
        bolts: work.bolts.clone(),
        units,
        amended: work.amended.clone(),
        split: work.split.clone(),
        cancelled: work.cancelled.clone(),
        named: Vec::new(),
        none: Vec::new(),
        lacks: Vec::new(),
    }
}

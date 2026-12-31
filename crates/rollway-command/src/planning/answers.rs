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
use rollway_rules::secret::first_in_json;
use rollway_rules::{with_missing, Standing, Unit, UnitState};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use super::answered::Answered;
use super::change::{is_name, over};
use super::commit::{path, ANSWERS, SETTLED};
use super::kinds::why_left_out;
use super::open::{BoltStands, OpenPlan};
use super::walk::{record_name, Ask, BackPart, ChangedRule, Question, Questions};
use crate::sheet::{words_over, BOLT_WORDS};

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

/// An answer to a question that asks what becomes of a unit on another
/// version, as it is written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GivenVersion {
    #[serde(rename = "question")]
    _question: u32,
    answer: String,
    #[serde(default)]
    words: Option<String>,
    /// For a unit that has started, what its agent is to change.
    #[serde(default)]
    change: Option<String>,
    #[serde(default)]
    units: Option<Vec<Part>>,
    #[serde(default)]
    why: Option<String>,
    /// The bolt that a move puts the unit into, by its name.
    #[serde(default)]
    bolt: Option<String>,
    /// The goal of that bolt, where the move makes it.
    #[serde(default)]
    goal: Option<String>,
    /// Each unit that the note of the unit's part asks to move and whose work
    /// has begun, by its name.
    #[serde(default)]
    begun: Vec<String>,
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

/// What becomes of a unit on another version.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Version {
    Keep,
    Amend {
        words: String,
        /// For a unit that has started, what its agent is to change; none in an
        /// answer of `rollway/plan@8`, whose prompt asks for none.
        change: Option<String>,
    },
    Split(Vec<Part>),
    /// With why the new version leaves the unit nothing to do; none in an
    /// answer of versions 1 and 2, whose prompts ask for none.
    Cancel(Option<String>),
    Move(Move),
}

/// A queued unit's move to another bolt of its repository.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Move {
    /// An open bolt with no goal, or a new bolt with its goal.
    bolt: String,
    goal: Option<String>,
    /// The unit's new words, or none where they stay.
    words: Option<String>,
    /// What asks for the move: the note, or the goals of the two bolts.
    why: Option<String>,
}

/// The most characters that the reason of a cancel or of a move has.
const LONGEST_WHY: usize = 300;

/// One answer, read in the form of its question's ask.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Given {
    Place(Place),
    Version {
        version: Version,
        /// Each begun unit that the note asks to move, by its name.
        begun: Vec<String>,
    },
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
    /// Each question of the stage that a person answered.
    #[serde(default)]
    answered: Vec<Answered>,
}

/// What a person answered the stages that answer packets: what `settled`, the
/// text of the settled answers, says where it is there, and else what
/// `answers` says. A file that does not read gives none, and clashes by itself.
pub fn answered(answers: Option<&str>, settled: Option<&str>) -> Vec<Answered> {
    let text = settled.or(answers).unwrap_or_default();
    serde_json::from_str::<File>(text).map_or_else(|_| Vec::new(), |file| file.answered)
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
    /// A unit's words, the reason of a cancel or of a move, or a new bolt's
    /// name, that are longer than the run takes.
    WordsTooLong,
    /// A change that crosses a context's edge, which the larger model
    /// answers.
    CrossesContext,
    /// A split, a cancel or a move of a unit that has started, on which a
    /// member decides.
    UnitStarted,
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

/// A queued unit that an answer keeps, amends, moves, splits or cancels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Touched {
    /// The unit, by its id.
    pub unit: String,
    /// Its claims, each of the brief's claims at the brief's version.
    pub claims: Vec<String>,
    pub question: u32,
}

/// A started unit that an answer keeps or amends. The plan holds it as it did,
/// and its agent gets an amendment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToAmend {
    /// The unit, by its id.
    pub unit: String,
    pub name: String,
    /// The launch of the attempt that the question asked of.
    pub launch: String,
    /// Each changed rule, with the version that the unit rests on.
    pub rules: Vec<ChangedRule>,
    /// Its new words, or none where the answer keeps it.
    pub words: Option<String>,
    /// What its agent is to change, where the answer says it.
    pub change: Option<String>,
    pub question: u32,
}

/// A queued unit that an answer puts into another bolt. It is among the
/// amended ones too, with its claims and its words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    /// The unit, by its id.
    pub unit: String,
    pub to: Placement,
    pub why: String,
    pub question: u32,
}

/// A unit that a note asks to move and that stays, since its work has begun.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Begun {
    /// The unit, by its name.
    pub unit: String,
    /// Each member who sent the part back, where that is known.
    pub by: Vec<String>,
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
    /// Each started unit that is kept or amended, for which no proposal is.
    pub to_amend: Vec<ToAmend>,
    /// Where each amended or kept unit goes that leaves its bolt.
    pub moved: Vec<Moved>,
    /// Each unit that a note asks to move and that has begun.
    pub begun: Vec<Begun>,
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
    /// What a person answered the run, with what became of each answer, in the
    /// words of the proposal's reason.
    pub answered: Vec<String>,
}

impl Work {
    /// Whether the answers ask for nothing of the repository's plan. An
    /// amendment of a started unit changes nothing there.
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
        for bolt in packets.bolts {
            match self.bolts.iter_mut().find(|made| made.name == bolt.name) {
                Some(made) if made.goal != bolt.goal => clashes.push(Clash::new(
                    Kind::BoltDiffers,
                    bolt.questions,
                    format!(
                        "the plan of the new work and an answer give the new bolt {} two goals: {:?} and {:?}",
                        bolt.name, made.goal, bolt.goal
                    ),
                )),
                Some(made) => made.questions.extend(bolt.questions),
                None => self.bolts.push(bolt),
            }
        }
        self.units.extend(packets.units);
        self.amended.extend(packets.amended);
        self.to_amend.extend(packets.to_amend);
        self.moved.extend(packets.moved);
        self.begun.extend(packets.begun);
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
    to_amend: Vec<ToAmend>,
    moved: Vec<DraftMove>,
    begun: Vec<Begun>,
    split: Vec<Touched>,
    cancelled: Vec<(Touched, String)>,
}

/// A move as an answer gives it, before its bolt is resolved.
struct DraftMove {
    unit: Unit,
    /// The bolt that it goes to, by its name.
    bolt: String,
    why: String,
    question: u32,
}

/// Reads `answers`, the text of the answers file or none where it is not
/// there, and `settled`, the text of the settled answers or none, each
/// settled answer in place of its question's answers, and checks them
/// against `walked`, the questions, `brief` and `standing`.
/// Words of a unit over `longest` characters clash, where it is given, and so
/// does a cancel with no reason. The questions of `left`, by their numbers, are
/// not asked any more, so nothing of their answers counts or clashes.
pub fn checked(
    brief: &Brief,
    walked: &Questions,
    answers: Option<&str>,
    settled: Option<&str>,
    standing: &Standing,
    longest: Option<usize>,
    left: &BTreeSet<u32>,
) -> Result<Checked, Vec<Clash>> {
    let mut clashes = Vec::new();
    let every = walked.questions.iter().map(|q| q.question);
    let every: Vec<u32> = every.filter(|number| !left.contains(number)).collect();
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
    // An answer that nobody needs clashes with nothing.
    clashes.retain(|clash: &Clash| {
        let mut questions = clash.questions.iter();
        clash.questions.is_empty() || questions.any(|question| !left.contains(question))
    });
    for question in &walked.questions {
        let number = question.question;
        if left.contains(&number) {
            continue;
        }
        if let Some(why) = question
            .crosses
            .as_ref()
            .filter(|_| !is_settled.contains(&number))
        {
            clashes.push(Clash::new(
                Kind::CrossesContext,
                [number],
                format!("the change in question {number} crosses a context's edge: {why}"),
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
            Given::Version { version, .. } => match version {
                Version::Amend { words, .. } => vec![words],
                Version::Split(parts) => parts.iter().map(|part| &part.words).collect(),
                Version::Move(to) => to.words.iter().collect(),
                Version::Keep | Version::Cancel(_) => Vec::new(),
            },
        };
        if let Given::Version { version, .. } = answer {
            clashes.extend(match version {
                Version::Cancel(why) if longest.is_some() => why_clashes(
                    *number,
                    why.as_deref(),
                    "cancel",
                    "what in the rule's new version leaves the unit nothing to do",
                ),
                Version::Move(to) => why_clashes(
                    *number,
                    to.why.as_deref(),
                    "move",
                    "what in the note, or in the goals of the two bolts, asks for it",
                ),
                _ => None,
            });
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
            let by = asked_by(walked, question);
            draft(
                (brief, standing),
                question,
                by,
                answer,
                &mut work,
                &mut clashes,
            );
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

/// The members who sent back a part that holds the unit of `question`, where
/// that is known, or none where no such part does.
fn asked_by(walked: &Questions, question: &Question) -> Option<Vec<String>> {
    let name = question.unit.as_ref().map(|unit| &unit.name)?;
    let holds = |part: &&BackPart| {
        let mut units = part.units.iter().filter_map(|unit| unit.was.as_ref());
        units.any(|was| was.name == *name)
    };
    let whole = walked.sent_back.iter().filter(holds).map(|part| &part.by);
    let by: Vec<&Option<String>> = whole
        .chain(question.back.iter().map(|part| &part.by))
        .collect();
    (!by.is_empty()).then(|| by.into_iter().flatten().cloned().collect())
}

/// The clash of `why`, the reason of the `act`, a cancel or a move, that
/// answers `question`, or none: it is one line of at most [`LONGEST_WHY`]
/// characters, and gives `says`.
fn why_clashes(question: u32, why: Option<&str>, act: &str, says: &str) -> Option<Clash> {
    let why = why.unwrap_or_default().trim();
    let count = why.chars().count();
    if why.is_empty() || why.contains('\n') {
        return Some(Clash::new(
            Kind::Unreadable,
            [question],
            format!(
                "the answer to question {question} is a {act} with no reason: say in `why`, in one sentence, {says}"
            ),
        ));
    }
    (count > LONGEST_WHY).then(|| {
        Clash::new(
            Kind::WordsTooLong,
            [question],
            format!(
                "the answer to question {question} gives a {act} a reason of {count} characters: it is at most {LONGEST_WHY}"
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
    // The look for a secret comes first, since the words for a file that does
    // not read can repeat a value, and the run commits them.
    let read = match first_in_json(text) {
        Some(found) => Err(found.words()),
        None => serde_json::from_str::<File>(text).map_err(|error| error.to_string()),
    };
    let read = match read {
        Ok(read) => read,
        Err(why) => {
            unreadable.extend(questions.keys());
            clashes.push(Clash::new(
                Kind::Unreadable,
                questions.keys().copied(),
                format!("{file} does not read: {why}"),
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
        match read_answer(question, answer) {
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

/// The answer `answer` read in the form of the ask of `question`, or why not.
fn read_answer(question: &Question, answer: Value) -> Result<Given, String> {
    match question.ask {
        Ask::Place => {
            let place: Place = serde_json::from_value(answer).map_err(|e| e.to_string())?;
            if place.bolt.is_none() && place.goal.is_some() {
                return Err("a unit with no bolt has no goal".to_owned());
            }
            Ok(Given::Place(place))
        }
        Ask::Version => {
            let given: GivenVersion = serde_json::from_value(answer).map_err(|e| e.to_string())?;
            let is_move = given.answer == "move";
            if given.why.is_some() && given.answer != "cancel" && !is_move {
                return Err("only a cancel and a move give why".to_owned());
            }
            if (given.bolt.is_some() || given.goal.is_some()) && !is_move {
                return Err("only a move gives a bolt and a goal".to_owned());
            }
            if given.change.is_some() && !(question.begun && given.answer == "amend") {
                return Err("only an amend of a unit that has started gives a change".to_owned());
            }
            let begun = given.begun;
            let version = match (given.answer.as_str(), given.words, given.units) {
                ("keep", None, None) => Version::Keep,
                ("cancel", None, None) => Version::Cancel(given.why),
                ("amend", Some(words), None) => Version::Amend {
                    words,
                    change: given.change,
                },
                ("split", None, Some(units)) if !units.is_empty() => Version::Split(units),
                ("move", words, None) => {
                    let Some(bolt) = given.bolt else {
                        return Err("move gives the bolt that the unit goes to".to_owned());
                    };
                    let goal = given.goal.map(|goal| goal.trim().to_owned());
                    if goal.as_ref().is_some_and(String::is_empty) {
                        return Err(format!("the new bolt {bolt} has no goal"));
                    }
                    if goal.is_some() && !is_name(&bolt) {
                        return Err(format!("the new bolt {bolt:?} is not named in kebab case"));
                    }
                    Version::Move(Move {
                        bolt,
                        goal,
                        words,
                        why: given.why,
                    })
                }
                ("move", _, _) => {
                    return Err("move gives no units".to_owned());
                }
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
                        "the answer {other:?} is none of keep, amend, move, split and cancel"
                    ));
                }
            };
            Ok(Given::Version { version, begun })
        }
    }
}

/// Each claim of `claims` that names a claim of `repository` of the brief,
/// moved to the brief's version, each that a rule of `rules` took the place of
/// moved to that rule, and every other as it is.
pub fn moved(
    brief: &Brief,
    repository: &str,
    claims: &[String],
    rules: &[ChangedRule],
) -> Vec<String> {
    let briefed: Vec<&String> = brief
        .repositories
        .iter()
        .filter(|given| given.repository == repository)
        .flat_map(|given| given.claims.iter().map(|claim| &claim.claim))
        .collect();
    let mut moved: Vec<String> = Vec::new();
    for claim in claims {
        let mut same = briefed.iter();
        let same = same.find(|briefed| record_name(briefed) == record_name(claim));
        let by_rule = || rules.iter().find(|rule| rule.names == *claim);
        let to = same
            .map(|briefed| (*briefed).clone())
            .or_else(|| by_rule().map(|rule| rule.claim.clone()))
            .unwrap_or_else(|| claim.clone());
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

/// Takes the new bolt `name` with `goal`, which the answer to `question`
/// makes, into `work`: one that several answers make has one goal.
fn make_bolt(
    work: &mut Drafted,
    (name, goal): (&str, &str),
    question: u32,
    repository: &str,
    clashes: &mut Vec<Clash>,
) {
    match work.bolts.iter_mut().find(|made| made.name == name) {
        Some(made) if made.goal != goal => clashes.push(Clash::new(
            Kind::BoltDiffers,
            made.questions.iter().copied().chain([question]),
            format!(
                "the answers to questions {} and {question} give the new bolt {name} of {repository} two goals: {:?} and {goal:?}",
                listed(&made.questions),
                made.goal
            ),
        )),
        Some(made) => made.questions.push(question),
        None => {
            if let Some(count) = words_over(name) {
                clashes.push(Clash::new(
                    Kind::WordsTooLong,
                    [question],
                    format!(
                        "the answer to question {question} gives the new bolt {name} of {repository} a name of {count} words: it is at most {BOLT_WORDS}"
                    ),
                ));
            }
            work.bolts.push(NewBolt {
                name: name.to_owned(),
                goal: goal.to_owned(),
                questions: vec![question],
            });
        }
    }
}

/// Takes the one answer `answer` to `question` into `work`. `by` gives the
/// members who sent back a part that holds the question's unit, or none where
/// no such part does.
fn draft(
    (brief, standing): (&Brief, &Standing),
    question: &Question,
    by: Option<Vec<String>>,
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
                make_bolt(work, (bolt, goal), number, repository, clashes);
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
                    claims: question.claim.iter().cloned().collect(),
                    questions: vec![number],
                },
                repository,
                clashes,
            );
        }
        Given::Version { version, begun } => {
            let named = question.unit.as_ref().map_or("", |unit| unit.name.as_str());
            let has_begun = |name: &str| {
                let mut units = standing.plan.units.iter();
                units.find(|unit| {
                    unit.repository == repository
                        && unit.name == name
                        && unit.in_work()
                        && unit.state != UnitState::Queued
                })
            };
            for name in begun {
                let words = match &by {
                    Some(by) if has_begun(name).is_some() => {
                        work.begun.push(Begun {
                            unit: name.clone(),
                            by: by.clone(),
                        });
                        continue;
                    }
                    Some(_) => format!(
                        "the answer to question {number} gives {name} in `begun`, which is no unit of {repository} whose work has begun"
                    ),
                    None => format!(
                        "the answer to question {number} gives {name} in `begun`, and no note asks for anything there"
                    ),
                };
                clashes.push(Clash::new(Kind::NameUnknown, [number], words));
            }
            if question.begun {
                let started = has_begun(named).filter(|unit| unit.state == UnitState::Started);
                match to_amend(question, version, started) {
                    Ok(to_amend) => work.to_amend.push(to_amend),
                    Err(clash) => clashes.push(clash),
                }
                return;
            }
            let Some(unit) = queued(standing, repository, named) else {
                // It began after the run asked. Where it names each rule as it
                // is due, nothing else is left of the question.
                let is_done = has_begun(named).is_some_and(|unit| {
                    let mut rules = question.rules.iter();
                    rules.all(|rule| unit.claims.contains(&rule.claim))
                });
                if matches!(version, Version::Move(_)) && is_done {
                    work.begun.push(Begun {
                        unit: named.to_owned(),
                        by: by.unwrap_or_default(),
                    });
                    return;
                }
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
                claims: moved(brief, repository, &unit.claims, &question.rules),
                question: number,
            };
            match version {
                // A yes too many: it goes through the proposal until Rollway has
                // an act that amends a queued unit by itself (UnitAmended,
                // version 6), which asks for no card
                // (a-changed-claim-reaches-work-in-flight-as-an-amendment).
                Version::Keep => work.amended.push((touched, unit.words.clone())),
                Version::Amend { words, .. } => work.amended.push((touched, words.clone())),
                Version::Move(to) => {
                    if let Some(goal) = &to.goal {
                        make_bolt(work, (&to.bolt, goal), number, repository, clashes);
                    }
                    let words = to.words.as_ref().unwrap_or(&unit.words);
                    work.amended.push((touched, words.clone()));
                    work.moved.push(DraftMove {
                        unit: unit.clone(),
                        bolt: to.bolt.clone(),
                        why: to.why.as_deref().unwrap_or_default().trim().to_owned(),
                        question: number,
                    });
                }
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

/// What the answer `version` to `question` makes of its started unit, which is
/// `unit` in the plan, or the clash. A proposal cannot touch running work, and
/// nothing but a member ends it, so any other answer than a keep or an amend is
/// a member's (a-changed-claim-reaches-work-in-flight-as-an-amendment).
fn to_amend(question: &Question, version: &Version, unit: Option<&Unit>) -> Result<ToAmend, Clash> {
    let (number, repository) = (question.question, &question.repository);
    let name = question.unit.as_ref().map_or("", |unit| unit.name.as_str());
    let (Some(unit), Some(launch)) = (unit, &question.launch) else {
        return Err(Clash::new(
            Kind::NameUnknown,
            [number],
            format!(
                "question {number} asks of the unit {name} of {repository}, which is no started unit of {repository} now"
            ),
        ));
    };
    let (words, change) = match version {
        Version::Keep => (None, None),
        Version::Amend { words, change } => (Some(words.clone()), change.clone()),
        Version::Split(_) | Version::Cancel(_) | Version::Move(_) => {
            let does = match version {
                Version::Split(_) => "splits",
                Version::Cancel(_) => "cancels",
                _ => "moves",
            };
            return Err(Clash::new(
                Kind::UnitStarted,
                [number],
                format!(
                    "the answer to question {number} {does} the unit {name} of {repository}, whose agent works now: keep it or amend it, or a member ends its place in Flume first"
                ),
            ));
        }
    };
    Ok(ToAmend {
        unit: unit.id.clone(),
        name: unit.name.clone(),
        launch: launch.clone(),
        rules: question.rules.clone(),
        words,
        change,
        question: number,
    })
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

/// Each move of `work`, the answers of `repository`, with its bolt resolved by
/// its name: a new bolt of the answers, or an open one, those that a waiting
/// proposal makes among them. A move to the bolt that holds the unit already
/// is none.
fn moved_to(
    standing: &Standing,
    repository: &str,
    work: &Drafted,
    drafted: &BTreeMap<&str, Drafted>,
    clashes: &mut Vec<Clash>,
) -> Vec<Moved> {
    if work.moved.is_empty() {
        return Vec::new();
    }
    let plan = OpenPlan::of(standing, repository, &[]);
    let mut moved = Vec::new();
    for one in &work.moved {
        let (bolt, number) = (&one.bolt, one.question);
        let mut refuse = |kind: Kind, why: String| {
            clashes.push(Clash::new(
                kind,
                [number],
                format!(
                    "the answer to question {number} moves the unit {} of {repository} to the bolt {bolt}, {why}",
                    one.unit.name
                ),
            ));
        };
        let to = if work.bolts.iter().any(|made| made.name == *bolt) {
            Placement::New(bolt.clone())
        } else if let Some(open) = plan.bolt_named(bolt) {
            if open.stands == BoltStands::MergeAskedFor {
                refuse(
                    Kind::NameUnknown,
                    "whose merge is asked for, so it takes no unit".to_owned(),
                );
                continue;
            }
            if one.unit.bolt.as_ref() == Some(&open.id) {
                continue;
            }
            Placement::Open(open.id.clone())
        } else if let Some(other) = bolt_elsewhere(standing, repository, bolt, drafted) {
            refuse(Kind::OtherRepository, format!("which is a bolt of {other}"));
            continue;
        } else {
            refuse(
                Kind::NameUnknown,
                format!(
                    "with no goal, which is no open bolt of {repository} and no new bolt of its answers"
                ),
            );
            continue;
        };
        moved.push(Moved {
            unit: one.unit.id.clone(),
            to,
            why: one.why.clone(),
            question: number,
        });
    }
    moved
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
        to_amend: work.to_amend.clone(),
        moved: moved_to(standing, repository, work, drafted, clashes),
        begun: work.begun.clone(),
        split: work.split.clone(),
        cancelled: work.cancelled.clone(),
        named: Vec::new(),
        none: Vec::new(),
        lacks: Vec::new(),
        answered: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use serde_json::json;

    use super::*;
    use crate::commands::support;

    /// Each kind of clash. A new one does not compile until it is here.
    fn kinds() -> Vec<Kind> {
        let next = |kind| match kind {
            Kind::Unreadable => Some(Kind::Unanswered),
            Kind::Unanswered => Some(Kind::AnsweredTwice),
            Kind::AnsweredTwice => Some(Kind::UnitDiffers),
            Kind::UnitDiffers => Some(Kind::BoltDiffers),
            Kind::BoltDiffers => Some(Kind::KindUnknown),
            Kind::KindUnknown => Some(Kind::NameUnknown),
            Kind::NameUnknown => Some(Kind::OtherRepository),
            Kind::OtherRepository => Some(Kind::WordsTooLong),
            Kind::WordsTooLong => Some(Kind::CrossesContext),
            Kind::CrossesContext => Some(Kind::UnitStarted),
            Kind::UnitStarted => Some(Kind::Refused),
            Kind::Refused => None,
        };
        std::iter::successors(Some(Kind::Unreadable), |kind| next(*kind)).collect()
    }

    /// An answers file with a secret where a kind stands, and one where a field's
    /// name does: each is a clash that gives its place and no part of it.
    #[test]
    fn a_file_that_holds_a_secret() {
        let secret = support::with_a_secret();
        for (file, place) in [
            (json!({"answers": [{"kind": secret}]}), "/answers/0/kind"),
            (json!({"answers": [], &secret: 1}), "``"),
        ] {
            let (mut given, mut unreadable) = (BTreeMap::new(), BTreeSet::new());
            let mut clashes = Vec::new();
            let text = file.to_string();
            let questions = BTreeMap::new();
            read_file(
                &text,
                "answers.json",
                &questions,
                &mut given,
                &mut unreadable,
                &mut clashes,
            );
            let [clash] = &clashes[..] else {
                panic!("{} clashes", clashes.len());
            };
            assert!(clash.words.contains(place), "{}", clash.words);
            support::repeats_no_secret(&clash.words);
        }
    }

    /// Each answer that the prompts of versions 9 and 10 show reads, for a started unit
    /// where it says what to change; and the kinds of clash that its `settle` is
    /// told of are those that the code writes, since its agent finds none
    /// elsewhere. The examples are files that the prompts' writers keep the
    /// prompts equal to (no-task-reads-markdown).
    #[test]
    fn each_answer_that_versions_9_and_10_show_reads() {
        let examples =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/boomdrive/tests/examples");
        let read = |name: &str| std::fs::read_to_string(examples.join(name)).unwrap();
        for name in [
            "plan@9-answers.json",
            "plan@9-settled.json",
            "plan@10-answers.json",
            "plan@10-settled.json",
        ] {
            let file: File = serde_json::from_str(&read(name)).unwrap();
            let mut changes = 0;
            for answer in file.answers {
                let asked = json!({
                    "question": answer["question"], "repository": "boomdrivedev/rollway",
                    "ask": "version", "bolts": [], "units": [], "kinds": ["change"],
                    "begun": answer.get("change").is_some(),
                });
                let asked: Question = serde_json::from_value(asked).unwrap();
                let shown = answer.to_string();
                let read = read_answer(&asked, answer);
                let read = read.unwrap_or_else(|why| panic!("{name}: {shown}: {why}"));
                if let Given::Version {
                    version: Version::Amend { change, .. },
                    ..
                } = read
                {
                    changes += usize::from(change.is_some());
                }
            }
            assert_eq!(changes, 1, "{name}");
        }
        for name in ["plan@9-clashes.json", "plan@10-clashes.json"] {
            let told: Vec<Kind> = serde_json::from_str(&read(name)).unwrap();
            assert_eq!(told, kinds(), "{name}");
        }
    }
}

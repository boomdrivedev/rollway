//! A planning run's brief: the launch's parameters, JSON, which give Boom's
//! part of what the run plans from, and name the drive and the run's place
//! (a-planning-launch-reads-the-drive-only-through-its-brief;
//! a-planning-run-takes-booms-part-of-its-brief-from-its-launch).
//!
//! A launcher composes the brief: each due repository with the member whom
//! the drive names for its new bolts, why it is due and the claims that do
//! not hold there, each with its intents, their states and their owners,
//! the intents whose next elaboration is due, and the kinds that a unit may
//! name (work-takes-the-owner-of-the-intent-it-comes-from). The run reads
//! Rollway's part, the plan, from the drive's
//! store. A brief that does not read is refused with words that name the
//! field (wrong-input-is-one-table-of-cases-for-each-input).

use std::collections::BTreeMap;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::error::Category;
use serde_json::Value;
use weir_drive_id::DriveId;

/// A brief that reads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Brief {
    /// The drive whose store the run reads and writes, by its id.
    pub drive: String,
    /// The run's place, 32 lowercase hexadecimal digits, or none.
    pub place: Option<String>,
    /// The kinds that a unit may name, one or more.
    pub kinds: Vec<String>,
    /// Each due repository, in the launcher's order.
    pub repositories: Vec<Repository>,
    /// The intents whose next elaboration is due.
    pub intents: Vec<DueIntent>,
    /// The id of each amendment of the drive that was refused, 32
    /// lowercase hexadecimal digits: planning answers for its unit again.
    /// None where the launch names none. The run reads it from nowhere else
    /// (a-planning-launch-reads-the-drive-only-through-its-brief).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub refused_amendments: Vec<String>,
}

/// A due repository: the member whom the drive names for its new bolts,
/// why it is due, and the claims that do not hold there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Repository {
    /// `owner/name` on its forge.
    pub repository: String,
    /// The member whom the drive names for the repository's new bolts, by
    /// their id, or none.
    pub owner: Option<String>,
    pub reasons: Vec<Reason>,
    pub claims: Vec<Claim>,
    /// The number of the newest entry of Boom's store that `claims` were read
    /// after, given where they are every due rule of the repository and no
    /// accepted rule that binds it is later ([`crate::waiting::Is::Later`]).
    /// A brief of chosen rules gives none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boom_point: Option<u64>,
}

/// Why a repository is due, in the form of the store's `reason`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reason {
    pub why: String,
    #[serde(deserialize_with = "present")]
    pub link: Option<String>,
}

/// A claim that does not hold in a repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Claim {
    /// The claim by its version, as Boom cites it.
    pub claim: String,
    /// Its words.
    pub statement: String,
    /// Whether it held in the repository before.
    pub held: bool,
    /// The intents that it serves, each by its version.
    pub intents: Vec<ClaimIntent>,
}

/// An intent that a claim serves, with its state and its owner.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ClaimIntent {
    pub intent: String,
    pub state: IntentState,
    /// The member who owns the intent, by their id, or none.
    pub owner: Option<String>,
}

/// An intent whose next elaboration is due, with its state, the kind that
/// runs it and the elaboration's subject.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DueIntent {
    pub intent: String,
    pub state: IntentState,
    pub kind: String,
    /// What the next elaboration is about, in one line of 1 to 80 characters.
    pub subject: String,
}

/// Where an intent stands in Boom.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum IntentState {
    Proposed,
    InProgress,
    Done,
    Canceled,
}

/// The brief as its text gives it, before its fields' forms are checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    drive: String,
    #[serde(deserialize_with = "present")]
    place: Option<String>,
    kinds: Vec<String>,
    repositories: Vec<GivenRepository>,
    intents: Vec<GivenDueIntent>,
    #[serde(default)]
    refused_amendments: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GivenRepository {
    repository: String,
    #[serde(default, deserialize_with = "there")]
    owner: Option<Value>,
    reasons: Vec<Reason>,
    claims: Vec<GivenClaim>,
    #[serde(default)]
    boom_point: Option<Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GivenClaim {
    claim: String,
    statement: String,
    held: bool,
    intents: Vec<GivenIntent>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GivenIntent {
    intent: String,
    state: String,
    #[serde(default, deserialize_with = "there")]
    owner: Option<Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GivenDueIntent {
    intent: String,
    state: String,
    kind: String,
    subject: String,
}

/// Reads a field that may be null but must be there.
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    Option::deserialize(deserializer)
}

/// Reads a field that must be there, whatever it holds, null among it, so
/// that its absence and its form are each refused naming the field.
fn there<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Value>, D::Error> {
    Value::deserialize(deserializer).map(Some)
}

/// The words of each reason that the store's `reason` gives.
const WHYS: [&str; 5] = [
    "not-holding",
    "asked",
    "signal",
    "proposal-back",
    "unit-back",
];

/// The brief that `text` gives, or why it does not read, naming the field.
pub fn read(text: &str) -> Result<Brief, String> {
    let given: Given = parsed("the brief", text)?;
    is_due(&given.repositories, &given.intents)?;
    is_drive(&given.drive)?;
    if let Some(place) = &given.place {
        if !is_id(place) {
            return Err(format!(
                "the brief's place {place:?} is not 32 lowercase hexadecimal digits"
            ));
        }
    }
    are_kinds(&given.kinds)?;

    let mut named: BTreeMap<String, usize> = BTreeMap::new();
    let mut repositories = Vec::new();
    for (at, given) in given.repositories.into_iter().enumerate() {
        if let Some(first) = named.insert(given.repository.clone(), at) {
            return Err(format!(
                "the brief names the repository {} twice, at repositories[{first}] and repositories[{at}]",
                given.repository
            ));
        }
        repositories.push(repository(at, given)?);
    }
    are_of_one_point("the brief", &repositories)?;
    let intents = due_intents(given.intents)?;
    are_amendments(&given.refused_amendments)?;

    Ok(Brief {
        drive: given.drive,
        place: given.place,
        kinds: given.kinds,
        repositories,
        intents,
        refused_amendments: given.refused_amendments,
    })
}

/// What `text`, which `what` names, gives as JSON in the form of `T`.
fn parsed<T: DeserializeOwned>(what: &str, text: &str) -> Result<T, String> {
    serde_json::from_str(text).map_err(|error| unread(what, "", &error))
}

/// Why `what` does not read, from serde_json's `error`: that it is not
/// JSON, or what its field at `place` gives, where `place` is not empty.
pub(crate) fn unread(what: &str, place: &str, error: &serde_json::Error) -> String {
    match error.classify() {
        Category::Data if place.is_empty() => format!("{what} does not read: {error}"),
        Category::Data => format!("{what} does not read at {place}: {error}"),
        Category::Io | Category::Syntax | Category::Eof => {
            format!("{what} is not JSON: {error}")
        }
    }
}

/// That a repository or an intent is due.
pub(crate) fn is_due(
    repositories: &[GivenRepository],
    intents: &[GivenDueIntent],
) -> Result<(), String> {
    if repositories.is_empty() && intents.is_empty() {
        return Err(
            "the brief gives no repository and no intent: a planning run plans one or the other"
                .to_owned(),
        );
    }
    Ok(())
}

/// That `drive` is a drive's id, by weir's one form of it.
pub(crate) fn is_drive(drive: &str) -> Result<(), String> {
    DriveId::new(drive)
        .map(|_| ())
        .map_err(|error| format!("the brief's drive: {error}"))
}

/// That `kinds` names one kind or more, each in a kind's form.
pub(crate) fn are_kinds(kinds: &[String]) -> Result<(), String> {
    if kinds.is_empty() {
        return Err(
            "the brief's kinds name no kind: it gives the one or more kinds that a unit may name"
                .to_owned(),
        );
    }
    for (at, kind) in kinds.iter().enumerate() {
        is_kind(&format!("kinds[{at}]"), kind)?;
    }
    Ok(())
}

/// The due repository that `given`, the entry `at` of `repositories`,
/// gives, each of its fields checked.
pub(crate) fn repository(at: usize, given: GivenRepository) -> Result<Repository, String> {
    let field = format!("repositories[{at}]");
    if !is_repository(&given.repository) {
        return Err(format!(
            "the brief's {field}.repository {:?} is not a repository: owner/name on its forge",
            given.repository
        ));
    }
    let owner = member(
        &format!("{field}.owner"),
        given.owner.as_ref(),
        "the member whom the drive names for the repository's new bolts",
    )?;
    for (at, reason) in given.reasons.iter().enumerate() {
        is_reason(&format!("{field}.reasons[{at}]"), reason)?;
    }
    let mut claims = Vec::new();
    for (at, given) in given.claims.into_iter().enumerate() {
        claims.push(claim(&format!("{field}.claims[{at}]"), given)?);
    }
    Ok(Repository {
        repository: given.repository,
        owner,
        reasons: given.reasons,
        claims,
        boom_point: given
            .boom_point
            .map(|point| boom_point(&format!("{field}.boom_point"), &point))
            .transpose()?,
    })
}

/// The greatest number of an entry that the store's `boom_point` takes, the
/// greatest whole number that a JavaScript host holds exactly.
const LAST_POINT: u64 = 9_007_199_254_740_991;

/// The number of an entry of Boom's store that `given`, the field `field`,
/// gives: the store's `boom_point`.
fn boom_point(field: &str, given: &Value) -> Result<u64, String> {
    let point = given.as_u64().filter(|point| *point <= LAST_POINT);
    point.ok_or_else(|| {
        format!(
            "the brief's {field} {given} is not the number of an entry of Boom's store: a whole number from 0 to {LAST_POINT}"
        )
    })
}

/// That each of `repositories` which gives a `boom_point` gives the same one:
/// two mean that the caller read two states of Boom. `what` names the text
/// that gives them.
pub(crate) fn are_of_one_point(what: &str, repositories: &[Repository]) -> Result<(), String> {
    let points = repositories.iter().enumerate();
    let mut points = points.filter_map(|(at, one)| Some((at, one.boom_point?)));
    let Some((first, point)) = points.next() else {
        return Ok(());
    };
    match points.find(|(_, other)| *other != point) {
        Some((at, other)) => Err(format!(
            "{what} gives two points of Boom's store, {point} at repositories[{first}].boom_point and {other} at repositories[{at}].boom_point"
        )),
        None => Ok(()),
    }
}

/// The claim that `given`, the field `field`, gives, each of its fields
/// checked.
fn claim(field: &str, given: GivenClaim) -> Result<Claim, String> {
    is_record(&format!("{field}.claim"), &given.claim, "a claim")?;
    let mut intents = Vec::new();
    for (at, intent) in given.intents.into_iter().enumerate() {
        let field = format!("{field}.intents[{at}]");
        is_record(&format!("{field}.intent"), &intent.intent, "an intent")?;
        intents.push(ClaimIntent {
            state: state(&format!("{field}.state"), &intent.state)?,
            owner: member(
                &format!("{field}.owner"),
                intent.owner.as_ref(),
                "the member who owns the intent",
            )?,
            intent: intent.intent,
        });
    }
    Ok(Claim {
        claim: given.claim,
        statement: given.statement,
        held: given.held,
        intents,
    })
}

/// The due intents that `given`, the field `intents`, gives, each of their
/// fields checked.
pub(crate) fn due_intents(given: Vec<GivenDueIntent>) -> Result<Vec<DueIntent>, String> {
    let mut intents = Vec::new();
    for (at, intent) in given.into_iter().enumerate() {
        let field = format!("intents[{at}]");
        is_record(&format!("{field}.intent"), &intent.intent, "an intent")?;
        let state = state(&format!("{field}.state"), &intent.state)?;
        is_kind(&format!("{field}.kind"), &intent.kind)?;
        is_subject(&format!("{field}.subject"), &intent.subject)?;
        intents.push(DueIntent {
            intent: intent.intent,
            state,
            kind: intent.kind,
            subject: intent.subject,
        });
    }
    Ok(intents)
}

/// That each of `ids`, the field `refused_amendments`, is an amendment's id.
pub(crate) fn are_amendments(ids: &[String]) -> Result<(), String> {
    for (at, id) in ids.iter().enumerate() {
        if !is_id(id) {
            return Err(format!(
                "the brief's refused_amendments[{at}] {id:?} is not an amendment's id: 32 lowercase hexadecimal digits"
            ));
        }
    }
    Ok(())
}

/// Whether `text` is an id: 32 lowercase hexadecimal digits.
fn is_id(text: &str) -> bool {
    text.len() == 32 && text.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
}

/// The member that `given`, the field `field`, names: the store's
/// `owner`, a member's id of 1 to 200 characters, or null for none. A field
/// that is not there is refused, so that a launcher says none in so many
/// words. `who` says whom it names.
fn member(field: &str, given: Option<&Value>, who: &str) -> Result<Option<String>, String> {
    match given {
        None => Err(format!(
            "the brief's {field} is not there: it gives {who}, by their id, or null for none"
        )),
        Some(Value::Null) => Ok(None),
        Some(Value::String(id)) if (1..=200).contains(&id.chars().count()) => Ok(Some(id.clone())),
        Some(other) => Err(format!(
            "the brief's {field} {other} is not a member: their id in 1 to 200 characters, or null for none"
        )),
    }
}

/// That `kind`, the field `field`, is a kind: the store's `kind`.
fn is_kind(field: &str, kind: &str) -> Result<(), String> {
    if kind.is_empty() || kind.chars().count() > 200 || kind.contains('@') {
        return Err(format!(
            "the brief's {field} {kind:?} is not a kind: 1 to 200 characters with no `@`"
        ));
    }
    Ok(())
}

/// That `subject`, the field `field`, is a next elaboration's subject, as
/// the store's `ElaborationProposed` bounds it: one line of 1 to 80
/// characters.
fn is_subject(field: &str, subject: &str) -> Result<(), String> {
    let length = subject.chars().count();
    if length == 0 || length > 80 || subject.contains(['\r', '\n']) {
        return Err(format!(
            "the brief's {field} {subject:?} is not a subject: one line of 1 to 80 characters"
        ));
    }
    Ok(())
}

/// Whether `repository` is a repository: the store's `repository`,
/// `owner/name` on its forge.
pub fn is_repository(repository: &str) -> bool {
    let part = |text: &str| {
        !text.is_empty()
            && text
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
    };
    repository.len() <= 200
        && repository.split_once('/').is_some_and(|(owner, name)| {
            part(owner) && owner.starts_with(|c: char| c.is_ascii_alphanumeric()) && part(name)
        })
}

/// That `record`, the field `field`, is a record of Boom's by its version:
/// the store's `record`, its name in kebab case, `@` and 12 lowercase
/// hexadecimal digits. `what` names what it cites.
fn is_record(field: &str, record: &str, what: &str) -> Result<(), String> {
    let formed = record.len() <= 300
        && record.split_once('@').is_some_and(|(name, version)| {
            !name.is_empty()
                && name.split('-').all(|word| {
                    !word.is_empty()
                        && word
                            .chars()
                            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
                })
                && version.len() == 12
                && version.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
        });
    if !formed {
        return Err(format!(
            "the brief's {field} {record:?} is not {what} by its version: a name in kebab case, `@` and 12 lowercase hexadecimal digits"
        ));
    }
    Ok(())
}

/// That `reason`, the field `field`, is in the form of the store's
/// `reason`.
fn is_reason(field: &str, reason: &Reason) -> Result<(), String> {
    if !WHYS.contains(&reason.why.as_str()) {
        return Err(format!(
            "the brief's {field}.why {:?} is none of not-holding, asked, signal, proposal-back and unit-back",
            reason.why
        ));
    }
    if let Some(link) = &reason.link {
        let length = link.chars().count();
        if length == 0 || length > 2000 {
            return Err(format!(
                "the brief's {field}.link holds {length} characters: it names what made the repository due in 1 to 2000, or is null"
            ));
        }
    }
    Ok(())
}

/// The intent's state that `state`, the field `field`, names.
fn state(field: &str, state: &str) -> Result<IntentState, String> {
    Ok(match state {
        "proposed" => IntentState::Proposed,
        "in-progress" => IntentState::InProgress,
        "done" => IntentState::Done,
        "canceled" => IntentState::Canceled,
        _ => {
            return Err(format!(
                "the brief's {field} {state:?} is none of proposed, in-progress, done and canceled"
            ));
        }
    })
}

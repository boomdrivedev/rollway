//! A proposal's sheet, drawn by code from the proposal as its changes
//! leave it and from the plan, for each command that shows one. Its first
//! line asks the person for their answer. Then comes a section for each
//! repository with its bolts, each by its goal, their units and its
//! units with no bolt, each unit marked with what the proposal does to it,
//! and at last the proposal's id. A unit gives its title, two lines of its
//! words at most, and its claims by name. The intents that the units serve
//! stand above the repositories, each by its words and its version, and under
//! a unit where it is not for each of them. What a unit's words say is missing
//! stands above the unit, whole. Where the proposal changes the title or the
//! first two sentences of a unit's words, it gives them as they were and as
//! they are now, and it says what else it changes of the unit. A bolt says
//! whether it is new. A bolt, and a unit with no bolt, says that it goes to
//! main by itself, and a bolt whose policy is `manual` that it waits for the
//! person. Under the question stands the member who wanted the plan, whose
//! key signed the yes that put its intent in progress, where that is one
//! known member. With several owners
//! each part gives its owner, who wanted it, its state, and its answer's
//! notes.
//!
//! The full sheet gives what that leaves out: every word, each claim's
//! version and statement, the ids and names, who made the proposal and why
//! it is due, each bolt's owner, each part with its newest answer, the
//! changes in order, and the answer. Neither draws a line that says
//! nothing, and the JSON gives each field. Both give the acts on the
//! proposal that the store passed over
//! (a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources;
//! work-takes-the-owner-of-the-intent-it-comes-from;
//! a-proposal-takes-a-yes-for-each-owners-part;
//! each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows).
//!
//! `+` marks a unit that the proposal adds, `~` one that it changes, `>`
//! one that it moves, naming the bolt that the plan holds it in, and `-`
//! one that it drops.

use std::collections::{BTreeMap, BTreeSet};

use rollway_rules::act::Answer as Given;
use rollway_rules::owners::{intent_owners, PartOwner};
use rollway_rules::{
    missing, BoltChange, BoltIs, CameFrom, Does, PartStanding, PartState, Plan, Policy, Proposal,
    ProposalState, Proposed, ProposedUnit, Replaced, Standing, Unit, MISSING,
};
use serde_json::{json, Value};

use crate::boom;
use crate::commands::plan::{owner_json, owner_words};
use crate::commands::{next_command, Answer, Host};
use crate::intents::{Intents, Purpose, Served};
use crate::ledger::{Ledger, Told};
use crate::passed;
use crate::store::acts::Signed;
use crate::store::tables::{PassedOver, ProposalColumns, Reason};

/// The statement and the intents of each claim that a proposal's units
/// name, by its version, as Boom gives it, and why one is missing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Statements {
    pub said: BTreeMap<String, String>,
    pub intents: Intents,
    /// Each claim that one of these replaces, as Boom gives it.
    pub replaced: Vec<Replaced>,
    /// Why Boom gave none for a claim, the first time.
    pub unsaid: Option<String>,
    /// The owner of each intent that the proposal serves, by the intent's
    /// name, where the key of its yes has a known member.
    pub owners: BTreeMap<String, String>,
    /// Why Boom gave no yes of the intents, where it was asked.
    pub unowned: Option<String>,
}

impl Statements {
    /// The statements that the host's `boom` gives for the claims of the
    /// proposal `id` of `standing`. It is asked no more once it does not
    /// run, so a Boom that hangs costs one try. The owner of each intent that
    /// the proposal serves is the member for whom `ledger` holds the key of
    /// its yes, and Boom's log is read only where it serves one
    /// (work-takes-the-owner-of-the-intent-it-comes-from;
    /// who-signed-is-read-from-the-key).
    pub fn of(host: &Host, standing: &Standing, id: &str, ledger: &dyn Ledger) -> Statements {
        let last = standing.proposal(id).map(|proposal| proposal.last_change());
        let proposed = last.and_then(|last| standing.proposed(id, last));
        let units = proposed.iter().flat_map(|proposed| &proposed.units);
        let claims: BTreeSet<&String> = units.flat_map(|unit| &unit.claims).collect();
        let mut statements = Statements::default();
        for claim in claims {
            match boom::claim(&*host.run, claim, host.store.drive().as_str()) {
                Ok(said) => {
                    statements.intents.gave(claim, &said);
                    let old = said.supersedes.iter().map(|old| Replaced {
                        claim: format!("{}@{}", old.claim, old.version),
                        by: claim.clone(),
                    });
                    statements.replaced.extend(old);
                    statements.said.insert(claim.clone(), said.statement);
                }
                Err(boom::Unsaid::Refused(why)) => {
                    statements.unsaid.get_or_insert(why);
                }
                Err(boom::Unsaid::NoAnswer(why)) => {
                    statements.unsaid.get_or_insert(why);
                    return statements;
                }
            }
        }
        let served = standing.intents_served(id, &statements.intents.of_claims());
        if !served.is_empty() {
            match boom::intent_entries(&*host.run, host.store.drive().as_str()) {
                Ok(log) => {
                    let served = served.iter().map(String::as_str);
                    statements.owners = intent_owners(&log, served, &|key| ledger.holder(key));
                }
                Err(why) => statements.unowned = Some(why),
            }
        }
        statements
    }
}

/// How a sheet is drawn.
pub struct Look<'a> {
    /// How many columns wide its lines are.
    pub width: usize,
    /// Whether it gives every word, the ids, the versions and all else that
    /// the short one leaves out.
    pub full: bool,
    /// The command that gives every word.
    pub every: String,
    /// The answer that the person is about to sign, and the owner of the
    /// part that it answers; none where the sheet is only shown.
    pub answering: Option<(Given, Option<&'a str>)>,
}

impl Look<'_> {
    /// The look of the sheet of the proposal `id` on `host`, `full` or not,
    /// which is only shown.
    pub fn of(host: &Host, id: &str, full: bool) -> Self {
        Look {
            width: host.width,
            full,
            every: next_command(host, &format!("rollway show {id} --full")),
            answering: None,
        }
    }
}

/// A proposal's state, in words and as its JSON's word.
pub fn state_words(state: ProposalState) -> (&'static str, &'static str) {
    match state {
        ProposalState::Waiting => ("waiting", "waiting"),
        ProposalState::Approved => ("approved", "approved"),
        ProposalState::SentBack => ("sent back", "sent-back"),
        ProposalState::Dropped => ("dropped", "dropped"),
    }
}

/// A part's state, in words and as its JSON's word.
pub fn part_state_words(state: PartState) -> (&'static str, &'static str) {
    match state {
        PartState::Waiting => ("waiting", "waiting"),
        PartState::Approved => ("approved", "approved"),
        PartState::SentBack => ("sent back", "sent-back"),
        PartState::Dropped => ("dropped", "dropped"),
    }
}

/// A part's owner as the list names it: the member, or no owner.
fn owner_named(owner: Option<&str>) -> &str {
    owner.unwrap_or("no owner")
}

/// The parts of `proposal` of `standing` that a list and a sheet give,
/// with the change that leaves them: as its last change leaves them while
/// it waits, or as the change that its last part's answer read once it is
/// answered; none for a proposal that a whole answer answered, which has
/// no part (a-proposal-takes-a-yes-for-each-owners-part).
pub fn parts_shown(standing: &Standing, proposal: &Proposal) -> Option<(u64, Vec<PartStanding>)> {
    let at = if proposal.waits() {
        proposal.last_change()
    } else {
        proposal.answers.last()?.changes
    };
    Some((at, standing.part_standings(&proposal.proposal, at)?))
}

/// `count` of what `one` names, in words.
fn counted(count: usize, one: &str) -> String {
    match (count, one) {
        (1, _) => format!("1 {one}"),
        (_, "repository") => format!("{count} repositories"),
        _ => format!("{count} {one}s"),
    }
}

/// `items` joined by commas and a last `and`.
fn listing(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

/// The question that the first line of a waiting proposal's sheet asks, of
/// `units`, what it touches: whether to build the units that it adds, or to
/// change the plan where it holds more or other. It promises nothing, for a
/// yes alone starts nothing. A send-back and a drop ask of the whole.
fn question(units: &[ProposedUnit], given: Given) -> String {
    let these = |count: usize| match count {
        1 => "this unit".to_owned(),
        _ => format!("these {count} units"),
    };
    let added = units.iter().filter(|unit| unit.does == Does::Add).count();
    match given {
        Given::SentBack => "Send this plan back?".to_owned(),
        Given::Dropped => "Drop this plan?".to_owned(),
        Given::Approved if added == 0 => "Change your plan like this?".to_owned(),
        Given::Approved if added == units.len() => format!("Build {}?", these(added)),
        Given::Approved => {
            format!("Build {}, and change your plan like this?", these(added))
        }
    }
}

/// The first line of the sheet of `proposal`, read as `proposed`: what is
/// asked of the person, by `answering`, the answer that they are about to
/// sign, where there is one; of an answered proposal, how it was answered.
/// Where they answer one of several `parts`, the question is of that part,
/// and a second line says whose it is, with its units.
fn head(
    proposal: &Proposal,
    proposed: &Proposed,
    parts: &[PartStanding],
    answering: Option<(Given, Option<&str>)>,
) -> String {
    let place = format!("in {}", counted(proposal.repositories.len(), "repository"));
    let units = counted(proposed.units.len(), "unit");
    match proposal.state {
        ProposalState::Waiting => {}
        ProposalState::Approved => return format!("Approved: {units} {place}."),
        ProposalState::SentBack => return format!("Sent back: {units} {place}."),
        ProposalState::Dropped => return format!("Dropped: {units} {place}."),
    }
    let (given, owner) = answering.unwrap_or((Given::Approved, None));
    let answered = parts
        .iter()
        .find(|part| part.part.owner.as_deref() == owner)
        .filter(|_| answering.is_some() && parts.len() > 1);
    let Some(PartStanding { part, .. }) = answered else {
        return question(&proposed.units, given);
    };
    let named: Vec<String> = part.units.iter().map(unit_title).collect();
    let whose = crate::commands::answer::part_words(owner);
    format!(
        "{}\nyou answer {whose}: {}",
        question(&part.units, given),
        listing(&named)
    )
}

/// Why a proposal is due, in words.
fn due(reasons: &[Reason]) -> String {
    if reasons.is_empty() {
        return "no reason given".to_owned();
    }
    reasons
        .iter()
        .map(|reason| match &reason.link {
            Some(link) => format!("{}, {link}", reason.why),
            None => reason.why.clone(),
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// `claim`, a claim's name and version, without its version.
fn unversioned(claim: &str) -> &str {
    match claim.rsplit_once('@') {
        Some((name, version)) if version.chars().all(|c| c.is_ascii_hexdigit()) => name,
        _ => claim,
    }
}

/// What the link of a reason begins with that says what a unit lacks which
/// has started, and whose words no proposal changes.
pub(crate) const MISSING_FOR: &str = "Missing for ";

/// What `reason` says that a started unit lacks, or none.
fn lacks(reason: &Reason) -> Option<&str> {
    reason.link.as_deref()?.strip_prefix(MISSING_FOR)
}

/// Why the plan is asked for, in plain words, on the sheet's one line; none
/// where no reason is given. A claim stands by its name, with its version
/// where `full`.
fn why(reasons: &[Reason], full: bool) -> Option<String> {
    let said = |reason: &Reason| {
        let words = match reason.why.as_str() {
            "asked" => "it was asked for".to_owned(),
            "not-holding" => "a claim does not hold yet".to_owned(),
            "signal" => "a signal came in".to_owned(),
            "proposal-back" => "a proposal came back".to_owned(),
            "unit-back" => "a unit came back".to_owned(),
            other => title(other),
        };
        match &reason.link {
            Some(link) if full => format!("{words}, {link}"),
            Some(link) => format!("{words}, {}", unversioned(link)),
            None => words,
        }
    };
    let reasons = reasons.iter().filter(|reason| lacks(reason).is_none());
    let said: Vec<String> = reasons.map(said).collect();
    (!said.is_empty()).then(|| said.join("; "))
}

/// The intents that the units of `proposed` serve, by `purposes`, each once,
/// in the order of the units.
fn served(proposed: &Proposed, purposes: &BTreeMap<&str, Purpose>) -> Vec<Served> {
    let mut all: Vec<Served> = Vec::new();
    let units = proposed.units.iter();
    let each = units.filter_map(|unit| purposes.get(unit.id.as_str()));
    for intent in each.flat_map(|purpose| &purpose.intents) {
        if !all.iter().any(|held| held.intent == intent.intent) {
            all.push(intent.clone());
        }
    }
    all
}

/// What `intent` says the work is for, under `indent`: its words, and under
/// them its version, by which a person finds it in Boom.
fn purpose_line(indent: &str, intent: &Served, look: &Look<'_>) -> String {
    let cited = if look.full {
        intent.cited()
    } else {
        intent.intent.clone()
    };
    let words = match &intent.words {
        Some(words) => format!("{}\n{cited}", words.trim()),
        None => format!("the intent {cited}"),
    };
    under(&format!("{indent}for: "), &shown(&words), look.width)
}

/// Why a proposal is due, as JSON.
fn reasons_json(reasons: &[Reason]) -> Vec<Value> {
    reasons
        .iter()
        .map(|reason| json!({"why": reason.why, "link": reason.link}))
        .collect()
}

/// The sheet of the proposal `id` of `standing`, drawn as `look` says, with
/// its own columns `columns`, its claims' statements `statements`, its whole
/// answer or each part's newest, each checked, `answers`, and the acts on it
/// that the store passed over, `over`, as read by the copy whose client id
/// is `client`: none where `standing` holds no proposal `id`.
#[allow(clippy::too_many_arguments)]
pub fn drawn(
    standing: &Standing,
    id: &str,
    columns: &ProposalColumns,
    statements: &Statements,
    answers: &[&Signed],
    over: &[PassedOver],
    client: &str,
    look: &Look<'_>,
) -> Option<Answer> {
    let proposal = standing.proposal(id)?;
    let proposed = standing.proposed_with(id, proposal.last_change(), &statements.replaced)?;
    let plan = &standing.plan;
    let (_, state_json) = state_words(proposal.state);
    let shown_parts = parts_shown(standing, proposal).map(|(_, parts)| parts);
    let asked = head(
        proposal,
        &proposed,
        shown_parts.as_deref().unwrap_or_default(),
        look.answering,
    );
    let mut text = under("", &asked, look.width);
    if look.full {
        let by = columns
            .place
            .as_deref()
            .map_or_else(|| "no place".to_owned(), |place| format!("place {place}"));
        match columns.point {
            Some(point) if point > 0 || columns.place.is_some() => {
                text.push_str(&format!("made by {by}, after {point} events\n"));
            }
            None if columns.place.is_some() => text.push_str(&format!("made by {by}\n")),
            _ => {}
        }
    }
    if let Some(why) = why(&columns.reasons, look.full) {
        text.push_str(&under("why: ", &shown(&why), look.width));
    }
    let purposes: BTreeMap<&str, Purpose> = proposed
        .units
        .iter()
        .map(|unit| {
            let given = &statements.intents;
            let purpose = given.of_proposed(proposal, &unit.id, &unit.claims);
            (unit.id.as_str(), purpose)
        })
        .collect();
    let serves = served(&proposed, &purposes);
    let owners = standing.owners_of(id, &statements.intents.of_claims(), &statements.owners)?;
    if let Some(owner) = &owners.owner {
        text.push_str(&under("wanted by: ", owner, look.width));
    }
    for intent in &serves {
        text.push_str(&purpose_line("", intent, look));
    }
    for lacks in columns.reasons.iter().filter_map(lacks) {
        text.push_str(&under("! missing for ", &shown(lacks), look.width));
    }
    let mut drawing = Drawing {
        proposed: &proposed,
        plan,
        statements,
        purposes: &purposes,
        // Where each unit is for all of it, the lines at the top say so.
        are_alike: purposes
            .values()
            .all(|purpose| purpose.intents.len() == serves.len()),
        look,
        column: proposed
            .units
            .iter()
            .map(|unit| {
                let indent = if unit.bolt.is_some() { 6 } else { 4 };
                let ends = indent + unit_title(unit).chars().count();
                (ends, ends + 3 + kind_words(unit).chars().count())
            })
            // A title too long to stand beside its kind sets no column.
            .filter(|(_, whole)| *whole <= look.width)
            .map(|(ends, _)| ends)
            .max()
            .unwrap_or_default(),
        cut: false,
    };

    let mut sections = Vec::new();
    for repository in &proposal.repositories {
        text.push_str(&format!("\n{repository}\n"));
        let mut bolts = Vec::new();
        for shown in bolts_of(&proposed, repository) {
            let is_new = shown.is == BoltIs::New;
            let units: Vec<&ProposedUnit> = proposed
                .units
                .iter()
                .filter(|unit| {
                    unit.repository == *repository && unit.bolt.as_ref() == Some(&shown.bolt)
                })
                .collect();
            let goal = if shown.goal.is_empty() {
                title(&shown.name)
            } else {
                shown.goal.clone()
            };
            text.push_str(&under("  ", &goal, look.width));
            if look.full {
                let made = if is_new { "new" } else { "open" };
                let named = format!("{}, {made}, {}", shown.name, shown.bolt);
                text.push_str(&under("    bolt: ", &named, look.width));
                if standing.owner(&shown.bolt).is_some() {
                    let owner = owner_words(standing, &shown.bolt, repository);
                    text.push_str(&under("    ", &owner, look.width));
                }
            } else {
                let made = if is_new { "new" } else { "open already" };
                text.push_str(&format!("    {made}\n"));
            }
            let held = plan.bolt(&shown.bolt);
            if held.and_then(|bolt| bolt.policy) == Some(Policy::Manual) {
                text.push_str("    Waits for your send.\n");
            } else if !held.is_some_and(|bolt| bolt.held) {
                text.push_str(&under("    ", BY_ITSELF, look.width));
            }
            for unit in &units {
                text.push_str(&drawing.unit("    ", unit));
            }
            for to in &shown.moves {
                let moves = if to.units.len() == 1 { "moves" } else { "move" };
                let to_bolt = to
                    .name
                    .as_deref()
                    .map_or_else(|| "no bolt".to_owned(), title);
                let line = format!("{} {moves} to {to_bolt}", counted(to.units.len(), "unit"));
                text.push_str(&under("    ", &line, look.width));
            }
            bolts.push(json!({
                "bolt": shown.bolt,
                "name": shown.name,
                "goal": shown.goal,
                "new": is_new,
                "owner": owner_json(standing, &shown.bolt),
                "units": units_json(&proposed, plan, &purposes, &units),
            }));
        }
        let no_bolt: Vec<&ProposedUnit> = proposed
            .units
            .iter()
            .filter(|unit| unit.repository == *repository && unit.bolt.is_none())
            .collect();
        for unit in &no_bolt {
            text.push_str(&drawing.unit("  ", unit));
            if unit.does != Does::Drop {
                text.push_str(&under("      ", BY_ITSELF, look.width));
            }
        }
        sections.push(json!({
            "repository": repository,
            "bolts": bolts,
            "no_bolt": units_json(&proposed, plan, &purposes, &no_bolt),
        }));
    }

    if let (Some(why), true) = (&statements.unsaid, look.full) {
        text.push_str(&format!("\nboom gave no statement of some claims: {why}\n"));
    }
    if let (Some(why), true) = (&statements.unowned, look.full) {
        text.push_str(&format!("\nboom did not say who wanted this: {why}\n"));
    }

    let parts = shown_parts.map(|parts| {
        let (words, json): (Vec<String>, Vec<Value>) = parts
            .iter()
            .map(|part| {
                let mut of = owners.parts.iter();
                let of = of.find(|of| of.part == part.part.owner);
                part_of(part, of, answers, look, parts.len() > 1)
            })
            .unzip();
        // One part of no owner with no answer says what the head says.
        let says = |part: &PartStanding| part.part.owner.is_some() || part.answer.is_some();
        // With several owners each sheet gives each part. Of one part the
        // short sheet gives what its first line does not say: an answer that
        // no longer stands, its notes, or a signature that is refused.
        let more = parts
            .iter()
            .any(|part| part.answer.is_some() && !part.stands)
            || answers.iter().any(|answer| tells(answer));
        if parts.len() > 1 || more || (look.full && parts.iter().any(says)) {
            text.push_str(&format!("\nparts:\n{}", words.concat()));
        }
        json
    });

    if look.full && !proposal.changes.is_empty() {
        text.push_str("\nchanges:\n");
        for change in &proposal.changes {
            let written = serde_json::to_string(&change.change).unwrap_or_default();
            text.push_str(&under(
                &format!("  {}   ", change.number),
                &written,
                look.width,
            ));
        }
    }
    let changes: Vec<Value> = proposal
        .changes
        .iter()
        .map(|change| json!({"number": change.number, "change": change.change}))
        .collect();
    let whole = answers.iter().find(|answer| !answer.is_of_a_part());
    let answer = whole.map(|answer| {
        let (words, json) = answer_of(answer, look);
        if look.full || tells(answer) {
            text.push_str(&format!("\n{words}"));
        }
        json
    });
    let section = passed::section(over, Some(plan), client);
    if look.full || over.is_empty() {
        text.push_str(&section.text);
    } else {
        // A number of the log is for the full sheet.
        text.push_str("\npassed over\n");
        for act in over {
            let act = passed::unnumbered(act, Some(plan), client);
            text.push_str(&format!("  {act}"));
        }
    }
    text.push('\n');
    if drawing.cut {
        text.push_str(&under("", MORE, look.width));
        text.push_str(&format!("  {}\n\n", look.every));
    }
    text.push_str(&format!("{id}\n"));
    let mut json = json!({
        "proposal": id,
        "state": state_json,
        "repositories": proposal.repositories,
        "place": columns.place,
        "point": columns.point,
        "reasons": reasons_json(&columns.reasons),
        "owner": owners.owner,
        "unowned": statements.unowned,
        "intents": serves.iter().map(Served::json).collect::<Vec<_>>(),
        "sections": sections,
        "bolt_changes": proposed.bolt_changes,
        "unit_changes": proposed.unit_changes,
        "statements": statements.said,
        "unsaid": statements.unsaid,
        "changes": changes,
        "answer": answer,
        "passed_over": section.json,
    });
    if let Some(parts) = parts {
        json["parts"] = json!(parts);
    }
    Some(Answer {
        text: shown(&text),
        json,
    })
}

/// What a bolt or a unit with no bolt does once its yes is given, where
/// nothing of it waits for a person.
pub(crate) const BY_ITSELF: &str = "Goes to main by itself once its checks pass.";

/// What stands over the command that prints every word, on a sheet that
/// leaves some out, a rule's statement among them.
const MORE: &str = "The agents get more words than are shown here. To read them all:";

/// Whether the short sheet gives `answer`: it has notes.
fn tells(answer: &Signed) -> bool {
    let notes = answer.args["notes"].as_str().unwrap_or_default();
    !notes.trim().is_empty()
}

/// `text` with no character that a terminal obeys or that turns the text
/// around: an agent wrote the words, and a person signs what they see.
pub(crate) fn shown(text: &str) -> String {
    let hides = |c: char| {
        (c.is_control() && !matches!(c, '\n' | '\t'))
            || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    };
    text.chars().filter(|c| !hides(*c)).collect()
}

/// One part of the sheet's section of parts, in words and as JSON: its
/// owner, its state, by `of` the member who wanted its work, its intents, its bolts and units by name, and its
/// newest answer, with whether it stands and, from `logged`, the log's
/// arguments of each part's newest answer, its notes and its key's
/// fingerprint. The short sheet, by
/// `look`, gives the owner and the state, the units by their titles where
/// the part is one of `several`, an answer that no longer stands, and its
/// notes.
fn part_of(
    part: &PartStanding,
    of: Option<&PartOwner>,
    logged: &[&Signed],
    look: &Look<'_>,
    several: bool,
) -> (String, Value) {
    let (width, full) = (look.width, look.full);
    let owner = part.part.owner.as_deref();
    let (state, state_json) = part_state_words(part.state);
    let bolts: Vec<String> = part
        .part
        .bolts
        .iter()
        .map(|bolt| bolt.name.clone())
        .collect();
    let units: Vec<String> = part
        .part
        .units
        .iter()
        .map(|unit| {
            if full {
                unit.name.clone()
            } else {
                unit_title(unit)
            }
        })
        .collect();
    let mut text = format!(
        "  {}   {state}\n",
        crate::commands::answer::part_words(owner)
    );
    let wanted_by = of.and_then(|of| of.owner.as_deref());
    if let (Some(member), true) = (wanted_by, several) {
        text.push_str(&under("    wanted by: ", member, width));
    }
    for (label, items) in [
        ("intents", &part.part.intents),
        ("bolts", &bolts),
        ("units", &units),
    ] {
        if !full && (label != "units" || !several) {
            continue;
        }
        text.push_str(&under(&format!("    {label}: "), &items.join(", "), width));
    }
    let answer = part.answer.as_ref().map(|answer| {
        let (word, _) = answer_word(answer.answer);
        let stands = if part.stands {
            "stands"
        } else {
            "no longer stands"
        };
        if full {
            text.push_str(&format!(
                "    answer: {word}, reading its changes up to {}, {stands}\n",
                answer.changes
            ));
        } else if !part.stands {
            text.push_str(&format!("    answer: {word}, {stands}\n"));
        }
        let logged = logged
            .iter()
            .find(|each| each.is_of_a_part() && each.args["owner"].as_str() == owner);
        let mut json = json!({
            "answer": answer.answer,
            "changes": answer.changes,
            "stands": part.stands,
            "notes": null,
            "key": null,
        });
        if let Some(signed) = logged {
            let Signed { args, key, .. } = signed;
            let notes = args["notes"].as_str().unwrap_or_default();
            text.push_str(&under("    notes: ", notes, width));
            if full {
                text.push_str(&signed_by("    ", signed));
            }
            json["notes"] = json!(notes);
            json["key"] = json!(key);
        }
        json
    });
    let json = json!({
        "owner": owner,
        "wanted_by": wanted_by,
        "wanted": of.map(|of| &of.intents),
        "intents": part.part.intents,
        "bolts": part.part.bolts.iter().map(|bolt| json!({"bolt": bolt.bolt, "name": bolt.name})).collect::<Vec<_>>(),
        "units": part.part.units.iter().map(|unit| json!({"id": unit.id, "name": unit.name, "does": unit.does})).collect::<Vec<_>>(),
        "state": state_json,
        "answer": answer,
    });
    (text, json)
}

/// An answer in words and as its JSON's word.
fn answer_word(answer: Given) -> (&'static str, &'static str) {
    match answer {
        Given::Approved => ("approved", "approved"),
        Given::SentBack => ("sent back", "sent-back"),
        Given::Dropped => ("dropped", "dropped"),
    }
}

/// `sheet` with what a member is told of the drive's ledger as its first
/// lines, why no answer counts on the drive now and from when the ledger is,
/// and in its JSON as `unread_ledger` and `ledger_as_last_read`; as it is
/// where the ledger was read just now, and to its end.
pub fn with_ledger(mut sheet: Answer, told: &Told, width: usize) -> Answer {
    sheet.text.insert_str(0, &ledger_lines(told, width));
    told.put(&mut sheet.json);
    sheet
}

/// What a member is told of the drive's ledger, each on a line of its own that
/// begins with `!`.
pub fn ledger_lines(told: &Told, width: usize) -> String {
    let lines = told.lines().into_iter();
    lines
        .map(|line| under("! ", &shown(&line), width))
        .collect()
}

/// The sheet of the proposal `id` that the store never took: its id marked
/// passed over, and the acts passed over that name it, `over`, as read by
/// the copy whose client id is `client`
/// (each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows).
pub fn never_taken(id: &str, over: &[PassedOver], plan: &Plan, client: &str) -> Answer {
    let section = passed::section(over, Some(plan), client);
    Answer {
        text: format!("proposal {id}   passed over, never taken\n{}", section.text),
        json: json!({
            "proposal": id,
            "state": "passed-over",
            "passed_over": section.json,
        }),
    }
}

/// The line of the full sheet that names the key of an answer, which the
/// store took, by its fingerprint, and whether nothing can judge it; nothing
/// where no key is known.
fn signed_by(before: &str, signed: &Signed) -> String {
    let verifies = signed.not_judged.as_ref().map_or_else(
        || "the signature verifies".to_owned(),
        |why| format!("nothing says whether it counts, as {why}"),
    );
    let key = signed.key.as_ref();
    key.map_or_else(String::new, |key| {
        format!("{before}signed by {key}: {verifies}\n")
    })
}

/// A whole proposal's answer as the store's log holds it, in words and as
/// JSON: the answer, the changes that it read, its notes, and the SHA-256
/// fingerprint of the key that signed it. The short sheet, by `look`, gives
/// the answer and its notes.
fn answer_of(signed: &Signed, look: &Look<'_>) -> (String, Value) {
    let Signed { args, key, .. } = signed;
    let answer = args["answer"].as_str().unwrap_or_default();
    let changes = args["changes"].as_i64().unwrap_or_default();
    let notes = args["notes"].as_str().unwrap_or_default();
    let (reading, by) = if look.full {
        (
            format!(", reading its changes up to {changes}"),
            signed_by("", signed),
        )
    } else {
        (String::new(), String::new())
    };
    let text = format!(
        "answer: {}{reading}\n{}{by}",
        answer.replace('-', " "),
        under("notes: ", notes, look.width)
    );
    let json = json!({
        "answer": answer,
        "changes": changes,
        "notes": notes,
        "key": key,
    });
    (text, json)
}

/// A proposal's line in a list: its id, its state, the repositories that
/// it covers, how many units it adds, changes, moves and drops, why it is
/// due, and each of its parts with its owner and its state.
pub fn listed(standing: &Standing, proposal: &Proposal, columns: &ProposalColumns) -> Answer {
    let units = standing
        .proposed(&proposal.proposal, proposal.last_change())
        .map(|proposed| proposed.units)
        .unwrap_or_default();
    let counted = |does: Does| units.iter().filter(|unit| unit.does == does).count();
    let (adds, changes, moves, drops) = (
        counted(Does::Add),
        counted(Does::Change),
        counted(Does::Move),
        counted(Does::Drop),
    );
    let (state, state_json) = state_words(proposal.state);
    let parts = parts_shown(standing, proposal).map_or_else(Vec::new, |(_, parts)| parts);
    let parts_text: Vec<String> = parts
        .iter()
        .map(|part| {
            format!(
                "{} {}",
                owner_named(part.part.owner.as_deref()),
                part_state_words(part.state).0
            )
        })
        .collect();
    let parts_json: Vec<Value> = parts
        .iter()
        .map(|part| json!({"owner": part.part.owner, "state": part_state_words(part.state).1}))
        .collect();
    let parts_words = if parts_text.is_empty() {
        String::new()
    } else {
        format!("   parts: {}", parts_text.join(", "))
    };
    let text = format!(
        "{}   {state}   {}   adds {adds}, changes {changes}, moves {moves}, drops {drops}   due: {}{parts_words}\n",
        proposal.proposal,
        proposal.repositories.join(", "),
        due(&columns.reasons)
    );
    Answer {
        text,
        json: json!({
            "proposal": proposal.proposal,
            "state": state_json,
            "repositories": proposal.repositories,
            "adds": adds,
            "changes": changes,
            "moves": moves,
            "drops": drops,
            "reasons": reasons_json(&columns.reasons),
            "parts": parts_json,
        }),
    }
}

/// Each bolt of `repository` that the sheet shows: those that the
/// proposal makes or names, in its order, then each bolt of the plan that
/// a unit of the proposal is in.
fn bolts_of<'a>(
    proposed: &'a Proposed,
    repository: &'a str,
) -> impl Iterator<Item = &'a BoltChange> {
    let is_shown = |bolt: &str| {
        let is_in = |unit: &ProposedUnit| unit.bolt.as_deref() == Some(bolt);
        proposed.bolts.iter().any(|named| named.bolt == bolt) || proposed.units.iter().any(is_in)
    };
    let bolts = proposed.bolt_changes.iter();
    bolts.filter(move |bolt| bolt.repository == repository && is_shown(&bolt.bolt))
}

/// The name of the unit `id`, as the proposal or the plan holds it, else
/// its id.
fn unit_name(proposed: &Proposed, plan: &Plan, id: &str) -> String {
    proposed
        .units
        .iter()
        .find(|unit| unit.id == id)
        .map(|unit| unit.name.clone())
        .or_else(|| plan.unit(id).map(|unit| unit.name.clone()))
        .unwrap_or_else(|| id.to_owned())
}

/// `unit` as the plan held it before the proposal, or none where it is new.
fn before<'a>(proposed: &'a Proposed, unit: &ProposedUnit) -> Option<&'a Unit> {
    proposed.unit_change(&unit.id)?.was.as_ref()
}

/// Where a unit that the proposal moves came from, or none where it does not
/// move it.
fn moved_from<'a>(proposed: &'a Proposed, unit: &ProposedUnit) -> Option<&'a CameFrom> {
    proposed.unit_change(&unit.id)?.from.as_ref()
}

/// What the proposal changes of a unit, in words; none where it does not
/// change it or nothing says how the plan held it.
fn changed(proposed: &Proposed, unit: &ProposedUnit) -> Vec<String> {
    let held = before(proposed, unit).filter(|_| unit.does == Does::Change);
    let Some(held) = held else {
        return Vec::new();
    };
    let mut said = Vec::new();
    let is_held = |name: &str, all: &[String]| all.iter().any(|claim| unversioned(claim) == name);
    let named = |of: &[String], but: &[String]| -> Vec<String> {
        let names = of.iter().map(|claim| unversioned(claim));
        let names = names.filter(|name| !is_held(name, but));
        names.map(str::to_owned).collect()
    };
    let rules = |names: &[String]| match names {
        [one] => format!("one rule more is kept by it, {one}"),
        several => format!(
            "{} rules more are kept by it, {}",
            several.len(),
            listing(several)
        ),
    };
    let more = named(&unit.claims, &held.claims);
    if !more.is_empty() {
        said.push(rules(&more));
    }
    let fewer = named(&held.claims, &unit.claims);
    if !fewer.is_empty() {
        said.push(format!("it no longer keeps {}", listing(&fewer)));
    }
    let newer = unit
        .claims
        .iter()
        .filter(|claim| is_held(unversioned(claim), &held.claims) && !held.claims.contains(claim));
    let newer: Vec<String> = newer.map(|claim| unversioned(claim).to_owned()).collect();
    if !newer.is_empty() {
        said.push(format!("it keeps the new version of {}", listing(&newer)));
    }
    let (was, is) = (missing(&held.words), missing(&unit.words));
    if was.1.trim() != is.1.trim() {
        said.push("its words are new".to_owned());
    }
    if is.0.iter().any(|thing| !was.0.contains(thing)) {
        said.push("its agent asks first for what is missing".to_owned());
    } else if is.0.len() < was.0.len() {
        said.push("less is missing".to_owned());
    }
    if held.kind != unit.kind {
        said.push(format!("it was a {}", held.kind));
    }
    if held.points != unit.points {
        said.push(format!("it had {}", counted(held.points as usize, "point")));
    }
    if held.waits != unit.waits {
        said.push("it comes after other work".to_owned());
    }
    said
}

/// The mark of what the proposal does to a unit.
fn mark(does: Does) -> &'static str {
    match does {
        Does::Add => "+",
        Does::Change => "~",
        Does::Move => ">",
        Does::Drop => "-",
    }
}

/// A name in plain words.
pub(crate) fn title(name: &str) -> String {
    name.replace('-', " ")
}

/// How many characters the first line of a unit's words has at most, as its
/// title.
const TITLE: usize = 72;

/// The title that `words`, a unit's words after what they say is missing,
/// open with, and the words after it: their first line, where an empty line follows it and it is of
/// [`TITLE`] characters at most; else none, and all of them.
fn opened(words: &str) -> (Option<&str>, &str) {
    let split = words.split_once('\n').and_then(|(first, rest)| {
        let (blank, body) = rest.split_once('\n').unwrap_or((rest, ""));
        let first = first.trim();
        let opens = !first.is_empty() && first.chars().count() <= TITLE && blank.trim().is_empty();
        opens.then_some((Some(first), body))
    });
    split.unwrap_or((None, words))
}

/// The title of a unit by its words, else by its name in plain words.
pub(crate) fn title_of(words: &str, name: &str) -> String {
    let words = shown(words);
    opened(missing(&words).1)
        .0
        .map_or_else(|| title(name), str::to_owned)
}

/// The title of `unit`.
fn unit_title(unit: &ProposedUnit) -> String {
    title_of(&unit.words, &unit.name)
}

/// The title of the unit `id`, as the proposal leaves it, else as `plan`
/// holds it, else its id.
fn title_by_id(proposed: &Proposed, plan: &Plan, id: &str) -> String {
    let touched = proposed.units.iter().find(|unit| unit.id == id);
    touched
        .map(unit_title)
        .or_else(|| plan.unit(id).map(|unit| title_of(&unit.words, &unit.name)))
        .unwrap_or_else(|| id.to_owned())
}

/// `words` after `lead`, broken between two words where a line would pass
/// `width` columns, each line under the start of the first and its own
/// indent. A word longer than a line stands whole on its own.
pub(crate) fn under(lead: &str, words: &str, width: usize) -> String {
    let indent = " ".repeat(lead.chars().count());
    let mut lead = lead;
    let mut text = String::new();
    for line in words.lines() {
        let own = &line[..line.len() - line.trim_start().len()];
        let mut rest = line.trim();
        loop {
            let room = width.saturating_sub(indent.len() + own.chars().count());
            // Where the character past the room starts, if the rest passes it.
            let piece = match rest.char_indices().nth(room) {
                None => rest,
                Some((past, next)) => {
                    let fits = if next.is_whitespace() {
                        Some(past)
                    } else {
                        rest[..past].rfind(char::is_whitespace)
                    };
                    let end = fits.or_else(|| rest.find(char::is_whitespace));
                    &rest[..end.unwrap_or(rest.len())]
                }
            };
            text.push_str(format!("{lead}{own}{}", piece.trim_end()).trim_end());
            text.push('\n');
            lead = &indent;
            rest = rest[piece.len()..].trim_start();
            if rest.is_empty() {
                break;
            }
        }
    }
    text
}

/// The first two lines of `text`, blank lines aside, the second ending with
/// `...` within `width` columns where there is more; none where there is no
/// more.
fn first_two(text: &str, width: usize) -> Option<String> {
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let (first, second) = (lines.next()?, lines.next()?);
    lines.next()?;
    Some(format!("{first}\n{}\n", ended(second, width)))
}

/// `line` ending with `...` within `width` columns, cut between two words.
fn ended(mut line: &str, width: usize) -> String {
    while line.chars().count() + 3 > width {
        match line.rsplit_once(char::is_whitespace) {
            Some((kept, _)) if !kept.trim().is_empty() => line = kept.trim_end(),
            _ => break,
        }
    }
    format!("{}...", line.trim_end_matches(['.', ',', ';', ':']))
}

/// The first two sentences of `text`, or all of it where it has no more. A
/// sentence ends at its mark before a space, or at an empty line.
fn two_sentences(text: &str) -> &str {
    let text = text.trim();
    let mut start = 0;
    let mut ended = 0;
    for (at, c) in text.char_indices() {
        let past = at + c.len_utf8();
        let end = match c {
            '.' | '!' | '?' => {
                let rest = text[past..].trim_start_matches(['"', '\'', ')', '`', '*', '”', '’']);
                let ends = rest.starts_with(char::is_whitespace);
                ends.then(|| text.len() - rest.len())
            }
            '\n' => {
                let next = text[past..].lines().next().unwrap_or_default();
                next.trim().is_empty().then_some(at)
            }
            _ => None,
        };
        let Some(end) = end.filter(|end| *end > start && !text[start..*end].trim().is_empty())
        else {
            continue;
        };
        ended += 1;
        if ended == 2 {
            return &text[..end];
        }
        start = end;
    }
    text
}

/// `text` with no empty line.
fn with_no_empty_line(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    lines.join("\n")
}

/// A unit's words, read as what they say is missing, its title, and the
/// words after both.
struct Words {
    missing: Vec<String>,
    title: String,
    body: String,
}

impl Words {
    fn of(words: &str, name: &str) -> Words {
        let all = shown(words);
        let (lacks, rest) = missing(&all);
        Words {
            missing: lacks.into_iter().map(str::to_owned).collect(),
            title: title_of(words, name),
            body: opened(rest).1.to_owned(),
        }
    }
}

/// The words of `unit` as the plan held it before the proposal, where `unit`
/// gives it another title or other words, what is missing among them.
fn words_before(proposed: &Proposed, unit: &ProposedUnit) -> Option<Words> {
    let held = before(proposed, unit)?;
    let was = Words::of(&held.words, &held.name);
    let differs = held.words.trim() != unit.words.trim() || was.title != unit_title(unit);
    differs.then_some(was)
}

/// A unit's kind and its points, in words, and what the proposal does to a
/// unit that the plan holds.
fn kind_words(unit: &ProposedUnit) -> String {
    let does = match unit.does {
        Does::Add => "",
        Does::Change => "   changed",
        Does::Move => "   moved",
        Does::Drop => "   dropped",
    };
    let points = counted(unit.points as usize, "point");
    format!("{}, {points}{does}", unit.kind)
}

/// What each unit of a sheet is drawn with.
struct Drawing<'a> {
    proposed: &'a Proposed,
    plan: &'a Plan,
    statements: &'a Statements,
    /// What each unit is for, by its id.
    purposes: &'a BTreeMap<&'a str, Purpose>,
    /// Whether every unit is for each intent that the sheet names.
    are_alike: bool,
    look: &'a Look<'a>,
    /// The column that the longest title ends at, past which each unit's
    /// kind stands.
    column: usize,
    /// Whether the sheet leaves out some of a unit's words or its rules'
    /// statements.
    cut: bool,
}

impl Drawing<'_> {
    /// `unit` under `indent`: a line for each thing that its words say is
    /// missing, then its mark, title, kind and points on a line, and under
    /// them its words, what the proposal changes of it, where it moved from,
    /// what it comes after and its rules.
    fn unit(&mut self, indent: &str, unit: &ProposedUnit) -> String {
        let (width, full) = (self.look.width, self.look.full);
        let lead = format!("{indent}{} ", mark(unit.does));
        let now = Words::of(&unit.words, &unit.name);
        let named = &now.title;
        let kind = kind_words(unit);
        let row = format!("{lead}{named}");
        let row = format!("{row:<column$}   {kind}", column = self.column);
        let mut text = String::new();
        for thing in &now.missing {
            text.push_str(&under(&format!("{indent}! missing: "), thing, width));
        }
        if row.chars().count() <= width {
            text.push_str(&format!("{row}\n"));
        } else {
            text.push_str(&under(&lead, &format!("{named}\n{kind}"), width));
        }
        let indent = format!("{indent}    ");
        let labelled =
            |label: &str, words: &str| under(&format!("{indent}{label}: "), words, width);
        if full {
            text.push_str(&labelled("unit", &format!("{}, {}", unit.name, unit.id)));
        }
        let before = words_before(self.proposed, unit);
        let compared = before.and_then(|was| self.change(&was, &now));
        if let Some(Change::Shown { was, now }) = &compared {
            text.push_str(&labelled("was", was));
            text.push_str(&labelled("now", now));
        } else {
            let words = under(&indent, &now.body, width);
            match first_two(&words, width) {
                Some(two) if !full => {
                    self.cut = true;
                    text.push_str(&two);
                }
                _ if full => text.push_str(&words),
                // An empty line between two lines says nothing.
                _ => words
                    .lines()
                    .filter(|line| !line.is_empty())
                    .for_each(|line| text.push_str(&format!("{line}\n"))),
            }
            if matches!(compared, Some(Change::Past)) {
                text.push_str(&under(
                    &indent,
                    "The change is further on in its words.",
                    width,
                ));
            }
        }
        if let (Some(purpose), false) = (self.purposes.get(unit.id.as_str()), self.are_alike) {
            for intent in &purpose.intents {
                let named = intent.words.as_deref().unwrap_or(&intent.intent);
                text.push_str(&labelled("for", &shown(named)));
            }
        }
        let changed = changed(self.proposed, unit);
        if !changed.is_empty() {
            text.push_str(&labelled("changed", &changed.join("; ")));
        }
        if let Some(CameFrom { name: from, .. }) = moved_from(self.proposed, unit) {
            let from = from.as_deref().map_or_else(|| "no bolt".to_owned(), title);
            text.push_str(&labelled("from", &from));
        }
        let waits: Vec<String> = unit
            .waits
            .iter()
            .map(|id| title_by_id(self.proposed, self.plan, id))
            .collect();
        if !waits.is_empty() {
            text.push_str(&labelled("after", &waits.join(", ")));
        }
        if full {
            for claim in &unit.claims {
                text.push_str(&labelled("rule", claim));
                if let Some(statement) = self.statements.said.get(claim) {
                    text.push_str(&under(&format!("{indent}    "), statement, width));
                }
            }
        } else if !unit.claims.is_empty() {
            self.cut = true;
            let names: Vec<&str> = unit.claims.iter().map(|claim| unversioned(claim)).collect();
            text.push_str(&labelled("rules", &names.join(", ")));
        }
        text
    }

    /// What the proposal changes of a unit's words, from `was` to `now`: whole
    /// on the full sheet, else the title and the first two sentences, each
    /// where it changed. Where only what is missing changed, the short sheet
    /// has nothing to compare: what is missing now stands above the unit, and
    /// the line of what changed says the rest.
    fn change(&mut self, was: &Words, now: &Words) -> Option<Change> {
        if self.look.full {
            let is_lacking = was.missing != now.missing;
            let whole = |words: &Words| {
                let lacks = words.missing.iter().filter(|_| is_lacking);
                let lacks: String = lacks.map(|thing| format!("{MISSING}{thing}\n")).collect();
                format!("{lacks}{}\n\n{}", words.title, words.body.trim())
            };
            return Some(Change::Shown {
                was: whole(was),
                now: whole(now),
            });
        }
        let is_retitled = was.title != now.title;
        if !is_retitled && was.body.trim() == now.body.trim() {
            return None;
        }
        let (before, after) = (two_sentences(&was.body), two_sentences(&now.body));
        let is_reworded = before != after;
        // Words that stay as they were are left out under a new title.
        let is_whole = before == was.body.trim() && after == now.body.trim() && is_reworded;
        self.cut |= !is_whole;
        if !is_retitled && !is_reworded {
            return Some(Change::Past);
        }
        let side = |title: &str, sentences: &str| {
            let title = is_retitled.then(|| title.to_owned());
            let sentences = Some(with_no_empty_line(sentences))
                .filter(|sentences| is_reworded && !sentences.is_empty());
            let lines: Vec<String> = title.into_iter().chain(sentences).collect();
            if lines.is_empty() {
                "no words".to_owned()
            } else {
                lines.join("\n")
            }
        };
        Some(Change::Shown {
            was: side(&was.title, before),
            now: side(&now.title, after),
        })
    }
}

/// What a sheet shows of the change of a unit's words.
enum Change {
    /// The words as they were and as they are now.
    Shown { was: String, now: String },
    /// The change is past what the short sheet gives.
    Past,
}

/// `units` as JSON, each unit that a unit waits for by its id and its
/// name, the intents that it serves by `purposes`, each moved unit with where
/// it came from, and each unit whose title or words the proposal changes with
/// those that the plan held.
fn units_json(
    proposed: &Proposed,
    plan: &Plan,
    purposes: &BTreeMap<&str, Purpose>,
    units: &[&ProposedUnit],
) -> Vec<Value> {
    units
        .iter()
        .map(|unit| {
            let comes_after: Vec<Value> = unit
                .waits
                .iter()
                .map(|id| json!({"id": id, "name": unit_name(proposed, plan, id)}))
                .collect();
            let from = moved_from(proposed, unit);
            let purpose = purposes.get(unit.id.as_str());
            let intents = purpose.into_iter().flat_map(|purpose| &purpose.intents);
            let was = before(proposed, unit)
                .filter(|_| words_before(proposed, unit).is_some())
                .map(|held| json!({"name": held.name, "words": held.words}));
            json!({
                "does": unit.does,
                "id": unit.id,
                "name": unit.name,
                "kind": unit.kind,
                "words": unit.words,
                "missing": missing(&unit.words).0,
                "changed": changed(proposed, unit),
                "points": unit.points,
                "claims": unit.claims,
                "intents": intents.map(|each| &each.intent).collect::<Vec<_>>(),
                "waits": comes_after,
                "moved_from": from,
                "was": was,
            })
        })
        .collect()
}

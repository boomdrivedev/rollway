//! A proposal's sheet, drawn by code from the proposal as its changes
//! leave it and from the plan: how much waits for a yes and its id, its
//! place and its point, why it is due, then a section for each repository with its bolts, new
//! or open, each with its owner, their units and its chores, each unit
//! marked with what the proposal does to it, then a section of its parts,
//! each with its owner, intents, bolts, units, state and newest answer,
//! then its changes in order, its answer, and the acts on it that the
//! store passed over. A line that would say nothing is left out: no place
//! and no event before it, no owner recorded, one part of no owner with no
//! answer, and no change. The JSON keeps each
//! (a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources;
//! work-takes-the-owner-of-the-intent-it-comes-from;
//! a-proposal-takes-a-yes-for-each-owners-part;
//! each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows).
//!
//! `+` marks a unit that the proposal adds, `~` one that it changes, `>`
//! one that it moves, naming the bolt that the plan holds it in, and `-`
//! one that it drops. Under a unit stand its words, whole, and each of its
//! claims by its name and its version, with its statement, which a
//! proposal does not hold and `boom show` gives.

use std::collections::{BTreeMap, BTreeSet};

use rollway_rules::{
    Does, PartStanding, PartState, Plan, Proposal, ProposalState, Proposed, ProposedUnit, Standing,
};
use serde_json::{json, Value};

use crate::boom;
use crate::commands::plan::{columns, owner_json, owner_words, points_words, waits_words};
use crate::commands::{Answer, Host};
use crate::passed;
use crate::store::acts::Signed;
use crate::store::tables::{PassedOver, ProposalColumns, Reason};

/// The statement of each claim that a proposal's units name, by its
/// version, as Boom gives it, and why one is missing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Statements {
    pub said: BTreeMap<String, String>,
    /// Why Boom gave none for a claim, the first time.
    pub unsaid: Option<String>,
}

impl Statements {
    /// The statements that the host's `boom` gives for the claims of the
    /// proposal `id` of `standing`. It is asked no more once it does not
    /// run, so a Boom that hangs costs one try.
    pub fn of(host: &Host, standing: &Standing, id: &str) -> Statements {
        let last = standing.proposal(id).map(|proposal| proposal.last_change());
        let proposed = last.and_then(|last| standing.proposed(id, last));
        let units = proposed.iter().flat_map(|proposed| &proposed.units);
        let claims: BTreeSet<&String> = units.flat_map(|unit| &unit.claims).collect();
        let mut statements = Statements::default();
        for claim in claims {
            match boom::statement(&*host.run, claim, host.store.drive().as_str()) {
                Ok(statement) => {
                    statements.said.insert(claim.clone(), statement);
                }
                Err(boom::Unsaid::Refused(why)) => {
                    statements.unsaid.get_or_insert(why);
                }
                Err(boom::Unsaid::NoAnswer(why)) => {
                    statements.unsaid.get_or_insert(why);
                    break;
                }
            }
        }
        statements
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

/// The head of the sheet of `proposal`, read as `proposed`, in words: how
/// many units on how many bolts in how many repositories wait for a yes, or
/// how they were answered.
fn head(proposal: &Proposal, proposed: &Proposed) -> String {
    let counted = |count: usize, one: &str, more: &str| {
        format!("{count} {}", if count == 1 { one } else { more })
    };
    let bolts: BTreeSet<&String> = proposed
        .units
        .iter()
        .filter_map(|unit| unit.bolt.as_ref())
        .chain(proposed.bolts.iter().map(|bolt| &bolt.bolt))
        .collect();
    let units = proposed.units.len();
    let mut words = counted(units, "unit", "units");
    if !bolts.is_empty() {
        words.push_str(&format!(" on {}", counted(bolts.len(), "bolt", "bolts")));
    }
    let repositories = counted(proposal.repositories.len(), "repository", "repositories");
    words.push_str(&format!(" in {repositories}"));
    match proposal.state {
        ProposalState::Waiting if units == 1 => words.push_str(" waits for your yes"),
        ProposalState::Waiting => words.push_str(" wait for your yes"),
        state => words.push_str(&format!(", {}", state_words(state).0)),
    }
    words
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

/// Why a proposal is due, as JSON.
fn reasons_json(reasons: &[Reason]) -> Vec<Value> {
    reasons
        .iter()
        .map(|reason| json!({"why": reason.why, "link": reason.link}))
        .collect()
}

/// The sheet of the proposal `id` of `standing`, its words `width` columns wide, with its own columns
/// `columns`, its claims' statements `statements`, its whole answer or each part's
/// newest, each checked, `answers`, and at its end the acts on it that the store passed
/// over, `over`, as read by the copy whose client id is `client`: none where `standing` holds no proposal `id`.
#[allow(clippy::too_many_arguments)]
pub fn drawn(
    standing: &Standing,
    id: &str,
    columns: &ProposalColumns,
    statements: &Statements,
    answers: &[&Signed],
    over: &[PassedOver],
    client: &str,
    width: usize,
) -> Option<Answer> {
    let proposal = standing.proposal(id)?;
    let proposed = standing.proposed(id, proposal.last_change())?;
    let plan = &standing.plan;
    let (_, state_json) = state_words(proposal.state);
    let mut text = under("", &format!("{}   {id}", head(proposal, &proposed)), width);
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
    text.push_str(&under(
        "",
        &format!("due: {}", due(&columns.reasons)),
        width,
    ));
    text.push('\n');

    let mut sections = Vec::new();
    for repository in &proposal.repositories {
        text.push_str(&format!("{repository}\n"));
        let mut bolts = Vec::new();
        for shown in bolts_of(&proposed, plan, repository) {
            let units: Vec<&ProposedUnit> = proposed
                .units
                .iter()
                .filter(|unit| {
                    unit.repository == *repository && unit.bolt.as_ref() == Some(&shown.id)
                })
                .collect();
            let made = if shown.new { "new" } else { "open" };
            text.push_str(&format!("  bolt {}   {made}\n", shown.name));
            if !shown.goal.is_empty() {
                text.push_str(&under("    ", &format!("goal: {}", shown.goal), width));
            }
            if standing.owner(&shown.id).is_some() {
                let owner = owner_words(standing, &shown.id, repository);
                text.push_str(&under("    ", &owner, width));
            }
            text.push_str(&rows(&proposed, plan, &units, statements, width));
            bolts.push(json!({
                "bolt": shown.id,
                "name": shown.name,
                "goal": shown.goal,
                "new": shown.new,
                "owner": owner_json(standing, &shown.id),
                "units": units_json(&proposed, plan, &units),
            }));
        }
        let chores: Vec<&ProposedUnit> = proposed
            .units
            .iter()
            .filter(|unit| unit.repository == *repository && unit.bolt.is_none())
            .collect();
        if !chores.is_empty() {
            text.push_str("  chores\n");
            text.push_str(&rows(&proposed, plan, &chores, statements, width));
        }
        sections.push(json!({
            "repository": repository,
            "bolts": bolts,
            "chores": units_json(&proposed, plan, &chores),
        }));
    }

    if let Some(why) = &statements.unsaid {
        text.push_str(&format!("\nboom gave no statement of some claims: {why}\n"));
    }

    let parts = parts_shown(standing, proposal).map(|(_, parts)| {
        let (words, json): (Vec<String>, Vec<Value>) =
            parts.iter().map(|part| part_of(part, answers)).unzip();
        // One part of no owner with no answer says what the head says.
        let says = |part: &PartStanding| part.part.owner.is_some() || part.answer.is_some();
        if parts.len() > 1 || parts.iter().any(says) {
            text.push_str(&format!("\nparts:\n{}", words.concat()));
        }
        json
    });

    if !proposal.changes.is_empty() {
        text.push_str("\nchanges:\n");
        for change in &proposal.changes {
            let written = serde_json::to_string(&change.change).unwrap_or_default();
            text.push_str(&format!("  {}   {written}\n", change.number));
        }
    }
    let changes: Vec<Value> = proposal
        .changes
        .iter()
        .map(|change| json!({"number": change.number, "change": change.change}))
        .collect();
    let whole = answers.iter().find(|answer| !answer.is_of_a_part());
    let answer = whole.map(|answer| {
        let (words, json) = answer_of(answer);
        text.push('\n');
        text.push_str(&words);
        json
    });
    let section = passed::section(over, Some(plan), client);
    text.push_str(&section.text);
    let mut json = json!({
        "proposal": id,
        "state": state_json,
        "repositories": proposal.repositories,
        "place": columns.place,
        "point": columns.point,
        "reasons": reasons_json(&columns.reasons),
        "sections": sections,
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

/// `text` with no character that a terminal obeys or that turns the text
/// around: an agent wrote the words, and a person signs what they see.
fn shown(text: &str) -> String {
    let hides = |c: char| {
        (c.is_control() && !matches!(c, '\n' | '\t'))
            || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    };
    text.chars().filter(|c| !hides(*c)).collect()
}

/// `items` in words, joined by commas, or `none`.
fn joined(items: &[String]) -> String {
    if items.is_empty() {
        "none".to_owned()
    } else {
        items.join(", ")
    }
}

/// One part of the sheet's section of parts, in words and as JSON: its
/// owner, its state, its intents, its bolts and units by name, and its
/// newest answer, with whether it stands and, from `logged`, the log's
/// arguments of each part's newest answer, its notes, its key's
/// fingerprint and whether its signature verifies.
fn part_of(part: &PartStanding, logged: &[&Signed]) -> (String, Value) {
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
        .map(|unit| unit.name.clone())
        .collect();
    let mut text = format!(
        "  {}   {state}\n    intents: {}\n    bolts: {}\n    units: {}\n",
        crate::commands::answer::part_words(owner),
        joined(&part.part.intents),
        joined(&bolts),
        joined(&units)
    );
    let answer = part.answer.as_ref().map(|answer| {
        let (word, _) = answer_word(answer.answer);
        let stands = if part.stands {
            "stands"
        } else {
            "no longer stands"
        };
        text.push_str(&format!(
            "    answer: {word}, reading its changes up to {}, {stands}\n",
            answer.changes
        ));
        let logged = logged
            .iter()
            .find(|each| each.is_of_a_part() && each.args["owner"].as_str() == owner);
        let mut json = json!({
            "answer": answer.answer,
            "changes": answer.changes,
            "stands": part.stands,
            "notes": null,
            "key": null,
            "verifies": null,
            "why": null,
        });
        if let Some(Signed { args, check, .. }) = logged {
            let notes = args["notes"].as_str().unwrap_or_default();
            let by = check.key.as_deref().unwrap_or("no key");
            text.push_str(&format!(
                "    notes: {}\n    signed by {by}: {}\n",
                if notes.is_empty() { "none" } else { notes },
                check_words(&check.verifies)
            ));
            json["notes"] = json!(notes);
            json["key"] = json!(check.key);
            json["verifies"] = json!(check.verifies.is_ok());
            json["why"] = json!(check.verifies.as_ref().err());
        }
        json
    });
    if answer.is_none() {
        text.push_str("    answer: none\n");
    }
    let json = json!({
        "owner": owner,
        "intents": part.part.intents,
        "bolts": part.part.bolts.iter().map(|bolt| json!({"bolt": bolt.bolt, "name": bolt.name})).collect::<Vec<_>>(),
        "units": part.part.units.iter().map(|unit| json!({"id": unit.id, "name": unit.name, "does": unit.does})).collect::<Vec<_>>(),
        "state": state_json,
        "answer": answer,
    });
    (text, json)
}

/// An answer in words and as its JSON's word.
fn answer_word(answer: rollway_rules::act::Answer) -> (&'static str, &'static str) {
    match answer {
        rollway_rules::act::Answer::Approved => ("approved", "approved"),
        rollway_rules::act::Answer::SentBack => ("sent back", "sent-back"),
        rollway_rules::act::Answer::Dropped => ("dropped", "dropped"),
    }
}

/// A signature's check, in words.
fn check_words(checked: &Result<(), String>) -> String {
    match checked {
        Ok(()) => "the signature verifies".to_owned(),
        Err(why) => format!("the signature is refused: {why}"),
    }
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

/// A whole proposal's answer as the store's log holds it, in words and as
/// JSON: the answer, the changes that it read, its notes, and the SHA-256
/// fingerprint of the key that its signature carries, with whether it
/// verifies, as Rollway checks it before a write, or why not.
fn answer_of(Signed { args, check, .. }: &Signed) -> (String, Value) {
    let answer = args["answer"].as_str().unwrap_or_default();
    let changes = args["changes"].as_i64().unwrap_or_default();
    let notes = args["notes"].as_str().unwrap_or_default();
    let by = check.key.as_deref().unwrap_or("no key");
    let words = check_words(&check.verifies);
    let notes_words = if notes.is_empty() { "none" } else { notes };
    let text = format!(
        "answer: {}, reading its changes up to {changes}\nnotes: {notes_words}\nsigned by {by}: {words}\n",
        answer.replace('-', " ")
    );
    let json = json!({
        "answer": answer,
        "changes": changes,
        "notes": notes,
        "key": check.key,
        "verifies": check.verifies.is_ok(),
        "why": check.verifies.as_ref().err(),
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

/// A bolt of a section of the sheet.
struct Shown {
    id: String,
    name: String,
    goal: String,
    /// Whether the proposal makes it.
    new: bool,
}

/// Each bolt of `repository` that the sheet shows: those that the
/// proposal makes or names, in its order, then each bolt of the plan that
/// a unit of the proposal is in.
fn bolts_of(proposed: &Proposed, plan: &Plan, repository: &str) -> Vec<Shown> {
    let mut shown: Vec<Shown> = proposed
        .bolts
        .iter()
        .filter(|named| named.repository == repository)
        .map(|named| Shown {
            id: named.bolt.clone(),
            name: named.name.clone(),
            goal: named.goal.clone(),
            new: named.new,
        })
        .collect();
    let mut seen: BTreeSet<String> = shown.iter().map(|named| named.id.clone()).collect();
    for unit in proposed
        .units
        .iter()
        .filter(|unit| unit.repository == repository)
    {
        if let Some(id) = &unit.bolt {
            if seen.insert(id.clone()) {
                let held = plan.bolt(id);
                shown.push(Shown {
                    id: id.clone(),
                    name: held.map_or_else(|| id.clone(), |held| held.name.clone()),
                    goal: held.map(|held| held.goal.clone()).unwrap_or_default(),
                    new: false,
                });
            }
        }
    }
    shown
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

/// Where the plan holds a unit that the proposal moves: the id and the
/// name of its bolt, or none for a chore; none at all where the proposal
/// does not move it or the plan does not hold it.
fn moved_from(plan: &Plan, unit: &ProposedUnit) -> Option<(Option<String>, Option<String>)> {
    if unit.does != Does::Move {
        return None;
    }
    let held = plan.unit(&unit.id)?;
    let name = held.bolt.as_ref().map(|id| {
        plan.bolt(id)
            .map_or_else(|| id.clone(), |held| held.name.clone())
    });
    Some((held.bolt.clone(), name))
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

/// Each line of `words` under `indent`, broken between its words where it
/// would pass `width` columns, each piece under the line's own indent. A
/// word longer than a line stands whole on its own.
fn under(indent: &str, words: &str, width: usize) -> String {
    let mut text = String::new();
    for line in words.lines() {
        let own = &line[..line.len() - line.trim_start().len()];
        let mut rest = line.trim();
        loop {
            let room = width.saturating_sub(indent.chars().count() + own.chars().count());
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
            text.push_str(format!("{indent}{own}{}", piece.trim_end()).trim_end());
            text.push('\n');
            rest = rest[piece.len()..].trim_start();
            if rest.is_empty() {
                break;
            }
        }
    }
    text
}

/// The rows of `units`, under four spaces: each unit's mark and name, its
/// kind, its points where the proposal's units differ in them, its waits and
/// where it moved from, these two on lines of their own where the row would
/// pass `width` columns; and under each its words, and its claims with their
/// statements of `statements`.
fn rows(
    proposed: &Proposed,
    plan: &Plan,
    units: &[&ProposedUnit],
    statements: &Statements,
    width: usize,
) -> String {
    let mut points = proposed.units.iter().map(|unit| unit.points);
    let first = points.next();
    let differ = points.any(|each| Some(each) != first);
    let more: Vec<Vec<String>> = units
        .iter()
        .map(|unit| {
            let mut more = Vec::new();
            let waits: Vec<String> = unit
                .waits
                .iter()
                .map(|id| unit_name(proposed, plan, id))
                .collect();
            if !waits.is_empty() {
                more.push(waits_words(&waits));
            }
            if let Some((_, from)) = moved_from(plan, unit) {
                let from = from.unwrap_or_else(|| "the chores".to_owned());
                more.push(format!("moved from: {from}"));
            }
            more
        })
        .collect();
    let rows: Vec<Vec<String>> = units
        .iter()
        .map(|unit| {
            let mut row = vec![
                format!("{} {}", mark(unit.does), unit.name),
                unit.kind.clone(),
            ];
            row.extend(differ.then(|| points_words(unit.points)));
            row
        })
        .collect();
    let whole: Vec<Vec<String>> = rows
        .iter()
        .zip(&more)
        .map(|(row, more)| [&row[..], &[more.join("   ")]].concat())
        .collect();
    let (rows, whole) = (columns(&rows, "    "), columns(&whole, "    "));
    let mut text = String::new();
    for (((row, whole), more), unit) in rows.lines().zip(whole.lines()).zip(&more).zip(units) {
        if whole.chars().count() <= width {
            text.push_str(&format!("{whole}\n"));
        } else {
            text.push_str(&format!("{row}\n"));
            for each in more {
                text.push_str(&under("        ", each, width));
            }
        }
        text.push_str(&under("        ", &unit.words, width));
        for claim in &unit.claims {
            text.push_str(&under("        ", claim, width));
            if let Some(statement) = statements.said.get(claim) {
                text.push_str(&under("            ", statement, width));
            }
        }
    }
    text
}

/// `units` as JSON, each unit that a unit waits for by its id and its
/// name, and each moved unit with where the plan holds it.
fn units_json(proposed: &Proposed, plan: &Plan, units: &[&ProposedUnit]) -> Vec<Value> {
    units
        .iter()
        .map(|unit| {
            let waits: Vec<Value> = unit
                .waits
                .iter()
                .map(|id| json!({"id": id, "name": unit_name(proposed, plan, id)}))
                .collect();
            let from = moved_from(plan, unit).map(|(id, name)| json!({"bolt": id, "name": name}));
            json!({
                "does": unit.does,
                "id": unit.id,
                "name": unit.name,
                "kind": unit.kind,
                "words": unit.words,
                "points": unit.points,
                "claims": unit.claims,
                "waits": waits,
                "moved_from": from,
            })
        })
        .collect()
}

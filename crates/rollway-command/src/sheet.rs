//! A proposal's sheet, drawn by code from the proposal as its changes
//! leave it and from the plan, for each command that shows one. Its first
//! line asks the person for their answer. Then comes a section for each
//! repository with its bolts, each by its goal, their units and its
//! units with no bolt, each unit with a number, counted through the sheet, and
//! at last the proposal's id. A unit gives its title, two lines of its
//! words at most, and its claims by name. The intents that the units serve
//! stand above the repositories, each by its words and its version, and under
//! a unit where it is not for each of them. What a unit's words say is missing
//! stands above the unit, whole. Where the proposal changes the title or the
//! first two sentences of a unit's words, it gives them as they were and as
//! they are now, and it says what else it changes of the unit. A bolt says
//! whether it is new. A bolt, and a unit with no bolt, says that it goes to
//! main by itself, and a bolt whose policy is `manual` that it waits for the
//! person. With several owners
//! each part gives its owner, its state, and its answer's notes.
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
//! A unit that the proposal changes, moves or drops says so before its kind and
//! its points, and one that it moves names the bolt that the plan holds it in.
//! What is missing has the look's mark of what waits for the person.

use std::collections::{BTreeMap, BTreeSet};

use rollway_rules::act::Answer as Given;
use rollway_rules::{
    missing, Does, PartStanding, PartState, Plan, Policy, Proposal, ProposalState, Proposed,
    ProposedUnit, Standing, MISSING,
};
use serde_json::{json, Value};
use weir_terminal::{Heading, Item, Page, State, Weight};

use crate::boom;
use crate::commands::plan::{owner_json, owner_words};
use crate::commands::{next_command, Answer, Host};
use crate::intents::{Intents, Purpose, Served};
use crate::pages::{self, labelled};
use crate::passed;
use crate::store::acts::Signed;
use crate::store::tables::{PassedOver, ProposalColumns, Reason};

/// The statement and the intents of each claim that a proposal's units
/// name, by its version, as Boom gives it, and why one is missing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Statements {
    pub said: BTreeMap<String, String>,
    pub intents: Intents,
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
            match boom::claim(&*host.run, claim, host.store.drive().as_str()) {
                Ok(said) => {
                    statements.intents.gave(claim, &said);
                    statements.said.insert(claim.clone(), said.statement);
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

/// How a sheet is drawn.
pub struct Look<'a> {
    /// The look that lays it out, by which it finds what two lines hold.
    pub terminal: weir_terminal::Look,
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
            terminal: host.look,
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

/// What the sheet of `proposal` of `standing`, which waits, asks of the
/// person.
pub(crate) fn asked_of(standing: &Standing, proposal: &Proposal) -> String {
    let proposed = standing.proposed(&proposal.proposal, proposal.last_change());
    let units = proposed.map(|proposed| proposed.units).unwrap_or_default();
    question(&units, Given::Approved)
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

/// What `intent` says the work is for: its words, and under them its version, by which a person finds it in Boom.
fn purpose_line(intent: &Served, look: &Look<'_>) -> String {
    let cited = if look.full {
        intent.cited()
    } else {
        intent.intent.clone()
    };
    let words = match &intent.words {
        Some(words) => format!("{}\n{cited}", words.trim()),
        None => format!("the intent {cited}"),
    };
    labelled("for: ", &words)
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
    let proposed = standing.proposed(id, proposal.last_change())?;
    let plan = &standing.plan;
    let (_, state_json) = state_words(proposal.state);
    let shown_parts = parts_shown(standing, proposal).map(|(_, parts)| parts);
    let asked = head(
        proposal,
        &proposed,
        shown_parts.as_deref().unwrap_or_default(),
        look.answering,
    );
    let mut page = Page::new();
    let (question, more) = asked.split_once('\n').unwrap_or((&asked, ""));
    page.push(Heading::new(question));
    let mut text = format!("{more}\n");
    if more.is_empty() {
        text.clear();
    }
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
        text.push_str(&labelled("why: ", &why));
    }
    let purposes: BTreeMap<&str, Purpose> = proposed
        .units
        .iter()
        .map(|unit| {
            let given = &statements.intents;
            let purpose = given.of_unit(standing, &unit.id, &unit.claims);
            (unit.id.as_str(), purpose)
        })
        .collect();
    let serves = served(&proposed, &purposes);
    for intent in &serves {
        text.push_str(&purpose_line(intent, look));
    }
    put(&mut page, &text);
    for lacks in columns.reasons.iter().filter_map(lacks) {
        page.push(Item::new(State::Waits, format!("missing for {lacks}")));
    }
    let mut drawing = Drawing {
        proposed: &proposed,
        plan,
        waits: proposal.waits(),
        statements,
        purposes: &purposes,
        // Where each unit is for all of it, the lines at the top say so.
        are_alike: purposes
            .values()
            .all(|purpose| purpose.intents.len() == serves.len()),
        look,
        count: 0,
        cut: false,
    };

    let mut sections = Vec::new();
    for repository in &proposal.repositories {
        page.blank();
        page.push(Heading::new(repository));
        let mut bolts = Vec::new();
        for shown in bolts_of(&proposed, plan, repository) {
            let units: Vec<&ProposedUnit> = proposed
                .units
                .iter()
                .filter(|unit| {
                    unit.repository == *repository && unit.bolt.as_ref() == Some(&shown.id)
                })
                .collect();
            let goal = if shown.goal.is_empty() {
                title(&shown.name)
            } else {
                shown.goal.clone()
            };
            let mut text = labelled("  ", &goal);
            if look.full {
                let made = if shown.new { "new" } else { "open" };
                let named = format!("{}, {made}, {}", shown.name, shown.id);
                text.push_str(&labelled("    bolt: ", &named));
                if standing.owner(&shown.id).is_some() {
                    let owner = owner_words(standing, &shown.id, repository);
                    text.push_str(&labelled("    ", &owner));
                }
            } else {
                let made = if shown.new { "new" } else { "open already" };
                text.push_str(&format!("    {made}\n"));
            }
            let held = plan.bolt(&shown.id);
            if held.and_then(|bolt| bolt.policy) == Some(Policy::Manual) {
                text.push_str("    Waits for your send.\n");
            } else if !held.is_some_and(|bolt| bolt.held) {
                text.push_str(&labelled("    ", BY_ITSELF));
            }
            put(&mut page, &text);
            for unit in &units {
                drawing.unit(&mut page, 4, unit);
            }
            bolts.push(json!({
                "bolt": shown.id,
                "name": shown.name,
                "goal": shown.goal,
                "new": shown.new,
                "owner": owner_json(standing, &shown.id),
                "units": units_json(&proposed, plan, proposal.waits(), &purposes, &units),
            }));
        }
        let no_bolt: Vec<&ProposedUnit> = proposed
            .units
            .iter()
            .filter(|unit| unit.repository == *repository && unit.bolt.is_none())
            .collect();
        for unit in &no_bolt {
            drawing.unit(&mut page, 2, unit);
            if unit.does != Does::Drop {
                pages::add(&mut page, Weight::Plain, 2 + NUMBER, BY_ITSELF);
            }
        }
        sections.push(json!({
            "repository": repository,
            "bolts": bolts,
            "no_bolt": units_json(&proposed, plan, proposal.waits(), &purposes, &no_bolt),
        }));
    }

    let mut text = String::new();
    if let (Some(why), true) = (&statements.unsaid, look.full) {
        text.push_str(&format!("\nboom gave no statement of some claims: {why}\n"));
    }

    let parts = shown_parts.map(|parts| {
        let (words, json): (Vec<String>, Vec<Value>) = parts
            .iter()
            .map(|part| part_of(part, answers, look, parts.len() > 1))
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
            text.push_str(&labelled(&format!("  {}   ", change.number), &written));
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
    put(&mut page, &text);
    let section = if look.full {
        passed::section(over, Some(plan), client)
    } else {
        // A number of the log is for the full sheet.
        passed::unnumbered(over, Some(plan), client)
    };
    let mut end = Page::new();
    end.blank();
    if drawing.cut {
        put(&mut end, MORE);
        end.push(pages::command("", &look.every).inset(2));
        end.blank();
    }
    pages::add(&mut end, Weight::Dim, 0, id);
    let mut json = json!({
        "proposal": id,
        "state": state_json,
        "repositories": proposal.repositories,
        "place": columns.place,
        "point": columns.point,
        "reasons": reasons_json(&columns.reasons),
        "intents": serves.iter().map(Served::json).collect::<Vec<_>>(),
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
        pages: vec![page, section.page, end],
        json,
    })
}

/// Adds the lines of `text`, words to read, to `page`.
fn put(page: &mut Page, text: &str) {
    pages::add(page, Weight::Plain, 0, text);
}

/// What a bolt or a unit with no bolt does once its yes is given, where
/// nothing of it waits for a person.
pub(crate) const BY_ITSELF: &str = "Goes to main by itself once its checks pass.";

/// What stands over the command that prints every word, on a sheet that
/// leaves some out, a rule's statement among them.
const MORE: &str = "The agents get more words than are shown here. To read them all:";

/// Whether the short sheet gives `answer`: it has notes, or its signature is
/// refused, and an answer that does not verify starts nothing.
fn tells(answer: &Signed) -> bool {
    let notes = answer.args["notes"].as_str().unwrap_or_default();
    !notes.trim().is_empty() || answer.check.verifies.is_err()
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
/// owner, its state, its intents, its bolts and units by name, and its
/// newest answer, with whether it stands and, from `logged`, the log's
/// arguments of each part's newest answer, its notes, its key's
/// fingerprint and whether its signature verifies. The short sheet, by
/// `look`, gives the owner and the state, the units by their titles where
/// the part is one of `several`, an answer that no longer stands, its notes,
/// and a signature that is refused.
fn part_of(
    part: &PartStanding,
    logged: &[&Signed],
    look: &Look<'_>,
    several: bool,
) -> (String, Value) {
    let full = look.full;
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
    for (label, items) in [
        ("intents", &part.part.intents),
        ("bolts", &bolts),
        ("units", &units),
    ] {
        if !full && (label != "units" || !several) {
            continue;
        }
        text.push_str(&labelled(&format!("    {label}: "), &items.join(", ")));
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
            "verifies": null,
            "why": null,
        });
        if let Some(Signed { args, check, .. }) = logged {
            let notes = args["notes"].as_str().unwrap_or_default();
            let by = check.key.as_deref().unwrap_or("no key");
            text.push_str(&labelled("    notes: ", notes));
            let checked = check_words(&check.verifies);
            if full {
                text.push_str(&format!("    signed by {by}: {checked}\n"));
            } else if check.verifies.is_err() {
                text.push_str(&labelled("    ", &checked));
            }
            json["notes"] = json!(notes);
            json["key"] = json!(check.key);
            json["verifies"] = json!(check.verifies.is_ok());
            json["why"] = json!(check.verifies.as_ref().err());
        }
        json
    });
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
fn answer_word(answer: Given) -> (&'static str, &'static str) {
    match answer {
        Given::Approved => ("approved", "approved"),
        Given::SentBack => ("sent back", "sent-back"),
        Given::Dropped => ("dropped", "dropped"),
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
    let words = format!("proposal {id}   passed over, never taken");
    let mut answer = Answer::new(
        pages::plain(&words),
        json!({
            "proposal": id,
            "state": "passed-over",
            "passed_over": section.json,
        }),
    );
    answer.then(section.page);
    answer
}

/// A whole proposal's answer as the store's log holds it, in words and as
/// JSON: the answer, the changes that it read, its notes, and the SHA-256
/// fingerprint of the key that its signature carries, with whether it
/// verifies, as Rollway checks it before a write, or why not. The short
/// sheet, by `look`, gives the answer, its notes and a refused signature.
fn answer_of(Signed { args, check, .. }: &Signed, look: &Look<'_>) -> (String, Value) {
    let answer = args["answer"].as_str().unwrap_or_default();
    let changes = args["changes"].as_i64().unwrap_or_default();
    let notes = args["notes"].as_str().unwrap_or_default();
    let by = check.key.as_deref().unwrap_or("no key");
    let words = check_words(&check.verifies);
    let (reading, signed) = if look.full {
        (
            format!(", reading its changes up to {changes}"),
            format!("signed by {by}: {words}\n"),
        )
    } else if check.verifies.is_err() {
        (String::new(), labelled("", &words))
    } else {
        (String::new(), String::new())
    };
    let text = format!(
        "answer: {}{reading}\n{}{signed}",
        answer.replace('-', " "),
        labelled("notes: ", notes)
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
        "{}   {state}   {}   adds {adds}, changes {changes}, moves {moves}, drops {drops}   due: {}{parts_words}",
        proposal.proposal,
        proposal.repositories.join(", "),
        due(&columns.reasons)
    );
    Answer::new(
        pages::plain(&text),
        json!({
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
    )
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
/// name of its bolt, or none where it has no bolt; none at all where the proposal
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

/// What the proposal changes of a unit that the plan holds, in words; none
/// where it does not change it or the plan does not hold it.
fn changed(plan: &Plan, unit: &ProposedUnit) -> Vec<String> {
    let held = plan.unit(&unit.id).filter(|_| unit.does == Does::Change);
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

/// The first two lines that `look` makes of `text` at `inset`, blank lines
/// aside, the second ending with `...` where there is more; none where there is
/// no more.
fn first_two(text: &str, inset: usize, look: &weir_terminal::Look) -> Option<String> {
    let rows = |text: &str| -> Vec<String> {
        let mut page = Page::new();
        pages::add(&mut page, Weight::Plain, inset, text);
        let rows = page.render(look);
        // The look leaves the first column of a page empty.
        let rows = rows.lines().filter(|row| !row.trim().is_empty());
        rows.map(|row| row[1 + inset..].to_owned()).collect()
    };
    let all = rows(text);
    let [first, second, _, ..] = &all[..] else {
        return None;
    };
    let mut kept = second.as_str();
    loop {
        let ended = format!("{}...", kept.trim_end_matches(['.', ',', ';', ':']));
        match kept.rsplit_once(char::is_whitespace) {
            Some((less, _)) if !less.trim().is_empty() && rows(&ended).len() > 1 => {
                kept = less.trim_end();
            }
            _ => return Some(format!("{first}\n{ended}")),
        }
    }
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

/// The words of `unit` as `plan` holds it, where `unit` gives it another
/// title or other words, what is missing among them.
fn words_before(plan: &Plan, unit: &ProposedUnit) -> Option<Words> {
    let held = plan.unit(&unit.id)?;
    let was = Words::of(&held.words, &held.name);
    let differs = held.words.trim() != unit.words.trim() || was.title != unit_title(unit);
    differs.then_some(was)
}

/// What the proposal does to a unit that the plan holds, and a unit's kind
/// and its points, in words.
fn kind_words(unit: &ProposedUnit) -> String {
    let does = match unit.does {
        Does::Add => "",
        Does::Change => "changed, ",
        Does::Move => "moved, ",
        Does::Drop => "dropped, ",
    };
    let points = counted(unit.points as usize, "point");
    format!("{does}{}, {points}", unit.kind)
}

/// The columns that a unit's number takes in the look, under whose title its
/// words stand.
const NUMBER: usize = 3;

/// What each unit of a sheet is drawn with.
struct Drawing<'a> {
    proposed: &'a Proposed,
    plan: &'a Plan,
    /// Whether the proposal waits, so that the plan still holds each unit as
    /// it was before it.
    waits: bool,
    statements: &'a Statements,
    /// What each unit is for, by its id.
    purposes: &'a BTreeMap<&'a str, Purpose>,
    /// Whether every unit is for each intent that the sheet names.
    are_alike: bool,
    look: &'a Look<'a>,
    /// How many units the sheet holds so far.
    count: usize,
    /// Whether the sheet leaves out some of a unit's words or its rules'
    /// statements.
    cut: bool,
}

impl Drawing<'_> {
    /// Adds `unit` to `page`, `inset` columns in: each thing that its words
    /// say is missing, then its number, title, kind and points, and under
    /// them its words, what the proposal changes of it, where it moved from,
    /// what it comes after and its rules.
    fn unit(&mut self, page: &mut Page, inset: usize, unit: &ProposedUnit) {
        let full = self.look.full;
        let now = Words::of(&unit.words, &unit.name);
        for thing in &now.missing {
            page.push(Item::new(State::Waits, format!("missing: {thing}")).inset(inset));
        }
        self.count += 1;
        let item = Item::numbered(self.count, &now.title);
        page.push(item.note(kind_words(unit)).inset(inset));
        let inset = inset + NUMBER;
        if full {
            let named = format!("unit: {}, {}", unit.name, unit.id);
            pages::add(page, Weight::Dim, inset, &named);
        }
        let mut text = String::new();
        let mut say = |label: &str, words: &str| {
            text.push_str(&labelled(&format!("{label}: "), words));
        };
        let before = words_before(self.plan, unit).filter(|_| self.waits);
        let compared = before.and_then(|was| self.change(&was, &now));
        if let Some(Change::Shown { was, now }) = &compared {
            say("was", was);
            say("now", now);
        } else {
            let two = first_two(&now.body, inset, &self.look.terminal).filter(|_| !full);
            self.cut |= two.is_some();
            text = match two {
                Some(two) => two,
                None if full => now.body.clone(),
                // An empty line between two lines says nothing.
                None => with_no_empty_line(&now.body),
            };
            text.push('\n');
            if matches!(compared, Some(Change::Past)) {
                text.push_str("The change is further on in its words.\n");
            }
        }
        let mut say = |label: &str, words: &str| {
            text.push_str(&labelled(&format!("{label}: "), words));
        };
        if let (Some(purpose), false) = (self.purposes.get(unit.id.as_str()), self.are_alike) {
            for intent in &purpose.intents {
                say("for", intent.words.as_deref().unwrap_or(&intent.intent));
            }
        }
        let changed = changed(self.plan, unit);
        if !changed.is_empty() {
            say("changed", &changed.join("; "));
        }
        if let Some((_, from)) = moved_from(self.plan, unit) {
            let from = from.map_or_else(|| "no bolt".to_owned(), |from| title(&from));
            say("from", &from);
        }
        let waits: Vec<String> = unit
            .waits
            .iter()
            .map(|id| title_by_id(self.proposed, self.plan, id))
            .collect();
        if !waits.is_empty() {
            say("after", &waits.join(", "));
        }
        if full {
            for claim in &unit.claims {
                text.push_str(&labelled("rule: ", claim));
                if let Some(statement) = self.statements.said.get(claim) {
                    text.push_str(&labelled("    ", statement));
                }
            }
        } else if !unit.claims.is_empty() {
            self.cut = true;
            let names: Vec<&str> = unit.claims.iter().map(|claim| unversioned(claim)).collect();
            say("rules", &names.join(", "));
        }
        pages::add(page, Weight::Plain, inset, &text);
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
/// the plan holds it, and, while the proposal `waits`, each unit whose title
/// or words it changes with those that the plan holds.
fn units_json(
    proposed: &Proposed,
    plan: &Plan,
    waits: bool,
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
            let from = moved_from(plan, unit).map(|(id, name)| json!({"bolt": id, "name": name}));
            let purpose = purposes.get(unit.id.as_str());
            let intents = purpose.into_iter().flat_map(|purpose| &purpose.intents);
            let was = plan
                .unit(&unit.id)
                .filter(|_| waits && words_before(plan, unit).is_some())
                .map(|held| json!({"name": held.name, "words": held.words}));
            json!({
                "does": unit.does,
                "id": unit.id,
                "name": unit.name,
                "kind": unit.kind,
                "words": unit.words,
                "missing": missing(&unit.words).0,
                "changed": changed(plan, unit),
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

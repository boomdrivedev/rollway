//! A proposal's sheet, drawn by code from the proposal as its changes
//! leave it and from the plan, for each command that shows one. Its first
//! line asks the person for their answer, with the points that it adds and why
//! beside it. The intents that the units serve stand under it, whole. Of a
//! proposal that waits it then lists the bolts that wait, by their names. Then
//! comes a section for each repository by its name, with its bolts, each by its
//! goal, the units of each, what goes to main by itself or that the answer
//! closes the bolt, and the units with no bolt. A unit has a number, counted
//! through the sheet, by which another says that it comes after it. What it lacks stands above its title, whole. Under
//! the title it gives two lines of its words at most, what else the proposal
//! changes of it, and its rules by name. One that the proposal changes, moves or drops says so in the
//! place of its kind and its points. Where agents' changes added a unit of a
//! proposal that waits, or left it other than it was, since the proposal was
//! made, a line under its title says so, and the section names each unit that
//! they took out (a-repository-is-in-at-most-one-waiting-proposal). Above the intents stands the member who
//! wanted the plan, whose key signed the yes that put its intent in progress,
//! where that is one known member. With several owners each part gives its
//! owner, who wanted it, its state, and its answer's notes. The sheet of a
//! proposal that waits ends with how the person answers it, and how they answer
//! it otherwise.
//!
//! The full sheet gives what that leaves out: every word, those that the plan
//! holds of a unit that the proposal changes among them, each claim's
//! version and statement, the ids and names, who made the proposal and why
//! it is due, each bolt's owner, each part with its newest answer, the
//! changes in order, and the answer. Neither draws a line that says
//! nothing, and the JSON gives each field. Both give the acts on the
//! proposal that the store passed over
//! (a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources;
//! a-decision-reads-as-a-question;
//! work-takes-the-owner-of-the-intent-it-comes-from;
//! a-proposal-takes-a-yes-for-each-owners-part;
//! each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows).

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use rollway_rules::act::Answer as Given;
use rollway_rules::owners::{intent_owners, PartOwner};
use rollway_rules::since::{since_made, Since, SinceMade};
use rollway_rules::{
    missing, BoltChange, BoltIs, BoltState, CameFrom, ClosedBolt, Does, How, PartStanding,
    PartState, Plan, Policy, Proposal, ProposalState, Proposed, ProposedUnit, Replaced, Standing,
    Unit, Wait, WaitingBolt, WaitingBolts, MISSING,
};
use serde_json::{json, Value};
use weir_terminal::{Command, Heading, Item, Page, State, Weight};

use crate::boom;
use crate::commands::plan::{owner_json, owner_words, wait_json};
use crate::commands::{next_command, Answer, Host};
use crate::intents::{Intents, Purpose, Served};
use crate::ledger::{Ledger, Told};
use crate::pages::{self, labelled};
use crate::passed;
use crate::planning::answered::ANSWERED;
use crate::store::acts::Signed;
use crate::store::tables::{PassedOver, ProposalColumns, Reason};
use crate::waiting_list;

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
    /// The look that lays it out, by which it finds what two lines hold.
    pub terminal: weir_terminal::Look,
    /// Whether it gives every word, the ids, the versions and all else that
    /// the short one leaves out.
    pub full: bool,
    /// The commands of the sheet's end.
    pub commands: Commands,
    /// The answer that the person is about to sign, and the owner of the
    /// part that it answers; none where the sheet is only shown.
    pub answering: Option<(Given, Option<&'a str>)>,
    /// Whether the key that signs asks for a touch, before which the person
    /// can still leave. A plain SSH key signs at once.
    pub asks_touch: bool,
    /// How many signatures the answer takes, one for each part.
    pub touches: usize,
    /// The bolts that the answer is for alone; none where it is for a whole part.
    pub only: Option<OnlyThese>,
}

/// The bolts that a yes is for, where it leaves others of its proposal.
#[derive(Clone, Debug, Default)]
pub struct OnlyThese {
    /// The bolts, by their ids.
    pub bolts: BTreeSet<String>,
    /// The owner of each part that it answers, in the order of its signatures.
    pub owners: Vec<Option<String>>,
    /// The open bolts that it closes.
    pub closes: Vec<ClosedBolt>,
    /// The open bolts that it leaves with merged work alone, and so open.
    pub stays: Vec<ClosedBolt>,
}

impl OnlyThese {
    /// Whether the yes is for the bolt `bolt`.
    fn has(&self, bolt: Option<&String>) -> bool {
        bolt.is_some_and(|bolt| self.bolts.contains(bolt))
    }

    /// Leaves in `proposed` what the yes is for: its bolts with their units, and the
    /// bolts that it leaves with nothing to do.
    fn keep(&self, proposed: &mut Proposed) {
        proposed.units.retain(|unit| self.has(unit.bolt.as_ref()));
        proposed.bolts.retain(|bolt| self.has(Some(&bolt.bolt)));
        let is_left =
            |bolt: &str| is_of(&self.closes, bolt).is_some() || is_of(&self.stays, bolt).is_some();
        proposed
            .bolt_changes
            .retain(|bolt| self.has(Some(&bolt.bolt)) || is_left(&bolt.bolt));
        for bolt in &mut proposed.bolt_changes {
            bolt.moves.retain(|to| self.has(to.bolt.as_ref()));
        }
    }
}

/// What the sheet says under its question of the bolts of a waiting proposal that it
/// does not draw: how many a yes for `only` leaves of `waiting`, and how many are work.
fn beside(waiting: &WaitingBolts, only: Option<&OnlyThese>) -> String {
    let mut said = String::new();
    if let Some(only) = only {
        let bolts = waiting.bolts.iter();
        let bolts = bolts.filter(|bolt| !only.has(Some(&bolt.bolt))).count();
        match bolts {
            0 => {}
            1 => said.push_str("1 bolt of this plan stays and waits.\n"),
            more => said.push_str(&format!("{more} bolts of this plan stay and wait.\n")),
        }
        match waiting.no_bolt.values().sum::<usize>() {
            0 => {}
            1 => said.push_str("1 unit with no bolt stays and waits.\n"),
            more => said.push_str(&format!("{more} units with no bolt stay and wait.\n")),
        }
    }
    match waiting.work.len() {
        0 => {}
        1 => said.push_str("1 bolt of this plan is work already.\n"),
        more => said.push_str(&format!("{more} bolts of this plan are work already.\n")),
    }
    said
}

/// The words that ask for the touch numbered `at` of `of`, for the part of `owner`, by
/// which the key does what `does` says.
pub(crate) fn touch_words(does: &str, (at, of): (usize, usize), owner: Option<&str>) -> String {
    if of == 1 {
        return format!("Touch your key to {does}.");
    }
    let whose = crate::commands::answer::part_words(owner);
    format!("Touch your key to {does}: {at} of {of}, for {whose}.")
}

/// Whose yes `bolt` waits for, of the parts that it is in, and which bolts.
pub(crate) fn waits_on(bolt: &WaitingBolt) -> Vec<String> {
    let waits = bolt.owners.iter().filter(|own| !own.approved);
    let yes_of = |owner: &Option<String>| match owner {
        Some(member) => format!("the yes of {member}"),
        None => "the yes to the part of no owner".to_owned(),
    };
    let waits = waits.map(|own| yes_of(&own.owner));
    waits.chain(bolt.after.iter().cloned()).collect()
}

/// The bolts of `waiting` that wait, as JSON.
pub(crate) fn waiting_json(waiting: &WaitingBolts) -> Value {
    let bolt = |bolt: &WaitingBolt| {
        let owners = bolt.owners.iter().map(
            |own| json!({"owner": own.owner, "units": own.units.len(), "approved": own.approved}),
        );
        json!({
            "bolt": bolt.bolt,
            "repository": bolt.repository,
            "name": bolt.name,
            "units": bolt.units.len(),
            "after": bolt.after,
            "owners": owners.collect::<Vec<Value>>(),
            "takes_only": bolt.takes_only(),
        })
    };
    waiting.bolts.iter().map(bolt).collect()
}

/// The commands on one proposal, each with its drive where that has to be
/// named, and with the proposal and its part only where the command needs them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commands {
    /// Gives every word.
    every: String,
    approve: String,
    /// Approves one bolt of the proposal, by the name that stands in its place.
    only: String,
    send_back: String,
    drop: String,
}

impl Commands {
    /// The commands on the proposal `id` of `standing`, of which the person
    /// answers the part of `owner`, or none. `on_drive` puts the drive into a
    /// command.
    fn of(
        standing: &Standing,
        id: &str,
        owner: Option<Option<&str>>,
        on_drive: &dyn Fn(&str) -> String,
    ) -> Commands {
        let named = start_of(standing, id).map(|start| format!(" {start}"));
        let named = named.unwrap_or_default();
        let last = standing.proposal(id).map(Proposal::last_change);
        let parts = last.and_then(|last| standing.part_standings(id, last));
        let parts = parts.filter(|parts| parts.len() > 1).unwrap_or_default();
        let mut waiting = parts
            .iter()
            .filter(|part| part.state == PartState::Waiting)
            .map(|part| part.part.owner.as_deref().unwrap_or("none"));
        let part = match (owner, waiting.next(), waiting.next()) {
            _ if parts.is_empty() => String::new(),
            (Some(owner), _, _) => format!(" --part {}", owner.unwrap_or("none")),
            (None, Some(one), None) => format!(" --part {one}"),
            _ => " --part <member>".to_owned(),
        };
        let answer = |verb: &str| on_drive(&format!("rollway {verb}{named}{part}"));
        Commands {
            every: on_drive(&format!("rollway show{named} --full")),
            approve: answer("approve"),
            only: on_drive(&format!("rollway approve{named} --only <bolt>")),
            send_back: answer("send-back"),
            drop: answer("drop"),
        }
    }
}

/// The start of the proposal `id` of `standing` that a command names it by,
/// of 4 digits or more, or none where it is the one that waits, which a
/// command takes by itself.
pub(crate) fn start_of<'a>(standing: &Standing, id: &'a str) -> Option<&'a str> {
    let proposals = &standing.proposals;
    let mut waiting = proposals.iter().filter(|each| each.waits());
    if let (Some(one), None) = (waiting.next(), waiting.next()) {
        if one.proposal == id {
            return None;
        }
    }
    let names_it = |start: &&str| {
        let mut named = proposals.iter();
        !named.any(|other| other.proposal != id && other.proposal.starts_with(start))
    };
    let mut starts = (4..id.len()).filter_map(|end| id.get(..end));
    Some(starts.find(names_it).unwrap_or(id))
}

impl<'a> Look<'a> {
    /// The look of the sheet of the proposal `id` of `standing` on `host`,
    /// `full` or not, for the answer `answering`, or only shown.
    pub fn of(
        host: &Host,
        standing: &Standing,
        id: &str,
        full: bool,
        answering: Option<(Given, Option<&'a str>)>,
    ) -> Self {
        let owner = answering.map(|(_, owner)| owner);
        let on_drive = |command: &str| next_command(host, command);
        Look {
            terminal: host.look,
            full,
            commands: Commands::of(standing, id, owner, &on_drive),
            answering,
            asks_touch: true,
            touches: 1,
            only: None,
        }
    }
}

/// The name of `repository`, `<owner>/<name>`, with no owner, but where
/// another of `all` shares it.
pub(crate) fn short<'a>(repository: &'a str, all: &[impl AsRef<str>]) -> &'a str {
    let name = |of: &str| of.rsplit('/').next().unwrap_or_default().to_owned();
    let own = name(repository);
    let same = all.iter().filter(|other| name(other.as_ref()) == own);
    if same.count() > 1 {
        repository
    } else {
        repository.rsplit('/').next().unwrap_or(repository)
    }
}

/// A proposal's state, in words and as its JSON's word.
pub fn state_words(state: ProposalState) -> (&'static str, &'static str) {
    match state {
        ProposalState::Waiting => ("waiting", "waiting"),
        ProposalState::Approved => ("approved", "approved"),
        ProposalState::SentBack => ("sent back", "sent-back"),
        ProposalState::Dropped => ("dropped", "dropped"),
        ProposalState::Withdrawn => ("withdrawn", "withdrawn"),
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
pub(crate) fn listing(items: &[String]) -> String {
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
/// sign, where there is one, with the units that it is of; of an answered
/// proposal, how it was answered. Where they answer one of several `parts`, the
/// question is of that part, and a second line says whose it is, with its
/// units. Of a yes for `only` some bolts it is of the units of theirs that the yes
/// takes, with a line for each part where there are several.
fn head<'a>(
    proposal: &Proposal,
    proposed: &'a Proposed,
    parts: &'a [PartStanding],
    answering: Option<(Given, Option<&str>)>,
    only: Option<&OnlyThese>,
) -> (String, Option<String>, Cow<'a, [ProposedUnit]>) {
    let place = format!("in {}", counted(proposal.repositories.len(), "repository"));
    let units = counted(proposed.units.len(), "unit");
    let answered = |how: &str| (format!("{how}: {units} {place}."), None, Cow::default());
    match proposal.state {
        ProposalState::Waiting => {}
        ProposalState::Approved => return answered("Approved"),
        ProposalState::SentBack => return answered("Sent back"),
        ProposalState::Dropped => return answered("Dropped"),
        ProposalState::Withdrawn => return answered("Withdrawn"),
    }
    let (given, owner) = answering.unwrap_or((Given::Approved, None));
    let whose = |owner: Option<&str>, units: &[ProposedUnit]| {
        let named: Vec<String> = units.iter().map(unit_title).collect();
        let whose = crate::commands::answer::part_words(owner);
        format!("you answer {whose}: {}", listing(&named))
    };
    if let (Some(only), true) = (only, parts.len() > 1) {
        let (mut asked, mut lines) = (Vec::new(), Vec::new());
        for owner in &only.owners {
            let of = parts.iter().find(|part| part.part.owner == *owner);
            let own = of.iter().flat_map(|part| &part.part.units);
            let own = own.filter(|unit| only.has(unit.bolt.as_ref()));
            let own: Vec<ProposedUnit> = own.cloned().collect();
            lines.push(whose(owner.as_deref(), &own));
            asked.extend(own);
        }
        return (
            question(&asked, given),
            Some(lines.join("\n")),
            asked.into(),
        );
    }
    let of = parts
        .iter()
        .find(|part| part.part.owner.as_deref() == owner)
        .filter(|_| answering.is_some() && parts.len() > 1);
    let Some(PartStanding { part, .. }) = of else {
        let all = &proposed.units[..];
        return (question(all, given), None, all.into());
    };
    let whose = whose(owner, &part.units);
    (
        question(&part.units, given),
        Some(whose),
        part.units[..].into(),
    )
}

/// Why a proposal is due, in words.
fn due(reasons: &[Reason]) -> String {
    let reasons: Vec<&Reason> = reasons
        .iter()
        .filter(|reason| answered(reason).is_none())
        .collect();
    if reasons.is_empty() {
        return "no reason given".to_owned();
    }
    reasons
        .into_iter()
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

/// What `reason` says that a person answered the proposal's run, with what
/// became of the answer, or none.
fn answered(reason: &Reason) -> Option<&str> {
    reason.link.as_deref()?.strip_prefix(ANSWERED)
}

/// Whether `reason` says why a proposal is due, and not what a unit lacks or
/// what a person answered.
fn is_cause(reason: &Reason) -> bool {
    lacks(reason).is_none() && answered(reason).is_none()
}

/// What `reason` says that a started unit lacks, or none.
fn lacks(reason: &Reason) -> Option<&str> {
    reason.link.as_deref()?.strip_prefix(MISSING_FOR)
}

/// Why the plan is asked for, as the words beside its question; none where no
/// reason is given.
fn because(reasons: &[Reason]) -> Option<String> {
    let mut said: Vec<String> = Vec::new();
    for reason in reasons.iter().filter(|reason| is_cause(reason)) {
        let words = match reason.why.as_str() {
            "asked" => "you asked".to_owned(),
            "not-holding" => "a claim does not hold yet".to_owned(),
            "signal" => "a signal came in".to_owned(),
            "proposal-back" => "a proposal came back".to_owned(),
            "unit-back" => "a unit came back".to_owned(),
            other => title(other),
        };
        if !said.contains(&words) {
            said.push(words);
        }
    }
    (!said.is_empty()).then(|| format!("because {}", listing(&said)))
}

/// Why the plan is asked for, on the full sheet's one line, each reason with
/// its link; none where no reason is given.
fn why(reasons: &[Reason]) -> Option<String> {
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
            Some(link) => format!("{words}, {link}"),
            None => words,
        }
    };
    let reasons = reasons.iter().filter(|reason| is_cause(reason));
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

/// What `intent` says the work is for: its words, whole, and under them on the
/// full sheet its version, by which a person finds it in Boom.
fn purpose_line(intent: &Served, look: &Look<'_>) -> String {
    let words = match &intent.words {
        Some(words) if look.full => format!("{}\n{}", words.trim(), intent.cited()),
        Some(words) => words.trim().to_owned(),
        None if look.full => format!("the intent {}", intent.cited()),
        None => format!("the intent {}", intent.intent),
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
    let mut proposed = standing.proposed_with(id, proposal.last_change(), &statements.replaced)?;
    let signed = columns.makers.iter().filter(|maker| maker.signed);
    let signed: Vec<u64> = signed.map(|maker| maker.number).collect();
    let since = since_made(standing, id, &signed);
    leave_out_emptied(&mut proposed, &since);
    let only = look.only.as_ref().filter(|_| proposal.waits());
    if let Some(only) = only {
        only.keep(&mut proposed);
    }
    let proposed = proposed;
    let plan = &standing.plan;
    let (_, state_json) = state_words(proposal.state);
    let shown_parts = parts_shown(standing, proposal).map(|(_, parts)| parts);
    let (question, whose, asked) = head(
        proposal,
        &proposed,
        shown_parts.as_deref().unwrap_or_default(),
        look.answering,
        only,
    );
    let added = asked.iter().filter(|unit| unit.does == Does::Add);
    let points = added.map(|unit| unit.points as usize).reduce(|a, b| a + b);
    let points = points.map(|points| counted(points, "point"));
    let because = because(&columns.reasons);
    let mut page = Page::new();
    let heading = Heading::new(question);
    page.push(match &points {
        Some(points) => {
            let note = [Some(points), because.as_ref()].into_iter().flatten();
            let note: Vec<&str> = note.map(String::as_str).collect();
            heading.note(note.join(", "))
        }
        None => heading,
    });
    let mut text = whose.map(|whose| format!("{whose}\n")).unwrap_or_default();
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
        if let Some(why) = why(&columns.reasons) {
            text.push_str(&labelled("why: ", &why));
        }
    } else if let (None, Some(because)) = (&points, &because) {
        text.push_str(&format!("{because}\n"));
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
        text.push_str(&labelled("wanted by: ", owner));
    }
    for intent in &serves {
        text.push_str(&purpose_line(intent, look));
    }
    for says in columns.reasons.iter().filter_map(answered) {
        text.push_str(&labelled("answered: ", says));
    }
    put(&mut page, &text);
    for lacks in columns.reasons.iter().filter_map(lacks) {
        page.push(Item::new(State::Waits, format!("missing for {lacks}")));
    }
    let answering = look.answering.map(|(answer, owner)| rollway_rules::Given {
        answer,
        owner,
        units: None,
    });
    let closing = Closing {
        closes: only.map_or_else(
            || standing.closes(id, answering.as_ref()),
            |only| only.closes.clone(),
        ),
        emptied: standing.closes(id, None),
        stays: only.map_or_else(
            || standing.stays_for_merged(id, answering.as_ref()),
            |only| only.stays.clone(),
        ),
        given: look.answering.map_or(Given::Approved, |(given, _)| given),
    };
    let named = [closing.closes.as_slice(), &closing.stays].concat();
    let mut drawing = Drawing {
        proposed: &proposed,
        plan,
        statements,
        purposes: &purposes,
        since: &since,
        // Where each unit is for all of it, the lines at the top say so.
        are_alike: purposes
            .values()
            .all(|purpose| purpose.intents.len() == serves.len()),
        look,
        numbers: numbers(proposal, &proposed, &named),
        cut: false,
    };

    let waiting = standing.waiting_bolts(id)?;
    if proposal.waits() {
        if only.is_none() {
            waiting_list::add(&mut page, &waiting, proposal, &look.terminal);
        }
        let beside = beside(&waiting, only);
        if !beside.is_empty() {
            page.blank();
            put(&mut page, &beside);
        }
    }

    let (mut sections, mut closes) = (Vec::new(), Vec::new());
    // A repository of which all is work, or none is in the yes, has nothing to draw.
    let leaves_some = only.is_some() || (proposal.waits() && !waiting.work.is_empty());
    let has_some = |repository: &String| {
        let mut out = since.taken_out.iter().filter(|_| only.is_none());
        bolts_of(&proposed, repository, &closing.closes)
            .next()
            .is_some()
            || !units_in(&proposed, repository, None).is_empty()
            || out.any(|unit| unit.repository == *repository)
    };
    let drawn = proposal.repositories.iter();
    for repository in drawn.filter(|repository| !leaves_some || has_some(repository)) {
        page.blank();
        page.push(Heading::new(short(repository, &proposal.repositories)));
        let mut bolts = Vec::new();
        for (at, shown) in bolts_of(&proposed, repository, &named).enumerate() {
            let units = units_in(&proposed, repository, Some(&shown.bolt));
            if at > 0 {
                page.blank();
            }
            drawing.bolt(&mut page, standing, repository, shown);
            for unit in &units {
                page.blank();
                drawing.unit(&mut page, unit);
            }
            closes.extend(is_of(&closing.closes, &shown.bolt));
            let becomes = closing.becomes(plan, shown, &units);
            if !becomes.is_empty() || !shown.moves.is_empty() {
                page.blank();
            }
            put(&mut page, &becomes);
            for to in &shown.moves {
                let moves = if to.units.len() == 1 { "moves" } else { "move" };
                let to_bolt = to
                    .name
                    .as_deref()
                    .map_or_else(|| "no bolt".to_owned(), title);
                let line = format!("{} {moves} to {to_bolt}", counted(to.units.len(), "unit"));
                put(&mut page, &line);
            }
            bolts.push(json!({
                "bolt": shown.bolt,
                "name": shown.name,
                "goal": shown.goal,
                "new": shown.is == BoltIs::New,
                "owner": owner_json(standing, &shown.bolt),
                "units": units_json(&drawing, &units),
            }));
        }
        let no_bolt = units_in(&proposed, repository, None);
        for (at, unit) in no_bolt.iter().enumerate() {
            if at > 0 || !bolts.is_empty() {
                page.blank();
            }
            drawing.unit(&mut page, unit);
            if unit.does != Does::Drop {
                pages::add(&mut page, Weight::Plain, NUMBER, GOES_ALONE);
            }
        }
        let out = since.taken_out.iter().filter(|_| only.is_none());
        for (at, unit) in out
            .filter(|unit| unit.repository == *repository)
            .enumerate()
        {
            if at == 0 {
                page.blank();
            }
            let title = unit_title(unit);
            put(
                &mut page,
                &format!("Taken out of this plan later: {title}."),
            );
        }
        sections.push(json!({
            "repository": repository,
            "bolts": bolts,
            "no_bolt": units_json(&drawing, &no_bolt),
        }));
    }

    let mut text = String::new();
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
                let is_for_some = is_for_some(proposal, &waiting, part);
                part_of(part, of, answers, look, (parts.len() > 1, is_for_some))
            })
            .unzip();
        // One part of no owner with no answer says what the head says.
        let says = |part: &PartStanding| part.part.owner.is_some() || part.answer.is_some();
        // With several owners each sheet gives each part. Of one part the
        // short sheet gives what its first line does not say: an answer that
        // no longer stands, its notes, or a signature that is refused.
        let more = parts.iter().any(|part| {
            part.answer.is_some() && !part.stands && !is_for_some(proposal, &waiting, part)
        }) || answers.iter().any(|answer| tells(answer));
        // The sheet of a yes for some bolts draws nothing of the others.
        if only.is_some() {
            return json;
        }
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
    let end = ending(proposal, look, drawing.cut, waiting.bolts.len());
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
        "closes": closes,
        "bolts_waiting": waiting_json(&waiting),
        "no_bolt_waiting": waiting.no_bolt.values().sum::<usize>(),
        "bolts_work": waiting.work.iter().map(|bolt| json!({
            "bolt": bolt.bolt,
            "repository": bolt.repository,
            "name": bolt.name,
        })).collect::<Vec<_>>(),
        "bolt_changes": proposed.bolt_changes,
        "unit_changes": proposed.unit_changes,
        "taken_out": since.taken_out.iter().map(|unit| json!({
            "id": unit.id,
            "repository": unit.repository,
            "bolt": unit.bolt,
            "name": unit.name,
        })).collect::<Vec<_>>(),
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
        record: None,
    })
}

/// Takes out of `proposed` each new bolt that `since` says was left empty.
fn leave_out_emptied(proposed: &mut Proposed, since: &Since) {
    let emptied = since.emptied_bolts(&proposed.bolts, &proposed.units);
    proposed.bolts.retain(|bolt| !emptied.contains(&bolt.bolt));
    proposed
        .bolt_changes
        .retain(|bolt| !emptied.contains(&bolt.bolt));
}

/// Adds the lines of `text`, words to read, to `page`.
fn put(page: &mut Page, text: &str) {
    pages::add(page, Weight::Plain, 0, text);
}

/// What a unit that a person starts themselves does once its yes is given.
pub(crate) const BY_ITSELF: &str = "Goes to main by itself once its checks pass.";

/// What a unit with no bolt does once its yes is given.
const GOES_ALONE: &str = "Goes to main by itself when it has passed its checks.";

/// That the answer `answer`, a yes or a drop, closes `bolt`, as the sheet or the
/// command names it. The sheet of a proposal and the drop of work both say it by
/// this.
pub(crate) fn says_closed(answer: &str, bolt: &str) -> String {
    format!("Your {answer} closes {bolt}: nothing of it is left.")
}

/// That a bolt which an answer leaves with nothing to do does not close.
const STAYS: &str = "This bolt stays open: work that merged into it is not on main yet.";

/// The one of `closed` that is the bolt `bolt`.
fn is_of<'a>(closed: &'a [ClosedBolt], bolt: &str) -> Option<&'a ClosedBolt> {
    closed.iter().find(|closed| closed.bolt == bolt)
}

/// The bolts that the answer to a proposal closes, as the rules give them.
struct Closing {
    /// Those that the answer of the sheet closes.
    closes: Vec<ClosedBolt>,
    /// Those that are closed once each part that is not dropped is approved.
    emptied: Vec<ClosedBolt>,
    /// Those that it leaves with merged work alone, and so open.
    stays: Vec<ClosedBolt>,
    /// The answer of the sheet: a yes where it is only shown.
    given: Given,
}

impl Closing {
    /// The line under the bolt `shown` with the units `units`: that the answer
    /// closes it, else what it does once its yes is given; none of a bolt that
    /// another part's answer closes, or that is dropped.
    fn becomes(&self, plan: &Plan, shown: &BoltChange, units: &[&ProposedUnit]) -> String {
        if is_of(&self.closes, &shown.bolt).is_some() {
            let answer = match self.given {
                Given::Dropped => "drop",
                Given::Approved | Given::SentBack => "yes",
            };
            return says_closed(answer, "this bolt");
        }
        let held = plan.bolt(&shown.bolt);
        let is_dropped = held.is_some_and(|bolt| bolt.state == BoltState::Dropped);
        if is_dropped || is_of(&self.emptied, &shown.bolt).is_some() {
            return String::new();
        }
        let goes = goes_to_main(plan, shown, units);
        if is_of(&self.stays, &shown.bolt).is_some() {
            return format!("{STAYS}\n{goes}");
        }
        goes
    }
}

/// What `shown` does once its yes is given, by the units `units` that the
/// sheet gives it: it goes to main by itself, or needs an approval first.
fn goes_to_main(plan: &Plan, shown: &BoltChange, units: &[&ProposedUnit]) -> String {
    let held = plan.bolt(&shown.bolt);
    if held.and_then(|bolt| bolt.policy) == Some(Policy::Manual) {
        return "The bolt needs approval.".to_owned();
    }
    let count = units.iter().filter(|unit| unit.does != Does::Drop).count();
    let when = when_passed(count, shown.is == BoltIs::New);
    format!("The bolt goes to main by itself when {when}.")
}

/// That each of the `count` units of a bolt has passed its checks. An open
/// bolt can hold others, so of one that is not `new` no number is said.
fn when_passed(count: usize, new: bool) -> String {
    const WORDS: [&str; 8] = [
        "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    ];
    match count {
        1 if new => "its unit has passed its checks".to_owned(),
        2 if new => "both have passed their checks".to_owned(),
        3.. if new => {
            let word = WORDS.get(count - 3).map(|word| (*word).to_owned());
            let word = word.unwrap_or_else(|| count.to_string());
            format!("all {word} have passed their checks")
        }
        _ => "each of its units has passed its checks".to_owned(),
    }
}

/// The end of the sheet of `proposal`: how the person gives the answer that
/// they are about to sign, or where it is only shown the yes, and the yes for
/// one bolt where `bolts`, how many wait, are several, the command
/// that gives every word where some are `cut`, and the other answers. Of an
/// answered proposal the command of every word alone, and on the full sheet
/// the id.
fn ending(proposal: &Proposal, look: &Look<'_>, cut: bool, bolts: usize) -> Page {
    let commands = &look.commands;
    let mut end = Page::new();
    if proposal.waits() {
        end.blank();
        let answers = match look.answering {
            None => {
                let approve = format!("Approve it with your key: {}", commands.approve);
                end.push(Item::new(State::Waits, approve).bold());
                if bolts > 1 {
                    let only = pages::pieces(&commands.only);
                    end.push(Command::new("Only some of it: ", only).inset(2));
                }
                [&commands.send_back, &commands.drop]
            }
            Some((given, owner)) => {
                let (does, others) = match given {
                    Given::Approved => ("approve", [&commands.send_back, &commands.drop]),
                    Given::SentBack => ("send it back", [&commands.approve, &commands.drop]),
                    Given::Dropped => ("drop it", [&commands.approve, &commands.send_back]),
                };
                if look.asks_touch {
                    let touch = touch_words(does, (1, look.touches), owner);
                    end.push(Item::new(State::Waits, touch).bold());
                    let leaves = "Ctrl-C leaves, and nothing changes.";
                    pages::add(&mut end, Weight::Dim, 2, leaves);
                }
                others
            }
        };
        if cut {
            end.push(Command::new(EVERY, pages::pieces(&commands.every)).inset(2));
        }
        let [one, other] = answers;
        let one = Command::new("Not like this: ", pages::pieces(one));
        end.push(pages::or(one, " or ", other).inset(2));
    } else if cut {
        end.blank();
        end.push(Command::new(EVERY, pages::pieces(&commands.every)));
    }
    if look.full {
        end.blank();
        pages::add(&mut end, Weight::Dim, 0, &proposal.proposal);
    }
    end
}

/// What stands before the command that prints every word, on a sheet that
/// leaves some out, a rule's statement among them.
const EVERY: &str = "Every word that the agents get: ";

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

/// Whether the newest answer of `part`, which waits, is a yes for some of its bolts that
/// counts: one of them is work, or has the yes still and waits in `waiting` for another.
fn is_for_some(proposal: &Proposal, waiting: &WaitingBolts, part: &PartStanding) -> bool {
    let owner = &part.part.owner;
    let answer = part.answer.as_ref();
    let yes = answer.filter(|answer| answer.answer == Given::Approved);
    let Some(yes) = yes.filter(|_| part.state == PartState::Waiting) else {
        return false;
    };
    let mut settled = proposal.settled.iter();
    let mut owners = waiting.bolts.iter().flat_map(|bolt| &bolt.owners);
    settled.any(|each| {
        each.how == How::Work && each.changes >= yes.changes && each.owners.contains(owner)
    }) || owners.any(|own| own.approved && own.owner == *owner)
}

/// One part of the sheet's section of parts, in words and as JSON: its
/// owner, its state, by `of` the member who wanted its work, its intents, its bolts and units by name, and its
/// newest answer, with whether it stands and, from `logged`, the log's
/// arguments of each part's newest answer, its notes and its key's
/// fingerprint. The short sheet, by
/// `look`, gives the owner and the state, the units by their titles where
/// the part is one of `several`, an answer that no longer stands, and its
/// notes. A yes `is_for_some` of the part's bolts is none that no longer stands.
fn part_of(
    part: &PartStanding,
    of: Option<&PartOwner>,
    logged: &[&Signed],
    look: &Look<'_>,
    (several, is_for_some): (bool, bool),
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
    let wanted_by = of.and_then(|of| of.owner.as_deref());
    if let (Some(member), true) = (wanted_by, several) {
        text.push_str(&labelled("    wanted by: ", member));
    }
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
        } else if is_for_some {
            "for some of its bolts"
        } else {
            "no longer stands"
        };
        if full {
            text.push_str(&format!(
                "    answer: {word}, reading its changes up to {}, {stands}\n",
                answer.changes
            ));
        } else if !part.stands && !is_for_some {
            text.push_str(&format!("    answer: {word}, {stands}\n"));
        }
        let logged = logged.iter().find(|each| {
            each.is_of_a_part()
                && each.args["owner"].as_str() == owner
                && each.args["answer"] == json!(answer.answer)
        });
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
            text.push_str(&labelled("    notes: ", notes));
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
pub fn with_ledger(mut sheet: Answer, told: &Told) -> Answer {
    if let Some(page) = ledger_page(told) {
        sheet.first(page);
    }
    told.put(&mut sheet.json);
    sheet
}

/// How far in the command stands that helps with the line above it.
const UNDER: usize = 2;

/// What a member is told of the drive's ledger, each as a line that waits for
/// them; none where the ledger was read just now, and to its end.
pub fn ledger_page(told: &Told) -> Option<Page> {
    let lines = told.lines();
    let mut page = Page::new();
    for line in &lines {
        page.push(Item::new(State::Waits, shown(&line.words)));
        if let Some(command) = line.command {
            page.push(pages::command("", command).inset(UNDER));
        }
    }
    (!lines.is_empty()).then_some(page)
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
        labelled("notes: ", notes)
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

/// Each bolt of `repository` that the sheet shows: those that the
/// proposal makes or names, in its order, then each bolt of the plan that
/// a unit of the proposal is in, or that is one of `left`, the bolts that the
/// answer leaves with nothing to do.
fn bolts_of<'a>(
    proposed: &'a Proposed,
    repository: &'a str,
    left: &'a [ClosedBolt],
) -> impl Iterator<Item = &'a BoltChange> {
    let is_shown = |bolt: &str| {
        let is_in = |unit: &ProposedUnit| unit.bolt.as_deref() == Some(bolt);
        proposed.bolts.iter().any(|named| named.bolt == bolt)
            || proposed.units.iter().any(is_in)
            || is_of(left, bolt).is_some()
    };
    let bolts = proposed.bolt_changes.iter();
    bolts.filter(move |bolt| bolt.repository == repository && is_shown(&bolt.bolt))
}

/// The units of `proposed` in `repository` that are in `bolt`, or in none, in
/// its order.
fn units_in<'a>(
    proposed: &'a Proposed,
    repository: &str,
    bolt: Option<&String>,
) -> Vec<&'a ProposedUnit> {
    let units = proposed.units.iter();
    let units = units.filter(|unit| unit.repository == repository && unit.bolt.as_ref() == bolt);
    units.collect()
}

/// The number of each unit of the sheet of `proposal`, whose answer leaves the
/// bolts `left` with nothing to do, by its id, in the order in which the sheet
/// gives them.
fn numbers(
    proposal: &Proposal,
    proposed: &Proposed,
    left: &[ClosedBolt],
) -> BTreeMap<String, usize> {
    let mut numbers = BTreeMap::new();
    for repository in &proposal.repositories {
        let bolts = bolts_of(proposed, repository, left);
        let bolts = bolts.map(|shown| Some(&shown.bolt)).chain([None]);
        for unit in bolts.flat_map(|bolt| units_in(proposed, repository, bolt)) {
            numbers.insert(unit.id.clone(), numbers.len() + 1);
        }
    }
    numbers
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

/// What the proposal changes of a unit, in words, its words and its points
/// among them; none where it does not change it or nothing says how the plan
/// held it.
fn changed(proposed: &Proposed, unit: &ProposedUnit) -> Vec<String> {
    changed_but(proposed, unit, false)
}

/// The same, where `short` with neither its words nor its points, which the
/// short sheet says in places of their own.
fn changed_but(proposed: &Proposed, unit: &ProposedUnit, short: bool) -> Vec<String> {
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
    if was.1.trim() != is.1.trim() && !short {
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
    if held.points != unit.points && !short {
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

/// The most words that the name of a new bolt has, so that a list and a branch
/// show it whole.
pub(crate) const BOLT_WORDS: usize = 5;

/// How many words `name`, a new bolt's, has, where they are over [`BOLT_WORDS`].
pub(crate) fn words_over(name: &str) -> Option<usize> {
    let words = name.split(['-', ' ']).filter(|word| !word.is_empty());
    Some(words.count()).filter(|count| *count > BOLT_WORDS)
}

/// How many characters the first line of a unit's words has at most, as its
/// title.
const TITLE: usize = 72;

/// The title that `words`, a unit's words after what they say is missing,
/// open with, and the words after it: their first line, where an empty line follows it and it is of
/// [`TITLE`] characters at most; else none, and all of them.
pub(crate) fn opened(words: &str) -> (Option<&str>, &str) {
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

/// The title of `goal`, a bolt's goal, with no full stop at its end, and the
/// words after it: its first line, as [`opened`] reads a unit's; else the whole
/// goal, and none.
pub(crate) fn titled_goal(goal: &str) -> (&str, &str) {
    let goal = goal.trim();
    let (title, words) = match opened(goal) {
        (Some(title), words) => (title, words.trim()),
        (None, whole) => (whole, ""),
    };
    (title.trim_end_matches('.'), words)
}

/// The most characters that flume takes of the title of a launch.
const LANDS_UNDER: usize = 200;

/// `said`, a title or a goal, as a launch gives it to flume, for its work to
/// land under: one line with no path of the computer, cut after a whole word
/// where it is longer than flume takes, and `name` in plain words where it
/// says nothing.
pub(crate) fn lands_under(said: &str, name: &str) -> String {
    let words = shown(said);
    let line = words.split_whitespace().collect::<Vec<_>>().join(" ");
    let line = without_paths(&line);
    if line.is_empty() {
        return title(name);
    }
    let Some((end, _)) = line.char_indices().nth(LANDS_UNDER) else {
        return line;
    };
    // The cut is after a word also where the limit falls on a space.
    let cut = if line[end..].starts_with(' ') {
        end
    } else {
        line[..end].rfind(' ').unwrap_or(end)
    };
    line[..cut].to_owned()
}

/// `line` with `<path>` for each path of the computer, since the history that a
/// landing writes can be public, by weir's one reading of what a path is.
fn without_paths(line: &str) -> String {
    let clean = |line: &str| weir_words::clean(line, &weir_words::Known::default()).words;
    let line = clean(line);
    // weir keeps what follows a home's `~`, which names the person's folders
    // too. Below a home with a name it is a path whole.
    if line.contains("<home>/") {
        clean(&line.replace("<home>/", "/home/~"))
    } else {
        line
    }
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

    /// The title and every word, with what is missing where `lacking`.
    fn whole(&self, lacking: bool) -> String {
        let lacks = self.missing.iter().filter(|_| lacking);
        let lacks: String = lacks.map(|thing| format!("{MISSING}{thing}\n")).collect();
        format!("{lacks}{}\n\n{}", self.title, self.body.trim())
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

/// The columns that a unit's number takes in the look, under whose title its
/// words stand.
const NUMBER: usize = 3;

/// What each unit of a sheet is drawn with.
struct Drawing<'a> {
    proposed: &'a Proposed,
    plan: &'a Plan,
    statements: &'a Statements,
    /// What each unit is for, by its id.
    purposes: &'a BTreeMap<&'a str, Purpose>,
    /// What came into the proposal since it was made.
    since: &'a Since,
    /// Whether every unit is for each intent that the sheet names.
    are_alike: bool,
    look: &'a Look<'a>,
    /// The number of each unit, by its id.
    numbers: BTreeMap<String, usize>,
    /// Whether the sheet leaves out some of a unit's words or its rules'
    /// statements.
    cut: bool,
}

/// The title of `goal`, or `name`, the bolt's, in plain words where it has
/// none.
fn goal_title(goal: &str, name: &str) -> String {
    match titled_goal(goal).0 {
        "" => title(name),
        goal => goal.to_owned(),
    }
}

/// The kind and the points of `unit`, in words.
fn kind_words(unit: &ProposedUnit) -> String {
    format!("{}, {}", unit.kind, counted(unit.points as usize, "point"))
}

impl Drawing<'_> {
    /// Adds the bolt `shown` of `repository` to `page`: its goal's title, and
    /// under it the goal's other words, two lines of them at most but on the
    /// full sheet, whether it is new, and its name, and on the full sheet its id
    /// and its owner.
    fn bolt(&mut self, page: &mut Page, standing: &Standing, repository: &str, shown: &BoltChange) {
        put(page, &goal_title(&shown.goal, &shown.name));
        let words = titled_goal(&shown.goal).1;
        let two = first_two(words, 0, &self.look.terminal).filter(|_| !self.look.full);
        self.cut |= two.is_some();
        put(page, two.as_deref().unwrap_or(words));
        let made = if shown.is == BoltIs::New {
            "new"
        } else {
            "open"
        };
        let mut named = format!("{made} bolt {}", shown.name);
        if self.look.full {
            named.push_str(&format!(", {}", shown.bolt));
            if standing.owner(&shown.bolt).is_some() {
                named.push_str(&format!(
                    "\n{}",
                    owner_words(standing, &shown.bolt, repository)
                ));
            }
        }
        pages::add(page, Weight::Dim, 0, &named);
    }

    /// What stands beside the title of `unit`: what the proposal does to it,
    /// or of one that it adds the kind and the points.
    fn note(&self, unit: &ProposedUnit) -> String {
        match unit.does {
            Does::Add => kind_words(unit),
            Does::Change => {
                let held = before(self.proposed, unit).map(|held| held.points);
                match held.filter(|held| *held != unit.points) {
                    Some(held) => {
                        let points = counted(unit.points as usize, "point");
                        format!("changed: {points}, was {held}")
                    }
                    None => "changed".to_owned(),
                }
            }
            Does::Move => match moved_from(self.proposed, unit) {
                Some(CameFrom {
                    bolt: Some(id),
                    name,
                }) => {
                    let goal = self.plan.bolt(id).map_or("", |bolt| bolt.goal.as_str());
                    let from = goal_title(goal, name.as_deref().unwrap_or(id));
                    format!("moved here from {from}")
                }
                Some(CameFrom { bolt: None, .. }) => "moved here from no bolt".to_owned(),
                None => "moved here".to_owned(),
            },
            Does::Drop => "dropped".to_owned(),
        }
    }

    /// Adds `unit` to `page`: each thing that its words say is missing, its
    /// number, its title and what the proposal does to it, and under them its
    /// words, what else the proposal changes of it, its rules and what it comes
    /// after.
    fn unit(&mut self, page: &mut Page, unit: &ProposedUnit) {
        let full = self.look.full;
        let now = Words::of(&unit.words, &unit.name);
        let number = self.numbers.get(&unit.id).copied().unwrap_or_default();
        for thing in &now.missing {
            page.push(Item::new(State::Waits, format!("missing: {thing}")));
        }
        page.push(Item::numbered(number, &now.title).note(self.note(unit)));
        if let Some(mark) = self.since.marks.get(&unit.id) {
            let said = match mark {
                SinceMade::Added => "Added to this plan later.",
                SinceMade::Changed => "Changed in this plan later.",
            };
            pages::add(page, Weight::Plain, NUMBER, said);
        }
        if full {
            let mut named = format!("unit: {}, {}", unit.name, unit.id);
            if unit.does != Does::Add {
                named.push_str(&format!(", {}", kind_words(unit)));
            }
            pages::add(page, Weight::Dim, NUMBER, &named);
        }
        let mut text = String::new();
        let mut say = |label: &str, words: &str| {
            text.push_str(&labelled(&format!("{label}: "), words));
        };
        let before = words_before(self.proposed, unit);
        if let (Some(was), true) = (&before, full) {
            let is_lacking = was.missing != now.missing;
            say("was", &was.whole(is_lacking));
            say("now", &now.whole(is_lacking));
        } else {
            let two = first_two(&now.body, NUMBER, &self.look.terminal).filter(|_| !full);
            self.cut |= two.is_some();
            text = match two {
                Some(two) => two,
                None if full => now.body.clone(),
                // An empty line between two lines says nothing.
                None => with_no_empty_line(&now.body),
            };
            text.push('\n');
            let is_new = |was: &Words| was.title != now.title || was.body.trim() != now.body.trim();
            if before.as_ref().is_some_and(is_new) {
                self.cut = true;
                let every = &self.look.commands.every;
                text.push_str(&format!("Its words are new too. \"{every}\" shows both.\n"));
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
        let changed = changed_but(self.proposed, unit, !full);
        if !changed.is_empty() {
            say("changed", &changed.join("; "));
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
            say(
                if names.len() == 1 { "rule" } else { "rules" },
                &names.join(", "),
            );
        }
        if let Some(after) = self.after(unit) {
            text.push_str(&format!("after {after}\n"));
        }
        pages::add(page, Weight::Plain, NUMBER, &text);
    }

    /// The units that `unit` comes after: each by its number on the sheet, and
    /// then each that is not on it by its title; none where it waits for none.
    fn after(&self, unit: &ProposedUnit) -> Option<String> {
        // A wait for where work runs is said whole, on the sheet or not.
        let number = |wait: &Wait| {
            let number = self.numbers.get(wait.unit()).copied();
            number.filter(|_| wait.is_merged())
        };
        let mut numbers: Vec<usize> = unit.waits.iter().filter_map(number).collect();
        numbers.sort_unstable();
        let others = unit.waits.iter().filter(|wait| number(wait).is_none());
        let others =
            others.map(|wait| wait.words(&title_by_id(self.proposed, self.plan, wait.unit())));
        let named: Vec<String> = numbers.iter().map(usize::to_string).chain(others).collect();
        (!named.is_empty()).then(|| listing(&named))
    }
}

/// `units` as JSON, each unit that a unit waits for by its id and its
/// name, the intents that it serves, whether it came or changed since the
/// proposal was made, each moved unit with where it came from, and each unit
/// whose title or words the proposal changes with those that the plan held.
fn units_json(drawing: &Drawing<'_>, units: &[&ProposedUnit]) -> Vec<Value> {
    let Drawing {
        proposed,
        plan,
        purposes,
        since,
        ..
    } = drawing;
    units
        .iter()
        .map(|unit| {
            let comes_after: Vec<Value> = unit
                .waits
                .iter()
                .map(|wait| wait_json(wait, &unit_name(proposed, plan, wait.unit())))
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
                "since_made": since.marks.get(&unit.id),
                "was": was,
            })
        })
        .collect()
}

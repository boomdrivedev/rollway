//! `rollway approve`, `rollway send-back` and `rollway drop`: a member's
//! answer to one part of a waiting proposal, signed on the host by their
//! own key through weir's signing crate
//! (a-members-answer-in-rollway-is-signed-on-the-host-with-their-own-key;
//! a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom;
//! a-proposal-takes-a-yes-for-each-owners-part;
//! weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace).
//!
//! The answer reads the store and shuts it, names the proposal and the
//! part, which `--part` names by its owner where the proposal has several,
//! and judges the act against the standing before any key is asked. It
//! then finds the key and checks its type, checks the whole event with its
//! notes as the store does at the commit, and tells the member what the
//! answer takes, has the key sign the RFC 8785 JSON of the event's
//! arguments without `signature` and checks the signature, through the two
//! steps of [`signing`] that an approval of a bolt shares, with no store
//! open while the key waits for its touch
//! (a-rollway-command-opens-its-store-only-to-read-or-write-it). It writes
//! `v1.ProposalPartAnswered`, which the rules judge again at the head. It
//! names the proposal and the part by the hashes that the member read, so an
//! answer to a proposal that changed since is refused, and says so.
//!
//! With `--only` an approval is for some bolts alone, each by its name
//! ([`super::only`]). Bolts of several parts take one signature for each part: all are
//! judged before the first, and written in one write after the last, or none is.
//!
//! An approval names, before the key signs, each unit of an earlier plan
//! that starts with it ([`super::starts`]), and says after it when it was
//! signed and how many units start now. Where
//! it leaves something due on a drive with no cloud, the resident hears of
//! its event and starts the drive's run, and the answer starts none
//! (rollway-has-a-resident-rollway-host). In a terminal the command goes on
//! with the run's lines ([`super::watch`]). Where the yes drops a bolt whose place still stands,
//! the answer gives the command that gives the place up, as `rollway drop
//! --bolt` does ([`bolts::gives_up`]).

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::path::Path;

use livestore_schema::Event as _;
use rollway_rules::act::{Answer as Given, AnswerPart, AnsweredUnit, Read};
use rollway_rules::records::Places;
use rollway_rules::signed::{act_hash, made, part_hash, proposal_hash};
use rollway_rules::{
    judge, turns, Act, Bolt, BoltState, How, PartState, Proposal, ProposalPart, ProposalState,
    Standing, WaitingBolt, WaitingBolts,
};
use serde_json::{json, Value};
use weir_terminal::{Item, Page, State, Weight, Words};

use super::amendments;
use super::bolts;
use super::idle::Idle;
use super::lands;
use super::only::{self, OnlyOf};
use super::planned;
use super::proposals::own;
use super::signing;
use super::starts::Starts;
use super::watch::{self, Follows, Written};
use super::{
    moment, next_command, no_secret, one_waiting, time_of_day, waits_for_cloud, Answer, Host,
    Refused, PROPOSALS,
};
use crate::events::{v1, Event};
use crate::flume;
use crate::ledger::Told;
use crate::pages;
use crate::sheet::{self, Look, OnlyThese, Statements};
use crate::sign::{self, PublicKey, Signer};
use crate::store::drive_store::{Head, Reached, Runs};

/// A member's answer, as its command names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answering {
    Approve,
    SendBack,
    Drop,
}

impl Answering {
    fn given(self) -> Given {
        match self {
            Answering::Approve => Given::Approved,
            Answering::SendBack => Given::SentBack,
            Answering::Drop => Given::Dropped,
        }
    }

    /// The answer's word in the event, and what it does in words.
    fn words(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Answering::Approve => ("approved", "approves", "is approved"),
            Answering::SendBack => ("sent-back", "sends back", "is sent back"),
            Answering::Drop => ("dropped", "drops", "is dropped"),
        }
    }

    /// What a member calls the answer.
    fn named(self) -> &'static str {
        match self {
            Answering::Approve => "approval",
            Answering::SendBack => "send back",
            Answering::Drop => "drop",
        }
    }
}

/// A part by its owner in words: the part of a member, or the part of no
/// owner.
pub(crate) fn part_words(owner: Option<&str>) -> String {
    match owner {
        Some(member) => format!("the part of {member}"),
        None => "the part of no owner".to_owned(),
    }
}

/// `items` in words, joined by commas and a last `and`.
pub(super) fn listed(items: &[String]) -> String {
    match items {
        [] => "none".to_owned(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

/// The owner of the part of `parts`, the parts of proposal `id`, that
/// `part`, `--part`, names by its owner's member id, or `none` for the
/// part of no owner, or the one part where `part` names none: refused
/// naming each part's owner where it names no part of them, or names none
/// of several.
fn chosen(id: &str, parts: &[ProposalPart], part: Option<&str>) -> Result<Option<String>, Refused> {
    let owners: Vec<String> = parts
        .iter()
        .map(|part| part.owner.as_deref().unwrap_or("none").to_owned())
        .collect();
    let named = match part {
        None if parts.len() == 1 => return Ok(parts[0].owner.clone()),
        None => None,
        Some("none") => Some(None),
        Some(member) => Some(Some(member.to_owned())),
    };
    match named {
        Some(owner) if parts.iter().any(|part| part.owner == owner) => Ok(owner),
        Some(owner) => Err(Refused::NotFound {
            words: format!(
                "proposal {id} has no {}: its parts are of {}; name one with --part <member>, or --part none for the part of no owner",
                part_words(owner.as_deref()).trim_start_matches("the "),
                listed(&owners)
            ),
            next: vec![format!("rollway show {id}")],
        }),
        None => Err(Refused::Ambiguous {
            words: format!(
                "proposal {id} has {} parts, of {}: name the part that this answers with --part <member>, or --part none for the part of no owner",
                parts.len(),
                listed(&owners)
            ),
            next: vec![format!("rollway show {id}")],
        }),
    }
}

/// What the answer leaves of proposal `id` in `after`, the standing that
/// it leaves, in words: that the plan changes with it, that the proposal
/// ends dropped, or which of its parts as the change `changes` leaves them
/// still wait.
fn outcome_words(after: &Standing, id: &str, changes: u64) -> String {
    match after.proposal(id).map(|proposal| proposal.state) {
        Some(ProposalState::Approved) => "With it the plan changes.".to_owned(),
        Some(ProposalState::Dropped) => {
            "With it each part is dropped, and the plan stands as it stood.".to_owned()
        }
        _ => {
            let waiting: Vec<String> = after
                .part_standings(id, changes)
                .unwrap_or_default()
                .into_iter()
                .filter(|part| !matches!(part.state, PartState::Approved | PartState::Dropped))
                .map(|part| part_words(part.part.owner.as_deref()))
                .collect();
            format!(
                "The plan does not change with it, and the proposal then waits on {}.",
                listed(&waiting)
            )
        }
    }
}

/// Where proposal `id` stands in `after`, as its answer names it: approved,
/// dropped, or waiting on which of its parts.
fn proposal_words(after: &Standing, id: &str, changes: u64) -> String {
    match after.proposal(id).map(|proposal| proposal.state) {
        Some(ProposalState::Approved) => "the proposal is approved".to_owned(),
        Some(ProposalState::Dropped) => "the proposal is dropped".to_owned(),
        _ => {
            let waiting: Vec<String> = after
                .part_standings(id, changes)
                .unwrap_or_default()
                .into_iter()
                .filter(|part| !matches!(part.state, PartState::Approved | PartState::Dropped))
                .map(|part| part_words(part.part.owner.as_deref()))
                .collect();
            format!("the proposal waits on {}", listed(&waiting))
        }
    }
}

/// The names of the units whose turn comes with the answer, which leaves
/// `after` of `before`.
fn started(before: &Standing, after: &Standing) -> Vec<String> {
    let before = turns(before);
    let started = turns(after).into_iter().filter(|unit| {
        let mut before = before.iter();
        !before.any(|each| each.id == unit.id)
    });
    started.map(|unit| unit.name.clone()).collect()
}

/// `count` units, in words.
pub(super) fn units(count: usize) -> String {
    match count {
        1 => "1 unit".to_owned(),
        more => format!("{more} units"),
    }
}

/// The open bolts of `before` that the answer, which leaves `after`, drops.
fn dropped<'a>(before: &'a Standing, after: &Standing) -> Vec<&'a Bolt> {
    let open = before.plan.bolts.iter().filter(|bolt| bolt.is_open());
    let is_dropped = |bolt: &&Bolt| {
        let held = after.plan.bolt(&bolt.bolt);
        held.is_some_and(|held| held.state == BoltState::Dropped)
    };
    open.filter(is_dropped).collect()
}

/// A member's answer to one part of a proposal, which the rules take on the
/// standing that it was read from, and that no key has signed yet.
pub(super) struct Judged<'a> {
    /// The standing that it is judged on, which an answer before it in the same write
    /// left where it is not the first.
    standing: Cow<'a, Standing>,
    answering: Answering,
    proposal: &'a str,
    owner: Option<String>,
    /// The last change of the proposal, which the answer reads up to.
    changes: u64,
    /// The units that a yes makes or changes, and none of another answer.
    units: Vec<AnsweredUnit>,
    /// The standing that the answer leaves.
    pub(super) after: Standing,
}

impl<'a> Judged<'a> {
    /// The answer `answering` to the part of `owner` of the proposal
    /// `proposal`, on `standing`; refused where the rules refuse it.
    pub(super) fn of(
        standing: &'a Standing,
        answering: Answering,
        proposal: &'a str,
        owner: Option<String>,
    ) -> Result<Judged<'a>, Refused> {
        Judged::on(Cow::Borrowed(standing), answering, proposal, owner, None)
    }

    /// The yes for the bolts of `only` of the proposal `proposal`, on `standing`.
    fn only(standing: &'a Standing, proposal: &'a str, only: &OnlyOf) -> Result<Self, Refused> {
        let (standing, owner) = (Cow::Borrowed(standing), only.owner.clone());
        Judged::on(
            standing,
            Answering::Approve,
            proposal,
            owner,
            Some(&only.units),
        )
    }

    /// The yes for the bolts of `only` that comes after this one in one write.
    fn then(&self, only: &OnlyOf) -> Result<Self, Refused> {
        let (standing, owner) = (Cow::Owned(self.after.clone()), only.owner.clone());
        Judged::on(
            standing,
            Answering::Approve,
            self.proposal,
            owner,
            Some(&only.units),
        )
    }

    /// The answer on `standing`, a yes for the units `only` alone where they are given.
    fn on(
        standing: Cow<'a, Standing>,
        answering: Answering,
        proposal: &'a str,
        owner: Option<String>,
        only: Option<&BTreeSet<String>>,
    ) -> Result<Judged<'a>, Refused> {
        let changes = standing.proposal(proposal);
        let changes = changes.map(Proposal::last_change).unwrap_or_default();
        let mut units = match answering {
            Answering::Approve => standing
                .part_yes_units(proposal, owner.as_deref(), changes)
                .unwrap_or_default(),
            Answering::SendBack | Answering::Drop => Vec::new(),
        };
        if let Some(only) = only {
            units.retain(|unit| only.contains(&unit.unit));
        }
        let part = part_hash(&standing, proposal, owner.as_deref());
        // The rules judge it here on the standing that it reads, which is the
        // newest, and refuse a proposal or a part that is not made before
        // they read its hash.
        let act = Act::AnswerPart(AnswerPart {
            proposal: proposal.to_owned(),
            proposal_hash: proposal_hash(&standing, proposal).unwrap_or_default(),
            part_hash: part.unwrap_or_default(),
            owner: owner.clone(),
            answer: answering.given(),
            changes,
            units: units.clone(),
            read_up_to: Read { number: u64::MAX },
        });
        let mut after = standing.as_ref().clone();
        judge(&mut after, &act)?;
        Ok(Judged {
            standing,
            answering,
            proposal,
            owner,
            changes,
            units,
            after,
        })
    }

    /// The arguments of the answer's `v1.ProposalPartAnswered` with the notes `notes`, at
    /// `at`, which the holder of `key` is yet to sign at `head` after the events `before`
    /// of the same write. An act of the same signer among those is the last one that it
    /// names.
    fn args(
        &self,
        head: &Head,
        before: &[Event],
        key: &PublicKey,
        (notes, at): (&str, &str),
    ) -> Result<Value, Refused> {
        let own = json!({
            "proposal": self.proposal,
            "owner": self.owner,
            "answer": self.answering.words().0,
            "changes": self.changes,
            "units": self.units,
            "notes": notes,
            "at": at,
        });
        let mut maker = head.acts.maker(Some(key));
        let signed = before.iter().map(Event::args);
        let mut signed = signed.filter(|args| args["signature"].is_string());
        if let Some(last) = signed.next_back() {
            maker.signers_last_act = Some(act_hash(&last));
        }
        made(&self.standing, "ProposalPartAnswered", own, &maker).map_err(Refused::Words)
    }

    /// The answer, signed by `signer` as [`signing::signed`] says, for one write
    /// with the events `before` at `head`: it tells the key's holder what
    /// `told` holds.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn signed(
        &self,
        host: &Host,
        head: &Head,
        before: &[Event],
        signer: &dyn Signer,
        given: (&str, &str),
        told: &[Page],
    ) -> Result<Event, Refused> {
        let args = self.args(head, before, signer.public_key(), given)?;
        let event = (v1::ProposalPartAnswered::NAME, args);
        signing::signed(host, signer, head, before, event, told, ACT)
    }
}

/// What a refusal calls the answer.
const ACT: &str = "the answer";

/// That the store would take each of `judged` in one write at `head`, before `key` is
/// asked for the first signature.
fn all_taken(
    head: &Head,
    judged: &[Judged<'_>],
    key: &PublicKey,
    given: (&str, &str),
) -> Result<(), Refused> {
    let mut events: Vec<Event> = Vec::new();
    for one in judged {
        let args = one.args(head, &events, key, given)?;
        events.push(signing::unsigned(
            v1::ProposalPartAnswered::NAME,
            args,
            ACT,
        )?);
    }
    Ok(head.takes(&events, key)?)
}

/// What a member asks of an answer.
#[derive(Clone, Copy, Debug)]
pub struct ToAnswer<'a> {
    pub answering: Answering,
    /// The proposal, or none for the one that waits.
    pub proposal: Option<&'a str>,
    /// The owner of the part, or none for the one part.
    pub part: Option<&'a str>,
    /// The bolts that an approval is for, by their names, or none for the whole part.
    pub only: &'a [String],
    pub notes: Option<&'a str>,
    /// The key, or none for the one that timber names.
    pub key: Option<&'a Path>,
    /// Whether the sheet before the signature has every word.
    pub full: bool,
}

impl<'a> ToAnswer<'a> {
    /// The answer `answering` to the one part of the proposal that waits, with no notes,
    /// signed by the key `key`, else by the one that timber names.
    pub fn of(answering: Answering, key: Option<&'a Path>) -> ToAnswer<'a> {
        ToAnswer {
            answering,
            proposal: None,
            part: None,
            only: &[],
            notes: None,
            key,
            full: false,
        }
    }
}

/// What an answer did to its proposal's bolts.
struct Done<'a> {
    /// Whether it made work of any unit.
    makes_work: bool,
    /// The bolts that are work with it.
    work: Vec<&'a WaitingBolt>,
    /// The bolts that the yes is for and that wait still.
    not_yet: Vec<&'a WaitingBolt>,
    /// What waits after it.
    waits: &'a WaitingBolts,
    /// Whether it left some of the proposal for another answer, or an answer before it
    /// did, so that its words name the bolts.
    is_in_part: bool,
}

impl<'a> Done<'a> {
    /// What the answers `judged` of the proposal `id` did, which leave `after` of
    /// `standing`, of which `before` waited and `waits` waits still.
    fn of(
        (standing, before): (&Standing, &'a WaitingBolts),
        (after, waits): (&Standing, &'a WaitingBolts),
        id: &str,
        judged: &[Judged<'_>],
    ) -> Done<'a> {
        let settled = |standing: &Standing| {
            let proposal = standing.proposal(id);
            proposal.map_or(0, |proposal| proposal.settled.len())
        };
        let had = settled(standing);
        let proposal = after.proposal(id);
        let new = proposal.map_or(&[][..], |proposal| &proposal.settled[had..]);
        let new = || new.iter().filter(|settled| settled.how == How::Work);
        let is_work = |bolt: &&WaitingBolt| {
            let mut bolts = new().flat_map(|settled| &settled.bolts);
            bolt.takes_only() && bolts.any(|work| *work == bolt.bolt)
        };
        let named = |unit: &String| {
            let mut named = judged.iter().flat_map(|judged| &judged.units);
            named.any(|named| named.unit == *unit)
        };
        let still = waits.bolts.iter();
        let still = still.filter(|bolt| bolt.units.iter().any(named));
        Done {
            makes_work: new().next().is_some(),
            work: before.bolts.iter().filter(is_work).collect(),
            not_yet: still.collect(),
            waits,
            is_in_part: had > 0 || proposal.is_some_and(Proposal::waits),
        }
    }

    /// Which bolts are work now, each by its name, or how many where they are more than
    /// three; nothing where none is.
    fn work_words(&self) -> String {
        let names: Vec<String> = self.work.iter().map(|bolt| bolt.name.clone()).collect();
        match names.len() {
            0 => String::new(),
            1 => format!("{} is work now.", names[0]),
            2 | 3 => format!("{} are work now.", listed(&names)),
            more => format!("{more} bolts are work now."),
        }
    }

    /// For whose yes, or for which bolt, each bolt that the yes is for waits still.
    fn not_yet_words(&self) -> String {
        let each = self.not_yet.iter().map(|bolt| {
            let waits = sheet::waits_on(bolt);
            format!("{} waits for {}.", bolt.name, listed(&waits))
        });
        each.collect::<Vec<String>>().join(" ")
    }

    /// How many bolts wait, and how many units with no bolt.
    fn wait_words(&self) -> String {
        let no_bolt: usize = self.waits.no_bolt.values().sum();
        let mut said = Vec::new();
        match self.waits.bolts.len() {
            0 => {}
            1 => said.push("1 bolt waits.".to_owned()),
            more => said.push(format!("{more} bolts wait.")),
        }
        match no_bolt {
            0 => {}
            1 => said.push("1 unit with no bolt waits.".to_owned()),
            more => said.push(format!("{more} units with no bolt wait.")),
        }
        said.join(" ")
    }

    /// The bolts that are work with the answer, as JSON.
    fn json(&self) -> Value {
        let bolt = |bolt: &&WaitingBolt| json!({"bolt": bolt.bolt, "repository": bolt.repository, "name": bolt.name});
        self.work.iter().map(bolt).collect()
    }
}

/// The bolts of `waited` that the yeses `judged` to the proposal `id` are for, as their
/// sheet draws them. Each yes closes what it closes on the standing that it is judged on.
fn only_these(id: &str, judged: &[Judged<'_>], waited: &WaitingBolts) -> OnlyThese {
    let mut these = OnlyThese::default();
    for one in judged {
        let is_named = |unit: &String| one.units.iter().any(|named| named.unit == *unit);
        let bolts = waited.bolts.iter();
        let bolts = bolts.filter(|bolt| bolt.units.iter().any(is_named));
        these.bolts.extend(bolts.map(|bolt| bolt.bolt.clone()));
        these.owners.push(one.owner.clone());
        let given = rollway_rules::Given {
            answer: one.answering.given(),
            owner: one.owner.as_deref(),
            units: Some(&one.units),
        };
        these.closes.extend(one.standing.closes(id, Some(&given)));
        let stays = one.standing.stays_for_merged(id, Some(&given));
        these.stays.extend(stays);
    }
    these
}

/// `sentences` that say something, as one line.
fn sentences(sentences: &[&str]) -> String {
    let said = sentences.iter().filter(|words| !words.is_empty());
    said.copied().collect::<Vec<&str>>().join(" ")
}

/// Answers the part that `asked` names of its proposal, or with none given of the one
/// that waits, or approves the bolts that it names, signed by its key, else by
/// the key that timber names. The member reads the sheet before they
/// sign. An approval of the proposal
/// starts no run: where the drive has no cloud and something is due, it says whether
/// a resident is there to start one.
pub async fn answer(host: &mut Host, asked: &ToAnswer<'_>) -> Result<Written, Refused> {
    let ToAnswer {
        answering,
        proposal: given,
        part,
        only,
        notes,
        key,
        full,
    } = *asked;
    no_secret("/notes", notes.unwrap_or_default())?;
    if answering == Answering::Approve {
        if let Some(idle) = Idle::read(host).await? {
            idle.tell(host);
        }
    }
    let named = host.store.named();
    let read = host
        .store
        .reading_to_sign(|reading| {
            let head = reading.head()?;
            let id = match one_waiting(&head.standing, given, &[], named) {
                Ok(id) => id,
                Err(refused) => return Ok(Err(refused)),
            };
            let columns = own(&reading.proposals()?, &id);
            let has_place = planned::has_place(reading, &id)?;
            Ok(Ok((head, id, columns, has_place, reading.ledger())))
        })
        .await
        .map_err(Refused::Words)?;
    let (head, id, columns, has_place, ledger) = read?;
    let told = Told::of(&*ledger);
    let known = amendments::known(host, &head.standing).await?;
    let standing = &known.standing;
    let proposal = standing.proposal(&id).ok_or_else(|| Refused::NotFound {
        words: format!("no proposal {id} is made"),
        next: vec![PROPOSALS.to_owned()],
    })?;
    let changes = proposal.last_change();
    let parts = standing.parts(&id, changes).unwrap_or_default();
    let judged: Vec<Judged<'_>> = if only.is_empty() || !proposal.waits() {
        let owner = if proposal.waits() {
            chosen(&id, &parts, part)?
        } else {
            parts.first().and_then(|part| part.owner.clone())
        };
        vec![Judged::of(standing, answering, &id, owner)?]
    } else {
        let part = part.map(|part| chosen(&id, &parts, Some(part)));
        let yeses = only::yeses(host, standing, &id, only, part.transpose()?.as_ref())?;
        let mut judged: Vec<Judged<'_>> = Vec::new();
        for yes in &yeses {
            let next = match judged.last() {
                None => Judged::only(standing, &id, yes)?,
                Some(before) => before.then(yes)?,
            };
            judged.push(next);
        }
        judged
    };
    let named: Vec<AnsweredUnit> = judged.iter().flat_map(|one| one.units.clone()).collect();
    let unread = lands::check_yes(host, standing, &id, &named)?;

    let signer = signing::signer(host, key, ACT).await?;

    let (_, does, done) = answering.words();
    let after = &judged[judged.len() - 1].after;
    let waited = standing.waiting_bolts(&id).unwrap_or_default();
    let waits = after.waiting_bolts(&id).unwrap_or_default();
    let of_bolts = Done::of((standing, &waited), (after, &waits), &id, &judged);
    // What the answer is of: a part, or the bolts that were named.
    let whose = if only.is_empty() {
        part_words(judged[0].owner.as_deref())
    } else {
        let is_named = |bolt: &&WaitingBolt| {
            let mut units = named.iter();
            units.any(|named| bolt.units.contains(&named.unit))
        };
        let names = waited.bolts.iter().filter(is_named);
        listed(&names.map(|bolt| bolt.name.clone()).collect::<Vec<String>>())
    };
    let now = (host.clock)();
    let fingerprint = sign::fingerprint(signer.public_key());
    let statements = if full {
        Statements::of(host, standing, &id, &*ledger)
    } else {
        Statements::default()
    };
    let given_by = Some((answering.given(), judged[0].owner.as_deref()));
    let these = (!only.is_empty()).then(|| only_these(&id, &judged, &waited));
    let look = Look {
        only: these,
        asks_touch: !sign::is_plain(signer.public_key()),
        touches: judged.len(),
        ..Look::of(host, standing, &id, full, given_by)
    };
    let mut sheet = sheet::drawn(
        standing,
        &id,
        &columns,
        &statements,
        &head.acts.answers(&id),
        &[],
        "",
        &look,
    )
    .map(|sheet| sheet.pages)
    .unwrap_or_default();
    let makes_work = of_bolts.makes_work;
    let is_yes = makes_work && answering == Answering::Approve;
    let starts = if is_yes {
        Starts::of(host, (standing, after), Some(&id))
    } else {
        Starts::default()
    };
    let does = if full {
        let starts_words = match &started(standing, after)[..] {
            [] => String::new(),
            names => format!(" The units that can then start: {}.", listed(names)),
        };
        format!(
            "This {does} {whose} of proposal {id}, reading its changes up to {changes}, and makes or changes {} units. {}{starts_words} ",
            named.len(),
            outcome_words(after, &id, changes),
        )
    } else if makes_work {
        // The sheet's first line asks it.
        String::new()
    } else if only.is_empty() {
        outcome_words(after, &id, changes)
    } else {
        format!(
            "The plan does not change with it yet. {}",
            of_bolts.not_yet_words()
        )
    };
    let does = if full {
        format!("{does}The key {fingerprint} signs it now.")
    } else {
        does
    };
    let mut also = Page::new();
    starts.ask(&mut also);
    if !does.is_empty() {
        let mut signs = Page::new();
        signs.blank();
        signs.push(Words::new(Weight::Plain, does));
        // The sheet's end, which says what the touch of the key gives, stays
        // the last.
        sheet.insert(sheet.len().saturating_sub(1), signs);
    }
    let of_ledger = sheet::ledger_page(&told);
    let tells = of_ledger.clone().into_iter();
    let tells: Vec<Page> = tells.chain([also]).chain(sheet).collect();
    let signed_at = moment(now);
    let given = (notes.unwrap_or_default(), signed_at.as_str());
    if judged.len() > 1 {
        all_taken(&head, &judged, signer.public_key(), given)?;
    }
    let mut events: Vec<Event> = Vec::new();
    for (at, one) in judged.iter().enumerate() {
        let tells = if at == 0 {
            tells.clone()
        } else {
            let touch = sheet::touch_words("approve", (at + 1, judged.len()), one.owner.as_deref());
            vec![pages::one(Item::new(State::Waits, touch).bold())]
        };
        let signed = one.signed(host, &head, &events, signer.as_ref(), given, &tells)?;
        events.push(signed);
    }
    let dropped = dropped(standing, after);
    let runs = if dropped.is_empty() {
        Ok(Runs::default())
    } else {
        // A bolt can have started while the key waited, and the drop takes its
        // start out of the plan.
        host.store.reading(|reading| reading.runs()).await
    };
    let runs = runs.map_err(Refused::Words)?;
    let reached = host.store.write_all(&events).await?;
    let mut args = events[0].args();
    if events.len() > 1 {
        let each: Vec<Value> = events.iter().map(Event::args).collect();
        args["answers"] = json!(each);
    }
    unread.put(&mut args);
    args["key"] = json!(fingerprint);
    signing::put_touch(&mut args, signer.public_key());
    if reached == Reached::Waits {
        // The proposal stands as it stood until the cloud takes the answer,
        // so its planning run's place stays too.
        args["state"] = json!(ProposalState::Waiting);
        told.put(&mut args);
        let act = format!(
            "Your {} of {whose}, of {},",
            answering.named(),
            time_of_day(now, host.offset)
        );
        let next = next_command(host, &format!("rollway show {id}"));
        let mut answer = waits_for_cloud(&act, next, args);
        answer.pages.extend(of_ledger);
        return Ok(Written::alone(answer));
    }
    // Work can have joined the proposal while the key waited, and waits beside the answer.
    let now_held = host.store.reading(|reading| reading.standing()).await;
    let held = now_held.as_ref().unwrap_or(after);
    let waits = held.waiting_bolts(&id).unwrap_or_default();
    let of_bolts = Done::of((standing, &waited), (held, &waits), &id, &judged);
    let state = held.proposal(&id).map(|proposal| proposal.state);
    args["state"] = json!(state);
    args["bolts"] = of_bolts.json();
    args["bolts_waiting"] = sheet::waiting_json(&waits);
    told.put(&mut args);
    let time = time_of_day(now, host.offset);
    let mut above = Page::new();
    if full {
        let words = format!("{whose} of proposal {id} {done}, reading its changes up to {changes}, signed by {fingerprint}");
        above.push(Words::new(Weight::Plain, words));
    }
    let mut answer = Answer {
        pages: Vec::new(),
        json: args,
        record: None,
    };
    // On a drive with the cloud its broker takes up the work.
    let has_cloud = host.store.syncing().is_some();
    let follows = if makes_work {
        Follows::of(host).await
    } else {
        None
    };
    let nothing = follows.as_ref().and_then(Follows::starts_nothing);
    let (line, unread);
    let mut below = Page::new();
    let mut next = None;
    if is_yes {
        let count = starts.count();
        answer.json["starts"] = json!(count);
        answer.json["from_before"] = starts.json();
        let from_before = starts.words_of_earlier();
        // Where nothing started the yes stands, and a person starts what it brings.
        let words = nothing.unwrap_or_else(|| match (count, has_cloud) {
            // The words before these say it with why.
            (0, _) if starts.not_yet().is_some() => String::new(),
            (0, _) => "No unit starts yet.".to_owned(),
            (_, true) => format!("The cloud starts {}.", units(count)),
            (1, false) => format!("1 unit starts now{from_before}."),
            (_, false) => format!("{} start now{from_before}.", units(count)),
        });
        let bolts = if of_bolts.is_in_part || !only.is_empty() {
            let (work, not_yet) = (of_bolts.work_words(), of_bolts.not_yet_words());
            sentences(&[&work, &not_yet, &of_bolts.wait_words()])
        } else {
            String::new()
        };
        let said = |words: &str| {
            let words = sentences(&[&bolts, starts.not_yet().unwrap_or_default(), words]);
            format!("Approved, signed at {time}. {words}")
        };
        line = said(&words);
        unread = said(watch::UNREAD);
    } else if !only.is_empty() {
        line = format!(
            "Approved, signed at {time}. {} No unit starts yet.",
            of_bolts.not_yet_words()
        );
        unread = line.clone();
        answer.json["starts"] = json!(0);
    } else {
        let changes = held.proposal(&id).map_or(changes, Proposal::last_change);
        let signed = format!(
            "Signed at {time}: {whose} {done}, and {}.",
            proposal_words(held, &id, changes)
        );
        let signed = if makes_work && of_bolts.is_in_part {
            sentences(&[&signed, &of_bolts.work_words()])
        } else {
            signed
        };
        // A drop of the last part that waited approves the proposal.
        line = match nothing {
            Some(nothing) => format!("{signed} {nothing}"),
            None => signed.clone(),
        };
        unread = format!("{signed} {}", watch::UNREAD);
        if answering == Answering::Approve {
            answer.json["starts"] = json!(started(standing, after).len());
        }
    }
    // The answer stands whatever flume says.
    if has_place && planned::is_answered(held, &id) {
        if let Err(why) = end_place(host).await {
            let again = match host.store.syncing() {
                None => ", and the next `rollway run` asks again",
                Some(_) => "",
            };
            let words = format!("the planning run's place is still open in flume{again}: {why}");
            pages::add(&mut below, Weight::Plain, 0, &words);
        }
    }
    let left = dropped
        .into_iter()
        .filter_map(|bolt| bolts::gives_up(host, bolt, &runs));
    let left: Vec<(String, String)> = left.collect();
    if !left.is_empty() {
        let commands: Vec<&str> = left.iter().map(|(_, command)| command.as_str()).collect();
        answer.json["give_up"] = json!(commands);
    }
    for (words, command) in &left {
        below.push(pages::command(words, command));
    }
    if state == Some(ProposalState::Waiting) {
        let command = next_command(host, "rollway show");
        below.push(pages::command("See what still waits: ", &command));
        next = Some(command);
    }
    if let Some(next) = next {
        answer.json["next"] = json!([next]);
    }
    let with = |line: &str| {
        let pages = [above.clone(), pages::plain(line), below.clone()];
        pages.into_iter().chain(of_ledger.clone()).collect()
    };
    answer.pages = with(&line);
    let Some(follows) = follows else {
        return Ok(Written::alone(answer));
    };
    let mut written = Written::followed(host, answer, with(&unread), follows);
    if !is_yes {
        // A window finds the work of a yes by it, and a drop is none.
        written.run = None;
    }
    Ok(written)
}

/// Ends the place of each planning run whose proposal is answered, or gives
/// why one stays open.
async fn end_place(host: &Host) -> Result<(), String> {
    let mut places = Places::default();
    let drive = host.store.drive().as_str();
    places.take(&flume::launches(&*host.run, drive, 0)?.records);
    let left = planned::end(host, &places).await?;
    match left.into_iter().next() {
        Some((_, change)) => Err(change.words.unwrap_or_default()),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::time::Duration;

    use rollway_rules::act::WorkType;
    use rollway_rules::signed::act_hash;
    use rollway_rules::{launch_id, Rule, UnitState};
    use serde_json::{json, Value};
    use ssh_key::SshSig;
    use time::UtcOffset;
    use weir_resident::kit::cloud::TOKEN;
    use weir_resident::kit::{self, Answer as Said, Kit, Scripted, Setup};
    use weir_resident::store::DriveId;

    use super::*;
    use crate::commands::propose::propose;
    use crate::commands::run::scripts::{launch_of_bolt, starts_bolt};
    use crate::commands::support::flat;
    use crate::commands::support::{self, id, made_bolt, unit, AT, PLACE, SIGNATURE};
    use crate::commands::{Outcome, Vars};
    use crate::ledger::own::{plain, Log};
    use crate::sign::soft::{Made, SoftKeys, ABSENT};
    use crate::sign::{Key, Keys, SignError, Signer};
    use crate::store::DriveStore;
    use crate::timber::script::Script;

    /// The answer of a command that returns.
    async fn answer(
        host: &mut Host,
        answering: Answering,
        given: Option<&str>,
        part: Option<&str>,
        notes: Option<&str>,
        key: Option<&Path>,
        full: bool,
    ) -> Outcome {
        let written = written(host, answering, given, part, notes, key, full).await;
        written.map(|written| written.returned(host))
    }

    /// The written answer of a command.
    async fn written(
        host: &mut Host,
        answering: Answering,
        given: Option<&str>,
        part: Option<&str>,
        notes: Option<&str>,
        key: Option<&Path>,
        full: bool,
    ) -> Result<Written, Refused> {
        let asked = ToAnswer {
            proposal: given,
            part,
            notes,
            full,
            ..ToAnswer::of(answering, key)
        };
        super::answer(host, &asked).await
    }

    /// The host of a test with keys made in software, and the path of a
    /// security key among them.
    fn host_with_key(kit: &Kit) -> (Host, SoftKeys, PathBuf) {
        let mut host = support::host(kit, "");
        let keys = SoftKeys::default();
        let path = kit.state().join("id_ed25519_sk");
        keys.make(&path, Made::Ed25519Sk);
        host.keys = Box::new(keys.clone());
        (host, keys, path)
    }

    /// Member A, who owns the first unit's part of a proposal of two parts.
    const ADA: &str = "mbr-0b6f4d2e-5c1a-4e8b-9f3d-7a2c6e1b8d40";
    /// Member B, who owns the second unit's part.
    const SAM: &str = "mbr-7a2c6e1b-8d40-4e8b-9f3d-0b6f4d2e5c1a";

    /// Makes the waiting proposal `0xa1`, which makes the bolt `0xb1` with
    /// the units `0xc1` and `0xc2`, with no parts set, so of one part of no
    /// owner.
    async fn waiting(host: &Host) -> String {
        let (proposal, bolt) = (id(0xa1), id(0xb1));
        support::made(
            host,
            &proposal,
            &[made_bolt(&bolt, "the-bolt")],
            &[
                unit(&id(0xc1), Some(&bolt), "first", &[]),
                unit(&id(0xc2), Some(&bolt), "second", &[]),
            ],
        )
        .await;
        proposal
    }

    /// Makes the waiting proposal of [`waiting`], with its parts set at
    /// change 0: the unit `0xc1` in `ADA`'s part, and the unit `0xc2` in
    /// the part of `second`, a member or none, each part with the bolt.
    async fn of_two_parts(host: &Host, second: Option<&str>) -> String {
        let proposal = waiting(host).await;
        let parts = [
            json!({"owner": ADA, "intents": [], "bolts": [id(0xb1)], "units": [id(0xc1)]}),
            json!({"owner": second, "intents": [], "bolts": [id(0xb1)], "units": [id(0xc2)]}),
        ];
        support::write(
            host,
            "v1.ProposalPartsSet",
            json!({"proposal": proposal, "change": 0, "parts": parts, "at": AT}),
        )
        .await;
        proposal
    }

    /// The arguments of the last `v1.ProposalPartAnswered` of `proposal` that the
    /// store's log holds.
    async fn answered(host: &Host, proposal: &str) -> Option<Value> {
        host.store
            .reading(|reading| reading.event(v1::ProposalPartAnswered::NAME, "proposal", proposal))
            .await
            .unwrap()
    }

    /// Approved work that nothing runs is said before a yes is signed, and
    /// before no other answer.
    #[test]
    fn a_yes_beside_work_that_nothing_runs() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let left = [support::no_bolt(&id(0xc9), "tidy")];
            support::approved(&host, id(0xa9), &[], &left).await;
            let proposal = waiting(&host).await;
            let warned = support::warned(&mut host);
            for (answering, expected) in [
                (Answering::SendBack, ""),
                (
                    Answering::Approve,
                    "Nothing runs on this drive, and 1 unit waits for it. \
                     Start it: rollway host\n",
                ),
            ] {
                // The yes is refused, and what nothing runs is said still.
                let given = (
                    Some(proposal.as_str()),
                    Some("Again."),
                    Some(path.as_path()),
                );
                let (proposal, notes, key) = given;
                let _ = answer(&mut host, answering, proposal, None, notes, key, false).await;
                assert_eq!(warned.take(), expected);
            }
        });
    }

    /// A yes of a proposal of one part with `--notes "Yes."`: the store
    /// holds one `v1.ProposalPartAnswered`, approved, naming the part's owner, none,
    /// reading the proposal's last change, with the notes, and the plan
    /// holds the bolt open with its two units queued.
    #[test]
    fn a_yes() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            host.offset = UtcOffset::from_hms(6, 51, 0).ok();
            let proposal = waiting(&host).await;
            let answer = answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                None,
                Some("Yes."),
                Some(&path),
                false,
            )
            .await
            .unwrap();
            assert_eq!(answer.json["answer"], "approved");
            assert_eq!(answer.json["state"], "approved");
            assert_eq!(
                support::logged(&kit).await,
                ["v1.ProposalMade", "v1.ProposalPartAnswered"]
            );
            let args = answered(&host, &proposal).await.unwrap();
            assert_eq!(args["answer"], "approved");
            assert_eq!(args["owner"], Value::Null);
            assert_eq!(args["changes"], 0);
            assert_eq!(args["notes"], "Yes.");
            assert_eq!(args["at"], support::NOW);
            assert_eq!(args["format"], "rollway-act/1");
            assert_eq!(args["act"], "ProposalPartAnswered");
            assert_eq!(args["drive"], host.store.drive().as_str());
            assert_eq!(args["read_up_to"]["number"], 1);
            assert_eq!(args["signers_last_act"], Value::Null);
            let (standing, _) = host.store.read().await.unwrap();
            let bolt = standing.plan.bolt(&id(0xb1)).unwrap();
            assert_eq!(bolt.state, BoltState::Open);
            let states: Vec<UnitState> =
                standing.plan.units.iter().map(|unit| unit.state).collect();
            assert_eq!(states, [UnitState::Queued, UnitState::Queued]);
            assert_eq!(keys.signatures(), 1);
            let told = flat(&keys.told());
            assert!(told.starts_with(&flat("Build these 2 units?\n")), "{told}");
            let end = "waits for you  Touch your key to approve.\n\
                       \x20 Ctrl-C leaves, and nothing changes.\n\
                       \x20 Every word that the agents get: rollway show --full\n\
                       \x20 Not like this: rollway send-back, or rollway drop\n";
            assert!(told.ends_with(&flat(end)), "{told}");
            assert!(!told.contains(&proposal), "{told}");
            assert_eq!(
                answer.text(),
                flat("Approved, signed at 3:51 PM. 2 units start now.\nSee it: rollway run --follow\n")
            );
            assert_eq!(answer.json["starts"], 2);
            assert_eq!(answer.json["next"], json!(["rollway run --follow"]));
        });
    }

    /// Notes that hold a secret, and notes past their length, are refused
    /// before the key is told anything or signs, for each answer. The first are
    /// refused by their place.
    #[test]
    fn notes_that_the_store_refuses() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            waiting(&host).await;
            let cases = [
                (support::with_a_secret(), "`/notes`, on line 1: a token"),
                ("a ".repeat(4001), "/notes"),
            ];
            for given in [Answering::Approve, Answering::SendBack, Answering::Drop] {
                for (notes, why) in &cases {
                    let key = Some(&*path);
                    let refused =
                        answer(&mut host, given, None, None, Some(notes), key, false).await;
                    let said = flat(&crate::commands::printed(&refused, false).stderr);
                    assert!(said.contains(why) && !said.contains(notes), "{said}");
                    support::repeats_no_secret(&said);
                    let asked = (keys.signatures(), &*keys.told());
                    assert_eq!(asked, (0, ""), "{given:?} {why}");
                }
            }
            assert_eq!(support::logged(&kit).await, ["v1.ProposalMade"]);
        });
    }

    /// Notes that name a file and a folder of a computer are signed and kept
    /// as they were written.
    #[test]
    fn notes_that_name_a_path() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let proposal = waiting(&host).await;
            let notes = Some(support::WITH_PATHS);
            let given = Answering::SendBack;
            answer(&mut host, given, None, None, notes, Some(&path), false)
                .await
                .unwrap();
            let args = answered(&host, &proposal).await.unwrap();
            assert_eq!(args["notes"], support::WITH_PATHS);
        });
    }

    /// Approves a proposal of the units `units` at 15:51 on the
    /// host's clock, where a resident `answers` or none does, and gives the answer
    /// and how often it looked for one.
    async fn yes_to(kit: &Kit, units: &[Value], answers: bool) -> (Answer, usize) {
        let (mut host, _, path) = host_with_key(kit);
        let looks = support::wakes(&mut host, answers);
        host.offset = UtcOffset::from_hms(6, 51, 0).ok();
        support::made(&host, &id(0xa1), &[], units).await;
        let yes = Answering::Approve;
        let answer = answer(&mut host, yes, None, None, None, Some(&path), false).await;
        assert_eq!(support::logged(kit).await.len(), 2);
        (answer.unwrap(), looks.get())
    }

    /// The first line after the touch, and one look for the resident, after the yes is
    /// written: of three units, of one, and where no resident answers.
    #[test]
    fn a_yes_starts_its_units() {
        for (count, answers, words) in [
            (3, true, "3 units start now."),
            (1, true, "1 unit starts now."),
            (1, false, "Nothing started: no rollway host runs."),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let given: Vec<Value> = (0..count)
                    .map(|n| support::no_bolt(&id(0xc1 + n), &format!("tidy-{n}")))
                    .collect();
                let (answer, looks) = yes_to(&kit, &given, answers).await;
                let (does, next) = if answers {
                    ("See", "rollway run --follow")
                } else {
                    ("Start", "rollway host")
                };
                assert_eq!(
                    answer.text(),
                    flat(&format!(
                        "Approved, signed at 3:51 PM. {words}\n{does} it: {next}\n"
                    ))
                );
                assert_eq!(looks, 1);
                assert_eq!(answer.json["starts"], if answers { count } else { 0 });
                assert_eq!(answer.json["next"], json!([next]));
                let why = if answers {
                    Value::Null
                } else {
                    json!("no rollway host runs")
                };
                assert_eq!(answer.json["not_begun"], why);
            });
        }
    }

    /// Units that were approved before and never started: the words above
    /// the question name them, and the line after the touch and the JSON
    /// count them. While a run is at work, which starts them itself, and
    /// beside the cloud, none is said to start with the yes.
    #[test]
    fn a_yes_names_the_earlier_units_that_it_starts() {
        for (own, runs, asked, words) in [
            (3, "nothing", "This also starts 2 units that you approved before: Mend the gate, sweep up.\nBuild these 3 units?   3 points, because you asked\n", "5 units start now, 2 of them from before."),
            (1, "run", "Build this unit?   1 point, because you asked\n", "1 unit starts now."),
            (1, "cloud", "Build this unit?   1 point, because you asked\n", "The cloud starts 1 unit."),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, keys, path) = host_with_key(&kit);
                let mut gate = support::no_bolt(&id(0xd1), "gate");
                gate["words"] = json!("Mend the gate\n\nIt hangs.");
                let sweep = support::no_bolt(&id(0xd2), "sweep-up");
                support::approved(&host, id(0xa1), &[], &[gate, sweep]).await;
                let units: Vec<Value> = (0..own)
                    .map(|n| support::no_bolt(&id(0xc1 + n), &format!("tidy-{n}")))
                    .collect();
                support::made(&host, &id(0xa2), &[], &units).await;
                let folder = host.store.run().unwrap();
                let _held = match runs {
                    "run" => folder.take().await.unwrap(),
                    _ => None,
                };
                let _cloud = if runs == "cloud" {
                    Some(support::with_the_cloud(&kit, &mut host).await)
                } else {
                    None
                };
                let yes = Answering::Approve;
                let answer = answer(&mut host, yes, None, None, None, Some(&path), false).await;
                let answer = answer.unwrap();
                let told = flat(&keys.told());
                assert!(told.starts_with(&flat(asked)), "{told}");
                let line = format!("Approved, signed at 9:00 AM UTC. {words}\n");
                assert!(answer.text().starts_with(&flat(&line)), "{}", answer.text());
                let earlier = answer.json["from_before"].as_array().unwrap().len();
                assert_eq!(earlier, if runs == "nothing" { 2 } else { 0 });
                assert_eq!(answer.json["starts"], u64::from(own) + earlier as u64);
            });
        }
    }

    /// A yes during a join, with a unit of its own and one from before that never
    /// started: it is written, the words before the key signs and the answer each say
    /// that nothing new starts yet, and neither counts or names a unit that starts.
    #[test]
    fn joining_takes_a_yes_that_starts_nothing_yet() {
        for (new_work, why) in [
            (
                support::joining(),
                "this drive is joining a cloud since 8:15 AM UTC",
            ),
            (
                support::joining_since(support::JOINED_BEFORE),
                "this drive is joining a cloud since 8:15 AM UTC on 10 December",
            ),
            (
                support::not_known(),
                "it is not known whether this drive is joining a cloud: host.toml does not read",
            ),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, keys, path) = host_with_key(&kit);
                support::new_work(&mut host, new_work);
                let gate = support::no_bolt(&id(0xd1), "gate");
                support::approved(&host, id(0xa1), &[], &[gate]).await;
                let own = support::no_bolt(&id(0xc1), "tidy");
                support::made(&host, &id(0xa2), &[], &[own]).await;
                let before = support::logged(&kit).await.len();
                let yes = Answering::Approve;
                let answer = answer(&mut host, yes, None, None, None, Some(&path), false).await;
                let answer = answer.unwrap();
                let says = format!("Nothing new starts yet: {why}.");
                let told = flat(&keys.told());
                assert!(
                    told.starts_with(&format!("{says} Build this unit?")),
                    "{told}"
                );
                assert!(!told.contains("also starts"), "{told}");
                let text = answer.text();
                let line = format!("Approved, signed at 9:00 AM UTC. {says} ");
                assert!(text.starts_with(&line), "{text}");
                assert!(!text.contains("starts now"), "{text}");
                assert_eq!(answer.json["starts"], 0);
                assert_eq!(answer.json["from_before"], json!([]));
                let logged = support::logged(&kit).await;
                assert_eq!(logged.len(), before + 1);
                assert_eq!(logged.last().unwrap(), v1::ProposalPartAnswered::NAME);
            });
        }
    }

    /// A yes whose one unit waits for a unit that runs says that during a join too, since
    /// the join holds nothing back that would start.
    #[test]
    fn joining_is_not_said_where_nothing_would_start() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            support::new_work(&mut host, support::joining());
            let first = id(0xc1);
            support::approved(&host, id(0xa1), &[], &[support::no_bolt(&first, "tidy")]).await;
            let started =
                json!({"unit": first, "place": PLACE, "branch": "main", "at": AT, "seq": 20});
            support::write(&host, "v1.UnitStarted", started).await;
            let mut waits = support::no_bolt(&id(0xc2), "waits");
            waits["waits"] = json!([{"type": "merged", "unit": first}]);
            support::made(&host, &id(0xa2), &[], &[waits]).await;
            let yes = Answering::Approve;
            let answer = answer(&mut host, yes, None, None, None, Some(&path), false).await;
            let text = answer.unwrap().text();
            assert!(text.contains("No unit starts yet."), "{text}");
            assert!(!keys.told().contains("a cloud"), "{}", keys.told());
        });
    }

    /// A yes whose one unit waits for a unit that runs: no unit starts, and
    /// the resident is looked for, as work is left.
    #[test]
    fn a_yes_starts_no_unit_that_waits() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let looks = support::wakes(&mut host, true);
            let first = id(0xc1);
            support::approved(&host, id(0xa1), &[], &[support::no_bolt(&first, "tidy")]).await;
            let started =
                json!({"unit": first, "place": PLACE, "branch": "main", "at": AT, "seq": 20});
            support::write(&host, "v1.UnitStarted", started).await;
            let mut waits = support::no_bolt(&id(0xc2), "waits");
            waits["waits"] = json!([{"type": "merged", "unit": first}]);
            support::made(&host, &id(0xa2), &[], &[waits]).await;
            let yes = Answering::Approve;
            let answer = answer(&mut host, yes, None, None, None, Some(&path), false).await;
            assert_eq!(
                answer.unwrap().text(),flat("Approved, signed at 9:00 AM UTC. No unit starts yet.\nSee it: rollway run --follow\n"));
            assert_eq!(looks.get(), 1);
        });
    }

    /// A yes whose one unit waits for a unit that came back: only a person takes that
    /// one further, so no run comes, and neither a resident nor a run is waited for.
    #[test]
    fn a_yes_whose_unit_waits_for_one_that_came_back() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let looks = support::wakes(&mut host, true);
            let first = id(0xc1);
            support::approved(&host, id(0xa1), &[], &[support::no_bolt(&first, "tidy")]).await;
            let refused = json!({
                "work": {"type": "unit", "id": first},
                "launch": launch_id("local", WorkType::Unit, &first, 1),
                "at": support::NOW, "outcome": "refused", "words": "No policy.",
                "branch": null, "revision": null, "head": null, "seq": 7,
            });
            support::write(&host, "v1.WorkAttemptFinished", refused).await;
            let mut waits = support::no_bolt(&id(0xc2), "waits");
            waits["waits"] = json!([{"type": "merged", "unit": first}]);
            support::made(&host, &id(0xa2), &[], &[waits]).await;
            let yes = Answering::Approve;
            let written = written(&mut host, yes, None, None, None, Some(&path), false).await;
            let written = written.unwrap();
            assert_eq!((&written.run, looks.get()), (&None, 0));
            let answer = written.returned(&host);
            assert_eq!(
                answer.text(),
                flat("Approved, signed at 9:00 AM UTC. No unit starts yet.\nSee it: rollway run --follow\n")
            );
            assert_eq!(
                (&answer.json["starts"], &answer.json["not_begun"]),
                (&json!(0), &Value::Null)
            );
        });
    }

    /// A yes to two units, of which one names a version that another took the place
    /// of: the yes starts the other alone, and the words before the key signs name
    /// that one. With Boom away it starts neither, and is signed all the same.
    #[test]
    fn a_yes_starts_no_unit_on_a_replaced_rule() {
        const OLDER: &str = "a-rule@111111111111";
        for (is_away, names, words) in [
            (false, Some("tidy"), "1 unit starts now."),
            (true, None, "No unit starts yet."),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, keys, path) = host_with_key(&kit);
                let run = Scripted::default();
                if !is_away {
                    let held = [support::CLAIM, "a-rule@222222222222", OLDER];
                    support::holds_in_boom(&run, &held);
                }
                host.run = Box::new(run);
                let _looks = support::wakes(&mut host, true);
                let on = |n: u8, name: &str, rule: &str| {
                    let mut unit = support::no_bolt(&id(0xc0 + n), name);
                    unit["claims"] = json!([rule]);
                    unit
                };
                let given = [on(1, "sweep-up", OLDER), on(2, "tidy", support::CLAIM)];
                support::made(&host, &id(0xa1), &[], &given).await;
                let yes = Answering::Approve;
                let answer = answer(&mut host, yes, None, None, None, Some(&path), true).await;
                let answer = answer.unwrap();
                let told = flat(&keys.told());
                let starts = "The units that can then start: ";
                match names {
                    Some(names) => {
                        assert!(told.contains(&format!("{starts}{names}. ")), "{told}");
                    }
                    None => assert!(!told.contains(starts), "{told}"),
                }
                assert!(answer.text().contains(words), "{}", answer.text());
                assert_eq!(answer.json["starts"], u64::from(names.is_some()));
                assert_eq!(answer.json["from_before"], json!([]));
                let read = host.store.reading(|reading| reading.standing()).await;
                let state = read.unwrap().plan.units;
                assert!(state.iter().all(|unit| unit.state == UnitState::Queued));
            });
        }
    }

    /// A part sent back, one of two parts approved and a proposal dropped look for no
    /// resident; the yes that approves the proposal looks for one.
    #[test]
    fn a_yes_looks_for_the_resident_once_the_proposal_is_approved() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let looks = support::wakes(&mut host, true);
            of_two_parts(&host, Some(SAM)).await;
            for (given, part, runs) in [
                (Answering::SendBack, SAM, 0),
                (Answering::Approve, ADA, 0),
                (Answering::Approve, SAM, 1),
            ] {
                let answered =
                    answer(&mut host, given, None, Some(part), None, Some(&path), false).await;
                answered.unwrap();
                assert_eq!(looks.get(), runs, "{given:?} {part}");
            }
            support::made(
                &host,
                &id(0xa2),
                &[],
                &[support::no_bolt(&id(0xc9), "tidy")],
            )
            .await;
            let drop = Answering::Drop;
            let dropped = answer(&mut host, drop, None, None, None, Some(&path), false).await;
            assert!(dropped.unwrap().text().contains(&flat("is dropped")));
            assert_eq!(looks.get(), 1);
        });
    }

    /// A drop of the last part that waits approves the proposal by the other part's yes:
    /// the command starts no run, and holds no yes to watch one by. Its text ends with the
    /// command that shows the resident's run, or that starts a resident.
    #[test]
    fn a_drop_that_approves_starts_no_run() {
        for (answers, end, next) in [
            (
                false,
                " Nothing started: no rollway host runs.\nStart it: rollway host\n",
                "rollway host",
            ),
            (
                true,
                "\nSee it: rollway run --follow\n",
                "rollway run --follow",
            ),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, _, path) = host_with_key(&kit);
                let looks = support::wakes(&mut host, answers);
                of_two_parts(&host, Some(SAM)).await;
                let (yes, drop) = (Answering::Approve, Answering::Drop);
                let part = Some(ADA);
                let first = answer(&mut host, yes, None, part, None, Some(&path), false).await;
                assert!(first.is_ok(), "{first:?}");
                assert_eq!(looks.get(), 0);
                let part = Some(SAM);
                let written = written(&mut host, drop, None, part, None, Some(&path), false).await;
                let written = written.unwrap();
                assert_eq!(written.run, None);
                let last = written.returned(&host);
                assert_eq!(
                    last.text(),
                    flat(&format!("Signed at 9:00 AM UTC: the part of {SAM} is dropped, and the proposal is approved.{end}"))
                );
                assert_eq!(last.json["next"], json!([next]));
                assert_eq!(looks.get(), 1);
            });
        }
    }

    /// On a drive with the cloud the yes starts nothing here, and says that
    /// the cloud does.
    #[test]
    fn a_yes_starts_nothing_beside_the_cloud() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let looks = support::wakes(&mut host, true);
            support::made(
                &host,
                &id(0xa1),
                &[],
                &[support::no_bolt(&id(0xc1), "tidy")],
            )
            .await;
            let _cloud = support::with_the_cloud(&kit, &mut host).await;
            let yes = Answering::Approve;
            let written = written(&mut host, yes, None, None, None, Some(&path), false).await;
            let written = written.unwrap();
            assert_eq!(written.run, None);
            let answer = written.returned(&host);
            assert_eq!(
                answer.text(),
                flat("Approved, signed at 9:00 AM UTC. The cloud starts 1 unit.\n")
            );
            assert_eq!(answer.json["starts"], 1);
            assert_eq!(answer.json["next"], Value::Null);
            assert_eq!(looks.get(), 0);
        });
    }

    /// A proposal waits to reach a cloud that does not answer, which can put
    /// other events before it: a yes to it is refused before a touch, and
    /// writes nothing.
    #[test]
    fn a_yes_while_an_event_waits_for_the_cloud() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let proposal = waiting(&host).await;
            support::with_a_silent_cloud(&kit, &mut host);
            let before = support::logged(&kit).await;
            let yes = Answering::Approve;
            let id = Some(&*proposal);
            let refused = answer(&mut host, yes, id, None, None, Some(&path), false).await;
            let words = format!("{refused:?}");
            assert!(words.contains("1 event of rollway_local waits"), "{words}");
            assert_eq!(keys.signatures(), 0);
            assert_eq!(support::logged(&kit).await, before);
        });
    }

    /// Each answer with a key that the drive's ledger holds for no member is
    /// refused with the drive's page, though an event waits for the cloud: the
    /// key is told and asked nothing, and nothing is written.
    #[test]
    fn an_answer_with_a_key_that_the_ledger_lacks() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let proposal = waiting(&host).await;
            support::with_a_silent_cloud(&kit, &mut host);
            support::by_ledger(&mut host, &[]);
            let before = support::logged(&kit).await;
            for answering in [Answering::Approve, Answering::SendBack, Answering::Drop] {
                let (id, notes) = (Some(&*proposal), Some("Split it."));
                let refused =
                    answer(&mut host, answering, id, None, notes, Some(&path), false).await;
                let Err(Refused::Words(words)) = refused else {
                    panic!("{refused:?}");
                };
                assert!(words.starts_with("This key isn't yours"), "{words}");
                assert!(words.ends_with("/a/a/d/local"), "{words}");
            }
            assert_eq!(keys.told(), "");
            assert_eq!(keys.signatures(), 0);
            assert_eq!(support::logged(&kit).await, before);
        });
    }

    /// The number of the newest yes: none for a proposal and for a part that
    /// is sent back, then each part's yes, and then a bolt's approval, and
    /// not the event after one.
    #[test]
    fn the_newest_yes_of_each_kind() {
        kit::run(Setup::default(), |kit| async move {
            async fn is(host: &Host, expected: i64) {
                let newest = host.store.reading(|reading| reading.newest_yes());
                assert_eq!(newest.await.unwrap(), expected);
            }
            let (mut host, _, path) = host_with_key(&kit);
            is(&host, 0).await;
            let proposal = of_two_parts(&host, Some(SAM)).await;
            for (given, part, newest) in [
                (Answering::SendBack, SAM, 0),
                (Answering::Approve, ADA, 4),
                (Answering::Approve, SAM, 5),
            ] {
                let id = Some(&*proposal);
                answer(&mut host, given, id, Some(part), None, Some(&path), false)
                    .await
                    .unwrap();
                is(&host, newest).await;
            }
            let bolt = id(0xb1);
            let policy = json!({"bolt": bolt, "policy": "manual", "by": PLACE, "at": AT});
            support::write(&host, "v1.BoltPolicySet", policy).await;
            is(&host, 5).await;
            let approved = json!({
                "bolt": bolt, "artifact": "a".repeat(40), "approver": ADA, "at": AT,
                "signature": SIGNATURE,
            });
            support::write(&host, "v1.BoltApproved", approved).await;
            is(&host, 7).await;

            let whole = id(0xa9);
            support::approved(&host, whole, &[], &[support::no_bolt(&id(0xc9), "tidy")]).await;
            is(&host, 9).await;
        });
    }

    /// The words that the member is told with every word asked for give the
    /// full sheet and what the answer does, and what the key signs is what it
    /// signs without them.
    #[test]
    fn a_yes_that_reads_every_word() {
        let (say, said) = std::sync::mpsc::channel();
        for full in [false, true] {
            let say = say.clone();
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, keys, path) = host_with_key(&kit);
                let proposal = waiting(&host).await;
                let yes = Answering::Approve;
                answer(&mut host, yes, None, None, None, Some(&path), full)
                    .await
                    .unwrap();
                let told = flat(&keys.told());
                let does = format!("This approves the part of no owner of proposal {proposal}");
                assert_eq!(told.contains(&flat(&does)), full, "{told}");
                assert_eq!(told.contains(&flat(support::CLAIM)), full, "{told}");
                let mut args = answered(&host, &proposal).await.unwrap();
                // Each kit makes a key and a store of its own.
                args["signature"] = Value::Null;
                args["read_up_to"]["head"] = Value::Null;
                say.send(args).unwrap();
            });
        }
        assert_eq!(said.recv().unwrap(), said.recv().unwrap());
    }

    /// A member answers two parts, one after the other: the second answer
    /// names the first by its hash, and both count.
    #[test]
    fn the_second_answer_names_the_first() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let proposal = of_two_parts(&host, None).await;
            let mut signed = Vec::new();
            for part in [ADA, "none"] {
                let yes = Answering::Approve;
                let id = Some(&*proposal);
                answer(&mut host, yes, id, Some(part), None, Some(&path), false)
                    .await
                    .unwrap();
                signed.push(answered(&host, &proposal).await.unwrap());
            }
            assert_eq!(signed[0]["signers_last_act"], Value::Null);
            assert_eq!(signed[1]["signers_last_act"], act_hash(&signed[0]));
            let (standing, _) = host.store.read().await.unwrap();
            assert_eq!(standing.plan.units.len(), 2);
        });
    }

    /// Where nothing says whose key signs, a yes is refused with what is
    /// missing, before a touch.
    #[test]
    fn a_yes_with_no_copy_of_the_ledger() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let proposal = waiting(&host).await;
            let unread = crate::ledger::Unread(crate::ledger::NO_LEDGER.to_owned());
            host.store = host.store.clone().by_ledger(std::sync::Arc::new(unread));
            let before = support::logged(&kit).await;
            let yes = Answering::Approve;
            let id = Some(&*proposal);
            let refused = answer(&mut host, yes, id, None, None, Some(&path), false).await;
            let words = format!("{refused:?}");
            assert!(words.contains(crate::ledger::NO_LEDGER), "{words}");
            assert_eq!(keys.signatures(), 0);
            assert_eq!(support::logged(&kit).await, before);
        });
    }

    /// An answer while the ledger is as last read says from when it is, in its
    /// text and in its JSON.
    #[test]
    fn an_answer_by_a_ledger_as_last_read() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let proposal = waiting(&host).await;
            let since = support::ledger_as_last_read(&mut host);
            let yes = Answering::Approve;
            let id = Some(&*proposal);
            let answered = answer(&mut host, yes, id, None, None, Some(&path), false).await;
            let answer = answered.unwrap();
            assert!(answer.text().contains(since), "{}", answer.text());
            assert_eq!(answer.json["ledger_as_last_read"]["since"], since);
        });
    }

    /// An answer whose push meets another event that reached the cloud first,
    /// a change of the proposal or its same parts set anew. The answer names
    /// the store as its sheet read it, so the store passes over a drop, and a yes
    /// whose bolt changed, and the command says so with what to do, and nowhere that it
    /// is signed. A yes that the same parts came before counts, and so does a send back.
    #[test]
    fn an_answer_that_another_event_came_before() {
        for (answering, is_change) in [
            (Answering::Approve, true),
            (Answering::Approve, false),
            (Answering::Drop, true),
            (Answering::Drop, false),
            (Answering::SendBack, true),
            (Answering::SendBack, false),
        ] {
            kit::run(Setup::default(), move |kit| {
                overtaken(kit, answering, is_change)
            });
        }
    }

    /// The answer `answering` whose push a change of the proposal, or its
    /// parts set anew, overtakes.
    async fn overtaken(kit: Kit, answering: Answering, is_change: bool) {
        let (mut host, _, path) = host_with_key(&kit);
        let (store, cloud) = support::synced(&kit).await;
        host.store = store.naming(Some(DriveId::new("d1").unwrap()));
        let proposal = waiting(&host).await;
        // Read before the answer, which holds the store until its push ends.
        let (read, _) = host.store.read().await.unwrap();
        let pushes = cloud.pushes_of(TOKEN).len();
        cloud.hold_pushes_of(TOKEN);
        let first = async {
            while cloud.pushes_of(TOKEN).len() == pushes {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            if is_change {
                let points = json!({
                    "proposal": proposal,
                    "number": 1,
                    "change": {"act": "points", "unit": id(0xc1), "points": 5},
                    "place": PLACE,
                    "signature": null,
                    "at": AT,
                });
                let points = support::as_made(&read, 1, "v1.ProposalChanged", points);
                cloud.write("v1.ProposalChanged", points);
            } else {
                let part = json!({
                    "owner": null, "intents": [], "bolts": [id(0xb1)],
                    "units": [id(0xc1), id(0xc2)],
                });
                let set = json!({"proposal": proposal, "change": 0, "parts": [part], "at": AT});
                cloud.write("v1.ProposalPartsSet", set);
            }
            cloud.let_pushes_go(TOKEN);
        };
        let given = Some(&*proposal);
        let notes = Some("Split it.");
        let answered = answer(&mut host, answering, given, None, notes, Some(&path), false);
        let (answered, ()) = tokio::join!(answered, first);
        let (standing, _) = host.store.read().await.unwrap();
        let held = standing.proposal(&proposal).unwrap();
        if answering == Answering::Approve && !is_change {
            assert_eq!(answered.unwrap().json["state"], "approved");
            assert!(!held.waits());
            return;
        }
        assert!(held.waits());
        if answering == Answering::SendBack {
            answered.expect("a send back counts whatever changed");
            assert_eq!(held.answers.len(), 1);
            return;
        }
        let words = format!("{:?}", answered.expect_err("the answer does not count"));
        assert!(words.contains("the store passed over"), "{words}");
        assert!(words.contains("`rollway show --drive d1`"), "{words}");
        assert!(!words.to_lowercase().contains("signed"), "{words}");
        assert_eq!(held.answers, []);
    }

    /// A proposal whose second unit waits for the first to run on a channel and
    /// on an installation, listed in another order than the hash's: each
    /// answer to it counts, as the tables give the waits that the log gives,
    /// and so the same hash; and the plan keeps both.
    #[test]
    fn an_answer_to_a_unit_that_waits_for_where_work_runs() {
        for (answering, state) in [
            (Answering::Approve, ProposalState::Approved),
            (Answering::SendBack, ProposalState::Waiting),
            (Answering::Drop, ProposalState::Dropped),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, _, path) = host_with_key(&kit);
                let (proposal, bolt, first) = (id(0xa1), id(0xb1), id(0xc1));
                let runs = json!([
                    {"type": "installation", "unit": first, "repository": "boomdrivedev/rollway",
                     "component": "api", "installation": "production", "soak_seconds": null},
                    {"type": "channel", "unit": first, "repository": "boomdrivedev/rollway",
                     "component": "api", "channel": "stable"},
                ]);
                let mut second = unit(&id(0xc2), None, "second", &[]);
                second["waits"] = runs.clone();
                let units = [unit(&first, Some(&bolt), "first", &[]), second];
                support::made(&host, &proposal, &[made_bolt(&bolt, "the-bolt")], &units).await;
                let given = Some(&*proposal);
                let notes = Some("As it is.");
                answer(&mut host, answering, given, None, notes, Some(&path), false)
                    .await
                    .unwrap();
                let read = |reading: &crate::store::drive_store::Reading<'_>| {
                    Ok((reading.standing()?, reading.acts()?.standing().clone()))
                };
                let (tables, log) = host.store.reading(read).await.unwrap();
                assert_eq!(tables, log);
                let held = tables.proposal(&proposal).unwrap();
                assert_eq!(held.state, state);
                assert_eq!(json!(held.units[1].waits), runs);
                if state == ProposalState::Approved {
                    assert_eq!(json!(tables.plan.units[1].waits), runs);
                }
            });
        }
    }

    /// Each answer whose push does not end within the wait: the command says
    /// that it waits, and nowhere that it is signed or that anything starts.
    #[test]
    fn an_answer_that_waits_to_reach_the_cloud() {
        for answering in [Answering::Approve, Answering::SendBack, Answering::Drop] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, keys, path) = host_with_key(&kit);
                let (store, cloud) = support::synced(&kit).await;
                host.store = store;
                let proposal = waiting(&host).await;
                let push_for = Duration::from_millis(200);
                host.store = host.store.clone().waiting(Duration::from_secs(5), push_for);
                cloud.hold_pushes_of(TOKEN);
                let given = Some(&*proposal);
                let notes = Some("As it is.");
                let answered = answer(&mut host, answering, given, None, notes, Some(&path), false);
                let answer = answered.await.unwrap();
                assert_eq!(keys.signatures(), 1);
                assert!(
                    answer.text().contains("waits to reach the cloud"),
                    "{}",
                    answer.text()
                );
                let words = answer.text().to_lowercase();
                for not in ["signed", "is approved", "the cloud starts"] {
                    assert!(!words.contains(not), "{words}");
                }
                assert_eq!(answer.json["waits_for_cloud"], true);
                assert_eq!(answer.json["state"], "waiting");
                assert_eq!(answer.json["starts"], Value::Null);
                assert_eq!(
                    answer.json["next"],
                    json!([format!("rollway show {proposal}")])
                );
                cloud.let_pushes_go(TOKEN);
            });
        }
    }

    /// A yes that names no proposal: of the one that waits it is the
    /// answer; where none waits or two do, it takes nothing, asks no key and
    /// names each that waits.
    #[test]
    fn a_yes_with_no_id() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let yes = Answering::Approve;
            let none = answer(&mut host, yes, None, None, None, Some(&path), false).await;
            assert_eq!(support::kind(none).0, "not_found");

            let proposal = waiting(&host).await;
            let answered = answer(&mut host, yes, None, None, None, Some(&path), false).await;
            assert_eq!(answered.unwrap().json["proposal"], json!(proposal));
            assert_eq!(keys.signatures(), 1);

            let (first, second) = (id(0xa8), id(0xa9));
            let other = "boomdrivedev/boom";
            for (proposal, repository) in [(&first, support::ROLLWAY), (&second, other)] {
                let mut tidy = support::no_bolt(&id(proposal.as_bytes()[31]), "tidy");
                tidy["repository"] = json!(repository);
                support::made(&host, proposal, &[], &[tidy]).await;
            }
            let two = answer(&mut host, yes, None, None, None, Some(&path), false).await;
            let Err(Refused::Ambiguous { words, .. }) = two else {
                panic!("{two:?}");
            };
            assert!(words.contains(&first) && words.contains(&second), "{words}");
            assert_eq!(keys.signatures(), 1);
        });
    }

    /// A send back of `SAM`'s part of a proposal of two parts: the store
    /// holds one `v1.ProposalPartAnswered`, sent back, naming `SAM` and no unit,
    /// the proposal waits, and the plan stands as it stood.
    #[test]
    fn a_proposal_sent_back() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let proposal = of_two_parts(&host, Some(SAM)).await;
            let (before, _) = host.store.read().await.unwrap();
            answer(
                &mut host,
                Answering::SendBack,
                Some(&proposal),
                Some(SAM),
                None,
                Some(&path),
                false,
            )
            .await
            .unwrap();
            let args = answered(&host, &proposal).await.unwrap();
            assert_eq!(args["answer"], "sent-back");
            assert_eq!(args["owner"], SAM);
            assert_eq!(args["units"], json!([]));
            assert_eq!(args["notes"], "");
            let (after, _) = host.store.read().await.unwrap();
            assert_eq!(after.plan, before.plan);
            assert!(after.proposals[0].waits());
        });
    }

    /// A yes of `ADA`'s part of a proposal of two parts, with `--part`
    /// naming `ADA`: the store holds one `v1.ProposalPartAnswered` of `ADA`'s part,
    /// the answer says that the proposal waits on the other part, and the
    /// plan stands as it stood.
    #[test]
    fn the_first_yes_of_two_parts() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let proposal = of_two_parts(&host, Some(SAM)).await;
            let (before, _) = host.store.read().await.unwrap();
            let answer = answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                Some(ADA),
                Some("Keep it small."),
                Some(&path),
                false,
            )
            .await
            .unwrap();
            let args = answered(&host, &proposal).await.unwrap();
            assert_eq!(args["owner"], ADA);
            assert_eq!(
                args["units"],
                json!([{"unit": id(0xc1), "claims": [support::CLAIM]}])
            );
            assert_eq!(answer.json["state"], "waiting");
            assert!(
                answer
                    .text().ends_with(&flat(&format!("the part of {ADA} is approved, and the proposal waits on the part of {SAM}.\nSee what still waits: rollway show\n"))),
                "{}",
                answer.text()
            );
            assert_eq!(answer.json["starts"], 0);
            assert_eq!(answer.json["next"], json!(["rollway show"]));
            assert!(flat(&keys.told()).contains(&flat(&format!(
                "Build this unit?   3 points, because you asked\nyou answer the part of {ADA}: first\n"
            ))));
            assert!(flat(&keys.told()).contains(&flat(&format!(
                "The plan does not change with it, and the proposal then waits on the part of {SAM}."
            ))));
            let (after, _) = host.store.read().await.unwrap();
            assert_eq!(after.plan, before.plan);
            assert!(after.proposals[0].waits());
            // The next one to answer reads the first's yes and its notes.
            let second = written(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                Some(SAM),
                None,
                Some(&path),
                false,
            )
            .await
            .unwrap()
            .returned(&host);
            assert_eq!(second.json["state"], "approved");
            let told = flat(&keys.told());
            let opens = format!(
                "Build this unit?   3 points, because you asked\nyou answer the part of {SAM}: second\n"
            );
            let told = &told[told.find(&flat(&opens)).unwrap()..];
            let first = format!(
                "  the part of {ADA}   approved\n    units: first\n    notes: Keep it small.\n  the part of {SAM}   waiting\n    units: second\n"
            );
            assert!(told.contains(&flat(&first)), "{told}");
        });
    }

    /// A yes of a proposal of `ADA`'s and `SAM`'s parts with no `--part`:
    /// refused naming `ADA` and `SAM`, no key is asked to sign, and the
    /// store holds the events that it held.
    #[test]
    fn no_part_named_of_two() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let proposal = of_two_parts(&host, Some(SAM)).await;
            let refused = answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                None,
                None,
                Some(&path),
                false,
            )
            .await
            .unwrap_err();
            let Refused::Ambiguous { words, .. } = refused else {
                panic!("{refused:?}");
            };
            assert!(words.contains(ADA) && words.contains(SAM), "{words}");
            assert!(words.contains("--part"), "{words}");
            assert_eq!(keys.asked(), []);
            assert_eq!(keys.signatures(), 0);
            assert_eq!(
                support::logged(&kit).await,
                ["v1.ProposalMade", "v1.ProposalPartsSet"]
            );
        });
    }

    /// An answer to a part that the proposal does not have, and to no part
    /// of its two: each of its kind, with the command that gives the
    /// proposal's sheet, by its full id though a prefix named it.
    #[test]
    fn a_part_of_none_and_of_several() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let proposal = of_two_parts(&host, Some(SAM)).await;
            let sheet = json!([format!("rollway show {proposal}")]);
            for (part, expected) in [
                (Some("mbr-nobody"), "not_found"),
                (Some("none"), "not_found"),
                (None, "ambiguous"),
            ] {
                let given = &proposal[..31];
                let yes = Answering::Approve;
                let outcome =
                    answer(&mut host, yes, Some(given), part, None, Some(&path), false).await;
                assert_eq!(
                    support::kind(outcome),
                    (expected.to_owned(), sheet.clone()),
                    "{part:?}"
                );
            }
        });
    }

    /// A yes of a proposal of `ADA`'s part and a part of no owner with
    /// `--part none`: the store holds one `v1.ProposalPartAnswered` whose `owner`
    /// is null, naming the unit of the part of no owner.
    #[test]
    fn the_part_of_no_owner() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let proposal = of_two_parts(&host, None).await;
            answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                Some("none"),
                None,
                Some(&path),
                false,
            )
            .await
            .unwrap();
            assert_eq!(
                support::logged(&kit).await,
                [
                    "v1.ProposalMade",
                    "v1.ProposalPartsSet",
                    "v1.ProposalPartAnswered"
                ]
            );
            let args = answered(&host, &proposal).await.unwrap();
            assert_eq!(args["owner"], Value::Null);
            assert_eq!(
                args["units"],
                json!([{"unit": id(0xc2), "claims": [support::CLAIM]}])
            );
        });
    }

    /// A proposal adds two units, each naming a claim, then a change sets
    /// one unit's points: the yes reads that change and names both units,
    /// each with its claim at the version that the proposal gives it.
    #[test]
    fn a_yes_after_a_change() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let proposal = waiting(&host).await;
            let change = json!({
                "proposal": proposal,
                "number": 1,
                "change": {"act": "points", "unit": id(0xc2), "points": 8},
                "place": PLACE,
                "signature": null,
                "at": AT,
            });
            support::write(&host, "v1.ProposalChanged", change).await;
            answer(
                &mut host,
                Answering::Approve,
                Some(&proposal[..31]),
                None,
                None,
                Some(&path),
                false,
            )
            .await
            .unwrap();
            let args = answered(&host, &proposal).await.unwrap();
            assert_eq!(args["changes"], 1);
            assert_eq!(
                args["units"],
                json!([
                    {"unit": id(0xc1), "claims": [support::CLAIM]},
                    {"unit": id(0xc2), "claims": [support::CLAIM]},
                ])
            );
            let (standing, _) = host.store.read().await.unwrap();
            assert_eq!(standing.plan.unit(&id(0xc2)).unwrap().points, 8);
        });
    }

    /// Makes the proposal `0xa2` beside an open bolt, `loses-one`, of two units: it drops
    /// one of them, and adds a unit to each of the bolts `at-work`, `shared` and
    /// `shared` of another repository. The first is work by a yes for it alone.
    async fn of_each_kind(host: &Host) -> String {
        let (proposal, open) = (id(0xa2), id(0xb9));
        let held = [0xd1, 0xd2].map(|n| unit(&id(n), Some(&open), &format!("held-{n:x}"), &[]));
        support::approved(host, id(0xa1), &[made_bolt(&open, "loses-one")], &held).await;
        let mut dropped = held[0].clone();
        dropped["does"] = json!("drop");
        let [work, here, mut there] = [(0xb1, "at-work"), (0xb2, "shared"), (0xb3, "shared")]
            .map(|(bolt, name)| made_bolt(&id(bolt), name));
        let [first, second, mut third] = [(0xc1, 0xb1), (0xc2, 0xb2), (0xc3, 0xb3)]
            .map(|(n, bolt)| unit(&id(n), Some(&id(bolt)), &format!("unit-{n:x}"), &[]));
        for of_other in [&mut there, &mut third] {
            of_other["repository"] = json!("boomdrivedev/weir");
        }
        let units = [first, second, third, dropped];
        support::made(host, &proposal, &[work, here, there], &units).await;
        support::approved_only(host, &proposal, None, &[&id(0xb1)]).await;
        proposal
    }

    /// Each kind of name that `--only` can give: what it finds, or the words of its
    /// refusal with its kind and the commands that help. No refused one asks for a key
    /// or writes anything.
    #[test]
    fn only_names_a_bolt_that_waits() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let proposal = of_each_kind(&host).await;
            let (standing, _) = host.store.read().await.unwrap();
            let logged = support::logged(&kit).await;
            let mut said = String::new();
            for name in [
                "nothing",
                "Shared Is This",
                "at-work",
                "shared",
                "boomdrivedev/rollway:shared",
                "boomdrivedev/weir:shared",
                "loses-one",
            ] {
                let names = [name.to_owned()];
                let found = only::yeses(&host, &standing, &proposal, &names, None);
                said.push_str(&format!("{name}\n"));
                let refused = match found {
                    Ok(yeses) => {
                        for yes in &yeses {
                            said.push_str(&format!(
                                "  takes {} of {:?}\n",
                                yes.bolts.join(", "),
                                yes.owner
                            ));
                        }
                        continue;
                    }
                    Err(refused) => refused,
                };
                let asked = ToAnswer {
                    only: &names,
                    ..ToAnswer::of(Answering::Approve, Some(&path))
                };
                let again = super::answer(&mut host, &asked).await.unwrap_err();
                assert_eq!(again, refused, "{name}");
                let printed = crate::commands::printed(&Err(refused.clone()), false).stderr;
                let (kind, next) = support::kind::<()>(Err(refused));
                said.push_str(&format!("  {}\n  {kind}, next {next}\n", printed.trim()));
            }
            insta::assert_snapshot!("the-names-of-only", said);
            assert_eq!((keys.asked(), keys.signatures()), (Vec::new(), 0));
            assert_eq!(support::logged(&kit).await, logged);
        });
    }

    /// `--only` is given once or several times, beside `--part`, and not beside `--bolt`,
    /// and no other answer takes it.
    #[test]
    fn only_names_go_with_an_approval_alone() {
        for (line, is_taken) in [
            ("rollway approve --only a", true),
            ("rollway approve 1234 --only a --only b --part mbr-a", true),
            ("rollway approve --only a --notes b --full --key c", true),
            ("rollway approve --only a --bolt b", false),
            ("rollway approve --only", false),
            ("rollway send-back --only a", false),
            ("rollway drop --only a", false),
        ] {
            assert_eq!(crate::command::takes(line), is_taken, "{line}");
        }
    }

    /// A member's signed change gives a unit another kind. A yes is refused
    /// where the kind lands nothing, before the key is told anything, and a
    /// send back is taken. A yes to a kind that flume does not know is taken,
    /// and names it. One of a unit whose kind nobody changed asks flume
    /// nothing of kinds, and so does one of a changed unit that was dropped.
    #[test]
    fn a_yes_after_a_change_of_a_kind() {
        let kind = |kind: &str| json!({"act": "kind", "unit": id(0xc2), "kind": kind});
        let drop = json!({"act": "drop", "unit": id(0xc2)});
        for (changes, answering, refused, unread, asks) in [
            (vec![kind("research")], Answering::Approve, true, false, 1),
            (vec![kind("research")], Answering::SendBack, false, false, 0),
            (vec![kind("polsh")], Answering::Approve, false, true, 1),
            (vec![kind("fix")], Answering::Approve, false, false, 1),
            (
                vec![kind("research"), kind("fix")],
                Answering::Approve,
                false,
                false,
                1,
            ),
            (
                vec![kind("research"), drop],
                Answering::Approve,
                false,
                false,
                0,
            ),
            (vec![], Answering::Approve, false, false, 0),
        ] {
            kit::run(Setup::default(), |kit| async move {
                let (mut host, keys, path) = host_with_key(&kit);
                let flume = support::flume_of_kinds(&json!([
                    {"kind": "flume/research@1", "lands": false},
                    {"kind": "flume/fix@1", "lands": true},
                ]));
                host.run = Box::new(flume.clone());
                let proposal = waiting(&host).await;
                for change in changes {
                    support::a_member_changes(&host, &proposal, change).await;
                }
                let before = support::logged(&kit).await;
                let given = answer(&mut host, answering, None, None, None, Some(&path), false);
                let given = given.await;
                let calls = flume.calls();
                let asked = calls.iter().filter(|call| {
                    let mut given = call.arguments.iter();
                    given.any(|argument| argument == "--binding")
                });
                assert_eq!(asked.count(), asks);
                if refused {
                    let words = flat(&crate::commands::printed(&given, false).stderr);
                    let unit = format!(
                        "unit second of {} is of the kind research",
                        support::ROLLWAY
                    );
                    assert!(words.contains(&unit), "{words}");
                    let back = format!("rollway send-back {proposal}");
                    assert!(words.contains(&back), "{words}");
                    assert_eq!(support::kind(given).0, "invalid_input");
                    assert_eq!((keys.signatures(), &*keys.told()), (0, ""));
                    assert_eq!(support::logged(&kit).await, before);
                    return;
                }
                let json = given.unwrap().json;
                let named = json["kinds_not_read"][0].as_str().unwrap_or_default();
                assert_eq!(named.contains("polsh"), unread, "{json}");
            });
        }
    }

    /// The line of a sheet under a bolt that the yes closes.
    const CLOSES: &str = "Your yes closes this bolt: nothing of it is left.";

    /// The bolt `0xb1`, open, with the unit `0xc1` and, where `beside`, the
    /// unit `0xc2`, and the waiting plan `0xa2`, which makes the bolt `0xb2`
    /// with the unit `0xc3`.
    async fn an_open_bolt_and_a_plan(host: &Host, beside: bool) -> String {
        let (bolt, other) = (id(0xb1), id(0xb2));
        let mut units = vec![unit(&id(0xc1), Some(&bolt), "first", &[])];
        units.extend(beside.then(|| unit(&id(0xc2), Some(&bolt), "second", &[])));
        support::approved(host, id(0xa1), &[made_bolt(&bolt, "the-bolt")], &units).await;
        let units = [unit(&id(0xc3), Some(&other), "third", &[])];
        support::made(host, &id(0xa2), &[made_bolt(&other, "other-bolt")], &units).await;
        id(0xa2)
    }

    /// The bolts of the JSON of the sheet of `host`'s one waiting plan that
    /// the yes closes.
    async fn closes(host: &mut Host) -> Value {
        let sheet = crate::commands::show::show(host, None, false).await;
        sheet.unwrap().json["closes"].clone()
    }

    /// A plan that drops the only unit of an open bolt, or moves it out: the
    /// sheet names the bolt before the key signs, and says that the yes closes
    /// it in place of that it goes to main. A bolt that keeps a unit, queued or
    /// merged, gets no such line, and of one that keeps merged work alone the
    /// sheet says that it stays open and still goes to main.
    #[test]
    fn the_sheet_names_each_bolt_that_the_yes_closes() {
        const STAYS: &str = "This bolt stays open: work that merged into it is not on main yet. \
             The bolt goes to main by itself when each of its units has passed its checks.";
        let first = id(0xc1);
        let drops = json!({"act": "drop", "unit": first});
        let moves = json!({"act": "move", "unit": first, "bolt": id(0xb2)});
        for (change, second, is_closed) in [
            (&drops, None, true),
            (&moves, None, true),
            (&drops, Some("queued"), false),
            (&moves, Some("queued"), false),
            (&drops, Some("merged"), false),
            (&moves, Some("merged"), false),
        ] {
            let change = change.clone();
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, keys, path) = host_with_key(&kit);
                let plan = an_open_bolt_and_a_plan(&host, second.is_some()).await;
                if second == Some("merged") {
                    support::merges(&host, &id(0xc2)).await;
                }
                support::a_member_changes(&host, &plan, change).await;
                let expected = if is_closed {
                    json!([{"bolt": id(0xb1), "repository": support::ROLLWAY, "name": "the-bolt"}])
                } else {
                    json!([])
                };
                assert_eq!(closes(&mut host).await, expected);

                let yes = Answering::Approve;
                let given = answer(&mut host, yes, None, None, None, Some(&path), false).await;
                given.unwrap();
                let told = flat(&keys.told());
                assert_eq!(told.contains(CLOSES), is_closed, "{told}");
                if is_closed {
                    let (_, under) = told.split_once("open bolt the-bolt").unwrap();
                    let (of_bolt, _) = under.split_once(CLOSES).unwrap();
                    assert!(!of_bolt.contains("goes to main"), "{told}");
                    assert_eq!(told.matches("goes to main").count(), 1, "{told}");
                }
                let is_kept = second == Some("merged");
                assert_eq!(told.contains(STAYS), is_kept, "{told}");
                if is_kept {
                    let (_, under) = told.split_once("open bolt the-bolt").unwrap();
                    assert!(under.contains(STAYS), "{told}");
                }
                let (standing, _) = host.store.read().await.unwrap();
                let state = standing.plan.bolt(&id(0xb1)).unwrap().state;
                assert_eq!(state == BoltState::Dropped, is_closed);
            });
        }
    }

    /// A yes with `--only` that moves the last unit in work out of an open bolt with
    /// merged work: its sheet names that bolt too, and says that it stays open.
    #[test]
    fn only_a_bolt_that_leaves_another_with_merged_work() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let plan = an_open_bolt_and_a_plan(&host, true).await;
            support::merges(&host, &id(0xc2)).await;
            let moves = json!({"act": "move", "unit": id(0xc1), "bolt": id(0xb2)});
            support::a_member_changes(&host, &plan, moves).await;
            approve_only(&mut host, &["other-bolt"], None, &path)
                .await
                .unwrap();
            let told = flat(&keys.told());
            let (_, under) = told.split_once("open bolt the-bolt").unwrap();
            assert!(under.contains("This bolt stays open:"), "{told}");
            assert!(!told.contains(CLOSES), "{told}");
            let (standing, _) = host.store.read().await.unwrap();
            assert!(standing.plan.bolt(&id(0xb1)).unwrap().is_open());
        });
    }

    /// A plan of two parts, of which `ADA`'s drops the only unit of an open
    /// bolt: the sheet says it of the yes to that part, whether the other part still
    /// waits or not, and the other part's sheet never, as each has its own bolt. Where
    /// the other part's unit is in that bolt too, a drop of it, which makes the
    /// change, says that the drop closes it. No sheet says of that bolt that it goes to
    /// main.
    #[test]
    fn the_sheet_says_of_the_answered_part_what_it_closes() {
        const DROP_CLOSES: &str = "Your drop closes this bolt: nothing of it is left.";
        let (ada, sam) = (Some(ADA), Some(SAM));
        for (approved, answering, part, in_one_bolt, says, lands) in [
            (None, Answering::Approve, ada, false, Some(CLOSES), 1),
            (None, Answering::Approve, sam, false, None, 1),
            (sam, Answering::Approve, ada, false, Some(CLOSES), 0),
            (ada, Answering::Approve, sam, false, None, 1),
            (ada, Answering::Drop, sam, true, Some(DROP_CLOSES), 1),
            (None, Answering::Drop, ada, false, None, 1),
            (None, Answering::SendBack, ada, false, None, 1),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, keys, path) = host_with_key(&kit);
                let plan = an_open_bolt_and_a_plan(&host, false).await;
                let drops = json!({"act": "drop", "unit": id(0xc1)});
                support::a_member_changes(&host, &plan, drops).await;
                let mut of_sam = id(0xb2);
                if in_one_bolt {
                    of_sam = id(0xb1);
                    let moves = json!({"act": "move", "unit": id(0xc3), "bolt": of_sam});
                    support::a_member_changes(&host, &plan, moves).await;
                }
                let parts = json!([
                    {"owner": ADA, "intents": [], "bolts": [id(0xb1)], "units": [id(0xc1)]},
                    {"owner": SAM, "intents": [], "bolts": [of_sam], "units": [id(0xc3)]},
                ]);
                let change = 1 + u8::from(in_one_bolt);
                let set = json!({"proposal": plan, "change": change, "parts": parts, "at": AT});
                support::write(&host, "v1.ProposalPartsSet", set).await;
                let key = Some(path.as_path());
                if approved.is_some() {
                    let yes = Answering::Approve;
                    let given = answer(&mut host, yes, None, approved, None, key, false).await;
                    given.unwrap();
                }
                let before = keys.told().len();
                let given = answer(&mut host, answering, None, part, None, key, false).await;
                given.unwrap();
                let told = flat(&keys.told()[before..]);
                let said = [CLOSES, DROP_CLOSES]
                    .into_iter()
                    .find(|line| told.contains(line));
                assert_eq!(said, says, "{approved:?} {part:?} {told}");
                assert_eq!(told.matches("goes to main").count(), lands, "{told}");
            });
        }
    }

    /// How flume gives the place of a dropped bolt's name.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Holds {
        /// By the launch of the bolt's start.
        ItsPlace,
        /// By a launch of somebody else.
        Another,
        Nothing,
        /// It gives the clone and does not say what it holds.
        Slow,
        /// It gives nothing at all.
        Away,
    }

    /// A yes that takes the last unit out of a bolt drops the bolt. Where the
    /// bolt had started and its place still stands, or flume does not say, the
    /// answer gives the command that gives the place up, and it names no place
    /// that another launch made.
    #[test]
    fn a_yes_that_drops_a_bolt_with_a_place() {
        const DROP: &str = "flume drop bolt--the-bolt";
        const WHOLE: &str = "flume drop bolt--the-bolt --repository /clones/rollway";
        const STANDS: &str = "The place of bolt the-bolt still stands; give it up: ";
        const NOT_SAID: &str = "flume does not say whether the place of bolt the-bolt still stands";
        let first = id(0xc1);
        let drops = json!({"act": "drop", "unit": first});
        let moves = json!({"act": "move", "unit": first, "bolt": id(0xb2)});
        for (change, starts, holds, says) in [
            (&drops, true, Holds::ItsPlace, Some((STANDS, WHOLE))),
            (&moves, true, Holds::ItsPlace, Some((STANDS, WHOLE))),
            (&drops, true, Holds::Another, None),
            (&drops, true, Holds::Nothing, None),
            (&drops, true, Holds::Slow, Some((NOT_SAID, WHOLE))),
            (&drops, true, Holds::Away, Some((NOT_SAID, DROP))),
            (&drops, false, Holds::Another, None),
        ] {
            let change = change.clone();
            kit::run(Setup::default(), move |kit| async move {
                let (mut host, _, path) = host_with_key(&kit);
                let (bolt, other) = (id(0xb1), id(0xb2));
                let units = [unit(&id(0xc1), Some(&bolt), "first", &[])];
                let bolts = [made_bolt(&bolt, "the-bolt")];
                support::approved(&host, id(0xa1), &bolts, &units).await;
                if starts {
                    starts_bolt(&host, 1, 1).await;
                }
                let units = [unit(&id(0xc2), Some(&other), "second", &[])];
                let bolts = [made_bolt(&other, "other-bolt")];
                support::made(&host, &id(0xa2), &bolts, &units).await;
                support::a_member_changes(&host, &id(0xa2), change).await;

                let flume = Scripted::default();
                if holds != Holds::Away {
                    let clone = json!({"clone": {"folder": "/clones/rollway"}});
                    let asked = ["clone", "--json", support::ROLLWAY];
                    flume.script("flume", &asked, Said::code(0).stdout(clone.to_string()));
                }
                let place = |launch: &str| json!([{"launch_id": launch}]);
                let places = match holds {
                    Holds::ItsPlace => Some(place(&launch_of_bolt(1, 1))),
                    Holds::Another => Some(place("lch-by-hand")),
                    Holds::Nothing => Some(json!([])),
                    Holds::Slow | Holds::Away => None,
                };
                if let Some(places) = places {
                    let status = json!({"status": {"places": places}});
                    let repository = ["--json", "--repository", "/clones/rollway"];
                    let asked = [&["status", "bolt--the-bolt"][..], &repository].concat();
                    flume.script("flume", &asked, Said::code(0).stdout(status.to_string()));
                }
                host.run = Box::new(flume.clone());

                let yes = Answering::Approve;
                let answer = answer(&mut host, yes, None, None, None, Some(&path), false).await;
                let answer = answer.unwrap();
                let (standing, _) = host.store.read().await.unwrap();
                let state = standing.plan.bolt(&bolt).unwrap().state;
                assert_eq!(state, BoltState::Dropped);
                let text = answer.text();
                match says {
                    Some((words, command)) => {
                        assert!(text.contains(&flat(words)), "{holds:?} {text}");
                        assert!(text.contains(command), "{holds:?} {text}");
                        assert_eq!(answer.json["give_up"], json!([command]));
                    }
                    None => {
                        assert!(!text.contains("give it up"), "{holds:?} {text}");
                        assert_eq!(answer.json["give_up"], Value::Null);
                    }
                }
                // Rollway gives no work up itself.
                let calls = flume.calls().into_iter();
                assert!(calls
                    .map(|call| call.arguments)
                    .all(|given| given[0] != "drop"));
            });
        }
    }

    /// Approves the bolts `only` of the proposal that waits, of the part of `part` where
    /// it is given.
    async fn approve_only(
        host: &mut Host,
        only: &[&str],
        part: Option<&str>,
        key: &Path,
    ) -> Outcome {
        let only: Vec<String> = only.iter().map(|name| (*name).to_owned()).collect();
        let asked = ToAnswer {
            only: &only,
            part,
            ..ToAnswer::of(Answering::Approve, Some(key))
        };
        let written = super::answer(host, &asked).await;
        written.map(|written| written.returned(host))
    }

    /// The arguments of each answer that the log holds, in its order.
    async fn answers(kit: &Kit) -> Vec<Value> {
        let events = support::events(kit).await.into_iter();
        let answers = events.filter(|(name, _)| name == v1::ProposalPartAnswered::NAME);
        answers.map(|(_, args)| args).collect()
    }

    /// The names of the bolts of the plan, and of those that wait.
    async fn work_and_waits(host: &Host) -> (Vec<String>, Vec<String>) {
        let (standing, _) = host.store.read().await.unwrap();
        let work = standing.plan.bolts.iter().map(|bolt| bolt.name.clone());
        let waits = standing.waiting_bolts(&id(0xa1)).unwrap().bolts.into_iter();
        (work.collect(), waits.map(|bolt| bolt.name).collect())
    }

    /// A yes for one bolt: its event names the units of that bolt alone, which are in
    /// the plan, queued, and the other bolts wait. A yes with no bolt named then takes
    /// each of them, and the proposal is approved.
    #[test]
    fn only_one_bolt_of_several() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            support::four_bolts(&host, None).await;
            let first = approve_only(&mut host, &support::FOUR[..1], None, &path)
                .await
                .unwrap();
            assert_eq!(first.json["state"], "waiting");
            let yeses = answers(&kit).await;
            let named = yeses[0]["units"].as_array().unwrap().iter();
            let named: Vec<&Value> = named.map(|named| &named["unit"]).collect();
            assert_eq!(named, [&id(0xc1), &id(0xc2), &id(0xc3)]);
            let (standing, _) = host.store.read().await.unwrap();
            let units: Vec<(&str, UnitState)> = standing
                .plan
                .units
                .iter()
                .map(|unit| (unit.name.as_str(), unit.state))
                .collect();
            let queued = UnitState::Queued;
            assert_eq!(
                units,
                [
                    ("unit-c1", queued),
                    ("unit-c2", queued),
                    ("unit-c3", queued)
                ]
            );
            let (work, waits) = work_and_waits(&host).await;
            assert_eq!(work, support::FOUR[..1]);
            assert_eq!(waits, support::FOUR[1..]);

            let yes = Answering::Approve;
            let rest = answer(&mut host, yes, None, None, None, Some(&path), false).await;
            assert_eq!(rest.unwrap().json["state"], "approved");
            assert_eq!(
                work_and_waits(&host).await,
                (support::FOUR.map(str::to_owned).to_vec(), vec![])
            );
            assert_eq!(keys.signatures(), 2);
        });
    }

    /// Two bolts of one part, one of which waits for the other, are approved by one
    /// signature, in whichever order they are named.
    #[test]
    fn only_two_bolts_by_one_signature() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            support::four_bolts(&host, None).await;
            let [first, second, ..] = support::FOUR;
            approve_only(&mut host, &[second, first, second], None, &path)
                .await
                .unwrap();
            assert_eq!(keys.signatures(), 1);
            let (work, waits) = work_and_waits(&host).await;
            assert_eq!(work, [first, second]);
            assert_eq!(waits, support::FOUR[2..]);
        });
    }

    /// A yes for a bolt that waits for one that it leaves out is refused naming that
    /// one, and no key is asked.
    #[test]
    fn only_a_bolt_that_waits_for_one_left_out() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            support::four_bolts(&host, None).await;
            let refused = approve_only(&mut host, &support::FOUR[1..2], None, &path).await;
            let Err(Refused::Rules(refusal)) = refused else {
                panic!("{refused:?}");
            };
            assert_eq!(refusal.rule, Rule::BoltLeftOut);
            assert!(
                refusal.words.contains(support::FOUR[0]),
                "{}",
                refusal.words
            );
            assert_eq!((keys.asked(), answers(&kit).await), (vec![], vec![]));
        });
    }

    /// A part adds a unit to one bolt and drops one of an open bolt: a yes for the first
    /// bolt alone would be signed as one for the whole, so it is refused naming the
    /// open bolt and the command that takes both, and no key is asked.
    #[test]
    fn only_a_bolt_beside_one_that_loses_a_unit() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let open = id(0xb9);
            let held = [0xd1, 0xd2].map(|n| unit(&id(n), Some(&open), &format!("held-{n:x}"), &[]));
            support::approved(&host, id(0xa2), &[made_bolt(&open, "loses-one")], &held).await;
            let mut dropped = held[0].clone();
            dropped["does"] = json!("drop");
            let added = unit(&id(0xc1), Some(&id(0xb1)), "added", &[]);
            let bolts = [made_bolt(&id(0xb1), "gets-one")];
            support::made(&host, &id(0xa1), &bolts, &[added, dropped]).await;
            let refused = approve_only(&mut host, &["gets-one"], None, &path).await;
            let Err(Refused::NotFound { words, next }) = refused else {
                panic!("{refused:?}");
            };
            assert!(
                words.contains("loses-one") && words.contains("`rollway approve`"),
                "{words}"
            );
            assert_eq!(next, ["rollway approve"]);
            assert_eq!((keys.asked(), answers(&kit).await), (vec![], vec![]));
        });
    }

    /// A draft puts a unit into another bolt while the key of a yes for one waits for
    /// its touch: the yes is taken, and the added unit waits with its bolt.
    #[test]
    fn only_one_bolt_while_work_joins_another() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            support::four_bolts(&host, None).await;
            host.keys = Box::new(Meanwhile {
                keys,
                bolt: Some(support::FOUR[2]),
                store: RefCell::new(Some(support::store(&kit))),
            });
            approve_only(&mut host, &support::FOUR[..1], None, &path)
                .await
                .unwrap();
            let (standing, _) = host.store.read().await.unwrap();
            assert_eq!(standing.proposals[0].last_change(), 1);
            assert_eq!(standing.plan.units.len(), 3);
            let waits = standing.waiting_bolts(&id(0xa1)).unwrap().bolts;
            let waits: Vec<(&str, usize)> = waits
                .iter()
                .map(|bolt| (bolt.name.as_str(), bolt.units.len()))
                .collect();
            let [_, second, third, last] = support::FOUR;
            assert_eq!(waits, [(second, 2), (third, 5), (last, 2)]);
        });
    }

    /// One bolt of four while the resident runs, then two more: each answer names what is
    /// work with it and how many bolts wait, counts the units that start, and ends with the
    /// commands for what waits and for the work. The units of the first yes are no units
    /// of the second.
    #[test]
    fn only_says_what_is_work_and_what_waits() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            let looks = support::wakes(&mut host, true);
            support::four_bolts(&host, None).await;
            let [first, second, third, last] = support::FOUR;
            let one = approve_only(&mut host, &[first], None, &path)
                .await
                .unwrap();
            let ends = "See what still waits: rollway show\nSee it: rollway run --follow\n";
            assert_eq!(
                one.text(),
                flat(&format!("Approved, signed at 9:00 AM UTC. {first} is work now. 3 bolts wait. 3 units start now.\n{ends}"))
            );
            assert_eq!(looks.get(), 1);
            assert_eq!(
                one.json["next"],
                json!(["rollway run --follow", "rollway show"])
            );
            let names = |bolts: &Value| -> Vec<String> {
                let bolts = bolts.as_array().unwrap().iter();
                bolts
                    .map(|bolt| bolt["name"].as_str().unwrap().to_owned())
                    .collect()
            };
            assert_eq!(names(&one.json["bolts"]), [first]);
            assert_eq!(names(&one.json["bolts_waiting"]), [second, third, last]);

            let two = approve_only(&mut host, &[second, third], None, &path)
                .await
                .unwrap();
            assert_eq!(
                two.text(),
                flat(&format!("Approved, signed at 9:00 AM UTC. {second} and {third} are work now. 1 bolt waits. 8 units start now, 3 of them from before.\n{ends}"))
            );
            assert_eq!(names(&two.json["bolts"]), [second, third]);
            assert_eq!(two.json["starts"], 8);
            assert_eq!(two.json["from_before"].as_array().unwrap().len(), 3);
        });
    }

    /// More than three bolts are given by their number, and the yes that ends a proposal
    /// says nothing of bolts that wait.
    #[test]
    fn only_says_how_many_bolts_are_work() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, _, path) = host_with_key(&kit);
            support::wakes(&mut host, true);
            support::four_bolts(&host, None).await;
            let all = approve_only(&mut host, &support::FOUR, None, &path)
                .await
                .unwrap();
            let text = all.text();
            let says = "4 bolts are work now. 10 units start now.";
            assert!(
                text.contains(says) && !text.contains("still waits"),
                "{text}"
            );
            assert_eq!(all.json["state"], "approved");
            assert_eq!(all.json["bolts_waiting"], json!([]));
        });
    }

    /// A yes of one of a bolt's two parts makes no work: the words before the key signs
    /// and the answer say whose yes it waits for, no resident is looked for, and the
    /// answer gives no run. The other part's yes then makes it work.
    #[test]
    fn only_says_whose_yes_a_bolt_waits_for() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let looks = support::wakes(&mut host, true);
            support::four_bolts(&host, Some([ADA, SAM])).await;
            let last = support::FOUR[3];
            let first = approve_only(&mut host, &[last], Some(ADA), &path)
                .await
                .unwrap();
            let waits = format!("{last} waits for the yes of {SAM}.");
            assert_eq!(
                first.text(),
                flat(&format!("Approved, signed at 9:00 AM UTC. {waits} No unit starts yet.\nSee what still waits: rollway show\n"))
            );
            assert!(flat(&keys.told()).contains(&flat(&format!(
                "The plan does not change with it yet. {waits}"
            ))));
            assert_eq!(looks.get(), 0);
            assert_eq!(first.json["next"], json!(["rollway show"]));
            assert_eq!(first.json["bolts"], json!([]));
            let held = &first.json["bolts_waiting"][3]["owners"];
            assert_eq!(held[0], json!({"owner": ADA, "units": 1, "approved": true}));
            assert_eq!(held[1]["approved"], false);

            let second = approve_only(&mut host, &[last], Some(SAM), &path)
                .await
                .unwrap();
            let says = format!("{last} is work now. 3 bolts wait. 2 units start now.");
            assert!(second.text().contains(&flat(&says)), "{}", second.text());
            assert_eq!(looks.get(), 1);
        });
    }

    /// Keys that get `touches` touches and then none. Another process can read the
    /// drive's store while each is waited for.
    struct Touches {
        keys: SoftKeys,
        touches: Cell<usize>,
        store: DriveStore,
    }

    struct Touched<'a>(Box<dyn Signer + 'a>, &'a Touches);

    impl Keys for Touches {
        fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, SignError> {
            Ok(Box::new(Touched(self.keys.signer(key)?, self)))
        }
    }

    impl Signer for Touched<'_> {
        fn public_key(&self) -> &PublicKey {
            self.0.public_key()
        }

        fn sign(&self, namespace: &str, act: &[u8]) -> Result<String, SignError> {
            let store = self.1.store.clone();
            let read = std::thread::spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap();
                let (standing, _) = runtime.block_on(store.read()).unwrap();
                standing.plan.units.len()
            });
            assert_eq!(read.join().unwrap(), 0);
            let Some(left) = self.1.touches.get().checked_sub(1) else {
                return Err(SignError::NotSigned {
                    program: "a key".into(),
                    why: "nobody touched it".to_owned(),
                });
            };
            self.1.touches.set(left);
            self.0.sign(namespace, act)
        }

        fn tell(&self, words: &str) {
            self.0.tell(words);
        }
    }

    /// The host of a test whose key gets `touches` touches, over the four bolts of `ADA`,
    /// of `SAM` and of no owner.
    async fn host_of_owners(kit: &Kit, touches: usize) -> (Host, SoftKeys, PathBuf) {
        let (mut host, keys, path) = host_with_key(kit);
        support::four_bolts(&host, Some([ADA, SAM])).await;
        host.keys = Box::new(Touches {
            keys: keys.clone(),
            touches: Cell::new(touches),
            store: support::store(kit),
        });
        (host, keys, path)
    }

    /// A bolt of `ADA`'s part and one of no owner's: the key signs twice, each time told
    /// which of how many it is, and the log holds both answers, the second naming the
    /// first as its signer's last act. Both bolts are work.
    #[test]
    fn only_of_parts_two_bolts_of_two_owners() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_of_owners(&kit, 2).await;
            let [first, _, third, _] = support::FOUR;
            let answer = approve_only(&mut host, &[first, third], None, &path)
                .await
                .unwrap();
            assert_eq!(keys.signatures(), 2);
            let yeses = answers(&kit).await;
            let owners: Vec<&Value> = yeses.iter().map(|yes| &yes["owner"]).collect();
            assert_eq!(owners, [&json!(ADA), &Value::Null]);
            assert_eq!(yeses[0]["signers_last_act"], Value::Null);
            assert_eq!(yeses[1]["signers_last_act"], json!(act_hash(&yeses[0])));
            assert_eq!(answer.json["answers"], json!(yeses));
            let (mut work, waits) = work_and_waits(&host).await;
            work.sort_unstable();
            assert_eq!(work, [third, first]);
            assert_eq!(waits, [support::FOUR[1], support::FOUR[3]]);
            let told = flat(&keys.told());
            let touch = |at: usize, whose: &str| {
                flat(&format!(
                    "Touch your key to approve: {at} of 2, for {whose}."
                ))
            };
            assert!(
                told.contains(&touch(1, &format!("the part of {ADA}"))),
                "{told}"
            );
            assert!(told.contains(&touch(2, "the part of no owner")), "{told}");
        });
    }

    /// The second touch does not come: the command is refused, and the store holds the
    /// events that it held, though the key signed the first.
    #[test]
    fn only_of_parts_with_no_second_touch() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_of_owners(&kit, 1).await;
            let before = support::events(&kit).await;
            let [first, _, third, _] = support::FOUR;
            let refused = approve_only(&mut host, &[first, third], None, &path).await;
            let Err(Refused::Words(words)) = refused else {
                panic!("{refused:?}");
            };
            assert!(words.contains("nobody touched it"), "{words}");
            assert_eq!(keys.signatures(), 1);
            assert_eq!(support::events(&kit).await, before);
        });
    }

    /// A bolt of two parts with no `--part` is refused naming both owners, and with a
    /// part that it is not in, naming them too. No key is asked. With `--part` the yes
    /// is for that part.
    #[test]
    fn only_of_parts_a_bolt_of_two_owners() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_of_owners(&kit, 1).await;
            let both = &support::FOUR[3..];
            for (part, kind) in [(None, "ambiguous"), (Some("none"), "not_found")] {
                let refused = approve_only(&mut host, both, part, &path).await;
                let printed = crate::commands::printed(&refused, false).stderr;
                assert!(printed.contains(ADA) && printed.contains(SAM), "{printed}");
                assert_eq!(support::kind(refused).0, kind);
            }
            assert_eq!((keys.asked(), answers(&kit).await), (vec![], vec![]));
            approve_only(&mut host, both, Some(SAM), &path)
                .await
                .unwrap();
            let yeses = answers(&kit).await;
            assert_eq!(yeses[0]["owner"], SAM);
            assert_eq!(yeses[0]["units"].as_array().unwrap().len(), 1);
            let (standing, _) = host.store.read().await.unwrap();
            assert_eq!(standing.plan.units, []);
        });
    }

    /// Keys whose first signature waits until an agent has proposed a draft of
    /// one unit more, in `bolt` or in none, to the drive's store.
    struct Meanwhile {
        keys: SoftKeys,
        bolt: Option<&'static str>,
        store: RefCell<Option<DriveStore>>,
    }

    struct Waits<'a>(Box<dyn Signer + 'a>, &'a Meanwhile);

    impl Keys for Meanwhile {
        fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, SignError> {
            Ok(Box::new(Waits(self.keys.signer(key)?, self)))
        }
    }

    impl Signer for Waits<'_> {
        fn public_key(&self) -> &PublicKey {
            self.0.public_key()
        }

        fn sign(&self, namespace: &str, act: &[u8]) -> Result<String, SignError> {
            if let Some(store) = self.1.store.take() {
                let bolt = self.1.bolt;
                let joined = std::thread::spawn(move || {
                    let draft = json!({"bolts": [], "units": [{
                        "repository": support::ROLLWAY,
                        "bolt": bolt,
                        "name": "third",
                        "kind": "chore",
                        "words": "The words of third.",
                        "points": 1,
                    }]});
                    let mut host = support::host_of(store, &draft.to_string());
                    let runtime = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .unwrap();
                    let joined = propose(&mut host, Some(PLACE), None);
                    runtime.block_on(joined).unwrap().json["proposals"][0]["added"].clone()
                });
                assert_eq!(joined.join().unwrap(), 1);
            }
            self.0.sign(namespace, act)
        }

        fn tell(&self, words: &str) {
            self.0.tell(words);
        }
    }

    /// A draft joins the proposal while the key of a yes waits for its touch: the
    /// yes is taken for what its member read, and the answer says that the added unit
    /// waits. A second approve names that unit, and the proposal is approved.
    #[test]
    fn a_draft_joins_while_the_key_waits() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let proposal = waiting(&host).await;
            host.keys = Box::new(Meanwhile {
                keys,
                bolt: None,
                store: RefCell::new(Some(support::store(&kit))),
            });
            let yes = Answering::Approve;
            let first = answer(&mut host, yes, None, None, None, Some(&path), false).await;
            let first = first.unwrap();
            assert_eq!(first.json["state"], "waiting");
            let says = "the-bolt is work now. 1 unit with no bolt waits. 2 units start now.";
            let text = first.text();
            assert!(text.contains(says), "{text}");
            let joined = [
                "v1.ProposalMade",
                "v1.ProposalChanged",
                "v1.ProposalPartsSet",
                "v1.ProposalPartAnswered",
            ];
            assert_eq!(support::logged(&kit).await, joined);
            let (standing, _) = host.store.read().await.unwrap();
            assert_eq!(standing.plan.units.len(), 2);
            assert!(standing.proposal(&proposal).unwrap().waits());

            let sheet = crate::commands::show::show(&mut host, None, false).await;
            let sheet = sheet.unwrap().text();
            assert!(sheet.contains("Added to this plan later."), "{sheet}");
            let taken = answer(&mut host, yes, None, None, None, Some(&path), false).await;
            taken.unwrap();
            let (standing, _) = host.store.read().await.unwrap();
            let mut units: Vec<&str> = standing
                .plan
                .units
                .iter()
                .map(|unit| unit.name.as_str())
                .collect();
            units.sort_unstable();
            assert_eq!(units, ["first", "second", "third"]);
            let args = answered(&host, &proposal).await.unwrap();
            assert_eq!(args["changes"], 1);
        });
    }

    /// An approve of a proposal that a member dropped whole: refused under
    /// `proposal-not-waiting`, no key is asked, and the store holds the
    /// events that it held.
    #[test]
    fn an_answer_to_an_answered_proposal() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let proposal = waiting(&host).await;
            let dropped = json!({
                "proposal": proposal,
                "answer": "dropped",
                "changes": 0,
                "units": [],
                "notes": "",
                "signature": SIGNATURE,
                "at": AT,
            });
            support::write(&host, "v1.ProposalAnswered", dropped).await;
            let refused = answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                None,
                None,
                Some(&path),
                false,
            )
            .await
            .unwrap_err();
            assert!(
                matches!(&refused, Refused::Rules(refusal) if refusal.rule == Rule::ProposalNotWaiting),
                "{refused:?}"
            );
            assert_eq!(keys.asked(), []);
            assert_eq!(keys.signatures(), 0);
            assert_eq!(
                support::logged(&kit).await,
                ["v1.ProposalMade", "v1.ProposalAnswered"]
            );
        });
    }

    /// An approve signed by a security key made in software: the event's
    /// signature verifies by that key, in the namespace `rollway`, over the
    /// RFC 8785 JSON of the event's arguments without `signature`.
    #[test]
    fn the_bytes_that_are_signed() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let keys = SoftKeys::default();
            let path = kit.state().join("id_ed25519_sk");
            let key: PublicKey = keys.make(&path, Made::Ed25519Sk);
            host.keys = Box::new(keys.clone());
            let proposal = waiting(&host).await;
            answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                None,
                None,
                Some(&path),
                false,
            )
            .await
            .unwrap();
            let args = answered(&host, &proposal).await.unwrap();
            let mut unsigned = args.clone();
            unsigned.as_object_mut().unwrap().remove("signature");
            let bytes = serde_json_canonicalizer::to_vec(&unsigned).unwrap();
            let signature = SshSig::from_pem(args["signature"].as_str().unwrap()).unwrap();
            assert_eq!(signature.namespace(), "rollway");
            key.verify("rollway", &bytes, &signature).unwrap();
            assert_eq!(
                sign::verify(&key, &bytes, args["signature"].as_str().unwrap()),
                Ok(())
            );
        });
    }

    /// The host of a test on a computer with no account, whose own ledger holds
    /// the plain key `owner` as its owner's and `machine` as a machine's, with
    /// the keys and what timber answers. timber names the owner's key.
    fn on_its_own_computer(kit: &Kit) -> (Host, SoftKeys, Script, [PathBuf; 2]) {
        let mut host = support::host(kit, "");
        let keys = SoftKeys::default();
        let paths = ["owner", "machine"].map(|name| kit.state().join(name));
        // The keys of the seeds 1 and 2, as they are made in turn.
        let [owner, _] = paths.each_ref().map(|path| keys.make(path, Made::Plain));
        let timber = Script::default();
        let log = Log::made(&plain(1)).with_machine(&plain(2), &plain(1));
        timber.ledger(log.given());
        timber.names(&paths[0], &owner);
        host.keys = Box::new(keys.clone());
        host.timber = Box::new(timber.clone());
        host.store = host.store.clone().by_timber(Arc::new(timber.clone()));
        (host, keys, timber, paths)
    }

    /// The words of the refusal of a yes to `proposal`, signed by `key`, else
    /// by the key that timber names, which signs nothing and writes nothing.
    async fn refused_yes(
        kit: &Kit,
        host: &mut Host,
        keys: &SoftKeys,
        proposal: &str,
        key: Option<&Path>,
    ) -> String {
        let before = (keys.signatures(), support::logged(kit).await);
        let yes = Answering::Approve;
        let refused = answer(host, yes, Some(proposal), None, None, key, false).await;
        let after = (keys.signatures(), support::logged(kit).await);
        assert_eq!(after, before);
        match refused {
            Err(Refused::Words(words)) => words,
            other => panic!("{other:?}"),
        }
    }

    /// On a computer with no account, a yes with no `--key` is signed by the
    /// plain key that timber names and counts by the computer's own ledger. The
    /// member is told that the key asks for no touch, and the answer says that
    /// none signed it.
    #[test]
    fn a_yes_by_a_plain_key_of_the_computers_own_ledger() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, _, [owner, _]) = on_its_own_computer(&kit);
            let proposal = waiting(&host).await;
            let yes = Answering::Approve;
            let id = Some(&*proposal);
            let answer = answer(&mut host, yes, id, None, None, None, false).await;
            let answer = answer.unwrap();
            assert_eq!(answer.json["state"], "approved");
            assert_eq!(answer.json["touch"], false);
            assert!(keys.told().contains("asks for no touch"), "{}", keys.told());
            assert_eq!(keys.asked(), [Key::at(owner)]);
            assert_eq!(keys.signatures(), 1);
            let passed_over = host.store.reading(|reading| reading.passed_over());
            assert_eq!(passed_over.await.unwrap(), []);
            assert_eq!(host.store.not_judged(), []);
            let (standing, _) = host.store.read().await.unwrap();
            assert_eq!(standing.plan.units.len(), 2);
        });
    }

    /// Each yes that a computer with no account refuses before a key signs: by
    /// a machine's key, by a file that is now of another key than timber names,
    /// and with no ledger, whose refusal names the command that makes it.
    #[test]
    fn a_yes_that_the_computers_own_ledger_does_not_take() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, timber, [owner, machine]) = on_its_own_computer(&kit);
            let proposal = waiting(&host).await;
            let words = refused_yes(&kit, &mut host, &keys, &proposal, Some(&machine)).await;
            assert!(words.contains("of the machine deploy"), "{words}");

            timber.names(&owner, &plain(2).public_key());
            let words = refused_yes(&kit, &mut host, &keys, &proposal, None).await;
            for key in [plain(1), plain(2)] {
                let key = sign::fingerprint(&key.public_key());
                assert!(words.contains(&key), "{key}: {words}");
            }

            let none = Script::default();
            host.timber = Box::new(none.clone());
            // A computer that never had one keeps nothing of it.
            std::fs::remove_dir_all(kit.data().join("ledgers")).unwrap();
            host.store = host.store.clone().by_timber(Arc::new(none));
            for key in [None, Some(&*owner)] {
                let words = refused_yes(&kit, &mut host, &keys, &proposal, key).await;
                assert!(words.contains("timber init --key <file>"), "{words}");
            }
        });
    }

    /// No `--key`: the signer is asked for the file that timber names, with no
    /// passphrase program. Where Rollway's settings still name a key, the yes is
    /// refused naming the file and the command that names the key to timber.
    #[test]
    fn the_key_that_timber_names() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            let timber = Script::default();
            let key = keys.make(&path, Made::Ed25519Sk);
            timber.names(&path, &key);
            host.timber = Box::new(timber);
            let config = kit.state().join("config");
            let file = config.join("rollway").join("config.toml");
            std::fs::create_dir_all(config.join("rollway")).unwrap();
            std::fs::write(&file, "key = { path = \"~/.ssh/id_ecdsa_sk\" }\n").unwrap();
            host.vars = Vars {
                home: Some(PathBuf::from("/h")),
                xdg_config_home: Some(config),
            };
            let proposal = waiting(&host).await;
            let words = refused_yes(&kit, &mut host, &keys, &proposal, None).await;
            for named in [
                &*file.display().to_string(),
                "timber init --key ~/.ssh/id_ecdsa_sk",
            ] {
                assert!(words.contains(named), "{named}: {words}");
            }
            assert_eq!(keys.asked(), []);

            std::fs::remove_file(&file).unwrap();
            let signer = signing::signer(&host, None, "the answer").await;
            assert!(signer.is_ok());
            assert_eq!(keys.asked(), [Key::at(path)]);
        });
    }

    /// No `--key`, and timber names none: refused naming `--key` and the
    /// command that names one to timber, and nothing is written.
    #[test]
    fn no_key() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, _) = host_with_key(&kit);
            let proposal = waiting(&host).await;
            let words = refused_yes(&kit, &mut host, &keys, &proposal, None).await;
            for named in ["give --key <key>", "timber init --key <file>"] {
                assert!(words.contains(named), "{named}: {words}");
            }
        });
    }

    /// `--key` naming a key whose public half is of the type `ssh-ed25519`:
    /// refused naming `ssh-ed25519`, no signature is made, and nothing is
    /// written.
    #[test]
    fn a_key_that_is_no_security_key() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let keys = SoftKeys::default();
            let path = kit.state().join("id_ed25519");
            keys.make(&path, Made::Plain);
            host.keys = Box::new(keys.clone());
            let proposal = waiting(&host).await;
            let refused = answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                None,
                None,
                Some(&path),
                false,
            )
            .await
            .unwrap_err();
            let Refused::Words(words) = refused else {
                panic!("{refused:?}");
            };
            assert!(words.contains("ssh-ed25519 signs"), "{words}");
            assert_eq!(keys.signatures(), 0);
            assert_eq!(support::logged(&kit).await, ["v1.ProposalMade"]);
        });
    }

    /// The key signs with its user-presence flag unset: refused saying that
    /// the signature does not show its person present, and nothing is
    /// written.
    #[test]
    fn a_signature_with_no_user_presence_flag() {
        kit::run(Setup::default(), |kit| async move {
            let (mut host, keys, path) = host_with_key(&kit);
            keys.set_flags(&path, ABSENT);
            let proposal = waiting(&host).await;
            let refused = answer(
                &mut host,
                Answering::Approve,
                Some(&proposal),
                None,
                None,
                Some(&path),
                false,
            )
            .await
            .unwrap_err();
            let Refused::Words(words) = refused else {
                panic!("{refused:?}");
            };
            assert!(
                words.contains("does not show its person present"),
                "{words}"
            );
            assert_eq!(keys.signatures(), 1);
            assert_eq!(support::logged(&kit).await, ["v1.ProposalMade"]);
        });
    }

    /// Makes the proposal `id` of `named`'s bolts, `bolts` of them, with `units` units of
    /// about a thousand characters, of which those past the first `made` came by changes.
    async fn a_proposal_of(host: &Host, id: usize, named: &str, counts: [usize; 3]) {
        let [bolts, units, made] = counts;
        let of = |kind: usize, n: usize| format!("{:032x}", (id << 24) | (kind << 16) | n);
        let repository = format!("boomdrivedev/{named}");
        let words = "The page says how much is left on the card, in the shop's money. ".repeat(16);
        let unit = |n: usize| {
            let (bolt, name) = (of(1, n % bolts), format!("{named}-unit-{n}"));
            let before = n.checked_sub(bolts).map(|before| of(2, before));
            let waits: Vec<&str> = before.iter().map(String::as_str).collect();
            let mut unit = unit(&of(2, n), Some(&bolt), &name, &waits);
            unit["words"] = json!(words.trim_end());
            unit["repository"] = json!(repository);
            unit
        };
        let all: Vec<Value> = (0..bolts)
            .map(|n| {
                let mut bolt = made_bolt(&of(1, n), &format!("{named}-bolt-{n}"));
                bolt["repository"] = json!(repository);
                bolt
            })
            .collect();
        let first: Vec<Value> = (0..made).map(&unit).collect();
        support::made(host, &of(0, 0), &all, &first).await;
        for n in made..units {
            let mut added = unit(n);
            added.as_object_mut().unwrap().remove("does");
            let change = json!({
                "proposal": of(0, 0),
                "number": n - made + 1,
                "change": {"act": "add", "unit": added},
                "place": PLACE,
                "signature": null,
                "at": AT,
            });
            support::write(host, "v1.ProposalChanged", change).await;
        }
    }

    /// Three proposals wait, one of 444 units in 40 bolts, of which 222 came by changes:
    /// how long its sheet takes, and a yes for one of its bolts, each from the opening
    /// of the store, by a key in software that is touched at once.
    #[test]
    #[ignore = "it measures the release build by hand, and a busy host would fail a limit in seconds"]
    fn a_large_plan() {
        kit::run(Setup::default(), |kit| async move {
            let (host, keys, path) = host_with_key(&kit);
            a_proposal_of(&host, 1, "large", [40, 444, 222]).await;
            a_proposal_of(&host, 2, "second", [6, 60, 30]).await;
            a_proposal_of(&host, 3, "third", [6, 60, 30]).await;
            drop(host);
            let large = format!("{:032x}", 1 << 24);
            let open = || {
                let mut host = support::host(&kit, "");
                host.keys = Box::new(keys.clone());
                host
            };

            let start = std::time::Instant::now();
            let shown = crate::commands::show::show(&mut open(), Some(&large), false).await;
            let drawn = support::plain(&shown.unwrap().pages);
            println!("show: {:.2?}", start.elapsed());
            assert!(drawn.contains("large: 40 bolts wait"), "{drawn}");

            let only = ["large-bolt-7".to_owned()];
            let asked = ToAnswer {
                only: &only,
                proposal: Some(&large),
                ..ToAnswer::of(Answering::Approve, Some(&path))
            };
            let start = std::time::Instant::now();
            let written = super::answer(&mut open(), &asked).await.unwrap();
            println!("approve --only: {:.2?}", start.elapsed());
            let json = written.returned(&open()).json;
            assert_eq!(json["bolts_waiting"].as_array().unwrap().len(), 39);
        });
    }
}

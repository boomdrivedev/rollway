//! An elaboration's whole life: proposed, answered, started, ended and opened
//! again, renamed, joined or left by an intent, and its signals left alone
//! (rollway-holds-an-intents-next-elaboration-for-a-members-yes;
//! rollway-keeps-each-elaborations-life-and-the-place-that-runs-it;
//! rollway-takes-each-elaboration-of-an-intent-with-its-own-answer;
//! an-elaboration-covers-one-or-more-intents-and-curation-gathers-them). None
//! of these acts touches the plan or its proposals.
//!
//! An elaboration starts only by what opened it last, so a computer that comes
//! back late with an older launch starts nothing.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::act::{
    Act, Answer, AnswerElaboration, EndElaboration, IntentOf, ProposeElaboration, ReadSignals,
    RenameElaboration, StartElaboration,
};
use crate::plan::{intent_name, ClosedBy, Elaboration, ElaborationState, Ended, Standing};
use crate::signed::{elaboration_unchanged, sha256};
use crate::verdict::{Refusal, Rule};

/// The act of a member that a start rests on, by its tag `type`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Cause {
    /// A yes to the elaboration, by the hash of the signed act.
    Yes { act: String },
    /// The accept of the intent whose first elaboration it is.
    Intent {
        /// The intent, by its version.
        intent: String,
    },
    /// What a member sent, which opens a closed elaboration again.
    Send {
        /// The entry of Boom's log in which they sent it.
        entry: u64,
    },
}

/// The id of the first elaboration on `drive` of the intent that `intent`
/// names, with its version or without: the first 32 hexadecimal digits of the
/// SHA-256 of `first-elaboration:<drive>:<name>`, so that one proposed twice is
/// one.
pub fn first_elaboration(drive: &str, intent: &str) -> String {
    let text = format!("first-elaboration:{drive}:{}", intent_name(intent));
    sha256(text.as_bytes())[..32].to_owned()
}

/// The id of the launch of the elaboration `elaboration` of `drive` that rests
/// on `cause`, so that one act gives one launch on every computer.
pub fn elaboration_launch_id(drive: &str, elaboration: &str, cause: &Cause) -> String {
    let cause = match cause {
        Cause::Yes { act } => format!("yes:{act}"),
        Cause::Intent { intent } => format!("intent:{intent}"),
        Cause::Send { entry } => format!("send:{entry}"),
    };
    let hash = sha256(format!("elaboration:{drive}:{elaboration}:{cause}").as_bytes());
    format!("lch-{}", &hash[..32])
}

/// That `act`, on `drive`, starts no elaboration by the accept of an intent
/// whose first elaboration it is not. The rules alone do not know the drive,
/// so whoever judges an event of its store asks this too.
pub(crate) fn is_the_intents_first(act: &Act, drive: &str) -> Result<(), Refusal> {
    let Act::StartElaboration(StartElaboration {
        elaboration,
        cause: Cause::Intent { intent },
        ..
    }) = act
    else {
        return Ok(());
    };
    let first = first_elaboration(drive, intent);
    if first == *elaboration {
        return Ok(());
    }
    Err(Refusal::new(
        Rule::ElaborationNotOpened,
        format!(
            "the accept of {intent} starts its first elaboration, {first}, and never {elaboration}, which waits for its own yes"
        ),
    ))
}

impl Elaboration {
    /// Whether a send back or a drop ended it before it ran.
    fn is_over(&self) -> bool {
        matches!(
            self.state,
            ElaborationState::SentBack | ElaborationState::Dropped
        )
    }

    /// Whether it waits or is open.
    fn runs_on(&self) -> bool {
        matches!(
            self.state,
            ElaborationState::Waiting | ElaborationState::Approved
        )
    }

    /// Keeps each of `signals` that it does not hold yet.
    fn new_no_more(&mut self, signals: &[String]) {
        for signal in signals {
            if !self.signals.contains(signal) {
                self.signals.push(signal.clone());
            }
        }
    }

    /// It by its id and its intents.
    pub(crate) fn words(&self) -> String {
        words(&self.elaboration, &self.intents)
    }
}

fn words(elaboration: &str, intents: &[String]) -> String {
    let of = match intents {
        [] => "no intent".to_owned(),
        intents => intents.join(" and "),
    };
    format!("elaboration {elaboration} of {of}")
}

/// Where an elaboration stands, in words.
fn state_words(state: ElaborationState) -> &'static str {
    match state {
        ElaborationState::Waiting => "waiting",
        ElaborationState::Approved => "approved",
        ElaborationState::SentBack => "sent back",
        ElaborationState::Dropped => "dropped",
        ElaborationState::Closed => "closed",
    }
}

/// The elaboration `id` of `standing`, to change.
fn held<'a>(standing: &'a mut Standing, id: &str) -> Result<&'a mut Elaboration, Refusal> {
    let mut elaborations = standing.elaborations.iter_mut();
    let held = elaborations.find(|held| held.elaboration == id);
    held.ok_or_else(|| {
        Refusal::new(
            Rule::ElaborationUnknown,
            format!("elaboration {id} is no elaboration that Rollway holds"),
        )
    })
}

fn not_waiting(elaboration: &Elaboration) -> Refusal {
    Refusal::new(
        Rule::ElaborationNotWaiting,
        format!(
            "{} is {}, not waiting",
            elaboration.words(),
            state_words(elaboration.state)
        ),
    )
}

/// The elaboration `id` of `standing`, to change, that no send back and no
/// drop ended.
fn alive<'a>(standing: &'a mut Standing, id: &str) -> Result<&'a mut Elaboration, Refusal> {
    let held = held(standing, id)?;
    if held.is_over() {
        return Err(not_waiting(held));
    }
    Ok(held)
}

/// That no elaboration but `but` that waits or is open has the name `subject`
/// under any of `intents`, each matched by its own name at any version. The
/// refusal of `named` names each intent under which one has it.
fn name_free(
    standing: &Standing,
    subject: &str,
    intents: &[String],
    but: &str,
    named: &str,
) -> Result<(), Refusal> {
    let taken: Vec<String> = intents
        .iter()
        .filter_map(|intent| {
            let mut held = standing.elaborations.iter();
            let first = held.find(|held| {
                held.elaboration != but
                    && held.runs_on()
                    && held.subject == subject
                    && held.covers(intent)
            })?;
            let state = state_words(first.state);
            Some(format!("{intent} has {}, which is {state}", first.words()))
        })
        .collect();
    if taken.is_empty() {
        return Ok(());
    }
    Err(Refusal::new(
        Rule::ElaborationNameTaken,
        format!(
            "{named} takes the name {subject:?}, and {} by that name",
            taken.join(", and ")
        ),
    ))
}

/// An elaboration proposed, which then waits, where its id is new and its name
/// is free under each of its intents.
pub(crate) fn propose(
    standing: &mut Standing,
    propose: &ProposeElaboration,
) -> Result<(), Refusal> {
    let named = words(&propose.elaboration, &propose.intents);
    if let Some(existing) = standing.elaboration(&propose.elaboration) {
        return Err(Refusal::new(
            Rule::ElaborationExists,
            format!(
                "{named} takes the id of {}, which is {}",
                existing.words(),
                state_words(existing.state)
            ),
        ));
    }
    let ProposeElaboration {
        elaboration,
        subject,
        intents,
        ..
    } = propose;
    name_free(standing, subject, intents, elaboration, &named)?;
    standing.elaborations.push(Elaboration {
        elaboration: propose.elaboration.clone(),
        subject: propose.subject.clone(),
        intents: propose.intents.clone(),
        kind: propose.kind.clone(),
        based_on: propose.based_on.clone(),
        state: ElaborationState::Waiting,
        last_event: 0,
        yes: None,
        host: None,
        signals: Vec::new(),
        launch: None,
        ended: None,
    });
    Ok(())
}

/// A member's answer to an elaboration. A yes opens a proposed one, a closed
/// one again, or an open one that they go on with. A send back or a drop
/// answers a proposed one alone, and leaves its intents free for a new one.
pub(crate) fn answer(standing: &mut Standing, answer: &AnswerElaboration) -> Result<(), Refusal> {
    let held = alive(standing, &answer.elaboration)?;
    if answer.answer != Answer::Approved && !held.waits() {
        return Err(not_waiting(held));
    }
    elaboration_unchanged(held, &answer.elaboration_hash)?;
    each_once(held, &answer.signals)?;
    if answer.answer == Answer::Approved {
        opens(standing, &answer.elaboration)?;
    }
    let held = alive(standing, &answer.elaboration)?;
    match answer.answer {
        Answer::Approved => {
            held.state = ElaborationState::Approved;
            held.yes = Some(answer.act.clone());
            held.host.clone_from(&answer.host);
            held.new_no_more(&answer.signals);
            held.ended = None;
        }
        Answer::SentBack => held.state = ElaborationState::SentBack,
        Answer::Dropped => held.state = ElaborationState::Dropped,
    }
    Ok(())
}

/// Signals that a member left alone, whose words stay with the elaboration and
/// are new no more. One that a yes took along or a member left before is left
/// again with no effect.
pub(crate) fn read_signals(standing: &mut Standing, read: &ReadSignals) -> Result<(), Refusal> {
    let held = alive(standing, &read.elaboration)?;
    each_once(held, &read.signals)?;
    held.new_no_more(&read.signals);
    Ok(())
}

/// That an act on `held` names no signal of `signals` twice.
fn each_once(held: &Elaboration, signals: &[String]) -> Result<(), Refusal> {
    let mut named = BTreeSet::new();
    let twice = signals.iter().find(|signal| !named.insert(*signal));
    twice.map_or(Ok(()), |signal| {
        Err(Refusal::new(
            Rule::NamedTwice,
            format!("the act on {} names signal {signal} twice", held.words()),
        ))
    })
}

/// That the elaboration `id`, where it is closed, opens again under a name
/// that no other took meanwhile.
fn opens(standing: &Standing, id: &str) -> Result<(), Refusal> {
    let Some(closed) = standing.elaboration(id).filter(|held| held.ended.is_some()) else {
        return Ok(());
    };
    name_free(
        standing,
        &closed.subject,
        &closed.intents,
        id,
        &closed.words(),
    )
}

/// A start of an elaboration, only where its cause is what opened it last. It
/// ends the start before it.
pub(crate) fn start(standing: &mut Standing, start: &StartElaboration) -> Result<(), Refusal> {
    let held = alive(standing, &start.elaboration)?;
    let refused = |why: String| Err(Refusal::new(Rule::ElaborationNotOpened, why));
    match &start.cause {
        Cause::Yes { act } if held.yes.as_ref() != Some(act) => {
            return refused(format!(
                "the yes {act} is not what opened {} last: a newer yes, a start or an end came after it",
                held.words()
            ));
        }
        Cause::Intent { intent }
            if held.yes.is_some() || held.launch.is_some() || held.ended.is_some() =>
        {
            return refused(format!(
                "the accept of {intent} starts {} once, and it has a yes, a start or an end",
                held.words()
            ));
        }
        Cause::Send { entry } => match &held.ended {
            None => {
                return refused(format!(
                    "{} is not closed, so entry {entry} of Boom's log opens nothing",
                    held.words()
                ));
            }
            Some(ended) if *entry <= ended.boom_entry => {
                return refused(format!(
                    "{} closed at entry {} of Boom's log, after entry {entry}",
                    held.words(),
                    ended.boom_entry
                ));
            }
            Some(_) => {}
        },
        Cause::Yes { .. } | Cause::Intent { .. } => {}
    }
    opens(standing, &start.elaboration)?;
    let held = alive(standing, &start.elaboration)?;
    held.state = ElaborationState::Approved;
    held.yes = None;
    held.ended = None;
    held.launch = Some(start.launch.clone());
    Ok(())
}

/// An elaboration closed. A yes before it starts nothing from then on. A kind
/// closes the one that its own launch ran last, so that an older launch that
/// ends late closes nothing.
pub(crate) fn end(standing: &mut Standing, end: &EndElaboration) -> Result<(), Refusal> {
    let held = alive(standing, &end.elaboration)?;
    if held.ended.is_some() {
        return Err(Refusal::new(
            Rule::ElaborationClosed,
            format!("{} is closed already", held.words()),
        ));
    }
    if matches!(end.closed_by, ClosedBy::Kind { .. }) && held.launch != end.launch {
        let launch = |launch: &Option<String>| launch.clone().unwrap_or_else(|| "none".to_owned());
        return Err(Refusal::new(
            Rule::LaunchNotLast,
            format!(
                "the end of {} names the launch {}, and the one that ran last is {}",
                held.words(),
                launch(&end.launch),
                launch(&held.launch)
            ),
        ));
    }
    held.state = ElaborationState::Closed;
    held.yes = None;
    held.ended = Some(Ended {
        closed_by: end.closed_by.clone(),
        boom_entry: end.boom_entry,
    });
    Ok(())
}

/// An elaboration's new name, which is free under each of its intents where it
/// waits or is open.
pub(crate) fn rename(standing: &mut Standing, rename: &RenameElaboration) -> Result<(), Refusal> {
    let RenameElaboration {
        elaboration,
        subject,
    } = rename;
    let held = alive(standing, elaboration)?;
    if held.runs_on() {
        let (named, intents) = (held.words(), held.intents.clone());
        name_free(standing, subject, &intents, elaboration, &named)?;
    }
    alive(standing, elaboration)?.subject.clone_from(subject);
    Ok(())
}

/// An intent that an elaboration covers from now on, last in its list, where
/// no other of that intent has its name.
pub(crate) fn join(standing: &mut Standing, join: &IntentOf) -> Result<(), Refusal> {
    let held = alive(standing, &join.elaboration)?;
    let named = held.words();
    if held.intents.contains(&join.intent) {
        return Err(Refusal::new(
            Rule::IntentCovered,
            format!("{named} covers {} already", join.intent),
        ));
    }
    if held.runs_on() {
        let (subject, joined) = (held.subject.clone(), std::slice::from_ref(&join.intent));
        name_free(standing, &subject, joined, &join.elaboration, &named)?;
    }
    let held = alive(standing, &join.elaboration)?;
    held.intents.push(join.intent.clone());
    Ok(())
}

/// An intent that an elaboration covers no more. A member takes off no last
/// one; a last one that was rejected leaves, and the elaboration's end follows.
pub(crate) fn leave(standing: &mut Standing, leave: &IntentOf) -> Result<(), Refusal> {
    let held = alive(standing, &leave.elaboration)?;
    if !held.intents.contains(&leave.intent) {
        return Err(Refusal::new(
            Rule::IntentNotCovered,
            format!("{} does not cover {}", held.words(), leave.intent),
        ));
    }
    if leave.by.is_some() && held.intents.len() == 1 {
        return Err(Refusal::new(
            Rule::IntentLast,
            format!(
                "{} covers no other intent: close it, or add one first",
                held.words()
            ),
        ));
    }
    held.intents.retain(|intent| *intent != leave.intent);
    Ok(())
}

/// Keeps `number`, that of the taken event `act` in the store's order, as that
/// of the newest event about the elaboration that it is about.
pub(crate) fn numbered(standing: &mut Standing, act: &Act, number: u64) {
    let about = match act {
        Act::ProposeElaboration(propose) => &propose.elaboration,
        Act::AnswerElaboration(answer) => &answer.elaboration,
        Act::StartElaboration(start) => &start.elaboration,
        Act::EndElaboration(end) => &end.elaboration,
        Act::RenameElaboration(rename) => &rename.elaboration,
        Act::JoinIntent(of) | Act::LeaveIntent(of) => &of.elaboration,
        Act::ReadSignals(read) => &read.elaboration,
        _ => return,
    };
    if let Ok(held) = held(standing, about) {
        held.last_event = number;
    }
}

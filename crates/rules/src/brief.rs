//! The brief of a unit's launch, one text that the command line on a drive
//! with no cloud and the cloud both give the unit's agent. It holds little
//! of the unit, and the path by which the agent learns the rest from
//! Rollway, Boom and the code. It reads the plan and calls nothing.

use serde::{Deserialize, Serialize};

use crate::act::Answer;
use crate::missing::missing;
use crate::plan::{Standing, Unit};
use crate::proposal::{Part, Proposal, ProposalState};
use crate::tries::Try;

/// The drive that each tool of the family reaches where none is named.
const LOCAL: &str = "local";

/// An intent that a unit serves, as the claims that the unit names reach it
/// (everything-done-for-an-intent-names-it-by-version).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Serves {
    /// The intent, by its version.
    pub intent: String,
    /// Its words at that version, as Boom holds them, or none where nobody
    /// read them there. Rollway names an intent and never keeps its words.
    #[serde(default)]
    pub words: Option<String>,
}

/// The brief of the launch of `unit` on `drive`, in Markdown: what its words
/// say is missing, which its first stage asks for, its words, the intents
/// that it serves with how to read each whole, its claims by version and its
/// bolt's name, and how each earlier try of it ended, each left out where
/// empty, then the path to the rest. It holds nothing of another unit
/// (a-units-launch-carries-only-its-unit;
/// an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).
///
/// `serves` gives the intents of the unit's claims, as Boom holds them.
/// Where nobody asked Boom, it is none, and the brief names the intents of
/// the unit's part of its proposal, which `standing` holds.
pub fn unit_brief(
    standing: &Standing,
    unit: &Unit,
    drive: &str,
    serves: Option<&[Serves]>,
) -> String {
    let claims: Vec<String> = unit
        .claims
        .iter()
        .map(|claim| format!("- {claim}"))
        .collect();
    let bolt = unit.bolt.as_deref().and_then(|id| standing.plan.bolt(id));
    let tried: Vec<String> = standing.tries(&unit.id).iter().map(tried).collect();
    let (lacks, words) = missing(&unit.words);
    let parts = [
        (!lacks.is_empty()).then(|| ask(&lacks)),
        (!words.is_empty()).then(|| words.to_owned()),
        purpose(standing, unit, drive, serves),
        (!claims.is_empty()).then(|| format!("Claims:\n\n{}", claims.join("\n"))),
        bolt.map(|bolt| format!("Bolt: {}", bolt.name)),
        (!tried.is_empty()).then(|| format!("Tried before:\n\n{}", tried.join("\n"))),
        Some(path(&unit.id, drive)),
    ];
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    parts.join("\n\n")
}

/// How one try ended, with the words that its end and its retry gave.
fn tried(each: &Try) -> String {
    let said = each.said();
    match &each.asked {
        Some(asked) => format!("- {said}\n  For the next try: {asked}"),
        None => format!("- {said}"),
    }
}

impl Standing {
    /// The intents of the part of a proposal that the unit `unit` is in, each
    /// by its version, from the newest approved proposal whose parts name an
    /// intent for it. A proposal that waits is nobody's yes, and gives none.
    /// Nor does a part of an approved one that has no yes: a proposal is
    /// approved beside a part that a member dropped.
    /// A part holds the intents of each of its units, so one of them
    /// can be another unit's
    /// (a-unit-is-in-the-part-of-each-owner-of-its-intents).
    pub fn intents_beside(&self, unit: &str) -> Vec<&str> {
        let approved = |proposal: &&Proposal| proposal.state == ProposalState::Approved;
        let mut approved = self.proposals.iter().rev().filter(approved);
        let named = approved.find_map(|proposal| {
            let has_yes = |part: &Part| {
                let answer = proposal.answer_of(part.owner.as_deref());
                answer.is_some_and(|answer| answer.answer == Answer::Approved)
            };
            let intents = proposal.intents_of(unit, has_yes);
            (!intents.is_empty()).then_some(intents)
        });
        named.unwrap_or_default()
    }
}

impl Proposal {
    /// The intents that the proposal's parts name for its unit `unit`, each by
    /// its version and once, whatever a member answered: what a member who
    /// reads the proposal is shown.
    pub fn intents_named(&self, unit: &str) -> Vec<&str> {
        self.intents_of(unit, |_| true)
    }

    /// The intents of each part that holds `unit` and that `counts`.
    fn intents_of(&self, unit: &str, counts: impl Fn(&Part) -> bool) -> Vec<&str> {
        let mut intents: Vec<&str> = Vec::new();
        let parts = self.parts.last().into_iter().flat_map(|set| &set.parts);
        let holds = |part: &&Part| part.units.iter().any(|held| held == unit) && counts(part);
        for intent in parts.filter(holds).flat_map(|part| &part.intents) {
            if !intents.contains(&intent.as_str()) {
                intents.push(intent);
            }
        }
        intents
    }
}

/// What the brief of `unit` says it is for, each intent with how to read it
/// whole, or none where it serves none.
fn purpose(
    standing: &Standing,
    unit: &Unit,
    drive: &str,
    serves: Option<&[Serves]>,
) -> Option<String> {
    let (says, serves) = match serves {
        Some(serves) => ("What this work is for", serves.to_vec()),
        None => {
            let named = standing.intents_beside(&unit.id).into_iter();
            let named = named.map(|intent| Serves {
                intent: intent.to_owned(),
                words: None,
            });
            ("What this work's part of the plan is for", named.collect())
        }
    };
    let options = boom_options(drive);
    let lines = serves.iter().map(|each| {
        let name = each.intent.split('@').next().unwrap_or(&each.intent);
        let intent = &each.intent;
        let named = match &each.words {
            Some(words) => format!("{}\n  The intent `{intent}`", words.trim()),
            None => format!("The intent `{intent}`"),
        };
        format!("- {named}. Read it whole: `boom intent show {name}{options}`")
    });
    let lines: Vec<String> = lines.collect();
    (!lines.is_empty()).then(|| {
        format!(
            "{says}:\n\n{}\n\n\
             The claims below are what has to hold on the way there. Read the intent before you begin, and again whenever you are unsure what your work is for.",
            lines.join("\n")
        )
    })
}

/// The options that name `drive` to `boom`: none where Rollway's is
/// [`LOCAL`], since Boom then reads its host's default, which can have
/// another name.
fn boom_options(drive: &str) -> String {
    if drive == LOCAL {
        String::new()
    } else {
        format!(" --drive {drive}")
    }
}

/// What the brief of a unit that lacks `lacks` says of it. Each stage of the
/// unit reads the same brief, so it names the stage that asks.
fn ask(lacks: &[&str]) -> String {
    let lacks: Vec<String> = lacks.iter().map(|each| format!("- {each}")).collect();
    format!(
        "Missing, and nobody has said it yet:\n\n{}\n\n\
         The first stage of this work stops short here and asks for it, before it plans or writes: the propose stage of a change, or the one stage of a fix or a chore. Never guess it. A stage that has the answer goes on by it.",
        lacks.join("\n")
    )
}

/// The path to what the brief of the unit `unit` leaves out, the same lines
/// for each unit and each kind. Each command names `drive`, so that it runs
/// as it stands and reads no other drive ([`boom_options`]). The unit goes by
/// its id, which names it alone in the drive.
fn path(unit: &str, drive: &str) -> String {
    let boom = boom_options(drive);
    format!(
        "Your plan says no more about your work than this. Learn the rest before you write.\n\
         \n\
         1. `rollway show {unit} --drive {drive}`: your outcome, your bolt and its goal, the units beside you, what merged before you, and the milestone.\n\
         2. `boom show <name>@<version>{boom}` for each claim above, whole: its reasons, the claims that it rests on, its intent and its narrative.\n\
         3. `boom query{boom}`: every claim that binds this repository. Read whole each one that your work touches.\n\
         4. The code.\n\
         \n\
         Then say in a few lines what your work is for and what binds it, and begin. Where a claim doesn't say what you need to know, stop short and name what is missing."
    )
}

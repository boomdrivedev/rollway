//! What people wrote on the plans that they answered: the words of each send
//! back and of each yes that the rules took, and which plan followed one that
//! was sent back whole. The JSON form keeps it beside the standing, in its
//! field `written`, since the rules judge no act by it: it is there for the
//! brief of a unit's launch.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::act::{Act, Answer};
use crate::plan::{Standing, Unit};
use crate::proposal::{Proposal, ProposalState};
use crate::proposing::View;

/// What people wrote on the proposals of a standing, in the store's order.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Written {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<Note>,
    /// The proposals that were sent back whole and that each later one was
    /// made for, by the later one's id, as its reasons name them.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub follows: BTreeMap<String, Vec<String>>,
}

/// The words of one answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub proposal: String,
    pub on: On,
    pub answer: Answer,
    /// When it was answered, as the answer gives it.
    pub at: String,
    pub words: String,
}

/// What of a proposal an answer is to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum On {
    Whole,
    /// The part of this owner, or the part of no owner.
    Part(Option<String>),
}

impl Written {
    /// Whether nobody wrote a word.
    pub fn is_empty(&self) -> bool {
        self.notes.is_empty() && self.follows.is_empty()
    }

    /// Keeps what the event `name` with `args` says, which the rules took and
    /// which left `standing`. A caller gives none that the rules passed over,
    /// nor one whose signature nobody checked, since the brief gives the words
    /// as a person's.
    pub fn keep(&mut self, standing: &Standing, name: &str, args: &Value) {
        let (proposal, on, answer) = match Act::from_event(name, args.clone()) {
            Ok(Act::Propose(made)) => {
                let reasons = args["reasons"].as_array().into_iter().flatten();
                let back = reasons.filter(|reason| reason["why"] == "proposal-back");
                let back = back.filter_map(|reason| reason["link"].as_str());
                let is_back = |id: &&str| {
                    let held = standing.proposal(id);
                    held.is_some_and(|held| held.state == ProposalState::SentBack)
                };
                let back: Vec<String> = back.filter(is_back).map(str::to_owned).collect();
                if !back.is_empty() {
                    self.follows.insert(made.proposal, back);
                }
                return;
            }
            Ok(Act::Answer(answer)) => (answer.proposal, On::Whole, answer.answer),
            Ok(Act::AnswerPart(answer)) => (answer.proposal, On::Part(answer.owner), answer.answer),
            _ => return,
        };
        let words = args["notes"].as_str().unwrap_or_default();
        if answer == Answer::Dropped || words.trim().is_empty() {
            return;
        }
        self.notes.push(Note {
            proposal,
            on,
            answer,
            at: args["at"].as_str().unwrap_or_default().to_owned(),
            words: words.to_owned(),
        });
    }

    /// The notes on each approved plan that `unit` comes from, oldest first:
    /// those on a part that the unit is in and that has a yes, those on the
    /// whole, and those on each plan sent back whole that led to it and that
    /// covers the unit's repository. A note on another owner's part, or on a
    /// plan that led to none of these, is not among them.
    pub fn on_unit(&self, standing: &Standing, unit: &Unit) -> Vec<&Note> {
        // Each such plan, with the owners of the unit's parts in it.
        let mut plans: BTreeMap<&str, Vec<Option<&str>>> = BTreeMap::new();
        for proposal in &standing.proposals {
            if let Some(owners) = owners_with_yes(standing, proposal, &unit.id) {
                plans.insert(&proposal.proposal, owners);
            }
        }
        let mut next: Vec<&str> = plans.keys().copied().collect();
        while let Some(plan) = next.pop() {
            for back in self.follows.get(plan).into_iter().flatten() {
                let held = standing.proposal(back);
                let covers = held.is_some_and(|held| held.covers(&unit.repository));
                if covers && !plans.contains_key(back.as_str()) {
                    plans.insert(back, Vec::new());
                    next.push(back);
                }
            }
        }
        let is_on = |note: &&Note| {
            let owners = plans.get(note.proposal.as_str());
            owners.is_some_and(|owners| match &note.on {
                On::Whole => true,
                On::Part(owner) => owners.contains(&owner.as_deref()),
            })
        };
        self.notes.iter().filter(is_on).collect()
    }
}

/// The owners of the parts of `proposal` that hold `unit` and have a yes, none
/// of them where a yes to the whole approved it; or none where it is not
/// approved, or does nothing to the unit by a yes. A unit that no part names is
/// in the part of no owner.
fn owners_with_yes<'a>(
    standing: &Standing,
    proposal: &'a Proposal,
    unit: &str,
) -> Option<Vec<Option<&'a str>>> {
    let touches = || {
        let view = View::whole(proposal, &standing.plan, proposal.last_change());
        view.units.contains_key(unit)
    };
    if proposal.state != ProposalState::Approved || !touches() {
        return None;
    }
    if proposal.answers.is_empty() {
        return Some(Vec::new());
    }
    let parts = proposal.parts.last().into_iter().flat_map(|set| &set.parts);
    let holding = parts.filter(|part| part.units.iter().any(|held| held == unit));
    let mut owners: Vec<Option<&str>> = holding.map(|part| part.owner.as_deref()).collect();
    if owners.is_empty() {
        owners.push(None);
    }
    owners.retain(|owner| {
        let answer = proposal.answer_of(*owner);
        answer.is_some_and(|answer| answer.answer == Answer::Approved)
    });
    (!owners.is_empty()).then_some(owners)
}

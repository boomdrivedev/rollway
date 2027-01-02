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
    /// The units that it is for, by their ids: those that a yes named, and those that
    /// waited in the part at a send back. None for an answer to the whole, and in a text
    /// of an older build, where it is for the whole part.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub units: Option<Vec<String>>,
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
        let (proposal, on, units, answer) = match Act::from_event(name, args.clone()) {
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
            Ok(Act::Answer(answer)) => (answer.proposal, On::Whole, None, answer.answer),
            Ok(Act::AnswerPart(answer)) => {
                let named = answer.units.into_iter().map(|unit| unit.unit);
                let units = match answer.answer {
                    Answer::Approved => named.collect(),
                    Answer::SentBack | Answer::Dropped => {
                        waits_in(standing, &answer.proposal, answer.owner.as_deref())
                    }
                };
                let on = On::Part(answer.owner);
                (answer.proposal, on, Some(units), answer.answer)
            }
            _ => return,
        };
        let words = args["notes"].as_str().unwrap_or_default();
        if answer == Answer::Dropped || words.trim().is_empty() {
            return;
        }
        self.notes.push(Note {
            proposal,
            on,
            units,
            answer,
            at: args["at"].as_str().unwrap_or_default().to_owned(),
            words: words.to_owned(),
        });
    }

    /// The notes on each plan that made work of `unit`, oldest first: those on a part
    /// that the unit is in and that has a yes, where the answer was for the unit, those
    /// on the whole, and those on each plan sent back whole that led to it and that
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
                On::Part(owner) => {
                    let units = note.units.as_ref();
                    owners.contains(&owner.as_deref())
                        && units.is_none_or(|units| units.contains(&unit.id))
                }
            })
        };
        self.notes.iter().filter(is_on).collect()
    }
}

/// The units that wait in the part of `owner` of the proposal `proposal`, by their ids.
fn waits_in(standing: &Standing, proposal: &str, owner: Option<&str>) -> Vec<String> {
    let last = standing.proposal(proposal).map_or(0, Proposal::last_change);
    let parts = standing.parts(proposal, last).unwrap_or_default();
    let of_owner = parts
        .into_iter()
        .filter(|part| part.owner.as_deref() == owner);
    of_owner
        .flat_map(|part| part.units)
        .map(|unit| unit.id)
        .collect()
}

/// The owners of the parts of `proposal` that hold `unit` and whose yeses made work of
/// it, none of them where a yes to the whole did; or none where no yes of it made work
/// of the unit. A unit that no part names is in the part of no owner.
fn owners_with_yes<'a>(
    standing: &Standing,
    proposal: &'a Proposal,
    unit: &'a str,
) -> Option<Vec<Option<&'a str>>> {
    let touches = || {
        let view = View::whole(proposal, &standing.plan, proposal.last_change());
        view.units.contains_key(unit)
    };
    if !proposal.made_work(unit) || !touches() {
        return None;
    }
    if proposal.answers.is_empty() {
        return Some(Vec::new());
    }
    let holding = proposal.parts_with(unit).into_iter();
    let mut owners: Vec<Option<&str>> = holding.map(|part| part.owner.as_deref()).collect();
    if owners.is_empty() {
        owners.push(None);
    }
    owners.retain(|owner| proposal.has_yes_for(*owner, unit));
    (!owners.is_empty()).then_some(owners)
}

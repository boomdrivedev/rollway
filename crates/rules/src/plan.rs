//! The plan of a drive, its bolts and units with the line of each
//! repository's open bolts, and the standing, the plan and its proposals
//! as they stand (plan; planning-objects-are-fixed-in-code).

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};

use crate::proposal::Proposal;

/// The plan and its proposals as they stand: what the judge takes with an
/// act, and what a taken act leaves.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Standing {
    pub plan: Plan,
    pub proposals: Vec<Proposal>,
}

/// The bolts and units of a drive, and the line of each repository: the
/// ids of its open bolts, in the order that they land.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    pub bolts: Vec<Bolt>,
    pub units: Vec<Unit>,
    pub lines: BTreeMap<String, Vec<String>>,
}

/// A bolt of one repository: open or closed, and held or not while it is
/// open.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bolt {
    pub bolt: String,
    pub repository: String,
    pub name: String,
    pub goal: String,
    pub state: BoltState,
    pub held: bool,
}

/// Where a bolt stands: open until it closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BoltState {
    Open,
    Closed,
}

/// A unit of the plan: version 1's `unit`, with where it stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unit {
    pub id: String,
    pub repository: String,
    /// The bolt of its repository that it is in, or none for a chore.
    #[serde(deserialize_with = "present")]
    pub bolt: Option<String>,
    pub name: String,
    pub kind: String,
    pub words: String,
    pub points: u32,
    pub claims: Vec<String>,
    pub waits: Vec<String>,
    pub state: UnitState,
}

/// Where a unit stands: queued until it starts, then merged or dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UnitState {
    Queued,
    Started,
    Merged,
    Dropped,
}

/// A unit as an act gives it, new to the plan: version 1's `unit`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewUnit {
    pub id: String,
    pub repository: String,
    /// The bolt of its repository that it is in, or none for a chore.
    #[serde(deserialize_with = "present")]
    pub bolt: Option<String>,
    pub name: String,
    pub kind: String,
    pub words: String,
    pub points: u32,
    pub claims: Vec<String>,
    pub waits: Vec<String>,
}

/// Reads a field that may be null but must be there: serde reads an absent
/// `Option` as none otherwise.
pub(crate) fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::deserialize(deserializer)
}

/// Each number of Flume's Fibonacci scale that a unit's points may be
/// (a-units-points-are-a-fibonacci-number-from-1-to-89).
pub const POINTS: [u32; 10] = [1, 2, 3, 5, 8, 13, 21, 34, 55, 89];

/// Whether `points` are on the scale.
pub fn on_scale(points: u32) -> bool {
    POINTS.contains(&points)
}

impl Unit {
    /// The unit that `unit` makes, in `state`.
    pub fn made(unit: &NewUnit, state: UnitState) -> Unit {
        Unit {
            id: unit.id.clone(),
            repository: unit.repository.clone(),
            bolt: unit.bolt.clone(),
            name: unit.name.clone(),
            kind: unit.kind.clone(),
            words: unit.words.clone(),
            points: unit.points,
            claims: unit.claims.clone(),
            waits: unit.waits.clone(),
            state,
        }
    }

    /// Whether the unit is queued or started: in work, and holding its name
    /// (an-open-bolt-and-a-unit-in-work-have-their-own-name-in-their-repository).
    pub fn in_work(&self) -> bool {
        matches!(self.state, UnitState::Queued | UnitState::Started)
    }

    /// Whether `other` is in this unit's bolt, or is a chore of its
    /// repository where this unit is a chore.
    pub fn beside(&self, other: &Unit) -> bool {
        self.bolt == other.bolt && self.repository == other.repository
    }
}

impl Bolt {
    /// Whether the bolt is open.
    pub fn is_open(&self) -> bool {
        self.state == BoltState::Open
    }
}

impl Plan {
    /// The bolt whose id is `id`.
    pub fn bolt(&self, id: &str) -> Option<&Bolt> {
        self.bolts.iter().find(|bolt| bolt.bolt == id)
    }

    /// The bolt whose id is `id`, to change.
    pub fn bolt_mut(&mut self, id: &str) -> Option<&mut Bolt> {
        self.bolts.iter_mut().find(|bolt| bolt.bolt == id)
    }

    /// The unit whose id is `id`.
    pub fn unit(&self, id: &str) -> Option<&Unit> {
        self.units.iter().find(|unit| unit.id == id)
    }

    /// The unit whose id is `id`, to change.
    pub fn unit_mut(&mut self, id: &str) -> Option<&mut Unit> {
        self.units.iter_mut().find(|unit| unit.id == id)
    }

    /// The open bolt of `repository` other than `except` that is named
    /// `name`.
    pub fn open_bolt_named(&self, repository: &str, name: &str, except: &str) -> Option<&Bolt> {
        self.bolts.iter().find(|bolt| {
            bolt.is_open()
                && bolt.repository == repository
                && bolt.name == name
                && bolt.bolt != except
        })
    }

    /// The unit in work of `repository` other than `except` that is named
    /// `name`.
    pub fn unit_in_work_named(&self, repository: &str, name: &str, except: &str) -> Option<&Unit> {
        self.units.iter().find(|unit| {
            unit.in_work()
                && unit.repository == repository
                && unit.name == name
                && unit.id != except
        })
    }

    /// Puts `bolt` at the end of its repository's line.
    pub fn enqueue(&mut self, bolt: &Bolt) {
        self.lines
            .entry(bolt.repository.clone())
            .or_default()
            .push(bolt.bolt.clone());
    }

    /// Takes `bolt` out of its repository's line.
    pub fn dequeue(&mut self, repository: &str, bolt: &str) {
        if let Some(line) = self.lines.get_mut(repository) {
            line.retain(|id| id != bolt);
        }
    }
}

impl Standing {
    /// The proposal whose id is `id`.
    pub fn proposal(&self, id: &str) -> Option<&Proposal> {
        self.proposals
            .iter()
            .find(|proposal| proposal.proposal == id)
    }

    /// Puts each list in the order of its ids, and drops each line that
    /// holds no bolt, so that one standing has one text.
    pub fn normalize(&mut self) {
        self.plan.bolts.sort_by(|a, b| a.bolt.cmp(&b.bolt));
        self.plan.units.sort_by(|a, b| a.id.cmp(&b.id));
        for unit in &mut self.plan.units {
            unit.waits.sort();
        }
        self.plan.lines.retain(|_, line| !line.is_empty());
        self.proposals.sort_by(|a, b| a.proposal.cmp(&b.proposal));
        for proposal in &mut self.proposals {
            proposal.normalize();
        }
    }
}

//! A proposal, a suggested change to a drive's plan that waits for a
//! member's answer, with its bolts and units as it was made and its
//! numbered changes (proposal; planning-objects-are-fixed-in-code).

use serde::{Deserialize, Serialize};

use crate::plan::{present, NewUnit};

/// A proposal: the repositories that it covers, its bolts and units as it
/// was made, each change to it in its order, and where it stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposal {
    pub proposal: String,
    pub repositories: Vec<String>,
    pub bolts: Vec<ProposedBolt>,
    pub units: Vec<ProposedUnit>,
    pub changes: Vec<NumberedChange>,
    pub state: ProposalState,
}

/// Where a proposal stands: it waits until a member answers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProposalState {
    Waiting,
    Approved,
    SentBack,
    Dropped,
}

/// A bolt that a proposal touches: version 1's `bolt`, which the proposal
/// makes new or names open.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposedBolt {
    pub bolt: String,
    pub repository: String,
    pub name: String,
    pub goal: String,
    pub new: bool,
}

/// A unit that a proposal touches, as the proposal leaves it, and what the
/// proposal does to it: version 1's `proposed_unit`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposedUnit {
    pub does: Does,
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

/// A proposal as its changes up to one leave it, which a proposal's sheet
/// draws: the bolts that it makes or names, in the proposal's order, and
/// the units that it touches, in the order of their ids, each with what
/// the proposal does to it
/// (a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposed {
    pub bolts: Vec<ProposedBolt>,
    pub units: Vec<ProposedUnit>,
}

/// What a proposal does to a unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Does {
    Add,
    Change,
    Move,
    Drop,
}

/// A change to a waiting proposal, with its number in the proposal's
/// order, from 1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NumberedChange {
    pub number: u64,
    pub change: Change,
}

/// One member's or agent's act on a waiting proposal: version 1's
/// `change`, tagged by `act`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "act", rename_all = "kebab-case")]
pub enum Change {
    /// Moves a unit to a bolt of its repository, or makes it a chore.
    Move {
        unit: String,
        #[serde(deserialize_with = "present")]
        bolt: Option<String>,
    },
    /// Makes a new bolt in a repository that the proposal covers.
    NewBolt {
        bolt: String,
        repository: String,
        name: String,
        goal: String,
    },
    RenameUnit {
        unit: String,
        name: String,
    },
    RenameBolt {
        bolt: String,
        name: String,
    },
    Kind {
        unit: String,
        kind: String,
    },
    Points {
        unit: String,
        points: u32,
    },
    Waits {
        unit: String,
        waits: Vec<String>,
    },
    Drop {
        unit: String,
    },
    /// New work, whole, which joins the proposal marked as added.
    Add {
        unit: NewUnit,
    },
}

impl ProposedUnit {
    /// The unit that `unit` gives, which the proposal does `does` to.
    pub fn of(unit: &NewUnit, does: Does) -> ProposedUnit {
        ProposedUnit {
            does,
            id: unit.id.clone(),
            repository: unit.repository.clone(),
            bolt: unit.bolt.clone(),
            name: unit.name.clone(),
            kind: unit.kind.clone(),
            words: unit.words.clone(),
            points: unit.points,
            claims: unit.claims.clone(),
            waits: unit.waits.clone(),
        }
    }
}

impl Proposal {
    /// Whether the proposal waits for a member's answer.
    pub fn waits(&self) -> bool {
        self.state == ProposalState::Waiting
    }

    /// Whether the proposal covers `repository`.
    pub fn covers(&self, repository: &str) -> bool {
        self.repositories
            .iter()
            .any(|covered| covered == repository)
    }

    /// The number of its last change, or 0 where it holds none.
    pub fn last_change(&self) -> u64 {
        self.changes.last().map_or(0, |change| change.number)
    }

    /// Puts each list in the order of its ids, and its changes in their
    /// order.
    pub fn normalize(&mut self) {
        self.repositories.sort();
        self.bolts.sort_by(|a, b| a.bolt.cmp(&b.bolt));
        self.units.sort_by(|a, b| a.id.cmp(&b.id));
        for unit in &mut self.units {
            unit.waits.sort();
        }
        self.changes.sort_by_key(|change| change.number);
    }
}

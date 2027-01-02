//! A proposal, a suggested change to a drive's plan that waits for a
//! member's answer, with its bolts and units as it was made and its
//! numbered changes (proposal; planning-objects-are-fixed-in-code).

use serde::{Deserialize, Serialize};

use crate::act::Answer;
use crate::changes::{BoltChange, UnitChange};
use crate::milestones::{MilestonePlace, Offered};
use crate::plan::{is_no_event, present, NewUnit, Plan, Wait};
use crate::reasons::NoWork;
use crate::withdrawing::Withdrawn;

/// A proposal: the repositories that it covers, its bolts and units as it
/// was made, each change to it in its order, where it stands, each set of
/// its parts and each part's newest answer
/// (a-proposal-takes-a-yes-for-each-owners-part).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposal {
    pub proposal: String,
    pub repositories: Vec<String>,
    pub bolts: Vec<ProposedBolt>,
    pub units: Vec<ProposedUnit>,
    /// Why a claim needs no work in a repository that it covers, as it was
    /// made. Left out of the text where it gives none, as `parts` is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub no_work: Vec<NoWork>,
    /// What it offers the drive's milestones, as it was made. Left out of the
    /// text where it offers nothing, as `parts` is.
    #[serde(default, skip_serializing_if = "Offered::is_empty")]
    pub milestones: Offered,
    /// The places that its yes left out, as their milestones were reached or
    /// dropped since. Left out of the text where there is none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_out: Vec<MilestonePlace>,
    pub changes: Vec<NumberedChange>,
    pub state: ProposalState,
    /// Each parts set that the rules took, one for each change, in the
    /// order of the changes. Absent from a standing written before the
    /// rules held parts, and left out of the text where it holds none, so
    /// that such a standing reads and writes as it did.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<PartsSet>,
    /// Each part's newest answer, in the order that the rules took them. A yes that
    /// leaves some of its part waiting stands after the send back before it, which the
    /// planner still has to answer, so one part can have both.
    /// Absent and left out where none, as `parts` is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub answers: Vec<PartAnswer>,
    /// The number, in the store's order, of its newest parts set, send back
    /// or drop of a part, whether or not that one still stands, which a yes
    /// and a drop of a part must have read. 0 and left out where there is
    /// none, as in a standing written before the rules kept it.
    #[serde(default, skip_serializing_if = "is_no_event")]
    pub must_read: u64,
    /// Whether a member answered a part of it or made one of its changes, also
    /// where that answer stands no more: an agent then withdraws it no more.
    /// Left out of the text where none did.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub member_signed: bool,
    /// What its withdrawal said, or none where no agent took it back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withdrawn: Option<Withdrawn>,
    /// What it touches of the plan, as the act that ended it found it, by
    /// which a reader says what it changed once the plan has gone on. It holds
    /// no line and no approval. Absent and left out while it waits, and in a
    /// standing written before the rules kept it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub found: Option<Plan>,
    /// What left it while the rest waits, and what ended it, in the order of the
    /// answers: the bolts and units that became work, and those that a drop took
    /// out. Left out of the text where nothing did, as `parts` is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settled: Vec<Settled>,
    /// Each yes for a bolt, or for a unit with no bolt, that is not work yet, in
    /// the order that the rules took them. Left out of the text where there is none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub yeses: Vec<ShareYes>,
    /// The number, in the store's order, of its newest send back or drop of a
    /// part, which a yes must have read. 0 and left out where there is none.
    #[serde(default, skip_serializing_if = "is_no_event")]
    pub last_no: u64,
}

/// What one answer took out of a waiting proposal: bolts and units that became
/// work, or units of a dropped part
/// (a-proposal-takes-a-yes-for-each-owners-part).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settled {
    /// The proposal's last change when the answer was taken. A later change can
    /// join one of them again.
    pub changes: u64,
    pub how: How,
    /// The parts whose yeses made the work, or the part that was dropped, by
    /// their owners.
    pub owners: Vec<Option<String>>,
    /// The bolts that left the proposal, by their ids.
    pub bolts: Vec<String>,
    /// The units that left the proposal, by their ids.
    pub units: Vec<String>,
    /// What they touch of the plan, as the answer found it.
    pub found: Plan,
}

/// How a part of a proposal left it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum How {
    Work,
    Dropped,
}

/// What a yes takes whole: a bolt with every unit that the proposal still has in
/// it, or one unit with no bolt, each by its id.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Share {
    Bolt(String),
    Unit(String),
}

/// A yes of the part of one owner for one share that is not work yet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareYes {
    #[serde(deserialize_with = "present")]
    pub owner: Option<String>,
    pub share: Share,
    /// The share as the yes read it: the yes stands only while the share has this
    /// hash. It is never signed or shown.
    pub hash: String,
}

/// A proposal's parts as of one of its changes: the store's
/// `ProposalPartsSet` without its time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartsSet {
    /// The change that the parts follow, or 0 for the proposal as made.
    pub change: u64,
    pub parts: Vec<Part>,
}

/// One part of a proposal as a parts set names it: the store's `part`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    /// The owner of the intents its work comes from, by their id, or none.
    #[serde(deserialize_with = "present")]
    pub owner: Option<String>,
    /// The intents its work comes from, each by its version. The rules
    /// read them and judge none, since they know no intent's owner.
    pub intents: Vec<String>,
    pub bolts: Vec<String>,
    pub units: Vec<String>,
}

/// A part's newest answer: the owner that names the part, what it
/// answered, the change that it was taken at, and the part that it read, by
/// its hash.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartAnswer {
    #[serde(deserialize_with = "present")]
    pub owner: Option<String>,
    pub answer: Answer,
    /// The last change that a yes or a drop read. A send back that names its
    /// part by its hash is taken at the proposal's last change.
    pub changes: u64,
    /// The part as the answer read it, by [`crate::signed::part_hash`]: the
    /// answer stands only while the part has this hash. Empty in a standing
    /// written before the rules kept it, and then the answer stands for no
    /// part.
    #[serde(default)]
    pub part_hash: String,
}

/// One part of a proposal as one of its changes leaves it: its owner, its
/// intents, each bolt that one of its units is in, in the order of their
/// ids, and its units as the proposal leaves them, in the order of their
/// ids, and each of the proposal's reasons that a claim needs no work, which
/// each part holds whole, so that a changed reason asks each part again
/// (a-unit-is-in-the-part-of-each-owner-of-its-intents).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposalPart {
    #[serde(deserialize_with = "present")]
    pub owner: Option<String>,
    pub intents: Vec<String>,
    pub bolts: Vec<ProposedBolt>,
    pub units: Vec<ProposedUnit>,
    pub no_work: Vec<NoWork>,
    /// The places of the claims that its units name, and the new milestones
    /// that those are in.
    pub milestones: Offered,
}

/// Where a part stands at its proposal's last change: it waits until its
/// newest answer stands (a-parts-answer-stands-while-its-part-is-as-the-answer-read-it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PartState {
    Waiting,
    Approved,
    /// Sent back, which waits on the planner.
    SentBack,
    Dropped,
}

/// A part of a proposal with where it stands, its newest answer, and
/// whether that answer stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartStanding {
    pub part: ProposalPart,
    pub state: PartState,
    pub answer: Option<PartAnswer>,
    pub stands: bool,
}

/// Where a proposal stands: it waits until a member answers it, or the agent
/// that made it takes it back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProposalState {
    Waiting,
    Approved,
    SentBack,
    Dropped,
    Withdrawn,
}

/// A bolt that a proposal touches: the store's `bolt`, which the proposal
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
/// proposal does to it: the store's `proposed_unit`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposedUnit {
    pub does: Does,
    pub id: String,
    pub repository: String,
    /// The bolt of its repository that it is in, or none where it has no bolt.
    #[serde(deserialize_with = "present")]
    pub bolt: Option<String>,
    pub name: String,
    pub kind: String,
    pub words: String,
    pub points: u32,
    pub claims: Vec<String>,
    /// What it waits for, no two equal.
    pub waits: Vec<Wait>,
}

/// A proposal as its changes up to one leave it, which a proposal's sheet
/// draws: the bolts that it makes or names, in the proposal's order, and
/// the units that it touches, in the order of their ids, each with what
/// the proposal does to it; and what it changes of each bolt and each unit
/// that it touches, the bolts that it makes or names first and the units in
/// the same order; why a claim needs no work; and what it offers the drive's
/// milestones
/// (a-bolt-plans-change-is-computed-by-code;
/// a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proposed {
    pub bolts: Vec<ProposedBolt>,
    pub units: Vec<ProposedUnit>,
    pub bolt_changes: Vec<BoltChange>,
    pub unit_changes: Vec<UnitChange>,
    pub no_work: Vec<NoWork>,
    /// What it offers the drive's milestones: no place of a claim whose last
    /// unit it drops.
    pub milestones: Offered,
    /// Its places in milestones that were reached or dropped since, which its
    /// yes leaves out, or left out.
    pub left_out: Vec<MilestonePlace>,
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

/// One member's or agent's act on a waiting proposal: the store's
/// `change`, tagged by `act`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "act", rename_all = "kebab-case")]
pub enum Change {
    /// Moves a unit to a bolt of its repository, or out of any bolt.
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
        waits: Vec<Wait>,
    },
    Drop {
        unit: String,
    },
    /// New work, whole, which joins the proposal marked as added.
    Add {
        unit: NewUnit,
    },
    /// The reasons that a claim needs no work, anew and whole.
    NoWork {
        no_work: Vec<NoWork>,
    },
    /// What the proposal offers the drive's milestones, anew and whole.
    Milestones {
        milestones: Offered,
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

    /// What its answers settled while the change numbered `last` was its last, in
    /// their order.
    pub(crate) fn settled_at(&self, last: u64) -> impl Iterator<Item = &Settled> {
        let settled = self.settled.iter();
        settled.filter(move |settled| settled.changes == last)
    }

    /// The number of its last change, or 0 where it holds none.
    pub fn last_change(&self) -> u64 {
        self.changes.last().map_or(0, |change| change.number)
    }

    /// Puts its bolts and its units in the order of their ids, and its
    /// changes in their order. Its repositories, what answers settled, and each
    /// unit's waits, stay in the order that the proposal gives them.
    pub fn normalize(&mut self) {
        self.bolts.sort_by(|a, b| a.bolt.cmp(&b.bolt));
        self.units.sort_by(|a, b| a.id.cmp(&b.id));
        self.changes.sort_by_key(|change| change.number);
        self.parts.sort_by_key(|set| set.change);
        if let Some(found) = &mut self.found {
            found.bolts.sort_by(|a, b| a.bolt.cmp(&b.bolt));
            found.units.sort_by(|a, b| a.id.cmp(&b.id));
        }
    }

    /// Whether a yes made work of what it does to the unit `unit`, which it names, also
    /// while the rest of it waits. One with nothing settled was approved whole, or by an
    /// older build, and its state says it.
    pub fn made_work(&self, unit: &str) -> bool {
        if self.settled.is_empty() {
            return self.state == ProposalState::Approved;
        }
        self.settled_as_work(unit)
    }

    /// Whether a yes made work of any of it.
    pub(crate) fn has_work(&self) -> bool {
        self.state == ProposalState::Approved || self.work().next().is_some()
    }

    /// Whether an answer to a part made the unit `unit` of it work.
    pub(crate) fn settled_as_work(&self, unit: &str) -> bool {
        self.work_of(unit).is_some()
    }

    /// The newest answer that made the unit `unit` of it work, as it settled it.
    pub(crate) fn work_of(&self, unit: &str) -> Option<&Settled> {
        let mut work = self.work();
        work.rfind(|work| work.units.iter().any(|own| own == unit))
    }

    /// What became work, in the order of the answers.
    fn work(&self) -> impl DoubleEndedIterator<Item = &Settled> {
        let settled = self.settled.iter();
        settled.filter(|settled| settled.how == How::Work)
    }

    /// The parts that hold the unit `unit`, by the newest parts set that names it. One
    /// of a unit that is work can be older than the newest set.
    pub(crate) fn parts_with(&self, unit: &str) -> Vec<&Part> {
        let holds = |part: &&Part| part.units.iter().any(|held| held == unit);
        let names = |set: &&PartsSet| set.parts.iter().any(|part| holds(&part));
        let set = self.parts.iter().rfind(names);
        let parts = set.into_iter().flat_map(|set| &set.parts);
        parts.filter(holds).collect()
    }

    /// The newest answer of the part of `owner`, if it was answered.
    pub fn answer_of(&self, owner: Option<&str>) -> Option<&PartAnswer> {
        self.answers
            .iter()
            .rfind(|answer| answer.owner.as_deref() == owner)
    }

    /// Whether a yes of the part of `owner` made work of the unit `unit` of it.
    pub(crate) fn has_yes_for(&self, owner: Option<&str>, unit: &str) -> bool {
        match self.work_of(unit) {
            Some(work) => work.owners.iter().any(|held| held.as_deref() == owner),
            None => self
                .answer_of(owner)
                .is_some_and(|answer| answer.answer == Answer::Approved),
        }
    }

    /// Whether a parts set or a part's answer was taken for it.
    pub fn has_parts(&self) -> bool {
        !self.parts.is_empty() || !self.answers.is_empty()
    }
}

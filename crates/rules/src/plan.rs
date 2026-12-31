//! The plan of a drive, its bolts and units with the line of each
//! repository's open bolts, and the standing, the plan, its proposals, the
//! elaborations and the bolts' owners as they stand (plan;
//! planning-objects-are-fixed-in-code).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Deserializer, Serialize};
use time::OffsetDateTime;

use crate::again::{AmendedTry, Newest};
use crate::milestones::Milestone;
use crate::proposal::Proposal;
use crate::tries::Try;

/// The plan, its proposals, the elaborations and the bolts'
/// owners as they stand: what the judge takes with an act, and what a
/// taken act leaves.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Standing {
    pub plan: Plan,
    pub proposals: Vec<Proposal>,
    /// Absent from a standing written before the rules held next
    /// elaborations, and left out of the text of one that holds none, so
    /// that such a standing reads and writes as it did.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub elaborations: Vec<Elaboration>,
    /// The owner of each bolt whose owner was set, in the order of the
    /// bolts' ids. Absent from a standing written before the rules held
    /// owners, and left out of the text of one that holds none, as
    /// `elaborations` is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub owners: Vec<Owner>,
    /// The owner of each intent that a member handed on, in the order of the
    /// intents' names. Any other intent has the owner that
    /// [`crate::owners::intent_owners`] reads from Boom. Left out of the text
    /// of one that holds none, as `elaborations` is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub intent_owners: Vec<HandedOn>,
    /// The drive's milestones, in the drive's order, a dropped one too. Left
    /// out of the text of one that holds none, as `elaborations` is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub milestones: Vec<Milestone>,
    /// The tries that merged nothing of each unit that has one, by the
    /// unit's id. Absent from a standing written before the rules held
    /// tries, and left out of the text of one that holds none, as
    /// `elaborations` is.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tries: BTreeMap<String, Vec<Try>>,
    /// The tries that merged nothing of each bolt that has one, by the
    /// bolt's id, kept apart from the units' as `tries` is.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub bolt_tries: BTreeMap<String, Vec<Try>>,
    /// The amendments of ended tries for which planning has not answered, as the
    /// host knows them: no act puts one here, since an amendment proves nothing of
    /// itself and its event is no act. A host fills it before it asks what is due
    /// and before it writes a start, and the rules then start no unit that waits
    /// for planning ([`Standing::waits_for_planning`]). It is left out of the text
    /// of a standing that has none, as `elaborations` is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub amended: Vec<AmendedTry>,
    /// Which version is in force in the place of each that a queued unit names, as
    /// the host knows it, or none where it gives no such list. The rules then start
    /// no unit on a replaced version ([`Standing::replaced`]). No act puts an entry
    /// here or changes one, and the fold of a store's log has no list, since a start
    /// that was written stays taken. It is left out of the text of a standing that
    /// has none, as `elaborations` is, and an empty list is not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub newest: Option<Vec<Newest>>,
    /// The names of the rules that stand for a repository and that a member can ask
    /// for there, by the repository, as the host knows them. One that is not here is
    /// one of which the host does not know it. They choose only the command that lets a
    /// unit go on ([`Standing::goes_on`]), and hold no unit back. No act puts one here,
    /// and it is left out of the text of a standing that has none, as `elaborations` is.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub stands_for: BTreeMap<String, BTreeSet<String>>,
    /// Whether new work may start in the drive, as the host knows it. A host fills it
    /// before it asks what is due. No act sets it, and the judge does not read it,
    /// since a start that was written stays taken. No text holds it, so one that is
    /// read says that new work may start.
    #[serde(skip)]
    pub new_work: NewWork,
}

/// Whether new work may start in a drive, as the host knows it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum NewWork {
    /// It may.
    #[default]
    Starts,
    /// The drive is joining a cloud since then, and its work under way ends first.
    Joining { since: OffsetDateTime },
    /// Nobody knows, for this reason, so nothing new starts.
    Unknown { why: String },
}

/// A bolt's owner: a member or none, where it came from, and the intent
/// whose owner it took (an-item-has-one-owner-or-none;
/// work-takes-the-owner-of-the-intent-it-comes-from). It is the bolt's by
/// the bolt's id, before and after a yes makes the bolt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Owner {
    pub bolt: String,
    /// The member, by their id, or none.
    #[serde(deserialize_with = "present")]
    pub owner: Option<String>,
    pub from: OwnerSource,
    /// The intent whose owner the bolt took, or none.
    #[serde(deserialize_with = "present")]
    pub intent: Option<String>,
}

/// The owner of an intent that a member handed on, whatever version the intent
/// is at (work-takes-the-owner-of-the-intent-it-comes-from;
/// an-item-has-one-owner-or-none).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandedOn {
    /// The intent, by its name with no version.
    pub intent: String,
    /// The member, by their id, or none for nobody.
    #[serde(deserialize_with = "present")]
    pub owner: Option<String>,
}

/// Where a bolt's owner came from: the member whom the drive names for new
/// bolts in the bolt's repository, the owner of an intent that the bolt
/// comes from, the member that a proposal named or its answerer chose, or
/// none because its owner left the Account
/// (a-member-who-leaves-leaves-their-open-work-unowned-on-one-card).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OwnerSource {
    Drive,
    Intent,
    Plan,
    Left,
}

/// An elaboration with its whole life: an intent's first, which the yes to the
/// intent starts, or a next one, which Rollway proposes and holds for a
/// member's yes (rollway-holds-an-intents-next-elaboration-for-a-members-yes;
/// planning-objects-are-fixed-in-code).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Elaboration {
    pub elaboration: String,
    /// What it is about, in one line of 1 to 80 characters.
    pub subject: String,
    /// The intents that it covers, one or more, each by its version, as Boom
    /// cites it
    /// (an-elaboration-covers-one-or-more-intents-and-curation-gathers-them).
    pub intents: Vec<String>,
    /// The kind that runs it.
    pub kind: String,
    /// The elaborations that it is based on, by their ids, in the order that
    /// its page shows. Left out of the text where there is none, as each field
    /// after `state` is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub based_on: Vec<String>,
    pub state: ElaborationState,
    /// The number, in the store's order, of the newest event about it that the
    /// rules took, signals left alone among them, which [`crate::judge_at`]
    /// gives. A refused event leaves it.
    #[serde(default, skip_serializing_if = "is_no_event")]
    pub last_event: u64,
    /// Its newest yes, by the hash of the signed act, until a start or an end
    /// comes after it: what a start then rests on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub yes: Option<String>,
    /// The computer that its newest yes named, by its id, or none where that
    /// yes named none: where its next launch runs. A start leaves it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host: Option<String>,
    /// The signals that a yes took along or a member left alone, each once, in
    /// the store's order: their words are new no more.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub signals: Vec<String>,
    /// The launch that started it last, or none where none did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch: Option<String>,
    /// The end that closed it, or none while it is not closed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<Ended>,
}

/// The end of an elaboration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ended {
    pub closed_by: ClosedBy,
    /// The newest entry of Boom's log when it closed, or 0.
    pub boom_entry: u64,
}

/// Who closed an elaboration, by its tag `by`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "by", rename_all = "kebab-case")]
pub enum ClosedBy {
    Member {
        member: String,
    },
    /// The end of its intents, as the last of them to end in Boom's log ended.
    Intents {
        outcome: IntentOutcome,
    },
    /// Its kind, once it proposed and has nothing left to do.
    Kind {
        kind: String,
    },
}

/// How an intent ended. After a canceled or a rejected one, none of the
/// elaboration's later stages run
/// (an-elaboration-stays-open-until-it-is-closed).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum IntentOutcome {
    Done,
    Canceled,
    Rejected,
}

/// Where an elaboration stands: a proposed one waits until a member answers it
/// or it starts, an approved one is open until it ends, and a closed one opens
/// again by a yes or by what a member sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ElaborationState {
    Waiting,
    Approved,
    SentBack,
    Dropped,
    Closed,
}

/// The bolts and units of a drive, and the line of each repository: the
/// ids of its open bolts, in the order that they land.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    pub bolts: Vec<Bolt>,
    pub units: Vec<Unit>,
    pub lines: BTreeMap<String, Vec<String>>,
}

/// A bolt of one repository: open, closed or dropped, with its promotion
/// policy and each approval of one of its heads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bolt {
    pub bolt: String,
    pub repository: String,
    pub name: String,
    pub goal: String,
    pub state: BoltState,
    /// Its promotion policy, or none where no act set one, so that it
    /// takes its branch's
    /// (a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed).
    /// Absent from a standing written before the rules held policies, and
    /// left out of the text where none, so that such a standing reads and
    /// writes as it did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy: Option<Policy>,
    /// Each approval of one of its heads, in the order taken. Absent from
    /// a standing written before the rules held approvals, and left out of
    /// the text where empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub approvals: Vec<Approval>,
    /// Whether its last launch ended with nothing merged, so that it waits
    /// for a member's answer: try again, or drop
    /// (a-unit-that-came-back-is-tried-again-or-dropped). Left out of the
    /// text where it did not, as `policy` is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub came_back: bool,
    /// Whether it stands in its line where a member put it, until a member
    /// gives it back to the order that the milestones give
    /// (a-bolt-stands-in-the-order-of-the-first-milestone-it-serves). Left out
    /// of the text where it does not, as `policy` is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub placed_by_member: bool,
    /// Whether its try has started, from the start that names the try's launch
    /// until that launch ends with nothing merged
    /// (a-unit-starts-in-the-plan-before-its-launch-is-asked-for). Left out of
    /// the text where it has not, as `came_back` is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub started: bool,
    /// The number, in the store's order, of the event that put it in the plan,
    /// its proposal's yes, by which the bolts of all repositories have one
    /// order ([`Standing::in_order`]). 0 and left out of the text where no
    /// number is known, as in a standing written before the rules kept it.
    #[serde(default, skip_serializing_if = "is_no_event")]
    pub entered_event: u64,
}

/// A bolt's promotion policy: `auto` lands it once its required checks
/// pass, and `manual` also waits for an approval of its head
/// (a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Policy {
    Auto,
    Manual,
}

/// An approval of one head of a bolt: the artifact that it lets through,
/// a full commit id, and its approver, by their member id. The rules read
/// neither its signature nor its time
/// (an-approval-lets-through-only-the-artifact-it-names).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Approval {
    pub artifact: String,
    pub approver: String,
}

/// Where a bolt stands: open until it closes, as it has merged, or is dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BoltState {
    Open,
    Closed,
    Dropped,
}

/// A unit of the plan: the store's `unit`, with where it stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unit {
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
    pub state: UnitState,
    /// The number, in the store's order, of the event by which a member last
    /// set its waits by themselves, 0 where none did. A proposal made before
    /// that event holds the older waits, so it is refused where it changes or
    /// moves the unit. Left out of the text where it is 0.
    #[serde(default, skip_serializing_if = "is_no_event")]
    pub waits_set: u64,
    /// The number, in the store's order, of the event that put it in the plan,
    /// as a bolt's `entered_event`: that of its proposal's yes, or of the act
    /// that added it to an open bolt.
    #[serde(default, skip_serializing_if = "is_no_event")]
    pub entered_event: u64,
}

/// Whether `number` is that of no event.
pub(crate) fn is_no_event(number: &u64) -> bool {
    *number == 0
}

/// What a unit waits for of another unit's work: the store's `wait`, one of
/// three shapes by its `type`
/// (a-unit-can-wait-for-where-another-units-work-runs).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Wait {
    /// That the unit merged.
    Merged { unit: String },
    /// That a version which holds the unit's work is on the channel
    /// `channel` of `component`, which the policy of `repository` declares.
    Channel {
        unit: String,
        repository: String,
        component: String,
        channel: String,
    },
    /// That the installation `installation` of `component`, which the policy
    /// of `repository` declares, runs the unit's work, and has for
    /// `soak_seconds` where it is given.
    Installation {
        unit: String,
        repository: String,
        component: String,
        installation: String,
        #[serde(deserialize_with = "present")]
        soak_seconds: Option<u64>,
    },
}

impl Wait {
    /// The wait for the unit `unit` to merge.
    pub fn merged(unit: impl Into<String>) -> Wait {
        Wait::Merged { unit: unit.into() }
    }

    /// The unit that it waits for, by its id.
    pub fn unit(&self) -> &str {
        match self {
            Wait::Merged { unit }
            | Wait::Channel { unit, .. }
            | Wait::Installation { unit, .. } => unit,
        }
    }

    /// The same wait for the unit `unit`.
    #[must_use]
    pub fn for_unit(&self, unit: String) -> Wait {
        let mut wait = self.clone();
        match &mut wait {
            Wait::Merged { unit: held }
            | Wait::Channel { unit: held, .. }
            | Wait::Installation { unit: held, .. } => *held = unit,
        }
        wait
    }

    /// What it waits for in words, where `name` is the unit's name: the name
    /// alone for a merge, and where its work must run for another.
    pub fn words(&self, name: &str) -> String {
        self.place_words()
            .map_or_else(|| name.to_owned(), |place| format!("{name} to run {place}"))
    }

    /// Whether it ends once the unit merged, and names no place.
    pub fn is_merged(&self) -> bool {
        matches!(self, Wait::Merged { .. })
    }

    /// Where the unit's work must run, in words, or none where it need only
    /// merge.
    pub fn place_words(&self) -> Option<String> {
        match self {
            Wait::Merged { .. } => None,
            Wait::Channel {
                repository,
                component,
                channel,
                ..
            } => Some(format!(
                "on the channel {channel} of {component} of {repository}"
            )),
            Wait::Installation {
                repository,
                component,
                installation,
                soak_seconds,
                ..
            } => {
                let soaked = soak_seconds
                    .map(|seconds| format!(" for {seconds} seconds"))
                    .unwrap_or_default();
                Some(format!(
                    "on the installation {installation} of {component} of {repository}{soaked}"
                ))
            }
        }
    }
}

/// Where a unit stands: queued until it starts, then merged, or back where
/// its launch ended with nothing merged, until it is queued again or
/// dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UnitState {
    Queued,
    Started,
    CameBack,
    Merged,
    Dropped,
}

/// A unit as an act gives it, new to the plan: the store's `unit`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewUnit {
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
            waits_set: 0,
            entered_event: 0,
        }
    }

    /// Whether the unit is queued, started or back: in work, and holding its name
    /// (an-open-bolt-and-a-unit-in-work-have-their-own-name-in-their-repository).
    pub fn in_work(&self) -> bool {
        matches!(
            self.state,
            UnitState::Queued | UnitState::Started | UnitState::CameBack
        )
    }

    /// Whether `other` is in this unit's bolt, or, where this unit has
    /// no bolt, is another unit of its repository with none.
    pub fn beside(&self, other: &Unit) -> bool {
        self.bolt == other.bolt && self.repository == other.repository
    }

    /// Whether it waits for the unit whose id is `unit`, by any shape.
    pub fn waits_for(&self, unit: &str) -> bool {
        self.waits.iter().any(|wait| wait.unit() == unit)
    }
}

impl Elaboration {
    /// Whether it waits for a member's answer.
    pub fn waits(&self) -> bool {
        self.state == ElaborationState::Waiting
    }

    /// Whether it covers the intent named as `intent` names it, at any
    /// version.
    pub fn covers(&self, intent: &str) -> bool {
        let name = intent_name(intent);
        self.intents.iter().any(|each| intent_name(each) == name)
    }
}

/// The name of the intent that `intent` cites, without its version: the
/// words before its `@`.
pub fn intent_name(intent: &str) -> &str {
    intent.split_once('@').map_or(intent, |(name, _)| name)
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

    /// Whether the work of `unit` has landed: it merged, and its bolt closed,
    /// or it is in none. A merge into a bolt that is still open, or that was
    /// dropped, reaches no other bolt.
    pub fn has_landed(&self, unit: &Unit) -> bool {
        let landed = |bolt: &String| {
            self.bolt(bolt)
                .is_some_and(|bolt| bolt.state == BoltState::Closed)
        };
        unit.state == UnitState::Merged && unit.bolt.as_ref().is_none_or(landed)
    }

    /// Whether `unit` may wait for `waited` to merge: a unit of its own bolt,
    /// one in no bolt where it is in none and of the same repository, whose
    /// merge is a landing, or one whose work has landed
    /// (a-unit-can-wait-for-where-another-units-work-runs).
    pub fn may_wait(&self, unit: &Unit, waited: &Unit) -> bool {
        unit.beside(waited) || self.has_landed(waited)
    }

    /// Whether the base that `unit` starts on holds the work of `waited`,
    /// which ends a wait for its merge.
    pub fn base_holds(&self, unit: &Unit, waited: &Unit) -> bool {
        waited.state == UnitState::Merged && self.may_wait(unit, waited)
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

    /// The owner set on the bolt whose id is `id`, if one was set.
    pub fn owner(&self, id: &str) -> Option<&Owner> {
        self.owners.iter().find(|owner| owner.bolt == id)
    }

    /// The elaboration whose id is `id`.
    pub fn elaboration(&self, id: &str) -> Option<&Elaboration> {
        self.elaborations
            .iter()
            .find(|elaboration| elaboration.elaboration == id)
    }

    /// The elaboration that waits and covers the intent named as
    /// `intent` names it, at any version.
    pub fn elaboration_waiting(&self, intent: &str) -> Option<&Elaboration> {
        self.elaborations
            .iter()
            .find(|elaboration| elaboration.waits() && elaboration.covers(intent))
    }

    /// Puts each list in the order of its ids, and drops each line that
    /// holds no bolt, so that one standing has one text. A unit's waits stay
    /// in the order that their act gives them.
    pub fn normalize(&mut self) {
        self.plan.bolts.sort_by(|a, b| a.bolt.cmp(&b.bolt));
        self.plan.units.sort_by(|a, b| a.id.cmp(&b.id));
        self.plan.lines.retain(|_, line| !line.is_empty());
        self.proposals.sort_by(|a, b| a.proposal.cmp(&b.proposal));
        for proposal in &mut self.proposals {
            proposal.normalize();
        }
        self.elaborations
            .sort_by(|a, b| a.elaboration.cmp(&b.elaboration));
        self.owners.sort_by(|a, b| a.bolt.cmp(&b.bolt));
        self.intent_owners.sort_by(|a, b| a.intent.cmp(&b.intent));
    }
}

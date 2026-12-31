//! The whole plan of a repository as a planning run reads it: each open
//! bolt, those that a waiting proposal makes among them, and each unit, as
//! the waiting proposal leaves it
//! (a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets).

use std::collections::BTreeSet;

use rollway_rules::{Change, Does, Standing, Unit, UnitState};
use serde::{Deserialize, Serialize};

use super::walk::{self, sent_back, stands_again, SentBack};
use crate::store::tables::PartAnswerColumns;

/// An open bolt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenBolt {
    pub id: String,
    pub name: String,
    pub goal: String,
    pub stands: BoltStands,
    /// The member who owns it, or none.
    pub owner: Option<String>,
}

/// Where an open bolt stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BoltStands {
    /// A waiting proposal makes it.
    WaitsForAYes,
    /// No unit of it has started.
    Waits,
    InProgress,
    /// Each unit of it has merged, so its merge is asked for.
    MergeAskedFor,
}

impl BoltStands {
    pub fn words(self) -> &'static str {
        match self {
            BoltStands::WaitsForAYes => "needs approval",
            BoltStands::Waits => "waits, nothing of it has started",
            BoltStands::InProgress => "in progress",
            BoltStands::MergeAskedFor => "its merge is asked for, so it takes no new unit",
        }
    }
}

/// Where a unit stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitStands {
    /// A waiting proposal adds it.
    WaitsForAYes,
    /// A waiting proposal adds it in a part that a member sent back.
    SentBack,
    Queued,
    Started,
    Merged,
}

impl UnitStands {
    pub fn words(self) -> &'static str {
        match self {
            UnitStands::WaitsForAYes => "needs approval",
            UnitStands::SentBack => "sent back",
            UnitStands::Queued => "waits",
            UnitStands::Started => "started",
            UnitStands::Merged => "merged",
        }
    }
}

/// A unit as the plan and the waiting proposal leave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenUnit {
    pub unit: Unit,
    pub stands: UnitStands,
}

impl OpenUnit {
    /// Whether it makes its rules hold once it merges: it is in work, or a
    /// proposal adds it that no member sent back.
    pub fn covers(&self) -> bool {
        !matches!(self.stands, UnitStands::SentBack | UnitStands::Merged)
    }

    /// Whether a planning run can still change it.
    pub fn is_waiting(&self) -> bool {
        matches!(self.stands, UnitStands::WaitsForAYes | UnitStands::Queued)
    }
}

/// The plan of one repository.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpenPlan {
    pub repository: String,
    /// Each open bolt, in the order of the repository's line, those that a
    /// proposal makes last.
    pub bolts: Vec<OpenBolt>,
    /// Each unit in work, each that a proposal adds, and each merged unit
    /// of an open bolt, by name.
    pub units: Vec<OpenUnit>,
    /// Each unit in work that the waiting proposal touches, as the plan holds
    /// it until the proposal has ended, but those of `again`.
    pub until_then: Vec<OpenUnit>,
    /// The proposal that waits for a yes and covers the repository.
    pub proposal: Option<String>,
    /// Each part of it that a member sent back.
    pub back: Vec<SentBack>,
    /// The ids of the queued units that such a part changes, moves or drops.
    /// Each is among `units` as the plan holds it, since the run plans the
    /// part again.
    pub again: BTreeSet<String>,
    /// The rules, by their names, for whose plan a unit waits before it starts
    /// again ([`walk::awaited`]).
    pub awaited: BTreeSet<String>,
}

impl OpenPlan {
    /// The plan of `repository` in `standing`, with `answers`, the rows of
    /// the store's parts' answers.
    pub fn of(standing: &Standing, repository: &str, answers: &[PartAnswerColumns]) -> OpenPlan {
        let plan = &standing.plan;
        let mut units: Vec<OpenUnit> = plan
            .units
            .iter()
            .filter(|unit| unit.repository == repository)
            .filter_map(|unit| {
                let stands = match unit.state {
                    UnitState::Queued => UnitStands::Queued,
                    // No plan changes a unit that waits for its answer.
                    UnitState::Started | UnitState::CameBack => UnitStands::Started,
                    UnitState::Merged => {
                        let bolt = unit.bolt.as_ref().and_then(|bolt| plan.bolt(bolt))?;
                        bolt.is_open().then_some(UnitStands::Merged)?
                    }
                    UnitState::Dropped => return None,
                };
                let unit = unit.clone();
                Some(OpenUnit { unit, stands })
            })
            .collect();
        let line = plan.lines.get(repository).into_iter().flatten();
        let mut bolts: Vec<OpenBolt> = line
            .filter_map(|id| plan.bolt(id))
            .map(|bolt| OpenBolt {
                id: bolt.bolt.clone(),
                name: bolt.name.clone(),
                goal: bolt.goal.clone(),
                stands: BoltStands::Waits,
                owner: None,
            })
            .collect();

        let mut waiting = standing.proposals.iter();
        let waiting = waiting.find(|proposal| proposal.waits() && proposal.covers(repository));
        let mut back = Vec::new();
        let mut until_then = Vec::new();
        let mut again = BTreeSet::new();
        if let Some(proposal) = waiting {
            back = sent_back(standing, &proposal.proposal, answers);
            again = stands_again(standing, &back);
            let back_ids: BTreeSet<&str> = back
                .iter()
                .flat_map(|part| part.units.iter().map(|unit| unit.id.as_str()))
                .collect();
            let left = standing.proposed(&proposal.proposal, proposal.last_change());
            let (left_bolts, left_units) = left.map_or_else(Default::default, |left| {
                let of = |other: &str| other == repository;
                let bolts: Vec<_> = left.bolts.into_iter().collect();
                let units: Vec<_> = left.units.into_iter().collect();
                (
                    bolts
                        .into_iter()
                        .filter(|bolt| of(&bolt.repository))
                        .collect::<Vec<_>>(),
                    units
                        .into_iter()
                        .filter(|unit| of(&unit.repository))
                        .collect::<Vec<_>>(),
                )
            });
            for named in left_bolts {
                match bolts.iter_mut().find(|bolt| bolt.id == named.bolt) {
                    Some(open) => open.name = named.name,
                    None if named.new => bolts.push(OpenBolt {
                        id: named.bolt,
                        name: named.name,
                        goal: named.goal,
                        stands: BoltStands::WaitsForAYes,
                        owner: None,
                    }),
                    None => {}
                }
            }
            for touched in left_units {
                if again.contains(&touched.id) {
                    continue;
                }
                if let Some(at) = units.iter().position(|held| held.unit.id == touched.id) {
                    until_then.push(units.remove(at));
                }
                let stands = match touched.does {
                    Does::Drop => continue,
                    Does::Add if back_ids.contains(touched.id.as_str()) => UnitStands::SentBack,
                    Does::Add => UnitStands::WaitsForAYes,
                    Does::Change | Does::Move => UnitStands::Queued,
                };
                units.push(OpenUnit {
                    unit: Unit {
                        id: touched.id,
                        repository: touched.repository,
                        bolt: touched.bolt,
                        name: touched.name,
                        kind: touched.kind,
                        words: touched.words,
                        points: touched.points,
                        claims: touched.claims,
                        waits: touched.waits,
                        state: UnitState::Queued,
                        waits_set: 0,
                        entered_event: 0,
                    },
                    stands,
                });
            }
        }
        units.sort_by(|a, b| a.unit.name.cmp(&b.unit.name));
        for bolt in &mut bolts {
            bolt.owner = standing.owner(&bolt.id).and_then(|held| held.owner.clone());
            if bolt.stands == BoltStands::WaitsForAYes {
                continue;
            }
            let of_bolt = || {
                let units = units.iter();
                units.filter(|held| held.unit.bolt.as_deref() == Some(&bolt.id))
            };
            let any = |stands| of_bolt().any(|held| held.stands == stands);
            bolt.stands = if any(UnitStands::Merged)
                && of_bolt().all(|held| held.stands == UnitStands::Merged)
            {
                BoltStands::MergeAskedFor
            } else if any(UnitStands::Merged) || any(UnitStands::Started) {
                BoltStands::InProgress
            } else {
                BoltStands::Waits
            };
        }
        OpenPlan {
            repository: repository.to_owned(),
            bolts,
            units,
            until_then,
            again,
            proposal: waiting.map(|proposal| proposal.proposal.clone()),
            back,
            awaited: walk::awaited(standing, repository),
        }
    }

    pub fn bolt_named(&self, name: &str) -> Option<&OpenBolt> {
        self.bolts.iter().find(|bolt| bolt.name == name)
    }

    /// The name of the bolt `id`, else the id.
    pub fn bolt_name(&self, id: &str) -> String {
        let mut bolts = self.bolts.iter();
        let found = bolts.find(|bolt| bolt.id == id);
        found.map_or_else(|| id.to_owned(), |bolt| bolt.name.clone())
    }

    /// The unit named `name`, one in work before a merged one.
    pub fn unit_named(&self, name: &str) -> Option<&OpenUnit> {
        let named = || self.units.iter().filter(|held| held.unit.name == name);
        let in_work = named().find(|held| held.stands != UnitStands::Merged);
        in_work.or_else(|| named().next())
    }

    /// The name of the unit `id`, else the id.
    pub fn unit_name(&self, id: &str) -> String {
        let mut units = self.units.iter();
        let found = units.find(|held| held.unit.id == id);
        found.map_or_else(|| id.to_owned(), |held| held.unit.name.clone())
    }

    /// The units of the bolt `id`.
    pub fn units_of<'a>(&'a self, id: &'a str) -> impl Iterator<Item = &'a OpenUnit> {
        let units = self.units.iter();
        units.filter(move |held| held.unit.bolt.as_deref() == Some(id))
    }
}

/// A change that a member made to a waiting proposal. An agent's change
/// names its place, and a member's names none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MembersChange {
    pub proposal: String,
    pub change: Change,
}

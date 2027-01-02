//! What a yes takes whole, a share of a waiting proposal: a bolt with every unit that
//! the proposal still has in it, or one unit with no bolt. This reads the shares of a
//! proposal at one of its changes, whose yeses stand, and which shares are then work
//! (a-proposal-takes-a-yes-for-each-owners-part).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;

use crate::act::Answer;
use crate::parts::{bolt_of, parts_of};
use crate::plan::{Plan, Standing};
use crate::proposal::{
    Does, How, Proposal, ProposalPart, ProposedBolt, ProposedUnit, Settled, Share, ShareYes,
};
use crate::proposing::{Before, View};
use crate::signed::{canonical, hash_of, sha256, units_of};

/// A part's owner, or none.
pub(crate) type Owner = Option<String>;

/// A waiting proposal as one of its changes leaves it, with what waits of it in
/// shares.
pub(crate) struct Reading {
    /// What waits.
    pub view: View,
    /// The whole, with what answers settled.
    pub whole: View,
    /// The parts of what waits.
    pub parts: Vec<ProposalPart>,
    /// The parts of the whole, whose hashes the answers name.
    pub whole_parts: Vec<ProposalPart>,
    shares: BTreeMap<Share, Held>,
}

/// One share, with its units by their ids and the owners of the parts that they are
/// in.
#[derive(Default)]
struct Held {
    bolt: Option<ProposedBolt>,
    units: Vec<String>,
    owners: BTreeMap<Owner, BTreeSet<String>>,
}

impl Reading {
    /// `proposal` over `plan` as its change `at` leaves it.
    pub fn of(proposal: &Proposal, plan: &Plan, at: u64) -> Reading {
        let view = View::waiting(proposal, plan, at);
        let whole = View::whole(proposal, plan, at);
        let parts = parts_of(proposal, &Before::plan(plan), &view, at);
        let whole_parts = parts_of(proposal, &Before::whole(proposal, plan), &whole, at);
        let mut shares: BTreeMap<Share, Held> = BTreeMap::new();
        for unit in view.units.values() {
            let share = share_of(plan, unit);
            let held = shares.entry(share.clone()).or_insert_with(|| Held {
                bolt: match &share {
                    Share::Bolt(bolt) => bolt_of(&view, &Before::plan(plan), bolt),
                    Share::Unit(_) => None,
                },
                ..Held::default()
            });
            held.units.push(unit.id.clone());
        }
        for part in &parts {
            for unit in &part.units {
                if let Some(held) = shares.get_mut(&share_of(plan, unit)) {
                    let units = held.owners.entry(part.owner.clone()).or_default();
                    units.insert(unit.id.clone());
                }
            }
        }
        Reading {
            view,
            whole,
            parts,
            whole_parts,
            shares,
        }
    }

    /// Each share, in the order of their ids.
    pub fn shares(&self) -> impl Iterator<Item = &Share> {
        self.shares.keys()
    }

    /// The share that the waiting unit `unit` is in.
    pub fn share(&self, plan: &Plan, unit: &str) -> Option<Share> {
        self.view.units.get(unit).map(|unit| share_of(plan, unit))
    }

    /// The units of `share` that wait.
    pub fn units<'a>(&'a self, share: &Share) -> impl Iterator<Item = &'a ProposedUnit> {
        let held = self.shares.get(share).into_iter();
        let ids = held.flat_map(|held| &held.units);
        ids.filter_map(|id| self.view.units.get(id))
    }

    /// The units of `share` that the part of `owner` holds.
    pub fn own<'a>(
        &'a self,
        share: &Share,
        owner: &Owner,
    ) -> impl Iterator<Item = &'a ProposedUnit> {
        let held = self.shares.get(share);
        let ids = held.and_then(|held| held.owners.get(owner));
        let ids = ids.into_iter().flatten();
        ids.filter_map(|id| self.view.units.get(id))
    }

    /// The owners of the parts that a unit of `share` is in, the part of no owner
    /// last.
    pub fn owners(&self, share: &Share) -> Vec<Owner> {
        let held = self.shares.get(share).into_iter();
        let mut owners: Vec<Owner> = held.flat_map(|held| held.owners.keys().cloned()).collect();
        owners.sort_by_key(|owner| (owner.is_none(), owner.clone()));
        owners
    }

    /// The shares that the part of `owner` has a unit in.
    pub fn shares_of<'a>(&'a self, owner: &'a Owner) -> impl Iterator<Item = &'a Share> {
        let shares = self.shares.iter();
        let own = shares.filter(move |(_, held)| held.owners.contains_key(owner));
        own.map(|(share, _)| share)
    }

    /// The name of the bolt of `share`, or of its unit.
    fn name(&self, share: &Share) -> Option<String> {
        match share {
            Share::Bolt(_) => {
                let held = self.shares.get(share)?;
                held.bolt.as_ref().map(|bolt| bolt.name.clone())
            }
            Share::Unit(unit) => self.view.units.get(unit).map(|unit| unit.name.clone()),
        }
    }

    /// `share` in words: a bolt by its id and its name, or a unit that has no bolt.
    pub fn words(&self, share: &Share) -> String {
        match share {
            Share::Bolt(id) => {
                let bolt = self.shares.get(share).and_then(|held| held.bolt.as_ref());
                bolt.map_or_else(
                    || format!("bolt {id}"),
                    |bolt| format!("bolt {id} ({})", bolt.name),
                )
            }
            Share::Unit(id) => {
                let name = self.view.units.get(id).map_or("", |unit| &unit.name);
                format!("unit {id} ({name}), which has no bolt")
            }
        }
    }

    /// The hash of `share` as a yes reads it: its bolt by its id, name and goal and
    /// whether it is new, its units, the owners of each, and the places in milestones
    /// that its units' claims are offered. What another bolt's yes took of these places
    /// changes nothing here, since the offer is read from the whole. The reasons why a
    /// claim needs no work are not in it. None where nothing of the share waits.
    pub fn hash(&self, share: &Share) -> Option<String> {
        let held = self.shares.get(share)?;
        let units: Vec<ProposedUnit> = self.units(share).cloned().collect();
        let mut owners: BTreeMap<&str, Vec<&Owner>> = BTreeMap::new();
        for (owner, units) in &held.owners {
            for unit in units {
                owners.entry(unit).or_default().push(owner);
            }
        }
        let staying = units.iter().filter(|unit| unit.does != Does::Drop);
        let staying: Vec<ProposedUnit> = staying.cloned().collect();
        let milestones = self.whole.milestones.of_units(&staying);
        Some(sha256(&canonical(&json!({
            "bolt": held.bolt,
            "units": units_of(&units),
            "owners": owners,
            "milestones": milestones.in_order(),
        }))))
    }

    /// The yeses of `proposal`, whose last change this reads, for the shares that
    /// wait. A standing that an older build wrote has none, and there each yes of a
    /// part that is as it read it is one for each of its shares.
    pub fn yeses(&self, proposal: &Proposal) -> Vec<ShareYes> {
        let mut yeses = proposal.yeses.clone();
        if !proposal.settled.is_empty() || !yeses.is_empty() {
            return yeses;
        }
        let approved = proposal.answers.iter();
        for answer in approved.filter(|answer| answer.answer == Answer::Approved) {
            let mut parts = self.whole_parts.iter();
            let part = parts.find(|part| part.owner == answer.owner);
            if part.is_some_and(|part| hash_of(&proposal.proposal, part) == answer.part_hash) {
                yeses.extend(self.shares_of(&answer.owner).filter_map(|share| {
                    Some(ShareYes {
                        owner: answer.owner.clone(),
                        share: share.clone(),
                        hash: self.hash(share)?,
                    })
                }));
            }
        }
        yeses
    }

    /// The share and the owner of each of `yeses` that stands: its share is as the yes
    /// read it.
    pub fn standing<'a>(&self, yeses: &'a [ShareYes]) -> BTreeSet<(&'a Share, &'a Owner)> {
        let mut hashes: BTreeMap<&Share, Option<String>> = BTreeMap::new();
        let mut standing = BTreeSet::new();
        for yes in yeses {
            let hash = hashes
                .entry(&yes.share)
                .or_insert_with(|| self.hash(&yes.share));
            if hash.as_ref() == Some(&yes.hash) {
                standing.insert((&yes.share, &yes.owner));
            }
        }
        standing
    }

    /// The other shares that a unit of `share` waits for, each once.
    pub fn waits_for(&self, plan: &Plan, share: &Share) -> BTreeSet<Share> {
        let staying = self.units(share).filter(|unit| unit.does != Does::Drop);
        let waits = staying.flat_map(|unit| &unit.waits);
        let on = waits.filter_map(|wait| self.share(plan, wait.unit()));
        on.filter(|on| on != share).collect()
    }

    /// The shares that are work once `yeses` stand: each with a yes of every part that
    /// it is in, and that waits for none without one.
    pub fn ready(&self, plan: &Plan, yeses: &[ShareYes]) -> BTreeSet<Share> {
        let standing = self.standing(yeses);
        let has_each = |share: &Share, held: &Held| {
            let mut owners = held.owners.keys();
            owners.all(|owner| standing.contains(&(share, owner)))
        };
        let shares = self.shares.iter();
        let mut ready: BTreeSet<Share> = shares
            .filter(|(share, held)| has_each(share, held))
            .map(|(share, _)| share.clone())
            .collect();
        let waits: BTreeMap<Share, BTreeSet<Share>> = ready
            .iter()
            .map(|share| (share.clone(), self.waits_for(plan, share)))
            .collect();
        loop {
            let holds = |share: &&Share| waits[*share].is_subset(&ready);
            let held: BTreeSet<Share> = ready.iter().filter(holds).cloned().collect();
            if held.len() == ready.len() {
                return ready;
            }
            ready = held;
        }
    }

    /// The proposal as the yes that makes `ready` work applies it: their bolts and
    /// units with the places of their claims, and no reasons. Where the proposal `ends`
    /// with it, also each open bolt that it names and has no unit in, which can have
    /// another name then.
    pub fn of_shares(&self, ready: &BTreeSet<Share>, ends: bool) -> View {
        let units: BTreeMap<String, ProposedUnit> = ready
            .iter()
            .flat_map(|share| self.units(share))
            .map(|unit| (unit.id.clone(), unit.clone()))
            .collect();
        let is_in = |bolt: &ProposedBolt| {
            ready.contains(&Share::Bolt(bolt.bolt.clone())) || (ends && !bolt.new)
        };
        let staying = units.values().filter(|unit| unit.does != Does::Drop);
        let staying: Vec<ProposedUnit> = staying.cloned().collect();
        let bolts = self.view.bolts.iter();
        View {
            bolts: bolts.filter(|bolt| is_in(bolt)).cloned().collect(),
            units,
            no_work: Vec::new(),
            milestones: self.view.milestones.of_units(&staying),
        }
    }
}

/// The share that `unit` of a proposal over `plan` is in: that of the bolt that the
/// proposal leaves it in, or takes it from where it drops the unit.
fn share_of(plan: &Plan, unit: &ProposedUnit) -> Share {
    let held = plan.unit(&unit.id).filter(|_| unit.does == Does::Drop);
    let bolt = held.map_or(&unit.bolt, |held| &held.bolt);
    bolt.as_ref().map_or_else(
        || Share::Unit(unit.id.clone()),
        |bolt| Share::Bolt(bolt.clone()),
    )
}

/// What the answers `settled` found of the plan, with `rest`, what was left: each bolt
/// and each unit as the first answer that settled it found it, else as the first that
/// found it at all.
pub(crate) fn found_by(settled: &[Settled], rest: Plan) -> Plan {
    let mut found = Plan::default();
    for own in [true, false] {
        for each in settled {
            for bolt in &each.found.bolts {
                let is_own = each.bolts.contains(&bolt.bolt);
                if (is_own || !own) && found.bolt(&bolt.bolt).is_none() {
                    found.bolts.push(bolt.clone());
                }
            }
            for unit in &each.found.units {
                let is_own = each.units.contains(&unit.id);
                if (is_own || !own) && found.unit(&unit.id).is_none() {
                    found.units.push(unit.clone());
                }
            }
        }
    }
    for bolt in rest.bolts {
        if found.bolt(&bolt.bolt).is_none() {
            found.bolts.push(bolt);
        }
    }
    for unit in rest.units {
        if found.unit(&unit.id).is_none() {
            found.units.push(unit);
        }
    }
    found.bolts.sort_by(|a, b| a.bolt.cmp(&b.bolt));
    found.units.sort_by(|a, b| a.id.cmp(&b.id));
    found
}

/// What waits of a proposal in bolts, and which of its bolts are work, as a member reads
/// it to say yes to some of them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WaitingBolts {
    /// The bolts that wait, in the proposal's order.
    pub bolts: Vec<WaitingBolt>,
    /// How many units with no bolt wait in each repository that has one, by the
    /// repository's name.
    pub no_bolt: BTreeMap<String, usize>,
    /// The bolts that became work, in the order of the yeses.
    pub work: Vec<WorkBolt>,
}

/// A bolt of a proposal that waits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitingBolt {
    pub bolt: String,
    pub repository: String,
    /// Its name as the proposal leaves it.
    pub name: String,
    /// The units that a yes for it names, by their ids: those that the proposal adds,
    /// changes or moves. With none, it only loses units, and a yes to the whole takes it.
    pub units: Vec<String>,
    /// The bolts that wait and that a unit of this one waits for, by their names, and
    /// each such unit with no bolt by its own.
    pub after: Vec<String>,
    /// The parts that it is in, the part of no owner last.
    pub owners: Vec<BoltOwner>,
}

/// Why a name gives no waiting bolt that a yes can name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotNamed<'a> {
    /// No bolt of the proposal has it.
    Unknown,
    /// The bolt that has it is work already.
    IsWork(&'a WorkBolt),
    /// Bolts of several repositories have it.
    Several(Vec<&'a WaitingBolt>),
    /// The bolt that has it only loses units, and a yes to the whole takes it.
    OnlyWhole(&'a WaitingBolt),
}

impl WaitingBolts {
    /// The bolt that waits and that a yes can name, by `name`, its name as the proposal
    /// leaves it, also after its repository as `<owner>/<name>:<bolt>`.
    pub fn named(&self, name: &str) -> Result<&WaitingBolt, NotNamed<'_>> {
        let has = |bolt: &str, repository: &str| {
            bolt == name
                || name
                    .strip_prefix(repository)
                    .and_then(|rest| rest.strip_prefix(':'))
                    == Some(bolt)
        };
        let waiting = self.bolts.iter();
        let waiting = waiting.filter(|bolt| has(&bolt.name, &bolt.repository));
        match waiting.collect::<Vec<&WaitingBolt>>()[..] {
            [one] if one.takes_only() => Ok(one),
            [one] => Err(NotNamed::OnlyWhole(one)),
            [] => {
                let mut work = self.work.iter();
                let work = work.find(|bolt| has(&bolt.name, &bolt.repository));
                Err(work.map_or(NotNamed::Unknown, NotNamed::IsWork))
            }
            ref several => Err(NotNamed::Several(several.to_vec())),
        }
    }
}

impl WaitingBolt {
    /// Whether a yes can name it.
    pub fn takes_only(&self) -> bool {
        !self.units.is_empty()
    }
}

/// A part that a waiting bolt is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoltOwner {
    /// The part's owner, or none for the part of no owner.
    pub owner: Option<String>,
    /// The units that this part's yes for the bolt names, by their ids.
    pub units: Vec<String>,
    /// Whether that yes stands.
    pub approved: bool,
}

/// A bolt of a proposal that became work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkBolt {
    pub bolt: String,
    pub repository: String,
    /// Its name as the plan holds it.
    pub name: String,
}

impl Standing {
    /// The bolts of the proposal `proposal` that wait, and those that are work. None
    /// where no proposal `proposal` is made.
    pub fn waiting_bolts(&self, proposal: &str) -> Option<WaitingBolts> {
        let proposal = self.proposal(proposal)?;
        let work = work_bolts(proposal, &self.plan);
        if !proposal.waits() {
            return Some(WaitingBolts {
                work,
                ..WaitingBolts::default()
            });
        }
        let now = Reading::of(proposal, &self.plan, proposal.last_change());
        let yeses = now.yeses(proposal);
        let standing = now.standing(&yeses);
        let named = |units: &mut dyn Iterator<Item = &ProposedUnit>| -> Vec<String> {
            let staying = units.filter(|unit| unit.does != Does::Drop);
            staying.map(|unit| unit.id.clone()).collect()
        };
        let mut waiting = WaitingBolts {
            work,
            ..WaitingBolts::default()
        };
        for (share, held) in &now.shares {
            let Some(bolt) = &held.bolt else {
                for unit in now.units(share) {
                    *waiting.no_bolt.entry(unit.repository.clone()).or_default() += 1;
                }
                continue;
            };
            let after = now.waits_for(&self.plan, share);
            waiting.bolts.push(WaitingBolt {
                bolt: bolt.bolt.clone(),
                repository: bolt.repository.clone(),
                name: bolt.name.clone(),
                units: named(&mut now.units(share)),
                after: after.iter().filter_map(|on| now.name(on)).collect(),
                owners: now
                    .owners(share)
                    .into_iter()
                    .map(|owner| BoltOwner {
                        units: named(&mut now.own(share, &owner)),
                        approved: standing.contains(&(share, &owner)),
                        owner,
                    })
                    .collect(),
            });
        }
        let place = |bolt: &WaitingBolt| {
            let mut repositories = proposal.repositories.iter();
            let mut bolts = now.view.bolts.iter();
            let in_order = bolts.position(|named| named.bolt == bolt.bolt);
            (
                repositories.position(|each| *each == bolt.repository),
                in_order.unwrap_or(usize::MAX),
            )
        };
        waiting.bolts.sort_by_key(place);
        Some(waiting)
    }
}

/// The bolts of `proposal` that became work, each once, in the order of the yeses: each
/// that got a unit which a yes adds, changes or moves, as `plan` holds it.
fn work_bolts(proposal: &Proposal, plan: &Plan) -> Vec<WorkBolt> {
    let whole = View::whole(proposal, plan, proposal.last_change());
    let mut bolts: Vec<WorkBolt> = Vec::new();
    let work = proposal.settled.iter().filter(|each| each.how == How::Work);
    for each in work {
        let units = each.units.iter().filter_map(|unit| whole.units.get(unit));
        let staying = units.filter(|unit| unit.does != Does::Drop);
        let got: BTreeSet<&String> = staying.filter_map(|unit| unit.bolt.as_ref()).collect();
        let made = each.bolts.iter().filter(|bolt| got.contains(bolt));
        for bolt in made.filter_map(|bolt| plan.bolt(bolt)) {
            if !bolts.iter().any(|held| held.bolt == bolt.bolt) {
                bolts.push(WorkBolt {
                    bolt: bolt.bolt.clone(),
                    repository: bolt.repository.clone(),
                    name: bolt.name.clone(),
                });
            }
        }
    }
    bolts
}

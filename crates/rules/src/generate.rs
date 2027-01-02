//! The generator of act sequences that the rules' property tests and the
//! store's run, behind the feature `generate`, so that one generator serves
//! both and neither holds its own (a-rule-over-every-input-is-one-property-test).
//!
//! A strategy draws numbers, and each number picks an act against the
//! standing that the events before it leave, over two repositories and a
//! few bolts and units, two intents at two versions each, bolts' policies
//! and approvals of a few heads by two approvers, two members who own
//! bolts and who leave, and a proposal's parts of those members and of no
//! owner with each part's answers, and the ends, retries and removals of the
//! plan's work, so that most acts are taken. Each act is
//! given as the store's log holds its event, `{ name, args }`, with every
//! argument that the version of Rollway's store requires: a time, a place or a signature of a fixed armored form, a proposal's point
//! and reasons, a start's and a landing's branch and revision, a policy's
//! setter, a unit run's `seq`, a bolt owner's branch, an answer's notes, and
//! a leaver's ledger entry and units.

use livestore_schema::Event as _;
use proptest::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::act::{
    AddUnit, Answer, AnswerElaboration, AnswerPart, AnswerProposal, AnsweredUnit, Approve,
    ChangeMilestones, ChangeProposal, EndElaboration, EndTarget, FinishTry, IntentOf, MoveBolt,
    MoveTo, OnBolt, OnUnit, Outcome, OwnBolt, OwnIntent, Propose, ProposeElaboration,
    ReachMilestone, Read, ReadSignals, Remove, RenameElaboration, Retry, SetParts, SetPolicy,
    SetWaits, StartElaboration, StartTry, UnownBolt, Withdraw, Work, WorkType,
};
use crate::elaborations::{elaboration_launch_id, first_elaboration, Cause};
use crate::events::v1;
use crate::milestones::{
    Milestone, MilestoneChange, MilestonePlace, NewMilestone, Offered, OfferedMilestone, Target,
};
use crate::parts::whole_parts;
use crate::proposing::View;
use crate::records;
use crate::signed::{
    elaboration_hash, hash_of, milestones_hash, proposal_hash, proposal_hash_at, FORMAT,
};
use crate::tries::Try;
use crate::{
    judge_at, launch_id, Act, Bolt, Change, ClosedBy, Does, Elaboration, IntentOutcome, LookedAt,
    NewUnit, NoWork, OwnerSource, Part, Policy, Proposal, ProposedBolt, ProposedUnit, Standing,
    Unit, UnitState, Wait,
};

/// The repositories that the acts are of.
pub const REPOSITORIES: [&str; 2] = ["boomdrivedev/rollway", "boomdrivedev/boom"];
const NAMES: [&str; 4] = ["judge", "keep", "draw", "sign"];
/// The points that a drawn unit takes: each on the scale but 4.
const POINTS: [u32; 6] = [1, 2, 3, 5, 8, 4];
/// The points that a proposal's unit takes, each on the scale.
const ON_SCALE: [u32; 5] = [1, 2, 3, 5, 8];
/// The claim that each unit makes hold, as Boom cites it.
pub const CLAIM: &str = "rollways-rules-judge-each-act-against-the-plan-as-it-stands@0123456789ab";
/// The place of each act that an agent makes, as flume's store names one.
pub const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";
/// The signature of each act that a member makes: the store's armored form,
/// over no key.
pub const SIGNATURE: &str =
    "-----BEGIN SSH SIGNATURE-----\nU1NIU0lHAAAAAQ==\n-----END SSH SIGNATURE-----\n";
/// The member who sets a policy that no place sets.
pub const MEMBER: &str = "member-7f3a";
/// The approvers of a bolt's heads, each by their member id.
pub const APPROVERS: [&str; 2] = [MEMBER, "member-91c2"];
/// The number of heads that a bolt's approvals name, so that two approvers
/// now and then approve one head.
const HEADS: u8 = 3;
/// The drive that each sequence is of: that of a store on no cloud.
pub const DRIVE: &str = "local";
/// The names of the intents whose next elaborations are proposed.
pub const INTENTS: [&str; 2] = ["members-sign-every-act", "a-drive-trusts-its-acts"];
/// The computer that a yes now and then names.
const HOST: &str = "hst-0123456789abcdef0123456789abcdef";
/// The subjects of the next elaborations, one of them at the 80 characters
/// that a subject has at most.
const SUBJECTS: [&str; 2] = [
    "Which acts a member signs, and with which key",
    "Which acts a member signs, with which of their keys, and what a page says of all",
];
/// The versions that each intent is cited at.
const VERSIONS: [&str; 2] = ["5e6f7a8b9c0d", "0a1b2c3d4e5f"];
/// The members who own bolts, by their ids.
pub const OWNERS: [&str; 2] = ["mbr-ada", "mbr-sam"];
/// The entry of the account's ledger that removed a member who left.
pub const ENTRY: &str = "sha256:4d1f8a2c6b9e0d3f7a5c1e8b2d6f0a4c9e3b7d1f5a8c2e6b0d4f9a3c7e1b5d82";
/// The kinds that a next elaboration runs as.
const ELABORATION_KINDS: [&str; 2] = ["elaboration", "research"];

/// An event as the store's log holds it: its name, `v<N>.<Name>`, and its
/// arguments.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub name: String,
    pub args: Value,
}

/// The numbers that pick one act.
#[derive(Clone, Debug, Default)]
pub struct Seed {
    pub kind: u8,
    pub a: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
}

/// Sequences of the numbers of up to 48 acts.
pub fn seeds() -> impl Strategy<Value = Vec<Seed>> {
    prop::collection::vec(
        any::<(u8, u8, u8, u8, u8)>().prop_map(|(kind, a, b, c, d)| Seed { kind, a, b, c, d }),
        1..48,
    )
}

/// Sequences of up to 48 events, each picked against the standing that the
/// events before it leave.
pub fn sequences() -> impl Strategy<Value = Vec<Event>> {
    seeds().prop_map(|seeds| sequence(&seeds))
}

/// The events that `seeds` pick from an empty plan, each against the
/// standing that the rules leave over the events before it, passing over
/// each that they refuse.
pub fn sequence(seeds: &[Seed]) -> Vec<Event> {
    let mut standing = Standing::default();
    let mut fresh = Fresh::default();
    seeds
        .iter()
        .map(|seed| {
            let made = event(&standing, seed, &mut fresh);
            if let Ok(act) = Act::from_event(&made.name, made.args.clone()) {
                let _ = judge_at(&mut standing, &act, fresh.events.into());
            }
            made
        })
        .collect()
}

/// The ids not yet given, for the acts that make a proposal, a bolt, a
/// unit or a next elaboration, and the count of the events made.
#[derive(Default)]
pub struct Fresh {
    pub proposals: u32,
    pub bolts: u32,
    pub units: u32,
    pub elaborations: u32,
    pub milestones: u32,
    pub events: u32,
}

impl Fresh {
    /// A proposal's id not yet given.
    pub fn proposal(&mut self) -> String {
        self.proposals += 1;
        format!("e{:031x}", self.proposals)
    }

    /// A bolt's id not yet given.
    pub fn bolt(&mut self) -> String {
        self.bolts += 1;
        format!("b{:031x}", self.bolts)
    }

    /// A unit's id not yet given.
    pub fn unit(&mut self) -> String {
        self.units += 1;
        format!("a{:031x}", self.units)
    }

    /// A next elaboration's id not yet given.
    pub fn elaboration(&mut self) -> String {
        self.elaborations += 1;
        format!("c{:031x}", self.elaborations)
    }

    /// The id of a milestone or of a target not yet given.
    pub fn milestone(&mut self) -> String {
        self.milestones += 1;
        format!("d{:031x}", self.milestones)
    }

    /// A name that another unit or bolt takes now and then.
    pub fn name(&self, at: u8) -> String {
        format!(
            "{}-{}",
            NAMES[usize::from(at) % NAMES.len()],
            self.units % 3
        )
    }
}

/// The event that `seed` picks against `standing`.
pub fn event(standing: &Standing, seed: &Seed, fresh: &mut Fresh) -> Event {
    let act = act(standing, seed, fresh);
    let made = logged(standing, &act, seed, fresh);
    fresh.events += 1;
    made
}

/// The item of `items` that `at` picks.
fn pick<T>(items: &[T], at: u8) -> Option<&T> {
    (!items.is_empty()).then(|| &items[usize::from(at) % items.len()])
}

/// The open bolts of `standing`.
fn open_bolts(standing: &Standing) -> Vec<&Bolt> {
    standing
        .plan
        .bolts
        .iter()
        .filter(|bolt| bolt.is_open())
        .collect()
}

/// The units of `standing` in `state`.
fn units_in(standing: &Standing, state: UnitState) -> Vec<&Unit> {
    standing
        .plan
        .units
        .iter()
        .filter(|unit| unit.state == state)
        .collect()
}

/// The act that `seed` picks against `standing`.
fn act(standing: &Standing, seed: &Seed, fresh: &mut Fresh) -> Act {
    let open = open_bolts(standing);
    let bolt_id = |at| pick(&open, at).map_or_else(|| "b".repeat(32), |bolt| bolt.bolt.clone());
    let unit_id = |state, at| {
        pick(&units_in(standing, state), at).map_or_else(|| "a".repeat(32), |unit| unit.id.clone())
    };
    let waiting = standing.proposals.iter().any(Proposal::waits);
    let queued = !units_in(standing, UnitState::Queued).is_empty();
    let started = !units_in(standing, UnitState::Started).is_empty();
    // An act with nothing to act on becomes a proposal, its yes or a start,
    // so that most acts are taken.
    // Twenty-five kinds, so that some kinds of each of the top nibbles 0xe
    // and 0xf, which a proposal reads, are a proposal.
    let came_back = !units_in(standing, UnitState::CameBack).is_empty()
        || open.iter().any(|bolt| bolt.came_back);
    let kind = match seed.kind % 25 {
        // An intent is handed on with no plan.
        16 if seed.d >= 0xe0 => 16,
        16 | 19 if standing.plan.bolts.is_empty() && standing.proposals.is_empty() => 0,
        17 | 18 | 20 if !waiting => 0,
        13 if standing.elaborations.is_empty() => 12,
        2..=4 if !waiting => 0,
        5..=8 | 14 | 15 if open.is_empty() && waiting => 4,
        5..=8 | 14 | 15 if open.is_empty() => 0,
        9..=11 if !queued && !started && waiting => 4,
        9..=11 if !queued && !started => 0,
        10 | 11 if !started => 9,
        9 if !queued => 10,
        22 | 23 if !came_back && started => 21,
        21..=24 if !came_back && !started && queued => 9,
        21..=24 if !came_back && !started => 0,
        kind => kind,
    };
    match kind {
        0 | 1 => propose(standing, seed, fresh),
        2 | 3 => change(standing, seed, fresh),
        4 if seed.d >= 0xd0 => withdraw(standing, seed),
        4 => answer(standing, seed),
        5 if seed.b >= 0xc0 && queued => set_waits(standing, seed),
        5 => add_unit(standing, seed, fresh),
        6 | 7 => Act::MoveBolt(MoveBolt {
            bolt_hash: bolt_hash_by(standing, seed, &bolt_id(seed.a)),
            bolt: bolt_id(seed.a),
            to: match seed.c % 6 {
                0 => MoveTo::First,
                1 => MoveTo::Milestones,
                _ => MoveTo::After {
                    bolt: bolt_id(seed.b),
                },
            },
            // Its event says it, by its signature.
            by_member: false,
        }),
        8 => Act::CloseBolt(OnBolt {
            bolt: bolt_id(seed.a),
        }),
        9 if !seed.d.is_multiple_of(2) => start_try(standing, seed),
        9 => Act::StartUnit(OnUnit {
            unit: unit_id(UnitState::Queued, seed.a),
        }),
        10 | 11 => Act::MergeUnit(OnUnit {
            unit: unit_id(UnitState::Started, seed.a),
        }),
        12 if seed.b >= 0xa0 => milestones(standing, seed, fresh),
        12 => propose_elaboration(standing, seed, fresh),
        13 if seed.b >= 0x80 => elaboration_life(standing, seed),
        13 => answer_elaboration(standing, seed),
        14 => Act::SetPolicy(SetPolicy {
            bolt: policy_bolt(standing, seed),
            policy: if seed.b.is_multiple_of(3) {
                Policy::Auto
            } else {
                Policy::Manual
            },
        }),
        15 => Act::Approve(Approve {
            bolt: policy_bolt(standing, seed),
            artifact: format!("{:040x}", 0xa0 + seed.b % HEADS),
            approver: APPROVERS[usize::from(seed.d) % APPROVERS.len()].to_owned(),
        }),
        16 if seed.d >= 0xe0 => Act::OwnIntent(OwnIntent {
            intent: INTENTS[usize::from(seed.a) % INTENTS.len()].to_owned(),
            owner: (!seed.b.is_multiple_of(4)).then(|| MEMBER.to_owned()),
        }),
        16 => own_bolt(standing, seed),
        17 => set_parts(standing, seed),
        18 | 20 => answer_part(standing, seed, fresh),
        21 | 24 => finish_try(standing, seed),
        22 => retry(standing, seed),
        23 => remove(standing, seed),
        _ => unown_bolt(standing, seed),
    }
}

/// A wait for the unit `unit`, whose shape the highest two bits of `at` pick:
/// half for its merge, and the rest for where its work runs.
fn wait_for(unit: &str, at: u8) -> Wait {
    let (unit, repository) = (unit.to_owned(), REPOSITORIES[1].to_owned());
    let component = "boom".to_owned();
    match at >> 6 {
        2 => Wait::Channel {
            unit,
            repository,
            component,
            channel: "stable".to_owned(),
        },
        3 => Wait::Installation {
            unit,
            repository,
            component,
            installation: "production".to_owned(),
            soak_seconds: at.is_multiple_of(2).then_some(86_400),
        },
        _ => Wait::merged(unit),
    }
}

/// A target under the id `id`, in words or of the claim that each unit makes
/// hold, by what `at` picks.
fn target(id: String, at: u8) -> Target {
    let (claim, repository) = (CLAIM.to_owned(), REPOSITORIES[1].to_owned());
    let component = "boom".to_owned();
    match at % 4 {
        0 => Target::Channel {
            id,
            claim,
            repository,
            component,
            channel: "stable".to_owned(),
        },
        1 => Target::Installation {
            id,
            claim,
            repository,
            component,
            installation: "production".to_owned(),
        },
        _ => Target::Words {
            id,
            words: "The sender's address is confirmed.".to_owned(),
            by: MEMBER.to_owned(),
        },
    }
}

/// An act on the drive's milestones: one or two changes of them, a target in
/// words ended, or one reached.
fn milestones(standing: &Standing, seed: &Seed, fresh: &mut Fresh) -> Act {
    let held: Vec<&Milestone> = standing.milestones.iter().collect();
    let hash = if seed.d % 16 == 15 {
        no_hash()
    } else {
        milestones_hash(standing)
    };
    let named = |at| pick(&held, at).map(|held| held.milestone.clone());
    let after = named(seed.d).filter(|_| !seed.d.is_multiple_of(3));
    let Some(milestone) = pick(&held, seed.a).filter(|_| seed.c % 10 > 1) else {
        let milestone = NewMilestone {
            milestone: fresh.milestone(),
            name: format!("{}-milestone", fresh.name(seed.a)),
            says: "The drive plans in Rollway.".to_owned(),
            targets: vec![target(fresh.milestone(), seed.a)],
        };
        return Act::ChangeMilestones(ChangeMilestones {
            milestones_hash: hash,
            changes: vec![MilestoneChange::Make { milestone, after }],
        });
    };
    let id = milestone.milestone.clone();
    let own = pick(&milestone.targets, seed.d).map_or_else(String::new, |own| own.id().to_owned());
    let changes = match seed.c % 10 {
        2 => vec![MilestoneChange::Describe {
            milestone: id,
            name: format!("{}-milestone", fresh.name(seed.d)),
            says: "Each unit is planned.".to_owned(),
        }],
        3 => vec![MilestoneChange::AddTarget {
            milestone: id,
            target: target(fresh.milestone(), seed.d),
        }],
        4 => vec![
            MilestoneChange::RemoveTarget {
                milestone: id.clone(),
                target: own,
            },
            MilestoneChange::AddTarget {
                milestone: id,
                target: target(fresh.milestone(), seed.d),
            },
        ],
        5 => vec![MilestoneChange::Move {
            milestone: id,
            after,
        }],
        6 => vec![MilestoneChange::Drop { milestone: id }],
        7 | 8 => {
            return Act::EndTarget(EndTarget {
                milestone: id,
                target: own,
                milestones_hash: hash,
            })
        }
        _ => {
            return Act::ReachMilestone(ReachMilestone {
                milestone: id,
                targets: milestone.targets.clone(),
            })
        }
    };
    Act::ChangeMilestones(ChangeMilestones {
        milestones_hash: hash,
        changes,
    })
}

/// What a proposal offers the drive's milestones, which `at` picks: nothing
/// where none is open, and else mostly a place in one of them, now and then
/// one in a milestone that it makes.
fn offered(standing: &Standing, at: u8, fresh: &mut Fresh) -> Offered {
    let open: Vec<&Milestone> = standing
        .milestones
        .iter()
        .filter(|held| held.is_open())
        .collect();
    let Some(held) = pick(&open, at).filter(|_| at % 4 != 3) else {
        return Offered::default();
    };
    let new = (at % 4 == 2).then(|| OfferedMilestone {
        milestone: fresh.milestone(),
        name: format!("{}-milestone", fresh.name(at)),
        says: "Each act is signed.".to_owned(),
    });
    let milestone = new.as_ref().map_or(&held.milestone, |new| &new.milestone);
    let place = MilestonePlace::Channel {
        claim: CLAIM.to_owned(),
        milestone: milestone.clone(),
        target: fresh.milestone(),
        repository: REPOSITORIES[1].to_owned(),
        component: "boom".to_owned(),
        channel: "stable".to_owned(),
    };
    Offered {
        new: new.into_iter().collect(),
        places: vec![place],
    }
}

/// A queued unit's waits set, mostly for one unit of the plan, and now and
/// then for none.
fn set_waits(standing: &Standing, seed: &Seed) -> Act {
    let unit = unit_of(standing, &[UnitState::Queued], seed.a).id;
    let hash = standing.unit_hash(&unit).filter(|_| seed.d % 16 != 15);
    let every: Vec<&Unit> = standing.plan.units.iter().collect();
    let waited = pick(&every, seed.d).filter(|_| !seed.b.is_multiple_of(4));
    Act::SetWaits(SetWaits {
        unit,
        work_hash: hash.unwrap_or_else(no_hash),
        waits: waited
            .map(|waited| wait_for(&waited.id, seed.c))
            .into_iter()
            .collect(),
    })
}

/// The unit of the plan in one of `states` that `at` picks, as work.
fn unit_of(standing: &Standing, states: &[UnitState], at: u8) -> Work {
    let units: Vec<&Unit> = states
        .iter()
        .flat_map(|state| units_in(standing, *state))
        .collect();
    Work {
        id: pick(&units, at).map_or_else(|| "a".repeat(32), |unit| unit.id.clone()),
        kind: WorkType::Unit,
    }
}

/// The tries of `work` that merged nothing.
fn tries_of<'a>(standing: &'a Standing, work: &Work) -> &'a [Try] {
    match work.kind {
        WorkType::Unit => standing.tries(&work.id),
        WorkType::Bolt => standing.bolt_tries(&work.id),
    }
}

/// `bolt` as work.
fn bolt_work(bolt: &Bolt) -> Work {
    Work {
        id: bolt.bolt.clone(),
        kind: WorkType::Bolt,
    }
}

/// The last launch of `work` that ended, or its next where none has.
fn last_launch(standing: &Standing, work: &Work) -> String {
    let last = tries_of(standing, work).last();
    let next = || launch_id("local", work.kind, &work.id, 1);
    last.map_or_else(next, |last| last.launch.clone())
}

/// The open bolt that `at` picks: one that has started, or that has not, where
/// `started` asks for it and there is one, and else any.
fn bolt_by_start(standing: &Standing, started: bool, at: u8) -> Option<&Bolt> {
    let mut bolts = open_bolts(standing);
    if bolts.iter().any(|bolt| bolt.started == started) {
        bolts.retain(|bolt| bolt.started == started);
    }
    pick(&bolts, at).copied()
}

/// The start of the next try of a queued unit from its branch, or of a bolt
/// from its base, now and then with another number, launch or branch, or of a
/// bolt that has started.
fn start_try(standing: &Standing, seed: &Seed) -> Act {
    let work = match bolt_by_start(standing, seed.b % 16 == 15, seed.a) {
        Some(bolt) if seed.b % 4 == 3 => bolt_work(bolt),
        _ => unit_of(standing, &[UnitState::Queued], seed.a),
    };
    let next = tries_of(standing, &work).len() + 1;
    let (attempt, launch) = match seed.c % 8 {
        7 => (next + 1, launch_id("local", work.kind, &work.id, next + 1)),
        6 => (next, last_launch(standing, &work)),
        _ => (next, launch_id("local", work.kind, &work.id, next)),
    };
    let unit = standing.plan.unit(&work.id);
    let branch = unit.and_then(|unit| records::base(standing, unit));
    Act::StartTry(StartTry {
        launch,
        attempt: attempt as u64,
        branch: if seed.c % 8 == 5 {
            "bolt/another".to_owned()
        } else {
            branch.unwrap_or_else(|| "main".to_owned())
        },
        work,
    })
}

/// The end of a launch of a unit, mostly of one that runs, or now and then of
/// a bolt, one that has started where there is one, and now and then one that
/// the plan holds already.
fn finish_try(standing: &Standing, seed: &Seed) -> Act {
    use Outcome::{Canceled, Done, Dropped, Landed, Refused};
    let states: &[UnitState] = if seed.b.is_multiple_of(4) {
        &[UnitState::Queued, UnitState::CameBack]
    } else {
        &[UnitState::Started, UnitState::CameBack]
    };
    let work = match bolt_by_start(standing, true, seed.a) {
        Some(bolt) if seed.b % 4 == 1 => bolt_work(bolt),
        _ => unit_of(standing, states, seed.a),
    };
    let attempt = tries_of(standing, &work).len() + 1;
    let launch = if seed.d.is_multiple_of(8) {
        last_launch(standing, &work)
    } else {
        launch_id("local", work.kind, &work.id, attempt)
    };
    let words = |given: &str| seed.c.is_multiple_of(3).then(|| given.to_owned());
    Act::FinishTry(FinishTry {
        work,
        launch,
        outcome: [Dropped, Refused, Canceled, Done, Dropped, Landed][usize::from(seed.c) % 6],
        words: words("its caller dropped it"),
        head: words(&"d".repeat(40)),
    })
}

/// A retry of a unit or a bolt that came back, now and then of another launch,
/// or of a bolt's failed merge.
fn retry(standing: &Standing, seed: &Seed) -> Act {
    let has_unit = !units_in(standing, UnitState::CameBack).is_empty();
    let back = open_bolts(standing).into_iter().find(|bolt| bolt.came_back);
    let work = match back {
        Some(bolt) if seed.b.is_multiple_of(2) || !has_unit => bolt_work(bolt),
        _ => unit_of(standing, &[UnitState::CameBack], seed.a),
    };
    let is_of_merge = work.kind == WorkType::Bolt && seed.b.is_multiple_of(8);
    let launch = if seed.d.is_multiple_of(8) {
        launch_id("local", work.kind, &work.id, 9)
    } else {
        last_launch(standing, &work)
    };
    Act::Retry(Retry {
        work,
        launch,
        words: seed.c.is_multiple_of(2).then(|| "Read the log.".to_owned()),
        request_number: is_of_merge.then_some(1),
        member: seed.d.is_multiple_of(2).then(|| MEMBER.to_owned()),
        place: (!seed.d.is_multiple_of(2)).then(|| PLACE.to_owned()),
    })
}

/// A removal of a unit that came back or is queued, or of an open bolt, now
/// and then one that names no unit that goes with it, or another hash.
fn remove(standing: &Standing, seed: &Seed) -> Act {
    let work = match pick(&open_bolts(standing), seed.b) {
        Some(bolt) if seed.c.is_multiple_of(4) => bolt_work(bolt),
        _ => unit_of(standing, &[UnitState::CameBack, UnitState::Queued], seed.a),
    };
    let hash = standing
        .work_hash(&work)
        .filter(|_| !seed.d.is_multiple_of(16));
    Act::Remove(Remove {
        work_hash: hash.unwrap_or_else(|| "0".repeat(64)),
        launch: tries_of(standing, &work)
            .last()
            .map(|last| last.launch.clone()),
        dependents: if seed.d % 16 == 1 {
            Vec::new()
        } else {
            standing.dependents(&work)
        },
        work,
    })
}

/// The hash that names nothing.
fn no_hash() -> String {
    "0".repeat(64)
}

/// The hash by which an act of `seed` names the proposal `proposal`: now and
/// then that of another, as where it changed since the act's maker read it.
/// Never where a yes names no unit (`d` a multiple of 8), which would then be
/// refused for its hash and never for its units.
fn hash_by(standing: &Standing, seed: &Seed, proposal: &str) -> String {
    let hash = proposal_hash(standing, proposal).filter(|_| seed.d % 16 != 15);
    hash.unwrap_or_else(no_hash)
}

/// The hash by which an act of `seed` names the bolt `bolt`: now and then one
/// that names nothing, as where the bolt changed since the act's maker read
/// it.
fn bolt_hash_by(standing: &Standing, seed: &Seed, bolt: &str) -> String {
    let hash = standing.bolt_hash(bolt).filter(|_| seed.d % 16 != 15);
    hash.unwrap_or_else(no_hash)
}

/// The number of the newest event that the maker of an act of `seed` had
/// read: now and then of a maker who had read nothing of the store.
fn read_up_to(seed: &Seed, fresh: &Fresh) -> u64 {
    if seed.c % 16 == 15 {
        0
    } else {
        fresh.events.into()
    }
}

/// The waiting proposal that `at` picks, if one waits.
fn waiting_at(standing: &Standing, at: u8) -> Option<&Proposal> {
    let waiting: Vec<&Proposal> = standing
        .proposals
        .iter()
        .filter(|proposal| proposal.waits())
        .collect();
    pick(&waiting, at).copied()
}

/// The owner of a part that `at` picks: one of the members, or none.
fn part_owner(at: u8) -> Option<String> {
    match at % 3 {
        2 => None,
        k => Some(OWNERS[usize::from(k)].to_owned()),
    }
}

/// A waiting proposal's parts set: mostly as of its last change, each unit
/// that it then touches in the part of a member or of no owner, and now
/// and then in a second part, each part naming the bolts that its units
/// are in; now and then as of the change before, or leaving a unit out.
fn set_parts(standing: &Standing, seed: &Seed) -> Act {
    let Some(proposal) = waiting_at(standing, seed.a) else {
        return Act::SetParts(SetParts {
            proposal: "e".repeat(32),
            change: 0,
            parts: vec![Part {
                owner: None,
                intents: Vec::new(),
                bolts: Vec::new(),
                units: vec!["a".repeat(32)],
            }],
        });
    };
    let last = proposal.last_change();
    let units = standing
        .proposed(&proposal.proposal, last)
        .map(|proposed| proposed.units)
        .unwrap_or_default();
    let mut parts: Vec<Part> = Vec::new();
    for (k, unit) in (0u8..).zip(&units) {
        if seed.c.is_multiple_of(8) && k == 0 && units.len() > 1 {
            continue;
        }
        let first = part_owner(seed.b.wrapping_add(k));
        let mut owners = vec![first.clone()];
        if seed.d & (1 << (k % 8)) != 0 {
            let second = part_owner(seed.b.wrapping_add(k).wrapping_add(1));
            if second != first {
                owners.push(second);
            }
        }
        for owner in owners {
            let index = match parts.iter().position(|part| part.owner == owner) {
                Some(index) => index,
                None => {
                    let intents = match &owner {
                        Some(_) => vec![format!(
                            "{}@{}",
                            INTENTS[parts.len() % INTENTS.len()],
                            VERSIONS[0]
                        )],
                        None => Vec::new(),
                    };
                    parts.push(Part {
                        owner,
                        intents,
                        bolts: Vec::new(),
                        units: Vec::new(),
                    });
                    parts.len() - 1
                }
            };
            let part = &mut parts[index];
            part.units.push(unit.id.clone());
            if let Some(bolt) = &unit.bolt {
                if !part.bolts.contains(bolt) {
                    part.bolts.push(bolt.clone());
                }
            }
        }
    }
    if parts.is_empty() {
        parts.push(Part {
            owner: part_owner(seed.b),
            intents: Vec::new(),
            bolts: Vec::new(),
            units: vec!["a".repeat(32)],
        });
    }
    let change = if seed.c % 8 == 1 {
        last.saturating_sub(1)
    } else {
        last
    };
    Act::SetParts(SetParts {
        proposal: proposal.proposal.clone(),
        change,
        parts,
    })
}

/// An answer to one part of a waiting proposal: mostly a yes, a send back or a drop,
/// of a part that the proposal has, and now and then of a member's part that it does
/// not have. A yes names the units of the whole part that wait at the change that it
/// read, or those of some of its bolts ([`of_some_bolts`]).
fn answer_part(standing: &Standing, seed: &Seed, fresh: &Fresh) -> Act {
    let read_up_to = Read {
        number: read_up_to(seed, fresh),
    };
    let Some(proposal) = waiting_at(standing, seed.a) else {
        return Act::AnswerPart(AnswerPart {
            proposal: "e".repeat(32),
            proposal_hash: no_hash(),
            part_hash: no_hash(),
            owner: None,
            answer: Answer::Approved,
            changes: 0,
            units: Vec::new(),
            read_up_to,
        });
    };
    let last = proposal.last_change();
    let changes = if seed.c.is_multiple_of(10) {
        last.saturating_sub(1)
    } else {
        last
    };
    let parts = standing
        .parts(&proposal.proposal, changes)
        .unwrap_or_default();
    let owner = match pick(&parts, seed.d) {
        Some(part) if !seed.c.is_multiple_of(9) => part.owner.clone(),
        _ => part_owner(seed.d),
    };
    let (answer, units) = match seed.b % 4 {
        0 | 1 if seed.d.is_multiple_of(16) => (Answer::Approved, Vec::new()),
        0 | 1 => {
            let whole = standing.part_yes_units(&proposal.proposal, owner.as_deref(), changes);
            let whole = whole.unwrap_or_default();
            let units = if seed.c.is_multiple_of(3) {
                whole
            } else {
                of_some_bolts(standing, seed, proposal, changes, whole)
            };
            (Answer::Approved, units)
        }
        2 => (Answer::SentBack, Vec::new()),
        _ => (Answer::Dropped, Vec::new()),
    };
    Act::AnswerPart(AnswerPart {
        proposal: proposal.proposal.clone(),
        proposal_hash: Some(proposal_hash_at(&standing.plan, proposal, changes))
            .filter(|_| seed.d % 16 != 15)
            .unwrap_or_else(no_hash),
        part_hash: whole_parts(proposal, &standing.plan, changes)
            .iter()
            .find(|part| part.owner == owner)
            .map_or_else(no_hash, |part| hash_of(&proposal.proposal, part)),
        owner,
        answer,
        changes,
        units,
        read_up_to,
    })
}

/// Those of `whole`, the units of a part of `proposal` at its change `changes`, that are
/// in one or two of its bolts, and now and then not each of them: a yes for half a bolt.
/// A bolt that one of them waits for can be left out.
fn of_some_bolts(
    standing: &Standing,
    seed: &Seed,
    proposal: &Proposal,
    changes: u64,
    whole: Vec<AnsweredUnit>,
) -> Vec<AnsweredUnit> {
    let view = View::waiting(proposal, &standing.plan, changes);
    let bolt_of = |unit: &AnsweredUnit| view.units.get(&unit.unit)?.bolt.clone();
    let mut bolts: Vec<Option<String>> = whole.iter().map(bolt_of).collect();
    bolts.sort();
    bolts.dedup();
    let first = pick(&bolts, seed.d / 4);
    let second = pick(&bolts, seed.a / 4).filter(|_| seed.a.is_multiple_of(2));
    let mut named = whole;
    named.retain(|unit| [first, second].contains(&Some(&bolt_of(unit))));
    if seed.d.is_multiple_of(7) {
        named.pop();
    }
    named
}

/// A bolt left with no owner because one of the members left, of a bolt
/// that `owned_bolt` picks.
fn unown_bolt(standing: &Standing, seed: &Seed) -> Act {
    let (bolt, repository) = owned_bolt(standing, seed);
    Act::UnownBolt(UnownBolt {
        bolt,
        repository,
        member: OWNERS[usize::from(seed.b) % OWNERS.len()].to_owned(),
    })
}

/// The bolt of a policy or of an approval: mostly an open bolt, now and then
/// one that has closed.
fn policy_bolt(standing: &Standing, seed: &Seed) -> String {
    let every: Vec<&Bolt> = standing.plan.bolts.iter().collect();
    let bolts = if seed.c.is_multiple_of(8) {
        every
    } else {
        open_bolts(standing)
    };
    pick(&bolts, seed.a).map_or_else(|| "b".repeat(32), |bolt| bolt.bolt.clone())
}

/// A bolt's owner set: mostly on an open bolt of the plan or a bolt that a
/// waiting proposal makes, of its repository, and now and then on a closed
/// bolt, on a bolt of a proposal that waits no more, or under the other
/// repository. The owner is a member or none, from each source, naming an
/// intent where it came from one.
fn own_bolt(standing: &Standing, seed: &Seed) -> Act {
    let (bolt, repository) = owned_bolt(standing, seed);
    let owner = pick(&OWNERS, seed.b)
        .filter(|_| !seed.b.is_multiple_of(3))
        .map(|member| (*member).to_owned());
    let from = match seed.c % 3 {
        0 => OwnerSource::Drive,
        1 => OwnerSource::Intent,
        _ => OwnerSource::Plan,
    };
    let intent = (from == OwnerSource::Intent && owner.is_some()).then(|| {
        format!(
            "{}@{}",
            INTENTS[usize::from(seed.d) % INTENTS.len()],
            VERSIONS[usize::from(seed.a) % VERSIONS.len()]
        )
    });
    Act::OwnBolt(OwnBolt {
        bolt,
        repository,
        owner,
        from,
        intent,
    })
}

/// The bolt, with the repository that an act on its owner names, that
/// `seed` picks: mostly an open bolt of the plan or a bolt that a waiting
/// proposal makes, of its repository, and now and then a closed bolt, a
/// bolt of a proposal that waits no more, or the other repository.
fn owned_bolt(standing: &Standing, seed: &Seed) -> (String, String) {
    let mut takers: Vec<(String, String)> = open_bolts(standing)
        .into_iter()
        .map(|bolt| (bolt.bolt.clone(), bolt.repository.clone()))
        .collect();
    let mut others: Vec<(String, String)> = standing
        .plan
        .bolts
        .iter()
        .filter(|bolt| !bolt.is_open())
        .map(|bolt| (bolt.bolt.clone(), bolt.repository.clone()))
        .collect();
    for proposal in &standing.proposals {
        let made = View::waiting(proposal, &standing.plan, proposal.last_change())
            .bolts
            .into_iter()
            .filter(|bolt| bolt.new)
            .map(|bolt| (bolt.bolt, bolt.repository));
        if proposal.waits() {
            takers.extend(made);
        } else {
            others.extend(made);
        }
    }
    let picked = if seed.c.is_multiple_of(5) || takers.is_empty() {
        pick(&others, seed.a).or_else(|| pick(&takers, seed.a))
    } else {
        pick(&takers, seed.a)
    };
    let (bolt, mut repository) = picked
        .cloned()
        .unwrap_or_else(|| ("b".repeat(32), REPOSITORIES[0].to_owned()));
    if seed.d.is_multiple_of(8) {
        repository = REPOSITORIES[usize::from(seed.d / 8) % 2].to_owned();
    }
    (bolt, repository)
}

/// An agent's withdrawal of a proposal that waits, with a reason for each claim
/// that the plan loses, and now and then without one of them.
fn withdraw(standing: &Standing, seed: &Seed) -> Act {
    let waiting: Vec<&Proposal> = standing
        .proposals
        .iter()
        .filter(|made| made.waits())
        .collect();
    let proposal =
        pick(&waiting, seed.a).map_or_else(|| "e".repeat(32), |made| made.proposal.clone());
    let lost = standing.claims_without(&proposal).unwrap_or_default();
    let no_work = lost
        .into_iter()
        .skip(usize::from(seed.c.is_multiple_of(4)))
        .map(|lost| NoWork {
            repository: lost.repository,
            claim: lost.claim,
            why: "It holds since a merge of yesterday.".to_owned(),
            looked_at: LookedAt {
                revision: "4".repeat(40),
                paths: Vec::new(),
            },
        })
        .collect();
    Act::Withdraw(Withdraw {
        proposal_hash: proposal_hash(standing, &proposal).unwrap_or_else(no_hash),
        proposal,
        words: "Each claim holds on main.".to_owned(),
        no_work,
    })
}

/// A next elaboration proposed, of one of two intents or of both, each at
/// one of two versions, now and then under the id of one already proposed.
fn propose_elaboration(standing: &Standing, seed: &Seed, fresh: &mut Fresh) -> Act {
    let cited = |intent: usize| {
        let version = VERSIONS[(usize::from(seed.b) + intent) % VERSIONS.len()];
        format!("{}@{version}", INTENTS[intent])
    };
    let intents = match usize::from(seed.a) % 3 {
        2 => vec![cited(0), cited(1)],
        one => vec![cited(one)],
    };
    let elaboration = match pick(&standing.elaborations, seed.d) {
        Some(taken) if seed.c.is_multiple_of(8) => taken.elaboration.clone(),
        // An intent's first one, which the accept of the intent starts.
        _ if seed.c % 8 == 1 && intents.len() == 1 => first_elaboration(DRIVE, &intents[0]),
        _ => fresh.elaboration(),
    };
    let based_on = standing.elaborations.iter().take(usize::from(seed.d % 3));
    let based_on = based_on.map(|held| held.elaboration.clone()).collect();
    Act::ProposeElaboration(ProposeElaboration {
        elaboration,
        subject: SUBJECTS[usize::from(seed.d) % SUBJECTS.len()].to_owned(),
        intents,
        kind: ELABORATION_KINDS[usize::from(seed.d) % ELABORATION_KINDS.len()].to_owned(),
        based_on,
    })
}

/// An act on the life of an elaboration that its proposal and its answers do
/// not hold: mostly its start by what opened it last, and else its end, a new
/// name, or an intent that joins or leaves it.
fn elaboration_life(standing: &Standing, seed: &Seed) -> Act {
    let held = pick(&standing.elaborations, seed.a);
    let elaboration = held.map_or_else(|| "c".repeat(32), |held| held.elaboration.clone());
    let cited = |intent: usize, version: usize| {
        let version = VERSIONS[version % VERSIONS.len()];
        format!("{}@{version}", INTENTS[intent % INTENTS.len()])
    };
    let intent = cited(usize::from(seed.c), usize::from(seed.d));
    match seed.b % 8 {
        _ if seed.c >= 0xe0 => Act::ReadSignals(ReadSignals {
            elaboration,
            signals: signals(seed.d),
        }),
        0..=2 => {
            let ended = held.and_then(|held| held.ended.as_ref());
            let yes = held.and_then(|held| held.yes.clone());
            let first = INTENTS.iter().position(|intent| {
                first_elaboration(DRIVE, intent) == elaboration && !seed.c.is_multiple_of(8)
            });
            let cause = match (ended, yes, first) {
                (Some(ended), ..) => Cause::Send {
                    entry: ended.boom_entry + u64::from(seed.c % 4),
                },
                (None, Some(act), _) => Cause::Yes { act },
                (None, None, Some(first)) => Cause::Intent {
                    intent: cited(first, usize::from(seed.d)),
                },
                (None, None, None) => Cause::Yes { act: no_hash() },
            };
            Act::StartElaboration(StartElaboration {
                launch: elaboration_launch_id(DRIVE, &elaboration, &cause),
                elaboration,
                cause,
            })
        }
        3 | 4 => Act::EndElaboration(EndElaboration {
            launch: held.and_then(|held| held.launch.clone()),
            elaboration,
            closed_by: match seed.c % 3 {
                0 => ClosedBy::Intents {
                    outcome: [
                        IntentOutcome::Done,
                        IntentOutcome::Canceled,
                        IntentOutcome::Rejected,
                    ][usize::from(seed.d % 3)],
                },
                1 => ClosedBy::Kind {
                    kind: ELABORATION_KINDS[0].to_owned(),
                },
                _ => ClosedBy::Member {
                    member: MEMBER.to_owned(),
                },
            },
            boom_entry: seed.d.into(),
        }),
        5 => Act::RenameElaboration(RenameElaboration {
            elaboration,
            subject: SUBJECTS[usize::from(seed.d) % SUBJECTS.len()].to_owned(),
        }),
        6 => Act::JoinIntent(IntentOf {
            elaboration,
            intent,
            by: Some(MEMBER.to_owned()),
        }),
        _ => Act::LeaveIntent(IntentOf {
            elaboration,
            intent,
            by: seed.c.is_multiple_of(2).then(|| MEMBER.to_owned()),
        }),
    }
}

/// One to three signals, now and then the first of them twice.
fn signals(at: u8) -> Vec<String> {
    let mut signals: Vec<String> = (0..=at % 3).map(|n| format!("a-note#{n}")).collect();
    if at % 16 == 15 {
        signals.push(signals[0].clone());
    }
    signals
}

/// A member's answer to a next elaboration: mostly one that waits, now and
/// then one already answered.
fn answer_elaboration(standing: &Standing, seed: &Seed) -> Act {
    let waiting: Vec<&Elaboration> = standing
        .elaborations
        .iter()
        .filter(|elaboration| elaboration.waits())
        .collect();
    let answered = if seed.c.is_multiple_of(4) || waiting.is_empty() {
        pick(&standing.elaborations, seed.a)
    } else {
        pick(&waiting, seed.a).copied()
    };
    let elaboration = answered.map_or_else(|| "c".repeat(32), |each| each.elaboration.clone());
    let answer = match seed.b % 3 {
        0 => Answer::Approved,
        1 => Answer::SentBack,
        _ => Answer::Dropped,
    };
    Act::AnswerElaboration(AnswerElaboration {
        elaboration_hash: elaboration_hash(standing, &elaboration)
            .filter(|_| seed.d % 16 != 15)
            .unwrap_or_else(no_hash),
        elaboration,
        answer,
        starts: (answer == Answer::Approved).then(|| "5".repeat(64)),
        host: (seed.c % 3 == 1).then(|| HOST.to_owned()),
        signals: match answer {
            Answer::Approved if seed.c.is_multiple_of(2) => signals(seed.a),
            _ => Vec::new(),
        },
        // The reading of its event makes it.
        act: String::new(),
    })
}

/// A proposal of a new bolt in each repository that it covers, with up to
/// three units in each, each of which may wait for the one before it, and
/// now and then a change or a drop of a queued unit of the plan.
fn propose(standing: &Standing, seed: &Seed, fresh: &mut Fresh) -> Act {
    let free: Vec<String> = REPOSITORIES
        .iter()
        .filter(|repository| {
            seed.kind >> 4 == 0xe
                || !standing
                    .proposals
                    .iter()
                    .any(|proposal| proposal.waits() && proposal.covers(repository))
        })
        .map(|repository| (*repository).to_owned())
        .collect();
    let repositories: Vec<String> = match (seed.a % 3, free.len()) {
        (_, 0) => return answer(standing, seed),
        (2, _) => free,
        (at, _) => vec![free[usize::from(at) % free.len()].clone()],
    };
    let mut bolts = Vec::new();
    let mut units = Vec::new();
    for repository in &repositories {
        let bolt = fresh.bolt();
        bolts.push(ProposedBolt {
            bolt: bolt.clone(),
            repository: repository.clone(),
            name: format!("{}-bolt", fresh.name(seed.b)),
            goal: String::new(),
            new: true,
        });
        let mut before: Option<String> = None;
        for k in 0..(seed.c % 3 + 1) {
            let id = fresh.unit();
            let waits = if seed.d & (1 << k) != 0 {
                before.clone().map(Wait::merged).into_iter().collect()
            } else {
                Vec::new()
            };
            units.push(ProposedUnit {
                does: Does::Add,
                id: id.clone(),
                repository: repository.clone(),
                bolt: Some(bolt.clone()),
                name: fresh.name(seed.b.wrapping_add(k)),
                kind: "change".to_owned(),
                words: String::new(),
                points: if seed.kind >> 4 == 0xf && k == 0 {
                    4
                } else {
                    ON_SCALE[usize::from(seed.d.wrapping_add(k)) % ON_SCALE.len()]
                },
                claims: vec![CLAIM.to_owned()],
                waits,
            });
            before = Some(id);
        }
    }
    if seed.b & 0x80 != 0 {
        let queued: Vec<&Unit> = units_in(standing, UnitState::Queued)
            .into_iter()
            .filter(|unit| repositories.contains(&unit.repository))
            .collect();
        if let Some(unit) = pick(&queued, seed.d) {
            units.push(ProposedUnit {
                does: if seed.b & 0x40 != 0 {
                    Does::Drop
                } else {
                    Does::Change
                },
                id: unit.id.clone(),
                repository: unit.repository.clone(),
                bolt: unit.bolt.clone(),
                name: unit.name.clone(),
                kind: unit.kind.clone(),
                words: unit.words.clone(),
                points: 5,
                claims: unit.claims.clone(),
                waits: unit.waits.clone(),
            });
        }
    }
    Act::Propose(Propose {
        proposal: fresh.proposal(),
        point: read_up_to(seed, fresh),
        no_work: reasons(&repositories, seed.b),
        milestones: offered(standing, seed.b, fresh),
        repositories,
        bolts,
        units,
    })
}

/// The reasons that a claim needs no work in one of `repositories`, which `at`
/// picks: mostly none, and now and then one for a repository that no proposal
/// covers.
fn reasons(repositories: &[String], at: u8) -> Vec<NoWork> {
    let of_no_plan = "boomdrivedev/weir".to_owned();
    let repository = match at % 32 {
        5 => Some(&of_no_plan),
        at if at % 4 == 1 => pick(repositories, at),
        _ => None,
    };
    let reason = repository.map(|repository| NoWork {
        repository: repository.clone(),
        claim: CLAIM.to_owned(),
        why: "The repository holds no page.".to_owned(),
        looked_at: LookedAt {
            revision: "d".repeat(40),
            paths: Vec::new(),
        },
    });
    reason.into_iter().collect()
}

/// A change to a waiting proposal, on a unit or a bolt that the proposal
/// made or that is of a repository that it covers.
fn change(standing: &Standing, seed: &Seed, fresh: &mut Fresh) -> Act {
    let waiting: Vec<&Proposal> = standing
        .proposals
        .iter()
        .filter(|proposal| proposal.waits())
        .collect();
    let Some(proposal) = pick(&waiting, seed.a) else {
        return Act::Change(ChangeProposal {
            // Its event says it, by its signature.
            by_member: false,
            proposal: "e".repeat(32),
            proposal_hash: no_hash(),
            number: 1,
            change: Change::Drop {
                unit: "a".repeat(32),
            },
        });
    };
    let covered = |repository: &String| proposal.repositories.contains(repository);
    let units: Vec<String> = proposal
        .units
        .iter()
        .map(|unit| unit.id.clone())
        .chain(
            units_in(standing, UnitState::Queued)
                .into_iter()
                .filter(|unit| covered(&unit.repository))
                .map(|unit| unit.id.clone()),
        )
        .collect();
    let mut bolts: Vec<Option<String>> = proposal
        .bolts
        .iter()
        .map(|bolt| Some(bolt.bolt.clone()))
        .chain(
            open_bolts(standing)
                .into_iter()
                .filter(|bolt| covered(&bolt.repository))
                .map(|bolt| Some(bolt.bolt.clone())),
        )
        .collect();
    bolts.push(None);
    let unit = pick(&units, seed.b)
        .cloned()
        .unwrap_or_else(|| "a".repeat(32));
    let bolt = pick(&bolts, seed.d).cloned().flatten();
    let repository = pick(&proposal.repositories, seed.d)
        .cloned()
        .unwrap_or_default();
    let change = match seed.c % 10 {
        0 | 1 => Change::Move { unit, bolt },
        2 => Change::NewBolt {
            bolt: fresh.bolt(),
            repository,
            name: format!("{}-bolt", fresh.name(seed.d)),
            goal: String::new(),
        },
        3 => Change::RenameUnit {
            unit,
            name: fresh.name(seed.d),
        },
        4 => Change::RenameBolt {
            bolt: bolt.unwrap_or_else(|| "b".repeat(32)),
            name: format!("{}-bolt", fresh.name(seed.d)),
        },
        5 if seed.d >= 0xe0 => Change::Milestones {
            milestones: offered(standing, seed.b, fresh),
        },
        5 if seed.d >= 0xc0 => Change::NoWork {
            no_work: reasons(&proposal.repositories, seed.b),
        },
        5 => Change::Kind {
            unit,
            kind: "spike".to_owned(),
        },
        6 => Change::Points {
            unit,
            points: POINTS[usize::from(seed.d) % POINTS.len()],
        },
        7 => Change::Waits {
            unit,
            waits: pick(&units, seed.d)
                .map(|unit| wait_for(unit, seed.c))
                .into_iter()
                .collect(),
        },
        8 => Change::Drop { unit },
        _ => Change::Add {
            unit: NewUnit {
                id: fresh.unit(),
                repository,
                bolt,
                name: fresh.name(seed.b),
                kind: "change".to_owned(),
                words: String::new(),
                points: POINTS[usize::from(seed.b) % POINTS.len()],
                claims: vec![CLAIM.to_owned()],
                waits: pick(&units, seed.d)
                    .map(|unit| wait_for(unit, seed.c))
                    .into_iter()
                    .collect(),
            },
        },
    };
    let number = proposal.last_change() + if seed.a.is_multiple_of(16) { 2 } else { 1 };
    Act::Change(ChangeProposal {
        // Its event says it, by its signature.
        by_member: false,
        proposal: proposal.proposal.clone(),
        proposal_hash: hash_by(standing, seed, &proposal.proposal),
        number,
        change,
    })
}

/// An answer to a waiting proposal: mostly a yes that names the units
/// that the proposal adds, changes or moves at the change it read.
fn answer(standing: &Standing, seed: &Seed) -> Act {
    let waiting: Vec<&Proposal> = standing
        .proposals
        .iter()
        .filter(|proposal| proposal.waits())
        .collect();
    let Some(proposal) = pick(&waiting, seed.a) else {
        return Act::Answer(AnswerProposal {
            proposal: "e".repeat(32),
            proposal_hash: no_hash(),
            answer: Answer::Approved,
            changes: 0,
            units: Vec::new(),
        });
    };
    let last = proposal.last_change();
    let changes = if seed.c.is_multiple_of(8) {
        last.saturating_sub(1)
    } else {
        last
    };
    let (answer, units) = match seed.b % 4 {
        0 | 1 if seed.d.is_multiple_of(8) => (Answer::Approved, Vec::new()),
        0 | 1 => (
            Answer::Approved,
            standing
                .yes_units(&proposal.proposal, changes)
                .unwrap_or_default(),
        ),
        2 => (Answer::SentBack, Vec::new()),
        _ => (Answer::Dropped, Vec::new()),
    };
    Act::Answer(AnswerProposal {
        proposal: proposal.proposal.clone(),
        proposal_hash: hash_by(standing, seed, &proposal.proposal),
        answer,
        changes,
        units,
    })
}

/// A unit added to an open bolt, which may wait for a unit of that bolt,
/// and now and then of another repository than the bolt's.
fn add_unit(standing: &Standing, seed: &Seed, fresh: &mut Fresh) -> Act {
    let open = open_bolts(standing);
    let (bolt, mut repository) = pick(&open, seed.a).map_or_else(
        || ("b".repeat(32), REPOSITORIES[0].to_owned()),
        |bolt| (bolt.bolt.clone(), bolt.repository.clone()),
    );
    if seed.d.is_multiple_of(8) {
        repository = REPOSITORIES[usize::from(seed.d / 8) % 2].to_owned();
    }
    let beside: Vec<&Unit> = standing
        .plan
        .units
        .iter()
        .filter(|unit| unit.bolt.as_deref() == Some(bolt.as_str()))
        .collect();
    let waits = if seed.c & 1 == 1 {
        pick(&beside, seed.b)
            .map(|unit| Wait::merged(&unit.id))
            .into_iter()
            .collect()
    } else {
        Vec::new()
    };
    Act::AddUnit(AddUnit {
        bolt_hash: bolt_hash_by(standing, seed, &bolt),
        unit: NewUnit {
            id: fresh.unit(),
            repository,
            bolt: Some(bolt),
            name: fresh.name(seed.b),
            kind: "change".to_owned(),
            words: String::new(),
            points: POINTS[usize::from(seed.c) % POINTS.len()],
            claims: vec![CLAIM.to_owned()],
            waits,
        },
    })
}

/// The name of the bolt whose id is `id`, of the plan or of a proposal, as
/// its changes leave it, or `no-bolt`.
fn bolt_name(standing: &Standing, id: &str) -> String {
    if let Some(bolt) = standing.plan.bolt(id) {
        return bolt.name.clone();
    }
    standing
        .proposals
        .iter()
        .find_map(|proposal| {
            View::waiting(proposal, &standing.plan, proposal.last_change())
                .bolts
                .into_iter()
                .find(|bolt| bolt.bolt == id)
                .map(|bolt| bolt.name)
        })
        .unwrap_or_else(|| "no-bolt".to_owned())
}

/// The arguments that `act` reads, as JSON.
fn read_args(act: &impl Serialize) -> Value {
    serde_json::to_value(act).expect("an act writes as JSON")
}

/// The fields that the form `rollway-act/1` adds to `act`, an act that a
/// member signs or could, and none for any other.
fn form(act: &Act, seed: &Seed, fresh: &Fresh, by_member: bool) -> Map<String, Value> {
    let name = match act {
        Act::Change(_) => "ProposalChanged",
        Act::Answer(_) => "ProposalAnswered",
        Act::AnswerPart(_) => "ProposalPartAnswered",
        Act::Remove(_) => "WorkRemoved",
        Act::MoveBolt(_) => "BoltMoved",
        Act::SetWaits(_) => "UnitWaitsSet",
        Act::AddUnit(_) => "UnitAdded",
        Act::AnswerElaboration(_) => "ElaborationAnswered",
        Act::Approve(_) => "BoltApproved",
        Act::ChangeMilestones(_) => "MilestonesChanged",
        Act::EndTarget(_) => "MilestoneTargetEnded",
        _ => return Map::new(),
    };
    let signed = by_member || !matches!(act, Act::Change(_) | Act::MoveBolt(_));
    let read = json!({"number": read_up_to(seed, fresh), "head": no_hash()});
    let last = (signed && fresh.events > 0).then(no_hash);
    let fields = [
        ("format", json!(FORMAT)),
        ("act", json!(name)),
        ("drive", json!(DRIVE)),
        ("read_up_to", read),
        ("signers_last_act", json!(last)),
    ];
    let named = fields.map(|(field, value)| (field.to_owned(), value));
    named.into_iter().collect()
}

/// `act` as the store's log holds its event: its name, by its generated
/// type, and the arguments that the rules read with every other argument
/// that the event requires. The `seed`'s `d` picks whether a member or an
/// agent made an act that either makes.
fn logged(standing: &Standing, act: &Act, seed: &Seed, fresh: &Fresh) -> Event {
    let at = format!(
        "2026-12-10T{:02}:{:02}:00Z",
        fresh.events / 60 % 24,
        fresh.events % 60
    );
    let revision = format!("{:040x}", fresh.events + 1);
    let by_member = seed.d.is_multiple_of(2);
    let (place, signature) = if by_member {
        (Value::Null, json!(SIGNATURE))
    } else {
        (json!(PLACE), Value::Null)
    };
    let (name, mut args, more) = match act {
        Act::Propose(propose) => (
            v1::ProposalMade::NAME,
            read_args(propose),
            json!({
                "place": place,
                "reasons": if by_member {
                    json!([{"why": "asked", "link": null}])
                } else {
                    json!([{"why": "not-holding", "link": CLAIM}, {"why": "signal", "link": "a signal"}])
                },
                "at": at,
            }),
        ),
        Act::Change(change) => (
            v1::ProposalChanged::NAME,
            read_args(change),
            json!({"place": place, "signature": signature, "at": at}),
        ),
        Act::Answer(answer) => (
            v1::ProposalAnswered::NAME,
            read_args(answer),
            json!({"notes": "", "signature": SIGNATURE, "at": at}),
        ),
        Act::Withdraw(withdraw) => (
            v1::ProposalWithdrawn::NAME,
            read_args(withdraw),
            json!({"place": place, "at": at}),
        ),
        Act::AddUnit(add) => (
            v1::UnitAdded::NAME,
            read_args(add),
            json!({"signature": SIGNATURE, "at": at}),
        ),
        Act::SetWaits(set) => (
            v1::UnitWaitsSet::NAME,
            read_args(set),
            json!({"signature": SIGNATURE, "at": at}),
        ),
        Act::MoveBolt(moved) => (
            v1::BoltMoved::NAME,
            read_args(moved),
            json!({"place": place, "signature": signature, "at": at}),
        ),
        Act::ChangeMilestones(change) => (
            v1::MilestonesChanged::NAME,
            read_args(change),
            json!({"signature": SIGNATURE, "at": at}),
        ),
        Act::EndTarget(end) => (
            v1::MilestoneTargetEnded::NAME,
            read_args(end),
            json!({"words": "", "signature": SIGNATURE, "at": at}),
        ),
        Act::ReachMilestone(reach) => (
            v1::MilestoneReached::NAME,
            read_args(reach),
            json!({"at": at}),
        ),
        Act::CloseBolt(on) => {
            let name = standing
                .plan
                .bolt(&on.bolt)
                .map_or("no-bolt", |bolt| bolt.name.as_str());
            (
                v1::BoltClosed::NAME,
                read_args(on),
                json!({"branch": format!("bolt/{name}"), "revision": revision, "at": at}),
            )
        }
        Act::StartUnit(on) => (
            v1::UnitStarted::NAME,
            read_args(on),
            json!({"place": PLACE, "branch": format!("unit/{}", on.unit), "at": at}),
        ),
        Act::StartTry(start) => (
            v1::WorkAttemptStarted::NAME,
            read_args(start),
            json!({"at": at}),
        ),
        Act::MergeUnit(on) => (
            v1::UnitMerged::NAME,
            read_args(on),
            json!({"branch": format!("unit/{}", on.unit), "revision": revision, "at": at}),
        ),
        Act::FinishTry(end) => {
            let landed = end.outcome == Outcome::Landed;
            (
                v1::WorkAttemptFinished::NAME,
                read_args(end),
                json!({
                    "branch": landed.then(|| format!("unit/{}", end.work.id)),
                    "revision": landed.then_some(revision),
                    "seq": fresh.events + 1,
                    "at": at,
                }),
            )
        }
        Act::Retry(retry) => (
            v1::WorkRetryRequested::NAME,
            read_args(retry),
            json!({"at": at}),
        ),
        Act::Remove(remove) => (
            v1::WorkRemoved::NAME,
            read_args(remove),
            json!({"signature": SIGNATURE, "at": at}),
        ),
        Act::ProposeElaboration(propose) => (
            v1::ElaborationProposed::NAME,
            read_args(propose),
            json!({"place": place, "at": at}),
        ),
        Act::AnswerElaboration(answer) => (
            v1::ElaborationAnswered::NAME,
            read_args(answer),
            json!({"notes": "", "signature": SIGNATURE, "at": at}),
        ),
        Act::StartElaboration(start) => (
            v1::ElaborationStarted::NAME,
            read_args(start),
            json!({"place": PLACE, "at": at}),
        ),
        Act::EndElaboration(end) => (
            v1::ElaborationEnded::NAME,
            read_args(end),
            json!({"at": at}),
        ),
        Act::RenameElaboration(rename) => (
            v1::ElaborationRenamed::NAME,
            read_args(rename),
            json!({"by": MEMBER, "at": at}),
        ),
        Act::JoinIntent(of) => (v1::IntentJoined::NAME, read_args(of), json!({"at": at})),
        Act::LeaveIntent(of) => (v1::IntentLeft::NAME, read_args(of), json!({"at": at})),
        Act::ReadSignals(read) => (
            v1::ElaborationSignalsRead::NAME,
            read_args(read),
            json!({"by": MEMBER, "at": at}),
        ),
        Act::OwnIntent(own) => (
            v1::IntentOwnerSet::NAME,
            read_args(own),
            json!({"by": MEMBER, "at": at}),
        ),
        Act::SetPolicy(set) => (
            v1::BoltPolicySet::NAME,
            read_args(set),
            json!({"by": if by_member { MEMBER } else { PLACE }, "at": at}),
        ),
        Act::Approve(approve) => (
            v1::BoltApproved::NAME,
            read_args(approve),
            json!({"signature": SIGNATURE, "at": at}),
        ),
        Act::OwnBolt(own) => (
            v1::BoltOwnerSet::NAME,
            read_args(own),
            json!({"branch": format!("bolt/{}", bolt_name(standing, &own.bolt)), "at": at}),
        ),
        Act::SetParts(set) => (
            v1::ProposalPartsSet::NAME,
            read_args(set),
            json!({"at": at}),
        ),
        Act::AnswerPart(answer) => (
            v1::ProposalPartAnswered::NAME,
            read_args(answer),
            json!({"notes": "", "signature": SIGNATURE, "at": at}),
        ),
        Act::UnownBolt(unown) => (
            v1::BoltOwnerRemoved::NAME,
            read_args(unown),
            json!({
                "branch": format!("bolt/{}", bolt_name(standing, &unown.bolt)),
                "entry": ENTRY,
                "units": [],
                "at": at,
            }),
        ),
    };
    if let (Value::Object(args), Value::Object(more)) = (&mut args, more) {
        args.extend(more);
        if matches!(
            act,
            Act::StartUnit(_) | Act::MergeUnit(_) | Act::StartElaboration(_)
        ) {
            args.insert("seq".to_owned(), json!(fresh.events + 1));
        }
        args.extend(form(act, seed, fresh, by_member));
    }
    Event {
        name: name.to_owned(),
        args,
    }
}

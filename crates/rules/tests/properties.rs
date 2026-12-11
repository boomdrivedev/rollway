//! The rules' properties, each over every standing that a sequence of
//! acts makes from an empty plan (a-rule-over-every-input-is-one-property-test):
//! a refused act names a rule and changes nothing, the plan keeps its shape
//! after each taken act, and a refused move's or drop's offer, made in
//! order, is taken with the refused change after it. A strategy draws
//! numbers, and each number picks an act against the standing as it stands,
//! over a few repositories, bolts and units, so that most acts are taken.
//! An example test beside each property shows a reader what it holds.

use proptest::prelude::*;
use rollway_rules::act::{
    AddUnit, Answer, AnswerProposal, ChangeProposal, MoveBolt, OnBolt, OnUnit, Propose,
};
use rollway_rules::{
    judge, Act, Bolt, Change, Does, NewUnit, Proposal, ProposedBolt, ProposedUnit, Refusal, Rule,
    Standing, Unit, UnitState,
};

const REPOSITORIES: [&str; 2] = ["boomdrivedev/rollway", "boomdrivedev/boom"];
const NAMES: [&str; 4] = ["judge", "keep", "draw", "sign"];
/// The points that a drawn unit takes: each on the scale but 4.
const POINTS: [u32; 6] = [1, 2, 3, 5, 8, 4];
/// The points that a proposal's unit takes, each on the scale.
const ON_SCALE: [u32; 5] = [1, 2, 3, 5, 8];
const CLAIM: &str = "rollways-rules-judge-each-act-against-the-plan-as-it-stands@0123456789ab";

/// The numbers that pick one act.
#[derive(Clone, Debug)]
struct Seed {
    kind: u8,
    a: u8,
    b: u8,
    c: u8,
    d: u8,
}

/// Sequences of up to 48 acts.
fn seeds() -> impl Strategy<Value = Vec<Seed>> {
    prop::collection::vec(
        any::<(u8, u8, u8, u8, u8)>().prop_map(|(kind, a, b, c, d)| Seed { kind, a, b, c, d }),
        1..48,
    )
}

/// The ids not yet given, for the acts that make a proposal, a bolt or a
/// unit.
#[derive(Default)]
struct Fresh {
    proposals: u32,
    bolts: u32,
    units: u32,
}

impl Fresh {
    fn proposal(&mut self) -> String {
        self.proposals += 1;
        format!("e{:031x}", self.proposals)
    }

    fn bolt(&mut self) -> String {
        self.bolts += 1;
        format!("b{:031x}", self.bolts)
    }

    fn unit(&mut self) -> String {
        self.units += 1;
        format!("a{:031x}", self.units)
    }

    /// A name that another unit or bolt takes now and then.
    fn name(&self, at: u8) -> String {
        format!(
            "{}-{}",
            NAMES[usize::from(at) % NAMES.len()],
            self.units % 3
        )
    }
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
    let kind = match seed.kind % 12 {
        2..=4 if !waiting => 0,
        5..=8 if open.is_empty() && waiting => 4,
        5..=8 if open.is_empty() => 0,
        9..=11 if !queued && !started && waiting => 4,
        9..=11 if !queued && !started => 0,
        10 | 11 if !started => 9,
        9 if !queued => 10,
        kind => kind,
    };
    match kind {
        0 | 1 => propose(standing, seed, fresh),
        2 | 3 => change(standing, seed, fresh),
        4 => answer(standing, seed),
        5 => add_unit(standing, seed, fresh),
        6 => Act::MoveBolt(MoveBolt {
            bolt: bolt_id(seed.a),
            after: (!seed.c.is_multiple_of(3)).then(|| bolt_id(seed.b)),
        }),
        7 if seed.b.is_multiple_of(2) => Act::HoldBolt(OnBolt {
            bolt: bolt_id(seed.a),
        }),
        7 => Act::ReleaseBolt(OnBolt {
            bolt: bolt_id(seed.a),
        }),
        8 => Act::CloseBolt(OnBolt {
            bolt: bolt_id(seed.a),
        }),
        9 => Act::StartUnit(OnUnit {
            unit: unit_id(UnitState::Queued, seed.a),
        }),
        10 => Act::MergeUnit(OnUnit {
            unit: unit_id(UnitState::Started, seed.a),
        }),
        _ => Act::DropUnit(OnUnit {
            unit: unit_id(UnitState::Started, seed.a),
        }),
    }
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
                before.clone().into_iter().collect()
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
        repositories,
        bolts,
        units,
    })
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
            proposal: "e".repeat(32),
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
            waits: pick(&units, seed.d).cloned().into_iter().collect(),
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
                waits: pick(&units, seed.d).cloned().into_iter().collect(),
            },
        },
    };
    let number = proposal.last_change() + if seed.a.is_multiple_of(16) { 2 } else { 1 };
    Act::Change(ChangeProposal {
        proposal: proposal.proposal.clone(),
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
            answer: Answer::Approved,
            changes: 0,
            units: Vec::new(),
        });
    };
    let last = proposal.last_change();
    let changes = if seed.c.is_multiple_of(3) {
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
            .map(|unit| unit.id.clone())
            .into_iter()
            .collect()
    } else {
        Vec::new()
    };
    Act::AddUnit(AddUnit {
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

/// Why `standing`'s plan is out of shape, if it is: a unit in a bolt of
/// another repository, a unit that waits for itself, a queued unit that
/// waits for a unit that is neither in its bolt nor merged, an open bolt
/// that is not once in its repository's line or a closed bolt in one, or a
/// repository in two waiting proposals.
fn out_of_shape(standing: &Standing) -> Option<String> {
    let plan = &standing.plan;
    for unit in &plan.units {
        if let Some(bolt) = &unit.bolt {
            match plan.bolt(bolt) {
                None => return Some(format!("unit {} is in no bolt {bolt}", unit.id)),
                Some(held) if held.repository != unit.repository => {
                    return Some(format!(
                        "unit {} is in a bolt of another repository",
                        unit.id
                    ));
                }
                Some(_) => {}
            }
        }
        if reaches(standing, &unit.id, &unit.id, &mut Vec::new()) {
            return Some(format!("unit {} waits for itself", unit.id));
        }
        if unit.state == UnitState::Queued {
            for wait in &unit.waits {
                let beside = plan.unit(wait).is_some_and(|waited| {
                    waited.state == UnitState::Merged
                        || (waited.bolt == unit.bolt && waited.repository == unit.repository)
                });
                if !beside {
                    return Some(format!("unit {} waits across bolts for {wait}", unit.id));
                }
            }
        }
    }
    for bolt in &plan.bolts {
        let places = plan
            .lines
            .values()
            .flatten()
            .filter(|id| **id == bolt.bolt)
            .count();
        let in_own = plan
            .lines
            .get(&bolt.repository)
            .is_some_and(|line| line.contains(&bolt.bolt));
        let holds = if bolt.is_open() {
            places == 1 && in_own
        } else {
            places == 0
        };
        if !holds {
            return Some(format!(
                "bolt {} stands {places} times in the lines",
                bolt.bolt
            ));
        }
    }
    for line in plan.lines.values() {
        for id in line {
            if plan.bolt(id).is_none() {
                return Some(format!("the line holds no bolt {id}"));
            }
        }
    }
    for repository in REPOSITORIES {
        let waiting = standing
            .proposals
            .iter()
            .filter(|proposal| proposal.waits() && proposal.covers(repository))
            .count();
        if waiting > 1 {
            return Some(format!("{repository} is in {waiting} waiting proposals"));
        }
    }
    None
}

/// Whether `target` is reached from the units that `from` waits for.
fn reaches(standing: &Standing, from: &str, target: &str, seen: &mut Vec<String>) -> bool {
    let Some(unit) = standing.plan.unit(from) else {
        return false;
    };
    for wait in &unit.waits {
        if wait == target {
            return true;
        }
        if !seen.contains(wait) {
            seen.push(wait.clone());
            if reaches(standing, wait, target, seen) {
                return true;
            }
        }
    }
    false
}

/// What the judge gave for one act.
type Judged = Result<(), Refusal>;

/// Judges each act that `seeds` pick from an empty plan, and calls `each`
/// with the standing before the act, the act, what the judge gave, and the
/// standing after it.
fn drive(seeds: &[Seed], mut each: impl FnMut(&Standing, &Act, &Judged, &Standing)) {
    let mut standing = Standing::default();
    let mut fresh = Fresh::default();
    for seed in seeds {
        let act = act(&standing, seed, &mut fresh);
        let before = standing.clone();
        let judged = judge(&mut standing, &act);
        each(&before, &act, &judged, &standing);
    }
}

/// That the offer of `refusal` of `act`, made in order against `standing`,
/// is taken, and `act` after it.
fn offer_is_taken(standing: &Standing, act: &Act, refusal: &Refusal) -> Result<(), String> {
    let Act::Change(change) = act else {
        return Ok(());
    };
    if refusal.offer.is_empty() {
        return Ok(());
    }
    let mut trial = standing.clone();
    let mut number = change.number;
    for offered in &refusal.offer {
        let made = Act::Change(ChangeProposal {
            proposal: change.proposal.clone(),
            number,
            change: offered.clone(),
        });
        judge(&mut trial, &made)
            .map_err(|refused| format!("{offered:?} is refused: {refused:?}"))?;
        number += 1;
    }
    let again = Act::Change(ChangeProposal {
        number,
        ..change.clone()
    });
    judge(&mut trial, &again)
        .map_err(|refused| format!("the change after the offer is refused: {refused:?}"))
}

proptest! {
    /// A refused act names a rule of the rules' list, and the standing is
    /// equal to the standing before it.
    #[test]
    fn a_refused_act_changes_nothing(seeds in seeds()) {
        drive(&seeds, |before, _, judged, after| {
            if let Err(refusal) = judged {
                assert!(Rule::ALL.contains(&refusal.rule));
                assert_eq!(before, after);
            }
        });
    }

    /// After each act that the rules take, the plan and its proposals keep
    /// their shape.
    #[test]
    fn the_plan_keeps_its_shape(seeds in seeds()) {
        drive(&seeds, |_, act, judged, after| {
            if judged.is_ok() {
                if let Some(why) = out_of_shape(after) {
                    panic!("{act:?} leaves the plan out of shape: {why}");
                }
            }
        });
    }

    /// A refused move's or drop's offer, made in order, is taken, and the
    /// refused change after it.
    #[test]
    fn an_offer_made_in_order_is_taken(seeds in seeds()) {
        drive(&seeds, |before, act, judged, _| {
            if let Err(refusal) = judged {
                if let Err(why) = offer_is_taken(before, act, refusal) {
                    panic!("the offer of {act:?} is not taken: {why}");
                }
            }
        });
    }
}

/// A plan of one bolt of the first repository with two units, the second
/// of which waits for the first, made by a proposal and its yes, and the
/// ids of the two units.
fn two_units_in_a_bolt() -> (Standing, Vec<String>) {
    let mut fresh = Fresh::default();
    let seed = Seed {
        kind: 0,
        a: 0,
        b: 0,
        c: 1,
        d: 0b10,
    };
    let mut standing = Standing::default();
    let propose = propose(&standing, &seed, &mut fresh);
    judge(&mut standing, &propose).unwrap();
    let proposal = standing.proposals[0].proposal.clone();
    let units = standing.yes_units(&proposal, 0).unwrap();
    let yes = Act::Answer(AnswerProposal {
        proposal,
        answer: Answer::Approved,
        changes: 0,
        units: units.clone(),
    });
    judge(&mut standing, &yes).unwrap();
    (standing, units.into_iter().map(|unit| unit.unit).collect())
}

/// A hold of a held bolt is refused under its rule, and leaves the
/// standing as it was.
#[test]
fn a_hold_of_a_held_bolt_changes_nothing() {
    let (mut standing, _) = two_units_in_a_bolt();
    let hold = Act::HoldBolt(OnBolt {
        bolt: standing.plan.bolts[0].bolt.clone(),
    });
    judge(&mut standing, &hold).unwrap();
    let before = standing.clone();
    let refusal = judge(&mut standing, &hold).unwrap_err();
    assert_eq!(refusal.rule, Rule::BoltHeld);
    assert_eq!(standing, before);
}

/// A bolt's units started and merged in the order of their waits, and the
/// bolt closed, keep the plan in shape after each act.
#[test]
fn a_bolt_worked_and_closed_keeps_its_shape() {
    let (mut standing, units) = two_units_in_a_bolt();
    let bolt = standing.plan.bolts[0].bolt.clone();
    for unit in &units {
        for act in [
            Act::StartUnit(OnUnit { unit: unit.clone() }),
            Act::MergeUnit(OnUnit { unit: unit.clone() }),
        ] {
            judge(&mut standing, &act).unwrap();
            assert_eq!(out_of_shape(&standing), None);
        }
    }
    judge(&mut standing, &Act::CloseBolt(OnBolt { bolt })).unwrap();
    assert_eq!(out_of_shape(&standing), None);
    assert!(standing.plan.lines.is_empty());
}

/// A move of a unit away from the unit that it waits for is refused, and
/// offers to move that unit first; made in order, the offer and then the
/// move are taken.
#[test]
fn a_move_that_leaves_a_wait_behind_offers_its_wait() {
    let (mut standing, units) = two_units_in_a_bolt();
    let mut fresh = Fresh {
        proposals: 1,
        bolts: 1,
        units: 2,
    };
    let propose = Act::Propose(Propose {
        proposal: fresh.proposal(),
        repositories: vec![REPOSITORIES[0].to_owned()],
        bolts: vec![ProposedBolt {
            bolt: fresh.bolt(),
            repository: REPOSITORIES[0].to_owned(),
            name: "sign-bolt".to_owned(),
            goal: String::new(),
            new: true,
        }],
        units: Vec::new(),
    });
    judge(&mut standing, &propose).unwrap();
    let proposal = standing.proposals[1].clone();
    let target = proposal.bolts[0].bolt.clone();
    let moved = Act::Change(ChangeProposal {
        proposal: proposal.proposal.clone(),
        number: 1,
        change: Change::Move {
            unit: units[1].clone(),
            bolt: Some(target.clone()),
        },
    });
    let refusal = judge(&mut standing, &moved).unwrap_err();
    assert_eq!(refusal.rule, Rule::WaitAcrossBolts);
    assert_eq!(
        refusal.offer,
        vec![Change::Move {
            unit: units[0].clone(),
            bolt: Some(target),
        }]
    );
    assert_eq!(offer_is_taken(&standing, &moved, &refusal), Ok(()));
}

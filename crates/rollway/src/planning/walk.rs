//! The walk: from a brief and the plan as the drive's store holds it, one
//! short question for each thing touched, the next elaborations that are
//! due, the claims left unplanned and the units in flight. Code decides all
//! that code can, and a question gives one small model what it needs and
//! no more (code-finds-a-cheap-model-answers-and-a-larger-model-takes-what-clashes).
//!
//! A claim is planned as its intents' states steer it
//! (an-intents-state-steers-what-planning-plans). A planned claim that a
//! unit already makes hold at the brief's version asks nothing; a queued
//! unit that names it at another version asks what becomes of the unit,
//! and a started one is listed in flight
//! (a-changed-claim-reaches-work-in-flight-as-an-amendment); any other
//! asks which unit makes it hold, and in which bolt.

use std::collections::BTreeSet;

use rollway_rules::{Does, Standing, Unit, UnitState};
use serde::{Deserialize, Serialize};

use super::brief::{Brief, Claim, IntentState};

/// What the walk gives, which `questions.json` holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Questions {
    /// The drive whose plan the walk read.
    pub drive: String,
    /// How many events of the store's log the walk read.
    pub point: u64,
    /// Each question, numbered from 1 in the order of the brief's
    /// repositories and claims.
    pub questions: Vec<Question>,
    /// The next elaborations that are due.
    pub elaborations: Vec<DueElaboration>,
    /// The claims that are not planned, with why.
    pub unplanned: Vec<Unplanned>,
    /// The started units that name a claim of the brief at another version.
    pub in_flight: Vec<InFlight>,
}

/// One short question for a small model.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    pub question: u32,
    pub repository: String,
    pub ask: Ask,
    /// The claim by the brief's version.
    pub claim: String,
    /// The claim's words.
    pub statement: String,
    /// For `version`, the queued unit whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<WholeUnit>,
    /// For `version`, the version of the claim that the unit names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub names: Option<String>,
    /// The repository's open bolts, in its line's order.
    pub bolts: Vec<BoltLine>,
    /// The repository's queued and started units, by name.
    pub units: Vec<UnitLine>,
    /// The kinds that a unit may name.
    pub kinds: Vec<String>,
}

/// What a question asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Ask {
    /// Which unit makes the claim hold, and in which bolt.
    Place,
    /// Whether to keep, amend, split or cancel a queued unit that names the
    /// claim at another version.
    Version,
}

/// An open bolt, as its name and goal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoltLine {
    pub name: String,
    pub goal: String,
}

/// A unit in work, on one line: its name, its bolt by name or none for a
/// chore, its kind and its claims.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnitLine {
    pub name: String,
    pub bolt: Option<String>,
    pub kind: String,
    pub claims: Vec<String>,
}

/// A queued unit whole, its bolt and its waits by name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WholeUnit {
    pub name: String,
    pub bolt: Option<String>,
    pub kind: String,
    pub words: String,
    pub points: u32,
    pub claims: Vec<String>,
    pub waits: Vec<String>,
}

/// An intent whose next elaboration is due, by its version, with the kind
/// that runs it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DueElaboration {
    pub intent: String,
    pub kind: String,
}

/// A claim that the walk leaves unplanned.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unplanned {
    pub repository: String,
    pub claim: String,
    pub why: String,
}

/// A started unit that names a claim of the brief at another version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InFlight {
    pub repository: String,
    /// The unit, by name.
    pub unit: String,
    /// The claim at the version that the unit names.
    pub names: String,
    /// The claim at the brief's version.
    pub claim: String,
}

/// The name of a claim or an intent that Boom cites, without its version.
pub fn record_name(cited: &str) -> &str {
    cited.rsplit_once('@').map_or(cited, |(name, _)| name)
}

/// Walks `brief` over `standing`, the plan that the store held after
/// `point` events.
pub fn walk(brief: &Brief, standing: &Standing, point: u64) -> Questions {
    let mut walked = Questions {
        drive: brief.drive.clone(),
        point,
        questions: Vec::new(),
        elaborations: Vec::new(),
        unplanned: Vec::new(),
        in_flight: Vec::new(),
    };
    for repository in &brief.repositories {
        let name = repository.repository.as_str();
        let waits = standing
            .proposals
            .iter()
            .find(|proposal| proposal.waits() && proposal.covers(name));
        let in_work: Vec<&Unit> = {
            let mut units: Vec<&Unit> = standing
                .plan
                .units
                .iter()
                .filter(|unit| unit.repository == name && unit.in_work())
                .collect();
            units.sort_by(|a, b| a.name.cmp(&b.name));
            units
        };
        let bolt_name = |id: &Option<String>| {
            id.as_ref().map(|id| {
                standing
                    .plan
                    .bolt(id)
                    .map_or_else(|| id.clone(), |bolt| bolt.name.clone())
            })
        };
        let bolts: Vec<BoltLine> = standing
            .plan
            .lines
            .get(name)
            .into_iter()
            .flatten()
            .filter_map(|id| standing.plan.bolt(id))
            .map(|bolt| BoltLine {
                name: bolt.name.clone(),
                goal: bolt.goal.clone(),
            })
            .collect();
        let units: Vec<UnitLine> = in_work
            .iter()
            .map(|unit| UnitLine {
                name: unit.name.clone(),
                bolt: bolt_name(&unit.bolt),
                kind: unit.kind.clone(),
                claims: unit.claims.clone(),
            })
            .collect();
        // The claims that a waiting proposal's units add or change, as its
        // changes leave it.
        let proposed: BTreeSet<String> = waits
            .and_then(|proposal| standing.proposed(&proposal.proposal, proposal.last_change()))
            .map(|proposed| {
                proposed
                    .units
                    .into_iter()
                    .filter(|unit| matches!(unit.does, Does::Add | Does::Change))
                    .flat_map(|unit| unit.claims)
                    .collect()
            })
            .unwrap_or_default();
        let mut asked_of: BTreeSet<&str> = BTreeSet::new();

        for claim in &repository.claims {
            if let Some(why) = unplanned(claim) {
                walked.unplanned.push(Unplanned {
                    repository: name.to_owned(),
                    claim: claim.claim.clone(),
                    why: why.to_owned(),
                });
                continue;
            }
            let covered = proposed.contains(&claim.claim)
                || in_work
                    .iter()
                    .any(|unit| unit.claims.contains(&claim.claim));
            if covered {
                continue;
            }
            let claim_name = record_name(&claim.claim);
            let other_version = |unit: &Unit| {
                unit.claims
                    .iter()
                    .find(|cited| record_name(cited) == claim_name && **cited != claim.claim)
                    .cloned()
            };
            let mut elsewhere = false;
            for unit in &in_work {
                let Some(names) = other_version(unit) else {
                    continue;
                };
                elsewhere = true;
                if unit.state == UnitState::Started {
                    walked.in_flight.push(InFlight {
                        repository: name.to_owned(),
                        unit: unit.name.clone(),
                        names,
                        claim: claim.claim.clone(),
                    });
                } else if waits.is_none() && asked_of.insert(unit.id.as_str()) {
                    let number = next(&walked);
                    walked.questions.push(Question {
                        question: number,
                        repository: name.to_owned(),
                        ask: Ask::Version,
                        claim: claim.claim.clone(),
                        statement: claim.statement.clone(),
                        unit: Some(WholeUnit {
                            name: unit.name.clone(),
                            bolt: bolt_name(&unit.bolt),
                            kind: unit.kind.clone(),
                            words: unit.words.clone(),
                            points: unit.points,
                            claims: unit.claims.clone(),
                            waits: unit
                                .waits
                                .iter()
                                .map(|wait| {
                                    standing
                                        .plan
                                        .unit(wait)
                                        .map_or_else(|| wait.clone(), |waited| waited.name.clone())
                                })
                                .collect(),
                        }),
                        names: Some(names),
                        bolts: bolts.clone(),
                        units: units.clone(),
                        kinds: brief.kinds.clone(),
                    });
                }
            }
            if elsewhere {
                continue;
            }
            let number = next(&walked);
            walked.questions.push(Question {
                question: number,
                repository: name.to_owned(),
                ask: Ask::Place,
                claim: claim.claim.clone(),
                statement: claim.statement.clone(),
                unit: None,
                names: None,
                bolts: bolts.clone(),
                units: units.clone(),
                kinds: brief.kinds.clone(),
            });
        }
    }

    // An intent in progress is due its next elaboration where none of it
    // waits, at any version
    // (rollway-holds-an-intents-next-elaboration-for-a-members-yes;
    // an-intent-has-versions-and-work-keeps-the-version-it-started-with).
    for intent in &brief.intents {
        if intent.state == IntentState::InProgress
            && standing.elaboration_waiting(&intent.intent).is_none()
        {
            walked.elaborations.push(DueElaboration {
                intent: intent.intent.clone(),
                kind: intent.kind.clone(),
            });
        }
    }
    walked
}

/// The number of the next question.
fn next(walked: &Questions) -> u32 {
    u32::try_from(walked.questions.len()).map_or(u32::MAX, |asked| asked + 1)
}

/// Why `claim` is not planned, or none where it is: it is planned where it
/// held before, names no intent, or has an intent in progress.
fn unplanned(claim: &Claim) -> Option<&'static str> {
    let in_progress = claim
        .intents
        .iter()
        .any(|intent| intent.state == IntentState::InProgress);
    if claim.held || claim.intents.is_empty() || in_progress {
        return None;
    }
    let ended = claim
        .intents
        .iter()
        .all(|intent| matches!(intent.state, IntentState::Done | IntentState::Canceled));
    Some(if ended {
        "its intents are all done or canceled"
    } else {
        "no intent of it is in progress"
    })
}

#[cfg(test)]
mod tests {
    use rollway_rules::{
        Bolt, BoltState, Elaboration, ElaborationState, Plan, Proposal, ProposalState, ProposedUnit,
    };

    use super::*;
    use crate::planning::brief::{ClaimIntent, DueIntent, Repository};

    const ROLLWAY: &str = "boomdrivedev/rollway";
    const SIGNS: &str = "members-sign-every-act@0c1d2e3f4a5b";
    const SIGNS_BEFORE: &str = "members-sign-every-act@0a0a0a0a0a0a";
    const TRUSTS: &str = "a-drive-trusts-its-acts@5e6f7a8b9c0d";

    fn id(n: u8) -> String {
        format!("{n:032x}")
    }

    /// A claim of the brief, by `claim`, with `held` and its intents.
    fn claim(claim: &str, held: bool, intents: &[IntentState]) -> Claim {
        Claim {
            claim: claim.to_owned(),
            statement: format!("The words of {}.", record_name(claim)),
            held,
            intents: intents
                .iter()
                .enumerate()
                .map(|(at, state)| ClaimIntent {
                    intent: format!("intent-{at}@5e6f7a8b9c0d"),
                    state: *state,
                    owner: None,
                })
                .collect(),
        }
    }

    /// A brief of `ROLLWAY` with `claims`, and `intents` due.
    fn brief(claims: Vec<Claim>, intents: Vec<DueIntent>) -> Brief {
        Brief {
            drive: "local".to_owned(),
            place: None,
            kinds: vec!["change".to_owned(), "chore".to_owned()],
            repositories: vec![Repository {
                repository: ROLLWAY.to_owned(),
                owner: None,
                reasons: Vec::new(),
                claims,
            }],
            intents,
        }
    }

    /// A plan of one open bolt of `ROLLWAY`, `a-member-signs`, with `units`.
    fn plan(units: Vec<Unit>) -> Standing {
        Standing {
            plan: Plan {
                bolts: vec![Bolt {
                    bolt: id(0xb1),
                    repository: ROLLWAY.to_owned(),
                    name: "a-member-signs".to_owned(),
                    goal: "A member signs each answer.".to_owned(),
                    state: BoltState::Open,
                    held: false,
                    policy: None,
                    approvals: Vec::new(),
                }],
                units,
                lines: [(ROLLWAY.to_owned(), vec![id(0xb1)])].into(),
            },
            ..Standing::default()
        }
    }

    /// A unit of `ROLLWAY` in the bolt `a-member-signs`.
    fn unit(n: u8, name: &str, claims: &[&str], state: UnitState) -> Unit {
        Unit {
            id: id(n),
            repository: ROLLWAY.to_owned(),
            bolt: Some(id(0xb1)),
            name: name.to_owned(),
            kind: "change".to_owned(),
            words: format!("The words of {name}."),
            points: 3,
            claims: claims.iter().map(|claim| (*claim).to_owned()).collect(),
            waits: Vec::new(),
            state,
        }
    }

    fn asked(walked: &Questions) -> Vec<(&str, Ask)> {
        walked
            .questions
            .iter()
            .map(|question| (question.claim.as_str(), question.ask))
            .collect()
    }

    /// A claim whose only intent is done waits unplanned; one whose only
    /// intent is done but that held before, one with no intent, and one
    /// whose intents are done and in progress are each asked of.
    #[test]
    fn claims_of_done_slipped_and_intentless_work() {
        use IntentState::{Done, InProgress};
        let claims = vec![
            claim("a-done-claim@000000000001", false, &[Done]),
            claim("a-slipped-claim@000000000002", true, &[Done]),
            claim("an-intentless-claim@000000000003", false, &[]),
            claim("a-claim-of-two@000000000004", false, &[Done, InProgress]),
        ];
        let walked = walk(&brief(claims, Vec::new()), &Standing::default(), 0);
        assert_eq!(
            asked(&walked),
            [
                ("a-slipped-claim@000000000002", Ask::Place),
                ("an-intentless-claim@000000000003", Ask::Place),
                ("a-claim-of-two@000000000004", Ask::Place),
            ]
        );
        let numbers: Vec<u32> = walked.questions.iter().map(|q| q.question).collect();
        assert_eq!(numbers, [1, 2, 3]);
        assert_eq!(
            walked.unplanned,
            [Unplanned {
                repository: ROLLWAY.to_owned(),
                claim: "a-done-claim@000000000001".to_owned(),
                why: "its intents are all done or canceled".to_owned(),
            }]
        );
    }

    /// A planned claim that a queued unit names at its version asks
    /// nothing, nor one that a waiting proposal's unit adds.
    #[test]
    fn a_claim_that_a_queued_unit_names() {
        let claims = vec![claim(SIGNS, false, &[])];
        let standing = plan(vec![unit(
            0xc1,
            "approve-signs",
            &[SIGNS],
            UnitState::Queued,
        )]);
        let walked = walk(&brief(claims.clone(), Vec::new()), &standing, 4);
        assert_eq!(walked.questions, []);
        assert_eq!(walked.point, 4);

        let mut waiting = Standing::default();
        let added = unit(0xc2, "sign-each-act", &[SIGNS], UnitState::Queued);
        waiting.proposals.push(Proposal {
            proposal: id(0xa1),
            repositories: vec![ROLLWAY.to_owned()],
            bolts: Vec::new(),
            units: vec![ProposedUnit {
                does: Does::Add,
                id: added.id,
                repository: added.repository,
                bolt: None,
                name: added.name,
                kind: added.kind,
                words: added.words,
                points: added.points,
                claims: added.claims,
                waits: Vec::new(),
            }],
            changes: Vec::new(),
            state: ProposalState::Waiting,
            parts: Vec::new(),
            answers: Vec::new(),
        });
        assert_eq!(walk(&brief(claims, Vec::new()), &waiting, 1).questions, []);
    }

    /// A planned claim that no unit names, in a repository of one open bolt
    /// with one queued unit: one question, which gives the claim, its
    /// words, the bolt's name and goal, the unit's line and the kinds.
    #[test]
    fn a_claim_with_no_unit() {
        let other = "members-sign-an-answer@1a2b3c4d5e6f";
        let standing = plan(vec![unit(
            0xc1,
            "approve-signs",
            &[other],
            UnitState::Queued,
        )]);
        let walked = walk(
            &brief(vec![claim(SIGNS, false, &[])], Vec::new()),
            &standing,
            0,
        );
        assert_eq!(
            walked.questions,
            [Question {
                question: 1,
                repository: ROLLWAY.to_owned(),
                ask: Ask::Place,
                claim: SIGNS.to_owned(),
                statement: "The words of members-sign-every-act.".to_owned(),
                unit: None,
                names: None,
                bolts: vec![BoltLine {
                    name: "a-member-signs".to_owned(),
                    goal: "A member signs each answer.".to_owned(),
                }],
                units: vec![UnitLine {
                    name: "approve-signs".to_owned(),
                    bolt: Some("a-member-signs".to_owned()),
                    kind: "change".to_owned(),
                    claims: vec![other.to_owned()],
                }],
                kinds: vec!["change".to_owned(), "chore".to_owned()],
            }]
        );
    }

    /// A queued unit and a started unit that each name an older version of
    /// a planned claim, in a repository that no proposal waits on: one
    /// question of the queued unit, which gives it whole with the version
    /// that it names, and the started unit in flight.
    #[test]
    fn a_queued_unit_and_a_started_unit_on_an_older_version() {
        let standing = plan(vec![
            unit(0xc1, "approve-signs", &[SIGNS_BEFORE], UnitState::Queued),
            unit(0xc2, "answer-signs", &[SIGNS_BEFORE], UnitState::Started),
        ]);
        let walked = walk(
            &brief(vec![claim(SIGNS, false, &[])], Vec::new()),
            &standing,
            0,
        );
        assert_eq!(asked(&walked), [(SIGNS, Ask::Version)]);
        let question = &walked.questions[0];
        assert_eq!(question.names.as_deref(), Some(SIGNS_BEFORE));
        assert_eq!(
            question.unit,
            Some(WholeUnit {
                name: "approve-signs".to_owned(),
                bolt: Some("a-member-signs".to_owned()),
                kind: "change".to_owned(),
                words: "The words of approve-signs.".to_owned(),
                points: 3,
                claims: vec![SIGNS_BEFORE.to_owned()],
                waits: Vec::new(),
            })
        );
        assert_eq!(
            walked.in_flight,
            [InFlight {
                repository: ROLLWAY.to_owned(),
                unit: "answer-signs".to_owned(),
                names: SIGNS_BEFORE.to_owned(),
                claim: SIGNS.to_owned(),
            }]
        );
    }

    /// Two intents in progress, the second with a next elaboration waiting
    /// at an older version: the walk gives a next elaboration for the first
    /// alone, with its kind.
    #[test]
    fn two_intents_one_with_an_elaboration_waiting() {
        let intents = vec![
            DueIntent {
                intent: TRUSTS.to_owned(),
                state: IntentState::InProgress,
                kind: "research".to_owned(),
            },
            DueIntent {
                intent: "members-sign-every-act@5e6f7a8b9c0d".to_owned(),
                state: IntentState::InProgress,
                kind: "elaboration".to_owned(),
            },
        ];
        let mut standing = Standing::default();
        standing.elaborations.push(Elaboration {
            elaboration: id(0xd1),
            intent: "members-sign-every-act@0a1b2c3d4e5f".to_owned(),
            kind: "elaboration".to_owned(),
            state: ElaborationState::Waiting,
        });
        let walked = walk(&brief(Vec::new(), intents), &standing, 0);
        assert_eq!(
            walked.elaborations,
            [DueElaboration {
                intent: TRUSTS.to_owned(),
                kind: "research".to_owned(),
            }]
        );
    }
}

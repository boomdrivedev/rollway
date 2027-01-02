//! The store's property: whatever sequence of acts is committed to a
//! store, each in turn and whether the rules take it or not, the plan, the
//! proposals with their parts and each part's newest answer, the next
//! elaborations and the bolts' owners that its tables give after each
//! event are those that the rules alone give over the same events in the
//! same order, passing over each that they refuse, and `passed_over` holds
//! the refused events, each with the store's client id and what its
//! arguments name
//! (rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order,
//! each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows,
//! a-rule-over-every-input-is-one-property-test). The sequences are the
//! rules' own generator's, elaborations' acts, bolts' policies and
//! approvals, the tries of units and bolts, owners' acts, parts sets, parts' answers and bolts
//! left with no owner among them.
//! Each commit passes weir's check of the schema, so a generated event that
//! the schema does not take fails the test. Each case opens a store, so
//! the property runs 32 cases. Example tests beside it show a reader the
//! property.

use std::sync::Arc;

use livestore_schema::Event as _;
use proptest::prelude::*;
use rollway_command::drive::local;
use rollway_command::events::{v1, Event};
use rollway_command::ledger::Ledger;
use rollway_command::sign::PublicKey;
use rollway_command::store::open::{self, Folders};
use rollway_command::store::query;
use rollway_command::store::tables::{self, PassedOver};
use rollway_rules::counted::{Checked, Holder, Place};
use rollway_rules::generate::{self, Seed};
use rollway_rules::{judge_at, Act, OwnerSource, PartAnswer, PartsSet, ProposalState, Standing};
use serde_json::Value;
use weir_resident::kit::{self, Kit, Setup};
use weir_resident::store::OpenStore;

/// A ledger that counts each act as it is given: the generator signs none,
/// and the property is of the acts that count.
struct Unsigned;

impl Ledger for Unsigned {
    fn named(&self) -> String {
        "none".to_owned()
    }

    fn holder(&self, _: &PublicKey) -> Result<Option<Holder>, String> {
        Ok(None)
    }

    fn checked(&self, _: &Standing, _: &str, _: &Value, _: &Place) -> Option<Checked> {
        None
    }
}

/// Rollway's store for the drive `local`, in the kit's data folder or state
/// folder, with a build of the test's own.
async fn opened(kit: &Kit) -> OpenStore {
    let folders = Folders {
        data: kit.data().to_path_buf(),
        state: kit.state().to_path_buf(),
    };
    open::open(
        &folders,
        open::Build::new("a-test", "a-test"),
        &local(),
        Arc::new(Unsigned),
        None,
        kit.tasks().tracker(),
        kit.tasks().token().child_token(),
    )
    .await
    .unwrap_or_else(|error| panic!("the store did not open: {error}"))
}

/// The text at `pointer` of `args`, or none where no pointer is given or
/// the argument there is no text.
fn text_at(args: &Value, pointer: Option<&str>) -> Option<String> {
    pointer
        .and_then(|pointer| args.pointer(pointer))
        .and_then(Value::as_str)
        .map(str::to_string)
}

/// The row of `passed_over` that the event numbered `number`, `name` with
/// `args`, refused under `rule` with `words`, gives in the store whose
/// client id is `client`: what its arguments name, read here by the
/// pointer of each argument that the event gives.
fn row(
    number: i64,
    name: &str,
    args: &Value,
    client: &str,
    rule: String,
    words: String,
) -> PassedOver {
    // Work is named as the bolt or the unit that its type says.
    let of_work = |kind: &str| (args["work"]["type"] == kind).then_some("/work/id");
    let (of_bolt, of_unit) = (of_work("bolt"), of_work("unit"));
    // The proposal, the bolt, the unit, the place, the member and the
    // signature that each event names.
    let [proposal, bolt, unit, place, member, signature] = match name {
        v1::ProposalMade::NAME | v1::ProposalWithdrawn::NAME => {
            [Some("/proposal"), None, None, Some("/place"), None, None]
        }
        v1::ProposalChanged::NAME => [
            Some("/proposal"),
            None,
            None,
            Some("/place"),
            None,
            Some("/signature"),
        ],
        v1::ProposalAnswered::NAME | v1::ProposalPartAnswered::NAME => [
            Some("/proposal"),
            None,
            None,
            None,
            None,
            Some("/signature"),
        ],
        v1::UnitAdded::NAME => [
            None,
            Some("/unit/bolt"),
            Some("/unit/id"),
            None,
            None,
            Some("/signature"),
        ],
        v1::BoltMoved::NAME => [
            None,
            Some("/bolt"),
            None,
            Some("/place"),
            None,
            Some("/signature"),
        ],
        v1::BoltPolicySet::NAME => [None, Some("/bolt"), None, None, Some("/by"), None],
        v1::BoltClosed::NAME | v1::BoltOwnerSet::NAME | v1::BoltOwnerRemoved::NAME => {
            [None, Some("/bolt"), None, None, None, None]
        }
        v1::UnitStarted::NAME => [None, None, Some("/unit"), Some("/place"), None, None],
        v1::UnitWaitsSet::NAME => [None, None, Some("/unit"), None, None, Some("/signature")],
        v1::UnitMerged::NAME => [None, None, Some("/unit"), None, None, None],
        v1::ProposalPartsSet::NAME => [Some("/proposal"), None, None, None, None, None],
        v1::WorkAttemptStarted::NAME | v1::WorkAttemptFinished::NAME => {
            [None, of_bolt, of_unit, None, None, None]
        }
        v1::WorkRetryRequested::NAME => [
            None,
            of_bolt,
            of_unit,
            Some("/place"),
            Some("/member"),
            None,
        ],
        v1::WorkRemoved::NAME => [None, of_bolt, of_unit, None, None, Some("/signature")],
        v1::BoltApproved::NAME => [
            None,
            Some("/bolt"),
            None,
            None,
            Some("/approver"),
            Some("/signature"),
        ],
        v1::ElaborationProposed::NAME | v1::ElaborationStarted::NAME => {
            [None, None, None, Some("/place"), None, None]
        }
        v1::ElaborationRenamed::NAME
        | v1::IntentJoined::NAME
        | v1::IntentLeft::NAME
        | v1::ElaborationSignalsRead::NAME
        | v1::IntentOwnerSet::NAME => [None, None, None, None, Some("/by"), None],
        v1::ElaborationEnded::NAME | v1::MilestoneReached::NAME => {
            [None, None, None, None, None, None]
        }
        v1::ElaborationAnswered::NAME
        | v1::MilestonesChanged::NAME
        | v1::MilestoneTargetEnded::NAME => [None, None, None, None, None, Some("/signature")],
        other => panic!("{other} is no event of the store"),
    };
    PassedOver {
        number,
        event: name.to_string(),
        rule,
        words,
        client: client.to_string(),
        proposal: text_at(args, proposal),
        bolt: text_at(args, bolt),
        unit: text_at(args, unit),
        place: text_at(args, place),
        member: text_at(args, member),
        signature: text_at(args, signature),
    }
}

/// What the rules alone leave over a sequence so far, in the store whose
/// client id is `client`: the standing, and each refused event, by its
/// number in the sequence from 1.
#[derive(Default)]
struct Judged {
    client: String,
    standing: Standing,
    refused: Vec<PassedOver>,
}

impl Judged {
    /// Judges the event numbered `number`, `name` with `args`.
    fn take(&mut self, number: i64, name: &str, args: &Value) {
        let act = Act::from_event(name, args.clone())
            .unwrap_or_else(|unreadable| panic!("{name} does not read: {unreadable:?}"));
        let place = u64::try_from(number).unwrap();
        if let Err(refusal) = judge_at(&mut self.standing, &act, place) {
            let Ok(Value::String(rule)) = serde_json::to_value(refusal.rule) else {
                panic!("{:?} writes no word", refusal.rule);
            };
            self.refused
                .push(row(number, name, args, &self.client, rule, refusal.words));
        }
    }
}

/// Each proposal of `standing` by its id, with its parts sets and each
/// part's newest answer.
fn parts_and_answers(standing: &Standing) -> Vec<(String, Vec<PartsSet>, Vec<PartAnswer>)> {
    standing
        .proposals
        .iter()
        .map(|proposal| {
            (
                proposal.proposal.clone(),
                proposal.parts.clone(),
                proposal.answers.clone(),
            )
        })
        .collect()
}

/// Commits each of `events` in turn to a new store, with no judge at the
/// head, and holds after each event that the tables give what the rules
/// alone give.
fn held_in_a_store(events: Vec<generate::Event>) {
    kit::run(Setup::default(), |kit| async move {
        let store = opened(&kit).await;
        let mut judged = Judged {
            client: store.client_id().to_string(),
            ..Judged::default()
        };
        for (index, event) in events.iter().enumerate() {
            let number = i64::try_from(index).unwrap() + 1;
            let input = Event::read(&event.name, event.args.clone())
                .and_then(|read| read.input())
                .unwrap_or_else(|refused| {
                    panic!("its version does not take {}: {refused}", event.name)
                });
            store
                .commit(vec![input])
                .await
                .unwrap_or_else(|error| panic!("{} was not committed: {error}", event.name));
            judged.take(number, &event.name, &event.args);

            let read = |sql: &str, binds: &[_]| query(&store, sql, binds);
            let standing = tables::standing(read).unwrap();
            assert_eq!(standing.intent_owners, judged.standing.intent_owners);
            assert_eq!(
                standing.owners, judged.standing.owners,
                "the owners after event {number}, {}",
                event.name
            );
            assert_eq!(
                parts_and_answers(&standing),
                parts_and_answers(&judged.standing),
                "the parts and answers after event {number}, {}",
                event.name
            );
            assert_eq!(
                standing, judged.standing,
                "after event {number}, {}",
                event.name
            );
            let passed = tables::passed_over(read).unwrap();
            assert_eq!(
                passed, judged.refused,
                "after event {number}, {}",
                event.name
            );
        }
    });
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    /// After each event of any sequence, the tables give the plan with each
    /// bolt's policy and approvals, the proposals with their parts and
    /// answers, the next elaborations, the owners and the passed-over
    /// events that the rules alone give.
    #[test]
    fn the_tables_hold_what_the_rules_leave(events in generate::sequences()) {
        held_in_a_store(events);
    }
}

/// A proposal, its yes, a start and a merge, then a second proposal for a
/// repository of a proposal that waits, refused under `repository-waits`:
/// the tables hold the plan that the rules leave after each, and the
/// refused proposal is passed over.
#[test]
fn a_proposal_worked_and_one_refused() {
    let seeds = [
        // A proposal for the first repository, of one bolt with two units.
        Seed {
            kind: 0,
            a: 0,
            b: 0,
            c: 1,
            d: 0,
        },
        // Its yes.
        Seed {
            kind: 4,
            b: 1,
            c: 1,
            d: 1,
            ..Seed::default()
        },
        // A start, and a merge.
        Seed {
            kind: 9,
            ..Seed::default()
        },
        Seed {
            kind: 10,
            ..Seed::default()
        },
        // A proposal for the second repository, and one more for it, which
        // a proposal that waits already covers.
        Seed {
            kind: 0,
            a: 1,
            ..Seed::default()
        },
        Seed {
            kind: 0xe1,
            a: 1,
            ..Seed::default()
        },
    ];
    let events = generate::sequence(&seeds);
    let names: Vec<&str> = events.iter().map(|event| event.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "v1.ProposalMade",
            "v1.ProposalAnswered",
            "v1.UnitStarted",
            "v1.UnitMerged",
            "v1.ProposalMade",
            "v1.ProposalMade",
        ]
    );
    let mut judged = Judged::default();
    for (index, event) in events.iter().enumerate() {
        judged.take(i64::try_from(index).unwrap() + 1, &event.name, &event.args);
    }
    assert_eq!(judged.refused.len(), 1, "{:?}", judged.refused);
    assert_eq!(judged.refused[0].number, 6);
    assert_eq!(judged.refused[0].rule, "repository-waits");
    assert_eq!(
        judged.refused[0].proposal,
        text_at(&events[5].args, Some("/proposal"))
    );
    held_in_a_store(events);
}

/// A yes for one of two bolts of a proposal, a start of its unit, and a yes for the
/// other bolt: the tables hold what is work and what waits after each.
#[test]
fn a_proposal_approved_bolt_by_bolt() {
    let for_one = Seed {
        kind: 18,
        a: 1,
        b: 0,
        c: 1,
        d: 1,
    };
    let seeds = [
        // A proposal over both repositories, with a bolt in each.
        Seed {
            a: 2,
            ..Seed::default()
        },
        for_one.clone(),
        Seed {
            kind: 9,
            ..Seed::default()
        },
        for_one,
    ];
    let events = generate::sequence(&seeds);
    let mut judged = Judged::default();
    let mut left = Vec::new();
    for (index, event) in events.iter().enumerate() {
        judged.take(i64::try_from(index).unwrap() + 1, &event.name, &event.args);
        let proposal = &judged.standing.proposals[0];
        left.push((proposal.state, judged.standing.plan.units.len()));
    }
    assert_eq!(judged.refused, []);
    let waits = ProposalState::Waiting;
    let ended = ProposalState::Approved;
    assert_eq!(left, [(waits, 0), (waits, 1), (waits, 1), (ended, 2)]);
    held_in_a_store(events);
}

/// An elaboration proposed, a second of its name under its intent at another
/// version refused under `elaboration-name-taken`, a drop of the first, and then
/// a new one of the name taken: the tables hold the next elaborations that the rules
/// leave after each, and the refused one is passed over.
#[test]
fn an_elaboration_answered_and_one_refused() {
    let propose = |b, d| Seed {
        kind: 12,
        b,
        c: 2,
        d,
        ..Seed::default()
    };
    let seeds = [
        propose(0, 0),
        propose(1, 2),
        Seed {
            kind: 13,
            b: 2,
            c: 1,
            ..Seed::default()
        },
        propose(1, 2),
    ];
    let events = generate::sequence(&seeds);
    let names: Vec<&str> = events.iter().map(|event| event.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "v1.ElaborationProposed",
            "v1.ElaborationProposed",
            "v1.ElaborationAnswered",
            "v1.ElaborationProposed",
        ]
    );
    let mut judged = Judged::default();
    for (index, event) in events.iter().enumerate() {
        judged.take(i64::try_from(index).unwrap() + 1, &event.name, &event.args);
    }
    assert_eq!(judged.refused.len(), 1, "{:?}", judged.refused);
    assert_eq!(judged.refused[0].number, 2);
    assert_eq!(judged.refused[0].rule, "elaboration-name-taken");
    assert_eq!(judged.standing.elaborations.len(), 2);
    held_in_a_store(events);
}

/// An elaboration's whole life: an intent's first starts by the intent, is
/// renamed, closes, opens again by what a member sent and by a yes, starts by
/// that yes, takes an intent and loses one, and has signals that a member left
/// alone; and a member hands an intent on. The tables hold after each event
/// what the rules leave.
#[test]
fn an_elaborations_life() {
    let on = |b, c, d| Seed {
        kind: 13,
        b,
        c,
        d,
        ..Seed::default()
    };
    let seeds = [
        Seed {
            kind: 12,
            c: 1,
            ..Seed::default()
        },
        on(0x80, 1, 0),
        on(0x85, 1, 1),
        on(0x83, 1, 9),
        on(0x80, 1, 0),
        on(0x83, 2, 20),
        on(0, 0, 0),
        on(0x80, 1, 0),
        on(0x86, 1, 0),
        on(0x87, 0, 0),
        on(0x80, 0xe0, 2),
        Seed {
            kind: 16,
            b: 1,
            d: 0xe0,
            ..Seed::default()
        },
    ];
    let events = generate::sequence(&seeds);
    let mut judged = Judged::default();
    for (index, event) in events.iter().enumerate() {
        judged.take(i64::try_from(index).unwrap() + 1, &event.name, &event.args);
    }
    assert_eq!(judged.refused, [], "{events:?}");
    let names: Vec<&str> = events.iter().map(|event| event.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "v1.ElaborationProposed",
            "v1.ElaborationStarted",
            "v1.ElaborationRenamed",
            "v1.ElaborationEnded",
            "v1.ElaborationStarted",
            "v1.ElaborationEnded",
            "v1.ElaborationAnswered",
            "v1.ElaborationStarted",
            "v1.IntentJoined",
            "v1.IntentLeft",
            "v1.ElaborationSignalsRead",
            "v1.IntentOwnerSet",
        ]
    );
    held_in_a_store(events);
}

/// A plan that an agent takes back while it waits: the tables hold it
/// withdrawn, with the words and the reasons, as the rules leave it.
#[test]
fn a_plan_withdrawn() {
    let seeds = [
        Seed {
            c: 1,
            ..Seed::default()
        },
        Seed {
            kind: 4,
            c: 1,
            d: 0xd0,
            ..Seed::default()
        },
    ];
    let events = generate::sequence(&seeds);
    let mut judged = Judged::default();
    for (index, event) in events.iter().enumerate() {
        judged.take(i64::try_from(index).unwrap() + 1, &event.name, &event.args);
    }
    assert_eq!(judged.refused, []);
    assert_eq!(events[1].name, "v1.ProposalWithdrawn");
    assert!(judged.standing.proposals[0].withdrawn.is_some());
    held_in_a_store(events);
}

/// A proposal and its yes, the bolt set manual, approved at one head, and
/// then set auto, refused under `bolt-manual`: the tables hold the bolt's
/// policy and its approval that the rules leave after each, and the refused
/// policy is passed over.
#[test]
fn a_bolt_set_manual_approved_and_kept_manual() {
    let on_the_bolt = |kind, b| Seed {
        kind,
        b,
        c: 1,
        ..Seed::default()
    };
    let seeds = [
        Seed {
            kind: 0,
            c: 1,
            ..Seed::default()
        },
        Seed {
            kind: 4,
            b: 1,
            c: 1,
            d: 1,
            ..Seed::default()
        },
        on_the_bolt(14, 1),
        on_the_bolt(15, 0),
        on_the_bolt(14, 0),
    ];
    let events = generate::sequence(&seeds);
    let names: Vec<&str> = events.iter().map(|event| event.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "v1.ProposalMade",
            "v1.ProposalAnswered",
            "v1.BoltPolicySet",
            "v1.BoltApproved",
            "v1.BoltPolicySet",
        ]
    );
    let mut judged = Judged::default();
    for (index, event) in events.iter().enumerate() {
        judged.take(i64::try_from(index).unwrap() + 1, &event.name, &event.args);
    }
    assert_eq!(judged.refused.len(), 1, "{:?}", judged.refused);
    assert_eq!(judged.refused[0].number, 5);
    assert_eq!(judged.refused[0].rule, "bolt-manual");
    let bolt = &judged.standing.plan.bolts[0];
    assert_eq!(bolt.policy, Some(rollway_rules::Policy::Manual));
    assert_eq!(bolt.approvals.len(), 1, "{bolt:?}");
    held_in_a_store(events);
}

/// A proposal and its yes, the start of the bolt's first try, a second start
/// of the bolt, refused under `launch-not-last`, a start of its unit, and the
/// end of the bolt's launch: the
/// tables hold the bolt as started, and then as back, as the rules leave it
/// after each, and the refused start is passed over by the bolt's id.
#[test]
fn a_bolt_started_and_a_second_start_refused() {
    let start = |b| Seed {
        kind: 9,
        b,
        d: 1,
        ..Seed::default()
    };
    let seeds = [
        Seed {
            kind: 0,
            c: 1,
            ..Seed::default()
        },
        Seed {
            kind: 4,
            b: 1,
            c: 1,
            d: 1,
            ..Seed::default()
        },
        start(3),
        start(15),
        start(0),
        Seed {
            kind: 21,
            b: 1,
            d: 1,
            ..Seed::default()
        },
    ];
    let events = generate::sequence(&seeds);
    let names: Vec<&str> = events.iter().map(|event| event.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "v1.ProposalMade",
            "v1.ProposalAnswered",
            "v1.WorkAttemptStarted",
            "v1.WorkAttemptStarted",
            "v1.WorkAttemptStarted",
            "v1.WorkAttemptFinished",
        ]
    );
    let mut judged = Judged::default();
    let mut states = Vec::new();
    for (index, event) in events.iter().enumerate() {
        judged.take(i64::try_from(index).unwrap() + 1, &event.name, &event.args);
        let bolt = judged.standing.plan.bolts.first();
        states.push(bolt.map(|bolt| (bolt.started, bolt.came_back)));
    }
    let (waits, works, back) = ((false, false), (true, false), (false, true));
    assert_eq!(
        states[1..],
        [
            Some(waits),
            Some(works),
            Some(works),
            Some(works),
            Some(back)
        ]
    );
    assert_eq!(judged.refused.len(), 1, "{:?}", judged.refused);
    assert_eq!(judged.refused[0].number, 4);
    assert_eq!(judged.refused[0].rule, "launch-not-last");
    let bolt = &judged.standing.plan.bolts[0].bolt;
    assert_eq!(judged.refused[0].bolt.as_ref(), Some(bolt));
    held_in_a_store(events);
}

/// A proposal, its bolt's owner set, an owner set under the other
/// repository, refused under `bolt-of-another-repository`, and the yes:
/// the tables hold the owner that the rules leave after each, and the
/// refused owner is passed over.
#[test]
fn a_bolts_owner_set_and_one_refused() {
    let own = |d| Seed {
        kind: 16,
        b: 1,
        c: 1,
        d,
        ..Seed::default()
    };
    let seeds = [
        Seed {
            kind: 0,
            ..Seed::default()
        },
        own(1),
        own(8),
        Seed {
            kind: 4,
            b: 1,
            c: 1,
            d: 1,
            ..Seed::default()
        },
    ];
    let events = generate::sequence(&seeds);
    let names: Vec<&str> = events.iter().map(|event| event.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "v1.ProposalMade",
            "v1.BoltOwnerSet",
            "v1.BoltOwnerSet",
            "v1.ProposalAnswered",
        ]
    );
    let mut judged = Judged::default();
    for (index, event) in events.iter().enumerate() {
        judged.take(i64::try_from(index).unwrap() + 1, &event.name, &event.args);
    }
    assert_eq!(judged.refused.len(), 1, "{:?}", judged.refused);
    assert_eq!(judged.refused[0].number, 3);
    assert_eq!(judged.refused[0].rule, "bolt-of-another-repository");
    assert_eq!(judged.standing.owners.len(), 1);
    assert!(judged
        .standing
        .plan
        .bolt(&judged.standing.owners[0].bolt)
        .is_some());
    held_in_a_store(events);
}

/// A proposal of two units, its parts set with one part of each of two
/// members, the second member's yes, a yes of the first that names no
/// unit, refused under `answer-units-differ`, the first's yes, which
/// approves it, and its bolt then left with no owner: the tables hold the
/// parts, the answers and the owner that the rules leave after each, and
/// the refused answer is passed over.
#[test]
fn a_proposals_parts_answered_and_one_refused() {
    let part = |d| Seed {
        kind: 18,
        c: 2,
        d,
        ..Seed::default()
    };
    let seeds = [
        Seed {
            kind: 0,
            c: 1,
            ..Seed::default()
        },
        Seed {
            kind: 17,
            c: 2,
            ..Seed::default()
        },
        part(1),
        part(0),
        part(2),
        Seed {
            kind: 19,
            b: 1,
            c: 1,
            d: 1,
            ..Seed::default()
        },
    ];
    let events = generate::sequence(&seeds);
    let names: Vec<&str> = events.iter().map(|event| event.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "v1.ProposalMade",
            "v1.ProposalPartsSet",
            "v1.ProposalPartAnswered",
            "v1.ProposalPartAnswered",
            "v1.ProposalPartAnswered",
            "v1.BoltOwnerRemoved",
        ]
    );
    let mut judged = Judged::default();
    for (index, event) in events.iter().enumerate() {
        judged.take(i64::try_from(index).unwrap() + 1, &event.name, &event.args);
    }
    assert_eq!(judged.refused.len(), 1, "{:?}", judged.refused);
    assert_eq!(judged.refused[0].number, 4);
    assert_eq!(judged.refused[0].rule, "answer-units-differ");
    let proposal = &judged.standing.proposals[0];
    assert_eq!(proposal.state, ProposalState::Approved);
    assert_eq!(proposal.parts[0].parts.len(), 2, "{proposal:?}");
    assert_eq!(proposal.answers.len(), 2, "{proposal:?}");
    assert_eq!(judged.standing.owners.len(), 1);
    assert_eq!(judged.standing.owners[0].from, OwnerSource::Left);
    held_in_a_store(events);
}

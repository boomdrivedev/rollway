//! The store's property: whatever sequence of acts is committed to a
//! store, each in turn and whether the rules take it or not, the plan and
//! the proposals that its tables give after each event are those that the
//! rules alone give over the same events in the same order, passing over
//! each that they refuse, and `passed_over` holds the refused events, each
//! with the store's client id and what its arguments name
//! (rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order,
//! each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows,
//! a-rule-over-every-input-is-one-property-test). The sequences are the
//! rules' own generator's. Each commit passes weir's check of the schema,
//! so a generated event that version 1 does not take fails the test. Each
//! case opens a store, so the property runs 32 cases. An example test
//! beside it shows a reader the property.

use proptest::prelude::*;
use rollway::events::Event;
use rollway::store::tables::{self, PassedOver};
use rollway::store::{materialize, query, spoken, STORE};
use rollway_rules::generate::{self, Seed};
use rollway_rules::{judge, Act, Standing};
use serde_json::Value;
use weir_resident::kit::{self, Kit, Setup};
use weir_resident::store::{OpenStore, Opening, LOCAL};

/// Rollway's store for the drive `local`, in the kit's state folder.
async fn opened(kit: &Kit) -> OpenStore {
    weir_resident::store::open(
        Opening::new(kit.state(), STORE, LOCAL, materialize::schema(), spoken()),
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
    // The proposal, the bolt, the unit, the place, the member and the
    // signature that each event names.
    let [proposal, bolt, unit, place, member, signature] = match name {
        "v1.ProposalMade" => [Some("/proposal"), None, None, Some("/place"), None, None],
        "v1.ProposalChanged" => [
            Some("/proposal"),
            None,
            None,
            Some("/place"),
            None,
            Some("/signature"),
        ],
        "v1.ProposalAnswered" => [
            Some("/proposal"),
            None,
            None,
            None,
            None,
            Some("/signature"),
        ],
        "v1.UnitAdded" => [
            None,
            Some("/unit/bolt"),
            Some("/unit/id"),
            None,
            None,
            Some("/signature"),
        ],
        "v1.BoltMoved" => [
            None,
            Some("/bolt"),
            None,
            Some("/place"),
            None,
            Some("/signature"),
        ],
        "v1.BoltHeld" | "v1.BoltReleased" => [None, Some("/bolt"), None, None, Some("/by"), None],
        "v1.BoltClosed" => [None, Some("/bolt"), None, None, None, None],
        "v1.UnitStarted" | "v1.UnitDropped" => {
            [None, None, Some("/unit"), Some("/place"), None, None]
        }
        "v1.UnitMerged" => [None, None, Some("/unit"), None, None, None],
        other => panic!("{other} is no event of the plan"),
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
        if let Err(refusal) = judge(&mut self.standing, &act) {
            let Ok(Value::String(rule)) = serde_json::to_value(refusal.rule) else {
                panic!("{:?} writes no word", refusal.rule);
            };
            self.refused
                .push(row(number, name, args, &self.client, rule, refusal.words));
        }
    }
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
                    panic!("version 1 does not take {}: {refused}", event.name)
                });
            store
                .commit(vec![input])
                .await
                .unwrap_or_else(|error| panic!("{} was not committed: {error}", event.name));
            judged.take(number, &event.name, &event.args);

            let read = |sql: &str, binds: &[_]| query(&store, sql, binds);
            let standing = tables::standing(read).unwrap();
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

    /// After each event of any sequence, the tables give the plan, the
    /// proposals and the passed-over events that the rules alone give.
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
            kind: 0xe4,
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

//! Which waits are long, what each wait gives as JSON, and what a queued unit
//! waits for.

use proptest::prelude::*;
use rollway_rules::act::WorkType;
use rollway_rules::long_waits::{
    long, queued, For, InLine, MadeBy, Named, Since, Waits, WaitsOn, LONG,
};
use rollway_rules::{NewWork, Newest, Standing};
use serde_json::{json, Value};
use time::{Duration, OffsetDateTime, UtcOffset};

const NOW: OffsetDateTime = OffsetDateTime::UNIX_EPOCH;

/// A wait that began `seconds` before [`NOW`], or whose beginning is not known.
fn began(seconds: Option<i64>) -> Waits {
    Waits {
        on: WaitsOn::Run,
        since: match seconds {
            Some(seconds) => Since::At(NOW - Duration::seconds(seconds)),
            None => Since::Unread("nobody says".to_owned()),
        },
    }
}

proptest! {
    /// Each wait of more than ten minutes, and no other, the longest first, and two
    /// of one length in the order given.
    #[test]
    fn the_long_ones_stand_the_longest_first(
        lengths in prop::collection::vec(prop::option::of(prop_oneof![-5_i64..5, 595_i64..606, 0_i64..100_000]), 0..20)
    ) {
        let given = lengths.iter().copied().map(began).enumerate().collect();
        let mut expected: Vec<(usize, i64)> = lengths
            .iter()
            .enumerate()
            .filter_map(|(at, length)| Some((at, (*length)?)))
            .filter(|(_, length)| *length > LONG.whole_seconds())
            .collect();
        expected.sort_by_key(|(at, length)| (-length, *at));
        let expected: Vec<(usize, Waits)> = expected
            .into_iter()
            .map(|(at, length)| (at, began(Some(length))))
            .collect();
        prop_assert_eq!(long(given, NOW), expected);
    }
}

/// Exactly ten minutes is not long, and one second more is.
#[test]
fn ten_minutes_is_not_long() {
    let given = vec![("ten", began(Some(600))), ("more", began(Some(601)))];
    assert_eq!(long(given, NOW), [("more", began(Some(601)))]);
}

/// One wait of each kind, an approval by each source, and one whose beginning is not
/// known.
#[test]
fn json_of_each_kind_and_each_source() {
    let at = NOW + Duration::hours(3);
    let in_the_east = at.to_offset(UtcOffset::from_hms(2, 0, 0).unwrap());
    let to = |act, command: Option<&str>, made_by| WaitsOn::Person {
        act,
        command: command.map(str::to_owned),
        made_by,
    };
    let approval = |made_by| {
        to(
            For::Approval,
            Some("rollway approve --bolt a-chain"),
            Some(made_by),
        )
    };
    let kinds = [
        to(For::Answer, Some("flume retry an-oil"), None),
        to(For::Move, None, None),
        approval(MadeBy::Member {
            member: "member-7f3a".to_owned(),
            set_at: in_the_east,
        }),
        approval(MadeBy::Agent {
            place: "0af7651916cd43dd8448eb211c80319c".to_owned(),
            set_at: at,
        }),
        approval(MadeBy::Branch {
            branch: "main".to_owned(),
            approvers: vec!["@release".to_owned()],
        }),
        WaitsOn::Agent {
            role: "design".to_owned(),
            act: For::Answer,
        },
        WaitsOn::Work {
            work: vec![
                Named {
                    work: WorkType::Bolt,
                    id: "b1".to_owned(),
                    name: "a-chain".to_owned(),
                    runs: None,
                },
                Named {
                    work: WorkType::Unit,
                    id: "c1".to_owned(),
                    name: "a-hook".to_owned(),
                    runs: Some("on the channel beta of hook".to_owned()),
                },
            ],
        },
        WaitsOn::MergeQueue,
        WaitsOn::Room {
            room: Some("pool".to_owned()),
            line: Some(InLine { place: 2, of: 3 }),
            until: Some(in_the_east),
        },
        WaitsOn::Room {
            room: None,
            line: None,
            until: None,
        },
        WaitsOn::Hold {
            by: Some("example/planner".to_owned()),
        },
        WaitsOn::Planning,
        WaitsOn::Boom,
        WaitsOn::Join,
        WaitsOn::Run,
    ];
    let mut given: Vec<Value> = kinds
        .into_iter()
        .map(|on| {
            Waits {
                on,
                since: Since::At(in_the_east),
            }
            .json()
        })
        .collect();
    let unread = Since::Unread("sluice: the queue does not answer".to_owned());
    given.push(
        Waits {
            on: WaitsOn::MergeQueue,
            since: unread,
        }
        .json(),
    );
    let lines: Vec<String> = given.iter().map(Value::to_string).collect();
    insta::assert_snapshot!(lines.join("\n"));
}

const REPOSITORY: &str = "example/kit";
/// A rule that each unit of these cases names.
const RULE: &str = "a-hook-holds-the-lamp@111111111111";

/// A plan with the unit `c1` in `state`, which waits as `waits` in the bolt `b1`, and
/// beside it the unit `a-hook` with the id `c2`. Nothing else holds `c1`.
fn planned(state: &str, bolt: Value, waits: Value) -> Standing {
    let unit = |id: &str, name: &str, state: &str, waits: Value| {
        json!({
            "id": id, "repository": REPOSITORY, "bolt": "b1", "name": name, "kind": "change",
            "words": "Do it.", "points": 3, "claims": [RULE], "waits": waits, "state": state,
        })
    };
    let mut of_it = json!({
        "bolt": "b1", "repository": REPOSITORY, "name": "a-chain", "goal": "A goal.",
        "state": "open",
    });
    for (key, value) in bolt.as_object().unwrap() {
        of_it[key] = value.clone();
    }
    let standing = json!({
        "plan": {
            "bolts": [of_it],
            "units": [unit("c1", "a-shade", state, waits), unit("c2", "a-hook", "queued", json!([]))],
            "lines": {REPOSITORY: ["b1"]},
        },
        "proposals": [],
    });
    Standing {
        newest: Some(vec![in_force(RULE)]),
        ..serde_json::from_value(standing).unwrap()
    }
}

/// That `rule` is in force in the place of [`RULE`].
fn in_force(rule: &str) -> Newest {
    serde_json::from_value(json!({"claim": RULE, "in_force": rule})).unwrap()
}

/// Each thing that a queued unit can wait for, over the ones after it in the order, and
/// none for a unit that is not queued.
#[test]
fn queued_waits_for_the_first_that_holds() {
    let joining = |standing: Standing| Standing {
        new_work: NewWork::Joining { since: NOW },
        ..standing
    };
    let not_told = |standing: Standing| Standing {
        newest: Some(Vec::new()),
        ..joining(standing)
    };
    let replaced = |standing: Standing| Standing {
        newest: Some(vec![in_force("a-hook-holds-the-lamp@222222222222")]),
        ..joining(standing)
    };
    let open = || json!({});
    let none = || json!([]);
    let hook = || json!([{"type": "merged", "unit": "c2"}]);
    let named = |work: &str, id: &str, name: &str| json!({"kind": "work", "work": [{"work": work, "id": id, "name": name}]});
    let person = json!({"kind": "person", "for": "move", "command": null});
    for (what, standing, expected) in [
        (
            "its bolt landed without it",
            replaced(planned("queued", json!({"state": "closed"}), hook())),
            Some(person),
        ),
        (
            "its bolt came back",
            replaced(planned("queued", json!({"came_back": true}), hook())),
            Some(named("bolt", "b1", "a-chain")),
        ),
        (
            "a unit",
            replaced(planned("queued", open(), hook())),
            Some(named("unit", "c2", "a-hook")),
        ),
        (
            "planning",
            replaced(planned("queued", open(), none())),
            Some(json!({"kind": "planning"})),
        ),
        (
            "Boom",
            not_told(planned("queued", open(), none())),
            Some(json!({"kind": "boom"})),
        ),
        (
            "the join",
            joining(planned("queued", open(), none())),
            Some(json!({"kind": "join"})),
        ),
        (
            "a run",
            planned("queued", open(), none()),
            Some(json!({"kind": "run"})),
        ),
        ("started", planned("started", open(), none()), None),
        ("merged", planned("merged", open(), none()), None),
    ] {
        let unit = standing.plan.unit("c1").unwrap();
        let on = queued(&standing, unit);
        let since = Since::At(NOW);
        let given = on.map(|on| Waits { on, since }.json()["waits_on"].clone());
        assert_eq!(given, expected, "{what}");
    }
}

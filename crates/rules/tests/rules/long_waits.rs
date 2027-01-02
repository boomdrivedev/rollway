//! Which waits are long, what each wait gives as JSON, and what a queued unit
//! waits for.

use proptest::prelude::*;
use rollway_rules::act::WorkType;
use rollway_rules::long_waits::{long, For, InLine, MadeBy, Named, Since, Waits, WaitsOn, LONG};
use serde_json::Value;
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

//! Which waits are long, what each wait gives as JSON, and what a queued unit
//! waits for.

use proptest::prelude::*;
use rollway_rules::long_waits::{long, Since, Waits, WaitsOn, LONG};
use time::{Duration, OffsetDateTime};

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

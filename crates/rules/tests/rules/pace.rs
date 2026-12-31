//! The wait before the next run of a drive: its five values, and over any row of
//! ends that it stays between its bounds and never grows shorter but by a reset.

use std::time::Duration;

use proptest::prelude::*;
use rollway_rules::pace::{next_start, Ended, SOON};

const MINUTE: Duration = Duration::from_secs(60);

fn soon() -> Ended {
    Ended {
        stood: Duration::from_secs(1),
        is_settled: false,
        has_new_yes: false,
    }
}

#[test]
fn the_five_waits_and_what_resets_them() {
    let mut ends = Vec::new();
    assert_eq!(next_start(&ends), Duration::ZERO);
    for minutes in [1, 2, 4, 8, 10, 10] {
        ends.push(soon());
        assert_eq!(next_start(&ends), MINUTE * minutes, "{}", ends.len());
    }
    let resets = [
        Ended {
            stood: SOON,
            ..soon()
        },
        Ended {
            is_settled: true,
            ..soon()
        },
        Ended {
            has_new_yes: true,
            ..soon()
        },
    ];
    for reset in resets {
        let mut ends = ends.clone();
        ends.push(reset);
        assert_eq!(next_start(&ends), Duration::ZERO, "{reset:?}");
        ends.push(soon());
        assert_eq!(next_start(&ends), MINUTE, "{reset:?}");
    }
}

fn any_end() -> impl Strategy<Value = Ended> {
    let stood = prop_oneof![9 => 0_u64..600, 1 => 600_u64..700_000];
    let seldom = || prop::bool::weighted(0.05);
    (stood, seldom(), seldom()).prop_map(|(stood, is_settled, has_new_yes)| Ended {
        stood: Duration::from_secs(stood),
        is_settled,
        has_new_yes,
    })
}

proptest! {
    #[test]
    fn a_wait_grows_within_its_bounds_until_a_reset(
        ends in prop::collection::vec(any_end(), 0..80),
    ) {
        let mut before = Duration::ZERO;
        for (at, end) in ends.iter().enumerate() {
            let wait = next_start(&ends[..=at]);
            let is_reset = end.stood >= SOON || end.is_settled || end.has_new_yes;
            if is_reset {
                prop_assert_eq!(wait, Duration::ZERO);
            } else {
                prop_assert!(wait >= MINUTE && wait <= MINUTE * 10, "{:?}", wait);
                prop_assert!(wait >= before, "{:?} after {:?}", wait, before);
            }
            before = wait;
        }
    }
}

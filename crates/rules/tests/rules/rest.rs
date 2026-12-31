//! Whether a resident that no service keeps may end for being idle.

use std::time::Duration;

use rollway_rules::rest::{may_rest, Drive, Work, IDLE_FOR};

#[test]
fn the_time_and_each_thing_that_is_no_rest() {
    let rest = Drive::default();
    let second = Duration::from_secs(1);
    assert_eq!(IDLE_FOR, Duration::from_secs(600));
    for drives in [&[][..], &[rest], &[rest, rest]] {
        assert!(may_rest(drives, IDLE_FOR), "{drives:?}");
        assert!(!may_rest(drives, IDLE_FOR - second), "{drives:?}");
    }

    let each_alone = [
        (
            "something due",
            Drive {
                work: Work::Due,
                ..rest
            },
        ),
        (
            "what a run settled",
            Drive {
                work: Work::Settled,
                ..rest
            },
        ),
        ("a run at work", Drive { runs: true, ..rest }),
        (
            "a start that waits",
            Drive {
                start_waits: true,
                ..rest
            },
        ),
        (
            "a join",
            Drive {
                joins: true,
                ..rest
            },
        ),
        (
            "a file that does not read",
            Drive {
                is_unread: true,
                ..rest
            },
        ),
        (
            "an event that waits for the cloud",
            Drive { waiting: 1, ..rest },
        ),
    ];
    for (name, drive) in each_alone {
        for drives in [[rest, drive], [drive, rest]] {
            assert!(!may_rest(&drives, IDLE_FOR * 100), "{name}");
        }
    }
}

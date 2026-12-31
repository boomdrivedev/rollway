//! What a person's follow does next.

use std::time::Duration;

use proptest::prelude::*;
use rollway_rules::shows::{next, Facts, Step, BEGINS_WITHIN};

/// Each step by the facts that alone bring it, in the order in which they are looked at:
/// each case holds what the later ones turn on too.
#[test]
fn each_step_and_its_facts() {
    let all = Facts {
        is_held: true,
        is_amid_a_run: true,
        is_settled: true,
        is_left: true,
        is_due: true,
        joins: true,
        has_resident: true,
        is_held_back: true,
        free_for: BEGINS_WITHIN,
    };
    let kept = Facts {
        is_amid_a_run: false,
        ..all
    };
    // A run that died left the file in the middle of its lines.
    let free = Facts {
        is_held: false,
        ..all
    };
    let left = Facts {
        is_settled: false,
        ..free
    };
    let not_due = Facts {
        is_due: false,
        ..left
    };
    let due = Facts {
        joins: false,
        ..left
    };
    let kept_well = Facts {
        is_held_back: false,
        ..due
    };
    for (facts, step) in [
        (all, Step::Show),
        (kept, Step::Wait),
        (free, Step::LastWords),
        (
            Facts {
                is_left: false,
                ..not_due
            },
            Step::Done,
        ),
        (not_due, Step::Joins),
        (
            Facts {
                joins: false,
                ..not_due
            },
            Step::WaitsForThePerson,
        ),
        (
            Facts {
                has_resident: false,
                ..due
            },
            Step::NoneRuns,
        ),
        (due, Step::HeldBack),
        // What has started goes on during a join.
        (left, Step::HeldBack),
        (kept_well, Step::NotBegun),
        (
            Facts {
                free_for: BEGINS_WITHIN - Duration::from_secs(1),
                ..kept_well
            },
            Step::Wait,
        ),
        (Facts::default(), Step::Done),
    ] {
        assert_eq!(next(&facts), step, "{facts:?}");
    }
}

/// Any facts, also those that no drive brings together.
fn facts() -> impl Strategy<Value = Facts> {
    (any::<[bool; 8]>(), 0u64..90).prop_map(|(is, free_for)| Facts {
        is_held: is[0],
        is_amid_a_run: is[1],
        is_settled: is[2],
        is_left: is[3],
        is_due: is[4],
        joins: is[5],
        has_resident: is[6],
        is_held_back: is[7],
        free_for: Duration::from_secs(free_for),
    })
}

proptest! {
    /// Only a run at work is shown, and while anything holds the lock the follow ends
    /// for no reason of its own.
    #[test]
    fn only_a_held_lock_shows_a_run(facts in facts()) {
        let step = next(&facts);
        prop_assert!(step != Step::Show || facts.is_held);
        if facts.is_held {
            prop_assert!(matches!(step, Step::Show | Step::Wait));
        }
    }
}

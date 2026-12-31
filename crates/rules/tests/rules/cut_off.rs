//! Which wait of a place Rollway's run answers by itself, and when its retry
//! is left to the person.

use std::time::Duration;

use rollway_rules::cut_off::{is_the_persons, is_the_runs, Asked, CutOff, Wait};

#[test]
fn the_run_answers_a_stage_that_a_stop_cut_off() {
    let restarted = Wait {
        act: "retry",
        stage: Some("main.apply#1/1"),
        cut_off_by: Some(CutOff::ComputerStopped),
        is_held: false,
    };
    for (wait, expected) in [
        (restarted, true),
        (
            Wait {
                cut_off_by: Some(CutOff::UserSignedOut),
                ..restarted
            },
            true,
        ),
        (
            Wait {
                cut_off_by: None,
                ..restarted
            },
            false,
        ),
        (
            Wait {
                is_held: true,
                ..restarted
            },
            false,
        ),
        (
            Wait {
                stage: None,
                ..restarted
            },
            false,
        ),
        (
            Wait {
                act: "answer",
                ..restarted
            },
            false,
        ),
    ] {
        assert_eq!(is_the_runs(&wait), expected, "{wait:?}");
    }
}

#[test]
fn a_retry_is_left_to_the_person() {
    let minutes = |minutes: u64| Duration::from_secs(minutes * 60);
    for (refused_in_a_row, for_, expected) in [
        (0, minutes(0), false),
        (1, minutes(1), false),
        (2, minutes(1), true),
        (0, minutes(30) - Duration::from_millis(1), false),
        (0, minutes(30), true),
    ] {
        let asked = Asked {
            refused_in_a_row,
            for_,
        };
        assert_eq!(is_the_persons(&asked), expected, "{asked:?}");
    }
}

//! The one made-up plan that the tests of the sheet and of the run share, of
//! repositories that exist nowhere: a proposal of six units in two
//! repositories, on a plan that holds an open bolt, and the run of the six
//! units that the plan then has left.

use serde_json::{json, Value};

use super::follow::{Change, GivenOf, Tally, What};
use super::record::{Again, Asks, Shown, Works};
use super::support::{self, id};
use super::Host;
use crate::flume::{FailedCheck, FailedChecks, Hold};

const BAKERY: &str = "example/bakery";
const ORCHARD: &str = "example/orchard";

/// The version of each rule, which no sheet but the full one gives.
pub(super) const VERSION: &str = "0123456789ab";

const LIST: &str = "List what came out today\n\n\
    The window gives each loaf of the day, with the hour at which it came out of the \
    oven. One that is sold out goes from the list, and nobody wipes it off by hand. \
    The list starts anew each morning.";
const SOURDOUGH: &str = "Bake the sourdough first\n\n\
    It takes the longest, so it goes in before the others.";
const DUE: &str = "Say when the next loaf is due\n\n\
    The window gives the hour of the next loaf under each one that is sold out.";
const CRATES: &str = "Count the crates at the gate\n\n\
    A person writes the number on the board at the gate.";

fn bolt(n: u8, name: &str, goal: &str) -> Value {
    json!({
        "bolt": id(n), "repository": BAKERY, "name": name, "goal": goal, "new": true,
    })
}

/// A unit that a proposal adds, of `points`, with `rules` and what it `waits`
/// for.
fn unit(
    n: u8,
    bolt: Option<u8>,
    name: &str,
    words: &str,
    points: u32,
    rules: &[&str],
    waits: &[u8],
) -> Value {
    let rules = rules.iter().map(|rule| format!("{rule}@{VERSION}"));
    json!({
        "does": "add", "id": id(n), "repository": if bolt.is_some() { BAKERY } else { ORCHARD },
        "bolt": bolt.map(id), "name": name,
        "kind": if bolt.is_some() { "change" } else { "chore" },
        "words": words, "points": points, "claims": rules.collect::<Vec<_>>(),
        "waits": waits.iter().map(|n| id(*n)).collect::<Vec<_>>(),
    })
}

/// Fills the store of `host`: the plan's open bolt, and the proposal that
/// waits. It makes a bolt of two new units and one that it moves there, changes
/// one unit and drops one, and adds one with no bolt that lacks a thing.
pub(super) async fn proposed(host: &Host) {
    let open = bolt(0xb1, "bread-by-noon", "The bread is out by noon.");
    let moved = unit(
        0xc1,
        Some(0xb1),
        "sourdough",
        SOURDOUGH,
        2,
        &["bread-names-its-flour"],
        &[],
    );
    let rye = |words: &str, points| {
        unit(
            0xc2,
            Some(0xb1),
            "rye",
            words,
            points,
            &["bread-names-its-flour"],
            &[],
        )
    };
    let rolls = "Bake the plain rolls\n\nNobody asks for them on a weekday.";
    let dropped = unit(0xc3, Some(0xb1), "plain-rolls", rolls, 1, &[], &[]);
    let door = "Mend the oven door\n\nIt lets the heat out.";
    let door = unit(0xc7, Some(0xb1), "oven-door", door, 1, &[], &[]);
    let held = rye("Bake the rye at ten\n\nIt cools for an hour.", 3);
    let held = [moved.clone(), held, dropped.clone(), door];
    support::approved(host, id(0xa1), &[open], &held).await;

    let does = |mut unit: Value, does: &str| {
        unit["does"] = json!(does);
        unit
    };
    let mut moved = does(moved, "move");
    moved["bolt"] = json!(id(0xb2));
    let changed = rye(
        "Bake the rye at ten\n\nIt cools for two hours, on the rack by the door.",
        5,
    );
    let units = [
        unit(0xc4, Some(0xb2), "window-list", LIST, 3, &[], &[]),
        moved,
        unit(
            0xc5,
            Some(0xb2),
            "next-loaf",
            DUE,
            2,
            &["an-hour-is-the-bakerys-own", "bread-names-its-flour"],
            &[0xc4, 0xc1],
        ),
        does(changed, "change"),
        does(dropped, "drop"),
        unit(
            0xc6,
            None,
            "count-crates",
            &format!("Missing: How many apples a crate holds.\n{CRATES}"),
            1,
            &[],
            &[],
        ),
    ];
    let window = bolt(0xb2, "a-shop-window", "The window shows what is fresh.");
    let mut made = support::proposal_made(&id(0xa2), &[window], &units);
    made["reasons"] = json!([{"why": "asked", "link": null}]);
    support::write(host, "v1.ProposalMade", made).await;
}

/// How much the run of the plan's six units works on as it opens.
pub(super) const WORKS: Works = Works {
    at_work: 3,
    to_come: 3,
};

/// The record `change` of the unit `name`, titled `title`, at the time `at` of
/// one day.
fn record(repository: &str, (name, title): (&str, &str), at: &str, change: Change) -> Change {
    Change {
        repository: repository.to_owned(),
        unit: name.to_owned(),
        shown: Shown {
            title: title.to_owned(),
            at: Some(format!("2026-12-11T{at}Z")),
            ..change.shown
        },
        ..change
    }
}

/// The records of the run, in their order: an agent's commit and its end, a
/// submission with a check that failed for no reason that sluice gives and one
/// that could not run, the second try and its landing, tasks, a question, and
/// a unit on hold.
pub(super) fn run() -> Vec<Change> {
    let of = |change| Change::of("", "", change);
    let list = ("window-list", "List what came out today");
    let rye = ("rye", "Bake the rye at ten");
    let crates = ("count-crates", "Count the crates at the gate");
    let window = "bolt/a-shop-window";
    let at = |stage: &str, change| Change {
        stage: Some(stage.into()),
        agent: Some("claude".into()),
        ..of(change)
    };
    let given = |claims: &[&str]| {
        let claims = claims.iter().map(|claim| format!("{claim}@{VERSION}"));
        Some(GivenOf {
            words: true,
            claims: claims.collect(),
        })
    };
    let from = |branch: &str| Change {
        branch: Some(branch.into()),
        ..of(What::Started)
    };
    let failed = |check: &str, why: Option<&str>| FailedCheck {
        check: check.into(),
        why: why.map(str::to_owned),
    };
    let checks = vec![
        failed("check-static", None),
        failed("check-openspec", Some("could not run, no host took it")),
    ];
    let bakery = vec![
        (list, "15:52:18", from(window)),
        (
            list,
            "15:52:20",
            Change {
                given: given(&[]),
                ..at("code", What::Stage)
            },
        ),
        (rye, "15:52:21", from("bolt/bread-by-noon")),
        (
            rye,
            "15:52:24",
            Change {
                given: given(&["bread-names-its-flour"]),
                ..at("propose", What::Stage)
            },
        ),
        (
            list,
            "15:55:02",
            Change {
                subject: Some("feat: list the loaves of the day".into()),
                ..at("code", What::Wrote)
            },
        ),
        (
            list,
            "15:56:00",
            Change {
                commits: Some(1),
                started_at: Some("2026-12-11T15:52:20Z".into()),
                finished_at: Some("2026-12-11T15:56:00Z".into()),
                ..at("code", What::Done)
            },
        ),
        (list, "15:56:03", of(What::UnderTest)),
        (
            list,
            "15:58:10",
            Change {
                shown: Shown {
                    failed: Some(FailedChecks {
                        submission: "7".into(),
                        checks,
                    }),
                    ..Shown::default()
                },
                ..of(What::SentBack).with_words("#7 failed on the bolt")
            },
        ),
        (
            list,
            "15:58:30",
            Change {
                shown: Shown {
                    again: Some(Again::Mends(Some(2))),
                    ..Shown::default()
                },
                ..at("code", What::Stage)
            },
        ),
        (
            list,
            "16:02:41",
            Change {
                branch: Some(window.into()),
                commit: Some("5f1c0ae2".repeat(5)),
                ..of(What::Landed)
            },
        ),
        (
            rye,
            "16:03:00",
            Change {
                tasks: Some(Tally { done: 3, total: 9 }),
                ..at("apply", What::Tasks)
            },
        ),
        (
            rye,
            "16:05:12",
            Change {
                stage: Some("apply".into()),
                command: Some(
                    "flume retry change--rye --stage apply --words \"<your answer>\" \
                     --repository /clones/bakery"
                        .into(),
                ),
                shown: Shown {
                    asks: Some(Asks::You),
                    ..Shown::default()
                },
                ..of(What::Waits).with_words("Does the rye cool on the rack or in the tin?")
            },
        ),
    ];
    let reason = "The orchard gets no new crates before Monday.\nThen it goes on.";
    let orchard = vec![
        (crates, "16:06:02", from("main")),
        (
            crates,
            "16:06:09",
            Change {
                stage: Some("code".into()),
                shown: Shown {
                    hold: Some(Hold {
                        who: Some("planner".into()),
                        until: "it is started".into(),
                        reason: Some(reason.into()),
                        question: None,
                    }),
                    ..Shown::default()
                },
                ..of(What::Waits)
            },
        ),
    ];
    let of = |repository: &'static str| {
        move |(unit, at, change): ((&str, &str), &str, Change)| record(repository, unit, at, change)
    };
    let bakery = bakery.into_iter().map(of(BAKERY));
    bakery.chain(orchard.into_iter().map(of(ORCHARD))).collect()
}

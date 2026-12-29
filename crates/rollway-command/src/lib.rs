//! The library of Rollway's command line: the store of each drive, and the
//! commands that read and write it, which the tests reach too
//! (rollway-is-the-familys-planning-tool-and-keeps-the-plan-alone). The
//! program `crates/rollway` runs it and hands it the name of its build, so a
//! commit compiles this library no more
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).

// A future past clippy's 16 KB lies on the heap: each function that awaits it
// holds it too, and a debug build copies it on the stack at each await.
#![cfg_attr(not(test), warn(clippy::large_futures))]

// The store's events, which the rules hold as weir's generator writes them
// (each-stores-events-have-one-schema-and-one-generator), so each path
// `crate::events::…` names the rules' module.
pub use rollway_rules::events;
pub mod background;
pub mod boom;
mod command;
pub mod commands;
pub mod commits;
pub mod draft;
pub mod drive;
pub mod flume;
pub mod heads;
pub mod intents;
pub mod ledger;
pub mod not_judged;
pub mod passed;
pub mod planning;
pub mod programs;
pub mod settings;
pub mod sheet;
pub mod sign;
pub mod sluice;
pub mod store;
pub mod timber;
mod version;

pub use command::{main, main_by_ledger};
pub use version::Build;

#[cfg(test)]
mod check;

#[cfg(test)]
mod tests {
    use super::*;

    fn differences(rust: &std::path::Path) -> Vec<String> {
        let schema = check::schema().unwrap_or_else(|why| panic!("{why}"));
        check::differences(&schema, rust).unwrap_or_else(|why| panic!("{why}"))
    }

    /// The committed events are what weir's generator writes from the
    /// schema; and a copy with one byte of a version's file changed is named
    /// by that file alone (each-stores-events-have-one-schema-and-one-generator).
    #[test]
    fn the_committed_events_are_what_weir_writes() {
        let generated = check::generated();
        assert_eq!(
            differences(&generated),
            Vec::<String>::new(),
            "rewrite it with `weir schema gen \"$ROLLWAY_PUBLISHED_SCHEMAS/stores/rollway\" --rust crates/rules/src/events`"
        );

        let copy = tempfile::TempDir::new().unwrap();
        for name in ["mod.rs", "v1.rs", "v2.rs", "v3.rs", "v4.rs", "v5.rs"] {
            std::fs::copy(generated.join(name), copy.path().join(name)).unwrap();
        }
        let mut bytes = std::fs::read(copy.path().join("v1.rs")).unwrap();
        let last = bytes.len() - 1;
        bytes[last] = if bytes[last] == b'\n' { b' ' } else { b'\n' };
        std::fs::write(copy.path().join("v1.rs"), bytes).unwrap();
        let named = differences(copy.path());
        assert_eq!(named.len(), 1, "{named:?}");
        assert!(
            named[0].contains("v1.rs") && named[0].contains("differs"),
            "{named:?}"
        );
    }

    /// Each example of each event file of the pinned published copy, walked
    /// by the generated list of names, reads as its generated event and as
    /// Rollway's rules read it: `v3.RepositoriesPlanned` and version 5's runs
    /// of the plan's work and merges of its bolts as no act, and each
    /// example of each other event as the act of its event, a newer event as
    /// the act of the one that it follows. The
    /// act is held to the event by a `match` of the generated `Event` with
    /// an arm for each variant and no wildcard, so an event that a new
    /// version adds, or a renamed one, fails this test's build; and an event
    /// that the rules do not read as its act fails it, naming the event and
    /// its example. The names are then grouped by the act that they read as,
    /// and each reading of the store that selects events by name is held to
    /// its group: a unit's landing to the merges, the sheet to the one
    /// whole answer and the one part's answer, and the acts passed over on
    /// a proposal to the acts on a proposal and its parts
    /// (a-reader-names-each-event-by-its-stores-generated-definition).
    #[test]
    fn each_example_reads_as_the_rules_read_it() {
        use std::collections::BTreeSet;

        use events::{v1, Event};
        use livestore_schema::Event as _;
        use rollway_rules::{Act, Unreadable};
        use serde_json::Value;

        let schema = check::schema().unwrap_or_else(|why| panic!("{why}"));
        let mut read = Vec::new();
        let mut acts: Vec<(&str, Act)> = Vec::new();
        for name in events::NAMES {
            let (version, event) = name.split_once('.').expect("a name v<N>.<Name>");
            let path = schema.join(version).join(format!("{event}.schema.json"));
            let file: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            let examples = file["examples"].as_array().expect("its examples");
            assert!(!examples.is_empty(), "{name} gives no example");
            for (n, example) in examples.iter().enumerate() {
                let event = Event::read(name, example.clone()).unwrap_or_else(|why| {
                    panic!("{name}'s example {n} is not its generated event: {why}")
                });
                if matches!(
                    event,
                    Event::RepositoriesPlanned(_)
                        | Event::BoltBranchCreated(_)
                        | Event::BoltMergeCancelRequested(_)
                        | Event::BoltMergeRequested(_)
                        | Event::BoltMergeStatusChanged(_)
                        | Event::WorkAttemptStarted(_)
                ) {
                    assert_eq!(
                        Act::from_event(name, example.clone()),
                        Err(Unreadable::NoAct((*name).to_owned())),
                        "{name}'s example {n} reads as an act"
                    );
                    continue;
                }
                let act = Act::from_event(name, example.clone())
                    .unwrap_or_else(|why| panic!("{name}'s example {n} is no act: {why:?}"));
                let (its_act, first) = match event {
                    Event::BoltClosed(_) => (matches!(act, Act::CloseBolt(_)), None),
                    Event::BoltHeld(_) => (matches!(act, Act::HoldBolt(_)), None),
                    Event::BoltMoved(_) => (matches!(act, Act::MoveBolt(_)), None),
                    Event::BoltReleased(_) => (matches!(act, Act::ReleaseBolt(_)), None),
                    Event::ElaborationAnswered(_) => {
                        (matches!(act, Act::AnswerElaboration(_)), None)
                    }
                    Event::ElaborationProposed(_) => {
                        (matches!(act, Act::ProposeElaboration(_)), None)
                    }
                    Event::ProposalAnswered(_) | Event::V5ProposalAnswered(_) => {
                        (matches!(act, Act::Answer(_)), None)
                    }
                    Event::ProposalChanged(_) | Event::V5ProposalChanged(_) => {
                        (matches!(act, Act::Change(_)), None)
                    }
                    Event::ProposalMade(_) => (matches!(act, Act::Propose(_)), None),
                    Event::UnitAdded(_) => (matches!(act, Act::AddUnit(_)), None),
                    Event::UnitDropped(_) => (matches!(act, Act::DropUnit(_)), None),
                    Event::UnitMerged(_) => (matches!(act, Act::MergeUnit(_)), None),
                    Event::UnitStarted(_) => (matches!(act, Act::StartUnit(_)), None),
                    Event::BoltApproved(_) => (matches!(act, Act::Approve(_)), None),
                    Event::BoltPolicySet(_) => (matches!(act, Act::SetPolicy(_)), None),
                    Event::V2UnitDropped(_) => {
                        (matches!(act, Act::DropUnit(_)), Some(v1::UnitDropped::NAME))
                    }
                    Event::V2UnitMerged(_) => {
                        (matches!(act, Act::MergeUnit(_)), Some(v1::UnitMerged::NAME))
                    }
                    Event::V2UnitStarted(_) => (
                        matches!(act, Act::StartUnit(_)),
                        Some(v1::UnitStarted::NAME),
                    ),
                    Event::RepositoriesPlanned(_)
                    | Event::BoltBranchCreated(_)
                    | Event::BoltMergeCancelRequested(_)
                    | Event::BoltMergeRequested(_)
                    | Event::BoltMergeStatusChanged(_)
                    | Event::WorkAttemptStarted(_) => unreachable!("it reads as no act"),
                    Event::WorkAttemptFinished(_) => (matches!(act, Act::FinishTry(_)), None),
                    Event::WorkRemoved(_) => (matches!(act, Act::Remove(_)), None),
                    Event::WorkRetryRequested(_) => (matches!(act, Act::Retry(_)), None),
                    Event::BoltOwned(_) | Event::BoltOwnerSet(_) => {
                        (matches!(act, Act::OwnBolt(_)), None)
                    }
                    Event::BoltUnowned(_) | Event::BoltOwnerRemoved(_) => {
                        (matches!(act, Act::UnownBolt(_)), None)
                    }
                    Event::PartAnswered(_) | Event::ProposalPartAnswered(_) => {
                        (matches!(act, Act::AnswerPart(_)), None)
                    }
                    Event::ProposalPartsSet(_) => (matches!(act, Act::SetParts(_)), None),
                };
                assert!(its_act, "{name}'s example {n} is not its act: {act:?}");
                if let Some(first) = first {
                    assert_eq!(
                        Act::from_event(first, example.clone()),
                        Ok(act.clone()),
                        "{name}'s example {n} is not version 1's act"
                    );
                }
                acts.push((name, act));
            }
            read.push(*name);
        }
        assert_eq!(read.len(), 36, "{read:?}");

        let read_as = |is: fn(&Act) -> bool| -> BTreeSet<&str> {
            acts.iter()
                .filter(|(_, act)| is(act))
                .map(|(name, _)| *name)
                .collect()
        };
        assert_eq!(
            read_as(|act| matches!(act, Act::MergeUnit(_))),
            BTreeSet::from(store::drive_store::MERGES),
            "a unit's landing selects each name that the rules read as a merge"
        );
        assert_eq!(
            read_as(|act| matches!(act, Act::Answer(_))),
            BTreeSet::from(store::acts::WHOLE_ANSWERS),
            "the sheet selects each name that the rules read as a whole answer"
        );
        assert_eq!(
            read_as(|act| matches!(act, Act::AnswerPart(_))),
            BTreeSet::from(store::acts::PART_ANSWERS),
            "the sheet selects each name that the rules read as a part's answer"
        );
        assert_eq!(
            read_as(|act| matches!(
                act,
                Act::Propose(_)
                    | Act::Change(_)
                    | Act::Answer(_)
                    | Act::SetParts(_)
                    | Act::AnswerPart(_)
            )),
            BTreeSet::from(passed::ON_PROPOSALS),
            "an act passed over is on a proposal where the rules read it as an act on one"
        );
    }
}

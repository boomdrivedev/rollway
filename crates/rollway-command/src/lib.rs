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
mod pages;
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
        for name in ["mod.rs", "v1.rs"] {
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
    /// Rollway's rules read it: `v1.RepositoriesPlanned`, the start of the
    /// plan's work, an amendment of it and a bolt's branch and merge as no act, and each other
    /// event as its act. The act is held to the event by a `match` of the
    /// generated `Event` with an arm for each variant and no wildcard, so an
    /// event that the schema gains, or a renamed one, fails this test's
    /// build; and an event that the rules do not read as its act fails it,
    /// naming the event and its example. Each reading of the store that
    /// selects events by name is held to the names that read as its act: a
    /// unit's landing to the merge, the sheet to the whole answer and the
    /// part's answer, and the acts passed over on a proposal to the acts on
    /// a proposal and its parts
    /// (a-reader-names-each-event-by-its-stores-generated-definition).
    #[test]
    fn each_example_reads_as_the_rules_read_it() {
        use std::collections::BTreeSet;

        use events::Event;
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
                        | Event::WorkAttemptAmended(_)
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
                let its_act = match event {
                    Event::BoltApproved(_) => matches!(act, Act::Approve(_)),
                    Event::BoltClosed(_) => matches!(act, Act::CloseBolt(_)),
                    Event::BoltMoved(_) => matches!(act, Act::MoveBolt(_)),
                    Event::BoltOwnerRemoved(_) => matches!(act, Act::UnownBolt(_)),
                    Event::BoltOwnerSet(_) => matches!(act, Act::OwnBolt(_)),
                    Event::BoltPolicySet(_) => matches!(act, Act::SetPolicy(_)),
                    Event::ElaborationAnswered(_) => matches!(act, Act::AnswerElaboration(_)),
                    Event::ElaborationProposed(_) => matches!(act, Act::ProposeElaboration(_)),
                    Event::ElaborationEnded(_) => matches!(act, Act::EndElaboration(_)),
                    Event::ElaborationRenamed(_) => matches!(act, Act::RenameElaboration(_)),
                    Event::ElaborationStarted(_) => matches!(act, Act::StartElaboration(_)),
                    Event::IntentJoined(_) => matches!(act, Act::JoinIntent(_)),
                    Event::IntentLeft(_) => matches!(act, Act::LeaveIntent(_)),
                    Event::ElaborationSignalsRead(_) => matches!(act, Act::ReadSignals(_)),
                    Event::IntentOwnerSet(_) => matches!(act, Act::OwnIntent(_)),
                    Event::MilestoneReached(_) => matches!(act, Act::ReachMilestone(_)),
                    Event::MilestoneTargetEnded(_) => matches!(act, Act::EndTarget(_)),
                    Event::MilestonesChanged(_) => matches!(act, Act::ChangeMilestones(_)),
                    Event::ProposalAnswered(_) => matches!(act, Act::Answer(_)),
                    Event::ProposalChanged(_) => matches!(act, Act::Change(_)),
                    Event::ProposalMade(_) => matches!(act, Act::Propose(_)),
                    Event::ProposalPartAnswered(_) => matches!(act, Act::AnswerPart(_)),
                    Event::ProposalPartsSet(_) => matches!(act, Act::SetParts(_)),
                    Event::ProposalWithdrawn(_) => matches!(act, Act::Withdraw(_)),
                    Event::UnitAdded(_) => matches!(act, Act::AddUnit(_)),
                    Event::UnitMerged(_) => matches!(act, Act::MergeUnit(_)),
                    Event::UnitStarted(_) => matches!(act, Act::StartUnit(_)),
                    Event::UnitWaitsSet(_) => matches!(act, Act::SetWaits(_)),
                    Event::WorkAttemptFinished(_) => matches!(act, Act::FinishTry(_)),
                    Event::WorkRemoved(_) => matches!(act, Act::Remove(_)),
                    Event::WorkRetryRequested(_) => matches!(act, Act::Retry(_)),
                    Event::RepositoriesPlanned(_)
                    | Event::BoltBranchCreated(_)
                    | Event::BoltMergeCancelRequested(_)
                    | Event::BoltMergeRequested(_)
                    | Event::BoltMergeStatusChanged(_)
                    | Event::WorkAttemptAmended(_)
                    | Event::WorkAttemptStarted(_) => unreachable!("it reads as no act"),
                };
                assert!(its_act, "{name}'s example {n} is not its act: {act:?}");
                acts.push((name, act));
            }
            read.push(*name);
        }
        assert_eq!(read.len(), 38, "{read:?}");

        let read_as = |is: fn(&Act) -> bool| -> BTreeSet<&str> {
            acts.iter()
                .filter(|(_, act)| is(act))
                .map(|(name, _)| *name)
                .collect()
        };
        assert_eq!(
            read_as(|act| matches!(act, Act::MergeUnit(_))),
            BTreeSet::from([store::drive_store::MERGE]),
            "a unit's landing selects each name that the rules read as a merge"
        );
        assert_eq!(
            read_as(|act| matches!(act, Act::Answer(_))),
            BTreeSet::from([store::acts::WHOLE_ANSWER]),
            "the sheet selects each name that the rules read as a whole answer"
        );
        assert_eq!(
            read_as(|act| matches!(act, Act::AnswerPart(_))),
            BTreeSet::from([store::acts::PART_ANSWER]),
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

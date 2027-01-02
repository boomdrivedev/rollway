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
mod address;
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
pub mod milestone_file;
pub mod new_work;
pub mod not_judged;
mod pages;
pub mod passed;
pub mod planning;
pub mod programs;
pub mod resident;
pub mod settings;
pub mod sheet;
pub mod sign;
pub mod sluice;
pub mod store;
pub mod timber;
mod version;
mod waiting_list;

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
    /// Rollway's rules read it: `v1.RepositoriesPlanned`, an amendment of a
    /// unit's attempt and a bolt's branch and merge as no act, and each other
    /// event as its act. The act is held to the event by a `match` of the
    /// generated `Event` with an arm for each variant and no wildcard, so an
    /// event that the schema gains, or a renamed one, fails this test's
    /// build; and an event that the rules do not read as its act fails it,
    /// naming the event and its example. Each reading of the store that
    /// selects events by name is held to the names that read as its act: a
    /// unit's landing to the merge, the sheet to the whole answer and the
    /// part's answer, the acts passed over on a proposal to the acts on a
    /// proposal and its parts, and those on the milestones to the acts on the
    /// milestones
    /// (a-reader-names-each-event-by-its-stores-generated-definition).
    #[test]
    fn each_example_reads_as_the_rules_read_it() {
        use std::collections::BTreeSet;

        use events::Event;
        use rollway_rules::act::WorkType;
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
                    Event::WorkAttemptStarted(_) => matches!(act, Act::StartTry(_)),
                    Event::WorkAttemptFinished(_) => matches!(act, Act::FinishTry(_)),
                    Event::WorkRemoved(_) => matches!(act, Act::Remove(_)),
                    Event::WorkRetryRequested(_) => matches!(act, Act::Retry(_)),
                    Event::RepositoriesPlanned(_)
                    | Event::BoltBranchCreated(_)
                    | Event::BoltMergeCancelRequested(_)
                    | Event::BoltMergeRequested(_)
                    | Event::BoltMergeStatusChanged(_)
                    | Event::WorkAttemptAmended(_) => unreachable!("it reads as no act"),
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
        let is_of = |act: &Act, kind: WorkType| matches!(act, Act::StartTry(start) if start.work.kind == kind);
        for kind in [WorkType::Bolt, WorkType::Unit] {
            let is_read = acts.iter().any(|(_, act)| is_of(act, kind));
            assert!(is_read, "no example starts a {kind:?}");
        }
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
        assert_eq!(
            read_as(|act| matches!(
                act,
                Act::ChangeMilestones(_) | Act::EndTarget(_) | Act::ReachMilestone(_)
            )),
            BTreeSet::from(passed::ON_MILESTONES),
            "an act passed over is on the milestones where the rules read it as an act on them"
        );
    }

    /// The folder of the rules' tests, whose copies of the published examples
    /// the rules are held to, natively and as the browser's module.
    fn rules_tests() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules/tests")
    }

    fn json_of(path: &std::path::Path) -> serde_json::Value {
        let text = std::fs::read(path).unwrap_or_else(|why| panic!("{}: {why}", path.display()));
        serde_json::from_slice(&text).unwrap_or_else(|why| panic!("{}: {why}", path.display()))
    }

    /// Each event of the rules' three files of signed acts is an example of the
    /// event's file in the pinned published copy, byte for byte in RFC 8785's
    /// JSON. The two events that make the proposal of `published.json` are no
    /// example there: the copy gives that proposal by the hashes that its
    /// examples name, which the rules' tests make again from the two
    /// (a-tool-builds-each-schema-only-from-its-pinned-set).
    #[test]
    fn each_signed_example_of_the_rules_is_a_published_one() {
        use rollway_rules::signed::signed_bytes;
        use serde_json::Value;

        fn events_in<'a>(value: &'a Value, found: &mut Vec<(&'a str, &'a Value)>) {
            match value {
                Value::Array(values) => values.iter().for_each(|one| events_in(one, found)),
                Value::Object(fields) => match (value["name"].as_str(), fields.get("args")) {
                    (Some(name), Some(args)) => found.push((name, args)),
                    _ => fields.values().for_each(|one| events_in(one, found)),
                },
                _ => {}
            }
        }

        let schema = check::schema().unwrap_or_else(|why| panic!("{why}"));
        let is_published = |name: &str, args: &Value| {
            let (version, event) = name.split_once('.').expect("a name v<N>.<Name>");
            let file = json_of(&schema.join(version).join(format!("{event}.schema.json")));
            let examples = file["examples"].as_array().expect("its examples");
            examples.iter().any(|example| {
                example["signature"] == args["signature"]
                    && signed_bytes(example) == signed_bytes(args)
            })
        };
        let mut unpublished = Vec::new();
        for file in ["published.json", "elaborations.json", "milestones.json"] {
            let copy = json_of(&rules_tests().join("signed").join(file));
            let mut found = Vec::new();
            events_in(&copy, &mut found);
            if file == "published.json" {
                found.push(("v1.ProposalPartAnswered", &copy["of_no_owner"]));
            }
            assert!(!found.is_empty(), "{file} holds no event");
            for (name, args) in found {
                if !is_published(name, args) {
                    unpublished.push((file, name.to_owned()));
                }
            }
        }
        assert_eq!(
            unpublished,
            [
                ("published.json", "v1.ProposalMade".to_owned()),
                ("published.json", "v1.ProposalPartsSet".to_owned()),
            ]
        );
    }

    /// Each text and digest of the rules' table of what a yes starts and of
    /// what a member read stands in the description that the pinned published
    /// copy gives of its hash, and the table lacks no digest given there
    /// (a-tool-builds-each-schema-only-from-its-pinned-set).
    #[test]
    fn each_start_of_the_rules_is_a_published_one() {
        let version = check::schema()
            .unwrap_or_else(|why| panic!("{why}"))
            .join("v1");
        let answered = json_of(&version.join("ElaborationAnswered.schema.json"));
        let shared = json_of(&version.join("shared.schema.json"));
        let table = json_of(&rules_tests().join("starts/cases.json"));
        for (cases, published) in [
            ("starts", &answered["properties"]["starts"]),
            ("elaborations", &shared["$defs"]["elaboration_hash"]),
        ] {
            let says = published["description"].as_str().expect("its description");
            let mut digests = Vec::new();
            for case in table[cases].as_array().expect("its cases") {
                let text = case["text"].as_str().expect("its text");
                let digest = case["digest"].as_str().expect("its digest");
                assert!(
                    says.contains(&format!("`{text}` gives `{digest}`")),
                    "{}",
                    case["case"]
                );
                digests.push(case["digest"].clone());
            }
            assert_eq!(published["examples"], serde_json::Value::from(digests));
        }
    }
}

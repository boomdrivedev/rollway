//! Rollway's command line as a library: the store of each drive, and the
//! commands that read and write it, which `main` and the tests reach
//! (rollway-is-the-familys-planning-tool-and-keeps-the-plan-alone).

// The Rust that `weir schema gen schema --rust crates/rollway/src/events`
// writes from `schema/`. rollway:schema-generated checks it byte for byte,
// so neither rustfmt nor a person edits it
// (each-stores-events-have-one-schema-and-one-generator).
#[rustfmt::skip]
pub mod events;
pub mod commands;
pub mod draft;
pub mod drive;
pub mod ledger;
pub mod planning;
pub mod settings;
pub mod sheet;
pub mod sign;
pub mod store;

/// The check of `rollway:schema-generated`, the example's own file.
#[cfg(test)]
#[path = "../examples/schema-generated/check.rs"]
mod check;

#[cfg(test)]
mod tests {
    use super::*;

    fn differences(rust: &std::path::Path) -> Vec<String> {
        check::differences(&check::schema(), rust).unwrap_or_else(|why| panic!("{why}"))
    }

    /// The committed events are what weir's generator writes from the
    /// schema, decided by the one check that `rollway:schema-generated`
    /// runs, which this test takes from the example's own file; and a copy
    /// with one byte of a version's file changed is named by that file
    /// alone (each-stores-events-have-one-schema-and-one-generator).
    #[test]
    fn the_committed_events_are_what_weir_writes() {
        let generated = check::generated();
        assert_eq!(differences(&generated), Vec::<String>::new());

        let copy = tempfile::TempDir::new().unwrap();
        for name in ["mod.rs", "v1.rs", "v2.rs", "v4.rs"] {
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

    /// Each example of each event file of `schema/v1/`, `schema/v2/` and
    /// `schema/v4/` reads as Rollway's rules read it: each example of each
    /// of the nineteen events as an act, the eleven of version 1's plan,
    /// `v1.ElaborationProposed`, `v1.ElaborationAnswered`, version 2's three
    /// unit runs as version 1's acts, `v2.BoltPolicySet`, `v2.BoltApproved`
    /// and `v4.BoltOwned`. So the copy that Rollway builds from is the one
    /// that its rules read.
    #[test]
    fn each_example_reads_as_the_rules_read_it() {
        use rollway_rules::Act;
        use serde_json::Value;

        let schema = check::schema();
        let mut read = Vec::new();
        for name in events::NAMES {
            let (version, event) = name.split_once('.').expect("a name v<N>.<Name>");
            let path = schema.join(version).join(format!("{event}.schema.json"));
            let file: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            let examples = file["examples"].as_array().expect("its examples");
            assert!(!examples.is_empty(), "{name} gives no example");
            for (n, example) in examples.iter().enumerate() {
                let act = Act::from_event(name, example.clone());
                match (*name, &act) {
                    ("v1.ElaborationProposed", Ok(Act::ProposeElaboration(_)))
                    | ("v1.ElaborationAnswered", Ok(Act::AnswerElaboration(_)))
                    | ("v2.BoltPolicySet", Ok(Act::SetPolicy(_)))
                    | ("v2.BoltApproved", Ok(Act::Approve(_)))
                    | ("v4.BoltOwned", Ok(Act::OwnBolt(_))) => {}
                    ("v2.UnitStarted" | "v2.UnitMerged" | "v2.UnitDropped", Ok(_)) => {
                        let first = Act::from_event(&format!("v1.{event}"), example.clone());
                        assert_eq!(act, first, "{name}'s example {n} is not version 1's act");
                    }
                    (
                        "v1.ElaborationProposed"
                        | "v1.ElaborationAnswered"
                        | "v2.BoltPolicySet"
                        | "v2.BoltApproved"
                        | "v2.UnitStarted"
                        | "v2.UnitMerged"
                        | "v2.UnitDropped"
                        | "v4.BoltOwned",
                        _,
                    ) => panic!("{name}'s example {n} is not its act: {act:?}"),
                    _ => assert!(act.is_ok(), "{name}'s example {n}: {act:?}"),
                }
            }
            read.push(*name);
        }
        assert_eq!(read.len(), 19, "{read:?}");
    }
}

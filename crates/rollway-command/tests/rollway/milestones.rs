//! The table of cases of the file that `rollway milestone` reads: each case of
//! `tests/milestones/` is a file's name and its text, `{ "file", "text" }`,
//! with `is_targets` where it is the file of `describe --targets`. Its snapshot
//! under `snapshots/` holds each entry that the file asks for, with a line for
//! each target, or the refusal's words
//! (wrong-input-is-one-table-of-cases-for-each-input). No case reads another
//! file, and none holds a secret: the test beside the table makes one.

use rollway_command::milestone_file::{self, Unread};
use rollway_rules::changing::{Asked, AskedTarget, What};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    file: String,
    text: String,
    #[serde(default)]
    is_targets: bool,
}

/// What a case gives: what it asks for, or `refused` and why.
fn answer(case: &Case) -> String {
    let read = if case.is_targets {
        milestone_file::read_targets(&case.file, &case.text).map(|targets| listed(&targets))
    } else {
        milestone_file::read(&case.file, &case.text).map(|asked| shown(&asked))
    };
    read.unwrap_or_else(|unread| match unread {
        Unread::Words(words) => format!("refused: {words}"),
        Unread::Secret(found) => format!("refused: {}", found.words()),
    })
}

/// A line for each target.
fn listed(targets: &[AskedTarget]) -> String {
    let lines: Vec<String> = targets
        .iter()
        .map(|target| match target {
            AskedTarget::Work { claim, on } => format!("  {claim}: {on:?}"),
            AskedTarget::Words { words, by } => format!("  {words}: {by:?}"),
        })
        .collect();
    lines.join("\n")
}

fn shown(asked: &Asked) -> String {
    let mut lines = Vec::new();
    for make in &asked.makes {
        lines.push(format!(
            "make {}: {}, {:?}",
            make.name, make.says, make.place
        ));
        lines.push(listed(&make.targets));
    }
    for change in &asked.changes {
        match &change.what {
            What::Drop => lines.push(format!("drop {}", change.milestone)),
            What::Set {
                name,
                says,
                targets,
                place,
            } => {
                let milestone = &change.milestone;
                lines.push(format!("change {milestone}: {name:?}, {says:?}, {place:?}"));
                lines.extend(targets.as_ref().map(|targets| listed(targets)));
            }
        }
    }
    lines.join("\n")
}

#[test]
fn each_case_answers_as_its_snapshot() {
    insta::glob!("../milestones", "*.json", |path| {
        let case: Case = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        insta::assert_snapshot!(answer(&case));
    });
}

/// A secret is refused by its field, before any other fault of the file, and
/// no word of the refusal repeats it.
#[test]
fn a_secret_is_refused_by_its_field_alone() {
    let token = format!("ghp_{}", "a1B2".repeat(9));
    let text = format!(
        "[[milestones]]\nname = \"sign-in-by-code\"\nsays = \"Use the token {token}\"\ntragets = []\n"
    );
    match milestone_file::read("next.toml", &text) {
        Err(Unread::Secret(found)) => {
            assert_eq!(found.field, "/milestones/0/says");
            assert!(!found.words().contains(&token));
        }
        other => panic!("{other:?}"),
    }
}

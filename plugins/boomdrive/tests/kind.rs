//! The package of the kind `rollway/plan@1`, read as flume reads it from
//! the source `rollway`, and its statechart: where each end of each stage
//! takes the run. No test reads a prompt for its words
//! (no-task-reads-markdown): each is found by its path alone.

use std::path::{Component, Path, PathBuf};

use toml::Value;
use weir_kinds::{read_package_dir, Identity};

fn package() -> PathBuf {
    rollway_boomdrive::kinds().join("plan@1")
}

/// `text` read as one TOML value, for a table or a list compared whole.
fn value(text: &str) -> Value {
    toml::from_str::<toml::Table>(&format!("v = {text}")).unwrap()["v"].clone()
}

/// The states of the region `main`, as `kind.toml` declares them.
fn states() -> toml::Table {
    let text = std::fs::read_to_string(package().join("kind.toml")).unwrap();
    let declared: toml::Table = toml::from_str(&text).unwrap();
    let main = &declared["kinds"]["plan"]["regions"]["main"];
    assert_eq!(main["initial"].as_str(), Some("walk"));
    main["states"].as_table().unwrap().clone()
}

/// The prompt that a stage's parameters name: a file inside the package,
/// found by its path and never read.
fn prompt_inside(params: &Value) -> String {
    let prompt = params["prompt"].as_str().unwrap();
    let path = Path::new(prompt);
    assert!(
        path.components().all(|c| matches!(c, Component::Normal(_))),
        "{prompt} lies inside the package"
    );
    assert!(package().join(path).is_file(), "{prompt} is a file");
    prompt.to_string()
}

/// The package read through weir's kinds crate as `rollway/plan@1`: one
/// statechart kind `plan` at version 1 that does not land, whose states
/// are walk, answer, propose, settle and done, and each of whose prompts
/// lies inside the package.
#[test]
fn the_package_read_as_flume_reads_it() {
    let held: Identity = "rollway/plan@1".parse().unwrap();
    let read = read_package_dir(&package(), &held).unwrap();
    assert_eq!(read.identity, held);
    let kind = read.kind.statechart().expect("one statechart kind");
    assert_eq!(kind.name(), "plan");
    assert_eq!(kind.version(), 1);
    assert!(!kind.lands);

    let states = states();
    let mut names: Vec<&String> = states.keys().collect();
    names.sort();
    assert_eq!(names, ["answer", "done", "propose", "settle", "walk"]);
    for stage in ["answer", "settle"] {
        prompt_inside(&states[stage]["params"]);
    }
}

/// `main.walk` is a command, `rollway planning walk {{params}}`, whose
/// pass goes to `answer`, and no transition of it reads a failure.
#[test]
fn the_walk_stages_command() {
    let walk = &states()["walk"];
    assert_eq!(walk["machine"].as_str(), Some("command"));
    assert_eq!(
        walk["params"]["command"],
        value(r#"["rollway", "planning", "walk", "{{params}}"]"#)
    );
    assert_eq!(
        walk["transitions"],
        value(r#"[{ when = { final = "passed" }, to = "answer" }]"#)
    );
}

/// `main.answer` is a stage of one agent on `haiku`, whose prompt is
/// `prompts/answer.md` inside the package, whose deliverable is the
/// committed answers, and whose pass goes to `propose`.
#[test]
fn the_answer_stages_form() {
    let answer = &states()["answer"];
    assert_eq!(answer["machine"].as_str(), Some("stage"));
    let params = &answer["params"];
    assert_eq!(
        params["agents"],
        value(r#"[{ model = "haiku", mode = "full" }]"#)
    );
    assert_eq!(prompt_inside(params), "prompts/answer.md");
    assert_eq!(
        params["deliverables"],
        value(r#"["committed:.rollway-planning/answers.json"]"#)
    );
    assert_eq!(
        answer["transitions"],
        value(r#"[{ when = { final = "passed" }, to = "propose" }]"#)
    );
}

/// `main.propose` is a command, `rollway planning propose {{params}}`,
/// that takes one failure on, whose pass goes to `done` and whose failure,
/// which a clash gives, goes to `settle`.
#[test]
fn the_propose_stages_command() {
    let propose = &states()["propose"];
    assert_eq!(propose["machine"].as_str(), Some("command"));
    assert_eq!(
        propose["params"]["command"],
        value(r#"["rollway", "planning", "propose", "{{params}}"]"#)
    );
    assert_eq!(propose["params"]["max_send_backs"].as_integer(), Some(1));
    assert_eq!(
        propose["transitions"],
        value(
            r#"[{ when = { final = "passed" }, to = "done" },
                { when = { final = "failed" }, to = "settle" }]"#
        )
    );
}

/// `main.settle` is a stage of one agent on `opus`, whose prompt is
/// `prompts/settle.md` inside the package, whose deliverable is the
/// committed settled answers, and whose pass goes back to `propose`.
#[test]
fn the_settle_stages_form() {
    let settle = &states()["settle"];
    assert_eq!(settle["machine"].as_str(), Some("stage"));
    let params = &settle["params"];
    assert_eq!(
        params["agents"],
        value(r#"[{ model = "opus", mode = "full" }]"#)
    );
    assert_eq!(prompt_inside(params), "prompts/settle.md");
    assert_eq!(
        params["deliverables"],
        value(r#"["committed:.rollway-planning/settled.json"]"#)
    );
    assert_eq!(
        settle["transitions"],
        value(r#"[{ when = { final = "passed" }, to = "propose" }]"#)
    );
}

/// `main.done` is final and holds no transition, and the kind lands
/// nothing.
#[test]
fn the_final_state() {
    let done = &states()["done"];
    assert_eq!(done["final"].as_bool(), Some(true));
    assert!(done.get("transitions").is_none(), "{done:?}");
    let held: Identity = "rollway/plan@1".parse().unwrap();
    let read = read_package_dir(&package(), &held).unwrap();
    assert!(!read.kind.statechart().unwrap().lands);
}

//! The packages of the kind `rollway/plan`, one for each version, read as
//! flume reads them from the source `rollway`, and their statechart: where
//! each end of each stage takes the run, and what each agent stage sets;
//! and the package of `rollway/bolt`, a bolt's base place. No
//! test reads a prompt for its words (no-task-reads-markdown): each is
//! found by its path alone.

use std::path::{Component, Path, PathBuf};

use toml::Value;
use weir_kinds::{read_package_dir, Identity};

/// The versions whose one ladder answers a question for each thing touched.
const VERSIONS: [u32; 2] = [1, 2];
/// The versions that plan new work by reasoning and changed work by
/// packets.
const REASONS: [u32; 3] = [3, 4, 5];

fn package(version: u32) -> PathBuf {
    rollway_boomdrive::kinds().join(format!("plan@{version}"))
}

/// The agents of a stage of `version` on `model`: from version 2 each sets
/// Claude Code's own window for a stage that judges.
fn agents(version: u32, model: &str) -> Value {
    let programs = match version {
        1 => "",
        _ => ", programs = { claude = { settings = { autoCompactWindow = 600000 } } }",
    };
    value(&format!(
        r#"[{{ model = "{model}", mode = "full"{programs} }}]"#
    ))
}

/// `text` read as one TOML value, for a table or a list compared whole.
fn value(text: &str) -> Value {
    toml::from_str::<toml::Table>(&format!("v = {text}")).unwrap()["v"].clone()
}

/// The states of the region `main`, as the `kind.toml` of `version`
/// declares them.
fn states(version: u32) -> toml::Table {
    let text = std::fs::read_to_string(package(version).join("kind.toml")).unwrap();
    let declared: toml::Table = toml::from_str(&text).unwrap();
    let main = &declared["kinds"]["plan"]["regions"]["main"];
    assert_eq!(main["initial"].as_str(), Some("walk"));
    main["states"].as_table().unwrap().clone()
}

/// The prompt that a stage's parameters name: a file inside the package,
/// found by its path and never read.
fn prompt_inside(version: u32, params: &Value) -> String {
    let prompt = params["prompt"].as_str().unwrap();
    let path = Path::new(prompt);
    assert!(
        path.components().all(|c| matches!(c, Component::Normal(_))),
        "{prompt} lies inside the package"
    );
    assert!(package(version).join(path).is_file(), "{prompt} is a file");
    prompt.to_string()
}

/// Each package read through weir's kinds crate as its own identity: one
/// statechart kind `plan` at its version that does not land, whose states
/// are walk, answer, propose, settle and done, and each of whose prompts
/// lies inside the package.
#[test]
fn the_package_read_as_flume_reads_it() {
    for version in VERSIONS {
        let held: Identity = format!("rollway/plan@{version}").parse().unwrap();
        let read = read_package_dir(&package(version), &held).unwrap();
        assert_eq!(read.identity, held);
        let kind = read.kind.statechart().expect("one statechart kind");
        assert_eq!(kind.name(), "plan");
        assert_eq!(kind.version(), u64::from(version));
        assert!(!kind.lands);

        let states = states(version);
        let mut names: Vec<&String> = states.keys().collect();
        names.sort();
        assert_eq!(names, ["answer", "done", "propose", "settle", "walk"]);
        for stage in ["answer", "settle"] {
            prompt_inside(version, &states[stage]["params"]);
        }
    }
}

/// `main.walk` is a command, `rollway planning walk {{params}}`, whose
/// pass goes to `answer`, and no transition of it reads a failure.
#[test]
fn the_walk_stages_command() {
    for version in VERSIONS {
        let walk = &states(version)["walk"];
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
}

/// `main.answer` is a stage of one agent on `haiku`, which from version 2
/// sets its `autoCompactWindow` to 600000, whose prompt is
/// `prompts/answer.md` inside the package, whose deliverable is the
/// committed answers, and whose pass goes to `propose`.
#[test]
fn the_answer_stages_form() {
    for version in VERSIONS {
        let answer = &states(version)["answer"];
        assert_eq!(answer["machine"].as_str(), Some("stage"));
        let params = &answer["params"];
        assert_eq!(params["agents"], agents(version, "haiku"));
        assert_eq!(prompt_inside(version, params), "prompts/answer.md");
        assert_eq!(
            params["deliverables"],
            value(r#"["committed:.rollway-planning/answers.json"]"#)
        );
        assert_eq!(
            answer["transitions"],
            value(r#"[{ when = { final = "passed" }, to = "propose" }]"#)
        );
    }
}

/// `main.propose` is a command, `rollway planning propose {{params}}`,
/// that takes one failure on, whose pass goes to `done` and whose failure,
/// which a clash gives, goes to `settle`.
#[test]
fn the_propose_stages_command() {
    for version in VERSIONS {
        let propose = &states(version)["propose"];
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
}

/// `main.settle` is a stage of one agent on `opus`, which from version 2
/// sets its `autoCompactWindow` to 600000, whose prompt is
/// `prompts/settle.md` inside the package, whose deliverable is the
/// committed settled answers, and whose pass goes back to `propose`.
#[test]
fn the_settle_stages_form() {
    for version in VERSIONS {
        let settle = &states(version)["settle"];
        assert_eq!(settle["machine"].as_str(), Some("stage"));
        let params = &settle["params"];
        assert_eq!(params["agents"], agents(version, "opus"));
        assert_eq!(prompt_inside(version, params), "prompts/settle.md");
        assert_eq!(
            params["deliverables"],
            value(r#"["committed:.rollway-planning/settled.json"]"#)
        );
        assert_eq!(
            settle["transitions"],
            value(r#"[{ when = { final = "passed" }, to = "propose" }]"#)
        );
    }
}

/// `main.done` is final and holds no transition, and the kind lands
/// nothing.
#[test]
fn the_final_state() {
    for version in VERSIONS {
        let done = &states(version)["done"];
        assert_eq!(done["final"].as_bool(), Some(true));
        assert!(done.get("transitions").is_none(), "{done:?}");
        let held: Identity = format!("rollway/plan@{version}").parse().unwrap();
        let read = read_package_dir(&package(version), &held).unwrap();
        assert!(!read.kind.statechart().unwrap().lands);
    }
}

/// The plugin's kinds folder holds a package for each version that these
/// tests read, and no other.
#[test]
fn each_package_is_read() {
    let mut held: Vec<String> = std::fs::read_dir(rollway_boomdrive::kinds())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    held.sort();
    let plans = VERSIONS.into_iter().chain(REASONS);
    let plans = plans.map(|version| format!("plan@{version}"));
    let kinds: Vec<String> = ["bolt@1".to_owned()].into_iter().chain(plans).collect();
    assert_eq!(held, kinds);
}

/// Versions 3 to 5 read through weir's kinds crate: each one statechart kind
/// at its version that does not land, with its seven states.
#[test]
fn the_versions_that_reason_read_as_flume_reads_them() {
    for version in REASONS {
        let held: Identity = format!("rollway/plan@{version}").parse().unwrap();
        let read = read_package_dir(&package(version), &held).unwrap();
        assert_eq!(read.identity, held);
        let kind = read.kind.statechart().expect("one statechart kind");
        assert_eq!(
            (kind.name(), kind.version(), kind.lands),
            ("plan", u64::from(version), false)
        );
        let states = states(version);
        let mut names: Vec<&String> = states.keys().collect();
        names.sort();
        assert_eq!(
            names,
            [
                "answer",
                "answer-first",
                "done",
                "plan",
                "propose",
                "settle",
                "walk"
            ]
        );
        assert_eq!(states["done"], value("{ final = true }"));
    }
}

/// The two commands of versions 3 to 5: the walk's exit takes the run to the model
/// that what is due needs, and each refusal of `propose` to the session
/// that wrote what it refuses. No transition reads another failure.
#[test]
fn the_commands_of_the_versions_that_reason() {
    for version in REASONS {
        let states = states(version);
        assert_eq!(
            states["walk"],
            value(
                r#"{ machine = "command", params = { command = ["rollway", "planning", "find", "{{params}}"] }, transitions = [
                { when = { ev = "stage.exit", is = 5 }, to = "answer" },
                { when = { ev = "stage.exit", is = 6 }, to = "answer-first" },
                { when = { ev = "stage.exit", is = 7 }, to = "propose" },
                { when = { final = "passed" }, to = "plan" }] }"#
            )
        );
        assert_eq!(
            states["propose"],
            value(
                r#"{ machine = "command", params = { command = ["rollway", "planning", "change", "{{params}}"], max_send_backs = 2 }, transitions = [
                { when = { ev = "stage.exit", is = 4 }, to = "plan" },
                { when = { ev = "stage.exit", is = 3 }, to = "settle" },
                { when = { final = "passed" }, to = "done" }] }"#
            )
        );
    }
}

/// The agent stages of versions 3 to 5: each its model, its window, its prompt inside
/// the package, its deliverable and where its pass goes.
#[test]
fn the_agents_of_the_versions_that_reason() {
    for version in REASONS {
        let states = states(version);
        for (stage, model, prompt, file, to) in [
            ("answer", "haiku", "answer", "answers", "propose"),
            ("answer-first", "haiku", "answer", "answers", "plan"),
            ("plan", "opus", "plan", "plan", "propose"),
            ("settle", "opus", "settle", "settled", "propose"),
        ] {
            let held = &states[stage];
            assert_eq!(held["machine"].as_str(), Some("stage"), "{stage}");
            let params = &held["params"];
            assert_eq!(params["agents"], agents(version, model), "{stage}");
            assert_eq!(
                prompt_inside(version, params),
                format!("prompts/{prompt}.md")
            );
            assert_eq!(
                params["deliverables"],
                value(&format!(r#"["committed:.rollway-planning/{file}.json"]"#))
            );
            assert_eq!(
                held["transitions"],
                value(&format!(
                    r#"[{{ when = {{ final = "passed" }}, to = "{to}" }}]"#
                ))
            );
        }
    }
}

/// Version 5 runs as version 4 does, state for state: its session stops
/// short for an answer inside `plan`, which moves no state and counts
/// against no bound.
#[test]
fn version_5_asks_with_no_change_of_the_chart() {
    assert_eq!(states(5), states(4));
}

/// The package of `rollway/bolt@1` read through weir's kinds crate as its
/// own identity: a base place, with no stage of its own, that lands its
/// branch `bolt/<name>` and is mended by flume's fix.
#[test]
fn the_bolts_package() {
    let held: Identity = "rollway/bolt@1".parse().unwrap();
    let folder = rollway_boomdrive::kinds().join("bolt@1");
    let read = read_package_dir(&folder, &held).unwrap();
    assert_eq!(read.identity, held);
    assert!(read.kind.statechart().is_none());
    let text = std::fs::read_to_string(folder.join("kind.toml")).unwrap();
    let declared: toml::Table = toml::from_str(&text).unwrap();
    assert_eq!(
        declared["kinds"]["bolt"],
        value(
            r#"{ version = 1, branch = "bolt", lands = true, stages = [], landing_fix = "flume/fix@1", max_landing_fixes = 3 }"#
        )
    );
}

//! The packages of the kind `rollway/plan`, one for each version, read as
//! flume reads them from the source `rollway`, and their statechart: where
//! each end of each stage takes the run, and what each agent stage sets;
//! and the package of `rollway/bolt`, a bolt's base place. No test reads a
//! prompt for its words (no-task-reads-markdown): each is found by its path,
//! and held to its bytes where a drive has taken it. What a prompt shows as an
//! example is a file of `tests/examples/`, which the prompt's writers keep
//! equal to it.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use toml::Value;
use weir_kinds::{read_package_dir, Identity};

/// The versions whose one ladder answers a question for each thing touched.
const VERSIONS: [u32; 2] = [1, 2];
/// The versions that plan new work by reasoning and changed work by
/// packets.
const REASONS: [u32; 7] = [3, 4, 5, 7, 8, 9, 10];
/// The stages of those versions that run an agent.
const AGENT_STAGES: [&str; 4] = ["answer", "answer-first", "plan", "settle"];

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
    let mut kinds: Vec<String> = ["bolt@1".to_owned()].into_iter().chain(plans).collect();
    kinds.sort();
    assert_eq!(held, kinds);
}

/// Versions 3 to 10 read through weir's kinds crate: each one statechart kind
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

/// The two commands of versions 3 to 10: the walk's exit takes the run to the model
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

/// The agent stages of versions 3 to 10: each its model, its window, its prompt inside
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

/// Versions 4 to 10 run as version 3 does, state for state, but for what
/// version 10 lists that its agents start with: their session stops short for an
/// answer inside `plan`, which moves no state and counts against no bound.
#[test]
fn the_versions_that_ask_change_no_state_of_the_chart() {
    for version in [4, 5, 7, 8, 9, 10] {
        let mut states = states(version);
        if version == 10 {
            for stage in AGENT_STAGES {
                let params = states[stage]["params"].as_table_mut().unwrap();
                for list in ["context", "skills", "tools"] {
                    assert!(params.remove(list).is_some(), "{stage} gives {list}");
                }
            }
        }
        assert_eq!(states, self::states(3), "version {version}");
    }
}

/// Each agent of version 10 lists what it starts with: the goals, the
/// repository's rules, the intent and the brief, in that order, Boom's skill and
/// the six tools that every stage has; `plan` has the web's two beside them.
#[test]
fn what_each_agent_of_version_10_starts_with() {
    let states = states(10);
    for stage in AGENT_STAGES {
        let params = &states[stage]["params"];
        assert_eq!(
            params["context"],
            value(
                r#"["goals",
                { from = "boom", of = "repository", kinds = ["invariant", "decision", "assumption"] },
                "intent", "brief"]"#
            ),
            "{stage}"
        );
        assert_eq!(params["skills"], value(r#"["boom:using-boom"]"#), "{stage}");
        let web = match stage {
            "plan" => r#", "search", "fetch""#,
            _ => "",
        };
        assert_eq!(
            params["tools"],
            value(&format!(
                r#"["shell", "wait", "skill", "read", "edit", "write"{web}]"#
            )),
            "{stage}"
        );
    }
}

/// Each version that a drive has taken is as the drive took it, byte for
/// byte, by the content hash that a lock records.
#[test]
fn a_version_that_a_drive_has_taken_never_changes() {
    for (version, hash) in [
        (
            1,
            "sha256:d7a074db4ee64603b998de12282e2283ed7444b20a547f421ab5071fe5bb211e",
        ),
        (
            2,
            "sha256:020c144ed064a9ffd036f4fa998232f60b665cc831ad35c47425cb77e354f348",
        ),
        (
            3,
            "sha256:8beb6bd87502d6315a1a399d65fb8d45abb40bd61bb04aa59c8fe0f7f8b7ed0c",
        ),
        (
            7,
            "sha256:171cceb72f12fb9bb72db2bc4f98563670052b13050bb2b6193660110ea3ac5e",
        ),
    ] {
        let held: Identity = format!("rollway/plan@{version}").parse().unwrap();
        let read = read_package_dir(&package(version), &held).unwrap();
        assert_eq!(read.hash, hash.parse().unwrap(), "version {version}");
    }
}

/// Every field of the file `plan.json` that the Rollway which runs version 3
/// reads. It refuses a file with any other.
const PLAN_FIELDS: [&str; 46] = [
    "work",
    "work.units",
    "work.units[].repository",
    "work.units[].unit",
    "work.units[].outcome",
    "work.units[].kind",
    "work.units[].points",
    "work.units[].rules",
    "work.units[].paths",
    "work.units[].waits",
    "work.made",
    "work.made[].repository",
    "work.made[].rule",
    "work.made[].by",
    "work.made[].why",
    "work.none",
    "work.none[].repository",
    "work.none[].rule",
    "work.none[].why",
    "work.missing",
    "work.missing[].repository",
    "work.missing[].units",
    "work.missing[].rule",
    "work.missing[].missing",
    "plan",
    "plan.new_bolts",
    "plan.new_bolts[].repository",
    "plan.new_bolts[].bolt",
    "plan.new_bolts[].goal",
    "plan.new_bolts[].why",
    "plan.places",
    "plan.places[].repository",
    "plan.places[].unit",
    "plan.places[].bolt",
    "plan.places[].why",
    "plan.bolts",
    "plan.bolts[].repository",
    "plan.bolts[].bolt",
    "plan.bolts[].answer",
    "plan.bolts[].paths",
    "plan.bolts[].why",
    "plan.beside",
    "plan.beside[].repository",
    "plan.beside[].bolts",
    "plan.beside[].paths",
    "plan.beside[].why",
];

/// Every field of the file `answers.json` that the same Rollway reads.
const ANSWER_FIELDS: [&str; 10] = [
    "answers",
    "answers[].question",
    "answers[].answer",
    "answers[].words",
    "answers[].units",
    "answers[].units[].unit",
    "answers[].units[].kind",
    "answers[].units[].words",
    "answers[].units[].points",
    "answers[].units[].waits",
];

/// What version 10 has an agent say of each answer that a person gave it, under
/// the field `answered` of its file.
const ANSWERED_FIELDS: [&str; 6] = [
    "answered",
    "answered[].repository",
    "answered[].question",
    "answered[].answer",
    "answered[].rule",
    "answered[].why",
];

/// Each field of `value` by its path, `[]` for the items of a list.
fn fields(value: &serde_json::Value, at: &str, found: &mut BTreeSet<String>) {
    match value {
        serde_json::Value::Object(held) => {
            for (name, inner) in held {
                let path = match at {
                    "" => name.clone(),
                    _ => format!("{at}.{name}"),
                };
                fields(inner, &path, found);
                found.insert(path);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                fields(item, &format!("{at}[]"), found);
            }
        }
        _ => {}
    }
}

/// What version 4 has an agent write is read by the Rollway that runs
/// version 3: its examples hold no field that this Rollway refuses, and the
/// prompts of its two stages that answer packets are those of version 3.
#[test]
fn what_version_4_writes_is_read_by_the_rollway_of_version_3() {
    for (file, known) in [
        ("plan@4-plan.json", &PLAN_FIELDS[..]),
        ("plan@4-answers.json", &ANSWER_FIELDS[..]),
    ] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/examples");
        let text = std::fs::read_to_string(path.join(file)).unwrap();
        let mut found = BTreeSet::new();
        fields(&serde_json::from_str(&text).unwrap(), "", &mut found);
        assert!(!found.is_empty(), "{file} holds an example");
        let unknown: Vec<_> = found
            .iter()
            .filter(|field| !known.contains(&field.as_str()))
            .collect();
        assert!(unknown.is_empty(), "{file} holds {unknown:?}");
    }
    for prompt in ["prompts/answer.md", "prompts/settle.md"] {
        let of = |version| std::fs::read(package(version).join(prompt)).unwrap();
        assert!(of(4) == of(3), "{prompt} is that of version 3");
    }
}

/// Each example answer of the two prompts of versions 9 and 10 that answer packets holds no
/// field but those of the versions before, `change` and version 10's `answered`; one of each prompt is an
/// amend of a started unit with its words and its change; and `settle` is told of
/// the clash of a started unit.
#[test]
fn what_versions_9_and_10_say_of_a_started_unit() {
    let read = |file: &str| -> serde_json::Value {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/examples");
        serde_json::from_str(&std::fs::read_to_string(path.join(file)).unwrap()).unwrap()
    };
    let known = [
        "answers[].bolt",
        "answers[].goal",
        "answers[].why",
        "answers[].change",
    ];
    for file in [
        "plan@9-answers.json",
        "plan@9-settled.json",
        "plan@10-answers.json",
        "plan@10-settled.json",
    ] {
        let shown = read(file);
        let mut found = BTreeSet::new();
        fields(&shown, "", &mut found);
        let is_known = |field: &&String| {
            known.contains(&field.as_str())
                || ANSWER_FIELDS.contains(&field.as_str())
                || file.starts_with("plan@10") && ANSWERED_FIELDS.contains(&field.as_str())
        };
        let unknown: Vec<_> = found.iter().filter(|field| !is_known(field)).collect();
        assert!(unknown.is_empty(), "{file} holds {unknown:?}");
        let answers = shown["answers"].as_array().unwrap().iter();
        let changes: Vec<_> = answers
            .filter(|answer| answer.get("change").is_some())
            .collect();
        assert_eq!(changes.len(), 1, "{file}");
        assert_eq!(changes[0]["answer"], "amend", "{file}");
        assert!(changes[0]["words"].is_string(), "{file}");
    }
    for file in ["plan@9-clashes.json", "plan@10-clashes.json"] {
        let clashes = read(file);
        let clashes = clashes.as_array().unwrap();
        assert!(clashes.iter().any(|kind| kind == "unit-started"), "{file}");
    }
}

/// Adds to `found` each text that `value` holds under one of `names`.
fn texts<'a>(value: &'a serde_json::Value, names: &[&str], found: &mut Vec<&'a str>) {
    match value {
        serde_json::Value::Object(held) => {
            for (name, inner) in held {
                if names.contains(&name.as_str()) {
                    found.extend(inner.as_str());
                }
                texts(inner, names, found);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                texts(item, names, found);
            }
        }
        _ => {}
    }
}

/// Each unit's words and each new bolt's goal that version 10 shows an agent open
/// with a title: a line of at most 72 characters with no full stop, an empty line,
/// and words under it. Its plan holds no field but those of version 4's, `begun` and `answered`.
#[test]
fn what_version_10_shows_opens_with_a_title() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/examples");
    for (file, count) in [
        ("plan@10-plan.json", 2),
        ("plan@10-answers.json", 4),
        ("plan@10-settled.json", 4),
    ] {
        let text = std::fs::read_to_string(path.join(file)).unwrap();
        let shown: serde_json::Value = serde_json::from_str(&text).unwrap();
        let mut found = Vec::new();
        texts(&shown, &["outcome", "goal", "words"], &mut found);
        assert_eq!(found.len(), count, "{file}");
        for words in found {
            let (title, rest) = words.split_once("\n\n").expect(words);
            assert!(!title.is_empty() && title.chars().count() <= 72, "{words}");
            assert!(!title.contains('\n') && !title.ends_with('.'), "{words}");
            assert!(!rest.trim().is_empty(), "{words}");
        }
        if file == "plan@10-plan.json" {
            let mut held = BTreeSet::new();
            fields(&shown, "", &mut held);
            held.retain(|field| !PLAN_FIELDS.contains(&field.as_str()));
            let answered = ANSWERED_FIELDS.map(|field| format!("work.{field}"));
            let known = answered.into_iter().chain(["plan.begun".to_owned()]);
            assert_eq!(held, known.collect::<BTreeSet<_>>());
        }
    }
}

/// Each file of version 10 shows an answer that ended as a rule and one that ended as
/// why it needs none, and no answer that has both or neither.
#[test]
fn what_version_10_shows_of_an_answer() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/examples");
    for (file, list) in [
        ("plan@10-plan.json", "/work/answered"),
        ("plan@10-answers.json", "/answered"),
        ("plan@10-settled.json", "/answered"),
    ] {
        let text = std::fs::read_to_string(path.join(file)).unwrap();
        let shown: serde_json::Value = serde_json::from_str(&text).unwrap();
        let shown = shown.pointer(list).unwrap().as_array().unwrap();
        let rules = shown.iter().filter(|one| one.get("rule").is_some()).count();
        assert_eq!((rules, shown.len()), (1, 2), "{file}");
        for one in shown {
            assert_ne!(one.get("rule").is_some(), one.get("why").is_some(), "{one}");
        }
    }
}

/// The set of questions that version 10 shows an agent keeps to the text on asking:
/// each question can stay open, and is the last line of its `text`, of at most 15
/// words; advice and `only_if` name an option that is there.
#[test]
fn what_version_10_shows_of_a_question() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/examples");
    let text = std::fs::read_to_string(path.join("plan@10-questions.json")).unwrap();
    let shown: serde_json::Value = serde_json::from_str(&text).unwrap();
    let asked = shown["questions"].as_array().unwrap();
    let offers = |question: &serde_json::Value, option: &serde_json::Value| {
        let options = question["options"].as_array().unwrap();
        options.iter().any(|one| one["id"] == *option)
    };
    assert!(!asked.is_empty());
    for one in asked {
        assert_eq!(one["optional"], true, "{one}");
        let question = one["text"].as_str().unwrap().lines().last().unwrap();
        assert!(question.ends_with('?'), "{question}");
        assert!(question.split_whitespace().count() <= 15, "{question}");
        if let Some(advice) = one.get("advice") {
            assert!(offers(one, &advice["option"]), "{one}");
            assert!(advice["why"].is_string(), "{one}");
        }
        if let Some(only_if) = one.get("only_if") {
            let first = asked
                .iter()
                .find(|first| first["id"] == only_if["question"]);
            assert!(offers(first.unwrap(), &only_if["option"]), "{one}");
        }
    }
}

/// Each new bolt that version 10 shows an agent, one with a goal, has a name of five
/// words at most.
#[test]
fn what_version_10_shows_names_a_bolt_in_five_words() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/examples");
    for (file, lists) in [
        ("plan@10-plan.json", "/plan/new_bolts"),
        ("plan@10-answers.json", "/answers"),
        ("plan@10-settled.json", "/answers"),
    ] {
        let text = std::fs::read_to_string(path.join(file)).unwrap();
        let shown: serde_json::Value = serde_json::from_str(&text).unwrap();
        let shown = shown.pointer(lists).unwrap().as_array().unwrap();
        let new = shown.iter().filter(|one| one.get("goal").is_some());
        let names: Vec<&str> = new.map(|one| one["bolt"].as_str().unwrap()).collect();
        assert!(!names.is_empty(), "{file}");
        for name in names {
            assert!(name.split('-').count() <= 5, "{file}: {name}");
        }
    }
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

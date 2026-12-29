//! What a rule leaves open under `Still open:`, from the rule's text to the
//! words of the unit that needs it: of a new rule by the session's plan, and
//! of a changed one by the small model's answer.

use rollway_rules::{Does, ProposedUnit};

use super::*;

const PICTURE: &str = "Which picture stands beside the greeting?";
const WORDS: &str = "What does the greeting say on a birthday?";
/// The words of `name-the-reader` as the plan holds them.
const HELD: &str = "The words of name-the-reader.";

/// The text under a rule that ends with `questions`.
fn leaves_open(questions: &[&str]) -> String {
    let questions: Vec<String> = questions.iter().map(|one| format!("- {one}")).collect();
    format!("By name.\n\nStill open:\n\n{}", questions.join("\n"))
}

/// A run on `rule`, whose text ends with `questions` and which binds
/// `contexts`.
async fn over_open(kit: &Kit, rule: &str, questions: &[&str], contexts: &[&str]) -> Run3 {
    let mut run = over_a_plan(kit, &[rule]).await;
    let open = Scripted::default();
    // The first answer that is scripted for a call is the one it gets.
    says(&open, rule, &leaves_open(questions), contexts, &[]);
    let programs = boom_after(open, &[], "none@000000000000");
    holds(&programs, &run.folder, RUNS);
    run.host.run = Box::new(programs);
    run
}

/// The one unit that the waiting proposal touches.
async fn proposed(kit: &Kit) -> ProposedUnit {
    let (standing, _) = support::store(kit).read().await.unwrap();
    let waiting = standing.proposals.iter().find(|each| each.waits()).unwrap();
    let mut units = standing.proposed(&waiting.proposal, 0).unwrap().units;
    assert_eq!(units.len(), 1, "{units:?}");
    units.remove(0)
}

/// The answer that keeps the unit's words and adds what the rule leaves open.
fn adds(question: &str) -> Value {
    let words = format!("Missing: {question}\n{HELD}");
    json!({"question": 1, "answer": "amend", "words": words})
}

/// A new rule with two open questions: the session reads both. The answer to
/// one stands in the unit's outcome, and the one that stayed open opens the
/// unit's words.
#[test]
fn a_new_rule_with_two_open_questions() {
    kit::run(Setup::default(), |kit| async move {
        let mut run = over_open(&kit, LANGUAGE, &[PICTURE, WORDS], &[]).await;
        let shown = run.finds().await;
        assert_eq!(shown.exit, 0, "{shown:?}");
        let given = std::fs::read_to_string(run.folder.join(".rollway-planning/given.md")).unwrap();
        for held in ["Still open:", PICTURE, WORDS] {
            assert!(given.contains(held), "{held}: {given}");
        }

        let outcome = "A greeting says \"Many happy returns\" on a birthday.";
        let mut greets = unit("greet-on-a-birthday", &[LANGUAGE], &["src/greet.rs"], &[]);
        greets["outcome"] = json!(outcome);
        let mut open = missing(&["greet-on-a-birthday"], PICTURE);
        open["rule"] = json!(LANGUAGE);
        let plan = json!({
            "work": {"units": [greets], "missing": [open]},
            "plan": {
                "places": [place("greet-on-a-birthday", Some("greetings"))],
                "bolts": [answer("greetings", "amend")],
            },
        });
        let shown = run.changes(Some(&plan)).await;
        assert_eq!(shown.exit, 0, "{shown:?}");
        let unit = proposed(&kit).await;
        assert_eq!(unit.does, Does::Add);
        assert_eq!(unit.words, format!("Missing: {PICTURE}\n{outcome}"));
    });
}

/// A changed rule with an open question, whose planned unit keeps its words:
/// the small model is given the question among the lines that differ, and its
/// one line `Missing:` is on the unit, at the rule's new version.
#[test]
fn a_changed_rule_whose_unit_keeps_its_words() {
    kit::run(Setup::default(), |kit| async move {
        let mut run = over_open(&kit, NAMES, &[PICTURE], &[]).await;
        assert_eq!(run.finds().await.exit, 5);
        let asked = run_file(&run.folder, "questions.json");
        let differs = asked["questions"][0]["differs"].as_array().unwrap();
        for came in ["+ Still open:".to_owned(), format!("+ - {PICTURE}")] {
            assert!(differs.contains(&json!(came)), "{came}: {differs:?}");
        }

        answered(&run.folder, vec![adds(PICTURE)]);
        let shown = run.changes(None).await;
        assert_eq!(shown.exit, 0, "{shown:?}");
        let unit = proposed(&kit).await;
        assert_eq!((unit.does, unit.id), (Does::Change, support::id(0xc1)));
        assert_eq!(unit.words, format!("Missing: {PICTURE}\n{HELD}"));
        assert_eq!(unit.claims, [NAMES]);
    });
}

/// The same change across a context's edge: the larger model settles the
/// question, keeps the line, and the line is on the unit.
#[test]
fn what_is_settled_keeps_the_line() {
    kit::run(Setup::default(), |kit| async move {
        let mut run = over_open(&kit, NAMES, &[PICTURE], &["mail", "greeting"]).await;
        assert_eq!(run.finds().await.exit, 5);
        answered(&run.folder, vec![adds(PICTURE)]);
        let shown = run.changes(None).await;
        assert_eq!(shown.exit, 3, "{shown:?}");
        let clashes = run_file(&run.folder, "clashes.json");
        assert_eq!(clashes["clashes"][0]["clash"], "crosses-context");

        let settled = json!({"answers": [adds(PICTURE)]});
        wrote(&run.folder, "settled.json", &settled);
        let shown = run.changes(None).await;
        assert_eq!(shown.exit, 0, "{shown:?}");
        let unit = proposed(&kit).await;
        assert_eq!(unit.words, format!("Missing: {PICTURE}\n{HELD}"));
        assert_eq!(unit.claims, [NAMES]);
    });
}

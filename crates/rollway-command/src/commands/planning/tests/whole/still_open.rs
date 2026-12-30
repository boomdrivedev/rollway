//! What a rule leaves open under `Still open:`, from the rule's text to the
//! words of the unit that needs it: of a new rule by the session's plan, and
//! of a changed one by the small model's answer.

use rollway_rules::{Does, ProposedUnit};

use super::*;

const PICTURE: &str = "Which picture stands beside the greeting?";
const WORDS: &str = "What does the greeting say on a birthday?";
/// The words of `name-the-reader` as the plan holds them.
const HELD: &str = "The words of name-the-reader.";
const LANGUAGE_OLD: &str = "a-greeting-is-in-the-readers-language@303030303030";
const STORED_OLD: &str = "a-greeting-is-stored-once@606060606060";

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
        let differs = asked["questions"][0]["rules"][0]["differs"]
            .as_array()
            .unwrap();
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

/// A unit with two changed rules, each with an open question: one question
/// gives both rules, and the one answer puts both lines on the unit, at both
/// new versions. So too where another unit makes one of the two hold already.
#[test]
fn a_unit_with_two_changed_rules() {
    for is_covered in [false, true] {
        kit::run(Setup::default(), move |kit| async move {
            let mut run = over_a_plan(&kit, &[LANGUAGE, STORED]).await;
            let bolt = support::id(0xb1);
            let unit = |id: u8, name: &str, rules: &[&str]| {
                let mut unit = support::unit(&support::id(id), Some(&bolt), name, &[]);
                unit["claims"] = json!(rules);
                unit
            };
            let mut units = vec![unit(0xc4, "greet-aloud", &[LANGUAGE_OLD, STORED_OLD])];
            if is_covered {
                units.push(unit(0xc5, "store-a-greeting", &[STORED]));
            }
            let host = support::host(&kit, "");
            support::approved(&host, support::id(0xa3), &[], &units).await;
            let open = Scripted::default();
            says(&open, LANGUAGE, &leaves_open(&[WORDS]), &[], &[]);
            says(&open, STORED, &leaves_open(&[PICTURE]), &[], &[]);
            says(&open, LANGUAGE_OLD, "By name.", &[], &[]);
            says(&open, STORED_OLD, "By name.", &[], &[]);
            let programs = boom_after(open, &[], "none@000000000000");
            holds(&programs, &run.folder, RUNS);
            run.host.run = Box::new(programs);

            let shown = run.finds().await;
            assert_eq!(shown.exit, 5, "{shown:?}");
            let asked = run_file(&run.folder, "questions.json");
            let asked = asked["questions"].as_array().unwrap();
            assert_eq!(asked.len(), 1, "{asked:?}");
            assert_eq!(asked[0]["unit"]["name"], "greet-aloud");
            let rules = asked[0]["rules"].as_array().unwrap();
            assert_eq!(rules.len(), 2, "{rules:?}");
            for (rule, (names, claim, question)) in rules.iter().zip([
                (LANGUAGE_OLD, LANGUAGE, WORDS),
                (STORED_OLD, STORED, PICTURE),
            ]) {
                assert_eq!(rule["names"], names);
                assert_eq!(rule["claim"], claim);
                assert_eq!(rule["statement"], format!("The words of {claim}."));
                let differs = rule["differs"].as_array().unwrap();
                let came = json!(format!("+ - {question}"));
                assert!(differs.contains(&came), "{came}: {differs:?}");
            }

            let words = format!("Missing: {WORDS}\nMissing: {PICTURE}\nThe words of greet-aloud.");
            let amends = json!({"question": 1, "answer": "amend", "words": words});
            answered(&run.folder, vec![amends]);
            let shown = run.changes(None).await;
            assert_eq!(shown.exit, 0, "{shown:?}");
            let unit = proposed(&kit).await;
            assert_eq!(unit.id, support::id(0xc4));
            assert_eq!(unit.words, words);
            assert_eq!(unit.claims, [LANGUAGE, STORED]);
        });
    }
}

/// A rule that changed while its unit was at work: a packet asks of the unit.
/// Once the unit has merged, the rule is due as new work, and the session is
/// given what the rule leaves open.
#[test]
fn a_rule_that_changed_while_its_unit_was_at_work() {
    kit::run(Setup::default(), |kit| async move {
        let mut run = over_open(&kit, NAMES, &[PICTURE], &[]).await;
        let (unit, host) = (support::id(0xc1), support::host(&kit, ""));
        let started = json!({
            "unit": unit, "place": support::PLACE, "branch": "bolt/greetings",
            "at": support::AT, "seq": 20,
        });
        support::write(&host, "v1.UnitStarted", started).await;
        let shown = run.finds().await;
        assert_eq!(shown.exit, 5, "{shown:?}");
        let found = run_file(&run.folder, "found.json");
        assert_eq!(found["held"], json!([]));
        let asked = run_file(&run.folder, "questions.json");
        assert_eq!(asked["questions"][0]["begun"], true);

        let merged = json!({
            "unit": unit, "branch": "bolt/greetings", "revision": "a".repeat(40),
            "at": support::AT, "seq": 21,
        });
        support::write(&host, "v1.UnitMerged", merged).await;
        let shown = run.finds().await;
        assert_eq!(shown.exit, 0, "{shown:?}");
        let found = run_file(&run.folder, "found.json");
        assert_eq!(found["held"], json!([]));
        assert_eq!(found["due"][0]["rule"], NAMES);
        assert_eq!(found["due"][0]["is"], "new");
        let given = std::fs::read_to_string(run.folder.join(".rollway-planning/given.md")).unwrap();
        for held in ["Still open:", PICTURE] {
            assert!(given.contains(held), "{held}: {given}");
        }
    });
}

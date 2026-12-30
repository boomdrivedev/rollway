//! What a person answered a run: a rule that its agent proposed, or why none
//! is needed, from the agent's file to the sheet and to the next run.

use super::*;

const PAYS: &str = "a-price-is-paid-in-one-payment@888888888888";
const SAYS_RULE: &str = "Can a buyer pay in parts? Only the whole. The rule for it: a-price-is-paid-in-one-payment@888888888888.";
const SAYS_NONE: &str =
    "Which account do buyers pay into? The one of the shop. No rule: It is of this one page.";

fn by_rule(rule: &str) -> Value {
    json!({
        "repository": ROLLWAY, "question": "Can a buyer pay in parts?",
        "answer": "Only the whole", "rule": rule,
    })
}

fn by_why() -> Value {
    json!({
        "repository": ROLLWAY, "question": "Which account do buyers pay into?",
        "answer": "The one of the shop.", "why": "It is of this one page.",
    })
}

/// A run on `rules` whose Boom holds the proposed rule [`PAYS`] too.
async fn over_answers(kit: &Kit, rules: &[&str]) -> Run3 {
    let mut run = over_a_plan(kit, rules).await;
    run.host.run = Box::new(programs(&run.folder));
    run
}

fn programs(folder: &Path) -> Scripted {
    let boom = boom(&[], "none@000000000000");
    says(&boom, PAYS, "", &[], &[]);
    holds(&boom, folder, RUNS);
    boom
}

/// Both answers stand in what the run says, on the sheet once the run's files
/// are gone, and in what a later run on the repository is given.
#[test]
fn an_answer_ends_as_a_rule_or_as_why_none() {
    kit::run(Setup::default(), |kit| async move {
        let mut run = over_answers(&kit, &FOUR).await;
        run.finds().await;
        let given = || std::fs::read_to_string(run.folder.join(".rollway-planning/given.md"));
        assert!(!given().unwrap().contains("answered planning before"));
        let mut plan = four_ways();
        plan["work"]["answered"] = json!([by_rule(PAYS), by_why()]);
        let shown = run.changes(Some(&plan)).await;
        assert_eq!(shown.exit, 0, "{shown:?}");
        let words = flat(&shown.stdout());
        let heading = "What became of your answers:";
        for says in [heading, SAYS_RULE, SAYS_NONE] {
            assert!(words.contains(&flat(says)), "{says}: {words}");
        }
        let planned = run_file(&run.folder, "planned.json");
        assert_eq!(planned["answered"], plan["work"]["answered"]);

        std::fs::remove_dir_all(run.folder.join(".rollway-planning")).unwrap();
        for full in [false, true] {
            let mut host = support::host(&kit, "");
            let sheet = crate::commands::show::show(&mut host, None, full).await;
            let text = sheet.unwrap().text();
            for says in [SAYS_RULE, SAYS_NONE] {
                let says = flat(&format!("answered: {says}"));
                assert!(flat(&text).contains(&says), "{says}: {text}");
            }
            assert!(!text.contains("a signal came in"), "{text}");
        }

        run.file = params(&kit, &brief_of(vec![due(ROLLWAY, &[NAMES])], vec![]));
        run.finds().await;
        let given = std::fs::read_to_string(run.folder.join(".rollway-planning/given.md")).unwrap();
        let (_, before) = given
            .split_once("## What a person answered planning before\n")
            .unwrap();
        for says in [SAYS_RULE, SAYS_NONE] {
            assert_eq!(before.matches(&format!("- {says}\n")).count(), 1, "{given}");
        }
    });
}

/// Each answer that ends as neither, as both, or as a rule that Boom does not
/// hold goes back to the session.
#[test]
fn an_answer_that_ends_as_nothing_is_refused() {
    kit::run(Setup::default(), |kit| async move {
        let mut run = over_answers(&kit, &FOUR).await;
        let unknown = "a-rule-that-nobody-proposed@999999999999";
        let boom = programs(&run.folder);
        let refuses = Gives::code(1).stderr("boom: no such claim\n");
        boom.script("boom", &["show", unknown, "--json"], refuses);
        run.host.run = Box::new(boom);
        run.finds().await;
        let with = |field: &str, value: Value| {
            let mut one = by_why();
            one[field] = value;
            one
        };
        let mut nothing = by_why();
        nothing.as_object_mut().unwrap().remove("why");
        for (answered, says) in [
            (vec![nothing], "ends as nothing"),
            (vec![with("rule", json!(PAYS))], "has a `rule` and a `why`"),
            (vec![by_rule(unknown)], "which Boom does not give"),
            (vec![by_rule("pays")], "which is no `<name>@<version>`"),
            (vec![by_why(), by_why()], "is there twice"),
            (vec![with("why", json!(" "))], "has an empty `why`"),
            (
                vec![with("answer", json!("a\nb"))],
                "has a `answer` of more than one line",
            ),
            (
                vec![with("why", json!("é".repeat(301)))],
                "has a `why` of 301 characters",
            ),
            (
                vec![with("repository", json!("ada/shop"))],
                "in which nothing is due",
            ),
        ] {
            let mut plan = four_ways();
            plan["work"]["answered"] = json!(answered);
            let refused = run.refuses(&kit, &plan).await;
            assert!(refused.contains(says), "{says}: {refused}");
        }
    });
}

/// An answer to a stage that answers packets is kept too. One that ends as
/// nothing clashes, and the list of the settled answers takes its place.
#[test]
fn an_answer_to_a_packets_stage() {
    kit::run(Setup::default(), |kit| async move {
        let mut run = over_answers(&kit, &[NAMES]).await;
        assert_eq!(run.finds().await.exit, 5);
        let mut nothing = by_why();
        nothing.as_object_mut().unwrap().remove("why");
        let words = "Greet the reader\n\nThe greeting names its reader.";
        let amend = json!({"question": 1, "answer": "amend", "words": words});
        let answers = json!({"answers": [amend], "answered": [nothing]});
        wrote(&run.folder, "answers.json", &answers);
        let shown = run.changes(None).await;
        assert_eq!(shown.exit, 3, "{shown:?}");
        let clashes = run_file(&run.folder, "clashes.json");
        assert_eq!(clashes["clashes"].as_array().unwrap().len(), 1);
        assert_eq!(clashes["clashes"][0]["clash"], "unreadable");
        let says = clashes["clashes"][0]["words"].as_str().unwrap();
        assert!(says.starts_with("`answered` of "), "{says}");

        let settled = json!({"answers": [], "answered": [by_why()]});
        wrote(&run.folder, "settled.json", &settled);
        let shown = run.changes(None).await;
        assert_eq!(shown.exit, 0, "{shown:?}");
        assert!(
            flat(&shown.stdout()).contains(&flat(SAYS_NONE)),
            "{shown:?}"
        );
        let mut host = support::host(&kit, "");
        let sheet = crate::commands::show::show(&mut host, None, false).await;
        let text = sheet.unwrap().text();
        assert!(flat(&text).contains(&flat(SAYS_NONE)), "{text}");
    });
}

//! A queued unit on a version that another took the place of, which waits for
//! planning though it never started: a packet asks of it, whatever else names the
//! due rule.

use super::started::starts;
use super::*;

/// Puts the unit `greet-by-name`, which makes `rule` hold, into the plan's bolt
/// `greetings`.
async fn beside(kit: &Kit, rule: &str) {
    let host = support::host(kit, "");
    let bolt = support::id(0xb1);
    let mut unit = support::unit(&support::id(0xc5), Some(&bolt), "greet-by-name", &[]);
    unit["claims"] = json!([rule]);
    support::approved(&host, support::id(0xa5), &[], &[unit]).await;
}

/// A Boom in which `rule` superseded [`NAMES_OLD`].
fn boom_where_it_superseded(rule: &str) -> Scripted {
    let boom = Scripted::default();
    let (name, version) = NAMES_OLD.split_once('@').unwrap();
    let whole = json!({
        "statement": format!("The words of {rule}."), "body": "", "contexts": [], "paths": [],
        "supersedes": [{"claim": name, "version": version}],
    });
    boom.script("boom", &["show", rule, "--json"], gives(&whole));
    boom_after(boom, &[], "none@000000000000")
}

/// The names of the claims that Boom was asked for by their names alone, each once.
fn asked_by_name(boom: &Scripted) -> Vec<String> {
    let calls = boom.calls().into_iter().map(|call| call.arguments);
    let shown = calls.filter(|arguments| arguments.first().is_some_and(|one| one == "show"));
    let names = shown.map(|arguments| arguments[1].clone());
    let names = names.filter(|name| !name.contains('@'));
    let names: std::collections::BTreeSet<String> = names.collect();
    names.into_iter().collect()
}

/// The find asks of the queued unit on the older version alone, once, beside a
/// started unit and a queued one that name the due rule, also where the rule is of
/// another name. While a proposal waits that puts the unit on the due version it
/// asks nothing, and gives the unit as one that stays. It asks Boom for no version
/// in force: the brief says it.
#[test]
fn a_find_over_a_queued_unit_beside_one_on_the_rule() {
    for (named, rule, is_started, is_proposed) in [
        ("a started one", NAMES, true, false),
        ("a queued one", NAMES, false, false),
        ("a rule that superseded it", LANGUAGE, false, false),
        ("a proposal that answers", NAMES, true, true),
    ] {
        kit::run(Setup::default(), move |kit| async move {
            let folder = over_a_plan(&kit, &[rule]).await.folder;
            beside(&kit, rule).await;
            if is_started {
                starts(&kit, 0xc5, support::PLACE, 21).await;
            }
            if is_proposed {
                let bolt = support::id(0xb1);
                let id = support::id(0xc1);
                let mut kept = support::unit(&id, Some(&bolt), "name-the-reader", &[]);
                kept["does"] = json!("change");
                kept["claims"] = json!([NAMES]);
                let host = support::host(&kit, "");
                support::made(&host, &support::id(0xa6), &[], &[kept]).await;
            }
            let boom = if rule == LANGUAGE {
                boom_where_it_superseded(rule)
            } else {
                boom(&[], "none@000000000000")
            };
            let mut run = run_on(&kit, folder, &[rule], boom.clone());

            let shown = run.finds().await;
            let found = run_file(&run.folder, "found.json");
            let [due] = &found["due"].as_array().unwrap()[..] else {
                panic!("{named}: one rule is due: {found}");
            };
            assert_eq!(due["is"], "changed", "{named}");
            let on = json!([{
                "unit": "name-the-reader", "bolt": "greetings", "names": NAMES_OLD,
                "started": false,
            }]);
            assert_eq!(due["on"], on, "{named}");
            let questions = run_file(&run.folder, "questions.json");
            let questions = questions["questions"].as_array().unwrap();
            let held = found["held"].as_array().unwrap();
            if is_proposed {
                assert_eq!(shown.exit, 7, "{named}: {shown:?}");
                assert_eq!(questions.len(), 0, "{named}");
                assert_eq!(held.len(), 1, "{named}");
                assert_eq!(held[0]["unit"], "name-the-reader", "{named}");
                let until = &held[0]["until"];
                assert_eq!(*until, json!("a-waiting-proposal-has-ended"), "{named}");
            } else {
                assert_eq!(shown.exit, 5, "{named}: {shown:?}");
                assert_eq!(questions.len(), 1, "{named}");
                assert_eq!(questions[0]["unit"]["name"], "name-the-reader", "{named}");
                assert_eq!(questions[0].get("begun"), None, "{named}");
                assert_eq!(questions[0]["rules"][0]["names"], NAMES_OLD, "{named}");
                assert_eq!(questions[0]["rules"][0]["claim"], rule, "{named}");
                assert_eq!(held.len(), 0, "{named}");
            }
            let of_the_rule = rule.split_once('@').unwrap().0;
            assert_eq!(asked_by_name(&boom), [of_the_rule], "{named}");
        });
    }
}

/// A rule whose one intent is done, and for whose plan a queued unit waits: the run
/// that a member asked for asks of the unit, also where the rule superseded the
/// unit's, and a run that is due for another reason leaves the rule unplanned.
#[test]
fn an_asked_rule_that_a_queued_unit_waits_for() {
    for (named, rule, why) in [
        ("a newer version", NAMES, "asked"),
        ("a rule that superseded it", LANGUAGE, "asked"),
        ("not asked", NAMES, "not-holding"),
        ("not asked, and it superseded it", LANGUAGE, "not-holding"),
    ] {
        kit::run(Setup::default(), move |kit| async move {
            let folder = over_a_plan(&kit, &[rule]).await.folder;
            let boom = if rule == LANGUAGE {
                boom_where_it_superseded(rule)
            } else {
                boom(&[], "none@000000000000")
            };
            let shows = ["intent", "show", "each-reader-feels-welcome", "--json"];
            let (_, version) = WELCOME.split_once('@').unwrap();
            let words = json!({"version": version, "subject": "Each reader feels welcome."});
            let mut held = words.clone();
            held["body"] = Value::Null;
            let intent = json!({
                "name": "each-reader-feels-welcome", "state": "done", "words": words,
                "versions": [held], "claims": [],
            });
            boom.script("boom", &shows, gives(&intent));
            let mut run = run_on(&kit, folder, &[rule], boom);
            let mut brief = brief_of(vec![due(ROLLWAY, &[rule])], vec![]);
            let repository = &mut brief["repositories"][0];
            repository["reasons"][0]["why"] = json!(why);
            repository["claims"][0]["intents"] =
                json!([{"intent": WELCOME, "state": "done", "owner": null}]);
            run.file = params(&kit, &brief);

            let shown = run.finds().await;
            let found = run_file(&run.folder, "found.json");
            let questions = run_file(&run.folder, "questions.json");
            let questions = questions["questions"].as_array().unwrap();
            if why == "asked" {
                assert_eq!(shown.exit, 5, "{named}: {shown:?}");
                assert_eq!(found["unplanned"], json!([]), "{named}");
                assert_eq!(questions.len(), 1, "{named}");
                assert_eq!(questions[0]["unit"]["name"], "name-the-reader", "{named}");
                assert_eq!(questions[0]["rules"][0]["claim"], rule, "{named}");
            } else {
                assert_eq!(shown.exit, 7, "{named}: {shown:?}");
                assert_eq!(found["due"], json!([]), "{named}");
                assert_eq!(found["unplanned"][0]["claim"], rule, "{named}");
                let says = "its intents are all done or canceled";
                assert_eq!(found["unplanned"][0]["why"], says, "{named}");
                assert_eq!(questions.len(), 0, "{named}");
            }
        });
    }
}

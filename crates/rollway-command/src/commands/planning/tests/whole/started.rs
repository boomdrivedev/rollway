//! A unit whose agent works while a rule of it changes: a packet asks of it,
//! and its answer is an amendment of the attempt, which no yes waits for
//! (a-changed-claim-reaches-work-in-flight-as-an-amendment).

use rollway_rules::act::WorkType;
use rollway_rules::launch_id;

use super::*;
use crate::events::v1::WorkAttemptAmended;

const AMENDED: &str = "v1.WorkAttemptAmended";
/// The words of `name-the-reader` as the plan holds them.
const HELD: &str = "The words of name-the-reader.";

/// The launch of the unit `n` at its try `attempt`.
fn launch(n: u8, attempt: usize) -> String {
    launch_id("local", WorkType::Unit, &support::id(n), attempt)
}

/// The end of the first attempt of the unit `n`, which merged nothing.
pub(super) fn dropped(n: u8, seq: u32) -> Value {
    json!({
        "work": {"type": "unit", "id": support::id(n)}, "launch": launch(n, 1),
        "outcome": "dropped", "branch": null, "revision": null, "words": null, "head": null,
        "seq": seq, "at": support::AT,
    })
}

/// Starts the unit `n` in the place `place`.
pub(super) async fn starts(kit: &Kit, n: u8, place: &str, seq: u32) {
    let started = json!({
        "unit": support::id(n), "place": place, "branch": "bolt/greetings",
        "at": support::AT, "seq": seq,
    });
    support::write(&support::host(kit, ""), "v1.UnitStarted", started).await;
}

/// Starts the unit `n` at its first try by its launch, as a pass does before it
/// asks flume for that launch.
async fn starts_in_the_plan(kit: &Kit, n: u8) {
    let started = json!({
        "work": {"type": "unit", "id": support::id(n)}, "launch": launch(n, 1),
        "attempt": 1, "branch": "bolt/greetings", "at": support::AT,
    });
    support::write(&support::host(kit, ""), "v1.WorkAttemptStarted", started).await;
}

/// A run on `rules` over the plan, in which `name-the-reader`, on [`NAMES_OLD`],
/// has started.
async fn over_its_work(kit: &Kit, rules: &[&str]) -> Run3 {
    let run = over_a_plan(kit, rules).await;
    starts(kit, 0xc1, support::PLACE, 21).await;
    run
}

/// Puts the amendment `0x61` of the first attempt of `name-the-reader` into the
/// store, which moves it to [`NAMES`].
async fn is_amended(kit: &Kit) {
    let amended = json!({
        "unit": support::id(0xc1), "launch": launch(0xc1, 1), "host": null, "at": support::AT,
        "amendment": {
            "id": support::id(0x61), "follows": null, "made_by": support::PLACE,
            "claims": [{"claim": NAMES, "replaces": NAMES_OLD}],
            "words": "Name the reader in each mail.", "change": "The mails too.",
        },
    });
    support::commit(kit, AMENDED, amended).await;
}

/// The amendments that the store holds.
async fn amendments(kit: &Kit) -> Vec<WorkAttemptAmended> {
    let store = support::store(kit);
    let read = store.reading(|reading| reading.amendments()).await;
    read.unwrap()
}

fn keeps(question: u32) -> Value {
    json!({"question": question, "answer": "keep"})
}

fn amends(question: u32) -> Value {
    json!({
        "question": question, "answer": "amend",
        "words": "Name the reader in each mail.", "change": "The mails too.",
    })
}

fn splits() -> Value {
    json!({"question": 1, "answer": "split", "units": [{
        "unit": "name-in-mails", "kind": "change", "words": "In each mail.",
        "points": 2, "waits": [],
    }]})
}

/// How many times the log has each amendment.
async fn written(kit: &Kit) -> usize {
    let logged = support::logged(kit).await;
    logged.iter().filter(|name| *name == AMENDED).count()
}

/// The find asks of a started unit that is behind; of one with an amendment to
/// the due version it asks nothing; and of one whose amendment the brief names as
/// refused it asks again, with the plan's words, and asks flume of none.
#[test]
fn a_find_over_a_started_unit() {
    for (named, has_one, is_refused) in [
        ("behind", false, false),
        ("amended", true, false),
        ("refused", true, true),
    ] {
        kit::run(Setup::default(), move |kit| async move {
            let mut run = over_its_work(&kit, &[NAMES]).await;
            if has_one {
                is_amended(&kit).await;
            }
            if is_refused {
                let mut brief = brief_of(vec![due(ROLLWAY, &[NAMES])], vec![]);
                brief["refused_amendments"] = json!([support::id(0x61)]);
                run.file = params(&kit, &brief);
            }
            let shown = run.finds().await;
            let found = run_file(&run.folder, "found.json");
            assert_eq!(found["held"], json!([]), "{named}");
            let questions = run_file(&run.folder, "questions.json");
            let questions = questions["questions"].as_array().unwrap();
            if has_one && !is_refused {
                assert_eq!(shown.exit, 7, "{named}: {shown:?}");
                assert_eq!(found["due"], json!([]), "{named}");
                assert_eq!(questions.len(), 0, "{named}");
                return;
            }
            assert_eq!(shown.exit, 5, "{named}: {shown:?}");
            assert_eq!(found["due"][0]["is"], "changed", "{named}");
            assert_eq!(questions.len(), 1, "{named}");
            let one = &questions[0];
            assert_eq!(one["begun"], true, "{named}");
            assert_eq!(one["launch"], launch(0xc1, 1), "{named}");
            assert_eq!(one["rules"][0]["names"], NAMES_OLD, "{named}");
            assert_eq!(one["unit"]["words"], HELD, "{named}");
            let differs = one["rules"][0]["differs"].as_array().unwrap();
            assert!(differs.contains(&json!("+ In each mail.")), "{named}");
            let amended = is_refused.then(|| json!([support::id(0x61)]));
            assert_eq!(one.get("amended"), amended.as_ref(), "{named}");
            let given = run.folder.join(".rollway-planning/given.md");
            let given = std::fs::read_to_string(given).unwrap();
            let says = "name-the-reader of the bolt greetings, which has started and of which a packet asks, names";
            assert!(given.contains(says), "{named}: {given}");
        });
    }
}

/// A unit whose start is in the plan and whose launch flume has not confirmed is
/// asked of as any started one, with the launch that its start names, and its
/// answer is an amendment of that launch. Where flume refuses the launch before
/// the answer is written, the unit is not at work any more, and nothing is.
#[test]
fn a_unit_whose_launch_flume_has_not_confirmed() {
    for is_refused in [false, true] {
        kit::run(Setup::default(), move |kit| async move {
            let mut run = over_a_plan(&kit, &[NAMES]).await;
            starts_in_the_plan(&kit, 0xc1).await;
            let shown = run.finds().await;
            assert_eq!(shown.exit, 5, "{shown:?}");
            assert_eq!(run_file(&run.folder, "found.json")["held"], json!([]));
            let asked = run_file(&run.folder, "questions.json");
            let [one] = &asked["questions"].as_array().unwrap()[..] else {
                panic!("{asked}");
            };
            assert_eq!(one["begun"], true);
            assert_eq!(one["launch"], launch(0xc1, 1));
            assert_eq!(one["rules"][0]["names"], NAMES_OLD);
            answered(&run.folder, vec![amends(1)]);
            if is_refused {
                let mut end = dropped(0xc1, 22);
                end["outcome"] = json!("refused");
                end["words"] = json!("the disk is full");
                end["seq"] = Value::Null;
                support::write(&support::host(&kit, ""), "v1.WorkAttemptFinished", end).await;
            }
            let shown = run.changes(None).await;
            assert_eq!(shown.exit, 0, "{shown:?}");
            if is_refused {
                assert_eq!(written(&kit).await, 0);
                let planned = run_file(&run.folder, "planned.json");
                assert_eq!(planned["left"][0]["why"], "it is not at work any more");
                return;
            }
            let made = amendments(&kit).await.remove(0);
            assert_eq!(made.launch.0, launch(0xc1, 1));
            assert_eq!(made.amendment.words, "Name the reader in each mail.");
        });
    }
}

/// A keep alone writes one amendment with the present words and no proposal, and
/// the next find asks nothing. One beside a waiting proposal changes nothing of
/// it. One with new work comes after the proposal, and the repository is said to
/// be planned last.
#[test]
fn a_run_that_amends_a_started_unit() {
    kit::run(Setup::default(), |kit| async move {
        let mut run = over_its_work(&kit, &[NAMES]).await;
        assert_eq!(run.finds().await.exit, 5);
        let before = support::logged(&kit).await;
        answered(&run.folder, vec![keeps(1)]);
        let shown = run.changes(None).await;
        assert_eq!(shown.exit, 0, "{shown:?}");
        let says = "its work stays as it is: The words of name-the-reader.";
        assert!(flat(&shown.stdout()).contains(says), "{}", shown.stdout());
        let after = support::logged(&kit).await;
        assert_eq!(after, [&before[..], &[AMENDED.to_owned()]].concat());
        let made = amendments(&kit).await.remove(0);
        assert_eq!(made.unit.0, support::id(0xc1));
        assert_eq!(made.launch.0, launch(0xc1, 1));
        assert_eq!(made.host, None);
        assert_eq!(made.amendment.words, HELD);
        assert_eq!(made.amendment.follows, None);
        assert_eq!(made.amendment.made_by.as_deref(), Some(support::PLACE));
        let pair = &made.amendment.claims[0];
        assert_eq!((&*pair.claim, &*pair.replaces), (NAMES, NAMES_OLD));
        let proposed = run_file(&run.folder, "proposed.json");
        assert_eq!(proposed["amendments"][0]["amendment"], made.amendment.id);

        let shown = run.finds().await;
        assert_eq!(shown.exit, 7, "{shown:?}");
        let asked = run_file(&run.folder, "questions.json");
        assert_eq!(asked["questions"], json!([]));
    });
    kit::run(Setup::default(), |kit| async move {
        let mut run = over_its_work(&kit, &[NAMES]).await;
        let host = support::host(&kit, "");
        let greetings = support::id(0xb1);
        let mut unit = support::unit(&support::id(0xc4), Some(&greetings), "greet-aloud", &[]);
        unit["claims"] = json!([STORED]);
        support::made(&host, &support::id(0xa2), &[], &[unit]).await;
        let (proposals, _) = support::store(&kit).read().await.unwrap();
        assert_eq!(run.finds().await.exit, 5);
        answered(&run.folder, vec![amends(1)]);
        let shown = run.changes(None).await;
        assert_eq!(shown.exit, 0, "{shown:?}");
        let (standing, _) = support::store(&kit).read().await.unwrap();
        assert_eq!(standing.proposals, proposals.proposals);
        let made = amendments(&kit).await.remove(0).amendment;
        assert_eq!(made.words, "Name the reader in each mail.");
        assert_eq!(made.change, "The mails too.");
        let planned = run_file(&run.folder, "planned.json");
        assert_eq!(planned["amended"][0]["claims"][0]["claim"], NAMES);
        assert_eq!(planned["amended"][0]["is_kept"], false);
    });
    kit::run(Setup::default(), |kit| async move {
        let mut run = with_new_work(&kit).await;
        let shown = run.changes(Some(&prices())).await;
        assert_eq!(shown.exit, 0, "{shown:?}");
        let logged = support::logged(&kit).await;
        assert!(logged.ends_with(&[
            "v1.ProposalPartsSet".to_owned(),
            AMENDED.to_owned(),
            "v1.RepositoriesPlanned".to_owned(),
        ]));
        assert_eq!(planned_to(&kit).await, Some(POINT));
    });
}

/// A run of every due rule, one new and one of the started unit, whose packet is
/// answered.
async fn with_new_work(kit: &Kit) -> Run3 {
    let mut run = over_its_work(kit, &[]).await;
    run.file = params(kit, &every(&[NAMES, PRICES]));
    let shown = run.finds().await;
    assert_eq!(shown.exit, 6, "{shown:?}");
    answered(&run.folder, vec![amends(1)]);
    run
}

/// The session's file for [`PRICES`]: one unit in a new bolt.
fn prices() -> Value {
    json!({
        "work": {"units": [unit("show-the-tax", &[PRICES], &["src/price.rs"], &[])]},
        "plan": {
            "new_bolts": [{
                "repository": ROLLWAY, "bolt": "prices", "goal": "A buyer sees what they pay.",
                "why": "No open bolt is of prices.",
            }],
            "places": [place("show-the-tax", Some("prices"))],
        },
    })
}

/// A run that stopped once its proposal was written, before its amendments, or
/// after one of the two: run again, and once more, it writes each once, with the
/// ids that it gave.
#[test]
fn amendments_are_written_once() {
    for is_one_written in [false, true] {
        kit::run(Setup::default(), move |kit| async move {
            let mut run = over_its_work(&kit, &[]).await;
            let greetings = support::id(0xb1);
            let mut second = support::unit(&support::id(0xc4), Some(&greetings), "name-twice", &[]);
            second["claims"] = json!([NAMES_OLD]);
            let host = support::host(&kit, "");
            support::approved(&host, support::id(0xa2), &[], &[second]).await;
            starts(&kit, 0xc4, &support::id(0xd4), 22).await;
            run.file = params(&kit, &every(&[NAMES, PRICES]));
            assert_eq!(run.finds().await.exit, 6);
            answered(&run.folder, vec![amends(1), keeps(2)]);
            wrote(&run.folder, "plan.json", &prices());

            let host = &mut run.host;
            let (brief, store) = briefed(host, &run.file).unwrap();
            let found = found(host, &brief).unwrap();
            let walked = questions(host, &brief).unwrap();
            let next = Next::of(&found.due, &walked);
            let changing = changing(host, &brief, found, &walked, &store, next).await;
            let composed = changing.unwrap().1.unwrap();
            let act = |act: &Composed| KeptAct {
                name: act.event.name().to_owned(),
                args: act.event.args(),
                questions: act.questions.clone(),
            };
            let all = writes(&composed.composed);
            assert_eq!(all.len(), 2);
            let kept = Kept {
                proposed: Proposed::default(),
                from: commit::hashes(&host.git, &run.folder, &FROM).unwrap(),
                writes: all
                    .iter()
                    .map(|acts| acts.iter().map(act).collect())
                    .collect(),
                already_there: Vec::new(),
            };
            commit::put(&run.folder, PROPOSED, &commit::pretty(&kept)).unwrap();
            let events = |acts: &[Composed]| -> Vec<Event> {
                acts.iter().map(|act| act.event.clone()).collect()
            };
            store.write_all(&events(all[0])).await.unwrap();
            if is_one_written {
                store.write_all(&events(&all[1][..1])).await.unwrap();
            }
            let ids = all[1].iter().filter(|act| act.event.name() == AMENDED);
            let ids = ids.map(|act| act.event.args()["amendment"]["id"].clone());
            let ids: Vec<Value> = ids.collect();
            assert_eq!(ids.len(), 2);

            for _ in 0..2 {
                let shown = run.changes(None).await;
                assert_eq!(shown.exit, 0, "{shown:?}");
                let made = amendments(&kit).await;
                let made: Vec<Value> = made.iter().map(|one| json!(one.amendment.id)).collect();
                assert_eq!(made, ids);
                let logged = support::logged(&kit).await;
                let planned = logged
                    .iter()
                    .filter(|name| *name == "v1.RepositoriesPlanned");
                assert_eq!(planned.count(), 1);
                assert_eq!(logged.last().unwrap(), "v1.RepositoriesPlanned");
            }
        });
    }
}

/// A split of a unit whose agent works goes to the larger model, by its name. An
/// amend that settles it is written. A split that is settled while the unit
/// still works writes nothing, and the run waits for a member.
#[test]
fn a_split_of_a_started_unit() {
    for is_amended in [true, false] {
        kit::run(Setup::default(), move |kit| async move {
            let mut run = over_its_work(&kit, &[NAMES]).await;
            assert_eq!(run.finds().await.exit, 5);
            let before = support::logged(&kit).await;
            answered(&run.folder, vec![splits()]);
            let shown = run.changes(None).await;
            assert_eq!(shown.exit, 3, "{shown:?}");
            let clashes = run_file(&run.folder, "clashes.json");
            assert_eq!(clashes["clashes"].as_array().unwrap().len(), 1);
            assert_eq!(clashes["clashes"][0]["clash"], "unit-started");
            assert_eq!(clashes["clashes"][0]["questions"], json!([1]));

            let settled = if is_amended { amends(1) } else { splits() };
            wrote(&run.folder, "settled.json", &json!({"answers": [settled]}));
            let shown = run.changes(None).await;
            if is_amended {
                assert_eq!(shown.exit, 0, "{shown:?}");
                assert_eq!(written(&kit).await, 1);
                return;
            }
            assert_eq!(shown.exit, 1, "{shown:?}");
            let why = flat(&shown.stderr);
            assert!(why.contains("name-the-reader"), "{why}");
            assert!(why.contains("a member ends its place in Flume"), "{why}");
            assert_eq!(support::logged(&kit).await, before);
        });
    }
}

/// A started unit that is not as the find read it: its answer is of other work,
/// so nothing of it is written, the run says why, and its repository is not
/// planned, so that the rule waits again. So too for a split that is settled.
#[test]
fn a_started_unit_that_changed_since_the_find() {
    for (named, why, is_split) in [
        ("merged", "it is not at work any more", false),
        ("came back", "it is not at work any more", true),
        (
            "another launch",
            "its work began again since the run read it",
            false,
        ),
        (
            "another amendment",
            "it was amended since the run read it",
            false,
        ),
    ] {
        kit::run(Setup::default(), move |kit| async move {
            let mut run = over_its_work(&kit, &[]).await;
            run.file = params(&kit, &every(&[NAMES]));
            assert_eq!(run.finds().await.exit, 5, "{named}");
            answered(
                &run.folder,
                vec![if is_split { splits() } else { keeps(1) }],
            );

            let host = support::host(&kit, "");
            match named {
                "merged" => {
                    let merged = json!({
                        "unit": support::id(0xc1), "branch": "bolt/greetings",
                        "revision": "a".repeat(40), "at": support::AT, "seq": 22,
                    });
                    support::write(&host, "v1.UnitMerged", merged).await;
                }
                "another amendment" => is_amended(&kit).await,
                _ => support::write(&host, "v1.WorkAttemptFinished", dropped(0xc1, 22)).await,
            }
            if named == "another launch" {
                let retry = json!({
                    "work": {"type": "unit", "id": support::id(0xc1)}, "launch": launch(0xc1, 1),
                    "words": null, "member": null, "place": support::PLACE,
                    "request_number": null, "at": support::AT,
                });
                support::write(&host, "v1.WorkRetryRequested", retry).await;
                starts(&kit, 0xc1, &support::id(0xd1), 23).await;
            }
            let before = support::logged(&kit).await;
            let shown = run.changes(None).await;
            assert_eq!(shown.exit, 0, "{named}: {shown:?}");
            assert_eq!(support::logged(&kit).await, before, "{named}");
            assert_eq!(planned_to(&kit).await, None, "{named}");
            let left = json!([{
                "repository": ROLLWAY, "unit": "name-the-reader", "rules": [NAMES], "why": why,
            }]);
            let planned = run_file(&run.folder, "planned.json");
            assert_eq!(planned["left"], left, "{named}");
            assert!(
                flat(&shown.stdout()).contains(why),
                "{named}: {}",
                shown.stdout()
            );
        });
    }
}

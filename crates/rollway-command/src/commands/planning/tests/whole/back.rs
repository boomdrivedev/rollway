//! A part of a waiting proposal that a member sent back with a note is planned
//! again whole: what it added, changed, moved and dropped
//! (a-proposal-takes-a-yes-for-each-owners-part).

use rollway_rules::{Change, Does, PartStanding, PartState, ProposedUnit};

use super::*;
use crate::ledger::given::ADA;

/// The owner of the part. [`ADA`] sends it back.
const OWNER: &str = "mbr-sam";
const NOTE: &str = "Greet them by their first name, and leave the mails alone.";

/// The proposal whose part is sent back.
fn proposal() -> String {
    support::id(0xa2)
}

/// The queued unit `id` of the plan named `name`, as the part `does` it.
fn touched(does: &str, id: u8, bolt: u8, name: &str, rule: &str) -> Value {
    let mut unit = support::unit(&support::id(id), Some(&support::id(bolt)), name, &[]);
    unit["does"] = json!(does);
    unit["claims"] = json!([rule]);
    unit
}

/// Puts `greet-aloud`, which makes `STORED` hold and waits for `waits`, into
/// the plan's bolt `greetings`.
async fn greet_aloud(kit: &Kit, waits: &[&str]) {
    let host = support::host(kit, "");
    let bolt = support::id(0xb1);
    let mut unit = support::unit(&support::id(0xc4), Some(&bolt), "greet-aloud", waits);
    unit["claims"] = json!([STORED]);
    support::approved(&host, support::id(0xa3), &[], &[unit]).await;
}

/// A proposal over the plan that touches `units`, all in the part of
/// [`OWNER`], which [`ADA`] sends back with [`NOTE`].
async fn sent_back(kit: &Kit, units: &[Value]) {
    let host = support::host(kit, "");
    support::made(&host, &proposal(), &[], units).await;
    let of = |field: &str| {
        let all = units.iter().filter_map(|unit| unit[field].as_str());
        all.collect::<std::collections::BTreeSet<_>>()
    };
    let part = json!({"owner": OWNER, "intents": [], "bolts": of("bolt"), "units": of("id")});
    let parts = json!({
        "proposal": proposal(), "change": 0, "parts": [part], "at": support::AT,
    });
    support::write(&host, "v1.ProposalPartsSet", parts).await;
    let read = |reading: &Reading<'_>| Ok((reading.standing()?, reading.acts()?));
    let (standing, acts) = host.store.reading(read).await.unwrap();
    let key = support::a_key();
    let own = json!({
        "proposal": proposal(), "owner": OWNER, "answer": "sent-back", "changes": 0,
        "units": [], "notes": NOTE, "at": support::AT,
    });
    let maker = acts.maker(Some(&key.public_key()));
    let own = rollway_rules::signed::made(&standing, "ProposalPartAnswered", own, &maker).unwrap();
    let own = support::signed_by(&key, own);
    support::write(&host, "v1.ProposalPartAnswered", own).await;
}

/// The one part of `questions.json`, once it and `given.md` each hold the note
/// once, with who wrote it.
fn given_once(folder: &Path) -> Value {
    let read = |file: &str| {
        let path = folder.join(".rollway-planning").join(file);
        std::fs::read_to_string(path).unwrap()
    };
    let (given, questions) = (read("given.md"), read("questions.json"));
    assert_eq!(given.matches(NOTE).count(), 1, "{given}");
    assert_eq!(questions.matches(NOTE).count(), 1, "{questions}");
    let heading = format!("#### The part of {OWNER}, which {ADA} sent back\n");
    assert!(given.contains(&heading), "{given}");
    let questions = run_file(folder, "questions.json");
    let parts = questions["sent_back"].as_array().unwrap();
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0]["owner"], OWNER);
    assert_eq!(parts[0]["by"], ADA);
    assert_eq!(parts[0]["note"], NOTE);
    parts[0].clone()
}

/// The question about the unit `unit`.
fn question(folder: &Path, unit: &str) -> Value {
    let questions = run_file(folder, "questions.json");
    let mut all = questions["questions"].as_array().unwrap().iter();
    let found = all.find(|one| one["unit"]["name"] == unit);
    found
        .unwrap_or_else(|| panic!("no question of {unit}"))
        .clone()
}

/// `answer` to the question about `unit`.
fn about(folder: &Path, unit: &str, mut answer: Value) -> Value {
    answer["question"] = question(folder, unit)["question"].clone();
    answer
}

/// What the run left of the proposal: the changes that it made, each unit and
/// the owner's part.
async fn after(kit: &Kit) -> (Vec<Change>, Vec<ProposedUnit>, PartStanding) {
    let (standing, passed) = support::store(kit).read().await.unwrap();
    assert_eq!(passed, []);
    let held = standing.proposal(&proposal()).unwrap();
    assert!(held.waits());
    let last = held.last_change();
    let changes = held.changes.iter().map(|made| made.change.clone());
    let parts = standing.part_standings(&proposal(), last).unwrap();
    let mut parts = parts.into_iter();
    let part = parts.find(|part| part.part.owner.as_deref() == Some(OWNER));
    let units = standing.proposed(&proposal(), last).unwrap().units;
    (changes.collect(), units, part.unwrap())
}

/// The unit named `name` that the proposal adds.
fn added<'a>(units: &'a [ProposedUnit], name: &str) -> &'a ProposedUnit {
    let mut units = units.iter();
    let found = units.find(|unit| unit.does == Does::Add && unit.name == name);
    found.unwrap_or_else(|| panic!("no new unit {name}"))
}

/// A sent-back change: the unit is asked of as the plan holds it, and what the
/// answer makes of it takes the change's place, in the same part. The unit that
/// waits for it waits for the new one.
#[test]
fn a_change() {
    kit::run(Setup::default(), |kit| async move {
        let mut run = over_a_plan(&kit, &[NAMES]).await;
        let id = support::id(0xc1);
        greet_aloud(&kit, &[&id]).await;
        let mut changed = touched("change", 0xc1, 0xb1, "name-the-reader", NAMES);
        changed["words"] = json!("Name the reader in full.");
        sent_back(&kit, &[changed]).await;

        let shown = run.finds().await;
        assert_eq!(shown.exit, 5, "{shown:?}");
        let part = given_once(&run.folder);
        let unit = &part["units"][0];
        assert_eq!(unit["does"], "change");
        assert_eq!(unit["was"]["words"], "The words of name-the-reader.");
        assert_eq!(unit["now"]["words"], "Name the reader in full.");
        let asked = question(&run.folder, "name-the-reader");
        assert_eq!(asked["unit"], unit["was"]);
        assert_eq!(asked["rules"][0]["names"], NAMES_OLD);

        let words = "Name the reader by their first name.";
        let amends = json!({"answer": "amend", "words": words});
        answered(
            &run.folder,
            vec![about(&run.folder, "name-the-reader", amends)],
        );
        let shown = run.changes(None).await;
        assert_eq!(shown.exit, 0, "{shown:?}");
        let (_, units, part) = after(&kit).await;
        let new = added(&units, "name-the-reader");
        assert_eq!(new.words, words);
        assert_eq!(new.claims, [NAMES]);
        assert_eq!(new.bolt, Some(support::id(0xb1)));
        let old = units.iter().find(|unit| unit.id == id).unwrap();
        assert_eq!(old.does, Does::Drop);
        let waits = units.iter().find(|unit| unit.name == "greet-aloud");
        assert_eq!(waits.unwrap().waits, [rollway_rules::Wait::merged(&new.id)]);
        assert_eq!(part.state, PartState::Waiting);
        assert!(part.part.units.contains(new), "{part:?}");
    });
}

/// A sent-back drop: a unit that is kept is there again as the plan holds it.
#[test]
fn a_drop() {
    kit::run(Setup::default(), |kit| async move {
        let mut run = over_a_plan(&kit, &[NAMES]).await;
        let dropped = touched("drop", 0xc1, 0xb1, "name-the-reader", NAMES_OLD);
        sent_back(&kit, &[dropped]).await;

        let shown = run.finds().await;
        assert_eq!(shown.exit, 5, "{shown:?}");
        let part = given_once(&run.folder);
        assert_eq!(part["units"][0]["does"], "drop");
        assert_eq!(part["units"][0]["was"]["name"], "name-the-reader");
        assert_eq!(part["units"][0]["now"], Value::Null);

        let keeps = json!({"answer": "keep"});
        answered(
            &run.folder,
            vec![about(&run.folder, "name-the-reader", keeps)],
        );
        let shown = run.changes(None).await;
        assert_eq!(shown.exit, 0, "{shown:?}");
        let (changes, units, part) = after(&kit).await;
        assert_eq!(changes.len(), 1, "{changes:?}");
        let new = added(&units, "name-the-reader");
        assert_eq!(new.words, "The words of name-the-reader.");
        assert_eq!(new.points, 3);
        assert_eq!(new.claims, [NAMES]);
        assert_eq!(new.bolt, Some(support::id(0xb1)));
        assert_eq!(part.state, PartState::Waiting);
    });
}

/// A sent-back move of a unit whose rule did not change: the unit is asked of
/// all the same, though a started unit names the rule too, and one that is
/// kept goes back to its bolt as the same unit.
#[test]
fn a_move() {
    kit::run(Setup::default(), |kit| async move {
        let mut run = over_a_plan(&kit, &[SENDS]).await;
        sent_back(&kit, &[touched("move", 0xc3, 0xb1, "log-a-mail", SENDS)]).await;

        let shown = run.finds().await;
        assert_eq!(shown.exit, 5, "{shown:?}");
        let part = given_once(&run.folder);
        assert_eq!(part["units"][0]["was"]["bolt"], "mails");
        assert_eq!(part["units"][0]["now"]["bolt"], "greetings");
        let asked = question(&run.folder, "log-a-mail");
        assert_eq!(asked["unit"]["bolt"], "mails");
        // The note alone asks of it.
        assert_eq!(asked["rules"], json!([]));
        for gone in ["names", "claim", "statement", "differs"] {
            assert_eq!(asked.get(gone), None, "{gone}");
        }

        let keeps = json!({"answer": "keep"});
        answered(&run.folder, vec![about(&run.folder, "log-a-mail", keeps)]);
        let shown = run.changes(None).await;
        assert_eq!(shown.exit, 0, "{shown:?}");
        let (changes, _, part) = after(&kit).await;
        let back = Change::Move {
            unit: support::id(0xc3),
            bolt: Some(support::id(0xb2)),
        };
        assert_eq!(changes, [back]);
        assert_eq!(part.state, PartState::Waiting);
    });
}

/// One part that adds a unit, changes one, moves one and drops one: each is
/// planned again in one run, which has the note once in each file.
#[test]
fn a_part_with_all_of_them() {
    kit::run(Setup::default(), |kit| async move {
        let mut run = over_a_plan(&kit, &[NAMES, SENDS, STORED, LANGUAGE]).await;
        greet_aloud(&kit, &[]).await;
        sent_back(
            &kit,
            &[
                touched("add", 0xd1, 0xb1, "greet-in-a-language", LANGUAGE),
                touched("change", 0xc1, 0xb1, "name-the-reader", NAMES),
                touched("move", 0xc3, 0xb1, "log-a-mail", SENDS),
                touched("drop", 0xc4, 0xb1, "greet-aloud", STORED),
            ],
        )
        .await;

        let shown = run.finds().await;
        assert_eq!(shown.exit, 6, "{shown:?}");
        let part = given_once(&run.folder);
        let units = part["units"].as_array().unwrap().iter();
        let mut does: Vec<&str> = units.filter_map(|unit| unit["does"].as_str()).collect();
        does.sort_unstable();
        assert_eq!(does, ["add", "change", "drop", "move"]);

        let why = "The note asks for no greeting aloud.";
        let answers = [
            ("name-the-reader", json!({"answer": "keep"})),
            ("log-a-mail", json!({"answer": "keep"})),
            ("greet-aloud", json!({"answer": "cancel", "why": why})),
        ];
        let answers = answers.map(|(unit, answer)| about(&run.folder, unit, answer));
        answered(&run.folder, answers.into());
        let plan = json!({
            "work": {"units": [unit("greet-in-a-language", &[LANGUAGE], &["src/greet.rs"], &[])]},
            "plan": {
                "places": [place("greet-in-a-language", Some("greetings"))],
                "bolts": [answer("greetings", "amend")],
            },
        });
        let shown = run.changes(Some(&plan)).await;
        assert_eq!(shown.exit, 0, "{shown:?}");
        let text = flat(&shown.stdout());
        assert!(text.contains(why), "{text}");

        let (_, units, part) = after(&kit).await;
        assert_eq!(part.state, PartState::Waiting);
        let by = |id: u8| units.iter().find(|unit| unit.id == support::id(id));
        assert_eq!(by(0xd1), None);
        let new = added(&units, "greet-in-a-language");
        assert_eq!(
            new.words,
            "Once greet-in-a-language is done, a reader sees it."
        );
        assert_eq!(added(&units, "name-the-reader").claims, [NAMES]);
        assert_eq!(by(0xc3).unwrap().bolt, Some(support::id(0xb2)));
        assert_eq!(by(0xc4).unwrap().does, Does::Drop);
        assert!(!units
            .iter()
            .any(|unit| unit.does == Does::Add && unit.name == "greet-aloud"));
    });
}

/// The unit `log-a-mail`, whose rule did not change, as a part that
/// gives it other points has it.
fn more_points() -> Value {
    let mut unit = touched("change", 0xc3, 0xb2, "log-a-mail", SENDS);
    unit["points"] = json!(5);
    unit
}

/// A note that puts a unit into the plan's other bolt: the same unit moves
/// there, with the points that the plan holds, and the proposal says which bolt
/// it came from. The run says why.
#[test]
fn a_note_that_moves_a_unit() {
    kit::run(Setup::default(), |kit| async move {
        let mut run = over_a_plan(&kit, &[SENDS]).await;
        sent_back(&kit, &[more_points()]).await;
        assert_eq!(run.finds().await.exit, 5);
        let asked = question(&run.folder, "log-a-mail");
        let mut lines = asked["units"].as_array().unwrap().iter();
        let begun = lines.find(|line| line["name"] == "send-a-mail").unwrap();
        assert_eq!(begun["begun"], true);

        let why = "The note puts it with the greetings.";
        let moves = json!({"answer": "move", "bolt": "greetings", "why": why});
        answered(&run.folder, vec![about(&run.folder, "log-a-mail", moves)]);
        let shown = run.changes(None).await;
        assert_eq!(shown.exit, 0, "{shown:?}");
        assert!(shown.stdout().contains("moves to"), "{}", shown.stdout());
        let planned = run_file(&run.folder, "planned.json");
        assert_eq!(planned["moved"][0]["bolt"], "greetings");
        assert_eq!(planned["moved"][0]["why"], why);

        let (changes, _, part) = after(&kit).await;
        let unit = support::id(0xc3);
        let moved = Change::Move {
            unit: unit.clone(),
            bolt: Some(support::id(0xb1)),
        };
        let points = Change::Points {
            unit: unit.clone(),
            points: 3,
        };
        assert_eq!(changes, [moved, points]);
        assert_eq!(part.state, PartState::Waiting);
        let (standing, _) = support::store(&kit).read().await.unwrap();
        let proposed = standing.proposed(&proposal(), 2).unwrap();
        let from = proposed.unit_change(&unit).unwrap().from.as_ref().unwrap();
        assert_eq!(from.name.as_deref(), Some("mails"));
    });
}

/// A note that puts a unit into a bolt of its own: the bolt is made with its
/// goal, and the unit, which the part gave other words, is new in it.
#[test]
fn a_note_that_makes_a_bolt() {
    kit::run(Setup::default(), |kit| async move {
        let mut run = over_a_plan(&kit, &[NAMES]).await;
        let mut changed = touched("change", 0xc1, 0xb1, "name-the-reader", NAMES);
        changed["words"] = json!("Name the reader in full.");
        sent_back(&kit, &[changed]).await;
        assert_eq!(run.finds().await.exit, 5);
        let goal = "Each reader is known by name.";
        let moves = json!({
            "answer": "move", "bolt": "names", "goal": goal, "why": "The note asks for it.",
        });
        answered(
            &run.folder,
            vec![about(&run.folder, "name-the-reader", moves)],
        );
        let shown = run.changes(None).await;
        assert_eq!(shown.exit, 0, "{shown:?}");
        let (changes, units, part) = after(&kit).await;
        let mut made = changes.iter().filter_map(|change| match change {
            Change::NewBolt {
                bolt, name, goal, ..
            } => Some((bolt, name, goal)),
            _ => None,
        });
        let (bolt, name, given) = made.next().unwrap();
        assert_eq!((name.as_str(), given.as_str()), ("names", goal));
        let new = added(&units, "name-the-reader");
        assert_eq!(new.bolt.as_ref(), Some(bolt));
        assert_eq!(new.claims, [NAMES]);
        assert_eq!(part.state, PartState::Waiting);
    });
}

/// A move away from a unit that waits for the moved one is refused with the
/// question of the move, before the store takes anything.
#[test]
fn a_move_that_leaves_a_wait_behind() {
    kit::run(Setup::default(), |kit| async move {
        let mut run = over_a_plan(&kit, &[NAMES]).await;
        greet_aloud(&kit, &[&support::id(0xc1)]).await;
        let changed = touched("change", 0xc1, 0xb1, "name-the-reader", NAMES);
        sent_back(&kit, &[changed]).await;
        assert_eq!(run.finds().await.exit, 5);
        let moves = json!({"answer": "move", "bolt": "mails", "why": "The note asks for it."});
        let moves = about(&run.folder, "name-the-reader", moves);
        answered(&run.folder, vec![moves.clone()]);
        let before = support::logged(&kit).await;
        let shown = run.changes(None).await;
        assert_eq!(shown.exit, 3, "{shown:?}");
        assert_eq!(support::logged(&kit).await, before);
        let clash = run_file(&run.folder, "clashes.json")["clashes"][0].clone();
        assert_eq!(clash["rule"], "wait-across-bolts");
        assert_eq!(clash["questions"], json!([moves["question"]]));
        let words = clash["words"].as_str().unwrap();
        assert!(words.contains("greet-aloud"), "{words}");
    });
}

/// A note that asks to move a unit whose work has begun: the run says to the
/// member who asked that it stays, and the proposal does not touch it.
#[test]
fn a_note_about_a_begun_unit() {
    kit::run(Setup::default(), |kit| async move {
        let mut run = over_a_plan(&kit, &[SENDS]).await;
        sent_back(&kit, &[more_points()]).await;
        assert_eq!(run.finds().await.exit, 5);
        let keeps = json!({"answer": "keep", "begun": ["send-a-mail"]});
        answered(&run.folder, vec![about(&run.folder, "log-a-mail", keeps)]);
        let shown = run.changes(None).await;
        assert_eq!(shown.exit, 0, "{shown:?}");
        says_begun(&run.folder, &flat(&shown.stdout()), "send-a-mail");
        let (_, units, _) = after(&kit).await;
        assert!(!units.iter().any(|unit| unit.id == support::id(0xc2)));
    });
}

/// A unit of the part that begins before the find: nothing asks of it, and the
/// run says the same.
#[test]
fn a_unit_of_the_part_that_has_begun() {
    kit::run(Setup::default(), |kit| async move {
        let mut run = over_a_plan(&kit, &[SENDS]).await;
        sent_back(&kit, &[more_points()]).await;
        let started = json!({
            "unit": support::id(0xc3), "place": support::PLACE, "branch": "bolt/mails",
            "at": support::AT, "seq": 20,
        });
        support::write(&support::host(&kit, ""), "v1.UnitStarted", started).await;
        assert_eq!(run.finds().await.exit, 7);
        let shown = run.changes(None).await;
        assert_eq!(shown.exit, 0, "{shown:?}");
        says_begun(&run.folder, &flat(&shown.stdout()), "log-a-mail");
    });
}

/// That the run says to [`ADA`] that the begun unit `unit` is not moved.
fn says_begun(folder: &Path, says: &str, unit: &str) {
    assert!(
        says.contains("Not moved, since its work has begun"),
        "{says}"
    );
    assert!(says.contains(ADA), "{says}");
    let planned = run_file(folder, "planned.json");
    let begun = json!([{"repository": ROLLWAY, "unit": unit, "by": [ADA]}]);
    assert_eq!(planned["begun"], begun);
}

//! The rules' table of the readings' cases: each case of `tests/readings/` is a
//! standing, `{ "standing" }`, read by the JSON form of both readings, and
//! its two snapshots under `snapshots/`, `proposed` and `part_standings`,
//! hold each reading's text, or `error: ` and the words where the standing
//! cannot be read (wrong-input-is-one-table-of-cases-for-each-input). A
//! standing that is a string is given to the JSON form as it is, so that a
//! case can hold text that is no JSON, or text whose error names a line and
//! a column that the JSON of a parsed value would move. The WebAssembly
//! module's `proposed` and `part_standings` are held to the same snapshots
//! in bun (tests/wasm/cases.test.mjs).
//!
//! Beside the table, the proposed reading is held to the state that the
//! rules leave a proposal in at each answer, by the answers of the rules'
//! table of cases, and to the repositories that the standing holds for a
//! proposal.

use serde_json::Value;

/// The text that a case gives the JSON form for `value`: a string as it
/// is, and any other value as its JSON.
fn text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        value => value.to_string(),
    }
}

/// The answer that a snapshot holds: a reading's text, or `error: ` and
/// the words.
fn answer(reading: Result<String, String>) -> String {
    reading.unwrap_or_else(|words| format!("error: {words}"))
}

/// The proposed reading of a caller that asked Boom nothing.
fn proposed(standing: &str) -> Result<String, String> {
    rollway_rules::proposed_json(standing, None)
}

#[test]
fn each_case_reads_as_its_snapshots() {
    insta::glob!("../readings", "*.json", |path| {
        let case: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let standing = text(&case["standing"]);
        insta::assert_snapshot!("proposed", answer(proposed(&standing)));
        insta::assert_snapshot!(
            "part_standings",
            answer(rollway_rules::part_standings_json(&standing))
        );
    });
}

/// The case `file` of the rules' table of cases: its standing and its act.
fn case(file: &str) -> Value {
    let path = format!("{}/tests/cases/{file}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// The entries that `reading` gives for the standing `standing`.
fn read(reading: fn(&str) -> Result<String, String>, standing: &Value) -> Vec<Value> {
    serde_json::from_str(&reading(&standing.to_string()).unwrap()).unwrap()
}

/// The state of each part of the entry `entry` of `part_standings`, in
/// its order.
fn part_states(entry: &Value) -> Vec<&str> {
    entry["parts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|part| part["state"].as_str().unwrap())
        .collect()
}

/// Each answer of the rules' table of cases, judged, leaves its proposal
/// in the state that the proposed reading of the standing it leaves gives,
/// with its parts as `part_standings` gives them: a proposal whose parts
/// wait, one with a yes and a part that waits, each part approved, one
/// part sent back, each part dropped, and a proposal sent back whole. A
/// part sent back takes the other part's yes away, so that part waits again,
/// and leaves its proposal waiting, since it waits on the
/// planner and its repositories stay in a waiting proposal
/// (a-proposal-takes-a-yes-for-each-owners-part;
/// a-repository-is-in-at-most-one-waiting-proposal).
#[test]
fn each_answer_leaves_the_state_that_the_proposed_reading_gives() {
    let table: [(&str, &[&str], &str, &[&str]); 5] = [
        (
            "the-first-of-two-yeses.json",
            &["waiting", "waiting"],
            "waiting",
            &["approved", "waiting"],
        ),
        (
            "the-last-yes.json",
            &["approved", "waiting"],
            "approved",
            &["approved", "approved"],
        ),
        (
            "one-part-sent-back.json",
            &["approved", "waiting"],
            "waiting",
            &["waiting", "sent-back"],
        ),
        (
            "each-part-dropped.json",
            &["dropped", "waiting"],
            "dropped",
            &["dropped", "dropped"],
        ),
        (
            "a-proposal-sent-back.json",
            &["waiting"],
            "sent-back",
            &["waiting"],
        ),
    ];
    for (file, parts_before, state, parts_after) in table {
        let case = case(file);
        let before = &case["standing"];
        let [entry] = &read(proposed, before)[..] else {
            panic!("{file} holds one proposal");
        };
        assert_eq!(entry["state"], "waiting", "{file} before its answer");
        let [parts] = &read(rollway_rules::part_standings_json, before)[..] else {
            panic!("{file} holds one proposal");
        };
        assert_eq!(part_states(parts), parts_before, "{file} before its answer");

        let verdict: Value = serde_json::from_str(
            &rollway_rules::judge_json(&before.to_string(), &case["act"].to_string()).unwrap(),
        )
        .unwrap();
        let after = &verdict["taken"];
        let [entry] = &read(proposed, after)[..] else {
            panic!("{file}: the rules take its answer");
        };
        assert_eq!(entry["proposal"], after["proposals"][0]["proposal"]);
        assert_eq!(entry["state"], state, "{file} after its answer");
        let [parts] = &read(rollway_rules::part_standings_json, after)[..] else {
            panic!("{file}: the rules take its answer");
        };
        assert_eq!(part_states(parts), parts_after, "{file} after its answer");
    }
}

/// The proposed reading gives a proposal's repositories as the standing
/// holds them, in its order, with one that none of its bolts and units is
/// of, and derives none from its bolts and units
/// (a-proposal-covers-one-or-more-repositories-and-each-bolt-belongs-to-one).
#[test]
fn the_proposed_reading_gives_the_repositories_that_the_standing_holds() {
    let path = format!(
        "{}/tests/readings/a-proposal-that-covers-a-repository-it-holds-no-work-in.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let case: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let standing = &case["standing"];
    let held = &standing["proposals"][0]["repositories"];
    let [entry] = &read(proposed, standing)[..] else {
        panic!("the case holds one proposal");
    };
    assert_eq!(&entry["repositories"], held);
    let of_work: std::collections::BTreeSet<&str> = ["bolts", "units"]
        .iter()
        .flat_map(|list| entry[list].as_array().unwrap())
        .map(|each| each["repository"].as_str().unwrap())
        .collect();
    assert!(of_work.len() < held.as_array().unwrap().len());
}

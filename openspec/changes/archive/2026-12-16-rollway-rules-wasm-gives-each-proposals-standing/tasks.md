# Tasks

Work in the place on `change/rollway-rules-wasm-gives-each-proposals-standing`,
cut from `bolt/rollways-rules-give-each-proposals-standing`. Every
command runs inside the devenv shell, as each check names it. Each
comment that a task writes says its point, and names each rule as a
claim in Boom (`a-code-comment-says-its-point-or-names-a-claim`).

## 1. The readings in both builds

- [x] 1.1 Give `crates/rules/src/json.rs` `proposed_json(standing)` and `part_standings_json(standing)`, each `Result<String, String>` as `judge_json` is: each reads the standing with `unread("the standing", …)`'s words, and gives, pretty-printed, one entry for each proposal of the standing in its order, read at the proposal's `last_change()`, `{ "proposal", "changes", "bolts", "units" }` with `Proposed` flattened, or `{ "proposal", "changes", "parts" }`; export both from `crates/rules/src/lib.rs` beside `judge_json`, and say in `json.rs`'s opening comment that it holds the readings' JSON form too (design 1, 2, 4). Add the readings' table of cases, `crates/rules/tests/readings/`, its six cases each `{ "standing" }` as design 5's table names them, and `crates/rules/tests/readings.rs`, whose one test `each_case_reads_as_its_snapshots` reads each case with both readings into the named snapshots `proposed` and `part_standings`, a string standing given as it is and an error as `error: ` and its words, with an opening comment that names `wrong-input-is-one-table-of-cases-for-each-input` and bun's test; write each snapshot with the machine's build, each answer as design 5's table says it shows. Name `crates/rules/tests/readings/` in `biome.json`'s `files.includes` and in `treefmt.nix`'s Biome includes, its comment naming the readings' table (design 7). Check: `devenv shell -- moon run rules:test-files -- --test readings`, then `devenv shell -- moon run root:format`.
- [x] 1.2 Export `proposed` and `part_standings` from `crates/rules/src/wasm.rs` beside `judge`, under those names, each taking the standing's text and throwing an `Error` with the JSON form's words, each with a doc comment that says a materializer calls it once for each event that it folds; say in the module's opening comment that it gives the two readings beside the judge's verdict (design 3, 4). Say in `README.md`'s rules paragraph that the module gives `proposed` and `part_standings` beside `judge`, each JSON text, for a materializer that folds each event (design 8). Check: `devenv shell -- moon run rules:lint`.

## 2. The module held to the readings' cases

- [x] 2.1 In `crates/rules/tests/wasm/cases.test.mjs`, let `snapshot` take the snapshot's name; hold `proposed` and `part_standings` to each case of `crates/rules/tests/readings/`, each answer equal to its snapshot `readings__proposed@<case>.snap` or `readings__part_standings@<case>.snap`, or an `Error` with its words; add the tests "the module reads a changed proposal, with its unit under its new name", "the module reads a standing with no proposal as no entry", "the module reads a yes beside a part that waits", "the module reads a yes that no longer stands" and "the module's readings throw an Error for a standing that lacks its proposals", each over its case; and name the readings' table in the file's opening comment (design 6; the spec's scenarios of `proposed`, `part_standings`, the readings' cases and a standing that the readings cannot read). Check: `devenv shell -- moon run rules:test`, then `devenv shell -- moon run rules:lint`.

## Workflow follow-up

- The verify stage runs the checks of the bolt once, after every task.
- The decision `rollways-webassembly-readings-take-the-standing-whole`
  waits on a person in Boom.

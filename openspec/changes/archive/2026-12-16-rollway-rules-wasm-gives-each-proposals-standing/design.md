# Design

## Context

See proposal.md for why. Today:

- `crates/rules/src/plan.rs` and `crates/rules/src/proposing.rs` give
  `Standing::proposed(proposal, changes)`, the proposal's bolts and
  units as its changes up to `changes` leave them (`Proposed`), and
  `crates/rules/src/parts.rs` gives
  `Standing::part_standings(proposal, changes)`, each part at that
  change with its state, its newest answer and whether that answer
  stands (`PartStanding`). Each gives `None` where the standing holds
  no such proposal. The command line calls both with the proposal's
  last change, `Proposal::last_change()`, which is 0 for a proposal
  with no change (`crates/rollway/src/sheet.rs`,
  `crates/rollway/src/planning/walk.rs`).
- `crates/rules/src/json.rs` gives the judge's JSON form,
  `judge_json(standing, act)`, which both builds call. It reads the
  standing with serde_json, and gives the words of `unread`: "the
  standing is not JSON: …" for text that is no JSON, and "the standing
  cannot be read: …" for JSON that lacks a field that the rules read.
  It writes the verdict with `serde_json::to_string_pretty`.
- `crates/rules/src/wasm.rs` exports `judge` alone, through
  wasm-bindgen, and throws a `JsError` with the JSON form's words.
- `crates/rules/tests/cases.rs` reads the table of cases,
  `crates/rules/tests/cases/*.json`, each `{ "standing", "act" }`, a
  string given as it is. insta writes each verdict to
  `crates/rules/tests/snapshots/cases__each_case_answers_as_its_snapshot@<case>.snap`.
  `crates/rules/tests/wasm/cases.test.mjs` holds the module's `judge` to
  those snapshots in bun, and `rules:test` runs both
  (`crates/rules/test-wasm.sh`).
- `biome.json` and `treefmt.nix` claim `crates/rules/tests/cases/` for
  Biome, and `treefmt.nix` excludes `crates/rules/tests/snapshots/*.snap`.
  treefmt fails on a tracked file that no formatter claims.

The claims that bind this change:

- `rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun@b8f4430da74a`,
  the source of the brief
- `rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order@ad3a4a950847`
- `rollways-rules-judge-each-act-against-the-plan-as-it-stands@482e68584145`
- `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@7616574a9089`
- `tables-are-livestores-wherever-they-are-read@52e301df13e9`
- `a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources@8c94286cab1f`
  and `a-proposal-takes-a-yes-for-each-owners-part@658ffe7d1b4f`, what
  the two readings give
- `a-repository-is-in-at-most-one-waiting-proposal@f536db58d647`
- `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`
- `names-use-the-domains-terms@2a24f1484f0d`
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`
- `each-tracked-file-has-a-formatter@7bd720a7a6c1`

It relies on two claims that wait on a person:
`the-clouds-copy-of-rollways-store-keeps-the-standing-as-the-rules-give-it@32a68b33ee79`,
boomdrive-cloud's, under which no TypeScript reads a field of the
standing to judge an act, and
`a-parts-answer-stands-while-its-part-is-as-the-answer-read-it@c54befd93e5c`.

The decisions that this design makes, 1 to 3, are proposed to Boom as
`rollways-webassembly-readings-take-the-standing-whole`. It binds
rollway and boomdrive-cloud, as
`rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun`
does, since the cloud's materializer is the exports' one caller.

## Goals / Non-Goals

**Goals:**

- A materializer gets every row of the two readings from the module,
  with one call of each export for each event that it folds.
- The module's readings are the machine's readings, held to one set of
  answers.

**Non-Goals:**

- A reading of a proposal at a change other than its last. The command
  line reads every proposal at its last change, and so does the cloud.
- A call from a page or a command. Each reads the rows that the
  materializer wrote.
- A change to `Standing::proposed` or `Standing::part_standings`.

## Decisions

### 1. Each export takes the standing whole and gives every proposal

`proposed(standing)` and `part_standings(standing)` each take one text,
the standing as the rules last gave it, and give one entry for each
proposal of the standing, in the standing's order, each read at the
proposal's last change.

- Taken over an export of three inputs, the standing, a proposal's id
  and a change, as the Rust methods take them. A materializer would
  then read the proposals' ids and their last changes from the
  standing's text in TypeScript, and call each export once for each
  proposal. Any event can change how a proposal reads, since a unit of
  the plan that a change touches is read from the plan as it stands, so
  it would call them for every proposal on every event.
- The whole standing is read on each event already
  (`rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order`,
  "each event reads the whole standing"), so the readings add no read.

### 2. Each entry names its proposal and its last change

An entry of `proposed` is `{ "proposal", "changes", "bolts", "units" }`:
the proposal's id, its last change, and `Proposed`'s two lists. An
entry of `part_standings` is `{ "proposal", "changes", "parts" }`, with
each `PartStanding` in `parts`, as the machine's build serializes it.
`changes` is the word that a part's answer uses for the last change
that it read (`PartAnswer::changes`).

- Taken over one JSON object keyed by the proposal's id. A list keeps
  the standing's order, so one standing gives one text, and each entry
  is a row with its key in it.
- `changes` lets a reader compare a part's answer with the change that
  the reading read, with no read of the standing.
- A standing with no proposal gives `[]`.

### 3. The exports keep the readings' names

The module exports `proposed` and `part_standings`, the names of the
readings in Rust, so a reading has one name in both builds
(`names-use-the-domains-terms`). Not taken: wasm-bindgen's `js_name`
to give `partStandings`, JavaScript's case, which gives the reading two
names.

### 4. The JSON form holds both readings beside the judge

`crates/rules/src/json.rs` gives `proposed_json(standing)` and
`part_standings_json(standing)`, each `Result<String, String>` as
`judge_json` is, and `crates/rules/src/lib.rs` exports them beside
`judge_json`. Each reads the standing as `judge_json` does, with the
words of `unread("the standing", …)`, so the two readings and the judge
refuse a standing alike. Each writes its answer with
`serde_json::to_string_pretty`, as the judge does. Each entry is a
struct of `json.rs` that serde writes; the entry of `proposed` holds
`Proposed` with `#[serde(flatten)]`. Each calls
`Standing::proposed` or `Standing::part_standings` with the proposal's
id and `last_change()`; the `None` of a missing proposal cannot occur,
since the proposal is the standing's own.

`crates/rules/src/wasm.rs` exports the two beside `judge`, each mapping
the JSON form's words to a `JsError`, as `judge` does.

### 5. One table of cases for the readings' input

The readings read one input, a standing, so they have one table of
cases (`wrong-input-is-one-table-of-cases-for-each-input`):
`crates/rules/tests/readings/*.json`, each `{ "standing" }`, a string
given as it is, as the judge's table gives one.
`crates/rules/tests/readings.rs` has one test,
`each_case_reads_as_its_snapshots`, which reads each case with both
readings and writes two named snapshots under
`crates/rules/tests/snapshots/`: `readings__proposed@<case>.snap` and
`readings__part_standings@<case>.snap`, each the answer's text, or
`error: ` and the words, as the judge's table writes them.

The table holds one case for each kind of answer and each kind of
refusal. Each standing is one that the judge's table already holds,
where one fits:

| Case | Standing | Shows |
|---|---|---|
| `a-standing-with-no-proposal.json` | the empty standing of the module's test, `{ "plan": { "bolts": [], "units": [], "lines": {} }, "proposals": [] }` | `[]` from each |
| `a-changed-proposal.json` | the standing that `a-unit-renamed.json`'s verdict takes | a proposal at change 1, its unit under its new name |
| `a-yes-beside-a-part-that-waits.json` | the standing that `the-first-of-two-yeses.json`'s verdict takes | a part approved with its yes standing, and a part that waits with no answer |
| `a-yes-that-no-longer-stands.json` | the standing of `a-yes-undone-by-a-change-to-its-part.json` | a part that waits, with its yes as its newest answer, not standing |
| `a-standing-that-is-not-json.json` | text that is no JSON | `error: the standing is not JSON: …` from each |
| `a-standing-that-lacks-its-proposals.json` | a standing with no `proposals` | `error: the standing cannot be read: missing field \`proposals\` …` from each |

Taken over the judge's table read by the readings too: most of its
standings hold no proposal, so it would add some 300 snapshots that
show one kind of answer.

### 6. bun holds both exports to the readings' snapshots

`crates/rules/tests/wasm/cases.test.mjs` reads each case of
`crates/rules/tests/readings/`, gives its standing to `proposed` and to
`part_standings`, and compares each answer with its snapshot, or the
`Error` that it throws with the snapshot's words, as it does for
`judge`. Its helper `snapshot` takes the snapshot's name. It holds the
spec's scenarios as tests by name, each over its case:

- "the module reads a changed proposal, with its unit under its new name"
- "the module reads a standing with no proposal as no entry"
- "the module reads a yes beside a part that waits"
- "the module reads a yes that no longer stands"
- "the module's readings throw an Error for a standing that lacks its proposals"

Its opening comment names the readings' table beside the judge's.

### 7. The formatters claim the new cases

`biome.json`'s `files.includes` and `treefmt.nix`'s Biome includes
name `crates/rules/tests/readings/`, beside `crates/rules/tests/cases/`,
with their comments naming the readings' table
(`each-tracked-file-has-a-formatter`). The new snapshots fall under
`crates/rules/tests/snapshots/*.snap`, which `treefmt.nix` excludes.
`rules:format` formats `crates/rules/tests`, so it reads the new cases
with no change to its task.

### 8. The README names the readings

`README.md`'s rules paragraph says that the module gives `proposed`
and `part_standings` beside `judge`, each JSON text, for a
materializer that folds each event.

## Risks / Trade-offs

- [Each event reads every proposal twice more] → A drive holds few
  proposals at once, since a repository is in at most one waiting
  proposal (`a-repository-is-in-at-most-one-waiting-proposal`), and the
  materializer already reads the whole standing on each event.
- [A proposal that is answered stays in each reading] → The readings
  give every proposal that the standing holds, as the command line's
  sheet reads any proposal. A reader that wants the waiting ones reads
  the proposal's state from its own rows.
- [insta's name of a named snapshot inside `glob!`] → The test writes
  the two snapshots by name, and bun reads them by the same names; the
  first run of `rules:test-files -- --test readings` shows each name,
  and the bun test fails on a name that differs.

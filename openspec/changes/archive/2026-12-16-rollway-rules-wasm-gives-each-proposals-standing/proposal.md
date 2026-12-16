# Proposal

## Why

A store's materializer judges each event that it folds with Rollway's
rules, in the store's order
(`rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order`).
Besides the standing that the rules give, its rows hold two readings of
the rules: each proposal as its changes leave the plan
(`Standing::proposed`), and each part's state, its newest answer and
whether that answer stands (`Standing::part_standings`). The command
line runs both readings for the machine. The module that the cloud runs,
`rollway-rules-wasm`, exports `judge` alone, so the cloud's materializer
has no way to read them but to write the rules again in TypeScript,
which `rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun`
and `rollways-rules-judge-each-act-against-the-plan-as-it-stands` refuse.

## What Changes

- The rules' JSON form gives the two readings beside the judge's:
  `proposed_json` and `part_standings_json`, each a function of the
  standing's JSON text that gives every proposal's reading, at the
  proposal's last change, as JSON text, or the words that say why the
  text cannot be read.
- The module exports `proposed` and `part_standings` beside `judge`.
  Each takes the standing as JSON text, gives its answer as JSON text,
  and throws an `Error` whose words say why where the rules cannot read
  the text. A materializer calls each once for each event that it folds,
  as it calls `judge`. No page and no command calls them to read.
- The rules gain a table of cases for the readings,
  `crates/rules/tests/readings/`, one case for each kind of answer and
  each kind of refusal. The machine's build writes each case's two
  answers as insta snapshots, and bun holds both exports of the module
  to them.
- `README.md` names the two readings beside `judge`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `browser-rules`: the module gives each proposal's reading and each
  part's standing as JSON text beside its verdict, refuses a standing
  that it cannot read with its reason, and answers each case of the
  readings' table as the machine's build does.

## Out of scope

- The cloud's materializer and its rows. boomdrive-cloud calls the two
  exports when it folds an event, in its own repository, at its pin of
  Rollway.
- Any change to the readings themselves. `Standing::proposed` and
  `Standing::part_standings` stay as the command line runs them; the
  exports read each proposal at its last change, as the command line
  does.

## Impact

- `crates/rules/src/json.rs`, `crates/rules/src/lib.rs` and
  `crates/rules/src/wasm.rs`: the readings' JSON form and the module's
  two exports.
- New: `crates/rules/tests/readings.rs`, its cases under
  `crates/rules/tests/readings/` and their snapshots under
  `crates/rules/tests/snapshots/`.
- `crates/rules/tests/wasm/cases.test.mjs`: the module held to the
  readings' snapshots.
- `README.md`.
- The module's JavaScript bindings gain two functions; `judge` is
  unchanged.

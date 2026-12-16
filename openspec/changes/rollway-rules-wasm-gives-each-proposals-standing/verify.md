# Verify: rollway-rules-wasm-gives-each-proposals-standing

The work on `change/rollway-rules-wasm-gives-each-proposals-standing`,
at `2c759b6`, holds against the change: the checks pass, every task is
done, the change validates strictly, and each requirement and scenario
of its delta spec is met.

## Checks

`sluice exec bolt/rollways-rules-give-each-proposals-standing`, run once
at `2c759b6`: **passed, 10 tasks**, its results recorded under their
keys for `2c759b6`.

| Task | Outcome |
|---|---|
| `claude-code:format` | passed |
| `claude-code:lint` | passed |
| `nix:typecheck` | passed |
| `rollway:format` | passed |
| `rollway:lint` | passed |
| `rollway:typecheck` | passed |
| `root:format` | passed |
| `rules:format` | passed |
| `rules:lint` | passed |
| `rules:typecheck` | passed |

No gate runs a test. The apply stage's last run of `rules:test` in this
place passed: the machine's tests, `readings::each_case_reads_as_its_snapshots`
among them, and bun's 186 tests of the module built for size, 0 failing.

## OpenSpec

- `openspec instructions apply --change rollway-rules-wasm-gives-each-proposals-standing --json`:
  state `all_done`, 3 of 3 tasks complete (1.1, 1.2, 2.1).
- `openspec validate rollway-rules-wasm-gives-each-proposals-standing --strict`:
  the change is valid.

## Requirements and scenarios

**The module reads each proposal as its changes leave the plan.**
`proposed_json` (`crates/rules/src/json.rs`) gives one entry for each
proposal in the standing's order, `{ "proposal", "changes", "bolts",
"units" }` with `Proposed` flattened, read at `last_change()`; `wasm.rs`
exports it as `proposed`.

- *A changed proposal*: `a-changed-proposal.json` holds one proposal
  whose one change renames `keep-the-plan` to `keep-each-plan`; its
  `proposed` snapshot holds one entry, `changes` 1, with that unit
  named `keep-each-plan`. bun's "the module reads a changed proposal,
  with its unit under its new name" holds it.
- *A standing with no proposal*: both snapshots of
  `a-standing-with-no-proposal.json` hold `[]`; bun's "the module reads
  a standing with no proposal as no entry" holds both exports to it.

**The module reads where each part of each proposal stands.**
`part_standings_json` gives `{ "proposal", "changes", "parts" }` for
each proposal, each `PartStanding` with its state, newest answer and
whether it stands; `wasm.rs` exports it as `part_standings`.

- *A yes beside a part that waits*: the snapshot of
  `a-yes-beside-a-part-that-waits.json` holds one part `approved`, its
  yes as its answer, `stands` true, and the other `waiting`, answer
  null. bun's test of that name holds it.
- *A yes that no longer stands*: the snapshot of
  `a-yes-that-no-longer-stands.json` holds, at change 1, the part whose
  unit the change touched `waiting`, its yes of change 0 as its answer,
  `stands` false. bun's test of that name holds it.

**The module reads each case of the readings as the machine's build does.**
`crates/rules/tests/readings.rs` reads each of the six cases with both
readings into the snapshots `readings__proposed@<case>.snap` and
`readings__part_standings@<case>.snap`. `cases.test.mjs` reads each case
with both exports of the module that `build-wasm.sh` builds and holds
each answer to its snapshot, or an `Error` with its words.

- *Each reading's case in both builds*: met by the 12 tests of "the
  module reads each case of the readings as the machine's build does".

**Text that the rules cannot read is refused with its reason** (modified).
Both readings read the standing through `read_standing`, the judge's
own, so they refuse with the judge's words.

- *An event of no act* and *An elaboration's event*: unchanged, held by
  the judge's table.
- *A standing that the readings cannot read*: both snapshots of
  `a-standing-that-lacks-its-proposals.json` hold `error: the standing
  cannot be read: missing field \`proposals\` …`; bun's "the module's
  readings throw an Error for a standing that lacks its proposals"
  holds both exports to an `Error` with those words.

## Design

Each of design 1 to 8 is in the work: the standing taken whole (1), the
entries' shape (2), the exports' names (3), the JSON form beside
`judge_json` with `read_standing` and `written` (4), the six cases of
design 5's table (5), bun's helper `snapshot` by name and the five named
tests (6), `crates/rules/tests/readings/` in `biome.json` and
`treefmt.nix` with the comment naming the readings' table (7), and the
README's rules paragraph (8).

## Open in Boom

The design's decisions are the claim
`rollways-webassembly-readings-take-the-standing-whole`, proposed at
`119a18673ed5` and not yet accepted. The design also relies on
`the-clouds-copy-of-rollways-store-keeps-the-standing-as-the-rules-give-it@32a68b33ee79`
and `a-parts-answer-stands-while-its-part-is-as-the-answer-read-it@c54befd93e5c`,
which wait on a person. Each is a person's to accept in Boom; none
blocks the archive.

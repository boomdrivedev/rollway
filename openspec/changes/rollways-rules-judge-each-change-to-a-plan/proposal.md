# Proposal

## Why

A member changes a proposal on the page, and an agent changes one on a host. Both changes must pass the same checks, so one library of Rollway's rules judges each change, and the command line, the page and the cloud each run it (`rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@bb88ee88c4a0`). `rollway-rules` exists in the workspace and holds no rule. Rollway's store comes next in its bolt, and it keeps only what the rules take.

## What Changes

- `rollway-rules` holds Rollway's planning objects of the plan, each with its state machine: a bolt, a unit and a proposal (`planning-objects-are-fixed-in-code@9289d5698b33`).
- One judge takes each act on a drive's plan or on a waiting proposal, and the plan and its proposals as they stand. It takes the act whole and gives what the act leaves, or it refuses the act with its rule and its reason, and changes nothing.
- The acts are the events of version 1 of Rollway's store that change the plan or a proposal: a proposal made, changed and answered, a unit added to an open bolt, a bolt moved in line, held, released and closed, and a unit started, merged and dropped.
- A proposal covers one or more repositories, each bolt holds units of its own repository, and a unit moves only between bolts of its own repository (`a-proposal-covers-one-or-more-repositories-and-each-bolt-belongs-to-one@f90a005137c9`). A repository is in at most one waiting proposal, and new work for it joins that proposal (`a-repository-is-in-at-most-one-waiting-proposal@f536db58d647`).
- Each change to a waiting proposal is judged alone, by the rules of its kind. A refused move or drop offers the changes that take the dependent units along. A yes applies the proposal all or none.
- No two open bolts and no two queued or started units of one repository share a name. A unit's points are on Flume's Fibonacci scale, from 1 to 89.
- The rules build as a WebAssembly module for a JavaScript host, which takes and gives JSON text, as Boom's judge does. bun holds the module to the answers of the table of cases that the machine's build answers.
- devenv.nix pins bun, Biome and the wasm-bindgen CLI. treefmt.nix formats the cases and the module's test by Biome, and leaves insta's snapshots out.

## Capabilities

### New Capabilities

- `plan-rules`: the judge of each act on a drive's plan, what a verdict holds, and the rules of a bolt and a unit: their names, their points, a unit added to an open bolt, a bolt's place in line, its hold and its close, and a unit's start, merge and drop.
- `proposal-rules`: the rules of a proposal: what a proposal covers and holds when it is made, each change to a waiting proposal and what a refused change offers, new work that joins a waiting proposal, and the yes, the send back and the drop.
- `browser-rules`: the rules built as a WebAssembly module for a JavaScript host: the JSON text that it takes and gives, and its answers held to the machine's build.

### Modified Capabilities

None.

## Impact

- `crates/rules`: the planning objects, the acts, the judge, its JSON form and the WebAssembly module's export. It takes serde and serde_json, wasm-bindgen for `wasm32-unknown-unknown` alone, and insta and proptest for its tests. It takes no SQLite, async runtime or network client.
- `crates/rules/tests`: the table of cases with insta's snapshots, the property tests, and the module's test in bun. `crates/rules/build-wasm.sh` and `crates/rules/test-wasm.sh` build the module and hold it to the cases.
- `crates/rules/moon.yml`: Biome joins the format and lint tasks, the module's test joins the test task, and `test-files` runs named tests for a place at work.
- `devenv.nix`, `treefmt.nix` and a new `biome.json`.
- `crates/rollway` takes the rules as it does now, and runs none of them: Rollway's commands come with their own change.
- Rollway's store, its tables, and its read of the published schema are not part of this change. The store maps each of its events onto the rules' act.

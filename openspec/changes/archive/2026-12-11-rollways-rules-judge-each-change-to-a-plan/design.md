# Design

## Context

See proposal.md, "Why". The code at the branch's base:

- `crates/rules` is `rollway-rules`, an `rlib` and a `cdylib` with no code. Its moon project's lint and typecheck build it for the machine and for `wasm32-unknown-unknown`. `crates/rollway` depends on it and has an empty `main`.
- `rust-toolchain.toml` pins Rust 1.99.1 with the target `wasm32-unknown-unknown`. `devenv.nix` pins git, proto and OpenSpec. `treefmt.nix` fails on a tracked file that no formatter claims and no exclude names, and claims Rust, Nix, shell, `.prototools` and `.versionrc`.
- Version 1 of Rollway's store is defined in boomdrive-cloud, at `workers/control-plane/stores/rollway/schema/v1/` (`rollways-store-is-defined-in-the-cloud-and-published`, landed). Its thirteen events, and the `change` of `shared.schema.json` tagged by `act`, name each field that a proposal, a bolt and a unit hold. Its `points` are an integer from 0 to 100, "whose scale Rollway's rules check".
- Boom's judge is the family's form for one crate that the machine runs natively and the page and the cloud run as WebAssembly (`crates/judge` in boom: `build-wasm.sh`, `test-wasm.sh`, `tests/wasm/examples.test.mjs`). Boom's `devenv.nix` takes bun, Biome and `wasm-bindgen-cli_0_2_127` from the same nixpkgs as Rollway's `devenv.lock`.
- timber's tables of cases are insta's `glob!` over a folder of inputs, a snapshot of each answer under `snapshots/`, which `treefmt.nix` leaves out by name.

## Goals / Non-Goals

**Goals:**

- One judge of each act on a drive's plan or a waiting proposal, which the command line links, and which the page and the cloud load as WebAssembly.
- Each rule that `rollway-the-familys-planning-tool@3a151fcc3bf6` and its claims give for a proposal, a change to it, its yes, a bolt and a unit is a rule of the judge, with a case for each kind of refusal.
- The module and the machine's build give the same answer to each case.

**Non-Goals:**

- Rollway's store, its tables, and its read of the published schema. `rollway-keeps-each-drives-plan-in-its-own-store` opens the store, makes its tables, and maps each event onto the rules' act.
- Rollway's commands. `a-drive-plans-with-rollways-commands` gives the command line its acts, which call the judge.
- An intent's next elaboration. It is a planning object, but no part of the plan, and `v1.ElaborationProposed` and `v1.ElaborationAnswered` are no acts of this judge.
- A unit in flight sent back for a claim's new version (`a-changed-claim-reaches-work-in-flight-as-an-amendment@c86ebdebdab2`). A proposal changes only queued units here.
- The module built for size, and its delivery as a package to the page and the cloud. The change that first loads it there builds it so, as Boom's judge is built (`booms-webassembly-judge-is-built-for-size`).
- A check of a member's signature. The rules read no signature; Rollway and the page verify one against the Account's key log before they read an act as a member's.

## Decisions

### 1. One judge, given the plan and its proposals in memory, takes each act whole or refuses it

`rollway-rules` holds the planning objects of the plan, each with its state machine (`planning-objects-are-fixed-in-code@9289d5698b33`):

| Object | States | Holds |
|---|---|---|
| bolt | open, closed; held or not while open | id, repository, name, goal |
| unit | queued, started, merged, dropped | id, repository, bolt or none for a chore, name, kind, words, points, claims by version, waits |
| proposal | waiting, approved, sent back, dropped | id, repositories, its bolts and units as made, its numbered changes |

The plan (`plan@727acd0c298d`) is the bolts and units of a drive, with the line of each repository: the order of its open bolts. The judge takes the plan and its proposals as they stand, together called the standing, and one act. It gives a verdict: the act taken, with the standing that it leaves, or the act refused, with its rule, its reason in words, and the changes that it offers. A refused act leaves the standing as it was, so a yes makes all or nothing, as the claim of the yes at `b284f98bc693` holds (see "Claims").

The acts are the eleven events of version 1 of Rollway's store that change the plan or a proposal:

| Act | Event | The rules check |
|---|---|---|
| propose | `v1.ProposalMade` | decision 2 |
| change | `v1.ProposalChanged` | decision 3 |
| answer | `v1.ProposalAnswered` | decision 4 |
| add a unit to an open bolt | `v1.UnitAdded` | the bolt is open and of the unit's repository; the id is new; names, points and waits hold. No proposal is asked (`a-repository-is-in-at-most-one-waiting-proposal@f536db58d647`, `an-open-bolt-takes-new-units-until-it-lands@028835ea2c55`) |
| move a bolt in line | `v1.BoltMoved` | the bolt is open; `after` is null, the head, or another open bolt of its repository |
| hold, release | `v1.BoltHeld`, `v1.BoltReleased` | the bolt is open, and not held or held |
| close a bolt | `v1.BoltClosed` | the bolt is open and not held, and each of its units has merged or been dropped (`a-bolts-close-waits-on-no-review@4620dab69b57`, `a-landing-is-never-a-persons-act@605582c456c5`). It leaves the line |
| start a unit | `v1.UnitStarted` | the unit is queued, its bolt open or it is a chore, and each unit it waits for has merged |
| merge, drop a unit | `v1.UnitMerged`, `v1.UnitDropped` | the unit is started |

Two rules hold in every act. No two open bolts of a repository share a name, and no two of its queued or started units share one, since each names a branch and a place in its repository; a merged or dropped unit's name is free again. A unit's points are a number of Flume's Fibonacci scale (`points@8a9ac80caffb`, `a-places-points-are-its-callers-and-bound-a-streams-first-starts@c06271d7645e`), from 1 to 89: 0 is off the scale, as a unit is agent work, and 89 is the largest that version 1's maximum of 100 holds. This change proposes each to Boom: `an-open-bolt-and-a-unit-in-work-have-their-own-name-in-their-repository` and `a-units-points-are-a-fibonacci-number-from-1-to-89`.

The crate holds no table and opens no database. Its host keeps the standing and gives it to the judge, and keeps what the judge gives back. The crate takes serde and serde_json, and wasm-bindgen for `wasm32-unknown-unknown` alone. It takes no SQLite binding, async runtime or network client, and its build for `wasm32-unknown-unknown` in `rules:typecheck` fails where a dependency does not build there.

This change proposes the decision to Boom as `rollways-rules-judge-each-act-against-the-plan-as-it-stands`.

Not taken:
- The crate holds Rollway's tables and reads them through its host, as Boom's judge crate does (`booms-judge-crate-holds-the-stores-tables-and-reads-them-through-its-host@81538191f4ea`). Rollway's store and its tables come after the rules in their bolt, and the plan of one drive is small enough to hold in memory. The store's change can move the tables into the crate.
- The judge takes the events in the Rust types that weir generates from the published schema (`each-stores-events-have-one-schema-and-one-generator@357351239810`). The rules then wait on the store's pin of the published schema. The rules' act names each field as version 1 names it, and the store maps each generated event onto it.
- One check of each change at the yes alone. Each change is its own call, checked when it is made (`each-edit-is-its-own-call@ec064514e5a9`).

### 2. A proposal is checked whole when it is made

A proposal covers one or more repositories, and no waiting proposal covers one of them (`a-repository-is-in-at-most-one-waiting-proposal`). Each of its bolts belongs to one repository it covers, and each of its units is in a bolt of its own repository or is a chore (`a-proposal-covers-one-or-more-repositories-and-each-bolt-belongs-to-one@f90a005137c9`). A bolt it makes has a new id, and an open bolt it names is open in the plan. A unit it adds has a new id, and a unit it changes, moves or drops is queued in the plan and keeps its repository. The plan as it leaves it is sound: no circle of waits, each queued unit waits only for units in its own bolt or merged, no unit that stays waits for a dropped one, and names and points hold. The rules do not tell `change` from `move`: each is a queued unit that the proposal leaves with the fields it gives.

### 3. Each change to a waiting proposal is judged alone

A change acts on a waiting proposal, numbered one past its last change. It is judged against the proposal as its changes so far leave it, and against the plan as it stands (`each-edit-is-its-own-call`). Its unit or its bolt is one that the proposal touches, or a queued unit or open bolt of a repository that the proposal covers, which joins the proposal. A unit that the proposal drops takes no change. The rules of each `act` follow `a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources@8c94286cab1f`:

| `act` | Taken where |
|---|---|
| `move` | the bolt is of the unit's repository, made by the proposal or open, or null for a chore; each unit that the moved unit waits for is in that bolt or merged |
| `new-bolt` | the repository is covered; the id is new; the name is free |
| `rename-unit`, `rename-bolt` | the name is free; nothing else changes |
| `kind` | always; the waits stay |
| `points` | the points are on the scale |
| `waits` | each named unit is of the plan or the proposal; no circle; each is in the unit's bolt or merged |
| `drop` | no unit that stays waits for it |
| `add` | the unit is new, of a covered repository, in a bolt the proposal makes or an open one, and holds the rules of a unit the proposal adds; it joins marked as added, and each change before it stays |

A move checks the moved unit's own waits alone. A unit that stays in the old bolt and waits for the moved one does not refuse the move, and the yes refuses the proposal while that wait stands. Otherwise no group of units that wait for each other could move, since each single move would leave a wait across bolts.

A refused move offers to move each unit that the moved unit waits for, transitively, that is neither in the target bolt nor merged, the farthest wait first. A refused drop offers to drop each unit that stays and waits for the dropped one, transitively, the last waiter first. Each offered change is a change of its own, which the member makes or not. Where an offered unit is not queued, the offer is empty, since no change can take it along. Made in order, the offered changes are each taken, and the refused change after them is taken. No other refusal offers a change.

### 4. The yes applies the proposal as the change it names leaves it, all or none

`v1.ProposalAnswered` names `changes`, the last change the member read. The yes applies the proposal as that change leaves it, and the changes after it are no part of the yes. The rules check the proposal at that change against the plan as it stands, as decision 2 checks a proposal made. Where one bolt or unit no longer applies, the yes is refused under that rule, naming it, and nothing changes. Planning runs again for the proposal (`a-repository-is-in-at-most-one-waiting-proposal`, its outcome 5).

The yes names each unit that the proposal at that change adds, changes or moves, with the claims that the proposal gives it by version, and no other unit (`a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom@f90647c2bdc1`). The rules refuse a yes whose units differ, since the member's signature covers those units.

A yes taken opens each bolt that the proposal makes, at the end of its repository's line in the proposal's order, and gives each open bolt the name and goal that the proposal leaves it. It queues each unit that it adds, gives each unit that it changes or moves its fields, and drops each unit that it drops. The proposal is approved. A send back or a drop names no unit, ends the proposal, and leaves the plan; its repositories are free for a new proposal.

### 5. The refusals

Each refusal names one rule, a kebab-case word that the sheet and the cases name, and its reason in words that name the bolt, the unit or the proposal by id and by name:

| Rule | Refuses |
|---|---|
| `proposal-exists` | a proposal whose id names one already made |
| `proposal-unknown` | a change or an answer to no proposal |
| `proposal-not-waiting` | a change or an answer to a proposal that does not wait |
| `repository-waits` | a proposal that covers a repository that a waiting proposal covers |
| `repository-not-covered` | a bolt, a unit or new work of a repository that the proposal does not cover |
| `change-out-of-order` | a change whose number is not one past the last |
| `change-unknown` | an answer that names a change past the last |
| `answer-units-differ` | an answer whose units or claims differ from the proposal's |
| `named-twice` | a proposal that names one bolt or one unit twice |
| `bolt-exists` | a new bolt whose id names a bolt |
| `bolt-not-open` | an act on, in or after a bolt that is not open, or that no proposal makes |
| `bolt-of-another-repository` | a unit in, or a move to or after, a bolt of another repository |
| `bolt-held` | a hold or a close of a held bolt |
| `bolt-not-held` | a release of a bolt that is not held |
| `bolt-has-work` | a close of a bolt with a queued or started unit |
| `line-after-itself` | a bolt moved after itself |
| `unit-exists` | a new unit whose id names a unit |
| `unit-unknown` | an act on no unit of the plan or the proposal |
| `unit-not-queued` | a change, a move, a drop or a start of a unit that is not queued, or a change on a unit the proposal drops |
| `unit-not-started` | a merge or a drop of a unit that is not started |
| `unit-of-another-repository` | a unit that a proposal gives another repository than its own |
| `name-taken` | a name that an open bolt or a queued or started unit of the repository holds |
| `points-off-scale` | points that are no Fibonacci number from 1 to 89 |
| `wait-unknown` | a wait on no unit of the plan or the proposal |
| `wait-across-bolts` | a wait on a unit that is neither in the unit's bolt nor merged |
| `waits-circle` | waits that make a circle |
| `unit-waited-for` | a drop of a unit that a unit that stays waits for |
| `wait-not-merged` | a start of a unit that waits for a unit that has not merged |

Where an act breaks several rules, the rules name the first that they check, in a fixed order, so both builds name the same one.

### 6. The JSON form

The judge's JSON form is one function of two texts: the standing and the act. It gives the verdict as text, or an error that says why the text cannot be read (`browser-rules`). Both builds call it, and its form is the cases' and the module's:

- The standing is `{ "plan": { "bolts", "units", "lines" }, "proposals" }`. A bolt is `{ "bolt", "repository", "name", "goal", "state", "held" }`, `state` `open` or `closed`. A unit is version 1's `unit`, `{ "id", "repository", "bolt", "name", "kind", "words", "points", "claims", "waits" }`, with `state`: `queued`, `started`, `merged` or `dropped`. `lines` maps each repository to the ids of its open bolts in line. A proposal is `{ "proposal", "repositories", "bolts", "units", "changes", "state" }`, its bolts version 1's `bolt` and its units version 1's `proposed_unit`, as made, and its changes each `{ "number", "change" }`, `change` version 1's `change`. Its `state` is `waiting`, `approved`, `sent-back` or `dropped`.
- An act is an event as the log holds it: `{ "name": "v1.UnitAdded", "args": { … } }`. The rules read the arguments they judge, and ignore the rest: `signature`, `place`, `at`, `point`, `reasons`, `notes`, `by`, `branch` and `revision`. Any other name, `v1.ElaborationProposed` among them, cannot be read.
- The verdict is `{ "taken": <standing> }` or `{ "refused": { "rule", "words", "offer" } }`, `offer` a list of version 1's `change`, empty where it offers none. Each list in the standing that the rules give is in the order of its ids, and `lines` in line order, so one standing has one text.

### 7. The module speaks JSON text, as Boom's judge does, and bun holds it to the cases

`crates/rules/src/wasm.rs`, built for `wasm32` alone, exports `judge(standing, act)` by wasm-bindgen. It returns the verdict's JSON text, or throws an `Error` with the words of the JSON form's error, as Boom's module does (`booms-webassembly-judge-speaks-json-text-to-a-javascript-host@5309ab42de30`). The crate pins wasm-bindgen with `=0.2.127`, and devenv.nix pins `wasm-bindgen-cli_0_2_127`, Boom's release from the same nixpkgs.

`crates/rules/build-wasm.sh <folder>` builds the crate in release for `wasm32-unknown-unknown` with `--locked`, and runs `wasm-bindgen --target web` into the folder. `crates/rules/test-wasm.sh` builds into `wasm/rollway-rules` of the target directory and runs `bun test crates/rules/tests/wasm` with the folder in `ROLLWAY_RULES_WASM`. Each script reads the target directory from `cargo metadata`, by jq, as Boom's do. The test loads the module by `initSync` with its bytes. It judges each case of `crates/rules/tests/cases/`, and compares the verdict's JSON with the JSON that the case's insta snapshot holds after its header, by deep equality, naming the case that differs. Where the snapshot holds an error, it expects `judge` to throw an `Error` with the snapshot's words.

The table of cases is `crates/rules/tests/cases.rs`: insta's `glob!` over `cases/*.json`, each a case of its own, `{ "standing", "act" }`, judged by the JSON form (`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`). Its snapshot under `tests/snapshots/` holds the verdict's text, or `error: ` and the words where the text cannot be read. A case whose `act` is a string gives that string to the JSON form as it is, so a case holds text that is no JSON. The table holds one case for each rule of decision 5, one for each kind of text that cannot be read, one taken case for each act and each `act` of a change, the yes, the send back and the drop among them, and one for each scenario of the specs that a case proves. A case's standing is the case's own, written whole.

The properties are `crates/rules/tests/properties.rs`, by proptest (`a-rule-over-every-input-is-one-property-test@e907c4f925b9`). A strategy builds a standing from a sequence of generated acts over a few repositories, bolts and units, so that most are taken. Its properties are those the specs name: a refused act leaves the standing equal, the plan keeps its shape after each taken act, and an offer made in order is taken with the refused change after it. One example test beside each shows a reader the property.

This change proposes the decision to Boom as `rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun`.

Not taken:
- wasm-bindgen-test, inside the module. The test would be Rust calling Rust, and would not prove the JSON text that a JavaScript host gives.
- A second set of answers for the module, in bun's snapshots. Two sets drift; the module is held to the machine's.
- A dependency check, as Boom's `check-dependencies.sh`. The build for `wasm32-unknown-unknown` in `rules:typecheck` refuses a SQLite binding or a network client already.

### 8. The tools and the tasks

`devenv.nix` adds `pkgs.bun`, `pkgs.biome`, `pkgs.jq` and `pkgs.wasm-bindgen-cli_0_2_127`, each pinned by `devenv.lock` (`tools-at-their-pinned-versions@274efe1244ff`). A new `biome.json` holds Biome's settings, as Boom's does. `treefmt.nix` formats `biome.json`, `crates/rules/tests/cases/*.json` and `crates/rules/tests/wasm/*.mjs` by Biome, and leaves `crates/rules/tests/snapshots/*.snap` out, as insta writes them (`each-tracked-file-has-a-formatter@7bd720a7a6c1`).

`crates/rules/moon.yml`:

- `format` runs rustfmt, then `biome format` over `crates/rules/tests`.
- `lint` runs clippy for both builds, then `biome lint` over `crates/rules/tests/wasm`.
- `test` runs `cargo test -p rollway-rules`, then `sh crates/rules/test-wasm.sh`.
- `test-files`, with no layer, never cached and never run in CI, runs `cargo test -p rollway-rules` with the arguments after `--`, for a place at work, as Boom's judge's does. It is no check.

Each task's inputs add `/biome.json` where it runs Biome (`a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`). No task reads a Markdown file (`no-task-reads-markdown@a25dda6425d7`). Each comment in the code says its point or names a claim by its name (`a-code-comment-says-its-point-or-names-a-claim@78105795d12c`).

## Claims

This design rests on `rollway-the-familys-planning-tool@3a151fcc3bf6`, `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@bb88ee88c4a0`, `rollway-is-the-familys-planning-tool-and-keeps-the-plan-alone@211f50dab630`, `planning-objects-are-fixed-in-code@9289d5698b33`, `plan@727acd0c298d`, `proposal@fdb25abae74b`, `a-proposal-covers-one-or-more-repositories-and-each-bolt-belongs-to-one@f90a005137c9`, `a-repository-is-in-at-most-one-waiting-proposal@f536db58d647`, `a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources@8c94286cab1f`, `a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom@f90647c2bdc1`, `each-edit-is-its-own-call@ec064514e5a9`, `an-open-bolt-takes-new-units-until-it-lands@028835ea2c55`, `a-bolts-close-waits-on-no-review@4620dab69b57`, `a-landing-is-never-a-persons-act@605582c456c5`, `a-units-estimate-is-in-flumes-points-and-the-drive-balances-work-across-hosts-by-them@3e53fe2ce2d9`, `points@8a9ac80caffb`, `a-places-points-are-its-callers-and-bound-a-streams-first-starts@c06271d7645e`, `booms-judge-is-one-crate-that-the-page-runs-as-webassembly@ffba457dd6e9`, `booms-webassembly-judge-speaks-json-text-to-a-javascript-host@5309ab42de30`, `booms-webassembly-judge-is-held-to-the-examples-by-bun@23535e2af964`, `each-stores-events-have-one-schema-and-one-generator@357351239810`, `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`, `a-rule-over-every-input-is-one-property-test@e907c4f925b9`, `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`, `each-part-is-a-moon-project@561ca40fb85c`, `one-task-per-check@1c550fb50c1d`, `tools-at-their-pinned-versions@274efe1244ff`, `each-tracked-file-has-a-formatter@7bd720a7a6c1`, `a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`, `no-task-reads-markdown@a25dda6425d7`, `a-code-comment-says-its-point-or-names-a-claim@78105795d12c` and `names-use-the-domains-terms@343c9fac7fc5`.

It rests too on the invariant at version `b284f98bc693`, that a yes makes each bolt and unit in one transaction or makes none, and that an edit before the yes takes the same check. `a-repository-is-in-at-most-one-waiting-proposal` and `a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom` each take it as a source. Its name holds the old word that the term `proposal@fdb25abae74b` replaces, so this design names it by its version. That invariant and `each-edit-is-its-own-call` bind boomdrive-cloud and speak in the older words. Rollway's narrative cites the first for a proposal's yes, and this design holds both of a proposal.

`a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources` says that a renamed open bolt keeps its branch. The rules hold no branch: a bolt's branch is the store's, made when the yes opens the bolt, and a rename changes the bolt's name alone.

This design proposes four claims to Boom, each binding rollway: the decisions `rollways-rules-judge-each-act-against-the-plan-as-it-stands` (decisions 1 to 5) and `rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun` (decision 7), and the invariants `an-open-bolt-and-a-unit-in-work-have-their-own-name-in-their-repository` and `a-units-points-are-a-fibonacci-number-from-1-to-89` (decision 1).

## Risks / Trade-offs

- [The standing is passed whole for each act] → A drive's plan holds hundreds of units, a few hundred kilobytes of JSON at most. The store's change can move the tables into the crate, as Boom's judge holds them, where that costs too much.
- [The rules' act names version 1's fields by hand] → The cases hold events in version 1's form, and the store's change maps weir's generated events onto the act. A version 2 of the store adds its names to the act.
- [A renamed open bolt keeps its branch, which the rules do not hold] → The store names each branch once, when the yes opens the bolt. A new bolt can take the name that a renamed open bolt had, and the store keeps the two branches apart.
- [A member can leave a wait across bolts by a move, which only the yes refuses] → The sheet judges a yes before the member gives it, by the same judge, and shows the rule that would refuse it.

# Tasks

Each check runs alone, one `sluice exec` at a time.

## 1. What the models are given

- [x] 1.1 `boom.rs` gives a claim whole at a version, the claims that stand for a repository, and the name that Boom registers a repository by. Verify: `command:test-files -- --lib boom`.
- [x] 1.2 `planning/find.rs` sorts each due rule, asks the packets and marks the bolts, and `planning/given.rs` writes `given.md`. `rollway planning find` commits the files and gives its exit. Verify: `command:test-files -- --lib planning`.

## 2. The check and the acts

- [x] 2.1 `planning/change.rs` reads and checks `plan.json`, with a test for each refusal. Verify: `command:test-files -- --lib planning`.
- [x] 2.2 `planning/answers.rs` holds a change across a context's edge for the larger model, and joins the packets' work to the new work. `planning/acts.rs` names a rule on a piece, in a new proposal and in a waiting one. Verify: `command:test-files -- --lib planning`.

## 3. The kind

- [x] 3.1 The package `plan@3` with its three prompts, and the plugin's test of its statechart. Verify: `plugin:test`.

## 4. The ask

- [x] 4.1 `flume.rs` reads the kinds of a folder, and `rollway ask` plans with those that can run. Verify: `command:test-files -- --lib commands::ask`.
- [x] 4.2 The sheet says the reasons of the run. Verify: `command:test-files -- --lib commands::ask`.
- [x] 4.3 The skill `using-rollway` says what the ask does now. Verify: `claude-code:test`.

## 5. Proof

- [x] 5.1 One real run over a plan with a bolt that waits and one in progress, and one on an empty drive.

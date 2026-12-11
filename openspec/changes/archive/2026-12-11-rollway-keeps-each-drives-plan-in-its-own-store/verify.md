# Verify: rollway-keeps-each-drives-plan-in-its-own-store

Verified on `change/rollway-keeps-each-drives-plan-in-its-own-store` at `bf426ed`, 2026-12-11. The work holds. The change is ready to archive.

## The whole checks

The whole checks ran once, through sluice, as CLAUDE.md names them: `sluice exec main -- moon run :#check-fast`. Every task tagged `check-static` is also tagged `check-fast`, so this one run covers the gate's layer, the tests, and each task that the tasks' workflow follow-up names: the tasks tagged `check-static`, `rollway:test`, `rollway:schema-generated`, `rules:test` and `root:changes`. All 12 tasks passed, and the command exited 0.

| Task | Outcome |
|---|---|
| `root:format` (treefmt) | pass: 153 files, 0 changed |
| `root:specs` | pass: `browser-rules`, `plan-rules` and `proposal-rules`, 3 of 3 |
| `root:changes` | pass: 1 open change, valid under `--strict`, archives to specs that validate |
| `rules:format` (rustfmt, Biome) | pass: Biome checked 107 files, no fixes |
| `rules:lint` (clippy for the machine and for wasm32, Biome lint) | pass |
| `rules:typecheck` (the machine and wasm32) | pass |
| `rules:test` | pass: `cases` 1 test, `properties` 6 tests, and bun 108 tests, 0 failures |
| `rollway:format`, `rollway:lint`, `rollway:typecheck` | pass |
| `rollway:schema-generated` | pass: `crates/rollway/src/events` is what weir writes from the schema |
| `rollway:test` | pass: the library's 17 unit tests and `tests/properties.rs`'s 2 tests, 0 failures |

moon logged warnings that it could not write the outputs archive from sluice's sandbox. These are warnings about caching. No task failed because of them.

## OpenSpec

- `openspec instructions apply --change rollway-keeps-each-drives-plan-in-its-own-store --json`: `state: all_done`. All 9 tasks are done: 1.1, 1.2, 2.1, 2.2, 3.1 to 3.3, 4.1 and 4.2.
- `openspec validate rollway-keeps-each-drives-plan-in-its-own-store --strict`: `Change 'rollway-keeps-each-drives-plan-in-its-own-store' is valid`.

## Tasks against the tree

| Task | What the tree holds |
|---|---|
| 1.1 | `crates/rollway/moon.yml` holds `test-files` (no tag, `cache: false`, `runInCI: false`), and the inputs of `lint`, `typecheck` and `test` take `/schema/**/*` |
| 1.2 | `Cargo.toml` names weir's five crates at `8bbaccff…`, `livestore-schema` at afterthought's `livestore-contrib` `fc59ceea…`, tokio, tokio-util and tempfile, each with its comment. `crates/rollway/Cargo.toml` adds `[lib]`. `devenv.nix` adds `pkgs.rustPlatform.bindgenHook` with its comment |
| 2.1 | `schema/v1/` holds 14 files, and `git rev-parse HEAD:schema/v1` gives `4d04865a8d18fe63f2abf0e61c7bb9cd4afce503`. `src/lib.rs` declares `#[rustfmt::skip] pub mod events;`. `treefmt.nix` leaves `schema/**` and `crates/rollway/src/events/**` out by name. `examples/schema-generated.rs` and `examples/schema-generated/check.rs` check by `weir_schema::check` with `Form::Store`. `schema-generated` is tagged `check-fast` alone, with its own `CARGO_TARGET_DIR` |
| 2.2 | `each_example_reads_as_the_rules_read_it` in `src/lib.rs` |
| 3.1 | `src/store/mod.rs` (`STORE`, `SPOKEN`, `MAKERS`, `spoken()`), `src/store/tables.rs` (twelve tables, `standing`, `brought`, `passed_over`), `src/store/materialize.rs` (a materializer for each of the thirteen events) |
| 3.2 | `crates/rules/src/generate.rs` behind the feature `generate`, proptest optional. `crates/rules/tests/properties.rs` takes its sequences from it. The wasm32 build takes no feature |
| 3.3 | `crates/rollway/tests/properties.rs`: the property at 32 cases and the example `a_proposal_worked_and_one_refused` |
| 4.1 | `src/store/open.rs`: `state_folder`, `folder`, `accounts_folder`, `Accounts::naming`, `Accounts::attached`, `open` |
| 4.2 | `src/store/drive_store.rs`: `DriveStore` with `write`, `read`, the opening's retry for `weir_bounded::TRY_FOR`, and the push's wait of `PUSH_FOR`, both shorter by `waiting` |

## Requirements and scenarios

Each scenario of `specs/drive-store` is proved by a test that passed in the run above. Each test was read against its scenario's WHEN and THEN.

| Requirement | Scenario | Proof | Holds |
|---|---|---|---|
| Each drive's plan is Rollway's store for the drive | The local drive's store | `store::drive_store::tests::the_local_drives_store` | yes: `stores/rollway_local` is a folder of the state folder, and its log holds the event |
| | The state folder | `store::open::tests::the_state_folder` | yes: `/s/rollway`, and `/h/.local/state/rollway` with `XDG_STATE_HOME` unset or empty |
| The store syncs while an account's host.toml names its drive | No account names the drive | `store::open::tests::no_account_names_the_drive` | yes: `Backend::None` and `SyncHealth::NoBackend`, for `d1` and for `local` even where a `host.toml` names `local`, and past a `host.toml` that does not read |
| | Two accounts name the drive | `store::open::tests::two_accounts_name_the_drive` | yes: `a`'s `host.toml` is chosen though `b`'s was written first, and the store's backend is `a`'s origin |
| The store's events are version 1 of the cloud's schema | A schema changed and its Rust not | `rollway:schema-generated` and `tests::the_committed_events_are_what_weir_writes` | yes, as task 2.1 sets its proof: both run the one check of `check.rs`, which compares what weir writes from `schema/` with `src/events/`. The task passes on the tree, and the test shows a copy that differs by one byte named by `v1.rs` alone, "differs". The test changes the Rust, not `UnitAdded.schema.json`; the comparison is the same either way |
| | Each example reads as Rollway's rules read it | `tests::each_example_reads_as_the_rules_read_it` | yes: 13 event files read; the eleven of the plan read as acts, the elaboration's two as `Unreadable::NoAct` |
| The store speaks version 1 alone, and a bolt's hold and release name their maker | A commit of another version | `store::tables::tests::a_commit_of_another_version` | yes: the error names `rollway_local`, `v2.BoltHeld` and `version 2`, and the log, the standing and `passed_over` are empty |
| | The makers of the store's events | `store::tables::tests::the_makers_of_the_stores_events` | yes: `v1.BoltHeld` and `v1.BoltReleased` by `by`, no other of `events::NAMES`, and `SPOKEN` is `[1]` |
| An act is judged at the head of the host's copy before it is committed | A refused act | `store::drive_store::tests::a_refused_act` | yes: `Rule::RepositoryWaits`, its words name the waiting proposal, and the log holds the first event alone |
| | A taken act | `store::drive_store::tests::a_taken_act` | yes: one `v1.ProposalMade`, and the tables hold the proposal, waiting |
| The tables hold the plan as the rules leave it in the store's order | Read back as written | `store::tables::tests::read_back_as_written` | yes: the bolt open at line 0 with its proposal, the merged unit with its place, branch and revision, the other unit queued, the proposal approved with its place, point, notes and signature, and the standing equal to the rules' |
| | Any sequence of acts | `the_tables_hold_what_the_rules_leave` (proptest, 32 cases) and `a_proposal_worked_and_one_refused`, in `tests/properties.rs` | yes: after each event, the tables' standing equals the rules' standing and `passed_over` equals the refused events |
| An event that the rules refuse in the store's order is passed over | Two hosts propose for one repository | `store::tables::tests::two_hosts_propose_for_one_repository` | yes: the first proposal waits, no row of the second, and `passed_over` holds event 2 under `repository-waits` |
| An intent's next elaboration stays in the store's log | An elaboration proposed | `store::tables::tests::an_elaboration_proposed` | yes: the log holds `v1.ElaborationProposed`, and every row of every table is as it was |
| A command holds the store only while it reads or writes it | Two writes at once | `store::drive_store::tests::two_writes_at_once` | yes: the second write is still waiting after 5 seconds, writes once the holder shuts, and the log holds both events in order |
| | A store held past the wait | `store::drive_store::tests::a_store_held_past_the_wait` | yes: `TRY_FOR` is 30 seconds, the write fails with "another process holds rollway_local" after at least that, and the log is empty |
| A write waits for its events to reach the cloud | A write while the cloud does not answer | `store::drive_store::tests::a_write_while_the_cloud_does_not_answer` | yes: `PUSH_FOR` is 30 seconds, the write takes the act after at least that, and the host's copy holds the event with 1 waiting |

## Findings

None that block the archive.

# Tasks

Work in order, one `sluice exec` at a time. Each group is one commit, and group 1
is whole and green before group 2 begins. No test is new: a test named here
stands today, and changes only where its task says so. A check that runs no test
does not pass its task: read the count. A test that fails on a busy computer is
run once more alone, and if it passes, it passed. `sheet.rs` is not touched. The
whole gate runs once, after the last task, and is no task here.

## 1. Weir's present main

- [x] 1.1 In `Cargo.toml`, put every weir crate, `weir-git-tree` and `weir-tree` among them, at `6d8c5e7f017cd5167790ee6d8650c460fc05cb69` and `livestore-schema` at `edeedc8a6522c08229500c429f71e0ccf4d11b4f`, and make each comment there that names a revision say what now holds. Move `Cargo.lock`, and give `nix/packages/git-crates.nix` the hash of each git crate that the lock names, the new ones too, and no other. Check: `sluice exec main -- moon run nix:typecheck`.
- [x] 1.2 Write `crates/rules/src/events/` again with weir's generator at the new revision from `$ROLLWAY_PUBLISHED_SCHEMAS/stores/rollway`; the pin of the schemas stays. Check: `sluice exec main -- moon run rules:lint`.
- [x] 1.3 Make `rollway-command` compile, its tests too, with what Weir now gives. Each `Call` is made with its limit, each `Run::output` takes a halt, and the store is read through `tables()`, `log()` and `events()`. A launch, in `flume.rs` and in `ask.rs`, has the limit of one hour and a submit that of five minutes, two constants of `flume.rs` (design 1). `spoken()` gives the names of the events of versions 1, 2, 4 and 5 (design 2). Check: `sluice exec main -- cargo check -p rollway-command --all-targets`.
- [x] 1.4 The generated events are what weir's generator writes. Check: `sluice exec main -- moon run command:test-files -- the_committed_events_are_what_weir_writes`.
- [x] 1.5 Give the opening `Fields` from the generated `SCHEMA`, as design 2 lists them, so that the store takes every event that it takes today but one whose words hold a secret or a path. In `store/tables.rs`, `a_commit_of_another_version` expects the store and the event's name and no version, and the tests that read `spoken.versions` read the names. Check: `sluice exec main -- moon run command:test-files -- store::tables`.
- [x] 1.6 Remove what Weir does: `bound`, `literal` and `listed`, for binds; Rollway's own paging of the log, for `events()` and `log()`; and the form check in `DriveStore::write_all`, for the commit's own. Check: `sluice exec main -- moon run command:test-files -- store::drive_store`.
- [x] 1.7 Take the tests' keys from weir-sign's feature `soft`, as a development dependency alone. Keep in `sign::soft` only what Weir has not, the seam `SoftKeys` and the absent key, and drop each development dependency that nothing then uses. Check: `sluice exec main -- moon run command:test-files -- sign::`.
- [x] 1.8 The packages of `plugins/boomdrive` read through the new weir-kinds as before. Check: `sluice exec main -- moon run plugin:test`.
- [x] 1.9 The license of each new crate is on the list of `deny.toml`. This run fetches the crates. Check: `sluice exec main -- moon run root:licenses`.

## 2. A time limit on the launch and on the submit

- [x] 2.1 Extend `the_limit_of_each_call` in `flume.rs` with the submit, so that it holds 30 seconds for each read, one hour for the launch and five minutes for the submit, and that a launch that is stopped names itself and its limit. Correct the module's comment, which says that neither has a limit. Check: `sluice exec main -- moon run command:test-files -- the_limit_of_each_call`.
- [x] 2.2 In `ask.rs`, `ran` takes a limit and no option, its words name that limit, the comment on the launch says why it is an hour, and the tests' `Run` expects one hour for the launch. Check: `sluice exec main -- moon run command:test-files -- commands::ask`.

## 3. Whether a bolt needs a yes

- [x] 3.1 Give `crates/rules/src/due.rs` one public function that says whether a bolt at a place waits for nothing but an approval, and have `due` decide by the same rule (design 3). What is due does not change. Check: `sluice exec main -- moon run rules:test-files -- due::`.
- [x] 3.2 Remove `needs_approval` from `commands/bolts.rs`, and have `run.rs` and `follow.rs` call the rules. Check: `sluice exec main -- moon run command:test-files -- a_manual_bolt`.

## 4. Which record belongs to which piece

- [x] 4.1 Add `crates/rules/src/records.rs` with the plain types and the match of a launch and of an end to a unit, from `run.rs`, `is_kind`, `is_before` and `base` among them (design 4). `flume.rs` reads Flume's JSON into those types, and `run.rs` keeps the events that it writes, the calls and the words. The tests stay where they are. Check: `sluice exec main -- moon run command:test-files -- commands::run`.
- [x] 4.2 Move the match of a record to a bolt from `bolts.rs` there: its places with their ends, the newest, the live one, its head and base, the ends that no run holds, and the launches that close it. `bolts.rs` keeps the calls and the words. Check: `sluice exec main -- moon run command:test-files -- commands::follow`.
- [x] 4.3 The rules build for the machine and for the browser with the new module and `time`. Check: `sluice exec main -- moon run rules:lint`.

## 5. The position and the runs from tables

- [x] 5.1 Add the table of the position to `store/tables.rs`, raised in `store/materialize.rs` by each event of `RUNS`, one that the rules pass over too, and have `Reading::position` read it (design 5). Correct the comment that counts the tables. Check: `sluice exec main -- moon run command:test-files -- the_position`.
- [x] 5.2 Add to `units` the column of when the unit entered the plan, set by the act that adds the unit and by the answer that makes a proposal's units, and have `Reading::runs` read the units' entries and starts from `units` alone. The check of the signed acts still reads the log. Check: `sluice exec main -- moon run command:test-files -- when_a_unit_entered_the_plan`.
- [x] 5.3 The tables still hold what the rules leave, after any sequence of acts. Check: `sluice exec main -- moon run command:test-files -- the_tables_hold_what_the_rules_leave`.

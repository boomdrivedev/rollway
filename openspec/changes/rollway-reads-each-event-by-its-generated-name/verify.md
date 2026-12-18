# Verify

The verify stage of `rollway-reads-each-event-by-its-generated-name`, on
`change/rollway-reads-each-event-by-its-generated-name` at `5d75392`,
against `bolt/rollway-names-events-from-its-generated-events`. The work
holds: the checks pass, OpenSpec reads every task done and the change
valid, and each requirement and scenario of `specs/drive-store/spec.md`
and `specs/versioning/spec.md` is met.

## The checks

`sluice exec bolt/rollway-names-events-from-its-generated-events`, run
once with no command, ran the bolt's `#check-static` for the projects
that the branch touches and passed: 13 tasks, recorded under their keys
for `5d75392`.

| project | format | lint | typecheck |
|---|---|---|---|
| `rollway` | pass | pass | pass |
| `rules` | pass | pass | pass |
| `plugin` | pass | pass | pass |
| `nix` | | pass | pass |
| `root` | pass (treefmt) | | `root:licenses` pass |

`rules:typecheck` builds the rules for the machine and for
`wasm32-unknown-unknown`, so the generated events and the two crates
that they call, `weir-instance` and `livestore-schema`, build for the
browser.

No gate runs a test. Beside the gate, this stage ran the two unit tests
that hold the drive-store's scenarios, as one narrow call, `cargo test
--locked -p rollway --lib -- tests::the_committed_events_are_what_weir_writes
tests::each_example_reads_as_the_rules_read_it`: 2 passed, 0 failed.

## OpenSpec

- `openspec instructions apply --change
  rollway-reads-each-event-by-its-generated-name --json`: state
  `all_done`, 12 of 12 tasks complete (1.1 to 1.3, 2.1, 2.2, 3.1 to 3.3,
  4.1 to 4.3, 5.1).
- `openspec validate rollway-reads-each-event-by-its-generated-name
  --strict`: `Change 'rollway-reads-each-event-by-its-generated-name' is
  valid`.

## The specs against the work

### drive-store: The store's events are versions 1, 2, 4 and 5 of the published schema for Rollway

The generated events moved with `git mv`, byte for byte, from
`crates/rollway/src/events/` to `crates/rules/src/events/` (the diff
shows five renames of 0 lines, `mod.rs`, `v1.rs`, `v2.rs`, `v4.rs` and
`v5.rs`). The rules declare `#[rustfmt::skip] pub
mod events;`, and the command line's `lib.rs` gives `pub use
rollway_rules::events;`, so the command line takes the events from the
rules. `crates/rules/Cargo.toml` takes `weir-instance` and
`livestore-schema`, and `Cargo.lock` adds only those two to
`rollway-rules`' dependencies.

- **A schema changed and its Rust not.** `examples/schema-generated/check.rs`'s
  `generated()` gives `../rules/src/events`, the message and the opening
  comment name `weir schema gen schema --rust crates/rules/src/events`,
  and `rollway:schema-generated` takes `/crates/rules/src/events/**/*`
  as input. `tests::the_committed_events_are_what_weir_writes`, which
  calls the same check, passed: the committed Rust is what weir writes
  now.
- **Each example reads as Rollway's rules read it.**
  `tests::each_example_reads_as_the_rules_read_it` walks `events::NAMES`
  and each example, reads each as its generated `Event` and as an `Act`,
  and holds the act to the event by a `match` of the 22 variants with no
  wildcard; each of version 2's three unit runs reads as the act of
  version 1's generated name. It counts 22 events and passed.

### drive-store: Rollway names each event by the Rust that weir writes

No expression of the rules' or the command line's code outside tests
spells an event's name. A search of `crates/rollway/src`,
`crates/rules/src`, `crates/rollway/examples` and `plugins` for
`"v<N>.<Name>` outside the generated events finds names only in `mod
tests`, in the test-only `commands::support` (`#[cfg(test)]` in
`commands/mod.rs`) and in `tests/properties.rs`, and in doc comments
elsewhere. `starts_with("v2.Unit")` is gone from `generate.rs`.

- `Act::from_event` matches each generated constant,
  `v1::UnitMerged::NAME | v2::UnitMerged::NAME => Act::MergeUnit(…)`,
  with `Unreadable::NoAct` for any other name.
- `materialize.rs`'s `event_columns` takes the `Act` that `judged` read
  and matches it with no wildcard; `AddUnit`, `MoveBolt`, `HoldBolt`,
  `ReleaseBolt` and `DropUnit` write none.
- `drive_store.rs`: `MERGES = [v1::UnitMerged::NAME,
  v2::UnitMerged::NAME]`, and `landed` selects `WHERE name IN (…)` with
  one placeholder for each name of `MERGES` and binds `MERGES`.
- `show.rs`: `WHOLE_ANSWER = v1::ProposalAnswered::NAME` and
  `PART_ANSWER = v5::PartAnswered::NAME` are what `show` passes to
  `reading.event` and `reading.events`.
- `store/mod.rs`: `MAKERS` gives `v1::BoltHeld::NAME` and
  `v1::BoltReleased::NAME`, each by `by`.
- The commands, `planning/acts.rs`, `draft.rs` and the generator name
  each event they write by its generated constant.

- **A unit's landing selects each merge.** The test groups the names by
  the act that they read as and asserts that the names read as
  `Act::MergeUnit` are `store::drive_store::MERGES`, `v1.UnitMerged` and
  `v2.UnitMerged`. It passed.
- **The sheet selects each answer.** The same test asserts that the one
  name read as `Act::Answer` is `commands::show::WHOLE_ANSWER`,
  `v1.ProposalAnswered`, and the one read as `Act::AnswerPart` is
  `commands::show::PART_ANSWER`, `v5.PartAnswered`. It passed.

### versioning: The component's paths are what a host takes of Rollway at its tag

`.config/timber.toml` keeps `crates/**` among the component's paths, so
`crates/rules/src/events/v1.rs` lies under one. `nix/tests/policy.nix`
names `crates/rules/src/events/v1.rs` in place of
`crates/rollway/src/events/v1.rs`, in `madeFrom` and in the case of the
paths with `crates/**` left out.

- **The files that a version is made from.** `madeFrom` lists the
  scenario's sixteen files, `crates/rules/src/events/v1.rs` among them.
- **The files that no host takes.** Unchanged by the work.
- **Paths that leave out what a version is made from.** The case with
  `crates/**` left out expects `crates/rollway/src/main.rs`,
  `crates/rollway/build.rs`, `crates/rules/src/events/v1.rs` and
  `crates/rules/src/lib.rs`.

`nix:lint` and `nix:typecheck` passed in the gate. This stage did not
run `nix:test`; task 1.3 records it passed in the apply stage.

`treefmt.nix` excludes `crates/rules/src/events/**` in place of
`crates/rollway/src/events/**`, and `root:format` passed.

## Claims

The code cites `a-reader-names-each-event-by-its-stores-generated-definition`,
`each-stores-events-have-one-schema-and-one-generator`,
`a-rule-two-tools-apply-has-one-owner` and
`rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order`,
each accepted in Boom.

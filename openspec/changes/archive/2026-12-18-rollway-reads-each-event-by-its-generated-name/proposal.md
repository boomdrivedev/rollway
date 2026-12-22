# Proposal

## Why

Rollway spells the name of each event of its store itself. Its rules
read each act by a name that they spell (`Act::from_event`), a unit's
landing selects its merges by two names spelled in SQL (`landed`), and
the materializer, the sheet, the store's makers, a planning run and each
command that writes an event spell them again. The Rust that weir writes
from `schema/` gives each name, but the rules cannot take it from the
command line's crate, which depends on them. A name that a new version
adds or changes then passes the build and the tests, and the rules read
that event as no act. The accepted invariant
`a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071`
forbids this, and boom's `booms-judge-reads-each-event-by-its-generated-name`
gives the shape that Rollway takes.

## What Changes

- weir writes the store's events into the rules,
  `crates/rules/src/events/`, in place of `crates/rollway/src/events/`.
  The rules take `weir-instance` and `livestore-schema`, which that Rust
  calls, and no other crate. The command line takes the events from the
  rules, and `rollway:schema-generated` holds the rules' copy to what
  weir writes.
- `Act::from_event` matches each event on its generated name.
- The test `each_example_reads_as_the_rules_read_it` takes the generated
  list of names, reads each example as its generated event, and holds
  the act that the rules read to the act of the event's generated type,
  by a match over the generated events that names each one. A renamed
  event, or an event that a new version adds, fails its build. The test
  also holds each reading that selects events by name to the names that
  the rules read as its act.
- `landed` selects a unit's merges by their generated names, bound into
  its SQL.
- The materializer sets each event's own columns by the act that the
  rules read, not by its name.
- Every other name in the code outside tests comes from the generated
  Rust: the store's makers, a planning run's count of what it proposed,
  the sheet's answers, each event that a command or a planning run
  writes, and each event of the rules' generator.
- A test that selects events from the store by name takes the generated
  name. A test that asserts a name that a spec states, or writes an
  event under it, keeps the name.
- No event, schema, table, rule, refusal, snapshot or command changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store`: the Rust that weir writes is the rules', and the
  command line takes it from them; Rollway names each event by that
  Rust, and a test holds each reading that selects events by name to the
  Rust's list of names.
- `versioning`: the file of the generated events that the scenario of
  the files a version is made from names is the rules'.

## Out of scope

- The spelled names in boom, flume, millpond, weir and the cloud. Each
  repository makes its own change.
- An event of a version that Rollway's generated Rust lacks.
  `each-event-is-critical-unless-its-schema-marks-it-skippable@a3950ca45c87`
  says what a reader does with it, and this change does not build it.
- The WebAssembly module's test in bun. It asserts names that a spec
  states, and Rollway has no generated TypeScript to name them by.

## Impact

- Moved: `crates/rollway/src/events/` to `crates/rules/src/events/`.
- `crates/rules/Cargo.toml`, `crates/rules/src/lib.rs`,
  `crates/rules/src/act.rs` and `crates/rules/src/generate.rs`.
- `crates/rollway/src/lib.rs`, `crates/rollway/examples/schema-generated.rs`,
  `crates/rollway/examples/schema-generated/check.rs` and
  `crates/rollway/moon.yml`'s `schema-generated`.
- `crates/rollway/src/store/drive_store.rs`, `materialize.rs` and
  `mod.rs`; `crates/rollway/src/commands/answer.rs`, `approval.rs`,
  `planning.rs`, `policy.rs`, `propose.rs` and `show.rs`;
  `crates/rollway/src/draft.rs` and `crates/rollway/src/planning/acts.rs`.
- `treefmt.nix`'s exclude of the generated events, and
  `nix/tests/policy.nix`'s file of them.
- `Cargo.lock`: the rules' two new dependencies, each already locked at
  the revision that the workspace pins, so `nix/packages/git-crates.nix`
  does not change.
- Boom: this change proposes no claim. It applies
  `a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071`,
  `each-stores-events-have-one-schema-and-one-generator@fdb635162496`,
  `a-rule-two-tools-apply-has-one-owner@9141538ac2c2` and
  `rollways-rules-judge-each-act-against-the-plan-as-it-stands@482e68584145`.

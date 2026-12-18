## Context

`weir schema gen schema --rust crates/rollway/src/events` writes the
store's events: a module for each version, `v1`, `v2`, `v4` and `v5`,
with a type for each event whose `livestore_schema::Event::NAME` is its
name `v<N>.<Name>`; `NAMES`, each event's name by version and then by
name; `VERSIONS`; each version's `SCHEMA`; and the enum `Event`, with a
variant for each event, `Event::read` and `Event::name`. That Rust calls
`weir_instance` and `livestore_schema`, and nothing else beyond serde.
`rollway:schema-generated` holds it to what weir writes, byte for byte,
and `tests::the_committed_events_are_what_weir_writes` runs the same
check (`each-stores-events-have-one-schema-and-one-generator@fdb635162496`).

The command line's crate holds that Rust and depends on the rules, so the
rules cannot take it. The brief names two spellings: `Act::from_event`
in `crates/rules/src/act.rs`, and the SQL of `landed` in
`crates/rollway/src/store/drive_store.rs`. A search of the code outside
tests finds the others that the proposal lists:

| Place | What it spells | Kind |
|---|---|---|
| `crates/rules/src/act.rs`, `Act::from_event` | each of the 22 events | reader |
| `crates/rollway/src/store/drive_store.rs`, `landed` | a unit's two merges, in SQL | reader |
| `crates/rollway/src/store/materialize.rs`, `event_columns` | 16 events, and `_` for the other six | reader |
| `crates/rollway/src/commands/planning.rs`, `Proposed::take` | the five events that a run writes | reader |
| `crates/rollway/src/commands/show.rs`, `show` | a whole answer and a part's answer | reader |
| `crates/rollway/src/store/mod.rs`, `MAKERS` | a bolt's hold and its release | the store's opening |
| `answer.rs`, `approval.rs`, `policy.rs`, `propose.rs`, `draft.rs` | the event that each writes | writer |
| `crates/rollway/src/planning/acts.rs` | each event that a planning run writes | writer |
| `crates/rules/src/generate.rs` | each event of the generator of act sequences, and the prefix `v2.Unit` | writer for the property tests |

The brief's headline is that Rollway never takes an event's name from a
string that it spells, and the invariant binds every reader, so this
change covers each place of the table. A writer that spells a name fails
loudly when the name goes, since `Event::read` refuses a name of no
event, but it is still a second spelling, and each one is a word long to
fix.

boom's change `booms-judge-reads-each-event-by-its-generated-name`
takes each name as the generated `NAME`, classes each event as read or
carrying nothing, and holds the classes to `NAMES` in a test. boom's
judge holds its own generated events, beside its rules, and builds as
WebAssembly with them.

## Goals / Non-Goals

**Goals:**

- No expression of the code of `crates/rules/src` or `crates/rollway/src`
  outside tests spells a name `v<N>.<Name>`. Comments still name events
  in prose.
- An event that a new version adds, or a renamed event, fails the build
  of a test, or a test, and never passes a reading in silence.
- Each reading that selects events by name is held, in a test, to the
  names that the rules read as its act.
- Every judgment, refusal, table, snapshot and command answers as it does
  now.

**Non-Goals:**

- Reading each event through the generated `Event::read` in the rules or
  the materializer. It runs weir's check of the schema at each call, and
  the rules read only the arguments that they judge, with serde's words
  when one is missing (`Unreadable::Args`), which the table of cases
  holds as snapshots.
- A TypeScript definition for the WebAssembly module's test in bun.
- An event of a version that the generated Rust lacks
  (`each-event-is-critical-unless-its-schema-marks-it-skippable@a3950ca45c87`).

## Decisions

### 1. The rules hold the generated events

The generated Rust moves to `crates/rules/src/events/`, byte for byte,
and weir writes it there: `weir schema gen schema --rust
crates/rules/src/events`. The rules' `lib.rs` declares it
`#[rustfmt::skip] pub mod events;`, with the comment that the command
line's `lib.rs` gives it now. The rules take `weir-instance` and
`livestore-schema` from the workspace, the two crates that the Rust
calls; both are in `Cargo.lock` at the revisions that the workspace
pins, so no package is added and `nix/packages/git-crates.nix` does not
change. The command line's `lib.rs` gives `pub use rollway_rules::events;`
in place of its module, so each path `crate::events::…` of the command
line stays.

A trial build of the rules with the moved events, for
`wasm32-unknown-unknown`, in debug and in release, passed with those
two crates alone. The module exports nothing that calls weir's check, so
its build for size drops that code.

`rollway:schema-generated` stays the command line's task, since its
example takes `weir-schema` as a dev-dependency of the command line.
`examples/schema-generated/check.rs` gives the rules' `src/events/` as
the folder that weir writes into, the example's message names the new
command, and the task's inputs name `/crates/rules/src/events/**/*` in
place of the command line's folder
(`a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`).
`treefmt.nix` excludes `crates/rules/src/events/**` in its place, with
its reason. `nix/tests/policy.nix` names `crates/rules/src/events/v1.rs`
as a file that a version is made from, in `madeFrom` and in "Paths with
no crates", as the delta of `versioning` states. Every moon task of the
rules already takes `/crates/rules/**/*` as input, and every task of the
command line that builds it takes it too.

Alternatives:

- A crate of its own for the events, which both crates take. That adds a
  moon project with its four checks for Rust that no person writes, and
  the rules and the command line would still each take it. The brief and
  boom's judge put the events with the reader that builds as
  WebAssembly.
- weir writing a second copy into the rules. Two copies of one
  definition is what the invariant forbids.

### 2. The rules read each event by its generated name

`Act::from_event` keeps its `match`, and each arm takes the generated
constant, `v1::ProposalMade::NAME => Act::Propose(read(name, args)?)`,
`v1::UnitMerged::NAME | v2::UnitMerged::NAME => …`, with
`livestore_schema::Event` imported as `_`. A trial in the rules' build
for `wasm32-unknown-unknown` matched a `&str` on these constants, in both
the type-relative and the qualified form, with clippy's `-D warnings`.
Refusals do not change: a name of no arm is `Unreadable::NoAct`, and
arguments that do not read are `Unreadable::Args` in serde's words.

Alternative: boom's one table of readings, a row for each event built
from its type. The rules read each event into their own types, which hold
fewer fields than the generated ones, so a row would carry only the
name and the `Act` constructor; the `match` gives the same with no new
type, and the test of decision 4 holds it to the definition.

### 3. The materializer sets each event's columns by its act

`judged` already reads the event's act with `Act::from_event` before it
judges it. `event_columns` takes that act in place of the event's name
and matches the `Act` enum with no wildcard: `Act::Propose(_)` for a
proposal's place, point and reasons, `Act::StartUnit(_)` for a start of
either version, `Act::OwnBolt(_) | Act::UnownBolt(_)` for a bolt owner's
branch and time, and `Act::AddUnit(_) | Act::MoveBolt(_) |
Act::HoldBolt(_) | Act::ReleaseBolt(_) | Act::DropUnit(_)` for the acts
whose events set no column of their own. Each arm writes the statements
that the arm of the event's name writes now, so the tables do not
change. A new act fails the materializer's build, and the rules own the
one map from an event's name to its act
(`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`,
`rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order@ad3a4a950847`).

Alternative: match on the generated names, with a list of the names
that set no column, held to `NAMES` by a test. That keeps a second map
from names to columns, which the act already gives.

### 4. One test holds the rules and each selection to `NAMES`

`tests::each_example_reads_as_the_rules_read_it`, in the command line's
`lib.rs`, keeps its name and its walk over `events::NAMES` and the
examples of `schema/`. For each example it reads the generated event,
`events::Event::read(name, example)`, and the rules' act,
`Act::from_event(name, example)`, and holds the act to the event's
variant through a `match` of the generated `Event` with an arm for each
of its 22 variants and no wildcard: `Event::ProposalMade(_)` must read as
`Act::Propose(_)`, and so on. Each of version 2's three unit runs must
also read as the act of its example under version 1's generated name. An
event that a new version adds is a new variant, so the `match` no longer
builds; a renamed event's type is gone, so its arm no longer builds; and
an event that the rules do not read fails the test, naming the event and
the example. No string of the test names an event. It counts 22 events,
as the spec states.

The same walk groups the names by the act that they read as, and holds
each reading of the store that selects events by name to its group:

- `drive_store::MERGES`, the names that `landed` selects, is the names
  that read as `Act::MergeUnit`.
- `show::WHOLE_ANSWER`, the name that the sheet selects for a whole
  answer, is the one name that reads as `Act::Answer`, and
  `show::PART_ANSWER` the one that reads as `Act::AnswerPart`.

`a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071`
names this test's shape: a reader that classes each event of the
definition, held to its list of names in a test.

### 5. `landed` binds the generated names of a merge

`drive_store.rs` gives `pub(crate) const MERGES: [&str; 2] =
[v1::UnitMerged::NAME, v2::UnitMerged::NAME]`. `landed`'s SQL selects
`WHERE name IN (…)` with one placeholder for each name of `MERGES`, made
from its length, and binds `MERGES`. Everything else of `landed` stays.

Alternative: select every event and keep those that the rules read as a
merge. That reads the whole log's arguments at each approval.

### 6. Every other spelling takes the generated `NAME`

- `store/mod.rs`: `MAKERS` gives `(v1::BoltHeld::NAME, "by")` and
  `(v1::BoltReleased::NAME, "by")`. `the_makers_of_the_stores_events`
  keeps the names that the spec states.
- `commands/show.rs`: `WHOLE_ANSWER = v1::ProposalAnswered::NAME` and
  `PART_ANSWER = v5::PartAnswered::NAME`, each `pub(crate)`, are what
  `show` passes to `reading.event` and `reading.events`.
- `commands/planning.rs`: each arm of `Proposed::take` matches a generated
  constant. Its wildcard stays: `take` reads only the events that the
  run itself writes, which `planning/acts.rs` names by the same
  constants.
- `planning/acts.rs`: each `Made::Event` and the parts set name their
  event by its generated constant.
- `answer.rs`, `approval.rs`, `policy.rs`, `propose.rs` and `draft.rs`:
  each `Event::read` names its event by its generated constant.
- `crates/rules/src/generate.rs`: each event's name is its generated
  constant, and a unit's run of version 2 takes its `seq` where the act
  is a start, a merge or a drop and the seed picks version 2, in place
  of the test of the name's prefix.

### 7. What the tests keep, and what they select by the generated name

As boom's decision 6 has it, a test that asserts a name that a spec
states, or writes an event under it, keeps the name: `support::write`,
`support::commit`, the lists that `support::logged` and `logged` are held
to, `the_makers_of_the_stores_events`, the property tests' lists of
names, and the cases of the rules. A test that selects events from the
store by name takes the generated constant: `answered` in `answer.rs`,
`approved` in `approval.rs`, the selections in `planning.rs`'s and
`policy.rs`'s tests, and `a_read_of_the_log_and_a_proposals_columns` in
`drive_store.rs`. The WebAssembly module's test in bun asserts names that
the spec states and keeps them.

## Risks / Trade-offs

- [The rules now build `jsonschema` through `weir-instance` for the
  browser] → The trial build passed for `wasm32-unknown-unknown`, and
  `rules:test` builds the module for size and holds it to the cases in
  bun. The module calls nothing of weir's check, so the build for size
  leaves it out.
- [The test's `match` of 22 variants and the rules' `match` both map an
  event to its act] → The test exists to hold the one to the other, and
  it is the only map that the compiler checks against the definition.
- [`Proposed::take` keeps a wildcard] → It reads only what the run wrote,
  named by the same constants, and the planning run's tests hold what it
  counts.
- [A test that spells a spec's name fails when a version renames that
  event] → That is the intent: the rename shows in the spec's delta, and
  each such test fails until the spec, the test and the store agree.

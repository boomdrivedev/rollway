# Design

## Context

See proposal.md, "Why". The code at the branch's base, and what the family does today:

- `crates/rules` is `rollway-rules`. `judge(&mut Standing, &Act)` takes an act whole or refuses it with a `Refusal` and changes nothing. `Act::from_event(name, args)` reads an event of version 1 as the log holds it. The `Standing` is the plan, its bolts, units and each repository's line, and the proposals, each list in the order of its ids. The crate builds for `wasm32-unknown-unknown` and takes no SQLite. `tests/properties.rs` holds a generator of act sequences over two repositories, whose ids, names and claims already have the forms that version 1's schema gives.
- `crates/rollway` is a binary with an empty `main` that depends on the rules.
- Version 1 of Rollway's store is defined in boomdrive-cloud at `workers/control-plane/stores/rollway/schema/v1/`: thirteen events and `shared.schema.json`. The cloud's bolt `the-cloud-publishes-each-schema-it-reads` holds it at `cfbfa269322cc94dfcd6714bc5ffa0cf0aff563a`, and the folder's tree is `4d04865a8d18fe63f2abf0e61c7bb9cd4afce503`. That bolt has not landed on main. `boomdrivedev/schemas`, the published copy, holds `LICENSE` alone. The cloud's design for the store says that Rollway pins the published copy once production has published version 1.
- No tool pins the published copy yet. millpond, headwater and timber each still keep `schema/` in their own repository. weir's generator writes the store's Rust from it, and `weir-schema`'s `check` holds the committed Rust to it, with no `weir` binary.
- headwater's `crates/headwater-store` is the newest store of a command line. `open.rs` names the store, finds the `host.toml` that names its drive, and opens it through `weir_resident::store::open` with its LiveStore schema and its `Spoken`. `drive_store.rs` holds it for one read or one write, waits for a held store and for a push, and reads its tables by query. millpond's `src/store/hold.rs` and `write.rs` do the same. weir-resident's feature `kit` gives a unit test a store in a scratch state folder on a paused clock.
- LiveStore's Rust materializer takes the event's arguments and a context whose `query` reads the state database inside the materialization. A materializer runs again when a sync rebases the copy, and its statements must be the same on the leader and the session.

## Goals / Non-Goals

**Goals:**

- Every host's copy of a drive's store holds the same plan, in the store's one order, whatever order each host made its acts in.
- The plan is judged in one place: Rollway's rules, at the act and again in the store's order. No materializer holds a rule of its own.
- A later change pins the published copy and changes no code but the schema's source.

**Non-Goals:**

- Rollway's commands, the drive that a command names, and how a refusal or a passed-over event is shown. `a-drive-plans-with-rollways-commands` gives the command line its acts, which call this store's write and read.
- The check of a member's signature against the Account's key log. The store keeps each event as written, and a reader that reads an act as a member's verifies it first.
- An intent's next elaboration. Its two events stay in the log and fill no table, until the change that gives Rollway its next elaboration adds `next_elaborations`. LiveStore builds the tables again from the log when a table is added (`tables-are-livestores-wherever-they-are-read@52e301df13e9`), so no event is lost.
- The page's and the cloud's tables of Rollway's store. The change that draws the sheet makes them in the same shapes, and its materializers judge with the rules' WebAssembly build.
- Rollway's releases, and the published copy's marks that a stable release writes by.

## Decisions

### 1. The store lives in the `rollway` crate

`crates/rollway` gains a library, `src/lib.rs`, beside its binary, so the commands and the tests reach the store. The library holds `events`, the generated Rust, and `store`, the opening, the tables and their materializers, the read of the standing, and the write of an act.

Not taken:
- A crate of its own, as headwater's `headwater-store`. headwater's store is a profile of its core's seam, which other profiles share. Rollway's store has one user, the command line, and a crate of its own would add a moon project with nothing to separate.
- The rules crate. It builds for `wasm32-unknown-unknown`, and the store takes LiveStore's SQLite.

### 2. The schema is a byte copy of the cloud's version 1 until production publishes it

`schema/v1/` holds the fourteen files of boomdrive-cloud's `workers/control-plane/stores/rollway/schema/v1/` at `cfbfa269322cc94dfcd6714bc5ffa0cf0aff563a`, byte for byte, so the folder's git tree is `4d04865a8d18fe63f2abf0e61c7bb9cd4afce503`. `crates/rollway/src/events/` is what `weir schema gen schema --rust crates/rollway/src/events` writes from it at the pinned weir. `lib.rs` declares the module `#[rustfmt::skip]`, and `treefmt.nix` leaves `schema/**` and `crates/rollway/src/events/**` out by name: the first is the cloud's bytes, and the second is weir's printer's (`each-tracked-file-has-a-formatter@7bd720a7a6c1`).

`crates/rollway/examples/schema-generated.rs` runs `examples/schema-generated/check.rs`, which calls `weir_schema::check` with `Form::Store` on `schema/` and `src/events/`. A new task, `rollway:schema-generated`, runs the example with `--locked`, in a target folder of its own, tagged `check-fast`. It builds the crate, so it is no part of `check-static`. A unit test takes the same file, and holds that the committed Rust is what weir writes and that a byte changed in a copy is named, as headwater's does. A second unit test reads each example of each event file with `Act::from_event`. The eleven events of the plan read as acts, and the elaboration's two read as no act. So the copy that Rollway builds from is the one that its rules read.

This departs from point 5 of `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@585de421af60`, that each tool pins the published copy by commit. The published copy holds no Rollway version yet, and the cloud's own design waits for production to publish before any tool pins it. The copy is the cloud's bytes, defined there first (`the-cloud-leads-each-stores-schema@a39b25c328db`), so the move to the pin replaces the folder and changes no other file. This change proposes the decision to Boom as `rollways-store-builds-from-a-copy-of-the-clouds-schema-until-production-publishes-it`.

Not taken:
- Pinning `boomdrivedev/schemas` now. No commit of it holds `stores/rollway/`.
- Pinning boomdrive-cloud by revision. It is private, and Rollway is open source.
- Waiting for production to publish. The plan's store would wait on the person's applies of another repository, and the byte copy is what the pin will hold.

### 3. The opening

`src/store/open.rs` follows headwater's `open.rs`:

- The store is `rollway`, so a drive's store is `rollway_<drive>`, in `stores/rollway_<drive>/` of Rollway's state folder (`a-store-of-a-drive-is-named-by-its-store-and-its-drive@6595f01b25ab`, `a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`). The state folder is `rollway/` under `$XDG_STATE_HOME`, else under `~/.local/state`.
- The accounts are flume's accounts folder, `flume/accounts/` under `$XDG_CONFIG_HOME`, else under `~/.config` (`a-hosts-attachment-lies-in-flumes-configuration-folder@202176447b49`). The store syncs through the first account, in the order of its folder's name, whose `host.toml` reads by `weir_attach::read_attachment` and names the drive. The drive `local`, and a drive that no account names, have no backend (`a-store-syncs-with-its-object-while-host-toml-names-its-drive@2edddd294d83`, `an-unattached-host-keeps-one-drive-of-its-own-named-local@e58deacd7e60`).
- `Spoken` gives the versions `[1]`, the generated `events::check`, and the makers `v1.BoltHeld` and `v1.BoltReleased`, each by `by`, as the cloud's definition lists them. So weir's commit refuses what the cloud's object would refuse (`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@178337a30175`, `an-event-that-names-its-maker-is-pushed-by-its-maker@2ad4f8c4d86b`, `a-refused-push-waits-on-its-copy-and-is-shown@9d364b2a05c5`). On an attached host, weir refuses a hold or a release, since its `by` names a member and the store syncs as the host. Rollway's hold of a bolt with no cloud is its own.

`each-tool-offers-only-schema-versions-the-cloud-speaks@eed559941302` holds a tool's stable release to its pinned copy's stable marks, through its gate. Rollway has no release and no pin, so `[1]` is written by hand. Version 1 is beta at most until production speaks it. The pin's change gives the gate its check of the marks, before any release of Rollway.

### 4. The tables, and the event that fills them

The tables are those of the narrative's section "Rollway's store", with three changes. A list's order is a column. `passed_over` is new. `next_elaborations` waits for its change (see "Non-Goals").

| Table | Key | The standing's columns | The event's columns |
|---|---|---|---|
| `bolts` | `bolt` | `repository`, `name`, `goal`, `state` (`open`, `closed`), `held`, `line` (its place in its repository's line from 0, null once closed) | `proposal` (whose yes made it), `branch` and `revision` (where its close landed) |
| `units` | `unit` | `repository`, `bolt` (null for a chore), `name`, `kind`, `words`, `points`, `state` (`queued`, `started`, `merged`, `dropped`) | `proposal` (whose yes made it, null for a unit added to an open bolt), `place` and `branch` (its start), `revision` (its landing) |
| `unit_claims` | `unit`, `position` | `claim`, `version` | |
| `unit_waits` | `unit`, `waits_for` | | |
| `proposals` | `proposal` | `repositories` (JSON), `state` (`waiting`, `approved`, `sent-back`, `dropped`) | `place`, `point`, `changes` (the last change its answer read), `notes`, `signature` |
| `proposal_reasons` | `proposal`, `position` | | `why`, `link` |
| `proposal_bolts` | `proposal`, `bolt` | `repository`, `name`, `goal`, `new` | |
| `proposal_units` | `proposal`, `unit` | `does`, `repository`, `bolt`, `name`, `kind`, `words`, `points` | |
| `proposal_claims` | `proposal`, `unit`, `position` | `claim`, `version` | |
| `proposal_waits` | `proposal`, `unit`, `waits_for` | | |
| `proposal_changes` | `proposal`, `number` | `change` (JSON, version 1's `change`) | `place`, `signature`, `at` |
| `passed_over` | `number` (the event's in the store's order) | | `event`, `rule`, `words` |

A claim is kept as Boom cites it, split at its last `@` into `claim` and `version`, and read back whole. A claim's `position` keeps the order that the event gave, since the rules compare claims as lists. A proposal's bolts and units are kept as it was made, and its changes by number: the rules work out each change from those.

One function reads the standing from the tables, through a query given as a function of SQL and its values. Each list is read in the order of its ids, each waits list sorted, each line by `line`, and each proposal's changes by number. So the standing that it reads is normalized as the rules leave theirs. The materializers call it with LiveStore's `ctx.query`, and the write and the read call it with the open store's query.

### 5. Each event is judged again in the store's order

Each of the eleven events of the plan has one materializer, which:

1. reads the standing from the tables, through `ctx.query`;
2. reads the act with `Act::from_event`, by the event's name and its arguments as the log holds them;
3. judges it with `judge`;
4. where the rules take it, gives the statements that bring each row of the standing's columns from the standing before to the standing after, by key: an upsert of the standing's columns of each row that is new or that differs, and a delete of each row that is gone. It then gives the event's columns, set on the rows that the event names: a proposal's `place`, `point` and reasons; a change's `place`, `signature` and `at`; an answer's `changes`, `notes` and `signature`, and the proposal on each bolt and unit that its yes makes; a start's `place` and `branch`; a merge's `revision`; and a close's `branch` and `revision`;
5. where the rules refuse it, or cannot read it, gives one row of `passed_over`: the event's number, its name, the rule, or `unreadable`, and the words. It gives no other statement.

A materializer never fails on a refusal. A materializer that failed would stop the copy, where a refused event is a fact of the order that every copy must agree on. An upsert sets only the standing's columns, so the event's columns of a row stay as earlier events set them. The statements come in a fixed order: tables in the order above, then rows by key. So the leader and the session give the same statements, and LiveStore's check of the materializer's hash holds. The materializers of `v1.ElaborationProposed` and `v1.ElaborationAnswered` give no statement.

So every copy holds the plan that the rules leave in the store's one order. An act that one host took at its head, and that the sync then put after another host's act that conflicts with it, is passed over on every copy alike. This change proposes the decision to Boom as `rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order`.

Not taken:
- Materializers that hold the plan's changes in SQL, such as setting `units.state` on a start. They would hold the rules a second time, and a rebase would take an act that the rules refuse in its new order.
- Folding the whole log through the rules at each read, as millpond lays its inbox. Every table of a work store is a LiveStore table made by a materializer (`tables-are-livestores-wherever-they-are-read@52e301df13e9`), and planning's objects each have their tables (`planning-objects-are-fixed-in-code@9289d5698b33`).
- A table that holds the standing as one JSON text. The page and other readers read bolts and units by their columns.

### 6. A write judges its act at the head, and holds the store only while it writes

`src/store/drive_store.rs` follows headwater's `DriveStore` and millpond's `hold.rs`, under `a-headwater-command-opens-its-store-only-to-read-or-write-it` and `a-millpond-command-opens-its-store-only-to-read-or-write-it`. Neither is accepted yet, so this change proposes the same for Rollway as `a-rollway-command-opens-its-store-only-to-read-or-write-it`:

- A write takes one generated `Event`. It opens the drive's store, reads the standing at the head of the host's copy, and judges the event's act. A refused act commits nothing and gives the `Refusal`, with its rule, its words and its offer. A taken act commits its one event through weir-resident's `commit`, whose materializer then writes its rows.
- A read opens the store, reads the standing and the rows of `passed_over`, and shuts it.
- An opening that finds the store held by another process tries again for up to 30 seconds, weir-bounded's `TRY_FOR`, then refuses, naming the store and that another process holds it (`no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit@a058456263de`).
- Where the store has a backend, a write waits for its events to reach the cloud, up to 30 seconds, before it shuts the store. An event that is not pushed by then stays on the host's copy, and the write answers as it would have.
- Both waits can be given shorter for a test, as headwater's `waiting(held_for, push_for)` gives them.

The write's verdict is the one at the head that it read. Where the sync then puts another host's act before it, the store passes the event over on every copy (decision 5), and the read lists it.

### 7. One generator of act sequences serves both property tests

`crates/rules/src/generate.rs`, behind the optional feature `generate`, which takes proptest, holds the generator that `tests/properties.rs` holds now. It gives sequences of events as the log holds them, `{ name, args }`, each made against the standing that the events before it leave, with every argument that version 1's schema requires: `at`, a `place` or a `signature` of a fixed armored form, a proposal's `point` and `reasons`, and a start's and a landing's `branch` and `revision`. The rules' properties read each event with `Act::from_event`, and keep their three properties. The build for `wasm32-unknown-unknown` takes no feature, so the module is not in it.

`crates/rollway/tests/properties.rs` takes `rollway-rules` with `generate` as a development dependency. For each generated sequence it opens a store in weir-resident's kit, and commits each event in turn, with no judge at the head, so the log holds refused acts as well. After each event, it holds the standing that the tables give equal to the standing that `judge` gives alone over the same events, passing over each refused one, and the rows of `passed_over` equal to the refused events (`a-rule-over-every-input-is-one-property-test@e907c4f925b9`). Each commit passes weir's check of the schema, so a generated event that version 1 does not take fails the test. The test runs 32 cases, since each case opens a store. One example test beside it shows a reader the property.

### 8. The tools and the tasks

- `Cargo.toml` takes weir's crates at weir's main, `8bbaccff2b3c6ca5a5a0a570ebd45794c8fc8e86`: `weir-resident`, with `kit` for the tests, `weir-attach`, `weir-instance`, `weir-bounded` and `weir-schema` for the check. It takes LiveStore's crates that the store names at the source and revision of weir's workspace at that revision, afterthought's `livestore-contrib` at `fc59ceea48433714d97ba23bd27273d40aac11a2` (`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision@ac0289e9480d`). It takes tokio and tokio-util at the versions that weir takes, and tempfile for the tests. Each entry has a comment that says what it is for.
- `devenv.nix` adds `pkgs.rustPlatform.bindgenHook`. LiveStore's crates turn on rusqlite's `session`, which runs bindgen in the build of `libsqlite3-sys`. millpond's shell takes the hook for the same reason (`tools-at-their-pinned-versions@274efe1244ff`).
- `crates/rollway/moon.yml`: each task's inputs add `/schema/**/*` (`a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`). `schema-generated` runs the check, `check-fast` alone, with `CARGO_TARGET_DIR` set to `target/schema-generated`. `test-files`, with no tag, `cache: false` and `runInCI: false`, runs `cargo test -p rollway` with the arguments after `--`, as `rules:test-files` does. It is no check.
- No task reads a Markdown file (`no-task-reads-markdown@a25dda6425d7`). Each comment in the code says its point or names a claim by its name (`a-code-comment-says-its-point-or-names-a-claim@78105795d12c`). The tests' host keys are each made in the test, and no credential is committed (`no-credential-in-the-repository@a349a974ad13`).

## Claims

This design rests on `rollway-the-familys-planning-tool@3a151fcc3bf6`, `rollway-is-the-familys-planning-tool-and-keeps-the-plan-alone@211f50dab630`, `plan@727acd0c298d`, `proposal@fdb25abae74b`, `boom-never-stores-a-plan-a-unit-or-a-bolt@77c464862348`, `planning-objects-are-fixed-in-code@9289d5698b33`, `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@bb88ee88c4a0`, `each-tool-keeps-its-own-store-for-each-drive@3a1d0bfaab23`, `every-tools-records-for-a-drive-are-its-livestore-store@97ca19913d11`, `the-shared-framework-is-livestore-and-effect@baea72a1dd2c`, `tables-are-livestores-wherever-they-are-read@52e301df13e9`, `a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`, `a-store-of-a-drive-is-named-by-its-store-and-its-drive@6595f01b25ab`, `a-store-syncs-only-through-boomdrive-cloud@d674153c0a7e`, `a-store-syncs-with-its-object-while-host-toml-names-its-drive@2edddd294d83`, `a-hosts-attachment-lies-in-flumes-configuration-folder@202176447b49`, `an-unattached-host-keeps-one-drive-of-its-own-named-local@e58deacd7e60`, `a-host-that-is-not-attached-serves-one-drive-named-local@6abac519532f`, `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision@ac0289e9480d`, `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@178337a30175`, `an-event-that-names-its-maker-is-pushed-by-its-maker@2ad4f8c4d86b`, `a-refused-push-waits-on-its-copy-and-is-shown@9d364b2a05c5`, `the-cloud-leads-each-stores-schema@a39b25c328db`, `each-stores-events-have-one-schema-and-one-generator@357351239810`, `a-stores-schema-holds-one-file-for-each-event-with-its-permission@75985c6e943b`, `a-stores-generated-event-is-checked-and-names-a-later-version-in-its-variant@87cc6f347063`, `a-released-schema-version-never-changes@063543dc9215`, `a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom@f90647c2bdc1`, `rollway-holds-an-intents-next-elaboration-for-a-members-yes@317348813fab`, `no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit@a058456263de`, `weir-residents-kit-makes-a-unit-test-the-easy-test@370ebe06a494`, `code-behaves-correctly-under-load@7802bfe8bd6c`, `a-rule-over-every-input-is-one-property-test@e907c4f925b9`, `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`, `each-part-is-a-moon-project@561ca40fb85c`, `one-task-per-check@1c550fb50c1d`, `tools-at-their-pinned-versions@274efe1244ff`, `each-tracked-file-has-a-formatter@7bd720a7a6c1`, `a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`, `no-task-reads-markdown@a25dda6425d7`, `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`, `no-credential-in-the-repository@a349a974ad13` and `names-use-the-domains-terms@343c9fac7fc5`.

It follows, as precedents that are proposed and not yet accepted, `rollways-rules-judge-each-act-against-the-plan-as-it-stands`, `a-members-act-in-rollways-store-is-signed-over-its-arguments`, `a-headwater-command-opens-its-store-only-to-read-or-write-it` and `a-millpond-command-opens-its-store-only-to-read-or-write-it`.

It departs from:
- `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@585de421af60`, point 5, as decision 2 says: a byte copy until production publishes.
- `each-tool-offers-only-schema-versions-the-cloud-speaks@eed559941302`, as decision 3 says: the spoken version is written by hand until the pin's change, before any release.
- `planning-objects-are-fixed-in-code@9289d5698b33` and the narrative's table `next_elaborations`: an intent's next elaboration gets its table with its change.
- The narrative's column "who answered" of `proposals`: an answer names no member, and its signature names the member by the Account's key log (`a-members-act-in-rollways-store-is-signed-over-its-arguments`).
- `a-bolts-hold-and-release-are-entries-with-no-signature@198a30c99a6e`, which says that the cloud's planning keeps a hold and a release. Rollway keeps the plan now, so they are events of Rollway's store, with the person's name and no signature, as the claim says.

This design proposes three claims to Boom, each binding rollway: the decisions `rollways-store-builds-from-a-copy-of-the-clouds-schema-until-production-publishes-it` (decision 2), `rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order` (decisions 4 and 5) and `a-rollway-command-opens-its-store-only-to-read-or-write-it` (decision 6).

## Risks / Trade-offs

- [The cloud changes version 1 before production speaks it] → Version 1 is beta until then, and a beta version can change (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published`). The pin's change replaces the copy, and `rollway:schema-generated` and the examples' test then fail on any difference, before a release.
- [Each event reads the whole standing] → A drive's plan holds hundreds of units, so a read is a few hundred rows. A copy that builds its tables again from the log reads it once for each event, and compaction keeps the log under 10,000 events (`compaction-moves-old-events-to-the-archive@508efcd1a23e`).
- [An act taken at the head is passed over after a rebase] → The write's verdict is the one that it read. The read lists the event in `passed_over`, with its rule, and the commands' change shows it. Every copy passes over the same event.
- [millpond, headwater and Rollway each hold a store for one command in their own code] → The three follow one form. Its home is weir-resident, in a change of weir's, which each tool then calls (`a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`).
- [The property test opens a store for each case] → It runs 32 cases on the kit's paused clock. The rules' own property test keeps its many cases.

## Migration Plan

No store of Rollway's holds an event yet, so nothing moves. Once this lands, a host's first write to a drive makes `stores/rollway_<drive>/`. The store syncs only once the cloud's bolt has landed and staging speaks Rollway's store. Until then, a write to an attached drive keeps its events on the host's copy, as a refused push waits (`a-refused-push-waits-on-its-copy-and-is-shown`). Rolling back is reverting the change. A host's store folder stays, and no other tool reads it.

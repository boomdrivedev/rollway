# Proposal

## Why

Rollway keeps the plan alone, in its own store for each drive, and Boom holds no proposal, bolt or unit (`rollway-is-the-familys-planning-tool-and-keeps-the-plan-alone@211f50dab630`, `boom-never-stores-a-plan-a-unit-or-a-bolt@77c464862348`). Rollway's rules now judge each act on a plan, but nothing keeps the plan that they judge. The cloud defines version 1 of Rollway's store, so the command line can now keep each drive's proposals, bolts, units and chores, with their order and waits, as events of `rollway_<drive>` on the host.

## What Changes

- The `rollway` crate gains a library beside its binary. It opens Rollway's store for a drive through weir-resident, as `rollway_<drive>` in `stores/rollway_<drive>/` of Rollway's state folder, with the cloud's backend only where an account's `host.toml` names the drive (`a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`, `a-store-syncs-with-its-object-while-host-toml-names-its-drive@2edddd294d83`).
- The store's events are version 1 of Rollway's schema as the cloud defines it. `schema/v1/` holds a byte copy of the cloud's folder. The Rust of the events is what weir's generator writes from it, and a new task, `rollway:schema-generated`, holds the Rust to the schema. Rollway pins the published copy in a change of its own, once production has published version 1.
- The store speaks version 1 alone, and names `by` as the maker of a bolt's hold and its release, as the cloud does. weir's commit refuses any other event.
- Rollway's rules judge each act at the head of the host's copy before its event is committed. A refused act commits nothing, and gives its rule, its words and its offer. A taken act commits one event.
- The store's tables hold the plan and its proposals, in the narrative's tables. Each event's materializer judges the event's act against the standing that the tables hold, in the store's order. It writes the rows of the standing that a taken act leaves. It writes an event that the rules refuse in that order to `passed_over`, and the plan's tables stay as they were. So every host's copy, whatever order its own acts were made in, holds the same plan.
- A command holds the store only while it reads or writes it. It waits up to 30 seconds for another process that holds it. Where the store has a backend, a write waits up to 30 seconds for its events to reach the cloud.
- The rules' generator of act sequences moves from their property tests into the crate, behind the feature `generate`. The store's property test runs the same sequences through a store, and holds the plan that its tables give to the plan that the rules alone give.
- `devenv.nix` gives the build of LiveStore's SQLite its bindgen hook. `treefmt.nix` leaves the schema's copy and the generated Rust out by name.

## Capabilities

### New Capabilities

- `drive-store`: Rollway's store for a drive: where it is kept and when it syncs, the schema and the versions it speaks, the judge of each act before its commit, the tables that hold the plan and its proposals in the store's order, the events passed over, and how long a command holds the store and waits for its push.

### Modified Capabilities

None. The rules judge as they do. Only their generator of acts for tests moves into the crate.

## Impact

- `crates/rollway`: a library, `src/lib.rs`, beside `src/main.rs`. `src/events/` holds the generated Rust. `src/store/` holds the opening, the tables and their materializers, the read of the standing, and the act and its hold. `examples/schema-generated.rs` is the check of the generated Rust. `tests/` holds the store's property test. `moon.yml` gains `schema-generated` and `test-files`, and each task's inputs take `/schema/**/*`.
- `schema/v1/`: fourteen files, the files of boomdrive-cloud's `workers/control-plane/stores/rollway/schema/v1/` at `cfbfa269322cc94dfcd6714bc5ffa0cf0aff563a`, byte for byte.
- `Cargo.toml`: weir's crates at weir's main, `8bbaccff2b3c6ca5a5a0a570ebd45794c8fc8e86`. LiveStore's crates at the source and revision that weir's workspace names. tokio, tokio-util and tempfile.
- `crates/rules`: `src/generate.rs` behind the optional feature `generate`, which takes proptest. `tests/properties.rs` takes its sequences from it. The rules' build for `wasm32-unknown-unknown` takes no feature, and stays as it is.
- `devenv.nix` and `treefmt.nix`.
- Out of scope: Rollway's commands and the drive that a command names (`a-drive-plans-with-rollways-commands`). The check of a member's signature. An intent's next elaboration, whose two events the store keeps in its log and writes to no table. The cloud's and the page's tables of Rollway's store.

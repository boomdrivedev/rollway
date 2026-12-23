## Why

A planning run plans from a brief that its launch gives, and nothing composes one: Rollway reads a brief, and a person must write it by hand to launch a run. A drive with no cloud so has no way to get work planned, and the cloud is about to need the same composition (`rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run@85f44d8e9adb`).

## What Changes

- A new crate, `rollway-brief`, is the one place that composes a planning run's brief. It takes what is due as JSON text, joins what one repository and one claim are given for, and gives the brief as JSON text or refuses with words that name the field. It does no I/O.
- Rollway's reader of a brief and its 22 cases move into the crate as they are.
- The crate builds as a WebAssembly module, whose `compose` and `read` take and give JSON text, held in bun to the same cases as the machine's build. The flake gives it as `rollway-brief-wasm`, for boomdrive-cloud to take. The one script that builds the module of Rollway's rules builds it, and takes the crate's name.
- A new command, `rollway ask <owner/name> <claim>...`, asks for work: it takes each named claim at its accepted version from `boom`, composes the brief, and asks flume to launch the kind `rollway/plan` with the brief as the launch's parameters. It works on a drive with no cloud.
- A planning run whose brief names no place takes its place's id from flume, `FLUME_PLACE_ID`, so its proposal names the run that made it.

## Capabilities

### New Capabilities

- `planning-briefs`: the planning brief's composition from what is due, its bound, and the WebAssembly module and flake package that give the composition and the reading to a JavaScript host.
- `planning-asks`: a member's ask at the command line for work in one repository, from the claims that they name to the planning run that flume launches.

### Modified Capabilities

- `planning-runs`: a planning command takes the run's place from flume where its brief names none.

## Impact

- **Code:** a new crate `crates/brief`, a moon project `brief`; `crates/rollway` loses `src/planning/brief.rs`, `tests/briefs.rs` and its cases, and gains `src/commands/ask.rs`; `crates/rules/build-wasm.sh` takes a crate's name.
- **Flake:** a new package, `rollway-brief-wasm`, for each of the three systems, beside `rollway-rules-wasm`, which stays as it is for its consumers.
- **Dependencies:** `rollway-brief` takes `weir-drive-id` at the revision that the workspace takes weir at. `Cargo.lock` holds it already, so no git hash moves.
- **Programs:** `rollway ask` runs `boom` and `flume` from `PATH`. The host's flume must hold the kind `rollway/plan` in a lock, as for any kind from a plugin.
- **boomdrive-cloud:** its unit `the-cloud-runs-rollways-brief-crate` builds on the module's exports and on the shape of their answers.

# Verify: rollway-takes-the-familys-weir

The work on `change/rollway-takes-the-familys-weir` at b0b2a6b, against `bolt/rollway-plans-a-drive-with-no-cloud` at d34263ef: 15 commits.

## The checks

`sluice exec bolt/rollway-plans-a-drive-with-no-cloud`, run once on b0b2a6b with no command after it, exited 0: `passed: 12 tasks`, its results recorded under their keys for b0b2a6b.

| project | tasks |
|---|---|
| `rollway` | `format`, `lint`, `typecheck` |
| `rules` | `format`, `lint`, `typecheck` |
| `plugin` | `format`, `lint`, `typecheck` |
| `nix` | `lint`, `typecheck` ("every case holds") |
| `root` | `format` (274 files, 0 changed) |

## OpenSpec

- `openspec instructions apply --change rollway-takes-the-familys-weir --json`: `state` is `all_done`, and all 14 tasks, 1.1 to 7.2, are `done: true`.
- `openspec validate rollway-takes-the-familys-weir --strict`: "Change 'rollway-takes-the-familys-weir' is valid".

## The specs against the work

### drive-store

| requirement | scenario | where the work holds it |
|---|---|---|
| Each drive's plan is Rollway's store for the drive | The local drive's store | `store::drive_store::tests::the_local_drives_store`: the store lies in `stores/rollway_local/` of the data folder and in no folder of the state folder |
| | The state folder | `store::open::tests::the_state_folder`, an empty `XDG_STATE_HOME` passed over |
| | The data folder | `store::open::data_folder` and `store::open::tests::the_data_folder`, an empty `XDG_DATA_HOME` passed over |
| The store syncs while an account's host.toml names its drive | No account names the drive | `store::open::tests::no_account_names_the_drive`: no backend, and the new store in the data folder |
| | Two accounts name the drive | `store::open::tests::two_accounts_name_the_drive`: each lists `rollway`, and the store syncs through `a`'s |
| | A drive whose stores leave out rollway | `store::open::tests::a_drive_whose_stores_leave_out_rollway`: `["timber"]` and `[]` give no backend |
| | The drive local takes the same rule | `store::open::tests::the_drive_local_takes_the_same_rule`; `Accounts::naming` has no case of its own for `local` and asks `Attachment::syncs(STORE, drive)` |
| A write waits for its events to reach the cloud | A write while the cloud does not answer | `store::drive_store::tests::a_write_while_the_cloud_does_not_answer`, with `rollway` among the drive's stores |
| A drive's store opens in the folder that holds it | A synced drive's new store | the same test: `stores/rollway_d1/` lies in the state folder, and the data folder holds none |
| | A store that the state folder holds | `store::drive_store::tests::a_store_that_the_state_folder_holds`: the plan comes from the state folder's store, and the data folder holds none |
| The store's tables name the build that filled them | The build that an opening gives | `store::open::build()` gives `Build::new(env!("ROLLWAY_REVISION"), env!("ROLLWAY_BUILD"))`; `store::open::tests::the_build_that_an_opening_gives` |
| | Tables that another build filled | `store::drive_store::tests::tables_that_another_build_filled`; `materialize::schema()` gives weir the `SchemaBuilder` unbuilt, so that weir adds the table `build` |

`DriveStore` takes both folders, and where one is unknown it refuses, naming the folder and its `XDG_*_HOME`. `tests/binary.rs` sets `XDG_DATA_HOME` in its scratch folder.

### member-answers

| requirement | scenario | where the work holds it |
|---|---|---|
| Rollway checks the signature before it writes the answer | A signature with no user-presence flag | snapshot `rollway__sign__tests__a-signature-with-no-user-presence-flag.snap`, unchanged: weir-sign's words |
| | A plain key's signature | `sign::verify` runs `sign::check_key_type` first, which takes only `Touch::Yes`, and then refuses a `Touch::No` from weir-sign's `verify`; snapshot `rollway__sign__tests__a-key-of-type-ssh-ed25519.snap`, unchanged |
| | Each kind of refusal of a signature | `sign::tests::each_case_answers_as_its_snapshot`; no file under `crates/rollway/src/snapshots/` changed against the bolt |

`commands::answer` refuses a plain key through `sign::check_key_type` before the signing program runs.

### What the change leaves as it was

Against the bolt, the diff changes no file under `crates/rollway/src/events/`, `crates/rollway/schema/`, `crates/rollway/src/snapshots/`, `plugins/` or `crates/rules/`, as design decision 7, task 6.2 and the proposal's Impact say. `Cargo.toml` names 2ff550ef for each of the seven weir crates. `Cargo.lock` builds every weir crate at 2ff550ef and LiveStore at fc59ceea. `nix:typecheck` holds `nix/packages/git-crates.nix` to the lock.

Every commit of the work names the claims that it relies on, as its task says.

## Outcome

The checks pass, every task is done, the change validates strict, and the work meets every requirement and scenario of its specs. The change goes to `openspec archive rollway-takes-the-familys-weir --yes`.

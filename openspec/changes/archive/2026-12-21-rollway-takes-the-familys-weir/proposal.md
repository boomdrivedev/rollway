## Why

Rollway takes every weir crate at 86909aa4, a revision of weir's main that predates the claims weir has built since: the store's two folders, the build table on each store, a drive's list of stores in `host.toml`, a plain key's signature, and `weir-drive-id`. Rollway's planning brief checks a drive's id through `weir-drive-id` (`rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run`), so Rollway needs a revision that holds it, and one build holds one copy of each LiveStore crate only at weir's own pin (`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`).

## What Changes

- Every weir crate that Rollway takes moves from 86909aa4 to weir's main at 2ff550efc6d0582cc4f3f97157f6a1ed9b80500d, the newest revision, and the first that holds `weir-drive-id`, in one `Cargo.lock`. LiveStore's crates stay at afterthought's livestore-contrib fc59ceea, which weir's workspace names at that revision. The lock gains `weir-drive-id` and `weir-branch`, which weir's crates take.
- `nix/packages/git-crates.nix` moves each weir entry to the new revision and its tree's hash, and gains entries for `weir-drive-id` and `weir-branch`, in the same commit as the lock.
- The store's opening gives weir Rollway's data folder, `$XDG_DATA_HOME/rollway`, else `~/.local/share/rollway`, beside its state folder, and Rollway's build, the words that `rollway --version` prints. weir opens a store where it lies, makes a new store with no backend in the data folder, and adds the build table to the store's schema. **BREAKING** for a host's folders: a drive's new store with no backend is made under the data folder. A store already in the state folder opens there.
- Rollway's store syncs only where an account's `host.toml` names the drive and lists `rollway` among the drive's stores, by weir-attach's answer. The drive `local` takes that rule as every drive does. Rollway names the drive `local` itself, since weir no longer does.
- weir-sign now takes a plain `ssh-ed25519` key, and its check answers whether a touch signed the act. Rollway keeps refusing a plain key before the signing program runs, and refuses a signature that no touch made, at an answer and on a proposal's sheet.
- The store's generated events stay what weir's generator writes from `schema/v1/`, at the new revision.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store`: the store lies in Rollway's data folder or its state folder, syncs only where a drive's stores in `host.toml` list `rollway`, gives `local` no rule of its own, and its tables name the build that filled them.
- `member-answers`: Rollway's check of an answer's signature refuses one that no touch made, now that weir-sign verifies a plain key's.

## Impact

- `Cargo.toml`, `Cargo.lock` and `nix/packages/git-crates.nix`: weir's revision and the flake's hashes.
- `crates/rollway/src/store/`: the opening (`open.rs`), the store's schema (`materialize.rs`), the store as a command holds it (`drive_store.rs`), and the tests of the tables and of the store's property (`tables.rs`, `tests/properties.rs`).
- `crates/rollway/src/sign.rs`, `crates/rollway/src/commands/answer.rs` and `crates/rollway/src/sheet.rs`: the touch that a signature needs.
- `crates/rollway/src/drive.rs`: the drive `local`, named by Rollway.
- `crates/rollway/src/events/`: what weir's generator writes, held by `rollway:schema-generated`.
- `plugins/boomdrive`: `weir-kinds` at the new revision.
- No change to `crates/rules`, to Rollway's commands' words, or to the drive that a command reaches.

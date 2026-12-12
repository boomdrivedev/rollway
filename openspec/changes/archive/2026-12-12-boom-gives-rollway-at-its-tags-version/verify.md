# Verify: boom-gives-rollway-at-its-tags-version

Verified on `change/boom-gives-rollway-at-its-tags-version` at `16be97f`, against `bolt/rollway-is-released-by-timbers-publish` at `d34263e`, 2026-12-12. The work holds. The change is ready to archive.

## The checks

The checks ran once, through sluice, with no command: `sluice exec bolt/rollway-is-released-by-timbers-publish`. sluice ran "the checks the worktree's own changes affect since d34263e on bolt/rollway-is-released-by-timbers-publish", the tasks tagged `check-static` that `.config/sluice.toml` requires. All 12 tasks passed, 9 of them replayed from the cache: `passed: 12 tasks (9 replayed)`, and sluice recorded 3 results under their keys for `16be97f`.

| Task | Outcome |
|---|---|
| `nix:lint` (statix) | pass |
| `nix:typecheck` | pass: `nix: typecheck: every case holds` |
| `root:format` (treefmt) | pass: 274 files, 0 changed |
| `rollway:format`, `rollway:lint`, `rollway:typecheck` | pass (replayed) |
| `rules:format`, `rules:lint`, `rules:typecheck` | pass (replayed) |
| `plugin:format`, `plugin:lint`, `plugin:typecheck` | pass (replayed) |

moon warned that it had no internet connection and skipped the dependency install. No task failed because of it.

`nix:test` is tagged `check-fast` alone, so this run did not hold it, and this stage ran no other check. The scenarios that name `nix:test` were checked by reading its cases against the code below. The apply stage ticked each task on `devenv shell -- moon run nix:test` passing.

## OpenSpec

- `openspec instructions apply --change boom-gives-rollway-at-its-tags-version --json`: `state: all_done`, 4 of 4 tasks done: 1.1, 1.2, 2.1 and 2.2.
- `openspec validate boom-gives-rollway-at-its-tags-version --strict`: `Change 'boom-gives-rollway-at-its-tags-version' is valid`.

## The tasks against the work

| Task | Holds |
|---|---|
| 1.1 `outputsAt` | yes: `nix/tests/lib.nix` builds `outputs` and `self` through `at attrs`, where `self` is the outputs, the tree by its path and `attrs`; `outputs` is `at { }`, and `outputsAt` gives `(at attrs).outputs`. Its opening comment names both. |
| 1.2 The revision | yes: `flake.nix` computes `revision = self.rev or self.dirtyRev or "unknown"` once in its `let`, beside `systems`, and hands it to `nix/packages/rollway.nix`, which gives it as `passthru.revision` and keeps `env.ROLLWAY_REVISION`. `nix/tests/packages.nix` holds "The package carries the flake's revision" through `outputsAt { rev = ...; }` (40 hex digits) and `outputsAt { dirtyRev = ...; }` (40 hex digits and `-dirty`), and "A tree that git does not hold" through `outputs`. |
| 2.1 No version | yes: `flake.nix` no longer reads `Cargo.toml`, and the package takes `name = "rollway"` in place of `pname` and `version`. "No package names a version" replaces "The package's version is the tree's" and reads every package of every system by its name from `outputs.packages`. No file of `flake.nix` or `nix/` reads `Cargo.toml`. The opening comments of `flake.nix`, `nix/packages/rollway.nix`, `nix/tests/lib.nix` and `nix/tests/packages.nix` cite `no-file-of-a-tree-carries-a-version` and `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree` (and `rollway-is-released-as-millpond-is` where they name what the flake gives), name neither `a-build-takes-its-version-from-its-tree` nor `main-names-version-0-0-0`, name no release workflow, `set-version.sh` or release commit, and name boom's change `booms-flake-gives-boom-and-its-plugin-at-one-revision` as the boom file they follow. |
| 2.2 The test task's inputs | yes: `nix/moon.yml`'s `test` task holds no `/Cargo.toml`, and its comment says its cases read the flake, its lock and `Cargo.lock`, and no version. `lint` and `typecheck` keep `/Cargo.toml` among their inputs. |

## Requirements and scenarios

### release-version

| Scenario | Proof | Holds |
|---|---|---|
| Every system's package | `nix/tests/typecheck.nix` "Every system's packages": the systems given are the three alone, and each system's `rollway` and `default` evaluate to a derivation | yes: `nix:typecheck` passed in the run above |
| The default is rollway | `nix/tests/packages.nix` "The default is rollway"; `flake.nix` gives `default = rollway` for each system | yes, by reading |
| The flake's revision | "The package carries the flake's revision": for each system, `rollway.revision` and `rollway.ROLLWAY_REVISION` are the `rev` given, then the `dirtyRev` given | yes, by reading. nixpkgs' `mkDerivation` (the flake's locked nixpkgs, `pkgs/stdenv/generic/make-derivation.nix`) calls `derivation (derivationArg // checkedEnv)`, so `env.ROLLWAY_REVISION` is the derivation's attribute `ROLLWAY_REVISION`, which the case reads, and the build's variable |
| A tree that git does not hold | "A tree that git does not hold": with `outputs`, whose `self` carries neither `rev` nor `dirtyRev`, each system's `rollway` gives `unknown` as both | yes, by reading |
| No version | "No package names a version": `!package ? version` for every package of every system | yes, by reading. nixpkgs' `buildRustPackage` reads `version` only for `fetchCargoVendor`, which a package with `cargoLock` does not call, and `mkDerivation` adds no `version` to a package given a `name` alone |

The REMOVED requirement "The flake gives rollway at the tree's version" names a requirement that `openspec/specs/release-version/spec.md` holds, and its two scenarios, "Every system's package" and "The tree's version", go with it. The ADDED requirement "The flake gives rollway at its revision" carries "Every system's package" again.

## What stays

- The Purpose of `openspec/specs/release-version/spec.md` still says that the flake gives `rollway` at the tree's version. No delta carries a Purpose, and the design names this: the open change `rollway-is-versioned-by-timbers-publish` makes more of the same Purpose false, so the two are one rewrite.
- No crate, binary, workflow or root file changed, as the proposal says.

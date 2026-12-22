# Proposal

## Why

The page and the cloud run Rollway's rules built for the browser
(`rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci`), as a
wasm-bindgen module whose `judge` speaks JSON text
(`rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun`).
Today only `rules:test` builds that module, into the target directory,
and in release, which is built for speed. No package gives it, so the
cloud has no build of the module at the revision of Rollway that it
pins. boom gives its judge as the package `boom-judge-wasm`, built for
size by the script that its test builds it with, and the cloud builds it
from its input `boom`
(`booms-flake-gives-booms-webassembly-judge-as-a-package`,
`booms-webassembly-judge-is-built-for-size`). Rollway gives its rules
the same way.

## What Changes

- `Cargo.toml` gives the profile `wasm`, boom's: the release profile
  optimised for size, with link-time optimisation in one codegen unit
  and its debug data stripped. The command line's release profile stays
  built for speed.
- `crates/rules/build-wasm.sh` builds the module with the profile
  `wasm`, and runs wasm-opt for size over the module that wasm-bindgen
  writes, stripping its debug data, its producers and its target
  features. It stays the module's one recipe.
- `devenv.nix` gives the shell binaryen of the flake's nixpkgs, as
  `flake.lock` locks it, and asserts its release, so `rules:test` and
  the flake's package run one wasm-opt.
- `flake.nix` gives `rollway-rules-wasm` for each of the three systems:
  the module and its bindings for a JavaScript host, built from the
  flake's tree by `crates/rules/build-wasm.sh`, at the revision that
  `rollway` carries, and naming no version
  (`nix/packages/rollway-rules-wasm.nix`).
- `nix:typecheck` evaluates the package for each system. `nix:test`
  holds it to the crate's script, to `rollway`'s revision, to the
  wasm-bindgen that `Cargo.lock` locks and to the shell's binaryen.
- The module's test in bun holds the module to no custom section.
- `README.md` says that the flake gives the module beside `rollway` and
  its plugin, from one revision, for the cloud.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `browser-rules`: the flake gives the module as `rollway-rules-wasm`,
  built by the module's one script at `rollway`'s revision; the module
  is built for size; and the module that bun holds to the cases is that
  build.

## Out of scope

- The cloud's side. boomdrive-cloud's `devenv.yaml` takes `rollway` as
  an input at a revision, as it takes `boom`, and its shell gives the
  package's module to the page, which loads it. That is boomdrive-cloud's
  work, in its own repository.
- A host module or a release asset for the module. The cloud builds it
  from the flake at its pin of Rollway.

## Impact

- New: `nix/packages/rollway-rules-wasm.nix`.
- `Cargo.toml`: the profile `wasm`.
- `crates/rules/build-wasm.sh`, `crates/rules/test-wasm.sh` and
  `crates/rules/tests/wasm/cases.test.mjs`: the build for size, and the
  test of its sections.
- `devenv.nix`: binaryen.
- `flake.nix`: the package `rollway-rules-wasm`.
- `nix/tests/lib.nix` and `nix/tests/packages.nix`: the package among
  those each system gives, and its cases.
- `README.md`.

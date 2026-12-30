# Proposal

## Why

The page and the cloud run Rollway's rules and its brief as WebAssembly, and a version carries neither. Whoever runs a module builds it from Rollway's flake, a second time and with a second set of tools, so the bytes that judge a plan there are not the bytes that the tests held to the cases. The accepted rules say that a file is built once, by the merge checks, and taken everywhere by its digest.

## What Changes

- Each version carries two more files, `rollway-rules-wasm.tar.gz` and `rollway-brief-wasm.tar.gz`: each module with its bindings for a JavaScript host. The version's GitHub release holds them beside the program's three archives.
- A merge into `main` or a bolt builds the two on GitHub's machine, with the one script, holds each to the cases that the machine's build answers, and packs the module that passed.
- One pin for each tool of the recipe, for a computer and for GitHub's machine alike: bun and the wasm-bindgen command in `.prototools`, and binaryen, whose `wasm-opt` shrinks the module, in a lockfile of its own. The recipe refuses any other version.
- **BREAKING** The flake gives `rollway-rules-wasm` and `rollway-brief-wasm` no longer. Whoever takes a module from the flake takes the version's file, by its hash, when it moves its pin of Rollway past this change. A pin of an earlier revision keeps working.

## Capabilities

### New Capabilities

- `module-archives`: the files by which a version carries Rollway's WebAssembly modules: what each holds, how it is built, tested and packed, with which tools, and where.

### Modified Capabilities

- `versioning`: the component has five outputs, the GitHub release holds five, and a publish takes the two new ones on the pool's verdict too.
- `browser-rules`: the flake's package of the rules' module goes, with its revision and its tools.
- `planning-briefs`: the flake's package of the brief's module goes.

## The rules that this work keeps

- `a-tools-webassembly-module-has-one-recipe-built-for-size@194fc902d1e9`: `crates/rules/build-wasm.sh` stays the one recipe, the merge checks build with it, bun holds that module to the cases, and the checks hold the versions of wasm-bindgen and wasm-opt. The devenv shell and the pool read one pin of binaryen.
- `each-file-is-built-once-and-taken-everywhere-by-its-digest@97508fb9185e`: the file that is packed is the module that bun tested, no later step builds it again, and no file or build names a version.
- `rollway-is-released-as-millpond-is@456ed6e73808`: timber publishes the files with the landing's version, by the workflow that stands. Nothing here tags or releases.
- `a-version-holds-every-file-built-for-its-own-merge@223cfd3ff807`: `main` and each bolt require both new tasks.
- `nix-users-take-each-tool-from-the-boomdrive-flake@1153c086203e`: a WebAssembly module is a file of the version, and the flake compiles none.
- `a-github-hosted-job-gets-nix-only-from-a-setup-its-policy-names@bfd2b9fe70dd`: the pool keeps `setup = "proto"`.
- `tools-at-their-pinned-versions@274efe1244ff`: each tool has one pin, and the recipe refuses another release before it builds.
- `a-plugin-ships-only-its-own-program-and-a-repository-pins-each-other-tool@2ce20c92da9b`: a program is pinned in `.prototools`, and a package in its package manager's lockfile.

One accepted text says otherwise. Point 9 of `rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run@85f44d8e9adb` has Rollway's flake give the brief's module. The later `nix-users-take-each-tool-from-the-boomdrive-flake@1153c086203e` names both of Rollway's modules as files of a version, so this change follows it. The decision itself, one crate for every brief, stands.

## Impact

- `crates/rules` and `crates/brief`: the scripts, a new task each, and a test of the scripts. No Rust changes.
- `.prototools`, `devenv.nix`, `.config/timber.toml`, `.config/sluice.toml`, `flake.nix` and `nix/`.
- `README.md` and `CLAUDE.md`.
- proto compiles the wasm-bindgen command once on each computer, and at each run of the pool, on its three machines.
- Not in this change: the flake's package `rollway`, which the flake still compiles, and the taking of the two files by the page and the cloud, which is work of their own repository.

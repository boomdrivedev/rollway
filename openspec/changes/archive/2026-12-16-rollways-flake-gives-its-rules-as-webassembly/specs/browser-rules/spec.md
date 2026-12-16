## ADDED Requirements

### Requirement: The flake gives the rules as WebAssembly

The flake SHALL give `rollway-rules-wasm` for `aarch64-darwin`, `aarch64-linux` and `x86_64-linux`: the rules' WebAssembly module and its bindings for a JavaScript host, built from the tree that the flake is evaluated at by `crates/rules/build-wasm.sh`, the one script that the module's test builds the module with. The package SHALL give no version.

#### Scenario: Every system's module

- **WHEN** `nix:typecheck` evaluates the flake against no store
- **THEN** each of the three systems gives `rollway-rules-wasm` as a derivation that evaluates

#### Scenario: The module's one script

- **WHEN** `nix:test` evaluates the flake against no store
- **THEN** each system's `rollway-rules-wasm` builds the module by running `crates/rules/build-wasm.sh`

### Requirement: The module is at rollway's revision

Each system's `rollway-rules-wasm` SHALL give, as its `revision`, the `revision` that its system's `rollway` gives: the commit that the flake is evaluated at, the dirty revision of a tree with changes, or `unknown` for a tree that git does not hold.

#### Scenario: A commit

- **WHEN** `nix:test` evaluates the flake with a source whose `rev` is a commit
- **THEN** each system's `rollway-rules-wasm` gives that commit as its `revision`, the commit that `rollway` gives

#### Scenario: A tree with changes

- **WHEN** `nix:test` evaluates the flake with a source whose `dirtyRev` is a commit with `-dirty` after it
- **THEN** each system's `rollway-rules-wasm` gives that dirty revision as its `revision`, the dirty revision that `rollway` gives

#### Scenario: A tree that git does not hold

- **WHEN** `nix:test` evaluates the flake with a source that carries neither `rev` nor `dirtyRev`
- **THEN** each system's `rollway-rules-wasm` gives `unknown` as its `revision`, as `rollway` does

### Requirement: The module's package builds with the shell's wasm-bindgen and wasm-opt

`rollway-rules-wasm` SHALL build with the wasm-bindgen CLI at the version that `Cargo.lock` locks for the crate wasm-bindgen, and with the wasm-opt of the binaryen release that the devenv shell asserts. So `rules:test` and the flake's package build the module with one wasm-bindgen and one wasm-opt.

#### Scenario: Cargo.lock's wasm-bindgen

- **WHEN** `nix:test` evaluates the flake against no store
- **THEN** each system's `rollway-rules-wasm` builds with the wasm-bindgen CLI whose version is the one that `Cargo.lock` locks for wasm-bindgen

#### Scenario: The shell's wasm-opt

- **WHEN** `nix:test` evaluates the flake against no store
- **THEN** each system's `rollway-rules-wasm` builds with the binaryen whose release `devenv.nix` asserts

### Requirement: The module is built for size

`crates/rules/build-wasm.sh` SHALL build the module optimised for size and with no debug data, and SHALL run wasm-opt for size over the module that wasm-bindgen writes. The module SHALL hold no custom section: no debug data, no names, no producers and no target features. The command line's build SHALL stay optimised for speed.

#### Scenario: No custom section

- **WHEN** `rules:test` builds the module with `crates/rules/build-wasm.sh` and bun reads the module's bytes
- **THEN** the module holds no custom section

#### Scenario: A module that holds a custom section

- **WHEN** `rules:test` reads, in bun, a module that holds one custom section named `name`
- **THEN** the reader of custom sections finds that section, so a module that holds one fails the test

## MODIFIED Requirements

### Requirement: The module answers each case as the machine's build does

Each case of the rules' table of cases SHALL be judged by the machine's build, whose answer its snapshot holds, and by the WebAssembly module, built for size by `crates/rules/build-wasm.sh` as the flake's `rollway-rules-wasm` builds it, whose answer SHALL equal the snapshot's.

#### Scenario: Each case in both builds

- **WHEN** the module that `crates/rules/build-wasm.sh` builds for size judges each case of the table in bun
- **THEN** each answer equals the answer that the case's snapshot holds

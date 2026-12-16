# Design

## Context

See proposal.md for why. Today:

- `crates/rules/build-wasm.sh` is the module's one recipe. It runs
  `cargo build --release --locked -p rollway-rules --target
  wasm32-unknown-unknown`, then `wasm-bindgen --target web` over
  `rollway_rules.wasm` into the folder that its one argument names.
  `crates/rules/test-wasm.sh` builds with it into `wasm/rollway-rules`
  of the target directory, and bun holds that module to the table of
  cases (`crates/rules/tests/wasm/cases.test.mjs`).
- `crates/rules/Cargo.toml` pins the crate wasm-bindgen `=0.2.127`.
  `devenv.nix` gives the shell `pkgs.wasm-bindgen-cli_0_2_127`, `bun`
  and `jq`, and no binaryen. The workspace's `Cargo.toml` names no
  profile.
- `flake.nix` gives `rollway`, `default` and `rollway-claude-plugin`
  for three systems. It binds `revision` once and hands it to
  `rollway`, which carries it as `passthru.revision`. The plugin gives
  `rollway`'s. Its opening comment says that it gives no module and no
  WebAssembly.
- `nix/tests/lib.nix` lists the packages that `nix:typecheck`
  evaluates. `nix/tests/packages.nix` holds the packages to no version,
  `rollway`'s revision and the plugin's.
- The flake's nixpkgs, as `flake.lock` locks it (`a349d4b3`), gives
  `wasm-bindgen-cli_0_2_127` and binaryen release `133`, the release
  that boom's shell asserts.

The family's form, which this change takes: boom's
`nix/packages/boom-judge-wasm.nix`, `crates/judge/build-wasm.sh`, its
profile `wasm` in `Cargo.toml`, its binaryen in `devenv.nix`, its cases
in `nix/tests/packages.nix` and its test of custom sections in
`crates/judge/tests/wasm/examples.test.mjs`, at boomdrivedev/boom main
`82fa703d`. timber takes the same form for its verify
(`timbers-webassembly-verify-is-built-by-one-script-and-held-to-the-example-exports`).
boom owns the form, and Rollway cites boom's claims for it.

The claims that bind this change:

- `rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun@b8f4430da74a`
- `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@7616574a9089`
- `booms-flake-gives-booms-webassembly-judge-as-a-package@8eb34909ceed`
  and `booms-webassembly-judge-is-built-for-size@ee6884934f89`, the
  family's form of a tool's module
- `timbers-webassembly-verify-is-built-by-one-script-and-held-to-the-example-exports@4e8452daf801`
- `rollway-is-released-as-millpond-is@0196bde8ebd9`
- `no-file-of-a-tree-carries-a-version@18dd08b92756`
- `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`
- `a-tools-flake-takes-each-git-dependency-from-its-lock@39cf83003b1d`
- `tools-at-their-pinned-versions@274efe1244ff`
- `a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`
- `each-tracked-file-has-a-formatter@7bd720a7a6c1`,
  `one-task-per-check@1c550fb50c1d` and
  `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`

The decision that this design makes is proposed to Boom as
`rollways-flake-gives-its-rules-as-webassembly-built-for-size`. It
binds rollway and boomdrive-cloud, as
`rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun`
does, since the cloud builds the package from its pin of Rollway.

## Goals / Non-Goals

**Goals:**

- The cloud builds the module that `rules:test` holds to the cases, at
  the revision of Rollway that it pins, from Rollway's flake.
- One script builds the module for the test and for the flake.
- The page loads a module built for size.

**Non-Goals:**

- The cloud's input `rollway` and the page's load of the module. That
  is boomdrive-cloud's change.
- A build of the package in a gate. The gate's sandbox has no network
  and no nix daemon, so `nix:typecheck` evaluates the package and
  builds nothing, as it does for `rollway`.
- A check that the module stays under a size. boom's claim names no
  bound, and a bound would fail on each new rule.

## Decisions

### 1. The profile `wasm`, boom's

The workspace's `Cargo.toml` gives `[profile.wasm]`, boom's at
`82fa703d`, with boom's comment for Rollway's rules:

```toml
[profile.wasm]
inherits = "release"
opt-level = "z"
lto = true
codegen-units = 1
debug = false
strip = "debuginfo"
```

It strips the debug data and keeps the symbols, so the module keeps its
section `target_features`, which wasm-opt reads. The command line's
release profile stays built for speed.

- Not taken: `opt-level = "s"`. boom measured a module 15% larger, with
  the same speed (`booms-webassembly-judge-is-built-for-size`).
- Not taken: the release profile built for size. The command line would
  be slower.
- Not taken: `strip = "symbols"`. The module loses `target_features`,
  and wasm-opt refuses its bulk memory operations.

### 2. The script builds for size

`crates/rules/build-wasm.sh` keeps its argument and its output folder,
and:

1. runs `cargo build --profile wasm --locked -p rollway-rules --target
   wasm32-unknown-unknown`;
2. runs `wasm-bindgen --target web --out-dir "$out"` over
   `$target/wasm32-unknown-unknown/wasm/rollway_rules.wasm`;
3. runs `wasm-opt -Oz --strip-debug --strip-producers
   --strip-target-features "$out/rollway_rules_bg.wasm" -o
   "$out/rollway_rules_bg.wasm"`.

Its opening comment says that the module's test and the flake's
`rollway-rules-wasm` both build with it, so the module that the cloud
runs is the one that the test holds to the cases. The comments of
`crates/rules/test-wasm.sh`, of `cases.test.mjs` and of `rules:test` in
`crates/rules/moon.yml` say "built for size" where they say "built in
release".

- Not taken: wasm-pack. It is one more tool to pin, and it fetches its
  own wasm-opt.
- Not taken: wasm-opt in the flake's package alone. The test would hold
  another module than the one that the cloud runs.

### 3. binaryen in the shell, from the flake's nixpkgs

`devenv.nix` takes binaryen of the flake's nixpkgs, as boom's does:

```nix
flakePkgs =
  (import ./nix/inputs.nix { }).inputs.nixpkgs.legacyPackages.${pkgs.stdenv.hostPlatform.system};
binaryen =
  assert flakePkgs.binaryen.version == "133";
  flakePkgs.binaryen;
```

It puts `binaryen` on the shell's packages beside the wasm-bindgen CLI,
with a comment that names `crates/rules/build-wasm.sh` and
`tools-at-their-pinned-versions`. The assertion stops the shell when a
move of `flake.lock` changes binaryen's release, until `devenv.nix`
names the new release.

`rules:test` takes `/flake.lock` among its inputs, since the module's
test runs the wasm-opt that `flake.lock` locks
(`a-test-tasks-key-changes-only-with-what-its-tests-read`). This
departs from boom's `judge:test`, whose key leaves `flake.lock` out.
Its lint and its type check run no wasm-opt, and keep their inputs.

- Not taken: binaryen of devenv's own nixpkgs. The shell's wasm-opt and
  the package's would be two builds, of two releases after a move.

### 4. The package `rollway-rules-wasm`

`nix/packages/rollway-rules-wasm.nix` is boom's
`nix/packages/boom-judge-wasm.nix` at `82fa703d`, for Rollway, its
opening comment naming that file and what differs:

- `stdenv.mkDerivation` with `name = "rollway-rules-wasm"` and no
  version.
- `cargoDeps = platform.importCargoLock`, with `lockFile` and each git
  crate's hash from `nix/packages/git-crates.nix`, as `rollway`'s
  `cargoLock` takes them. cargo resolves the whole workspace, so the
  whole lock is vendored, and it builds `rollway-rules` alone.
- `nativeBuildInputs`: `rust`, `platform.cargoSetupHook`, `jq`,
  `wasm-bindgen-cli_0_2_127` and `binaryen`, each of the flake's
  nixpkgs.
- `buildPhase` runs `sh crates/rules/build-wasm.sh module`, and
  `installPhase` copies `module` to `$out`: `rollway_rules.js`,
  `rollway_rules_bg.wasm` and their type declarations.
- `doCheck = false`: the tests run in the devenv shell, through moon.
- `passthru`: `wasmBindgen`, `wasmOpt` and `revision`, which
  `nix:test` reads.
- `meta`: its description, `homepage` and the licenses MIT and
  Apache-2.0.

- Not taken: `buildRustPackage`. Its build and install phases are
  cargo's own, and the module's script is the one recipe.
- Not taken: a recipe of the flake's own, beside the script. Two
  recipes of one module drift apart
  (`booms-flake-gives-booms-webassembly-judge-as-a-package`).
- Not taken: the module committed to the tree. A built file in git
  needs a check that keeps it equal to a new build.

### 5. The flake gives it at `rollway`'s revision

`flake.nix` gives, for each system:

```nix
rollway-rules-wasm = pkgs.callPackage ./nix/packages/rollway-rules-wasm.nix {
  inherit (rollway) revision;
  rust = pkgs.rust-bin.stable.${rustVersion}.minimal.override {
    targets = [ "wasm32-unknown-unknown" ];
  };
  src = self;
  lockFile = ./Cargo.lock;
};
```

Its opening comment says that the flake gives the rules as WebAssembly
beside `rollway` and its plugin, from one revision, built for size by
the script that `rules:test` builds the module with, for the cloud's
shell to build at its pin of Rollway. It still gives no module of a
host's configuration.

- Not taken: the flake's `revision` handed beside `rollway`'s. It is
  the same revision, and the module takes it from the package that it
  rides beside, as the plugin does.

### 6. The flake's cases

- `nix/tests/lib.nix` lists `rollway-rules-wasm` among the packages
  that each system gives, so `nix:typecheck` evaluates it to a
  derivation for each system. `nix/tests/typecheck.nix`'s opening
  comment names the module.
- `nix/tests/packages.nix` adds four cases, boom's at `82fa703d`:
  - "The WebAssembly rules are at rollway's revision": with
    `outputsAt { inherit rev; }`, `outputsAt { inherit dirtyRev; }` and
    `outputs`, each system's module gives that revision, or `unknown`,
    as `revision`. The plugin's helper `atRollways` takes the package's
    name, so both cases share it.
  - "The WebAssembly rules are built by the crate's script": each
    system's `buildPhase` holds `crates/rules/build-wasm.sh`.
  - "The WebAssembly rules' wasm-bindgen is Cargo.lock's": each
    system's `wasmBindgen.version` is the version that `Cargo.lock`
    locks for the package `wasm-bindgen`.
  - "The WebAssembly rules' wasm-opt is the shell's": each system's
    `wasmOpt.version` is the release that `devenv.nix` asserts, read by
    the line `assert flakePkgs.binaryen.version == "<release>";`.
- The case "No package names a version" holds the module to no
  `version` with no change.

### 7. The module holds no custom section

`crates/rules/tests/wasm/cases.test.mjs` takes boom's `customSections`,
which reads the name of each custom section of a module's bytes, and
two tests:

- "holds no custom section": the bytes of `rollway_rules_bg.wasm` that
  the test already reads give no custom section.
- "finds the custom section of a module that holds one": a module of a
  header, a type section and a custom section `name` gives `["name"]`,
  so the first test cannot pass on a reader that finds nothing.

Biome formats and lints the file as `rules:format` and `rules:lint`
already do.

### 8. The words in place

`README.md`'s rules paragraph says that the module is built for size.
Its Installing section says that the flake gives `rollway-rules-wasm`
beside `rollway` and its plugin, from one revision, and that the cloud
builds it at its pin of Rollway.

### 9. The cloud's side, in boomdrive-cloud

boomdrive-cloud's `devenv.yaml` takes `rollway` as an input,
`github:boomdrivedev/rollway/<revision>`, as it takes `boom`. Its
`devenv.nix` gives the page
`inputs.rollway.packages.${system}.rollway-rules-wasm`, as it gives
`BOOM_JUDGE` from `boom-judge-wasm`, and the page loads
`rollway_rules.js` and `rollway_rules_bg.wasm` from it. That change is
boomdrive-cloud's, and this change gives it the package to take.

## Risks / Trade-offs

- [No gate builds the package, so a package that evaluates and fails to
  build passes every check] → The package runs the script that
  `rules:test` runs, with the same wasm-bindgen release and the same
  binaryen. It differs from the shell's build only in its vendored
  crates, which `nix:typecheck` holds to the lock, and in its Rust,
  the release that `.prototools` pins. The cloud's shell builds it at
  each move of its pin.
- [The build vendors every crate of the lock, the weir and LiveStore
  git crates among them, for a module that takes three] → cargo needs
  the whole lock to resolve the workspace offline. The crates are
  fetched once into the store by their hashes, and compile only for
  `rollway-rules`.
- [An error inside the module names no function] → The machine's build
  gives the same answers with its names, and bun compares each answer
  with the machine's snapshot.
- [A move of `flake.lock` that changes binaryen stops the shell] →
  `devenv.nix` names the new release in the same commit, and `nix:test`
  holds the package to it.

## Migration Plan

No state moves. The cloud takes the module once boomdrive-cloud pins a
revision of Rollway past this change. The rollback is a revert of the
change.

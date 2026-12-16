# Verify

The verify stage of `rollways-flake-gives-its-rules-as-webassembly`, on
`change/rollways-flake-gives-its-rules-as-webassembly` at `b67435a`,
against `bolt/rollway-gives-its-rules-to-the-cloud`. The work holds: the
checks pass, OpenSpec reads every task done and the change valid, and
each requirement and scenario of `specs/browser-rules/spec.md` is met.

## The checks

`sluice exec bolt/rollway-gives-its-rules-to-the-cloud`, run once with
no command, ran the bolt's `#check-static` for the projects that the
branch touches and passed: 16 tasks, recorded under their keys for
`b67435a`.

| project | format | lint | typecheck |
|---|---|---|---|
| `rollway` | pass | pass | pass |
| `rules` | pass | pass | pass |
| `plugin` | pass | pass | pass |
| `claude-code` | pass | pass | pass |
| `nix` | | pass | pass |
| `root` | pass (treefmt) | | `root:licenses` pass |

`root:licenses` warns that the weir and LiveStore git crates name no
license field, as it did before this change, and ends `licenses ok`.

No gate runs a test, and this stage ran none. The apply stage's last
runs of the two test tasks that this change's specs name, as moon's
cache holds their logs from the tree of `b67435a`:

- `rules:test` (00:20): the crate's 14 case tests pass, the module
  builds with the profile `wasm`, and bun runs 169 tests, 0 failing:
  each case of the table, "holds no custom section: no debug data, no
  names, no producers and no target features" and "finds the custom
  section of a module that holds one".
- `nix:test` (00:23): "every case holds".

## OpenSpec

- `openspec instructions apply --change
  rollways-flake-gives-its-rules-as-webassembly --json`: state
  `all_done`, 4 of 4 tasks complete (1.1, 1.2, 2.1, 2.2).
- `openspec validate rollways-flake-gives-its-rules-as-webassembly
  --strict`: `Change 'rollways-flake-gives-its-rules-as-webassembly' is
  valid`.

## The specs against the work

### The flake gives the rules as WebAssembly

- `flake.nix` gives `rollway-rules-wasm` for each system that it gives,
  through `nix/packages/rollway-rules-wasm.nix`, with `src = self`. The
  package sets `name = "rollway-rules-wasm"` and no `version`.
- Every system's module: `nix/tests/lib.nix` lists
  `rollway-rules-wasm` among the packages, and `nix:typecheck` passed in
  the gate.
- The module's one script: the package's `buildPhase` runs `sh
  crates/rules/build-wasm.sh module`, and `nix/tests/packages.nix`'s
  case "The WebAssembly rules are built by the crate's script" holds
  each system's `buildPhase` to that script.

### The module is at rollway's revision

`flake.nix` hands the package `inherit (rollway) revision`, and the
package gives it as `passthru.revision`. "The WebAssembly rules are at
rollway's revision" holds each system's package to the `rev`, to the
`dirtyRev` and to `unknown` with neither, through `atRollways`, which
now takes the package's name and serves the plugin's case too.

### The module's package builds with the shell's wasm-bindgen and wasm-opt

- The package builds with `wasm-bindgen-cli_0_2_127` and gives it as
  `passthru.wasmBindgen`. "The WebAssembly rules' wasm-bindgen is
  Cargo.lock's" holds its version to the version that `Cargo.lock`
  locks for `wasm-bindgen`, `0.2.127`.
- `devenv.nix` takes binaryen of the flake's nixpkgs, asserting
  `flakePkgs.binaryen.version == "133"`, and puts it on the shell's
  packages. The package builds with the flake's `binaryen` and gives it
  as `passthru.wasmOpt`. "The WebAssembly rules' wasm-opt is the
  shell's" reads the asserted release from that line of `devenv.nix`
  and holds each system's `wasmOpt.version` to it.

### The module is built for size

- `Cargo.toml` gives `[profile.wasm]`: `inherits = "release"`,
  `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `debug =
  false`, `strip = "debuginfo"`. The release profile is unchanged, so
  the command line stays built for speed.
- `crates/rules/build-wasm.sh` builds with `--profile wasm`, runs
  wasm-bindgen over `wasm32-unknown-unknown/wasm/rollway_rules.wasm`,
  then `wasm-opt -Oz --strip-debug --strip-producers
  --strip-target-features` over `rollway_rules_bg.wasm`.
- No custom section: `cases.test.mjs` reads the module's bytes once,
  for `initSync` and for "holds no custom section", which expects
  `customSections(bytes)` to be empty.
- A module that holds a custom section: "finds the custom section of a
  module that holds one" builds a header, a type section and a custom
  section `name`, and expects `["name"]`.

### The module answers each case as the machine's build does

`crates/rules/test-wasm.sh` builds with `build-wasm.sh`, the script the
flake's package runs, and bun holds that module to each case's
snapshot. `rules:test` takes `/flake.lock` among its inputs, since the
module's build runs the wasm-opt that it locks.

## Claims

The design's decision is in Boom as
`rollways-flake-gives-its-rules-as-webassembly-built-for-size`,
version `d70a90747b61`, proposed and not yet accepted. Each changed
file names it and the boom claims whose form it takes.

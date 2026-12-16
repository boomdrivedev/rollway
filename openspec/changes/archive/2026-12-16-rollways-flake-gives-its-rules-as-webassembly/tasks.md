# Tasks

Work in the place on `change/rollways-flake-gives-its-rules-as-webassembly`,
cut from `bolt/rollway-gives-its-rules-to-the-cloud`. Every command runs
inside the devenv shell, as each check names it. The module's files are
taken from boomdrivedev/boom at `82fa703d`: `Cargo.toml`'s profile
`wasm`, `crates/judge/build-wasm.sh`, `devenv.nix`'s binaryen,
`nix/packages/boom-judge-wasm.nix`, `nix/tests/packages.nix` and
`crates/judge/tests/wasm/examples.test.mjs`. Each file's comment names
boom's file and what differs for Rollway, and names each rule as a
claim in Boom.

## 1. The module built for size

- [x] 1.1 Give the workspace's `Cargo.toml` the profile `wasm`, boom's, with its comment for Rollway's rules (design 1); give the devenv shell binaryen of the flake's nixpkgs, asserted at release `133`, beside the wasm-bindgen CLI (design 3); make `crates/rules/build-wasm.sh` build with `--profile wasm` from `wasm32-unknown-unknown/wasm/rollway_rules.wasm` and run `wasm-opt -Oz --strip-debug --strip-producers --strip-target-features` over `rollway_rules_bg.wasm`, its opening comment naming the module's test and the flake's `rollway-rules-wasm` as its two callers (design 2); add `/flake.lock` to `rules:test`'s inputs in `crates/rules/moon.yml`, and say "built for size" in the comments of `rules:test`, `crates/rules/test-wasm.sh` and `crates/rules/tests/wasm/cases.test.mjs` (design 2, 3). The module that `build-wasm.sh` builds for size answers each case of the table as its snapshot holds. Check: `devenv shell -- moon run rules:test root:format`.
- [x] 1.2 Add boom's `customSections` to `crates/rules/tests/wasm/cases.test.mjs`, with the tests "holds no custom section", over the bytes of `rollway_rules_bg.wasm` that the test reads, and "finds the custom section of a module that holds one" (design 7; spec "The module is built for size"). Check: `devenv shell -- moon run rules:format rules:lint rules:test`.

## 2. The flake

- [x] 2.1 Add `nix/packages/rollway-rules-wasm.nix`, boom's `boom-judge-wasm.nix` for Rollway: `name = "rollway-rules-wasm"` and no version, the lock's crates vendored by `importCargoLock` with `git-crates.nix`'s hashes, `jq`, `wasm-bindgen-cli_0_2_127` and `binaryen` among its build inputs, `sh crates/rules/build-wasm.sh module` as its build, `module` copied to `$out`, and `wasmBindgen`, `wasmOpt` and `revision` in `passthru` (design 4); give it in `flake.nix` for each system with `rollway`'s revision and a Rust with the target `wasm32-unknown-unknown`, and say so in the flake's opening comment (design 5); list `rollway-rules-wasm` among `nix/tests/lib.nix`'s packages and name the module in `nix/tests/typecheck.nix`'s opening comment (design 6); and say in `README.md`'s rules paragraph that the module is built for size, and in its Installing section that the flake gives `rollway-rules-wasm` beside `rollway` and its plugin, from one revision, for the cloud to build at its pin of Rollway (design 8). Check: `devenv shell -- moon run nix:lint nix:typecheck`.
- [x] 2.2 Add to `nix/tests/packages.nix` the cases "The WebAssembly rules are at rollway's revision", with a `rev`, with a `dirtyRev` and with neither, through the helper `atRollways` taking the package's name, which the plugin's case calls too; "The WebAssembly rules are built by the crate's script"; "The WebAssembly rules' wasm-bindgen is Cargo.lock's"; and "The WebAssembly rules' wasm-opt is the shell's", read from `devenv.nix`'s line `assert flakePkgs.binaryen.version == "<release>";`; and name them in the file's opening comment (design 6; specs "The module is at rollway's revision", "The flake gives the rules as WebAssembly" and "The module's package builds with the shell's wasm-bindgen and wasm-opt"). Check: `devenv shell -- moon run nix:test`.

## Workflow follow-up

- The verify stage runs the checks of the bolt once, after every task.

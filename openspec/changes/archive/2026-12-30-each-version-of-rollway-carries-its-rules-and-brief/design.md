# Design

## Context

See proposal.md for why. What stands today:

- `crates/rules/build-wasm.sh <crate> <folder>` is the one recipe: cargo with the profile `wasm`, then `wasm-bindgen --target web`, then `wasm-opt -Oz`. `crates/rules/test-wasm.sh` and `crates/brief/test-wasm.sh` each run it into `wasm/<crate>` of the target folder and hold the module to the cases in bun. `rules:test` and `brief:test` run those two scripts, and no gate requires them.
- `nix/packages/rollway-wasm.nix` runs the recipe a second time, for the flake's `rollway-rules-wasm` and `rollway-brief-wasm`.
- `devenv.nix` gives bun, jq, the wasm-bindgen command 0.2.127 and binaryen 133, the last from the flake's nixpkgs, so that the flake and the shell run one `wasm-opt`.
- The program's archives are built by `rollway:dist-<system>` on the pool `forge`, GitHub's machines. The pool's `setup = "proto"` installs what `.prototools` pins and nothing else: no devenv, no Nix. `sluice.yml` pushes each archive's cache entry to timber's store, and timber's publish takes it on `forge`'s signed verdict.
- On the pool a check reaches the network. On a computer, sluice's sandbox lets a check reach only localhost.

Measured on 2026-12-30, on one Mac: binaryen 132.0.0 from npm, run by bun 1.4.2, turns the rules' module into 951,332 bytes and the brief's into 277,527. binaryen 133 gives 951,206 and 277,517. The modules made with 132.0.0 pass all 308 and all 213 tests of bun, in under a second.

## Goals / Non-Goals

**Goals:** one build of each module for each merge; the packed bytes are the tested ones; one pin for each tool, read by a computer and by the pool.

**Non-Goals:**

- The flake's package `rollway` stays. That the flake compiles the program is an older departure from `nix-users-take-each-tool-from-the-boomdrive-flake@1153c086203e`, which this work neither makes nor mends.
- The page and the cloud take the files in their own repository. Rollway publishes them and says what they hold.
- `rules:test` and `brief:test` go on building a module by hand. Nobody ships that one, so `each-file-is-built-once-and-taken-everywhere-by-its-digest@97508fb9185e` holds.
- No Rust, no export of a module and no case changes.

## Decisions

**1. A version carries one archive for each module.** `rollway-rules-wasm.tar.gz` and `rollway-brief-wasm.tar.gz`, each with `<name>_bg.wasm`, `<name>_bg.wasm.d.ts`, `<name>.js` and `<name>.d.ts` at its top. The bindings fit only the module that they were made with, so the two travel in one file with one hash. Whoever takes it names the version and the file's hash (`a-tools-webassembly-module-has-one-recipe-built-for-size@194fc902d1e9`). No file in it names a version.

Not taken: the four files as outputs of their own, where a taker could mix two versions. One archive of both modules, where a change of the brief's would give the rules' a new hash.

**2. `crates/rules/dist-wasm.sh <crate>` tests, then packs what it tested.** In order:

1. Refuse a crate other than `rollway-rules` and `rollway-brief`: the usage, exit 2.
2. Remove the crate's earlier archive and the target folder's `wasm/<crate>`, so a failure leaves neither.
3. Run the crate's `test-wasm.sh`, which builds the module once and runs bun over it.
4. Fail, naming the file, where one of the four is missing.
5. Pack the four by name, with `COPYFILE_DISABLE=1` as `dist.sh` does, into `crates/<rules|brief>/dist/<crate>-wasm.tar.gz`.

The cases run in the merge gate this way, though the other tests do not: the accepted rule has the merge checks hold the module to them, and they take under a second. CLAUDE.md says that a merge runs no tests while nobody uses Rollway, so its text names this one exception.

**3. bun and wasm-bindgen come from `.prototools`.** It gains `bun = "1.4.2"` and `"cargo:wasm-bindgen-cli" = "0.2.127"`, beside the zig and the cargo-zigbuild that it lists. `devenv.nix` drops `pkgs.bun` and `pkgs.wasm-bindgen-cli_0_2_127`, so each tool has one pin (`tools-at-their-pinned-versions@274efe1244ff`). The shell's activation puts proto's tools on `PATH`, as it does zig.

Not taken: `setup = "devenv"` for the pool. `a-github-hosted-job-gets-nix-only-from-a-setup-its-policy-names@bfd2b9fe70dd` keeps that for a job that needs what proto and a lockfile cannot pin.

**4. binaryen comes from a lockfile.** proto cannot pin it for the pool: its releases need a plugin of proto's that the tree would name, which proto reads only from a file that a person trusted, and proto's npm backend needs an npm that is already there. So `crates/rules/wasm-opt/` holds a `package.json` with the one dependency `binaryen` at `132.0.0`, the newest plain release on npm that was measured, and its `bun.lock`. That is where a package is pinned (`a-plugin-ships-only-its-own-program-and-a-repository-pins-each-other-tool@2ce20c92da9b`).

- In the devenv shell, `ROLLWAY_BINARYEN` names the unpacked package. `devenv.nix` reads the version and the integrity from the line of `bun.lock`, fetches `https://registry.npmjs.org/binaryen/-/binaryen-<version>.tgz` by that integrity with `pkgs.fetchurl`, and fails to evaluate where the line does not read. So the shell pins the binaryen, as the rule asks, and a check in the sandbox needs no network.
- Where the variable is not set, the recipe copies the two files into `wasm-opt/` of the target folder and runs `bun install --frozen-lockfile --ignore-scripts` there. The package's integrity is checked by bun. No `node_modules` stands in the tree.

Both run as `bun --bun <package>/bin/wasm-opt`: its first line names node, which no pin gives.

binaryen moves from 133 to 132.0.0, since npm has no 133. 134.0.0 is there, but it names itself a build after `version_134.a`, no plain release.

**5. The recipe checks its tools before it runs cargo.** `build-wasm.sh` holds `bun --version` to `.prototools`, `wasm-bindgen --version` to the version that `Cargo.lock` locks for the crate `wasm-bindgen`, and `wasm-opt --version`, which answers `wasm-opt version 132 (version_132)`, to the first number of the lock's version. Each refusal is one line on standard error, `build-wasm: <tool> is <found>, where <file> pins <pinned>`, and exit 1. A pin that is not there is refused by name too. The check stands in the recipe because the pool runs these tasks alone, as `dist.sh` holds its zig.

The two scripts read the target folder from `cargo metadata` with jq, which the pool does not pin. They read it with `sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p'` in its place.

**6. Two tasks, on one system.** `rules:dist-wasm` and `brief:dist-wasm`, in no layer, with `CARGO_TARGET_DIR: 'target/dist-wasm'` and the mutex `dist-wasm`, since both write that folder. Each is required by name of `main` and of `bolt/*`, placed on `forge`, on `linux-x64`: a module is the same for every system, so one machine builds it. Their inputs are narrower than the program's archives', which name the root tree that they were built from. A module names no tree, so an earlier result with the same inputs is this merge's file too (`a-version-holds-every-file-built-for-its-own-merge@223cfd3ff807`). Each input lies under a path of the component (`a-components-paths-hold-every-file-its-release-is-built-from@bffd7b8b4ee9`), so `devenv.nix` is none.

| task | inputs |
|---|---|
| both | `/Cargo.toml`, `/Cargo.lock`, `/crates/*/Cargo.toml`, `/plugins/*/Cargo.toml`, `/rust-toolchain.toml`, `/.prototools`, `/crates/rules/{build,dist}-wasm.sh`, `/crates/rules/wasm-opt/*`, `/crates/rules/tests/wasm/held.mjs` |
| `rules:dist-wasm` | `/crates/rules/**/*` without `/crates/rules/dist/**/*` |
| `brief:dist-wasm` | `/crates/brief/**/*` without `/crates/brief/dist/**/*`, `/crates/rules/src/waiting.rs`, `/crates/rules/tests/waiting/**/*` |

**7. timber's policy names five outputs.** The two archives join `outputs`, `projections`, `[build.outputs]`, `[signers.forge]`'s `checks`, `[acceptance]` and the assets of `[installations.rollway.github]`. No path of the component changes: `crates/**` and `.prototools` hold all that the modules are built from. `nix/tests/policy.nix` holds the policy to the five, and a new function there, `gating`, reads `.config/sluice.toml`: each task of `[build.outputs]` is required by both branches and placed on `forge` alone, each module's task runs on `linux-x64` in both, and the pool's setup is `proto`. So an output that a merge does not build fails a check.

**8. The flake gives no module.** `rollway-rules-wasm`, `rollway-brief-wasm` and `nix/packages/rollway-wasm.nix` go, with their cases. `devenv.nix` then takes nothing from the flake's nixpkgs but the paths of `ROLLWAY_FLAKE_INPUTS`. Keeping the packages for a while was not taken: a taker that still builds them runs other bytes than the ones that the checks passed, and a pin of an earlier revision serves until it moves.

```mermaid
flowchart LR
  tree["the landed tree"] --> build["build-wasm.sh<br/>one build"]
  build --> bun["bun: the machine's cases"]
  bun --> pack["dist-wasm.sh packs<br/>the tested files"]
  pack --> cache["timber's store<br/>on forge's verdict"]
  cache --> release["the version's files"]
  release --> page["the page"]
  release --> cloud["the cloud"]
```

No claim is proposed to Boom: the rules that guide other work stand there already, and what is here is Rollway's own build.

## Risks / Trade-offs

- [proto compiles the wasm-bindgen command on each of the pool's three machines, at each run, though one needs it] → The machines run side by side, and the gate's limit is 20 minutes where a run takes about six. Its time on the pool was not measured.
- [npm or crates.io does not answer the pool, and a merge fails] → The archives have the same risk with crates.io. The task runs again.
- [A module holds the paths of the crates that it was built from, for its panics] → The published ones name GitHub's runner. One that a person builds by hand names their home, and nobody publishes it.
- [A move of the pin of wasm-bindgen in one file alone] → The recipe refuses it, naming both.
- [Whoever pins the flake for a module finds none there after this change] → The proposal, the README and the removed requirements say what to take. An older pin keeps working.

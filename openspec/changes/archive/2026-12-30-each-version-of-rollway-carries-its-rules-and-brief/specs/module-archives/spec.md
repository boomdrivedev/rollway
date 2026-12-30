# module-archives Specification

## Purpose
The files by which each version carries Rollway's WebAssembly modules, the rules' and the brief's: what each holds, how it is built, tested and packed, with which tools, and where.

## ADDED Requirements

### Requirement: An archive of each module

`sh crates/rules/dist-wasm.sh <crate>` SHALL pack the module of `rollway-rules` into `crates/rules/dist/rollway-rules-wasm.tar.gz`, and that of `rollway-brief` into `crates/brief/dist/rollway-brief-wasm.tar.gz`. An archive SHALL hold four files alone: the module `<name>_bg.wasm`, its bindings `<name>.js`, and the types of each, `<name>` being the crate's name with `_` for `-`. It SHALL refuse any other crate with its usage and exit 2.

#### Scenario: The files of an archive

- **WHEN** `rules:test` runs `dist-wasm.sh rollway-brief` in a scratch tree whose test of the module passes
- **THEN** the archive holds `rollway_brief_bg.wasm`, `rollway_brief_bg.wasm.d.ts`, `rollway_brief.js` and `rollway_brief.d.ts`, and nothing else, and it exits 0

#### Scenario: A crate with no module

- **WHEN** `rules:test` runs `dist-wasm.sh rollway`
- **THEN** its answer is the usage, with no archive, and exits 2

### Requirement: The module that is packed is the one that passed its cases

`dist-wasm.sh` SHALL build the module once, by the crate's `test-wasm.sh`, which holds it to the cases of the machine's build in bun, and SHALL pack the files that this test read. Where the build or a case fails, or one of the four files is missing, it SHALL leave no archive, an earlier one neither (`each-file-is-built-once-and-taken-everywhere-by-its-digest@97508fb9185e`).

#### Scenario: A case that fails

- **WHEN** `rules:test` runs `dist-wasm.sh rollway-rules` in a scratch tree that holds an earlier archive and whose test of the module fails
- **THEN** it exits 1, and the tree holds no archive

#### Scenario: A module with a file missing

- **WHEN** `rules:test` runs `dist-wasm.sh rollway-rules` in a scratch tree whose test passes and leaves no `rollway_rules.js`
- **THEN** it names that file, exits 1, and the tree holds no archive

### Requirement: The recipe runs its tools at the tree's pins

`crates/rules/build-wasm.sh` SHALL run bun at the release that `.prototools` lists, the wasm-bindgen command at the release of the crate that `Cargo.lock` locks, and the wasm-opt of the binaryen that `crates/rules/wasm-opt/bun.lock` locks. Where one is another release, or a pin is missing, it SHALL fail before it runs cargo, naming the tool, the release that it found and the one that is pinned (`tools-at-their-pinned-versions@274efe1244ff`).

#### Scenario: A tool at another release

- **WHEN** `rules:test` runs `build-wasm.sh` over a bun, over a wasm-bindgen and over a wasm-opt of another release than the pinned one, and over a `.prototools` that lists no bun
- **THEN** each answer equals its snapshot, which names the tool and both releases, or the missing pin, no cargo ran, and it exits 1

### Requirement: The recipe takes binaryen by its lockfile

`build-wasm.sh` SHALL take binaryen from the folder that `ROLLWAY_BINARYEN` names, which the devenv shell sets to the package that `crates/rules/wasm-opt/bun.lock` locks, fetched by the lockfile's integrity. Where the variable is not set, as on the pool, it SHALL install that lockfile, frozen and running no script of a package, into the target folder. It SHALL write no file that the tree tracks.

#### Scenario: The shell's binaryen

- **WHEN** `rules:test` builds the rules' module in the devenv shell, with no network
- **THEN** the build runs the wasm-opt of the folder that `ROLLWAY_BINARYEN` names, and the module answers each case

### Requirement: A moon task builds each module's archive

`rules:dist-wasm` and `brief:dist-wasm` SHALL each run `dist-wasm.sh` for their crate and declare its archive as their one output. Their inputs SHALL be the files that the build, its cases and its tools' pins read, and each SHALL lie under a path of the component `rollway` in `.config/timber.toml`. A result from the cache counts for a merge whose inputs are the same (`a-version-holds-every-file-built-for-its-own-merge@223cfd3ff807`).

#### Scenario: The two tasks

- **WHEN** `rules:dist-wasm` and `brief:dist-wasm` run
- **THEN** each leaves its archive in its crate's `dist/`, after bun has held the module to each of its cases

### Requirement: The merge gate builds the modules on GitHub's machine

`.config/sluice.toml` SHALL require of `main` and of each `bolt/*` the task of each output that `.config/timber.toml` names, placed on the pool `forge` alone. The two modules' tasks SHALL run on the system `linux-x64`, since a module is the same for every system, and the pool SHALL keep `setup = "proto"`. A case of `nix:test` SHALL name the branch, the table and the task of each break (`a-github-hosted-job-gets-nix-only-from-a-setup-its-policy-names@bfd2b9fe70dd`).

#### Scenario: The gate as it lands

- **WHEN** `nix:test` reads the tree's `.config/sluice.toml` and `.config/timber.toml`
- **THEN** both branches require the five tasks, each is placed on `forge` alone, the modules' tasks run on `linux-x64`, and the case reports nothing

#### Scenario: A gate that leaves out a module

- **WHEN** the case reads, each in place of the tree's gate, one whose `bolt/*` requires no `rules:dist-wasm`, one that places `brief:dist-wasm` on `hosts`, one whose `main` gives `rules:dist-wasm` no system, and one whose pool has the setup `devenv`
- **THEN** it reports a line for each, naming the branch or the table, and the task or the key

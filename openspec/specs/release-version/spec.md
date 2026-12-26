# release-version Specification

## Purpose
What names a build of Rollway: the tree that the program was built from, the version that its installer wrote beside it, and Rollway's flake, which gives `rollway` from each git crate's held hash.

## Requirements

### Requirement: rollway names its installed version, its tree and its build

`rollway --version` and `rollway -V` SHALL print one line, `rollway <version>, tree <id>, built by <compiler> for <target>`, and exit 0. `<version>` SHALL be the one that `rollway.version` gives in the folder of the executable, read as rollway runs and through every link; where none is given the line SHALL be `rollway tree <id>, built by <compiler> for <target>` (`a-tool-reads-its-version-from-the-package-that-installed-it@aaa7de0c898b`).

#### Scenario: The version line

- **WHEN** `rollway --version` runs with no `rollway.version` beside it
- **THEN** it prints `rollway tree <id>, built by rustc <release> for <target>` and a newline, exits 0, and the line holds no `0.0.0`

#### Scenario: An installed rollway

- **WHEN** the file `rollway.version` beside the executable holds `0.7.0-bolt.a-bolt.2` and a newline, and rollway is run through a link in another folder
- **THEN** the line begins `rollway 0.7.0-bolt.a-bolt.2, tree <id>, built by `

#### Scenario: A file that gives no version

- **WHEN** `rollway.version` is empty, holds `v0.7.0`, holds a version with build metadata, or holds two lines
- **THEN** the line begins `rollway tree <id>, built by `

### Requirement: A build is named by its checkout's tree

The tree id of a build SHALL be the one that `ROLLWAY_TREE` gives it, where that is not empty, else the id that git gives the tracked files of its checkout as they are on disk, else `unknown`. The program SHALL hold no version and no commit (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@96349d88f992`).

#### Scenario: Two commits of the same files

- **WHEN** one compiler builds rollway, in one folder, from two commits whose tracked files are the same
- **THEN** the two programs are the same, byte for byte

### Requirement: The rollway program alone holds its build's id

The package `rollway` SHALL hold the program alone: it takes its tree id and its build from its build script, and hands them as values to `rollway-command`, the library that holds the command line. No other package of the workspace SHALL depend on `weir-git-tree`, so a commit compiles no library again. A test of the library SHALL give it an id of the test's own.

#### Scenario: A commit with no change of code

- **WHEN** a commit changes no file that a crate is built from, and the program is built again
- **THEN** cargo compiles the package `rollway` alone

#### Scenario: The library given an id

- **WHEN** the example `rollway` of `rollway-command`, whose tree id is `4b825dc642cb6eb9a060e54bf8d69288fbee4904` and whose build is `rustc 0.0.0 for a-test`, is run with `--version`
- **THEN** it prints `rollway tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904, built by rustc 0.0.0 for a-test`

### Requirement: Each git crate is fetched by the hash its tree has

The flake SHALL fetch each git package of `Cargo.lock` at the revision the lock names, by the hash `nix/packages/git-crates.nix` holds for it, and SHALL fetch nothing while Nix evaluates. `nix:typecheck` SHALL hold each entry to the lock and each hash to its tree by sluice's check.

#### Scenario: A hash that is not its tree's

- **WHEN** `nix/packages/git-crates.nix` holds a hash for a weir crate that is not the hash of weir's tree at the revision `Cargo.lock` names
- **THEN** `nix:typecheck` fails, naming the crate and the command that gives the tree's hash

### Requirement: The flake gives rollway at its revision

The flake SHALL give `rollway`, and `default` the same package, for `aarch64-darwin`, `aarch64-linux` and `x86_64-linux` alone, each built from the tree that it is evaluated at. `rollway` SHALL carry the flake's revision as `revision`, the commit, the dirty revision of a tree with changes, or `unknown`. It SHALL hand its build, as `ROLLWAY_TREE`, the tree id of the flake's source and nothing of that revision, so two commits of the same files give one package.

#### Scenario: Every system's package

- **WHEN** `nix:typecheck` evaluates the flake against no store
- **THEN** each of the three systems gives `rollway` and `default` as derivations, and no other system is given

#### Scenario: The default is rollway

- **WHEN** `nix:test` evaluates the flake against no store
- **THEN** each system's `default` is that system's `rollway`

#### Scenario: The flake's revision

- **WHEN** `nix:test` evaluates the flake as the commit `C`, and again as a tree with changes whose dirty revision is `D`
- **THEN** each system's `rollway` gives `C` as its `revision` and then `D`, by one build, whose `preBuild` takes the tree id of the flake's source

#### Scenario: A tree that git does not hold

- **WHEN** `nix:test` evaluates the flake as a tree with neither a commit nor a dirty revision
- **THEN** each system's `rollway` gives `unknown` as its `revision`

### Requirement: No package of the flake names a version

No package that the flake gives, for any system, SHALL give a `version`, and the flake SHALL read no version from a file of the tree. A version is the name of the tag that a consumer takes the flake at, and never a value that the flake gives.

#### Scenario: No version

- **WHEN** `nix:test` evaluates the flake against no store
- **THEN** no package of any of the three systems gives a `version`

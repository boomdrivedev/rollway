# release-version Specification

## Purpose
What a Rollway release is: a tag on a release commit off main that writes its version, made from each landing on main that has a new version, whose binaries are cargo's, run with no Nix and name the landing they were built from, and Rollway's flake, which gives `rollway` at the tree's version from each git crate's held hash.

## Requirements

### Requirement: The binary names its revision

`rollway --version` SHALL print `rollway revision <commit>, built by <rustc> for <target>`, the commit that the binary was built from, and never a version.

#### Scenario: Asking the version

- **WHEN** `rollway --version` is run, in `rollway:test`, by a binary built in a checkout
- **THEN** it exits 0 and names the checkout's HEAD and the compiler that built it

### Requirement: Each git crate is fetched by the hash its tree has

The flake SHALL fetch each git package of `Cargo.lock` at the revision the lock names, by the hash `nix/packages/git-crates.nix` holds for it, and SHALL fetch nothing while Nix evaluates. `nix:typecheck` SHALL hold each entry to the lock and each hash to its tree by sluice's check.

#### Scenario: A hash that is not its tree's

- **WHEN** `nix/packages/git-crates.nix` holds a hash for a weir crate that is not the hash of weir's tree at the revision `Cargo.lock` names
- **THEN** `nix:typecheck` fails, naming the crate and the command that gives the tree's hash

### Requirement: The flake gives rollway at its revision

The flake SHALL give `rollway`, and `default` the same package, for `aarch64-darwin`, `aarch64-linux` and `x86_64-linux` alone, each built from the tree that the flake is evaluated at. `rollway` SHALL carry the flake's revision as `revision`, the commit, the dirty revision of a tree with changes, or `unknown`, and SHALL hand its build that revision as `ROLLWAY_REVISION`. So the flake taken at a version's tag gives rollway built from the commit that the tag names.

#### Scenario: Every system's package

- **WHEN** `nix:typecheck` evaluates the flake against no store
- **THEN** each of the three systems gives `rollway` and `default` as derivations, and no other system is given

#### Scenario: The default is rollway

- **WHEN** `nix:test` evaluates the flake against no store
- **THEN** each system's `default` is that system's `rollway`

#### Scenario: The flake's revision

- **WHEN** `nix:test` evaluates the flake as the commit `C`, and again as a tree with changes whose dirty revision is `D`
- **THEN** each system's `rollway` gives `C` as its `revision` and hands its build `ROLLWAY_REVISION` as `C`, and then gives and hands `D`

#### Scenario: A tree that git does not hold

- **WHEN** `nix:test` evaluates the flake as a tree with neither a commit nor a dirty revision
- **THEN** each system's `rollway` gives `unknown` as its `revision` and hands its build `ROLLWAY_REVISION` as `unknown`

### Requirement: No package of the flake names a version

No package that the flake gives, for any system, SHALL give a `version`, and the flake SHALL read no version from a file of the tree. A version is the name of the tag that a consumer takes the flake at, and never a value that the flake gives.

#### Scenario: No version

- **WHEN** `nix:test` evaluates the flake against no store
- **THEN** no package of any of the three systems gives a `version`

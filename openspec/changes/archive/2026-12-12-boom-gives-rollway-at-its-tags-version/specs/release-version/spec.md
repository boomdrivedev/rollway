## ADDED Requirements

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

## REMOVED Requirements

### Requirement: The flake gives rollway at the tree's version

**Reason**: No file of the tree carries a version (`no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`), so the flake reads none from `Cargo.toml` and gives none to its package. The flake gives rollway at the tag's commit, which the package carries as its revision (`rollway-is-released-as-millpond-is@0196bde8ebd9`).
**Migration**: "The flake gives rollway at its revision" and "No package of the flake names a version". A reader of `rollway`'s `version` reads its `revision`, or the tag that it took the flake at.

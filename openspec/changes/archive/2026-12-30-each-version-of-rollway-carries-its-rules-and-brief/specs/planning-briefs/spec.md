# planning-briefs Specification

## REMOVED Requirements

### Requirement: The flake gives the brief's module

**Reason**: A module is a file of the version, which the merge checks build once, and Rollway's flake compiles none (`nix-users-take-each-tool-from-the-boomdrive-flake@1153c086203e`).

**Migration**: Take `rollway-brief-wasm.tar.gz` of a version, by its hash. The capability `module-archives` says what it holds.

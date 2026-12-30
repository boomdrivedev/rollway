# browser-rules Specification

## MODIFIED Requirements

### Requirement: The module answers each case as the machine's build does

Each case of the rules' table of cases SHALL be judged by the machine's build, whose answer its snapshot holds, and by the WebAssembly module, built for size by `crates/rules/build-wasm.sh`, whose answer SHALL equal the snapshot's. The module that a version carries SHALL be one that passed this.

#### Scenario: Each case in both builds

- **WHEN** the module that `crates/rules/build-wasm.sh` builds for size judges each case of the table in bun
- **THEN** each answer equals the answer that the case's snapshot holds

## REMOVED Requirements

### Requirement: The flake gives the rules as WebAssembly

**Reason**: A module is a file of the version, which the merge checks build once, and Rollway's flake compiles none (`nix-users-take-each-tool-from-the-boomdrive-flake@1153c086203e`).

**Migration**: Take `rollway-rules-wasm.tar.gz` of a version, by its hash. The capability `module-archives` says what it holds.

### Requirement: The module is at rollway's revision

**Reason**: The flake gives no module, and a file of a version is named by its digest.

**Migration**: Name the version and the file's hash.

### Requirement: The module's package builds with the shell's wasm-bindgen and wasm-opt

**Reason**: The flake builds no module. The recipe itself holds its tools to the tree's pins, wherever it runs.

**Migration**: None. The capability `module-archives` holds the pins.

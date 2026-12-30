# versioning Specification

## RENAMED Requirements

- FROM: `### Requirement: timber's policy declares Rollway as one component of three archives`
- TO: `### Requirement: timber's policy declares Rollway as one component of five archives`

## MODIFIED Requirements

### Requirement: timber's policy declares Rollway as one component of five archives

`.config/timber.toml` SHALL declare one `[[component]]`, named `rollway`, with the prefix `v`, whose outputs are the program's three archives, `rollway-<system>.tar.gz`, each built by its task `rollway:dist-<system>`, and the two modules', `rollway-rules-wasm.tar.gz` by `rules:dist-wasm` and `rollway-brief-wasm.tar.gz` by `brief:dist-wasm`, each projected as a file (`a-version-belongs-to-a-declared-component@599ce9146994`). A case of `nix:test` SHALL name the table or the key of each break.

#### Scenario: The component as it lands

- **WHEN** `nix:test` reads the tree's `.config/timber.toml` as TOML
- **THEN** it finds one `[[component]]`, `rollway`, with the five archives, their projections, their tasks and `prefix = "v"`, and the case reports nothing

#### Scenario: A policy that is not one component of the three archives

- **WHEN** the case reads, each in place of the tree's policy, a policy with no `[[component]]`, one with a second `[[component]]`, the component named `cli`, `outputs = ["rollway.tar.gz"]`, the projection `image`, `prefix = "rollway-v"`, and an archive built by the task `rollway:dist`
- **THEN** it reports a line for each, naming `[[component]]` with the component's name and the key, or `[build.outputs]`

#### Scenario: A policy that leaves out a module

- **WHEN** the case reads, in place of the tree's policy, one whose outputs leave out `rollway-brief-wasm.tar.gz`
- **THEN** it reports a line that names `[[component]]`, `rollway` and `outputs`

### Requirement: Each version's GitHub release follows beta and holds the archives

`.config/timber.toml`'s `[installations.rollway.github]` SHALL follow the channel `beta` and hold the program's three archives and the two modules' as the assets of the version's GitHub release (`every-family-tool-has-a-command-line-for-each-system-and-a-site@1c08e84c50cd`, `a-tools-webassembly-module-has-one-recipe-built-for-size@194fc902d1e9`). A case of `nix:test` SHALL name the table and the key of each break.

#### Scenario: The release as it lands

- **WHEN** `nix:test` reads the tree's `.config/timber.toml`
- **THEN** the installation follows `beta`, its assets are the five archives, and the case reports nothing

#### Scenario: A release that leaves out an archive, or follows stable

- **WHEN** the case reads, each in place of the tree's policy, one whose assets leave out an archive, and one whose installation follows `stable`
- **THEN** it reports a line for each, naming `[installations.rollway.github]` and the key

### Requirement: timber's policy takes each archive on the pool's verdict

`.config/timber.toml` SHALL list the signer `forge` as `https://github.com/boomdrivedev/rollway/.github/workflows/sluice.yml@refs/heads/main`, of the kind `verdict`, for the tasks of the five archives, and its `[acceptance]` SHALL require `forge`'s verdict of each, so a publish builds none (`each-file-is-built-once-and-taken-everywhere-by-its-digest@97508fb9185e`). A case of `nix:test` SHALL name the table of each break.

#### Scenario: The signer as it lands

- **WHEN** `nix:test` reads the tree's `.config/timber.toml` and the names of the files of `.github/workflows/`
- **THEN** the policy lists `forge` as this requirement says, `sluice.yml` is among the files, and the case reports nothing

#### Scenario: An archive with no verdict

- **WHEN** the case reads, each in place of the tree's policy, a policy with no `[signers.forge]`, one whose `forge` leaves out an archive's task, one whose `[acceptance]` leaves out the verdict of each task in turn, and the tree's policy with no `sluice.yml`
- **THEN** it reports a line for each, naming `[signers.forge]` or `[acceptance]` and the break

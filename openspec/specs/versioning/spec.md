# versioning Specification

## Purpose
What Rollway's tree and its notes say of Rollway's version: no manifest
names one, nothing in the tree makes or tags one, `cliff.toml` gives the
notes and names no output, and only git-cliff, in timber's publish,
names a version (no-file-of-a-tree-carries-a-version;
a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it).
`.github/workflows/` holds timber's one workflow and the two of sluice's
pool, and the workflow `timber` publishes each landing. The gate checks each commit's message.
A merge into a bolt checks format, lint, types and specs, and a merge into
main runs the tests too, `nix:test` among them.

## Requirements

### Requirement: No manifest names Rollway's version

`Cargo.toml`'s `[workspace.package]` and the `[package]` of `rollway`, `rollway-rules` and `rollway-boomdrive` SHALL name no version. `Cargo.lock` SHALL keep the `0.0.0` that cargo records for a crate whose manifest names none, which no person and no script writes and nothing reads as Rollway's version.

#### Scenario: The manifests

- **WHEN** cargo checks the crates on the tree, with the lock as the tree holds it
- **THEN** each crate builds, no manifest holds a `version` key, and `Cargo.lock` gives `rollway`, `rollway-rules` and `rollway-boomdrive` `0.0.0`, as cargo writes it

### Requirement: The tree makes no version and no tag

No script, workflow or task of the tree SHALL reckon a version, write one into a file, commit a release, tag, push a tag or make a GitHub release by a command of its own. A version of Rollway SHALL be the name that git-cliff gives a landing of main in timber's publish, run by timber's action, and its tag SHALL be timber's, on the commit that main landed, and a case of `nix:test` SHALL name each break.

#### Scenario: The workflows, the scripts and the tasks

- **WHEN** `nix:test` reads each file of `.github/workflows/`, each `.sh` file of the tree outside its hidden folders, and the root's `moon.yml`
- **THEN** no line of a workflow or a script but a comment runs git-cliff, `git tag`, a push of a `refs/tags/` ref or `gh release`, or names `set-version`, the root project has no task `versions` and no task `release`, its task `commits`, which runs git-cliff, names no version and writes no file, and the case reports nothing

#### Scenario: A workflow, a script or a task that tags

- **WHEN** the case reads, each in place of the tree's, `timber.yml` with the line `git tag "$TAG"`, the line `git push origin refs/tags/v1.0.0`, the line `gh release create "$TAG"`, the line `git-cliff --bump` or the line `sh set-version.sh`; a script `release.sh` with the line `git tag "$TAG"`; and a root `moon.yml` with a task `release`
- **THEN** it reports a line for each, naming the file and the break

### Requirement: Rollway's workflows are timber's and sluice's

`.github/workflows/` SHALL hold `timber.yml`, timber's one workflow, `sluice.yml` and `sluice-pr.yml`, sluice's pool, and no other file, and a case of `nix:test` SHALL name each that is missing, and each file beside them (`every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`).

#### Scenario: The workflows as they land

- **WHEN** `nix:test` reads the names of the files of `.github/workflows/`
- **THEN** `timber.yml`, `sluice.yml` and `sluice-pr.yml` are the files, and the case reports nothing

#### Scenario: A second workflow, or none of timber's

- **WHEN** the case reads, each in place of the tree's, the workflows with a file `ci.yml` too, and the workflows with no `timber.yml`
- **THEN** it reports a line for each, naming `ci.yml` beside the three, or the `timber.yml` that the folder does not hold

### Requirement: cliff.toml is the template of Rollway's notes

`cliff.toml` SHALL hold git-cliff's `[changelog]` and `[git]` tables: a group for each of breaking changes, features, fixes, performance and documentation, in that order, conventional commits alone, each `Co-Authored-By` trailer taken out, and each commit's link to Rollway's repository. It SHALL hold no `[bump]` table and no `tag_pattern`.

#### Scenario: The notes of the unreleased commits

- **WHEN** git-cliff renders the tree's unreleased commits under `cliff.toml`
- **THEN** each line under a group names its commit's subject and its link `https://github.com/boomdrivedev/rollway/commit/<id>`, and no `chore` commit and no `Co-Authored-By` line is among them

#### Scenario: No rule of the version in the template

- **WHEN** `cliff.toml` is read
- **THEN** it holds no `[bump]` table and no `tag_pattern`

### Requirement: The notes hold one line for each landing

The notes SHALL hold one line for each landing whose first line has the type `feat`, `fix`, `perf` or `docs`, told by the trailer `Sluice-Submission` in its message, and one for each commit that marks a breaking change by `!` or by a `BREAKING CHANGE` footer, under a landing or not. They SHALL pass over every other commit, and SHALL say `No landed work is listed.` where no line is left (`a-versions-notes-hold-one-line-for-each-landed-piece-of-work@79a20d0d0fac`).

#### Scenario: A landing and the commits inside it

- **WHEN** git-cliff renders a landing `fix: a friend is greeted` with the trailer `Sluice-Submission: 7`, the commits `fix: say hello` and `test: greet` inside it, and a landing `chore(bolt): friends are greeted`
- **THEN** the notes hold the one line `A friend is greeted`, under Fixes

#### Scenario: No landing with a line

- **WHEN** git-cliff renders commits of which none has a line
- **THEN** the notes say `No landed work is listed.`

### Requirement: The gate checks each commit's message

`cliff.toml` SHALL set `require_conventional`, and its parsers SHALL skip a merge, a revert and the commit named `sluice candidate`, in which sluice joins a base and a submission. The task `root:commits`, tagged `check-static`, SHALL run git-cliff over the commits since the last `v*` tag, and SHALL fail where one that no parser skips is not a conventional commit.

#### Scenario: A conventional commit, a revert and sluice's candidate

- **WHEN** the commits since the last `v*` tag are conventional, or `git revert` wrote them, or their message is `sluice candidate`
- **THEN** `root:commits` passes

#### Scenario: A commit that is not conventional

- **WHEN** a commit since the last `v*` tag has the message `update`
- **THEN** `root:commits` fails

### Requirement: Rollway takes no release commit

`cliff.toml` SHALL name no output, so that timber's publish makes no release commit for Rollway, and the tree SHALL keep no changelog file.

#### Scenario: No output

- **WHEN** `cliff.toml` is read
- **THEN** its `[changelog]` names no `output`, and the tree holds no `CHANGELOG.md`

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

### Requirement: The component's paths are what a host takes of Rollway at its tag

The paths of the component `rollway` SHALL hold each file that Rollway's flake builds `rollway` and its Claude Code plugin from, with the Boomdrive plugin's crate and its kind, with `rust-toolchain.toml`, which gives the archives' build its targets, and SHALL hold no file of the specs, the docs or the shell's tools, and neither `cliff.toml` nor the policy. A path matches as timber matches it, `*` matching `/` too. A case of `nix:test` SHALL report each file that falls on the wrong side.

#### Scenario: The files that a version is made from

- **WHEN** `nix:test` matches `flake.nix`, `flake.lock`, `nix/packages/rollway.nix`, `nix/packages/claude-plugin.nix`, `nix/packages/git-crates.nix`, `Cargo.toml`, `Cargo.lock`, `.prototools`, `crates/rollway/src/main.rs`, `crates/rollway/build.rs`, `crates/rules/src/events/v1.rs`, `crates/rules/src/lib.rs`, `plugins/boomdrive/Cargo.toml`, `plugins/boomdrive/kinds/plan@1/kind.toml`, `plugins/claude-code/.claude-plugin/plugin.json` `plugins/claude-code/skills/using-rollway/SKILL.md` and `rust-toolchain.toml` against the paths of the tree's policy
- **THEN** each lies under a path, and the case reports nothing

#### Scenario: The files that no host takes

- **WHEN** `nix:test` matches `README.md`, `CLAUDE.md`, `AGENTS.md`, `openspec/config.yaml`, `cliff.toml`, `.config/timber.toml`, `.config/sluice.toml`, `devenv.nix`, `moon.yml`, `treefmt.nix` and `deny.toml` against the paths of the tree's policy
- **THEN** none lies under a path, and the case reports nothing

#### Scenario: Paths that leave out what a version is made from

- **WHEN** the case reads, each in place of the tree's policy, the component's paths with `crates/**` left out, with `nix/**` left out, with `plugins/**` left out, and with `"**"` added
- **THEN** it reports a line for each, naming the file that lies under no path, or the file that lies under one

### Requirement: timber's policy gives Rollway's bump

`.config/timber.toml`'s `[version]` SHALL give `features_always_bump_minor = true` and `breaking_always_bump_major = false`, the bump that `cliff.toml`'s `[bump]` gave each version up to `v0.2.2`: a feature bumps the minor version, and a breaking change bumps the minor version while the major version is 0. A case of `nix:test` SHALL report each key that the table does not give so.

#### Scenario: The bump as it lands

- **WHEN** `nix:test` reads the tree's `.config/timber.toml`
- **THEN** its `[version]` gives both keys as this requirement says, and the case reports nothing

#### Scenario: Another bump

- **WHEN** the case reads, each in place of the tree's policy, a policy with no `[version]`, one with `breaking_always_bump_major = true`, and one with `features_always_bump_minor = false`
- **THEN** it reports a line for each, naming `[version]` and the key

### Requirement: The workflow timber publishes each landing through timber's action

`.github/workflows/timber.yml` SHALL be what `timber init actions` writes, with the `registry` input that timber-action's current major requires and the credential `rollway-releases`, the job's own token: one job, `timber`, run on a push to `main` and on no pull request, whose one step is `boomdrivedev/timber-action`, given the registry, the drive and the credentials, and no step that runs a command (`every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`).

#### Scenario: The workflow as it lands

- **WHEN** `nix:test` reads `.github/workflows/timber.yml` line by line
- **THEN** it runs on a push to `main` and on no pull request, its own permissions are `{}`, its one job `timber` is granted `contents: write`, `deployments: write`, `id-token: write` and `packages: write`, with `cancel-in-progress: false`, its one step uses `boomdrivedev/timber-action` with `registry: ${{ vars.TIMBER_REGISTRY }}`, `drive: ${{ vars.TIMBER_DRIVE }}` and `credentials` of `${{ secrets.TIMBER_CREDENTIALS }}` and `rollway-releases=${{ github.token }}`, no line holds `run:`, and the case reports nothing

#### Scenario: A workflow with another event, job or step

- **WHEN** the case reads, each in place of the tree's `timber.yml`, one that runs on `pull_request` too, one whose own permissions are `contents: write`, one with a second job `build`, one whose job `timber` is not granted `id-token: write`, one with `cancel-in-progress: true`, one whose step is given no credentials, and one with a second step `run: timber publish "$GITHUB_SHA"`
- **THEN** it reports a line for each, naming `timber.yml` and the break

### Requirement: The workflow timber names timber's action at its major version or its fix build

The one step of `.github/workflows/timber.yml` SHALL name `boomdrivedev/timber-action` by its major version, `@v1`, or, in a workflow that a stuck version stops, by the full hash of its fix build's commit (`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@d0b19605ecdb`).

#### Scenario: The major version, or a commit's full hash

- **WHEN** `nix:test` reads, each in place of the tree's `timber.yml`, one whose step uses `boomdrivedev/timber-action@v1`, and one whose step names the action by a commit's full hash of 40 hexadecimal digits
- **THEN** the case reports nothing

#### Scenario: Another ref

- **WHEN** the case reads, each in place of the tree's `timber.yml`, one whose step uses `boomdrivedev/timber-action@v1.0.2`, one whose step names the branch `@main`, and one whose step names a commit's short hash, `@80a7b3a`
- **THEN** it reports a line for each, naming `timber.yml` and its steps

### Requirement: timber's policy lists the workflow timber as its signer main

`.config/timber.toml` SHALL list the signer `main` as `https://github.com/boomdrivedev/rollway/.github/workflows/timber.yml@refs/heads/main`, of the kinds `provenance` and `promotion`, and its `[acceptance]` SHALL require a `provenance` claim of `main`. A case of `nix:test` SHALL name the table of each break, and the workflow that the listing names where the tree holds no such file (`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).

#### Scenario: The signer as it lands

- **WHEN** `nix:test` reads the tree's `.config/timber.toml` and the names of the files of `.github/workflows/`
- **THEN** the policy lists `main` as this requirement says, `timber.yml` is among the files, and the case reports nothing

#### Scenario: Another signer, or no acceptance

- **WHEN** the case reads, each in place of the tree's policy, a policy with no `[signers.main]`, one that lists `ci.yml`, one that lists the workflow on `refs/heads/release`, one whose kinds leave out `promotion`, and one with no `[acceptance]`
- **THEN** it reports a line for each, naming `[signers.main]` or `[acceptance]` and the break

#### Scenario: No workflow at the signer's listing

- **WHEN** the case reads the tree's policy with workflows that hold no `timber.yml`
- **THEN** it reports a line naming `[signers.main]` and `.github/workflows/timber.yml`

### Requirement: Main requires the fast tests

`.config/sluice.toml` SHALL require `#check-unit`, `#check-subcutaneous` and `#check-fast`, which each task of those two bears, of `main`, and its `[place]` SHALL put each on `hosts` alone, so a bolt reaches main only once those tests passed. A case of `nix:test` SHALL name the table and the tag of each break of `#check-fast`, and SHALL ask nothing of `bolt/*` for it (`a-check-runs-at-the-gates-that-require-it@6b0f8a630062`).

#### Scenario: The gate's tests as they land

- **WHEN** `nix:test` reads the tree's `.config/sluice.toml`, whose `bolt/*` requires no `#check-fast`
- **THEN** `main` requires `#check-fast`, `[place]` puts it on `hosts` alone, and the case reports nothing

#### Scenario: A gate that lets a bolt onto main without its tests

- **WHEN** the case reads, each in place of the tree's gate, one whose `main` requires no `#check-fast`, and one whose `[place]` puts `#check-fast` on `forge`
- **THEN** it reports a line for each, naming `[branches.main]` or `[place]`, and `#check-fast`

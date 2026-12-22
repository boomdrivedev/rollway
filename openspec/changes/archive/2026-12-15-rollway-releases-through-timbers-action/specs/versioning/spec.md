## MODIFIED Requirements

### Requirement: The tree makes no version and no tag

No script, workflow or task of the tree SHALL reckon a version, write one into a file, commit a release, tag, push a tag or make a GitHub release by a command of its own. A version of Rollway SHALL be the name that git-cliff gives a landing of main in timber's publish, run by timber's action, and its tag SHALL be timber's, on the commit that main landed. `.github/workflows/` SHALL hold `release.yml` alone, and a case of `nix:test` SHALL name each break.

#### Scenario: The workflows, the scripts and the tasks

- **WHEN** `nix:test` reads each file of `.github/workflows/`, each `.sh` file of the tree outside its hidden folders, and the root's `moon.yml`
- **THEN** `.github/workflows/` holds `release.yml` alone, no line of a workflow or a script but a comment runs git-cliff, `git tag`, a push of a `refs/tags/` ref or `gh release`, or names `set-version`, the root project has no task `versions` and no task `release`, and the case reports nothing

#### Scenario: A second workflow, and a workflow, a script or a task that tags

- **WHEN** the case reads, each in place of the tree's, the workflows with a second file `ci.yml`; `release.yml` with the line `git tag "$TAG"`, the line `git push origin refs/tags/v1.0.0`, the line `gh release create "$TAG"`, the line `git-cliff --bump` or the line `sh set-version.sh`; a script `release.sh` with the line `git tag "$TAG"`; and a root `moon.yml` with a task `release`
- **THEN** it reports a line for each, naming the file and the break

## ADDED Requirements

### Requirement: The workflow release publishes each landing through timber's action

`.github/workflows/release.yml` SHALL run on each push to `main` alone, with its own permissions `contents: read` and one job, `publish`, granted `contents: write`, `id-token: write` and `packages: write`, one run at a time and none cancelled. Its one step SHALL be `boomdrivedev/timber-action@v1`, given `vars.TIMBER_REGISTRY` and `vars.TIMBER_DRIVE`, and no step SHALL run a command (`mains-ci-job-runs-timber-follow-after-its-publish@32704d75221d`).

#### Scenario: The workflow as it lands

- **WHEN** `nix:test` reads `.github/workflows/release.yml` line by line
- **THEN** it runs on a push to `main` and on no other event, its own permissions are `contents: read`, its one job `publish` is granted the three permissions in the concurrency group `timber-publish` with `cancel-in-progress: false`, its one step uses `boomdrivedev/timber-action@v1` with `registry: ${{ vars.TIMBER_REGISTRY }}` and `drive: ${{ vars.TIMBER_DRIVE }}`, no line holds `run:`, and the case reports nothing

#### Scenario: A workflow with another event, job or step

- **WHEN** the case reads, each in place of the tree's `release.yml`, one that runs on `pull_request` too, one whose own permissions are `contents: write`, one with a second job `build`, one whose job `publish` is not granted `id-token: write`, one with `cancel-in-progress: true`, one whose step uses `boomdrivedev/timber-action@main`, and one with a second step `run: timber publish "$GITHUB_SHA"`
- **THEN** it reports a line for each, naming `release.yml` and the break

### Requirement: timber's policy lists the workflow release as its signer main

`.config/timber.toml` SHALL list the signer `main` as `https://github.com/boomdrivedev/rollway/.github/workflows/release.yml@refs/heads/main`, of the kinds `provenance` and `promotion`, and its `[acceptance]` SHALL require a `provenance` claim of `main`. A case of `nix:test` SHALL name the table of each break, and the workflow that the listing names where the tree holds no such file (`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).

#### Scenario: The signer as it lands

- **WHEN** `nix:test` reads the tree's `.config/timber.toml` and the names of the files of `.github/workflows/`
- **THEN** the policy lists `main` as this requirement says, `release.yml` is among the files, and the case reports nothing

#### Scenario: Another signer, or no acceptance

- **WHEN** the case reads, each in place of the tree's policy, a policy with no `[signers.main]`, one that lists `ci.yml`, one that lists the workflow on `refs/heads/release`, one whose kinds leave out `promotion`, and one with no `[acceptance]`
- **THEN** it reports a line for each, naming `[signers.main]` or `[acceptance]` and the break

#### Scenario: No workflow at the signer's listing

- **WHEN** the case reads the tree's policy with workflows that hold no `release.yml`
- **THEN** it reports a line naming `[signers.main]` and `.github/workflows/release.yml`

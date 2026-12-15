# Design

## Context

See proposal.md for why. `.config/timber.toml` declares Rollway as one
component of no output, and gives its bump and its prefix
(`rollway-declares-what-timber-releases`). It names no signer: its last
comment says that the signer of main's job, the acceptance of a version
and the installations come with that job. The tree holds no
`.github/` folder: `rollway-is-versioned-by-timbers-publish` removed the
workflow that made Rollway's release commits, and the spec `versioning`
says that the tree holds no workflow.

timber-action v1 runs on a `workflow_dispatch`, which the cloud starts
to apply an environment, and on a `push` of the repository's default
branch, which it publishes and follows. It refuses any other event, and
a push of another branch or of a tag, before it downloads or runs
anything. On a push it installs timber, checks out the repository with
its tags, writes timber's settings, logs in to the registry with the
job's own token, and runs:

```console
timber publish <head> --branch <default branch> --drive <drive> --json
timber follow <version> --component <component> --branch <default branch> --drive <drive> --json
```

once for the publish, and once for each component that the publish gave
a version. Its inputs name the registry and the drive. Its README gives
main's publish job as one step, in a job granted `contents: write`,
`id-token: write` and `packages: write`, in the concurrency group
`timber-publish`, with `cancel-in-progress: false`.

The other tools of the family run the same publish in a job of their
own. crew's `release.yml` and Boomdrive's `publish.yml` each do it by 35
to 50 lines of shell that install timber, write its settings and run the
publish and each follow. Each reads the drive and the registry from the
organization's variables `TIMBER_DRIVE` and `TIMBER_REGISTRY`, which
Rollway's repository reads too, and its policy lists its workflow as the
signer `main`. Each tool's chore `<tool>-releases-through-timbers-action`
moves it to the action. flume's `release.yml` is the first, on its bolt
`flume-publishes-through-timbers-action`, and Rollway's takes its form.

Rollway's component packs no output, so timber's build seam runs no
moon task for it, and the publish needs no tool beside timber. The job
runs timber alone, never Rollway, and builds and tests nothing
(`rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@7616574a9089`).

treefmt's yamlfmt lays out every `*.yml` of the tree, `moon.yml` and
each project's among them. Nothing reads a workflow's keys or its
expressions.

The claims that bind this change:

- `mains-ci-job-runs-timber-follow-after-its-publish@32704d75221d`
  (proposed; it amends `@5271b38ab406`, which is accepted)
- `timber-action-publishes-and-follows-a-push-of-the-default-branch@97fbc40fe1fa`
  (proposed)
- `timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`
- `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`
- `the-registry-store-on-githubs-registry-asks-to-pull-and-push@90dc0c3ae2dd`
- `publish-refuses-a-revision-that-has-not-landed@329d2bd44846`
- `a-versions-tag-names-the-commit-that-main-landed@ade12a012b73`
- `timbers-action-is-a-github-marketplace-action@07cf4261eb5d`
- `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@7616574a9089`
- `each-tracked-file-has-a-formatter@7bd720a7a6c1`: yamlfmt claims the
  new workflow, and actionlint reads it
- `a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`

No claim is new: each decision below applies one of these to Rollway,
as flume's chore applies them to flume.

## Goals / Non-Goals

**Goals:**

- Each landing on `main` is published by timber and followed, through
  the one step of timber's action, with no step of Rollway's own around
  it.
- timber's policy lists the job's identity as its signer `main`, so each
  claim that the job signs verifies under it.
- Cases of `nix:test` hold the workflow and the signer, so a rename of
  one without the other, or a step of Rollway's own, fails before it
  lands.

**Non-Goals:**

- An installation of Rollway, such as a GitHub release that follows a
  channel, and any channel's policy. The policy declares none, so
  `timber follow` moves nothing until a change declares one. An
  installation needs a credential, which is the person's to give.
- The registration of Rollway's repository with the drive, which a
  connected host makes
  (`a-connected-host-registers-the-repositories-its-configuration-gives-each-drive@314bfa633e40`).
- A gate that runs the cases. `nix:test` is in `check-fast`, run by
  hand, as `.config/sluice.toml` and the person's ruling of 2026-12-03
  keep every test out of a gate.

## Decisions

### 1. A workflow of its own, `release`, with one job `publish`

`.github/workflows/release.yml`, named `release`, runs on each push to
`main` and on no other event. Its one job, `publish`, runs on
`ubuntu-latest`.

- timber's listing of a signer names one workflow on one ref
  (`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`), so
  a workflow of its own, with one job, keeps the signer's identity to
  the job that publishes.
- The name is crew's and flume's, `release.yml`. Boomdrive's is
  `publish.yml`, as the action's README names it. The chore's words name
  Rollway's release workflow, so the name is `release`.
- The workflow's own `permissions` are `contents: read`, so a job added
  later is granted nothing unless it names it.

### 2. One step, `boomdrivedev/timber-action@v1`

The job's one step is `uses: boomdrivedev/timber-action@v1`, as the
person said. `v1` is the action's major tag, at `233f1f4` with `v1.0.0`.
timber-action is the family's own, so its major tag is taken as the
family's other workflows take it, rather than pinned by commit.

The job has no checkout, no Nix, no proto, no login and no `run:` step.
The action does each of these
(`timbers-action-is-a-github-marketplace-action@07cf4261eb5d`).

### 3. The registry and the drive are the organization's variables

`registry: ${{ vars.TIMBER_REGISTRY }}` and
`drive: ${{ vars.TIMBER_DRIVE }}`. The organization `boomdrivedev` holds
both for every repository, `ghcr.io/boomdrivedev/timber` and the
family's drive, and Rollway's repository reads both. crew, Boomdrive and
flume read them so. The action's other inputs keep their defaults: the
signer `main`; the registry's login by `github.actor` and the job's
`GITHUB_TOKEN`; no credential, since the policy declares no
installation.

### 4. The job's permissions and its concurrency

- `contents: write` lets timber push each version's tag.
- `id-token: write` lets timber sign the publish and each move as `main`,
  and lets the cloud trade the token for a sync token of the drive's
  timber store
  (`a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@d49745a67d91`).
  `publish` is the only job of the workflow, so the only one granted it.
- `packages: write` lets the job's own token push to GitHub's registry
  (`the-registry-store-on-githubs-registry-asks-to-pull-and-push@90dc0c3ae2dd`).
- The concurrency group `timber-publish`, with
  `cancel-in-progress: false`, runs one publish at a time, so each
  version is named from the one before it. Where GitHub replaces a
  pending run with a later push's, that publish names a version from
  every commit since the newest tag.

### 5. The policy's signer and acceptance

`.config/timber.toml` gains:

```toml
[signers.main]
workflow = "https://github.com/boomdrivedev/rollway/.github/workflows/release.yml@refs/heads/main"
kinds = ["provenance", "promotion"]

[acceptance]
require = [{ kind = "provenance", signers = ["main"] }]
```

The listing is one workflow on one ref
(`timber-signs-in-a-ci-job-by-its-workflow-identity@e93c0bf8dc9e`).
`main` signs the provenance of each version that it publishes and each
move that the policy makes, and a version is accepted on its provenance
by `main`. crew's, Boomdrive's and flume's policies list their signer
and their acceptance the same way. The comment that said that the signer
comes with main's job now says who signs and what accepts a version.

### 6. The cases of `nix:test`

Rollway holds its release in the flake's cases, which read TOML and text
with no other tool (`rollway-declares-what-timber-releases`, decision
6). So the workflow's cases are cases of `nix:test` too, and Rollway
gains no check script.

- `nix/tests/release.nix` reads `.github/workflows/` by
  `builtins.readDir`, and `release.yml` line by line, as yamlfmt lays it
  out, as flume's `nix/tests/release.nix` does. It reads each `.sh` file
  of the tree too, found by `builtins.readDir` outside the hidden
  folders and `target/`, and the root's `moon.yml`, so the scenario "The
  workflows, the scripts and the tasks" that the spec has held since
  `rollway-is-versioned-by-timbers-publish` is a case at last. One
  function, `findings`, takes the workflows, the scripts and the root's
  `moon.yml` with their text, and gives a line for each break, naming
  the file: a workflow other than `release.yml`; a line of a workflow or
  a script, other than a comment, that runs git-cliff, `git tag` or
  `gh release`, pushes a `refs/tags/` ref or names `set-version`; a root
  task `versions` or `release`; in `release.yml`, an event other than
  the push to `main`, the workflow's own permissions other than
  `contents: read`, a job other than `publish`, its permissions other
  than the three, its concurrency other than `timber-publish` with none
  cancelled, its steps other than the one `uses` with its two inputs,
  and a line that holds `run:`. Its cases run `findings` on the tree,
  which must give nothing, and on copies that plant each break of the
  spec's scenarios, which must name it.
- `nix/tests/policy.nix` gains a function, `signing`, that takes the
  policy and the names of the workflows that the tree holds, and gives a
  line for each break of the signer, naming its table: no
  `[signers.main]`; another listing; kinds that leave out `provenance`
  or `promotion`; no `[acceptance]` that requires a `provenance` of
  `main`; and a listing whose file the tree does not hold, naming that
  file. Its cases plant each break of the spec's scenarios.
- `nix/tests/default.nix` adds `./release.nix` to `test`, and
  `nix/moon.yml` adds `/.github/workflows/**/*`, `/**/*.sh` and
  `/moon.yml` to `test`'s inputs
  (`a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`).

- Not taken: a script `check-release.sh` in a root task, as flume's
  `root:release` is. Rollway removed its `check-release.sh` with
  `rollway-is-versioned-by-timbers-publish`, and its policy's case is in
  `nix:test` already.
- Not taken: a YAML parser. nix reads no YAML, and the case would need a
  tool from the shell. yamlfmt lays out each workflow, so a line read
  holds what the workflow says.

### 7. actionlint reads the workflows

`treefmt.nix` enables treefmt-nix's actionlint, which reads each file of
`.github/workflows/`, as flume's `treefmt.nix` does. yamlfmt lays the
workflow out and reads none of its keys; actionlint fails a key that
GitHub does not know, a permission that it does not know and an
expression that does not parse, in `root:format`, which the gate
requires. The case of decision 6 holds what the workflow says; actionlint
holds that GitHub can read it.

### 8. The words of the tree

- The README's Installing section says that the workflow `release` runs
  timber's publish through timber's action at each push to `main`, in
  place of the sentence that timber's publish does not run for Rollway
  yet.
- `CLAUDE.md`'s Releases section says that the workflow `release`
  publishes each landing through timber's one action, signed as `main`.
  Its `check-fast` row says that the flake's test holds Rollway's
  workflow and its signer too.
- `.config/timber.toml`'s comments say who signs and what accepts a
  version.
- The workflow's comments say what the job does and why each
  permission, naming the claims by name, in the form of flume's.

## Risks / Trade-offs

- [Rollway is not registered with the drive that `TIMBER_DRIVE` names]
  → The cloud refuses the sync token, and the publish fails with
  timber's words. A connected host registers Rollway, as it does each
  repository of its drives.
- [timber-action v1.0.0 installs timber `0.18.0`, which does not reach
  the drive's store from a job] → The action's README says so: the
  publish pushes the version's tag, and keeps its publish's and its
  follows' records in the run's own store, so the drive's channels do
  not move. A later release of the action under `v1` carries the sync,
  and the workflow takes it with no change.
- [`v1` moves to a later release of the action] → The person chose the
  major tag. A release of the action that breaks the publish fails the
  job, and timber's words name the failure.
- [A push of `main` that sluice did not land] → timber refuses the head,
  and the job fails with its words
  (`publish-refuses-a-revision-that-has-not-landed@329d2bd44846`).
- [The case reads the workflow's text, not its meaning] → A workflow
  laid out another way fails the case, and the change that lays it out
  so changes the case too. yamlfmt lays out each workflow one way.

## Migration Plan

The workflow runs once it lands on `main`. The first push to `main`
after it is timber's first publish of Rollway, at the version that the
commits since `v0.2.2` that touch the component's paths call for. To
roll back, a change removes `release.yml` and the policy's signer; the
tags that the job made stay.

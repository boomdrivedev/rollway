# Verify

The change `rollway-releases-through-timbers-action` holds on
`chore/rollway-releases-through-timbers-action` at `1fa82ee`, against
`bolt/rollway-publishes-through-timbers-action` at `b9cc0cc`. It is
ready to archive.

## The checks

`sluice exec bolt/rollway-publishes-through-timbers-action`, run once
with no command, ran the checks that the head touches against the bolt:

```
Tasks: 3 completed
passed: 3 tasks
recorded 3 results under their keys for 1fa82ee
```

The tasks were `nix:lint`, `nix:typecheck` and `root:format`. Before
that, `sluice exec main -- moon run :#check-static nix:test root:changes root:specs`
passed all 19 tasks of the gate's layer and the three fast tasks that
the change touches.

The spec's scenarios name `nix:test`, and no gate runs a test. So it
ran by itself through sluice, as `CLAUDE.md` says:
`sluice exec bolt/rollway-publishes-through-timbers-action -- moon run nix:test root:changes root:specs`
gave `nix: test: every case holds`, `changes: 1 open, each valid` and
`Totals: 14 passed, 0 failed`.

The cases were checked to fail: with `release.yml`'s step at
`timber-action@v2`, a second workflow `ci.yml` and a script that runs
`git tag`, `nix:test` named each, and the cases that plant those breaks
reported that they planted nothing.

## OpenSpec

- `openspec instructions apply --change rollway-releases-through-timbers-action --json`
  gives `state: all_done`, with 6 of 6 tasks complete.
- `openspec validate rollway-releases-through-timbers-action --strict`
  gives `Change 'rollway-releases-through-timbers-action' is valid`.

## The tasks

| task | what holds it |
|---|---|
| 1.1 | `.github/workflows/release.yml` is named `release`, runs on a push to `main` alone, with its own permissions `contents: read` and one job `publish` on `ubuntu-latest`, granted `contents: write`, `id-token: write` and `packages: write`, in the group `timber-publish` with `cancel-in-progress: false`. Its one step is `boomdrivedev/timber-action@v1` with the registry and the drive by `vars.TIMBER_REGISTRY` and `vars.TIMBER_DRIVE`. `treefmt.nix` enables actionlint, and `treefmt -v` shows actionlint and yamlfmt reading the workflow. `root:format` passes. |
| 1.2 | `nix/tests/release.nix`'s `findings` reads the workflows, the tree's `.sh` files and the root's `moon.yml`, and has a case for the tree and one for each break of the two scenarios. `nix/tests/default.nix` adds it to `test`, and `nix/moon.yml` adds the workflows, `/**/*.sh` and `/moon.yml` to `test`'s inputs. `nix:lint`, `nix:test` and `root:format` pass. |
| 2.1 | `.config/timber.toml` lists `[signers.main]` as the workflow release on `refs/heads/main`, of the kinds `provenance` and `promotion`, and its `[acceptance]` requires a `provenance` of `main`. Its comments say who signs and what accepts a version. `root:format` passes. |
| 2.2 | `nix/tests/policy.nix`'s `signing` runs in "The policy has no finding", with a case for each break of the scenarios "Another signer, or no acceptance" and "No workflow at the signer's listing". `nix:lint` and `nix:test` pass. |
| 3.1 | The README's Installing section names the workflow `release` and `boomdrivedev/timber-action@v1`. `CLAUDE.md`'s Releases section names the workflow and the signer `main`, its `check-static` row names actionlint, and its `check-fast` row says that the flake's test holds the signer and the workflow. `root:format` passes. |
| 4.1 | `root:changes` and `root:specs` pass before the archive; the archive's commit runs them again. |

## The spec

`versioning`:

- **The tree makes no version and no tag.** "The workflows, the scripts
  and the tasks" holds: the case
  `The workflows, the scripts and the tasks have no finding` reports
  nothing. "A second workflow, and a workflow, a script or a task that
  tags" holds: the cases `A second workflow`, `A workflow that tags`,
  `A workflow that pushes a tag`, `A workflow that makes a GitHub release`,
  `A workflow that runs git-cliff`, `A workflow that sets a version`,
  `A script that tags` and `A task release` each find their line.
- **The workflow release publishes each landing through timber's
  action.** "The workflow as it lands" holds by the same case. "A
  workflow with another event, job or step" holds: the cases
  `A workflow on a pull request too`, `A workflow that may write`,
  `A second job`, `A job with no identity token`,
  `A publish that cancels`, `Another ref of the action` and
  `A step of its own` each find their line.
- **timber's policy lists the workflow release as its signer main.**
  "The signer as it lands" holds: `The policy has no finding` reports
  nothing. "Another signer, or no acceptance" holds: `No signer`,
  `A signer that lists ci.yml`, `A signer on the branch release`,
  `A signer that makes no move` and `No acceptance` each find their
  line. "No workflow at the signer's listing" holds:
  `No workflow at the signer's listing` finds its line.

## What waits outside the tree

- The first push to `main` after the bolt lands is timber's first
  publish of Rollway. It reaches the drive's timber store only where
  Rollway is registered with the drive that `TIMBER_DRIVE` names.
- timber-action v1.0.0 installs timber `0.18.0`, which keeps the
  publish's and the follows' records in the run's own store, as the
  action's README says: the job pushes the version's tag, and the
  drive's channels do not move until a release of the action under `v1`
  carries the sync.

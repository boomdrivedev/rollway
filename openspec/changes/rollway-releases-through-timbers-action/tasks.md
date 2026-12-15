# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its spec. Every command runs from the place's root,
through sluice, as `sluice exec main -- <command>`. Each comment that
this change writes says its point or names the claims it rests on, by
the names design.md gives.

## 1. The workflow

- [ ] 1.1 `.github/workflows/release.yml` is the workflow of design
  decisions 1 to 4: named `release`, on a push to `main` alone, its own
  `permissions` `contents: read`, one job `publish` on `ubuntu-latest`
  granted `contents: write`, `id-token: write` and `packages: write`, in
  the concurrency group `timber-publish` with
  `cancel-in-progress: false`, whose one step is
  `uses: boomdrivedev/timber-action@v1` with
  `registry: ${{ vars.TIMBER_REGISTRY }}` and
  `drive: ${{ vars.TIMBER_DRIVE }}`. Its comments say what the job does
  and why each permission, naming the claims by name. `treefmt.nix`
  enables actionlint, as design decision 7 says, with a comment that
  says what it reads. True when `moon run root:format` passes.
- [ ] 1.2 A new `nix/tests/release.nix` holds the spec `versioning`'s
  requirements "The tree makes no version and no tag" and "The workflow
  release publishes each landing through timber's action", as design
  decision 6 says: its function `findings` takes the files of
  `.github/workflows/`, the tree's `.sh` files and the root's `moon.yml`
  with their text and gives a line for each break, naming the file; its
  cases are `findings` of the tree, which reports each line it gives,
  and one case for each break that the scenarios "A second workflow, and
  a workflow, a script or a task that tags" and "A workflow with another
  event, job or step" name, each `findings` of a copy of the tree with
  that break, which reports a line where `findings` names no line of the
  file and the break. `nix/tests/default.nix` adds `./release.nix` to
  `test`, and `nix/moon.yml` adds `/.github/workflows/**/*`, `/**/*.sh`
  and `/moon.yml` to `test`'s inputs, its comment saying that the cases
  read the workflows, the scripts and the root's tasks. True when
  `moon run nix:lint nix:test root:format` passes.

## 2. The policy's signer

- [ ] 2.1 `.config/timber.toml` gains the `[signers.main]` and
  `[acceptance]` of design decision 5, and its comments say who signs
  and what accepts a version, in place of the comment that nothing
  publishes Rollway. True when `moon run root:format` passes.
- [ ] 2.2 `nix/tests/policy.nix` gains the function `signing` of design
  decision 6, which holds the policy to the requirement "timber's policy
  lists the workflow release as its signer main": the case "The policy
  has no finding" runs it on the tree's policy and the tree's
  workflows, and one case for each break that the scenarios "Another
  signer, or no acceptance" and "No workflow at the signer's listing"
  name reports a line where `signing` names no line of the break's table
  or file. True when `moon run nix:lint nix:test` passes.

## 3. The words of the tree

- [ ] 3.1 The README's Installing section says that the workflow
  `release` runs timber's publish through timber's action at each push
  to `main`, in place of the sentence that timber's publish does not run
  for Rollway yet; `CLAUDE.md`'s Releases section says that the workflow
  `release` publishes each landing through timber's one action, signed
  as `main`, and its `check-fast` row says that the flake's test holds
  Rollway's workflow and its signer (design decision 8). True when
  `moon run root:format` passes.

## 4. The change

- [ ] 4.1 The change validates and archives into the spec `versioning`.
  True when `moon run root:changes root:specs` passes before and after
  `openspec archive`.

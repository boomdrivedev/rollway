# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. Every command runs from the place's root. Each
comment that this change writes or rewrites says its point or names the
claims it rests on, by the names design.md gives, and none names `0.0.0`,
`set-version.sh`, a release workflow or a release commit as Rollway's.
Each task's check is its own; the verify stage runs the bolt's checks
once, after every task is done.

## 1. The tree makes no version and no tag

- [ ] 1.1 `.github/workflows/release.yml`, `set-version.sh`,
  `check-versions.sh` and `check-release.sh` are removed with `git rm`.
  `moon.yml` loses the tasks `versions` and `release` and their
  comments, and `.moon/workspace.yml`'s comment on `check-fast` names
  the root's format, specs and open changes alone (design decisions 4
  and 6; `versioning`'s "The tree makes no version and no tag"). True
  when `git ls-files .github` prints nothing,
  `git ls-files '*.sh'` prints `check-changes.sh`,
  `crates/rules/build-wasm.sh`, `crates/rules/test-wasm.sh` and
  `nix/check.sh` alone,
  `git grep -nE 'git-cliff|git tag|refs/tags/|gh release|set-version|check-versions|check-release|release workflow' -- moon.yml .moon '*.sh'`
  prints nothing,
  `devenv shell -- sh -c "moon query tasks 'project=root' | jq -r '.tasks.root | keys | join(\" \")'"`
  prints `changes format specs`, and
  `devenv shell -- treefmt --ci moon.yml .moon/workspace.yml` passes.

## 2. cliff.toml gives the notes and no release commit

- [ ] 2.1 `cliff.toml` keeps its `[changelog]` and `[git]` tables, drops
  its `[bump]` table and its `tag_pattern`, and names no `output`
  (design decision 5). Its opening comment says that timber's publish
  renders Rollway's notes under it, that timber's version rule gives the
  bump, the initial version and the prefix, and that Rollway takes no
  release commit since the file names no output, naming
  `a-versions-notes-are-rendered-by-the-version-rules-tool` and
  `a-release-commit-is-an-option-that-writes-only-git-cliffs-outputs`
  (`versioning`'s "cliff.toml is the template of Rollway's notes" and
  "Rollway takes no release commit"). True when
  `devenv shell -- treefmt --ci cliff.toml` passes,
  `git grep -nE '^\[bump\]|tag_pattern|^output' -- cliff.toml` prints
  nothing, `git ls-files CHANGELOG.md` prints nothing, and
  `devenv shell -- nix shell --inputs-from . nixpkgs#git-cliff -c git-cliff --config cliff.toml --unreleased`
  prints `## Unreleased`, then groups whose lines each name a subject
  and a link `https://github.com/boomdrivedev/rollway/commit/<id>`, with
  no `chore` subject and no `Co-Authored-By` line among them.

## 3. No manifest names a version

- [ ] 3.1 This branch holds the flake of the change
  `boom-gives-rollway-at-its-tags-version`, which reads no version from
  `Cargo.toml` (design decision 2). After `git fetch origin`, where
  `git grep -n workspace.package origin/bolt/rollway-is-released-by-timbers-publish -- flake.nix nix`
  prints nothing,
  `git merge --no-edit -m "chore(merge): take bolt/rollway-is-released-by-timbers-publish into change/rollway-is-versioned-by-timbers-publish" origin/bolt/rollway-is-released-by-timbers-publish`
  takes the bolt in; where it prints a line, the stage stops short with
  `flume needs --to planner`, saying that this change waits on
  `boom-gives-rollway-at-its-tags-version` on the bolt. True when
  `git grep -n workspace.package -- flake.nix nix` prints nothing.
- [ ] 3.2 `Cargo.toml`'s `[workspace.package]` holds `edition` and no
  `version`, and its comment says that no manifest names Rollway's
  version and that cargo records `0.0.0` in `Cargo.lock` for a crate
  with none, which nothing reads as Rollway's version, naming
  `no-file-of-a-tree-carries-a-version`. `crates/rollway/Cargo.toml`,
  `crates/rules/Cargo.toml` and `plugins/boomdrive/Cargo.toml` hold no
  `version` key, and `Cargo.lock` is left as it is (design decision 1;
  `versioning`'s "No manifest names Rollway's version"). True when
  `git grep -nE '^version' -- Cargo.toml crates/rollway/Cargo.toml crates/rules/Cargo.toml plugins/boomdrive/Cargo.toml`
  prints nothing, `git diff --exit-code -- Cargo.lock` passes,
  `devenv shell -- moon run rollway:typecheck`,
  `devenv shell -- moon run plugin:typecheck` and
  `devenv shell -- moon run nix:typecheck` pass, and
  `devenv shell -- treefmt --ci Cargo.toml crates/rollway/Cargo.toml crates/rules/Cargo.toml plugins/boomdrive/Cargo.toml`
  passes.

## 4. The words of the tree

- [ ] 4.1 The README's "Installing" section says that a version of
  Rollway is the name that git-cliff gives a landing of main in timber's
  publish, which tags the landed commit; that no file of the tree
  carries a version; that `rollway --version` names the revision and the
  build; and that timber's publish does not run for Rollway yet, so
  `v0.2.2`, whose GitHub release holds its binaries, stays the newest
  release. Its example installs the flake at `v0.2.2` and keeps
  `rollway --version` and its line (design decision 7). True when
  `git grep -nE 'set-version|check-versions|check-release|release commit|release\.yml|0\.0\.0|v0\.1\.0' -- README.md`
  prints nothing and `git grep -n 'rollway/v0.2.2' -- README.md` prints
  the example's line.
- [ ] 4.2 `CLAUDE.md`'s "Releases" section says, in place of its
  sentences on `release.yml`, `set-version.sh` and `0.0.0`, that each
  landing that changes Rollway is a version that git-cliff names in
  timber's publish, which tags the commit that main landed, that no file
  of the tree carries a version, and that `cliff.toml` is the template
  of the notes, naming
  `a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`
  and `no-file-of-a-tree-carries-a-version`; it keeps its sentence on a
  git pin and its hash. Its check table's `check-fast` row drops "the
  files that carry the version and the release workflow" (design
  decision 7). True when
  `git grep -nE 'set-version|release commit|release workflow|carry the version|0\.0\.0|release\.yml' -- CLAUDE.md`
  prints nothing and `git grep -n 'git-crates.nix' -- CLAUDE.md` prints
  the sentence on a git pin.

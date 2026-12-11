# Tasks

Work in the place on `chore/rollway-releases-its-command-line-by-tag`,
cut from `bolt/rollway-has-a-tagged-release` at `1f6bbec`. Every command
runs inside the devenv shell. The release's files are taken from
boomdrivedev/millpond at `bbe1a236`, and the flake's from
boomdrivedev/boom at `1cff1b1d`; each opening comment names that
revision and what differs for Rollway. No tag is made, nothing is pushed
and no workflow is run by hand: the release comes from the landing.

## 1. The files that carry the version

- [ ] 1.1 Add `set-version.sh`, millpond's, writing `Cargo.toml`'s `[workspace.package]` `version` and `Cargo.lock`'s entries with no `source`, `rollway` and `rollway-rules`, with `--files` listing the two files; and `check-versions.sh`, millpond's, holding each to `0.0.0` and the writer to its word on scratch copies (design 2). Add `root:versions` to `moon.yml`. Check: `moon run root:versions`.

## 2. The binary names its revision

- [ ] 2.1 Add `crates/rollway/build.rs` and `build/revision.rs`, millpond's, reading `ROLLWAY_REVISION` else the checkout's HEAD, and give `rollway --version` `rollway revision <commit>, built by <rustc> for <target>`; a test of `tests/binary.rs` holds it to the checkout's HEAD (design 3). Check: `moon run rollway:test`.

## 3. The release workflow

- [ ] 3.1 Add `cliff.toml`, millpond's, its addresses `https://github.com/boomdrivedev/rollway` (design 8).
- [ ] 3.2 Add `.github/workflows/release.yml`, millpond's: `landing`, `version`, `binaries` and `release` in the concurrency group `release`, its binaries job installing the Rust of `rust-toolchain.toml` with the job's target (design 4), building `-p rollway` and holding the binary's `--version` to the landing and its build, archiving `rollway-<system>.tar.gz` (design 1, 3). Check: `moon run root:format`.
- [ ] 3.3 Add `check-release.sh`, millpond's, for the binary `rollway`, failing a workflow that names `ROLLWAY_REVISION` or `--impure` (design 5); and `root:release` in `moon.yml`. Check: `moon run root:release`.

## 4. The flake

- [ ] 4.1 Add `flake.nix` and `flake.lock`, boom's, giving `rollway` and `default` for the three systems at the workspace version, with `nix/packages/rollway.nix` taking each git crate by the hash `nix/packages/git-crates.nix` holds and `ROLLWAY_REVISION` from the flake's source (design 6).
- [ ] 4.2 Add the moon project `nix`, boom's: `nix/moon.yml` with `lint`, `typecheck` and `test`, `nix/check.sh`, `nix/inputs.nix` and the cases under `nix/tests`; `devenv.nix` pinning nix and statix and giving `ROLLWAY_FLAKE_NIX`, `ROLLWAY_FLAKE_INPUTS`, `ROLLWAY_GIT_TREES` and `ROLLWAY_GIT_CRATES_CHECK`, and `devenv.yaml` taking sluice's tree at `v0.125.0` (design 7). Check: `moon run nix:lint nix:typecheck nix:test`.

## 5. What the repository says of it

- [ ] 5.1 `Cargo.toml`'s comment names the writer and the workflow; `README.md` says how a machine installs a release; `CLAUDE.md` names the project `nix` and says that each landing with a new version is released. Check: `moon run root:format`.
- [ ] 5.2 Propose to Boom the decision that Rollway is released as millpond is, with boom's flake, citing the claims of the design. Check: `boom show rollway-is-released-as-millpond-is` gives the version proposed.

## 6. The spec and the checks

- [ ] 6.1 `release-version` as this change gives it. Check: `moon run root:changes`.
- [ ] 6.2 The checks of the projects this change touches: `moon run rollway:format rollway:lint rollway:typecheck rollway:test nix:lint nix:typecheck nix:test root:format root:changes root:versions root:release`, through `sluice exec main`.

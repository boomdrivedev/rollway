# Verify

The change `rollway-declares-what-timber-releases` holds on
`change/rollway-declares-what-timber-releases` at `9c757b1`, against
`bolt/rollway-publishes-through-timbers-action` at `b5503d5`. It is
ready to archive.

## The checks

`sluice exec bolt/rollway-publishes-through-timbers-action`, run once
with no command, ran the checks that the head touches against the bolt:

```
Tasks: 16 completed (13 cached)
passed: 16 tasks (13 replayed)
recorded 3 results under their keys for 9c757b1
```

The tasks were `claude-code:format`, `claude-code:lint`,
`claude-code:typecheck`, `nix:lint`, `nix:typecheck`,
`plugin:format`, `plugin:lint`, `plugin:typecheck`, `rollway:format`,
`rollway:lint`, `rollway:typecheck`, `rules:format`, `rules:lint`,
`rules:typecheck`, `root:format` and `root:licenses`. `nix:lint`,
`nix:typecheck` and `root:format` ran. The others replayed their
recorded results.

The spec's scenarios name `nix:test`, and no gate runs a test. So it
ran once by itself through sluice, as `CLAUDE.md` says:
`sluice exec bolt/rollway-publishes-through-timbers-action -- moon run nix:test`
gave `nix: test: every case holds`. Its two warnings are about moon's
output cache, which sluice's sandbox does not let it write. They are not
failures of the check.

## OpenSpec

- `openspec instructions apply --change rollway-declares-what-timber-releases --json`
  gives `state: all_done`, with 7 of 7 tasks complete.
- `openspec validate rollway-declares-what-timber-releases --strict`
  gives `Change 'rollway-declares-what-timber-releases' is valid`.

## The tasks

| task | what holds it |
|---|---|
| 1.1 | `a48a04d` merges `62b3b95` (`v0.2.2^{commit}`, whose parent is `a54d6c0`) by the `ours` strategy, with the subject and the body that the task gives. `git merge-base --is-ancestor 62b3b95… HEAD` passes, `git diff --quiet a48a04d^1 a48a04d` passes, and `git describe --tags --abbrev=0 --match 'v*' HEAD` prints `v0.2.2`. |
| 2.1 | `.config/timber.toml` has one `[[component]]`, `rollway`, with `outputs = []`, the eight paths of decision 2 in that order, and `prefix = "v"`. It has no `projections`, no `[build.outputs]` and no top-level `outputs`. Its `[version]` gives the two bump keys and no other key. Its comments name the claims that the task names. `root:format` (treefmt) passes. |
| 2.2 | `nix/tests/policy.nix` reads the policy with `builtins.fromTOML`. Its function `findings` gives one line for each break. Its two lists are the spec's two lists of files. It reads a glob as timber does. It has one case for the tree's policy and one case for each break of the scenarios. `nix/tests/default.nix` adds it to `test`, and `nix/moon.yml` adds `/.config/timber.toml` to `test`'s inputs. `nix:test` and `nix:lint` pass, and so does `root:format`. |
| 3.1 | The opening comment of `cliff.toml` names `.config/timber.toml` as what gives the bump and the prefix. `cliff.toml` has no `[bump]`. |
| 3.2 | The opening comment of `flake.nix` names `v0.1.0` to `v0.2.2` as cargo's binaries on their GitHub releases. It says that a version after `v0.2.2` carries no binary. |
| 3.3 | The README's Installing section names `.config/timber.toml` and says which landings make a version. It says that a version after `v0.2.2` carries no binary and that a machine installs it from the flake at its tag. |
| 3.4 | The Releases section of `CLAUDE.md` names `.config/timber.toml` and `a-version-belongs-to-a-declared-component`. Its `check-fast` row says that the flake's test holds timber's policy for Rollway. |

## The spec

`versioning`, with the three requirements that it adds:

- **timber's policy declares Rollway as one component of no output.**
  The scenario "The component as it lands" holds: the case
  `The policy has no finding` reports nothing. The scenario "A policy
  that is not one component of no output" holds: the cases
  `No component`, `A second component`, `A component named cli`,
  `A component with an output`, `A component with another prefix` and
  `A task that builds an output` each find a line that names
  `[[component]]` with the component's name and the key, or that names
  `[build.outputs]`.
- **The component's paths are what a host takes of Rollway at its
  tag.** The scenarios "The files that a version is made from" and "The
  files that no host takes" hold: the lists of `policy.nix` are the
  scenarios' lists, and `findings` of the tree's policy is empty. Each
  file in the lists is in the tree. The paths cover what `flake.nix`
  reads: `self` for `rollway`, `./plugins/claude-code`, `./.prototools`,
  `./Cargo.lock` and `./nix/packages/*`. The scenario "Paths that leave
  out what a version is made from" holds: the cases
  `Paths with no crates`, `Paths with no nix`, `Paths with no plugins`
  and `Paths with every file` each name every file that falls on the
  wrong side.
- **timber's policy gives Rollway's bump.** The scenario "The bump as
  it lands" holds: the tree's `[version]` gives
  `features_always_bump_minor = true` and
  `breaking_always_bump_major = false`. The scenario "Another bump"
  holds: the cases `No bump`, `A breaking change that makes 1.0.0` and
  `A feature that bumps the patch` each find a line that names
  `[version]` and the key.

`nix:test` passes, so each case holds.

## Note

No commit of this change has a DCO `Signed-off-by` line. No commit in
the last 40 of `main` that is not a merge has one either. This is how
the repository works now, and it is not part of this change's spec.

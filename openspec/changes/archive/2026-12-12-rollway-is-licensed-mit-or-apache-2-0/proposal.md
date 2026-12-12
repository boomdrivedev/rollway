# Proposal

## Why

Each tool of the family is licensed MIT OR Apache-2.0, and each user
chooses one of the two licenses
(`each-tool-is-licensed-mit-or-apache-2-0@8a2fd4e35b19`). Rollway's tree
carries the MIT license alone, in `LICENSE`, under a copyright line that
names "boomdrivedev", which breaks
`each-tools-copyright-line-names-madswan-llc@f5f6a713e4c7`. No file of
Rollway's says that a contribution comes in with a Developer Certificate
of Origin sign-off (`a-contribution-comes-in-with-a-dco-sign-off@5e27eb48c1c2`).
No gate reads the licenses of the crates that Rollway's build takes, so
a crate under GPL-3.0, or a crate with no license, could bind Rollway's
license unseen (`a-tools-dependencies-leave-its-license-free@76620f367e51`).

boom made this change first, and boomdrive and headwater took it. This
change takes the same two license files, the same `deny.toml` list and
the same cargo-deny release, and the check is a task of its own,
`root:licenses`, as boomdrive's and headwater's are, so each crate's
`lint` stays clippy alone (`one-task-per-check@1c550fb50c1d`).

## What Changes

- `LICENSE` becomes `LICENSE-MIT`, the MIT license under the line
  `Copyright (c) 2026 MadSwan LLC`, 2026 the year of the tree's first
  commit; `LICENSE-APACHE` holds the Apache License, Version 2.0, as
  the Apache Software Foundation gives it. Both are boom's files byte for
  byte, and `treefmt.nix` excludes both by name.
- Each manifest states `MIT OR Apache-2.0`: the Cargo workspace's
  `license`, which `rollway`, `rollway-rules` and `rollway-boomdrive`
  take, and the `meta.license` of the flake's `rollway`, with `asl20`
  and `mit`.
- The README's license section names the two licenses and MadSwan LLC,
  and `CONTRIBUTING.md` states the Developer Certificate of Origin 1.1
  and `git commit -s`.
- cargo-deny, which the gates may use
  (`the-gates-use-cargo-deny-ast-grep-and-gitleaks@d190027a7162`), reads
  the license of each crate that the workspace's build resolves, for
  every target and every feature, dev-dependencies among them, against
  the list that `deny.toml` holds. `root:licenses` runs it and is tagged
  `check-static`, so the gate fails a crate whose license is not on the
  list, or which has none. devenv.nix pins cargo-deny 0.20.2, boom's,
  asserted of nixpkgs' build (`tools-at-their-pinned-versions@274efe1244ff`).

## Capabilities

### New Capabilities

- `dependency-licenses`: the gate fails a crate of Rollway's build whose
  license would bind Rollway's.

### Modified Capabilities

None.

## Impact

- `LICENSE` to `LICENSE-MIT`, `LICENSE-APACHE`, `README.md`,
  `CONTRIBUTING.md`, `CLAUDE.md`.
- `Cargo.toml` and each crate's `Cargo.toml`;
  `nix/packages/rollway.nix`.
- `deny.toml`, `moon.yml`, `.moon/workspace.yml`, `devenv.nix`,
  `treefmt.nix`.
- No change to Rollway's behavior, its store or its rules.
- Rollway has no `package.json`: the rules' WebAssembly test,
  `crates/rules/tests/wasm/*.mjs`, is run by bun from the shell and
  declares no package.
- `.claude/skills/openspec-*`, OpenSpec's own skills as the pinned
  openspec writes them, keep the `license: MIT` OpenSpec gives them.

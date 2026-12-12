# Tasks

Work in the place on `chore/rollway-is-licensed-mit-or-apache-2-0`, cut
from `bolt/rollway-is-licensed`. Every command runs inside the devenv
shell. The license files and `deny.toml` are boom's; the task
`root:licenses` is boomdrive's and headwater's.

## 1. The licenses and the manifests

- [ ] 1.1 `LICENSE` becomes `LICENSE-MIT`, the MIT license under the line `Copyright (c) 2026 MadSwan LLC`, and `LICENSE-APACHE` holds the Apache License, Version 2.0, each byte for byte boom's; `treefmt.nix` excludes both by name. Check: `moon run root:format`.
- [ ] 1.2 The Cargo workspace's `license` is `MIT OR Apache-2.0`, and `rollway`, `rollway-rules` and `rollway-boomdrive` take it with `license.workspace = true`; the `meta.license` of the flake's `rollway` lists `asl20` and `mit`. Check: `moon run rollway:typecheck rules:typecheck plugin:typecheck nix:lint nix:typecheck root:format`.

## 2. The licenses of Rollway's crates

- [ ] 2.1 devenv.nix puts cargo-deny 0.20.2 in the shell, asserted of nixpkgs' build. `deny.toml` lists the licenses that leave Rollway free, reads every target and every feature, and clarifies each LiveStore crate to Apache-2.0 by afterthought/livestore-contrib's `LICENSE`. `root:licenses` runs `cargo deny --locked --workspace check licenses` with `deny.toml`, `Cargo.toml`, `Cargo.lock` and each crate's and the plugin's `Cargo.toml` among its inputs, tagged `check-fast` and `check-static`. Check: `moon run root:licenses` passes, and fails with a copy of `deny.toml` that lists no `Unicode-3.0`.

## 3. The words

- [ ] 3.1 The README's license section names the two licenses and MadSwan LLC; `CONTRIBUTING.md` states the Developer Certificate of Origin 1.1 and `git commit -s`; `CLAUDE.md` and `.moon/workspace.yml` name `root:licenses` among the static tasks. Check: `moon run root:format`.

## 4. The spec and the checks

- [ ] 4.1 `dependency-licenses` as this change gives it. Check: `moon run root:changes`.
- [ ] 4.2 The checks of the projects this change touches: `moon run root:format root:licenses root:changes root:versions rollway:format rollway:lint rollway:typecheck rules:format rules:lint rules:typecheck plugin:format plugin:lint plugin:typecheck nix:lint nix:typecheck`, through `sluice exec main`.

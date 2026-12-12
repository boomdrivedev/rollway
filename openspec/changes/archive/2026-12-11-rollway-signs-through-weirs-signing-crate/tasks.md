# Tasks

Work in the place on `chore/rollway-signs-through-weirs-signing-crate`,
cut from `bolt/rollway-signs-through-weir` at `153872a`. Every command
runs inside the devenv shell. weir is taken at `86909aa4`, the landing of
`bolt/weir-signs-and-checks-a-persons-act` on weir's main.

## 1. weir at the landing that brought weir-sign

- [x] 1.1 Move each of weir's crates in `Cargo.toml` to `86909aa4`, add `weir-sign`, and make `ssh-key` a dev-dependency of `rollway` alone (design 1, 5). Check: `cargo check -p rollway --all-targets`.
- [x] 1.2 Move weir's revision and hash in `nix/packages/git-crates.nix` and add `weir-sign-0.0.0`, its hash `nix hash path` of the tree the devenv shell fetched. Check: `moon run nix:typecheck`.

## 2. Sign and check through weir-sign

- [x] 2.1 Cut `crates/rollway/src/sign.rs` to the namespace, the signed bytes and one `verify` in the namespace `rollway`, giving weir-sign's items under their names; the test keys in software implement weir-sign's `Keys` and `Signer` (design 2, 5).
- [x] 2.2 `rollway approve`, `send-back` and `drop` ask the signer to sign in `rollway`, and give weir-sign's words for a refusal; the tests of `ssh-keygen`'s arguments and of a key's fingerprint leave Rollway (design 3, 4, 6). Check: `moon run rollway:test`.
- [x] 2.3 The signature's table of cases answers in weir-sign's words: the snapshots of the keys of other types and of the signature with no user-presence flag. Check: `moon run rollway:test`.

## 3. The spec and the checks

- [x] 3.1 `member-answers` as this change gives it. Check: `moon run root:changes`.
- [x] 3.2 The checks of the projects this change touches: `moon run rollway:format rollway:lint rollway:typecheck rollway:schema-generated rollway:test rules:typecheck nix:lint nix:typecheck nix:test root:format root:specs root:changes`, through `sluice exec main`.

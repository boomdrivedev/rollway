# Proposal

## Why

Rollway holds its own code that makes and checks a member's signature of
an answer, in `crates/rollway/src/sign.rs`, and Boom holds another copy.
The design that made it named that cost
(`a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key`):
two copies keep two sets of faults. weir now gives the family one crate,
`weir-sign`, that signs a person's act with their security key through
`ssh-keygen` and checks that signature in the namespace its caller gives
(`weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace`). It
is on weir's main from the landing of
`bolt/weir-signs-and-checks-a-persons-act`, `86909aa4`. This change has
Rollway sign and check each answer through it, in the namespace
`rollway`, and drop its own copy.

## What Changes

- Rollway takes weir's crates at `86909aa4`, `weir-sign` among them. The
  crates that it took at `8bbaccff` are unchanged there.
- `crates/rollway/src/sign.rs` keeps only Rollway's part: the namespace
  `rollway` and the bytes that an answer signs, the RFC 8785 JSON of its
  event's arguments without `signature`. It gives weir-sign's key, signer,
  `ssh-keygen`, fingerprint and check to the commands and the sheet, and
  checks each signature with weir-sign's check in the namespace
  `rollway`.
- A refusal of a key or a signature says weir-sign's words. A key of
  another type `signs without showing its person present; a person's act
  takes sk-ssh-ed25519@openssh.com or sk-ecdsa-sha2-nistp256@openssh.com`,
  and a signature with no user-presence flag `does not show its person
  present`.
- `ssh-key` is only a dev-dependency of `rollway`, for the unit tests'
  keys made in software. `nix/packages/git-crates.nix` gives weir's new
  revision and its hash, and an entry for `weir-sign`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `member-answers`: the answer is signed and its signature checked
  through weir-sign in the namespace `rollway`, and a refusal of a
  signature with no user-presence flag says that it does not show its
  person present.

## Out of scope

- weir's main after `86909aa4`, which builds `weir-attach` from the
  published schemas. Rollway takes it in a change of its own.
- The check of the member's key against the drive's timber store, which
  a newer version of
  `a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key`
  proposes. No version of it binds work yet.
- A passkey's signature in OpenSSH's webauthn form, which weir-sign
  refuses.

## Impact

- `Cargo.toml`, `Cargo.lock` and `crates/rollway/Cargo.toml`: weir at
  `86909aa4`, `weir-sign`, and `ssh-key` as a dev-dependency.
- `crates/rollway/src/sign.rs`, `src/commands/answer.rs` and
  `src/commands/support.rs`, and three snapshots of the signature's table
  of cases.
- `nix/packages/git-crates.nix`.

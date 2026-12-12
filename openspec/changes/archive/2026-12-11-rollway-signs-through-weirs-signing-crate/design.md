# Design

## Context

Rollway signs a member's answer on the host with their security key, in
the namespace `rollway`, and checks the signature before it writes the
answer (`a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key`).
Its `sign.rs` held the code for both, as Boom's did for the namespace
`boom`. weir's `weir-sign` now holds that code once for the family, with
the namespace its caller's
(`weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace`):
its `SshKeygen` runs `ssh-keygen -Y sign -n <namespace> -f <key>` with
the caller's passphrase program and answers only a signature that its
check takes, and its `verify` checks the key's type, the namespace,
SHA-512, the key, the signature over the act and the user-presence flag,
in that order.

The claims that bind this change:
`a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key`,
`weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace`,
`a-tools-flake-takes-each-git-dependency-from-its-lock`,
`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`,
`wrong-input-is-one-table-of-cases-for-each-input` and
`no-credential-in-the-repository`.

## Decisions

### 1. weir at the landing that brought weir-sign

Rollway takes each of weir's crates at `86909aa4`, the landing of
`bolt/weir-signs-and-checks-a-persons-act`, one revision for all of them.
From `8bbaccff` to `86909aa4` the crates that Rollway already took,
`weir-resident`, `weir-attach`, `weir-instance`, `weir-bounded` and
`weir-schema`, have no change, and weir's workspace names LiveStore at the
same revision, `fc59ceea`. Not taken: weir's newest main, `966eb7f1`,
which also builds `weir-attach` from the published schemas. That moves
more than this change needs, and Rollway takes it in a change of its own.

### 2. sign.rs keeps the namespace and the bytes that are signed

Rollway's own part of a signature is the namespace, `rollway`, and the
bytes that an answer signs, the RFC 8785 JSON of its event's arguments
without `signature`. `sign.rs` keeps those, gives weir-sign's `Key`,
`Keys`, `Signer`, `SshKeygen`, `check_key_type`, `fingerprint` and
`signing_key` to the commands and the sheet under the names they used,
and has one `verify` that calls weir-sign's in the namespace `rollway`.
Each signer is asked to sign in `NAMESPACE`.

### 3. weir-sign's words

A refusal of a key or a signature says weir-sign's words: a key of
another type `signs without showing its person present; a person's act
takes …`, and a signature with no user-presence flag `does not show its
person present`. The other refusals' words are as Rollway's were. Not
taken: Rollway's own words for each of weir-sign's `Refusal` variants.
That keeps a second copy of the words, to keep in step with weir's
checks.

### 4. Rollway still checks the key's type and the signature

`rollway approve`, `send-back` and `drop` check the key's type before
they ask it to sign, and check the signature that the signer answers
before they write it, though weir-sign's `SshKeygen` does both. Both
checks are weir-sign's code. Rollway's requirements hold for each signer
a command is given, and the unit tests' signer, a key made in software,
checks nothing.

### 5. The unit tests' keys stay in Rollway

The unit tests sign with keys made in software at random, each a
security key that signs as an authenticator does, with the flags that a
test chooses, and keys of other types (`no-credential-in-the-repository`).
They are Rollway's test code, not code that signs a member's answer:
weir-sign's own keys in software are its unit tests' and not given to its
callers. `ssh-key` stays a dev-dependency for them, at the version
weir-sign takes.

### 6. Tests that weir-sign holds leave Rollway

The test of `ssh-keygen`'s arguments and passphrase variables, and the
test of a key's fingerprint and the key that a signature carries, are
weir-sign's tests now, of weir-sign's code. Rollway keeps the table of
cases of a signature, since a signature is an input Rollway reads
(`wrong-input-is-one-table-of-cases-for-each-input`), and its test that
the settings' key and passphrase program are the key the signer is asked
for.

## Risks

- weir-sign's `SshKeygen` refuses a signature that its check refuses with
  its own words, `the key's program wrote a signature that is refused:
  …`, before Rollway's own check runs. A member at the host reads those
  words where `ssh-keygen` signs with no touch.

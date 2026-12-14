# Proposal

## Why

A bolt's landing has a promotion policy, `auto` or `manual`, and a
manual bolt lands only at the head that an approver's signed approval
names (`a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed@0d07577fe5e1`).
Rollway keeps both, as `BoltPolicySet` and `BoltApproved` in the gate's
words (`a-stores-gate-records-use-the-gates-words@20787b37e249`).
boomdrive-cloud defines the two events in version 2 of Rollway's schema,
and `boomdrivedev/schemas` publishes version 2 as stable. Rollway's store
speaks version 1 alone, and no command of Rollway sets a policy or
approves a head, so sluice's gate has no approval to read
(`a-manual-branchs-submission-waits-outside-the-chain-until-an-approval-names-its-head`).

## What Changes

- `schema/v2/`: version 2 of Rollway's schema, byte for byte as the
  published copy holds it, and its Rust, written by weir's generator.
  The store speaks versions 1 and 2.
- Rollway's rules read `v2.BoltPolicySet` and `v2.BoltApproved` as acts,
  and version 2's three unit runs as version 1's. A bolt holds its own
  policy and its approvals. The rules set a policy only on an open bolt
  and never change a manual bolt's policy
  (`a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed@0d07577fe5e1`,
  item 4). They take an approval only of an open bolt whose own policy
  is not `auto`. Three new rules: `bolt-manual`, `policy-unchanged` and
  `bolt-auto`.
- The store's tables hold each bolt's policy, with who set it and when,
  and each approval, with its artifact, approver, time and signature.
- `rollway bolt policy <bolt> <auto|manual>`: a member, or an agent with
  `--place`, sets a bolt's policy, with no signature.
- `rollway approve --bolt <bolt> [--artifact <commit>]`: an approver
  approves one head of a bolt. The approval is signed and checked as a
  member's answer to a proposal is: by their security key, in the
  namespace `rollway`, checked with weir-sign before Rollway writes it.
  With no `--artifact`, the head is the revision at which the bolt's
  newest merged unit landed.
- A command names a bolt by its id, or by an open bolt's name, with
  `--repository` where open bolts of several repositories share it.
- Rollway reads the member from the key: the member whom the host's
  copy of the account's ledger holds the key for names the approver of
  each approval and the setter of a policy that no place sets
  (`rollway-keeps-the-members-key-in-its-own-settings@4396454e2f57`).
  No tool keeps a host's copy yet, so Rollway's reader of it refuses,
  saying so, and a host signs no approval until it holds one.
- `rollway plan` gives each bolt's policy and the artifact of its newest
  approval, with each approver of that artifact.
- The skill `using-rollway` teaches an agent to set a policy with its
  place, and that approving a bolt is a member's act.

## Capabilities

### New Capabilities

- `landing-policies`: a bolt's promotion policy and its approvals as
  Rollway's commands set them: `rollway bolt policy`, `rollway approve
  --bolt`, how a command names a bolt, how an approval is signed and
  checked, and how Rollway reads the member from the key through the
  host's copy of the ledger.

### Modified Capabilities

- `drive-store`: the store speaks versions 1 and 2 of the published
  schema, each example of its eighteen events reads as an act, and the
  tables hold each bolt's policy and approvals.
- `plan-rules`: a bolt's promotion policy and its approvals, judged
  against the plan as it stands.
- `plan-commands`: the plan gives each bolt's policy and its approved
  artifact.
- `browser-rules`: an act is an event of version 1 or 2.
- `claude-plugin`: the skill teaches a bolt's policy and its approval.

## Out of scope

- sluice's reader of Rollway's approvals, its check of each signature
  against the ledger, and its read of a bolt's own policy. Each is
  sluice's change, through its `Approvals` seam.
- An approval signed by a passkey on the drive's page, in OpenSSH's
  `webauthn-sk` form, and the page that sets a policy or shows an
  approval. Each comes with the page's change.
- The host's copy of the account's ledger. No tool keeps one yet, and
  the change that gives a host its copy changes Rollway's reader of it.
- A check of an answer's key against the ledger, and a passkey's
  signature read back. A member's answer takes neither yet, and the
  approval takes what the answer takes, through the same code.
- Retiring `v1.BoltHeld` and `v1.BoltReleased`. Version 1 is stable and
  keeps them, and the rules still judge them.
- A pin of `boomdrivedev/schemas`. The family has no form of the pin
  yet, and `schema/v2/` holds the published bytes, so the pin changes
  no file of it.

## Impact

- New: `schema/v2/` (six files), `crates/rollway/src/events/v2.rs`,
  `crates/rollway/src/ledger.rs`, the commands `bolt policy` and
  `approve --bolt`, and their unit tests.
- `crates/rollway/src/events/mod.rs`, written again by weir.
- `crates/rules`: the acts, the plan's bolt, the judge, the three rules,
  the generator of act sequences, and the table of cases.
- `crates/rollway/src/store/`: the versions spoken, the materializers
  and the tables.
- `crates/rollway/src/main.rs`, `commands/mod.rs`, `commands/support.rs`,
  `commands/plan.rs`, `commands/answer.rs`.
- `plugins/claude-code/skills/using-rollway/SKILL.md`.

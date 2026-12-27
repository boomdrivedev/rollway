# landing-policies Specification

## Purpose
How a bolt's promotion policy and its approvals are set with Rollway's commands: a member or an agent sets a bolt's policy, an approver approves one head of a bolt with a signature made and checked as a member's answer is, and Rollway records each in its store.

## Requirements

### Requirement: A member or an agent sets a bolt's promotion policy

`rollway bolt policy <bolt> <policy>` SHALL write one `v2.BoltPolicySet` of the bolt that it names, with the policy `auto` or `manual` and no signature, judged by Rollway's rules at the head of the host's copy of the store. Its `by` SHALL be the place that `--place` gives, 32 lowercase hexadecimal digits, else the member whom the host's copy of the account's ledger holds the key of Rollway's settings for. It SHALL take no `--key`.

#### Scenario: A member sets a bolt manual

- **WHEN** Rollway's settings name a key that the host's copy of the ledger holds for `member-7f3a`, and `rollway bolt policy the-bolt manual` is run on an open bolt with no policy
- **THEN** the store holds one `v2.BoltPolicySet` of the bolt, `manual`, by `member-7f3a`, the plan holds the bolt manual, and no key was asked to sign

#### Scenario: An agent sets a bolt's policy with its place

- **WHEN** `rollway bolt policy the-bolt manual --place 0af7651916cd43dd8448eb211c80319c` is run, with no key in Rollway's settings
- **THEN** the store holds one `v2.BoltPolicySet` of the bolt by `0af7651916cd43dd8448eb211c80319c`, and the ledger was not read

#### Scenario: A manual bolt set back to auto

- **WHEN** `rollway bolt policy the-bolt auto` is run on a bolt whose policy is manual
- **THEN** the command is refused under `bolt-manual`, and the store holds the events that it held before

#### Scenario: No place and no key

- **WHEN** `rollway bolt policy the-bolt manual` is run with no `--place`, and Rollway's settings name no key
- **THEN** the command is refused naming `--place`, the settings' `key` and the settings file, and nothing is written

#### Scenario: A place of no place's form

- **WHEN** `rollway bolt policy the-bolt manual --place p1` is run
- **THEN** the command is refused naming `p1`, and nothing is written

### Requirement: A command names a bolt by its id or an open bolt's name

A command that names a bolt SHALL take the id of a bolt of the plan, or the name of an open bolt, with `--repository` to choose among open bolts of several repositories that share the name. It SHALL refuse a bolt that names no bolt, and a name that open bolts of several repositories share with no `--repository`, naming the name and each repository, before it asks for a key or writes anything.

#### Scenario: A name that two repositories share

- **WHEN** `boomdrivedev/rollway` and `boomdrivedev/sluice` each hold an open bolt named `the-bolt`, and `rollway bolt policy the-bolt manual` is run
- **THEN** the command is refused naming `the-bolt`, `boomdrivedev/rollway` and `boomdrivedev/sluice`, and nothing is written

#### Scenario: The repository given

- **WHEN** the same command is run with `--repository boomdrivedev/sluice`
- **THEN** the store holds one `v2.BoltPolicySet` of `boomdrivedev/sluice`'s bolt

#### Scenario: A bolt by its id

- **WHEN** `rollway bolt policy <id> manual` is run with the id of an open bolt
- **THEN** the store holds one `v2.BoltPolicySet` of that bolt

### Requirement: An approver approves one head of a bolt

`rollway approve --bolt <bolt>` SHALL write one signed `v2.BoltApproved` of the bolt, with the head that `--artifact` gives, else the revision at which the bolt's newest merged unit landed, as its `artifact`, and the member whom the host's copy of the account's ledger holds the signing key for as its `approver`. Rollway's rules SHALL judge it at the head of the host's copy of the store before any key is asked. `--artifact` SHALL be a full commit id, 40 or 64 lowercase hexadecimal digits.

#### Scenario: A manual bolt approved at a head

- **WHEN** the host's copy of the ledger holds the approver's key for `member-7f3a`, and the approver approves a manual bolt with `--artifact` of a full commit id
- **THEN** the store holds one `v2.BoltApproved` of the bolt with that artifact and the approver `member-7f3a`, and the plan gives the bolt approved at that artifact by `member-7f3a`

#### Scenario: The head where the newest unit landed

- **WHEN** an approver approves a bolt with no `--artifact`, and two of its units merged, one after the other
- **THEN** the approval's artifact is the revision at which the second unit landed

#### Scenario: No head known

- **WHEN** an approver approves a bolt with no `--artifact`, and none of its units has merged
- **THEN** the command is refused naming `--artifact`, no key is asked to sign, and nothing is written

#### Scenario: A short commit id

- **WHEN** an approver approves a bolt with `--artifact 4e1f0a2`
- **THEN** the command is refused naming `4e1f0a2` and the form of a full commit id, no key is asked to sign, and nothing is written

#### Scenario: An approval of an auto bolt

- **WHEN** an approver approves a bolt whose policy is auto
- **THEN** the command is refused under `bolt-auto`, no key is asked to sign, and the store holds the events that it held before

### Requirement: The approver reads which earlier pieces start with the approval

Before the key signs, Rollway SHALL name to its holder each piece that was approved before and that starts with the approval, in the line with which an answer does. The JSON's `from_before` SHALL give them.

#### Scenario: Pieces from before

- **WHEN** nothing runs the plan, whose bolt holds two approved units that never started, and an approver approves a head of the bolt
- **THEN** the words told before the signature open with the line that names both units

### Requirement: The approver's key signs and Rollway checks the approval as it does an answer

The approval's `signature` SHALL be made and checked as a member's answer's is: by the security key of `--key`, else of Rollway's settings, in the namespace `rollway`, over the RFC 8785 JSON of the event's arguments without `signature`, with no store held while the key waits. Before the key signs, Rollway SHALL check the event as an answer's, and tell its holder the bolt, its repository, the artifact and the member. Rollway SHALL write it only where weir-sign's check takes it.

#### Scenario: The bytes that are signed

- **WHEN** an approver approves a bolt with a security key made in software
- **THEN** the event's signature verifies by that key, in the namespace `rollway`, over the RFC 8785 JSON of the event's arguments without `signature`, and the key's holder was told the bolt's name, its repository, the artifact and the member

#### Scenario: A key that is no security key

- **WHEN** an approver approves a bolt with `--key` naming a key whose public half is of the type `ssh-ed25519`
- **THEN** the command is refused naming `ssh-ed25519`, no signing program runs, and nothing is written

#### Scenario: A signature with no user-presence flag

- **WHEN** the key signs an approval with its user-presence flag unset
- **THEN** the command is refused saying that the signature does not show its person present, and nothing is written

### Requirement: Rollway reads the member from the key through the host's copy of the ledger

Where a command names a member, Rollway SHALL name the member whom the host's copy of the account's ledger holds the command's key for, and SHALL read no member from its settings or from an option. Where the copy holds the key for no member, the command SHALL be refused naming the key's fingerprint. Where the host holds no copy of its account's ledger, the command SHALL be refused saying so. Each refusal SHALL come before any key is asked to sign, with nothing written.

#### Scenario: A key that the ledger holds for no member

- **WHEN** an approver approves a manual bolt with a key that the host's copy of the ledger holds for no member
- **THEN** the command is refused naming the key's fingerprint, no key is asked to sign, and nothing is written

#### Scenario: A policy set with a key that the ledger holds for no member

- **WHEN** `rollway bolt policy the-bolt manual` is run with no `--place`, and the host's copy of the ledger holds the key of Rollway's settings for no member
- **THEN** the command is refused naming the key's fingerprint, and nothing is written

#### Scenario: A host with no copy of the ledger

- **WHEN** an approver approves a manual bolt on a host whose reader of the ledger is the host's own, and the host holds no copy of its account's ledger
- **THEN** the command is refused saying that the host holds no copy of its account's ledger, no key is asked to sign, and nothing is written

#### Scenario: Settings that name a member

- **WHEN** Rollway's settings file holds `member = "member-7f3a"` beside the key, and the settings are read
- **THEN** the read is refused naming the settings file and `member`, as a setting that the settings do not hold

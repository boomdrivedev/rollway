# landing-policies Specification

## Purpose
How a bolt's promotion policy and its approvals are set with Rollway's commands: a member or an agent sets a bolt's policy, an approver approves one head of a bolt with a signature made and checked as a member's answer is, and Rollway records each in its store.

## Requirements

### Requirement: A member or an agent sets a bolt's promotion policy

`rollway bolt policy <bolt> <policy>` SHALL write one `v1.BoltPolicySet` of the bolt that it names, with the policy `auto` or `manual` and no signature, judged by Rollway's rules at the head of the host's copy of the store. Its `by` SHALL be the place that `--place` gives, 32 lowercase hexadecimal digits, else the member whom the drive's ledger holds the key for that timber names on this computer. It SHALL take no `--key`.

#### Scenario: A member sets a bolt manual

- **WHEN** timber names a key that the drive's ledger holds for `member-7f3a`, and `rollway bolt policy the-bolt manual` is run on an open bolt with no policy
- **THEN** the store holds one `v1.BoltPolicySet` of the bolt, `manual`, by `member-7f3a`, the plan holds the bolt manual, and no key was asked to sign

#### Scenario: An agent sets a bolt's policy with its place

- **WHEN** `rollway bolt policy the-bolt manual --place 0af7651916cd43dd8448eb211c80319c` is run, and timber names no key
- **THEN** the store holds one `v1.BoltPolicySet` of the bolt by `0af7651916cd43dd8448eb211c80319c`

#### Scenario: A manual bolt set back to auto

- **WHEN** `rollway bolt policy the-bolt auto` is run on a bolt whose policy is manual
- **THEN** the command is refused under `bolt-manual`, and the store holds the events that it held before

#### Scenario: No place and no key

- **WHEN** `rollway bolt policy the-bolt manual` is run with no `--place`, and timber names no key
- **THEN** the command is refused naming `--place` and `timber init --key <file>`, and nothing is written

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
- **THEN** the store holds one `v1.BoltPolicySet` of `boomdrivedev/sluice`'s bolt

#### Scenario: A bolt by its id

- **WHEN** `rollway bolt policy <id> manual` is run with the id of an open bolt
- **THEN** the store holds one `v1.BoltPolicySet` of that bolt

### Requirement: An approver approves one head of a bolt

`rollway approve --bolt <bolt>` SHALL write one signed `v1.BoltApproved` of the form `rollway-act/1`. Its `artifact` SHALL be the head that `--artifact` gives, else the head that the bolt's branch has now, as flume gives it, and its `approver` the member who holds the key in the host's copy of the account's ledger. Rollway's rules SHALL judge it at the head of the host's copy of the store before any key is asked. `--artifact` SHALL be a full commit id, 40 or 64 lowercase hexadecimal digits.

#### Scenario: A manual bolt approved at a head

- **WHEN** the host's copy of the ledger holds the approver's key for `member-7f3a`, and the approver approves a manual bolt with `--artifact` of a full commit id
- **THEN** the store holds one `v1.BoltApproved` of the bolt with that artifact and the approver `member-7f3a`, and the plan gives the bolt approved at that artifact by `member-7f3a`

#### Scenario: The head that the branch has now

- **WHEN** an approver approves a bolt with no `--artifact`, and flume took main into its branch after its units merged
- **THEN** the approval's artifact is the commit where that take landed

#### Scenario: A head that flume does not say

- **WHEN** an approver approves a bolt with no `--artifact`, and flume does not say at which commit its branch stands
- **THEN** the command is refused naming `--artifact`, no key is asked to sign, and nothing is written

#### Scenario: Main being taken in

- **WHEN** an approver approves a bolt with no `--artifact`, and a take of main into its branch is under way, the first one too, where the branch still stands at its last landing
- **THEN** the command is refused, says that main is being taken in and to approve after it, names no `--artifact`, no key is asked to sign, and nothing is written

#### Scenario: No head known

- **WHEN** an approver approves a bolt with no `--artifact`, and none of its units has merged
- **THEN** the command is refused naming `--artifact`, no key is asked to sign, and nothing is written

#### Scenario: A short commit id

- **WHEN** an approver approves a bolt with `--artifact 4e1f0a2`
- **THEN** the command is refused naming `4e1f0a2` and the form of a full commit id, no key is asked to sign, and nothing is written

#### Scenario: An approval of an auto bolt

- **WHEN** an approver approves a bolt whose policy is auto
- **THEN** the command is refused under `bolt-auto`, no key is asked to sign, and the store holds the events that it held before

### Requirement: The approver reads which earlier units start with the approval

Before the key signs, Rollway SHALL name to its holder each unit that was approved before and that starts with the approval, in the line with which an answer does. The JSON's `from_before` SHALL give them.

#### Scenario: Units from before

- **WHEN** nothing runs the plan, whose bolt holds two approved units that never started, and an approver approves a head of the bolt
- **THEN** the words told before the signature open with the line that names both units

### Requirement: The approver's key signs and Rollway checks the approval as it does an answer

The approval's `signature` SHALL be made and checked as a member's answer's is: by the key of `--key`, else the key that timber names, in the namespace `rollway`, over the RFC 8785 JSON of the event's arguments without `signature`, with no store held while the key waits. Before the key signs, Rollway SHALL check the event as an answer's, and tell its holder the bolt, its repository, the artifact and the member. Rollway SHALL write it only where weir-sign's check takes it.

#### Scenario: The bytes that are signed

- **WHEN** an approver approves a bolt with a security key made in software
- **THEN** the event's signature verifies by that key, in the namespace `rollway`, over the RFC 8785 JSON of the event's arguments without `signature`, and the key's holder was told the bolt's name, its repository, the artifact and the member

#### Scenario: A key that is no security key

- **WHEN** an approver approves a bolt of a drive that an account names with `--key` naming a key whose public half is of the type `ssh-ed25519`
- **THEN** the command is refused naming `ssh-ed25519`, no signing program runs, and nothing is written

#### Scenario: A signature with no user-presence flag

- **WHEN** the key signs an approval with its user-presence flag unset
- **THEN** the command is refused saying that the signature does not show its person present, and nothing is written

### Requirement: Rollway reads the member from the key through the host's copy of the ledger

Where a command names a member, Rollway SHALL name the member whom the drive's ledger holds the command's key for, and SHALL read no member from a setting or from an option. Where the ledger holds the key for no member, or revoked it, the command SHALL be refused naming the key's fingerprint, or the drive's page as member-answers says. With no copy of the ledger, it SHALL be refused saying so. Each refusal SHALL come before any key is asked to sign, with nothing written.

#### Scenario: A key that the ledger holds for no member

- **WHEN** an approver approves a manual bolt of a drive with no cloud with a key that the host's copy of the ledger holds for no member
- **THEN** the command is refused naming the key's fingerprint, no key is asked to sign, and nothing is written

#### Scenario: A policy set with a key that the ledger holds for no member

- **WHEN** `rollway bolt policy the-bolt manual` is run with no `--place`, and the drive's ledger holds the key that timber names for no member
- **THEN** the command is refused naming the key's fingerprint, and nothing is written

#### Scenario: An approval in another member's name

- **WHEN** the store's log holds an approval of a bolt that names one member as its approver and that another member's key signed
- **THEN** the store passes it over under `act-not-counted`, and the bolt waits for its approval

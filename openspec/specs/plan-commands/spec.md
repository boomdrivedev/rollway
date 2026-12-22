# plan-commands Specification

## Purpose
Rollway's command line as each of its commands shares it: the drive that a command reads and writes, its answer as text or as JSON, how it refuses, and the plan of a drive as it stands.

## Requirements

### Requirement: A command takes its drive from --drive, else ROLLWAY_DRIVE, else local

Each command SHALL read and write the store of the drive that `--drive` names, else that `ROLLWAY_DRIVE` names, else the drive `local`, an empty value passed over. A drive that is not a drive's id SHALL refuse the command, naming the drive, before it reads or writes a store.

#### Scenario: The drive from the variable

- **WHEN** a command is given no `--drive`, with `ROLLWAY_DRIVE` set to `d1`, and then with `--drive` empty and `ROLLWAY_DRIVE` unset
- **THEN** the first reaches the drive `d1`, and the second the drive `local`

#### Scenario: A drive of no drive's form

- **WHEN** a command is given `--drive a/b`
- **THEN** it is refused naming `a/b`, and no store is opened

### Requirement: A command answers as text, or as JSON with --json

Each command SHALL print its answer to standard output as text for a person, or, given `--json`, as one JSON value. It SHALL exit 0 where it did what it was asked.

#### Scenario: The plan as JSON

- **WHEN** `rollway --json plan` is run on a drive whose plan holds one open bolt
- **THEN** it exits 0, and standard output holds one JSON value, which names the bolt

### Requirement: A refusal writes nothing and exits 1

A command that is refused SHALL write no event, SHALL give why on standard error, or as the JSON `{"refused": ...}` on standard output with `--json`, and SHALL exit 1. A refusal by Rollway's rules SHALL give the rule, its words and each change that it offers.

#### Scenario: A proposal that the rules refuse

- **WHEN** an agent proposes work for `boomdrivedev/rollway` with `--json`, while a proposal that covers `boomdrivedev/rollway` waits
- **THEN** it exits 1, standard output holds `refused` with the rule `repository-waits` and words that name the waiting proposal, and the store holds the events that it held before

### Requirement: The plan gives each repository's line of open bolts

`rollway plan` SHALL give, for each repository of the plan, its open bolts in the order of its line, each with its name, its goal, whether it is held, its policy, and each of its units with its name, its kind, its points, its state and the units that it waits for, by name. A policy SHALL be `auto`, `manual`, or the branch's where none is set, with its newest approval's artifact and each approver of it. It SHALL give each chore of the repository that is queued or started.

#### Scenario: Two open bolts and a chore

- **WHEN** a repository's line holds the open bolts A and B in that order, B held, and a chore of the repository is queued
- **THEN** the plan gives A, then B marked held, each with its units, and the chore under the repository's chores

#### Scenario: A manual bolt approved at its head

- **WHEN** the open bolt A is manual and approved at one head by `member-7f3a`, then at the same head by `member-91c2`, the open bolt B has no policy, and `rollway plan` is run, then `rollway --json plan`
- **THEN** the text gives A manual, approved at the head's short id by `member-7f3a` and `member-91c2`, and B under its branch's policy; the JSON gives A's `policy` `manual` and `approved` with the full artifact and both approvers, and B's `policy` and `approved` null

### Requirement: The plan gives each bolt's owner, and each unit its bolt's owner

`rollway plan` SHALL give each open bolt with its owner as the standing holds it: the member, or no owner, with where the owner came from and its intent. Where the standing holds no owner of the bolt, it SHALL say that Rollway recorded none. Each unit of a bolt SHALL give its bolt's owner as its own. Each chore SHALL give that Rollway records no owner for it.

#### Scenario: A bolt that a member owns

- **WHEN** `rollway --json plan` is run, and an open bolt's owner is member A from `intent`, naming an intent
- **THEN** the bolt gives A, `intent` and the intent as its owner, and each of its units gives the same owner

#### Scenario: A bolt with no owner and a bolt with none recorded

- **WHEN** `rollway plan` is run, and one open bolt has no owner from `drive` while the standing holds no owner of another
- **THEN** the first bolt gives no owner, from the drive's member for its repository, and the second gives that Rollway recorded no owner for it

#### Scenario: A bolt whose owner left

- **WHEN** `rollway plan` is run, then `rollway --json plan`, and an open bolt has no owner from `left`
- **THEN** the text gives the bolt no owner, as its owner left the account, and the JSON gives its owner's `member` null and `from` `left`

### Requirement: A read gives each act passed over with who took it, on which host, its rule and its words

Where a read gives an act that the store passed over, it SHALL give, in the store's order, the event's number and name, the proposal, bolt and unit that it is on, who took it, the client id of the copy that took it and whether that copy is this host's own, the rule and its words, as text and as `passed_over` of its JSON. Who took it SHALL be the place, the member, or the SHA-256 fingerprint of the key that the signature carries, as the event gives them.

#### Scenario: A hold passed over that another host took

- **WHEN** `rollway plan` is run, and then `rollway --json plan`, on a store whose order holds two `v1.BoltHeld` of one open bolt, the second by the member `m2`, committed by another host's copy
- **THEN** the text gives the second hold's number, `v1.BoltHeld`, the bolt by its name, the member `m2`, the other copy's client id, `bolt-held` and its words, and the JSON's `passed_over` gives the same, marked as no act of this host

#### Scenario: A signed act passed over names its key

- **WHEN** `rollway --json show` is run for a waiting proposal whose second `v1.ProposalChanged` numbered 1 the store passed over, signed by a member's key on this host
- **THEN** its `passed_over` gives that change with the SHA-256 fingerprint of the key that its signature carries, no place and no member, marked as an act of this host

### Requirement: The plan gives the acts passed over on bolts and units

`rollway plan` SHALL give, after the repositories, each act that the store passed over that is on no proposal: each event but `v1.ProposalMade`, `v1.ProposalChanged`, `v1.ProposalAnswered`, `v5.ProposalPartsSet` and `v5.PartAnswered`, in the store's order. It SHALL name each bolt and unit by its name where the plan holds it, else by its id. Where the store passed over no such act, it SHALL give none, and its JSON's `passed_over` SHALL be empty.

#### Scenario: A hold and a proposal passed over

- **WHEN** the store passed over a `v1.BoltHeld` of an open bolt and a `v1.ProposalMade`, and the plan is read
- **THEN** the plan gives the hold among its acts passed over, naming the bolt by its name, and gives nothing of the proposal

#### Scenario: No act passed over

- **WHEN** the plan is read, with `--json`, from a store that passed over no event
- **THEN** the text gives no act passed over, and the JSON's `passed_over` is empty

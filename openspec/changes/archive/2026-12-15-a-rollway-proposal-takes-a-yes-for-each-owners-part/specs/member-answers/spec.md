# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A member approves, sends back or drops a waiting proposal`
- TO: `### Requirement: A member approves, sends back or drops one part of a waiting proposal`

- FROM: `### Requirement: A yes names each unit that it makes or changes with its claims`
- TO: `### Requirement: A part's yes names each unit of the part that it makes or changes with its claims`

- FROM: `### Requirement: The sheet of an answered proposal checks its answer's signature`
- TO: `### Requirement: The sheet checks the signature of each answer that it gives`

## MODIFIED Requirements

### Requirement: A member approves, sends back or drops one part of a waiting proposal

`rollway approve`, `rollway send-back` and `rollway drop` SHALL each write one signed `v5.PartAnswered` for one part of the proposal that they name, judged by Rollway's rules at the head of the host's copy. The answer SHALL read the proposal's changes up to its last when the command read it, and SHALL carry the notes of `--notes`, empty where none are given.

#### Scenario: A yes

- **WHEN** a member approves a waiting proposal of one part that makes a bolt with two units, with `--notes "Yes."`
- **THEN** the store holds one `v5.PartAnswered`, approved, naming the part's owner and reading the proposal's last change, with the notes `Yes.`, and the plan holds the bolt open with its two units queued

#### Scenario: A proposal sent back

- **WHEN** a member sends one part of a waiting proposal of two parts back
- **THEN** the store holds one `v5.PartAnswered`, sent back, naming that part's owner and no unit, the proposal waits, and the plan stands as it stood

#### Scenario: The first yes of two parts

- **WHEN** a member approves member A's part of a waiting proposal of two parts, with `--part` naming A
- **THEN** the store holds one `v5.PartAnswered` of A's part, the answer says that the proposal waits on the other part, and the plan stands as it stood

### Requirement: A part's yes names each unit of the part that it makes or changes with its claims

A part's yes SHALL name each unit of the part that the proposal, at its last change, adds, changes or moves, each with the claims by version that the proposal gives it. A send back and a drop SHALL name no unit.

#### Scenario: A yes after a change

- **WHEN** a proposal of one part adds two units, each naming a claim, a change then sets one unit's points, and a member approves it
- **THEN** the yes reads that change, and names both units, each with its claim at the version that the proposal gives it

### Requirement: The sheet checks the signature of each answer that it gives

The sheet SHALL give a whole answer, and each part's newest answer, with what it answered, the changes that it read, its notes and the SHA-256 fingerprint of the key that signed it. It SHALL check the signature of each answer's event, read from the store's log, as Rollway checks it before a write, and SHALL say that it verifies, or why it does not.

#### Scenario: An answer that verifies

- **WHEN** a proposal whose one part a member approved with a security key is shown
- **THEN** the sheet gives the part approved, the key's fingerprint, and that the signature verifies

#### Scenario: An answer that does not verify

- **WHEN** a proposal is shown whose part's answer the store holds with a signature over other bytes
- **THEN** the sheet gives the answer, the key's fingerprint, and that the signature does not verify, saying why

## ADDED Requirements

### Requirement: A command names a part by its owner

An answer command SHALL answer the part that `--part` names by its owner's member id, or the part of no owner where `--part` is `none`. Where it gives no `--part`, it SHALL answer the proposal's one part. Where the proposal has several parts and `--part` names none of them, or is not given, the command SHALL be refused, naming each part's owner, before it asks for a key or writes anything.

#### Scenario: No part named of two

- **WHEN** a member approves a waiting proposal of member A's and member B's parts, with no `--part`
- **THEN** the command is refused naming A and B, no key is asked to sign, and the store holds the events that it held before

#### Scenario: The part of no owner

- **WHEN** a member approves a proposal of member A's part and a part of no owner, with `--part none`
- **THEN** the store holds one `v5.PartAnswered` whose `owner` is null

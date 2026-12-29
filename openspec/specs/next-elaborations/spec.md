# next-elaborations Specification

## Purpose
An intent's next elaboration as Rollway's planning object: the rules that judge its proposal and a member's answer to it, its state machine, and the table of Rollway's store that holds it.

## Requirements

### Requirement: An elaboration's proposal and its answer are acts that the rules judge

The rules SHALL read `v1.ElaborationProposed` and `v1.ElaborationAnswered` as acts, and judge each against the next elaborations as they stand, beside the plan and its proposals. A taken act SHALL leave the plan and the proposals as they stood, and a refused act SHALL leave the next elaborations as they stood too.

#### Scenario: An elaboration proposed beside a waiting proposal

- **WHEN** a next elaboration is proposed while a proposal waits
- **THEN** the rules take it, the elaboration waits, and the plan and the proposals are as they stood

### Requirement: A next elaboration has a subject and covers one or more intents

A next elaboration SHALL have a subject, what it is about in one line of 1 to 80 characters, and SHALL cover one or more intents, each by its version (`an-elaboration-covers-one-or-more-intents-and-curation-gathers-them`). An event of another form SHALL be refused where it is written. The standing SHALL give each next elaboration by its `elaboration`, `subject`, `intents`, `kind` and `state`.

#### Scenario: An elaboration of two intents

- **WHEN** a next elaboration of two intents is proposed, and none of either waits
- **THEN** the rules take it, and the standing gives it waiting, with its subject and both intents, each at its version

### Requirement: An intent has at most one next elaboration waiting

The rules SHALL take a proposed next elaboration only where its id names no next elaboration and no next elaboration that waits covers any of its intents, at any version. The refusal SHALL name each of its intents that has one waiting, and that one. The next elaboration that is taken SHALL wait, with its subject, its intents, its kind and its place.

#### Scenario: A second elaboration of a waiting intent

- **WHEN** a next elaboration of `members-sign-every-act@5e6f7a8b9c0d` waits, and one of `members-sign-every-act@0a1b2c3d4e5f` is proposed
- **THEN** the rules refuse it under the rule that an intent waits

#### Scenario: An elaboration of two intents, one of which waits

- **WHEN** a next elaboration of `members-sign-every-act` waits, and one of `a-drive-trusts-its-acts` and `members-sign-every-act` is proposed
- **THEN** the rules refuse it under the rule that an intent waits, in words that name `members-sign-every-act` and the elaboration that waits

#### Scenario: An id that names an elaboration

- **WHEN** a next elaboration is proposed under the id of one already proposed
- **THEN** the rules refuse it under the rule that an elaboration exists

### Requirement: An answer ends a waiting elaboration

The rules SHALL take an answer only on a next elaboration that waits, which it then leaves approved, sent back or dropped. They SHALL refuse an answer to no next elaboration, and to one that does not wait. Once it is answered, each of its intents SHALL be free for a new one.

#### Scenario: An elaboration answered twice

- **WHEN** a member approves a waiting next elaboration, and then drops it
- **THEN** the rules take the yes, and refuse the drop under the rule that an elaboration does not wait

#### Scenario: A new elaboration after a send back

- **WHEN** a member sends a next elaboration back, and a new one of the same intent is then proposed
- **THEN** the rules take both, and the new one waits

### Requirement: An answer names the elaboration as its member read it

Each answer to a next elaboration, a send back and a drop too, SHALL name it by `elaboration_hash`: the SHA-256, in 64 lowercase hexadecimal digits, of the RFC 8785 JSON of `format`, `rollway-elaboration/1`, `elaboration`, `subject`, `intents` in the order of its event, and `kind` as its event names it, with no version. The rules SHALL refuse an answer that names another, under the rule that an elaboration changed since it was read.

#### Scenario: The published hash

- **WHEN** the hash is made of the elaboration that `crates/rules/tests/starts/cases.json` gives under `elaborations`
- **THEN** it is the table's digest, whatever answer the elaboration has

### Requirement: A yes says what it starts, and no other answer does

A yes to a next elaboration SHALL hold in `starts` the digest of what it starts, and a send back and a drop SHALL hold null. An answer of another shape SHALL not count.

#### Scenario: A yes that names no start

- **WHEN** a member signs a yes whose `starts` is null, or a send back whose `starts` is a digest
- **THEN** it is passed over under `act-not-counted`, and the elaboration waits

### Requirement: What a yes starts is hashed as one object

What `starts` of a yes holds SHALL be the SHA-256, in 64 lowercase hexadecimal digits, of the RFC 8785 JSON, in UTF-8, of one object: `subject`, `intents`, `kind` and `repository`, `questions` and `answers` where the card had questions, `note` where the member wrote one, and no other key. `answers` SHALL be an empty object where each question was left empty. `intents` SHALL be a list, also of one, each `<name>@<version>`, in the order of the elaboration's own event.

#### Scenario: One intent and no question

- **WHEN** the digest is made of the subject `A faster checkout`, the intent `checkout-in-under-a-minute@7c41d0e2a9b3`, the kind `boomdrive/research@4` and the repository `acme/shop`
- **THEN** it is `9a10b92a57dbb8acfd772096099849468ca0840f43c5387836c4b670a4dc4ed6`

#### Scenario: A yes with a note

- **WHEN** the digest is made of the subject `Orders by phone`, the intent `the-shop-has-one-rule-on-phone-orders@9e02c4b7d1f3`, the kind `boomdrive/ruling@7`, the repository `acme/shop` and the note `Tell the baker first.`
- **THEN** it is `b91d480c8cc14de4f790d34af67202a5f332358c4fe25e6f953ddd1aa2ba5090`

#### Scenario: Another order of the intents

- **WHEN** the digest is made of an elaboration of two intents, and again with the two in the other order
- **THEN** the two digests differ

### Requirement: A start waits until each of its intents is accepted with its digest

Where one yes accepts several intents, each accept SHALL carry the same `starts`. The rules SHALL give, for an elaboration and the accepts that count, each of its intents that no accept holds, at that version, with the elaboration's digest. The elaboration starts only once there is none.

#### Scenario: The second intent's accept is missing

- **WHEN** an elaboration covers `refunds-reach-the-buyer@51f7d3e8a2c6` and `checkout-in-under-a-minute@7c41d0e2a9b3`, and the first alone is accepted with its digest
- **THEN** the start waits for `checkout-in-under-a-minute@7c41d0e2a9b3`

#### Scenario: An accept that carries no digest or another one

- **WHEN** the second intent is accepted with no `starts`, with another digest, or at another version
- **THEN** the start still waits for it

### Requirement: The next elaborations keep their shape after each taken act

After each act that the rules take, each intent SHALL have at most one next elaboration waiting, and no next elaboration SHALL leave the state that an answer gave it.

#### Scenario: Any sequence of taken acts

- **WHEN** any sequence of acts, elaborations' acts among them, is judged from an empty standing, each against what the acts before it left
- **THEN** after each act that the rules take, the next elaborations hold each of these properties

### Requirement: The store holds each next elaboration as the rules leave it

The store's table `next_elaborations` SHALL hold, for each next elaboration that the rules took, its id, its subject, its intents, its kind, its place, its state and when it was proposed, and, once answered, its notes, its signature and when it was answered. An event that the rules refuse in the store's order SHALL be passed over.

#### Scenario: Read back as written

- **WHEN** a next elaboration is proposed, and a member then approves it with notes
- **THEN** the table holds one row: the elaboration, approved, with its subject, its intents, its kind, its place, the notes and the signature

#### Scenario: Two hosts propose for one intent

- **WHEN** the store's order holds two `v1.ElaborationProposed` for one intent, each made on its own host
- **THEN** the table holds the first, waiting, and no row of the second, and `passed_over` holds the second event under `intent-waits`

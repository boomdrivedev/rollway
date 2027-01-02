# next-elaborations Specification

## Purpose
An elaboration as Rollway's planning object: the rules that judge its proposal, a member's answers to it, its starts, its ends, its name and its intents, its state machine, and the table of Rollway's store that holds it.

## Requirements

### Requirement: The events of an elaboration are acts that the rules judge

The rules SHALL read `v1.ElaborationProposed`, `v1.ElaborationAnswered`, `v1.ElaborationStarted`, `v1.ElaborationEnded`, `v1.ElaborationRenamed`, `v1.IntentJoined`, `v1.IntentLeft` and `v1.ElaborationSignalsRead` as acts, and judge each against the elaborations as they stand. A taken act SHALL leave the plan and the proposals as they stood, and a refused act SHALL leave the elaborations as they stood too (`rollway-keeps-each-elaborations-life-and-the-place-that-runs-it`).

#### Scenario: An elaboration proposed beside a waiting proposal

- **WHEN** an elaboration is proposed while a proposal waits
- **THEN** the rules take it, the elaboration waits, and the plan and the proposals are as they stood

### Requirement: A next elaboration has a subject and covers one or more intents

A next elaboration SHALL have a subject, what it is about in one line of 1 to 80 characters, and SHALL cover one or more intents, each by its version (`an-elaboration-covers-one-or-more-intents-and-curation-gathers-them`). An event of another form SHALL be refused where it is written. The standing SHALL give each by its `elaboration`, `subject`, `intents`, `kind`, `state` and `last_event`, and by `based_on`, `yes`, `host`, `signals`, `launch` and `ended` where it has them.

#### Scenario: An elaboration of two intents

- **WHEN** a next elaboration of two intents is proposed, and none of either waits
- **THEN** the rules take it, and the standing gives it waiting, with its subject and both intents, each at its version

### Requirement: A name is taken once under an intent

Any number of an intent's elaborations SHALL wait at once, each for its own answer. The rules SHALL refuse one whose name another has under one of its intents, matched by the intent's name at any version, while that other one waits or is open (`rollway-takes-each-elaboration-of-an-intent-with-its-own-answer`). They SHALL hold a new name, an intent that joins and one that opens again to the same. The words SHALL name the elaboration that has the name.

#### Scenario: Another name beside one that waits

- **WHEN** an elaboration of `refunds-reach-the-buyer` waits, and one of another name is proposed under that intent
- **THEN** the rules take it, and both wait

#### Scenario: One of two intents has the name

- **WHEN** an elaboration of `members-sign-every-act` waits, and one of the same name of `a-drive-trusts-its-acts` and `members-sign-every-act` is proposed
- **THEN** the rules refuse it under the rule that a name is taken, in words that name `members-sign-every-act` and the elaboration that waits

#### Scenario: An id that names an elaboration

- **WHEN** an elaboration is proposed under the id of one already proposed
- **THEN** the rules refuse it under the rule that an elaboration exists

### Requirement: An intent's first elaboration has one id

The id of an intent's first elaboration SHALL be the first 32 hexadecimal digits of the SHA-256 of `first-elaboration:<drive>:<the intent's name>`, so that one proposed twice is one. The rules SHALL give it, for the command line and for the module alike.

#### Scenario: The first elaboration of a published drive

- **WHEN** the id is made for the drive `7c9e6679-7425-40de-944b-e07fc1f90ae7` and the intent `refunds-reach-the-buyer` at any version
- **THEN** it is `9c978ff430463f2084c97610d0463ce5`

### Requirement: A yes opens an elaboration, and a no ends a proposed one

The rules SHALL take a yes to an elaboration that waits, to a closed one, which it opens again, and to an open one, which a member goes on with. They SHALL take a send back and a drop of a waiting one alone, which then ends for good. They SHALL refuse an answer to no elaboration, and any act on one that was sent back or dropped.

#### Scenario: A closed elaboration opened again

- **WHEN** a member closes an elaboration and signs a yes to it as it then stands
- **THEN** the rules take the yes, and the elaboration is open

#### Scenario: An elaboration answered twice

- **WHEN** a member approves a waiting elaboration, and then drops it
- **THEN** the rules take the yes, and refuse the drop under the rule that an elaboration does not wait

#### Scenario: A new elaboration after a send back

- **WHEN** a member sends an elaboration back, and a new one of the same name and intent is then proposed
- **THEN** the rules take both, and the new one waits

### Requirement: An elaboration starts only by what opened it last

`v1.ElaborationStarted` SHALL name its `cause`. The rules SHALL take the cause `yes` only where it is the newest yes, and no start and no end came after it; `intent` only for that intent's first elaboration, by its id on the store's drive, with no yes, start or end; and `send` only where the elaboration is closed and the entry is above the `boom_entry` of its end. A start SHALL end the start before it.

#### Scenario: A computer that comes back late

- **WHEN** a member closes an elaboration, and a start then comes that rests on the yes before the close
- **THEN** the rules refuse it under the rule that nothing opened the elaboration, and it stays closed

#### Scenario: A note sent after a yes opened it again

- **WHEN** a yes opened a closed elaboration, and a start comes by an entry of Boom's log after the close
- **THEN** the rules refuse it, also before that yes has its start

#### Scenario: An intent accepted while a proposed elaboration covers it

- **WHEN** a start by the intent names an elaboration that was proposed under another id than the intent's first
- **THEN** the rules refuse it, and the elaboration waits for its own yes

### Requirement: One act gives one launch of an elaboration

The id of an elaboration's launch SHALL be `lch-` and the first 32 hexadecimal digits of the SHA-256 of `elaboration:<drive>:<elaboration>:` and the start's cause: `yes:<sha256>`, `intent:<name>@<version>` or `send:<entry>`. The rules SHALL give it, for the command line and for the module alike.

#### Scenario: The launch of a published start

- **WHEN** the id is made for the drive `7c9e6679-7425-40de-944b-e07fc1f90ae7`, the elaboration `9c978ff430463f2084c97610d0463ce5` and the entry 10555
- **THEN** it is `lch-cf7779aa1b6e28f0a6ef0367ef0c7fdf`

### Requirement: An elaboration ends by a member, its intents or its kind

`v1.ElaborationEnded` SHALL close an elaboration that waits or is open, and the rules SHALL refuse the end of a closed one. They SHALL refuse the end by a kind whose launch is not the one that ran last, so that an older launch that ends late closes nothing. A yes made before the end SHALL start nothing after it. No other event and no time SHALL close one (`an-elaboration-stays-open-until-it-is-closed`).

#### Scenario: An older launch ends late

- **WHEN** an elaboration's second launch runs, and its kind ends it from the first
- **THEN** the rules refuse the end under the rule that a launch is not the last

### Requirement: An end by the intents says how the last one ended

An end by the intents SHALL hold `outcome`: `done`, `canceled` or `rejected`, how the intent ended that was the last to end in Boom's log. The standing SHALL give it with the end, so that whoever ends the elaboration's launch knows whether its later stages run: after a canceled or a rejected intent none does (`an-elaboration-stays-open-until-it-is-closed@8d209592d9d0`).

#### Scenario: The last intent was rejected

- **WHEN** an elaboration ends by its intents, with the outcome `rejected`
- **THEN** the rules take it, and the standing gives the elaboration closed, by its intents, with that outcome

### Requirement: A yes names the computer and the signals that go with it

`v1.ElaborationAnswered` SHALL hold `host`, the computer that the member picked or null, and `signals`, each `<key>#<n>`. The standing SHALL give the `host` of the elaboration's newest yes, which a start leaves, and SHALL keep each signal that a yes took along, once. The rules SHALL refuse an answer that names a signal twice, and SHALL pass over a send back or a drop that names one (`an-elaboration-stays-open-until-it-is-closed@8d209592d9d0`).

#### Scenario: A yes that names a computer

- **WHEN** a member says yes to an elaboration, and names a computer and two signals
- **THEN** the rules take it, and the standing gives the elaboration that computer and both signals

#### Scenario: A drop that takes a signal along

- **WHEN** a member drops an elaboration, and the answer names a signal
- **THEN** the answer does not count

### Requirement: A member leaves signals of an elaboration alone

`v1.ElaborationSignalsRead` SHALL keep its signals with the elaboration, as those of a yes, so that their words are new no more, and SHALL be the newest event about it. A signal that the elaboration holds already SHALL change nothing. The rules SHALL refuse one that names a signal twice, and one of an elaboration that was sent back or dropped, or that Rollway does not hold.

#### Scenario: A yes signed before a signal was left

- **WHEN** a member signs a yes, and a signal of the elaboration is left alone before that yes reaches the store
- **THEN** the rules refuse the yes under the rule that the elaboration changed since

### Requirement: An intent joins and leaves an elaboration

An intent that joins SHALL stand last in the elaboration's list, and the rules SHALL refuse one that it covers already. They SHALL refuse a member who takes off the last intent. A last intent that was rejected, which leaves with no member, SHALL leave, and the elaboration then ends by its intents.

#### Scenario: The last intent

- **WHEN** a member takes the one intent off an elaboration, and then that intent is rejected
- **THEN** the rules refuse the first under the rule that an intent is the last, and take the second

### Requirement: An answer names the elaboration as its member read it

Each answer to an elaboration, a no too, SHALL name it by `elaboration_hash`: the SHA-256, in 64 lowercase hexadecimal digits, of the RFC 8785 JSON of `format`, `rollway-elaboration/1`, `elaboration`, its newest `subject`, `intents` in its event's order with those that joined last, `kind` with no version, `based_on`, and `last_event`, the store's number of the newest event about it that the rules took. The rules SHALL refuse an answer that names another hash.

#### Scenario: The published hash

- **WHEN** the hash is made of the elaboration that `crates/rules/tests/starts/cases.json` gives under `elaborations`
- **THEN** it is the table's digest, whatever answer the elaboration has

#### Scenario: Two members press at once

- **WHEN** two members sign a yes to one elaboration as it stood before either
- **THEN** the first in the store's order counts, and the second is refused under the rule that an elaboration changed since it was read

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

### Requirement: The elaborations keep their shape after each taken act

After each act that the rules take, no two elaborations of one name under one intent SHALL wait or be open, no elaboration SHALL wait again once it left that state, and one sent back or dropped SHALL not change.

#### Scenario: Any sequence of taken acts

- **WHEN** any sequence of acts, elaborations' acts among them, is judged from an empty standing, each against what the acts before it left
- **THEN** after each act that the rules take, the elaborations hold each of these properties

### Requirement: The store holds each next elaboration as the rules leave it

The store's table `next_elaborations` SHALL hold each elaboration that the rules took, as the standing gives it, with its place and when it was proposed, the notes, the signature and the time of its newest answer, the place and the time of its newest start, and, while it is closed, when it closed. An event that the rules refuse in the store's order SHALL be passed over. A start that the rules take SHALL raise the position in flume's store by its `seq`, as a unit's start does.

#### Scenario: Read back as written

- **WHEN** a next elaboration is proposed, and a member then approves it with notes
- **THEN** the table holds one row: the elaboration, approved, with its subject, its intents, its kind, its place, the notes and the signature

#### Scenario: Two hosts propose one name for one intent

- **WHEN** the store's order holds two `v1.ElaborationProposed` of one name for one intent, each made on its own host
- **THEN** the table holds the first, waiting, and no row of the second, and `passed_over` holds the second event under `elaboration-name-taken`

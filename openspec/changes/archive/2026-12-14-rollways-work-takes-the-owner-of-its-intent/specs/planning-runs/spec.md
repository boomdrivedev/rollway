## ADDED Requirements

### Requirement: A brief gives the owner of each intent and of each due repository's new bolts

A brief SHALL give each intent that a claim serves with its owner: a member's id, or null for none. It SHALL give each due repository with the member whom the drive names for the repository's new bolts, or null where the drive names none. A brief that lacks an owner, or that gives an owner in another form than a member's id, SHALL be refused with words that name the field.

#### Scenario: A brief with its owners

- **WHEN** a brief gives an intent that a member owns, an intent with no owner, and a due repository whose new bolts the drive gives to a member
- **THEN** the brief reads, with each owner as it gives it

#### Scenario: An owner in another form

- **WHEN** a brief gives an intent's owner as empty text, and another brief gives a due repository with no owner field
- **THEN** each is refused with words that name the field, exit 1, and no store is opened

### Requirement: Each new bolt takes the drive's member, else the one owner of its intents

For each new bolt that the run proposes, the owner SHALL be the member whom the brief names for the bolt's repository, from `drive`. Where the brief names none, the owner SHALL be the one owner of the intents that the claims of the bolt's units serve, from `intent`, naming the first such intent. Where no such intent has an owner, or they have more than one owner, the bolt SHALL have no owner, from `intent`, naming no intent.

#### Scenario: The drive's member

- **WHEN** the brief names member A for the new bolts of a due repository, and the claim of a new bolt's unit serves an intent that member B owns
- **THEN** the bolt's owner is A, from `drive`, naming no intent

#### Scenario: The owner of the bolt's intents

- **WHEN** the brief names no member for a due repository, and the claims of a new bolt's two units serve an intent that member B owns and an intent with no owner
- **THEN** the bolt's owner is B, from `intent`, naming B's intent

#### Scenario: Intents of two owners

- **WHEN** the brief names no member for a due repository, and the claims of a new bolt's units serve an intent that member A owns and an intent that member B owns
- **THEN** the bolt has no owner, from `intent`, naming no intent

#### Scenario: A claim that serves no intent

- **WHEN** the brief names no member for a due repository, and a new bolt's one unit makes hold a claim that serves no intent
- **THEN** the bolt has no owner, from `intent`, naming no intent

### Requirement: The run writes each new bolt's owner with the act that proposes the bolt

The run SHALL write one `v4.BoltOwned` for each new bolt that it proposes, naming the bolt, its repository, its branch `bolt/<name>`, its owner, where the owner came from and its intent. It SHALL write it in the same commit as the `v1.ProposalMade` or the `v1.ProposalChanged` that proposes the bolt, after that event. The run SHALL set no owner of an open bolt. `.rollway-planning/proposed.json` SHALL name each owner that the run wrote.

#### Scenario: A proposal with a new bolt

- **WHEN** `rollway planning propose` runs on answers that put a claim of a due repository in a new bolt, and no proposal waits on the repository
- **THEN** one commit of the store holds the `v1.ProposalMade` and then one `v4.BoltOwned` of the new bolt, on the branch `bolt/<the bolt's name>`, and `.rollway-planning/proposed.json` names both events

#### Scenario: A new bolt that joins a waiting proposal

- **WHEN** a waiting proposal of `boomdrivedev/rollway` holds one change, and the answers put a claim of that repository in a new bolt
- **THEN** one commit of the store holds the `v1.ProposalChanged` numbered 2, which makes the new bolt, and then the bolt's `v4.BoltOwned`, and the change numbered 3 adds the unit in it

#### Scenario: A unit in an open bolt

- **WHEN** the answers put a claim of a due repository in an open bolt of the plan
- **THEN** the run writes no `v4.BoltOwned`, and the open bolt keeps the owner that it had

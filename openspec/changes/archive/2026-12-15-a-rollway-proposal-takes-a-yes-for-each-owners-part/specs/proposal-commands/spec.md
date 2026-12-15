# Spec Delta

## MODIFIED Requirements

### Requirement: An agent proposes from a draft

`rollway propose` SHALL read a draft, JSON, from the file that it names, else from standard input. It SHALL write one `v1.ProposalMade` that the draft gives, and its `v5.ProposalPartsSet` at change 0 with one part of no owner that holds every unit and each bolt that holds a unit, in one write, judged by Rollway's rules at the head of the host's copy. It SHALL answer the proposal's id and its sheet.

#### Scenario: A draft across two repositories

- **WHEN** an agent proposes a draft with a new bolt and its two units in `boomdrivedev/rollway` and a chore in `boomdrivedev/flume`, on standard input
- **THEN** the store holds one `v1.ProposalMade` that covers both repositories, with the bolt new, its two units in it and the chore in no bolt, each added, then one `v5.ProposalPartsSet` at change 0 whose one part of no owner names no intent, the bolt and the three units, and the answer names the proposal's id

### Requirement: The proposals that wait are listed

`rollway proposals` SHALL list each proposal that waits, each with its id, the repositories that it covers, how many units it adds, changes, moves and drops, why it is due, and each of its parts with its owner and its state. Given `--all`, it SHALL list every proposal, each answered one with its answer.

#### Scenario: A proposal answered and one that waits

- **WHEN** the store holds an approved proposal and a waiting one, and the proposals are listed, then listed with `--all`
- **THEN** the first list gives the waiting proposal alone, and the second gives both, the approved one marked approved

#### Scenario: A proposal of two parts

- **WHEN** a waiting proposal has member A's part, approved, and member B's part, sent back, and `rollway proposals` is run, then `rollway --json proposals`
- **THEN** the text gives the proposal's parts as A approved and B sent back, and the JSON gives its `parts` as A with the state `approved` and B with the state `sent-back`

## ADDED Requirements

### Requirement: The sheet gives each part of the proposal

`rollway show` SHALL give each part of the proposal at its last change, or at the change that its last answer read once it is answered: its owner, its intents, its bolts and units by name, its state, and its newest answer with whether it stands. A proposal that a whole answer answered SHALL draw no part.

#### Scenario: A proposal of two parts and a bolt in both

- **WHEN** a waiting proposal whose one new bolt holds a unit of member A's part and a unit of member B's part, A's part approved, is shown
- **THEN** the sheet gives A's part, approved, and B's part, waiting, each with its intents, the bolt and its own unit by name

#### Scenario: An answer that no longer stands

- **WHEN** a waiting proposal whose member A's part was approved at change 0, and whose change 1 then set the points of A's unit, is shown
- **THEN** the sheet gives A's part waiting, with its yes at change 0 marked as no longer standing

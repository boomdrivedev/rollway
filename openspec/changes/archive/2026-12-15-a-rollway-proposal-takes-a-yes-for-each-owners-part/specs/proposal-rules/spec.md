# Spec Delta

## MODIFIED Requirements

### Requirement: A send back or a drop ends a waiting proposal and leaves the plan

A whole answer's send back and drop SHALL end a proposal that waits, and SHALL leave the plan as it stood. Each repository that the proposal covered SHALL then be free for a new proposal. The rules SHALL refuse an answer, whole or of a part, to a proposal that does not wait, and an answer that names a change past the proposal's last.

#### Scenario: A proposal sent back

- **WHEN** a member sends a waiting proposal back, and a new proposal for one of its repositories is then made
- **THEN** the rules take both, and the plan stands as before the send back

#### Scenario: An answer past the last change

- **WHEN** a member answers a proposal of two changes, naming change 3
- **THEN** the rules refuse it under the rule that a change is unknown

## ADDED Requirements

### Requirement: A parts set holds the proposal's work at its last change

The rules SHALL take a proposal's parts set only where the proposal waits and the set follows its last change. Each part SHALL have its own owner, a member or none, name each bolt and unit once, and hold a unit. Each unit that the proposal touches SHALL be in a part, each unit that a part names SHALL be one that it touches, and each part's bolts SHALL be those that its units are in. The rules SHALL refuse any other set under the rule that parts differ.

#### Scenario: Two parts and a bolt in both

- **WHEN** a waiting proposal makes a bolt with two units, and its parts are set with member A's part holding one unit and member B's part holding the other, each part naming the bolt
- **THEN** the rules take it, and the proposal's parts are A's and B's, each with the bolt

#### Scenario: A set that follows an earlier change

- **WHEN** a waiting proposal holds two changes, and its parts are set as of change 1
- **THEN** the rules refuse it under the rule that parts differ

#### Scenario: A unit in no part

- **WHEN** a waiting proposal adds two units, and its one part names only one of them
- **THEN** the rules refuse it under the rule that parts differ

#### Scenario: A part's bolts that its units are not in

- **WHEN** a waiting proposal makes two bolts with a unit in each, and a part that holds one unit names both bolts
- **THEN** the rules refuse it under the rule that parts differ

#### Scenario: Two parts of one owner

- **WHEN** a waiting proposal's parts are set with two parts of member A
- **THEN** the rules refuse it under the rule that parts differ

### Requirement: Work that no part names is in the part of no owner

The parts of a proposal, as its change M leaves it, SHALL be those of its newest parts set at or before M. A unit that the proposal then touches and that no part names SHALL be in the part of no owner, so a proposal with no parts set has one part of no owner. A part SHALL hold the bolts that its units are in, and a part with no unit SHALL be no part.

#### Scenario: A proposal with no parts set

- **WHEN** a proposal is made with no parts set, and a member approves its part of no owner, naming each unit that it adds, changes or moves
- **THEN** the rules take it, and the plan changes as a whole yes would change it

#### Scenario: A unit that a change joins

- **WHEN** a waiting proposal's parts are member A's alone, and a change then changes the points of a queued unit that the proposal did not touch
- **THEN** the proposal has A's part and a part of no owner, which holds that unit

### Requirement: A part's answer names a part of the proposal and its units

The rules SHALL take a part's answer only where the proposal, as the change that the answer read leaves it, has a part of the answer's owner, and SHALL refuse it otherwise under the rule that a part is unknown. A part's yes SHALL name each unit of the part that the proposal then adds, changes or moves, with the claims that it gives it, and a part's send back or drop SHALL name none, else the rules SHALL refuse it under the rule that an answer's units differ.

#### Scenario: A part that the proposal does not have

- **WHEN** a waiting proposal's parts are member A's and member B's, and a member approves the part of member C
- **THEN** the rules refuse it under the rule that a part is unknown

#### Scenario: A yes that names another part's unit

- **WHEN** a member approves member A's part, naming a unit of member B's part beside each unit of A's part
- **THEN** the rules refuse it under the rule that an answer's units differ

### Requirement: A part's newest answer stands while the part is as it read it

A part's answer SHALL replace the part's answer before it. An answer that read change M SHALL stand at change K while the part's units and bolts, as K leaves them, are as M left them. A part SHALL be approved, sent back or dropped while its newest answer, a yes, a send back or a drop, stands, and SHALL wait on a member otherwise.

#### Scenario: A yes kept through another owner's new work

- **WHEN** member A's part is approved at change 0, and new work for member B then joins the proposal with a new parts set
- **THEN** A's part stays approved, and B's part waits

#### Scenario: A yes undone by a change to its part

- **WHEN** member A's part is approved at change 0, and a change then sets the points of a unit of A's part
- **THEN** A's part waits on a member

#### Scenario: A second answer of one part

- **WHEN** member A's part is approved, and a member then sends it back
- **THEN** the rules take both, and A's part is sent back

### Requirement: The plan changes at the answer that leaves every part with a yes or a drop that stands

A part's yes or drop that reads change K SHALL change the plan where each part of the proposal at K then has a yes or a drop that stands at K. The rules SHALL apply the proposal as K leaves it, all or none, and the proposal SHALL be approved. Where it does not apply, the rules SHALL refuse the answer and change nothing. An answer that leaves a part waiting or sent back SHALL change no plan and check none.

#### Scenario: The first of two yeses

- **WHEN** a waiting proposal has member A's and member B's parts, and a member approves A's part
- **THEN** the rules take it, the plan stands as it stood, and the proposal waits on B's part

#### Scenario: The last yes

- **WHEN** a waiting proposal has member A's and member B's parts, A's part is approved, and a member then approves B's part
- **THEN** the rules take it, the plan holds each bolt and unit of both parts as the proposal leaves them, and the proposal is approved

#### Scenario: A last yes after a unit has started

- **WHEN** a waiting proposal has member A's and member B's parts, A's part, which moves a queued unit, is approved, the unit then starts, and a member approves B's part
- **THEN** the rules refuse the yes under the rule that a unit is not queued, and the plan and the proposal stand as before the yes

#### Scenario: A yes whose other part changed

- **WHEN** a waiting proposal has member A's and member B's parts, A's part is approved at change 0, a change then sets the points of a unit of A's part, and a member approves B's part at change 1
- **THEN** the rules take it, the plan stands as it stood, and the proposal waits on A's part

### Requirement: A part's send back leaves the proposal waiting

A part's send back SHALL leave the proposal waiting and the plan as it stood. Each other part's answer SHALL stand as it stood, and each repository that the proposal covers SHALL stay in the proposal.

#### Scenario: One part sent back

- **WHEN** a waiting proposal has member A's and member B's parts, A's part is approved, a member sends B's part back, and a new proposal for one of the proposal's repositories is then made
- **THEN** the rules take the send back, A's part stays approved, B's part is sent back, and the rules refuse the new proposal under the rule that a repository waits

### Requirement: A dropped part's work stays out of the plan

The plan change SHALL leave out each unit that is in a dropped part: it SHALL make no unit that such a part adds, and leave each unit of the plan that it changes, moves or drops as the plan holds it. It SHALL make a new bolt only where the bolt holds a unit that the change adds or moves into it. Where each part is dropped, the proposal SHALL end dropped, and the plan SHALL stand as it stood.

#### Scenario: One part dropped and one approved

- **WHEN** a waiting proposal's member A's part makes a bolt with one unit, member B's part makes another bolt with one unit, A's part is approved and B's part is then dropped
- **THEN** the rules take the drop, the plan holds A's bolt and unit and neither B's bolt nor B's unit, and the proposal is approved

#### Scenario: Each part dropped

- **WHEN** a waiting proposal has member A's and member B's parts, A's part is dropped, and a member then drops B's part
- **THEN** the rules take it, the plan stands as it stood, and the proposal is dropped

#### Scenario: A unit that waits for a dropped part's unit

- **WHEN** a unit of member A's part waits for a unit of member B's part in their one bolt, A's part is approved, and a member drops B's part
- **THEN** the rules refuse the drop under the rule that a wait is unknown, and the plan and the proposal stand as before the drop

### Requirement: A whole answer is refused on a proposal with parts

The rules SHALL refuse a whole answer, `v1.ProposalAnswered`, to a proposal that holds a parts set or a part's answer, under the rule that a proposal has parts. They SHALL judge a whole answer to any other proposal as before.

#### Scenario: A whole yes of a proposal with parts

- **WHEN** a waiting proposal's parts are set, and a member approves it with a whole answer
- **THEN** the rules refuse it under the rule that a proposal has parts

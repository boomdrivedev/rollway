# Spec Delta

## MODIFIED Requirements

### Requirement: New work for a repository that waits joins its waiting proposal

For a due repository that a waiting proposal covers, the run SHALL write its new work as changes to that proposal, each new bolt and then each new unit, numbered from one past the proposal's last change, each naming the brief's place and no signature. It SHALL write all of one proposal's changes, their new bolts' owners and the proposal's parts set after them in one write.

#### Scenario: New work joins a waiting proposal

- **WHEN** a waiting proposal of `boomdrivedev/rollway` holds one change, and the answers put a claim of that repository in a new bolt
- **THEN** one commit of the store holds two new `v1.ProposalChanged` on that proposal, numbered 2 and 3: the new bolt, then the unit added in it, with the bolt's owner, and then the proposal's parts set at change 3

## ADDED Requirements

### Requirement: The run puts each unit in the part of each owner of its intents

The run SHALL put each unit that it proposes in the part of each owner of the intents that the brief gives for the claims that the unit names. A unit whose intents have no owner, or that has no intent in the brief, SHALL be in the part of no owner. Each part SHALL name its intents of its owner or of no owner, and each bolt that its units are in.

#### Scenario: Units of two owners in one bolt

- **WHEN** the answers put two units in one new bolt, the first making hold a claim that serves member A's intent and an intent with no owner, the second a claim that serves member B's intent
- **THEN** the parts are A's, with the first unit, A's intent, the intent with no owner and the bolt, and B's, with the second unit, B's intent and the bolt

#### Scenario: A unit of two owners' intents

- **WHEN** the answers give a unit that makes hold a claim that serves member A's intent and member B's intent
- **THEN** the unit is in A's part and in B's part

#### Scenario: A unit of no owner

- **WHEN** the answers give a unit that makes hold a claim that serves no intent
- **THEN** the unit is in the part of no owner

### Requirement: The run writes a proposal's parts with the act that makes it or joins work to it

The run SHALL write one `v5.ProposalPartsSet` for each proposal that it makes, at change 0, and for each waiting proposal that it joins work to, at the last change that it writes, in the same write as those acts and after them. A unit that the waiting proposal's newest parts set names SHALL keep its parts. `.rollway-planning/proposed.json` SHALL name each parts set that the run wrote.

#### Scenario: A proposal with its parts

- **WHEN** `rollway planning propose` runs on answers that put a claim of a due repository in a new bolt, and no proposal waits on the repository
- **THEN** one commit of the store holds the `v1.ProposalMade`, the bolt's `v4.BoltOwned` and the proposal's `v5.ProposalPartsSet` at change 0, and `.rollway-planning/proposed.json` names each of them

#### Scenario: Earlier units keep their parts

- **WHEN** a waiting proposal's parts set puts its one unit in member A's part, and the answers join a unit of member B's intent to it
- **THEN** the new parts set gives A's part with the earlier unit and B's part with the new unit

### Requirement: A sent-back part's new units are placed again

The walk SHALL take no claim as covered by a unit that a waiting proposal adds and that is in a part whose send back stands. Each claim that only such units covered SHALL ask where its unit goes, with each such part's owner, its units' names and the send back's notes. For each such claim that the answers place, the run SHALL drop each such unit that names it before it joins the new work.

#### Scenario: The walk asks again with the notes

- **WHEN** a waiting proposal's member A part, whose one unit makes hold a claim of a due repository, is sent back with the notes "Make it a unit of the parser's bolt.", and the walk runs
- **THEN** the walk asks where the claim's unit goes, giving A, the unit's name and the notes

#### Scenario: A sent-back part placed again

- **WHEN** the answers place that claim in an open bolt of the plan, and `rollway planning propose` runs
- **THEN** one commit of the store holds the drop of the sent-back unit, the new unit added in the open bolt, and the proposal's parts set, and A's part then waits on a member

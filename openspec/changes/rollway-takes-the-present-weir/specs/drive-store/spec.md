# Spec Delta

## ADDED Requirements

### Requirement: The tables hold the position and when each unit entered the plan

The store's tables SHALL hold the greatest `seq` of the unit runs in the store, those that the rules passed over among them, and 0 where no run carries one. They SHALL hold when each unit entered the plan: the time of the `v1.UnitAdded` that added it, or of the answer that approved the proposal which makes it. An answer that the rules passed over SHALL NOT change that time.

#### Scenario: The greatest number of a run

- **WHEN** the store takes runs of version 1, then runs of version 2 with `seq` 20, 131 and 44 in that order, some of which the rules pass over
- **THEN** the position is 0 after the runs of version 1, 20 after the next run, and 131 at the end

#### Scenario: When each unit entered

- **WHEN** a proposal is approved and answered again later, a member adds a unit, and another proposal is approved in two parts
- **THEN** the first proposal's unit entered at the first answer, the added unit at its adding, and the units of both parts at the last part's answer

## MODIFIED Requirements

### Requirement: The store speaks versions 1, 2, 4 and 5, and a bolt's hold and release name their maker

Rollway SHALL open each store speaking versions 1, 2, 4 and 5, each of which `marks.json` of the pinned copy marks stable, and naming `by` as the maker of `v1.BoltHeld` and `v1.BoltReleased`, as the cloud names them. The store SHALL refuse a commit that holds an event of another version, naming the store and the event, and SHALL hold nothing of that commit.

#### Scenario: A commit of another version

- **WHEN** the store `rollway_local` is given `v1.BoltHeld` and `v3.BoltHeld` in one commit
- **THEN** the commit is refused naming `rollway_local` and `v3.BoltHeld`, as a name that the cloud does not speak, and the store holds neither event

#### Scenario: The makers of the store's events

- **WHEN** the makers that Rollway gives at the opening of its store are read
- **THEN** `v1.BoltHeld` and `v1.BoltReleased` each name `by`, and no other event names a maker, `v2.BoltPolicySet`, `v2.BoltApproved`, `v4.BoltOwned` and each event of version 5 among them

#### Scenario: A policy and an approval in one commit

- **WHEN** the store `rollway_local` is given the first example of `v2.BoltPolicySet` and the first example of `v2.BoltApproved` in one commit
- **THEN** the store takes the commit, and its log holds both events in that order

#### Scenario: A proposal and a bolt's owner in one commit

- **WHEN** the store `rollway_local` is given a `v1.ProposalMade` that makes a bolt, and a `v5.BoltOwnerSet` of that bolt, in one commit
- **THEN** the store takes the commit, and its log holds both events in that order

#### Scenario: A proposal and its parts in one commit

- **WHEN** the store `rollway_local` is given a `v1.ProposalMade` and a `v5.ProposalPartsSet` of that proposal at change 0, in one commit
- **THEN** the store takes the commit, and its log holds both events in that order

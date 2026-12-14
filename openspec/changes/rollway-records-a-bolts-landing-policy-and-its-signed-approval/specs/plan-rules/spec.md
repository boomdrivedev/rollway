# Spec Delta

## ADDED Requirements

### Requirement: An open bolt's promotion policy is set, and a manual bolt keeps its policy

The rules SHALL set the promotion policy, `auto` or `manual`, of an open bolt. A bolt that no policy names SHALL take its branch's policy, which the rules do not hold. The rules SHALL refuse a policy of a bolt that is not open, every policy of a bolt whose policy is manual, and `auto` for a bolt whose policy is auto.

#### Scenario: A bolt set manual

- **WHEN** a policy of `manual` for an open bolt that no policy names is judged
- **THEN** the rules take it, and give the plan with that bolt manual and every other bolt, unit and proposal as it stood

#### Scenario: A manual bolt set back to auto

- **WHEN** a policy of `auto` for a bolt whose policy is manual is judged
- **THEN** the rules refuse it under the rule that a bolt is manual

#### Scenario: An auto bolt set auto again

- **WHEN** a policy of `auto` for a bolt whose policy is auto is judged
- **THEN** the rules refuse it under the rule that a policy is unchanged

#### Scenario: A policy of a closed bolt

- **WHEN** a policy of `manual` for a bolt that has closed is judged
- **THEN** the rules refuse it under the rule that a bolt is not open

#### Scenario: A manual bolt stays manual

- **WHEN** any sequence of acts is judged from an empty plan, each against what the acts before it left
- **THEN** each bolt whose policy a taken act set to manual is manual after each later act that the rules take

### Requirement: An approval names one artifact of an open bolt whose policy is not auto

The rules SHALL take an approval of an open bolt whose policy is manual or that no policy names, and SHALL keep each approval on its bolt, with its artifact and its approver, in the order taken. The rules SHALL refuse an approval of a bolt that is not open, and of a bolt whose policy is auto. The rules SHALL judge an approval alike whatever its signature holds.

#### Scenario: A manual bolt approved

- **WHEN** an approval of one artifact of an open bolt whose policy is manual is judged
- **THEN** the rules take it, and give the plan with that approval on the bolt and every other bolt, unit and proposal as it stood

#### Scenario: Two approvers of one head

- **WHEN** two approvals of one artifact of a manual bolt, by two approvers, are judged in turn
- **THEN** the rules take each, and the bolt holds both approvals in that order

#### Scenario: A bolt that no policy names approved

- **WHEN** an approval of an open bolt that no policy names is judged
- **THEN** the rules take it

#### Scenario: An auto bolt approved

- **WHEN** an approval of a bolt whose policy is auto is judged
- **THEN** the rules refuse it under the rule that a bolt is auto

#### Scenario: A closed bolt approved

- **WHEN** an approval of a bolt that has closed is judged
- **THEN** the rules refuse it under the rule that a bolt is not open

### Requirement: A unit's run of version 2 is judged as version 1's

The rules SHALL judge `v2.UnitStarted`, `v2.UnitMerged` and `v2.UnitDropped` as the same runs of version 1, whatever their `seq` holds.

#### Scenario: A start of each version

- **WHEN** a `v1.UnitStarted` and a `v2.UnitStarted` of one queued unit, the second with its `seq`, are each judged against the same plan
- **THEN** the two verdicts are equal

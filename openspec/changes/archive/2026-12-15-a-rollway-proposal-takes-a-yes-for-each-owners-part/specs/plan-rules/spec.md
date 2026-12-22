# Spec Delta

## ADDED Requirements

### Requirement: A bolt is left with no owner when its owner leaves

The rules SHALL take a bolt left with no owner, `v5.BoltUnowned`, only where its bolt is an open bolt of the plan, or a bolt that a waiting proposal makes, and where the bolt is of the event's repository. The standing SHALL then hold no owner for the bolt, from `left`, with no intent, in place of any owner before.

#### Scenario: An open bolt whose owner left

- **WHEN** an open bolt's owner is member A from `intent`, and the bolt is left with no owner because A left
- **THEN** the rules take it, and the standing holds no owner for the bolt, from `left`, with no intent

#### Scenario: A closed bolt whose owner left

- **WHEN** a bolt that has closed is left with no owner
- **THEN** the rules refuse it under the rule that a bolt is not open

#### Scenario: A bolt left with no owner under another repository

- **WHEN** an open bolt of one repository is left with no owner by an event that names another repository
- **THEN** the rules refuse it under the rule that a bolt is of another repository

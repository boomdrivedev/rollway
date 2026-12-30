# Spec Delta

## MODIFIED Requirements

### Requirement: The plugin holds a package for each version of the planning kind

Rollway's Boomdrive plugin SHALL hold the packages `kinds/plan@1/` to `kinds/plan@5/` and `kinds/plan@7/` to `kinds/plan@9/`. The `kind.toml` of each SHALL declare one statechart kind, `plan`, at the package's version, that does not land, and every part of each SHALL lie inside its package, so that flume reads each as `rollway/plan@<version>`. Each requirement here that names no version holds for versions 1 and 2, and each other one for the versions that it names.

#### Scenario: Each package read as flume reads it

- **WHEN** the packages `plan@1`, `plan@2`, `plan@3`, `plan@4`, `plan@5`, `plan@7`, `plan@8` and `plan@9` of `plugins/boomdrive/kinds/` are read through weir's kinds crate, each as `rollway/plan@<version>`
- **THEN** each reads as one statechart kind `plan` at its version that does not land, and names no part outside its package

## ADDED Requirements

### Requirement: Version 9 is version 8 with units that have started

Version 9 SHALL be version 8 with questions about units that have started, for the Rollway that writes amendments. Each requirement here that holds for version 8 SHALL hold for version 9 too, but the one that its prompts write no field that version 7's don't name.

#### Scenario: The statechart of version 9

- **WHEN** the statecharts of `rollway/plan@8` and `rollway/plan@9` are read
- **THEN** they are the same, state for state

### Requirement: In version 9 the small model answers for a started unit

In version 9, the prompt of `answer` SHALL say that a question with `begun` true is of a unit whose agent works now. Its agent SHALL keep the unit where its work makes the new versions hold as its words are, and else amend it with `words` and `change`, which says to the unit's agent what to change. It SHALL give no move of such a unit, and a split or a cancel only where neither fits.

#### Scenario: The fields that the prompt names

- **WHEN** the example answers of version 9's prompts of `answer` and `settle` are read by this tree's Rollway
- **THEN** each reads, and one of each prompt is an amend with `words` and `change`

### Requirement: In version 9 a member decides on a split of running work

In version 9, the prompt of `settle` SHALL have its agent answer the clash `unit-started` with a keep or an amend where one is right. Else it SHALL stop short with `flume needs`, naming the unit, its changed rules, why it needs a split or a cancel, and what the member can choose. It SHALL settle no split and no cancel of a started unit without that answer.

#### Scenario: The prompt knows the clash

- **WHEN** version 9's prompt of `settle` is read
- **THEN** it names each kind of clash that `rollway planning change` writes, `unit-started` among them

### Requirement: In version 9 an amendment's text is fit for flume

In version 9, the prompts of `answer` and `settle` SHALL have their agent write no secret and no path outside the repository in `words` and `change`, since flume keeps no such amendment.

#### Scenario: Both prompts say it

- **WHEN** version 9's prompts of `answer` and `settle` are read
- **THEN** each says what `words` and `change` never hold

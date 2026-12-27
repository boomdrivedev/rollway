# Spec Delta

## MODIFIED Requirements

### Requirement: The plugin holds a package for each version of the planning kind

Rollway's Boomdrive plugin SHALL hold the packages `kinds/plan@1/`, `kinds/plan@2/` and `kinds/plan@3/`. The `kind.toml` of each SHALL declare one statechart kind, `plan`, at the package's version, that does not land, and every part of each SHALL lie inside its package, so that flume reads each from the plugin's kinds folder as `rollway/plan@<version>`. Each requirement here that names no version holds for versions 1 and 2, and those that name version 3 hold for it alone.

#### Scenario: Each package read as flume reads it

- **WHEN** the packages `plan@1`, `plan@2` and `plan@3` of `plugins/boomdrive/kinds/` are read through weir's kinds crate as `rollway/plan@1`, `rollway/plan@2` and `rollway/plan@3`
- **THEN** each reads as one statechart kind `plan` at its version that does not land, and names no part outside its package

## ADDED Requirements

### Requirement: Version 3's walk says which stages run

In version 3, `main` SHALL start at the command stage `walk`, whose command is `rollway planning find {{params}}`. Its pass SHALL take the run to `work`, its exit 5 to `answer`, its exit 6 to `plan` and its exit 7 to `propose`. No transition SHALL read any other failure of it.

#### Scenario: The walk's ways

- **WHEN** the statechart of `rollway/plan@3` is read
- **THEN** `main.walk` runs that command, and its transitions are those four and no other

### Requirement: Version 3 says the work in one session and the plan in another

In version 3, `work` and `plan` SHALL each be a stage of one agent of its own whose `model` is `opus`, with the deliverables `committed:.rollway-planning/work.json` and `committed:.rollway-planning/plan.json`. The pass of `work` SHALL go to the command stage `check`, `rollway planning pieces {{params}}`, whose pass goes to `plan` and whose failure goes back to `work`, once.

#### Scenario: A refusal goes back to its writer

- **WHEN** the statechart of `rollway/plan@3` is read
- **THEN** the failure of `main.check` goes to `work`, and it holds `max_send_backs` 1

### Requirement: Version 3 checks the plan and writes it in one stage

In version 3, the pass of `plan` SHALL go to the command stage `propose`, `rollway planning change {{params}}`, whose pass goes to `done` and whose failure goes back to `plan`, once.

#### Scenario: The propose stage of version 3

- **WHEN** the statechart of `rollway/plan@3` is read
- **THEN** `main.propose` runs that command, its pass goes to `done`, its failure goes to `plan`, and it holds `max_send_backs` 1

### Requirement: Version 3 answers changed work alone with a small model

In version 3, `answer` SHALL be a stage of one agent whose `model` is `haiku`, with the deliverable `committed:.rollway-planning/answers.json`. Its pass SHALL go to the command stage `packets`, `rollway planning propose {{params}}`, whose pass goes to `done` and whose failure, a clash, goes to `plan`, once.

#### Scenario: The packets' stages

- **WHEN** the statechart of `rollway/plan@3` is read
- **THEN** `main.answer` names `haiku` and goes to `packets`, whose failure goes to `plan`

### Requirement: Version 3's agents set the window of a stage that judges

In version 3, the agents of `work`, `plan` and `answer` SHALL each set `autoCompactWindow` to 600000 in `programs.claude.settings`, and `done` SHALL be final.

#### Scenario: The windows of version 3

- **WHEN** the statechart of `rollway/plan@3` is read
- **THEN** each of its three agents gives `autoCompactWindow` as 600000, and `main.done` is final with no transition

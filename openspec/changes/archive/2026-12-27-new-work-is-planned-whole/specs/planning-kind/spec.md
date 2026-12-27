# Spec Delta

## MODIFIED Requirements

### Requirement: The plugin holds a package for each version of the planning kind

Rollway's Boomdrive plugin SHALL hold the packages `kinds/plan@1/`, `kinds/plan@2/` and `kinds/plan@3/`. The `kind.toml` of each SHALL declare one statechart kind, `plan`, at the package's version, that does not land, and every part of each SHALL lie inside its package, so that flume reads each from the plugin's kinds folder as `rollway/plan@<version>`. Each requirement here that names no version holds for versions 1 and 2, and those that name version 3 hold for it alone.

#### Scenario: Each package read as flume reads it

- **WHEN** the packages `plan@1`, `plan@2` and `plan@3` of `plugins/boomdrive/kinds/` are read through weir's kinds crate as `rollway/plan@1`, `rollway/plan@2` and `rollway/plan@3`
- **THEN** each reads as one statechart kind `plan` at its version that does not land, and names no part outside its package

## ADDED Requirements

### Requirement: Version 3's walk says which stages run

In version 3, `main` SHALL start at the command stage `walk`, whose command is `rollway planning find {{params}}`. Its pass SHALL take the run to `plan`, its exit 5 to `answer`, its exit 6 to `answer-first` and its exit 7 to `propose`. No transition SHALL read any other failure of it.

#### Scenario: The walk's ways

- **WHEN** the statechart of `rollway/plan@3` is read
- **THEN** `main.walk` runs that command, and its transitions are those four and no other

### Requirement: Version 3 plans new work in one session

In version 3, `plan` SHALL be a stage of one agent whose `model` is `opus`, with the prompt `prompts/plan.md` and the deliverable `committed:.rollway-planning/plan.json`. Its pass SHALL go to `propose`.

#### Scenario: The plan stage

- **WHEN** the statechart of `rollway/plan@3` is read
- **THEN** `main.plan` has that agent, prompt and deliverable, and `opus` runs in no other stage but `settle`

### Requirement: Version 3 answers changed work with a small model

In version 3, `answer` and `answer-first` SHALL each be a stage of one agent whose `model` is `haiku`, with the prompt `prompts/answer.md` and the deliverable `committed:.rollway-planning/answers.json`. The pass of `answer` SHALL go to `propose`, and that of `answer-first` to `plan`.

#### Scenario: The packets' stages

- **WHEN** the statechart of `rollway/plan@3` is read
- **THEN** the two stages differ in where their pass goes, and in nothing else

### Requirement: Version 3 sends each refusal to the session that wrote it

In version 3, `propose` SHALL be a command stage whose command is `rollway planning change {{params}}` and whose `max_send_backs` is 2. Its pass SHALL go to `done`, its exit 4 to `plan` and its exit 3 to `settle`. No transition SHALL read any other failure of it. `settle` SHALL be a stage of one agent on `opus` with the deliverable `committed:.rollway-planning/settled.json`, whose pass goes to `propose`.

#### Scenario: The propose stage of version 3

- **WHEN** the statechart of `rollway/plan@3` is read
- **THEN** `main.propose` runs that command with those three transitions and that bound, and `main.settle` goes back to it

### Requirement: Version 3's agents set the window of a stage that judges

In version 3, the agent of each stage SHALL set `autoCompactWindow` to 600000 in `programs.claude.settings`, and `done` SHALL be final.

#### Scenario: The windows of version 3

- **WHEN** the statechart of `rollway/plan@3` is read
- **THEN** each of its agents gives `autoCompactWindow` as 600000, and `main.done` is final with no transition

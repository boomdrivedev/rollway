# planning-kind Specification

## Purpose
The kind `rollway/plan@1`, which Rollway's Boomdrive plugin holds as a package that flume reads from the source `rollway`: a planning run whose stages climb the ladder from code to a small model to a larger model, and whose code writes what the run proposes into Rollway.

## Requirements

### Requirement: The plugin holds one package of the planning kind

Rollway's Boomdrive plugin SHALL hold the package `kinds/plan@1/`, whose `kind.toml` declares one statechart kind, `plan`, at version 1, that does not land, and whose every part lies inside the package, so that flume reads it from the plugin's kinds folder as `rollway/plan@1`.

#### Scenario: The package read as flume reads it

- **WHEN** the package `plugins/boomdrive/kinds/plan@1/` is read through weir's kinds crate as the identity `rollway/plan@1`
- **THEN** it reads as one statechart kind `plan` at version 1 that does not land, and names no part outside the package

### Requirement: The run starts with code that walks its brief

The kind's region `main` SHALL start at the command stage `walk`, whose command is `rollway planning walk {{params}}`, so that a launch of the kind carries its brief as its parameters. A pass of `walk` SHALL take the run to `answer`, and no transition SHALL read a failure of `walk`.

#### Scenario: The walk stage's command

- **WHEN** the package's statechart is read
- **THEN** `main.walk` is a state of the machine `command`, its command the words `rollway`, `planning`, `walk` and `{{params}}`, its `passed` end going to `answer`, and no transition of it reads `failed`

### Requirement: A small model answers the questions

`answer` SHALL be a stage of one agent that names a small model, whose prompt, in the package, asks it to answer each question of the walk in the form of its kind and to commit the answers, and whose deliverable SHALL be the committed answers file. Its pass SHALL take the run to `propose`.

#### Scenario: The answer stage's form

- **WHEN** the package's statechart is read
- **THEN** `main.answer` is a state of the machine `stage` with one agent whose `model` is `haiku`, its prompt `prompts/answer.md` inside the package, its deliverable `committed:.rollway-planning/answers.json`, and its `passed` end going to `propose`

### Requirement: Code proposes, and a clash reaches the larger model

`propose` SHALL be a command stage whose command is `rollway planning propose {{params}}`, and which takes one failure on. Its pass SHALL take the run to its final state `done`. Its failure, which a clash gives, SHALL take the run to `settle`.

#### Scenario: The propose stage's command

- **WHEN** the package's statechart is read
- **THEN** `main.propose` is a state of the machine `command`, its command the words `rollway`, `planning`, `propose` and `{{params}}`, its `max_send_backs` 1, its `passed` end going to `done` and its `failed` end to `settle`

### Requirement: A larger model settles what clashes

`settle` SHALL be a stage of one agent that names a larger model, whose prompt, in the package, asks it to answer again only the questions whose answers clash, or to stop short where the clash is no answer's, and whose deliverable SHALL be the committed settled answers. Its pass SHALL take the run back to `propose`.

#### Scenario: The settle stage's form

- **WHEN** the package's statechart is read
- **THEN** `main.settle` is a state of the machine `stage` with one agent whose `model` is `opus`, its prompt `prompts/settle.md` inside the package, its deliverable `committed:.rollway-planning/settled.json`, and its `passed` end going to `propose`

### Requirement: The run ends at a final state that lands nothing

The region's state `done` SHALL be final, with no transition, so that the run ends once `propose` passes and nothing of its branch lands.

#### Scenario: The final state

- **WHEN** the package's statechart is read
- **THEN** `main.done` is final, holds no transition, and the kind does not land

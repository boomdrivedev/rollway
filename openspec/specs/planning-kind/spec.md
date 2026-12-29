# planning-kind Specification

## Purpose
The kinds of Rollway's Boomdrive plugin: `rollway/bolt@1`, the base place of a bolt, and `rollway/plan`, which the plugin holds as a package for each version, `rollway/plan@1` to `rollway/plan@5` and `rollway/plan@7`, that flume reads from the source `rollway`: a planning run whose stages climb the ladder from code to a small model to a larger model, and whose code writes what the run proposes into Rollway. From version 3 it plans new work in one session of the larger model, and changed work by the small model's packets. The number 6 is not used here.

## Requirements

### Requirement: The plugin holds a package for each version of the planning kind

Rollway's Boomdrive plugin SHALL hold the packages `kinds/plan@1/` to `kinds/plan@5/` and `kinds/plan@7/`. The `kind.toml` of each SHALL declare one statechart kind, `plan`, at the package's version, that does not land, and every part of each SHALL lie inside its package, so that flume reads each from the plugin's kinds folder as `rollway/plan@<version>`. Each requirement here that names no version holds for versions 1 and 2, and each other one for the versions that it names.

#### Scenario: Each package read as flume reads it

- **WHEN** the packages `plan@1`, `plan@2`, `plan@3`, `plan@4`, `plan@5` and `plan@7` of `plugins/boomdrive/kinds/` are read through weir's kinds crate as `rollway/plan@1`, `rollway/plan@2`, `rollway/plan@3`, `rollway/plan@4`, `rollway/plan@5` and `rollway/plan@7`
- **THEN** each reads as one statechart kind `plan` at its version that does not land, and names no part outside its package

### Requirement: A version that a drive has taken never changes

The files of a kind's version SHALL stay as they were once a drive has taken that version. What changes after that SHALL be a new version, in a package of its own.

#### Scenario: A prompt that changes after its version is out

- **WHEN** a prompt of the newest version changes, and a drive has taken that version
- **THEN** the plugin holds the changed prompt in a package of the next version, and the earlier package as the drive took it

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

### Requirement: Each agent stage sets its own compaction window

From version 2, each agent stage SHALL set Claude Code's `autoCompactWindow` for itself alone, in its agent's `programs.claude.settings`. A stage that judges, compares or talks with a person SHALL set 600000, and a stage that builds SHALL set 400000. `answer` and `settle` each judge, and the kind has no stage that builds. Version 1 SHALL set no window.

#### Scenario: The window of each agent stage

- **WHEN** the statechart of each package is read
- **THEN** in `rollway/plan@2` the agent of `main.answer` and the agent of `main.settle` each give `programs.claude.settings.autoCompactWindow` as 600000, and in `rollway/plan@1` neither gives `programs`

### Requirement: The run ends at a final state that lands nothing

The region's state `done` SHALL be final, with no transition, so that the run ends once `propose` passes and nothing of its branch lands.

#### Scenario: The final state

- **WHEN** the package's statechart is read
- **THEN** `main.done` is final, holds no transition, and the kind does not land

### Requirement: The plugin holds the kind of a bolt's place

Rollway's Boomdrive plugin SHALL hold the package `kinds/bolt@1/`, whose `kind.toml` declares the base place `bolt` at version 1: no stage of its own, the branch `bolt/<name>`, which lands, and `flume/fix@1` as its `landing_fix`, at most 3 times. flume reads it as `rollway/bolt@1`.

#### Scenario: The bolt's package read as flume reads it

- **WHEN** `plugins/boomdrive/kinds/bolt@1/` is read through weir's kinds crate as `rollway/bolt@1`
- **THEN** it reads as a kind with no statechart, and declares that branch, that fix and that bound

### Requirement: The walk of versions 3 to 7 says which stages run

In versions 3 to 7, `main` SHALL start at the command stage `walk`, whose command is `rollway planning find {{params}}`. Its pass SHALL take the run to `plan`, its exit 5 to `answer`, its exit 6 to `answer-first` and its exit 7 to `propose`. No transition SHALL read any other failure of it.

#### Scenario: The walk's ways

- **WHEN** the statecharts of `rollway/plan@3`, `rollway/plan@4`, `rollway/plan@5` and `rollway/plan@7` are read
- **THEN** `main.walk` runs that command, and its transitions are those four and no other

### Requirement: Versions 3 to 7 plan new work in one session

In versions 3 to 7, `plan` SHALL be a stage of one agent whose `model` is `opus`, with the prompt `prompts/plan.md` and the deliverable `committed:.rollway-planning/plan.json`. Its pass SHALL go to `propose`.

#### Scenario: The plan stage

- **WHEN** the statecharts of `rollway/plan@3`, `rollway/plan@4`, `rollway/plan@5` and `rollway/plan@7` are read
- **THEN** `main.plan` has that agent, prompt and deliverable, and `opus` runs in no other stage but `settle`

### Requirement: Versions 4 to 7 ask their open questions once, before the plan

In versions 4 to 7, the prompt of `plan` SHALL have its agent read first, then stop short at most once, with every question that only a person can answer in one set (`flume needs --set`), and then write the plan. It SHALL ask nothing that the repository, Boom or the web says, and nothing that is a builder's choice. The statechart of each SHALL be that of version 3, since a stop for an answer moves no state and counts against no bound of it.

#### Scenario: The statecharts of the versions that ask

- **WHEN** the statecharts of `rollway/plan@3`, `rollway/plan@4`, `rollway/plan@5` and `rollway/plan@7` are read
- **THEN** they are the same, state for state

### Requirement: In versions 4 to 7 an answer stands in the plan

In versions 4 to 7, the prompt of `plan` SHALL have each answer stand in the outcome of each unit that needs it, and each question that the person left open in `missing`. It SHALL allow no guess in an outcome. In versions 4 and 5 each answer SHALL stand there in the person's own words. In version 7 what the person wrote themselves SHALL stand there word for word, an option that they picked SHALL stand there as what is then so, with nothing added to it, and no outcome SHALL quote a question.

#### Scenario: One answer given and one question left open

- **WHEN** the person answers one question of the set and leaves another open
- **THEN** the outcome of each unit that needs the answer holds it, and `missing` names the open question with each unit that needs it

#### Scenario: An option that the person picked, in version 7

- **WHEN** the question "Should the shop take orders by phone too?" has the answer "No, only on the page"
- **THEN** the outcome says "People order on the page alone.", and quotes neither the question nor the option

### Requirement: In versions 4 to 7 each point of a note stands in the plan

In versions 4 to 7, the prompt of `plan` SHALL have its agent go through the note of a part that was sent back point by point, before it writes the plan and again after. Each point SHALL stand in the outcome of a unit, be done in the plan where it asks for something of the plan itself, or stand in `missing` with why it was left out. Each version SHALL name the note as the Rollway that runs it writes it into `given.md`.

#### Scenario: A note with more points than one unit's words hold

- **WHEN** a part is sent back with a note of several points that don't fit into the words of one unit
- **THEN** the new plan holds each point in the words of one of its units, or names it in `missing` with why it was left out

### Requirement: In versions 4 to 7 the plan's session makes one file

In versions 4 to 7, the prompt of `plan` SHALL have its agent make no file but `plan.json` and delete none. It SHALL say how to count the characters of an outcome without another file.

#### Scenario: An outcome near the bound

- **WHEN** the agent counts the characters of an outcome
- **THEN** it counts them as it writes, or by one command that reads `plan.json`, and no other file is made or deleted

### Requirement: Version 4 runs with the Rollway that runs version 3

Version 4 SHALL be version 3 with the asking, for the Rollway that runs version 3. Its prompts SHALL have an agent write no field that version 3's prompts don't name, and SHALL name no field, file or command that this Rollway doesn't give. Its `prompts/answer.md` and `prompts/settle.md` SHALL be those of version 3. Version 5 SHALL be for the Rollway that reads `begun`, the answer `move` and the `why` of a cancel, and that writes `sent_back` and `bolts` into the questions.

#### Scenario: What an agent of version 4 writes

- **WHEN** an agent of version 4 writes the plan or the answers as its prompt shows them
- **THEN** the file holds no field that the Rollway of version 3 refuses

### Requirement: Version 7 asks what a new rule leaves open

Version 7 SHALL be version 5 with what a rule leaves open: each question under the line `Still open:` at the end of its text. The prompt of `plan` SHALL have its agent begin its set with each such question of a new rule that nothing answers yet, and give each that stays open in `missing`. Its prompts SHALL have an agent write no field that version 5's prompts don't name.

#### Scenario: A new rule with two open questions

- **WHEN** a new rule's text ends with `Still open:` and two questions, and the person answers one of them
- **THEN** the answer stands in the outcome of the unit that needs it, and the other question opens that unit's words as a line `Missing: `

### Requirement: Version 7 puts what a changed rule leaves open on its unit

In version 7, the prompts of `answer` and `settle` SHALL have their agent put each question that a changed rule leaves open into the words of the unit that needs it, as a line `Missing: `, unless the words or a note answer it. They SHALL do so also where nothing else of the words changes.

#### Scenario: A changed rule under a planned unit

- **WHEN** a rule's new version leaves one question open, and the planned unit that names the rule keeps its words
- **THEN** the small model amends the unit to the same words under one line `Missing: ` with the question, and a unit that `settle` answers again keeps that line

### Requirement: Versions 3 to 7 answer changed work with a small model

In versions 3 to 7, `answer` and `answer-first` SHALL each be a stage of one agent whose `model` is `haiku`, with the prompt `prompts/answer.md` and the deliverable `committed:.rollway-planning/answers.json`. The pass of `answer` SHALL go to `propose`, and that of `answer-first` to `plan`.

#### Scenario: The packets' stages

- **WHEN** the statecharts of `rollway/plan@3`, `rollway/plan@4`, `rollway/plan@5` and `rollway/plan@7` are read
- **THEN** the two stages differ in where their pass goes, and in nothing else

### Requirement: Versions 3 to 7 send each refusal to the session that wrote it

In versions 3 to 7, `propose` SHALL be a command stage whose command is `rollway planning change {{params}}` and whose `max_send_backs` is 2. Its pass SHALL go to `done`, its exit 4 to `plan` and its exit 3 to `settle`. No transition SHALL read any other failure of it. `settle` SHALL be a stage of one agent on `opus` with the deliverable `committed:.rollway-planning/settled.json`, whose pass goes to `propose`.

#### Scenario: The propose stage of versions 3 to 7

- **WHEN** the statecharts of `rollway/plan@3`, `rollway/plan@4`, `rollway/plan@5` and `rollway/plan@7` are read
- **THEN** `main.propose` runs that command with those three transitions and that bound, and `main.settle` goes back to it

### Requirement: The agents of versions 3 to 7 can run again

In versions 3 to 7, each prompt SHALL give its agent a commit that is made also where the file stands committed as the agent would write it.

#### Scenario: An agent stage that runs again

- **WHEN** an agent of version 3, 4, 5 or 7 writes the file that its branch holds already and commits it as its prompt says
- **THEN** git makes the commit

### Requirement: The agents of versions 3 to 7 set the window of a stage that judges

In versions 3 to 7, the agent of each stage SHALL set `autoCompactWindow` to 600000 in `programs.claude.settings`, and `done` SHALL be final.

#### Scenario: The windows of versions 3 to 7

- **WHEN** the statecharts of `rollway/plan@3`, `rollway/plan@4`, `rollway/plan@5` and `rollway/plan@7` are read
- **THEN** each of its agents gives `autoCompactWindow` as 600000, and `main.done` is final with no transition

# planning-kind Specification

## Purpose
The kinds of Rollway's Boomdrive plugin: `rollway/bolt@1`, the base place of a bolt, and `rollway/plan`, which the plugin holds as a package for each version, `rollway/plan@1` to `rollway/plan@5` and `rollway/plan@7` to `rollway/plan@10`, that flume reads from the source `rollway`: a planning run whose stages climb the ladder from code to a small model to a larger model, and whose code writes what the run proposes into Rollway. From version 3 it plans new work in one session of the larger model, and changed work by the small model's packets. The number 6 is not used here.

## Requirements

### Requirement: The plugin holds a package for each version of the planning kind

Rollway's Boomdrive plugin SHALL hold the packages `kinds/plan@1/` to `kinds/plan@5/` and `kinds/plan@7/` to `kinds/plan@10/`. The `kind.toml` of each SHALL declare one statechart kind, `plan`, at the package's version, that does not land, and every part of each SHALL lie inside its package, so that flume reads each as `rollway/plan@<version>`. Each requirement here that names no version holds for versions 1 and 2, and each other one for the versions that it names.

#### Scenario: Each package read as flume reads it

- **WHEN** the packages `plan@1`, `plan@2`, `plan@3`, `plan@4`, `plan@5`, `plan@7`, `plan@8`, `plan@9` and `plan@10` of `plugins/boomdrive/kinds/` are read through weir's kinds crate, each as `rollway/plan@<version>`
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

### Requirement: The walk of versions 3 to 8 says which stages run

In versions 3 to 8, `main` SHALL start at the command stage `walk`, whose command is `rollway planning find {{params}}`. Its pass SHALL take the run to `plan`, its exit 5 to `answer`, its exit 6 to `answer-first` and its exit 7 to `propose`. No transition SHALL read any other failure of it.

#### Scenario: The walk's ways

- **WHEN** the statecharts of `rollway/plan@3`, `rollway/plan@4`, `rollway/plan@5`, `rollway/plan@7` and `rollway/plan@8` are read
- **THEN** `main.walk` runs that command, and its transitions are those four and no other

### Requirement: Versions 3 to 8 plan new work in one session

In versions 3 to 8, `plan` SHALL be a stage of one agent whose `model` is `opus`, with the prompt `prompts/plan.md` and the deliverable `committed:.rollway-planning/plan.json`. Its pass SHALL go to `propose`.

#### Scenario: The plan stage

- **WHEN** the statecharts of `rollway/plan@3`, `rollway/plan@4`, `rollway/plan@5`, `rollway/plan@7` and `rollway/plan@8` are read
- **THEN** `main.plan` has that agent, prompt and deliverable, and `opus` runs in no other stage but `settle`

### Requirement: Versions 4 to 8 ask their open questions once, before the plan

In versions 4 to 8, the prompt of `plan` SHALL have its agent read first, then stop short at most once, with every question that only a person can answer in one set (`flume needs --set`), and then write the plan. It SHALL ask nothing that the repository, Boom or the web says, and nothing that is a builder's choice. The statechart of each SHALL be that of version 3, since a stop for an answer moves no state and counts against no bound of it.

#### Scenario: The statecharts of the versions that ask

- **WHEN** the statecharts of `rollway/plan@3`, `rollway/plan@4`, `rollway/plan@5`, `rollway/plan@7` and `rollway/plan@8` are read
- **THEN** they are the same, state for state

### Requirement: In versions 4 to 8 an answer stands in the plan

In versions 4 to 8, the prompt of `plan` SHALL have each answer stand in the outcome of each unit that needs it, and each question that the person left open in `missing`. It SHALL allow no guess in an outcome. In versions 4 and 5 each answer SHALL stand there in the person's own words.

#### Scenario: One answer given and one question left open

- **WHEN** the person answers one question of the set and leaves another open
- **THEN** the outcome of each unit that needs the answer holds it, and `missing` names the open question with each unit that needs it

### Requirement: In versions 7 and 8 an outcome says what is then so

In versions 7 and 8, what the person wrote themselves SHALL stand in an outcome word for word. An option that they picked SHALL stand there as what is then so, with nothing added to it, and no outcome SHALL quote a question.

#### Scenario: An option that the person picked

- **WHEN** the question "Should the shop take orders by phone too?" has the answer "No, only on the page"
- **THEN** the outcome says "People order on the page alone.", and quotes neither the question nor the option

### Requirement: In versions 4 to 8 each point of a note stands in the plan

In versions 4 to 8, the prompt of `plan` SHALL have its agent go through the note of a part that was sent back point by point, before it writes the plan and again after. Each point SHALL stand in the outcome of a unit, be done in the plan where it asks for something of the plan itself, or stand in `missing` with why it was left out. Each version SHALL name the note as the Rollway that runs it writes it into `given.md`.

#### Scenario: A note with more points than one unit's words hold

- **WHEN** a part is sent back with a note of several points that don't fit into the words of one unit
- **THEN** the new plan holds each point in the words of one of its units, or names it in `missing` with why it was left out

### Requirement: In versions 4 to 8 the plan's session makes one file

In versions 4 to 8, the prompt of `plan` SHALL have its agent make no file but `plan.json` and delete none. It SHALL say how to count the characters of an outcome without another file.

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

### Requirement: Versions 7 and 8 put what a changed rule leaves open on its unit

In versions 7 and 8, the prompts of `answer` and `settle` SHALL have their agent put each question that a changed rule leaves open into the words of the unit that needs it, as a line `Missing: `, unless the words or a note answer it. They SHALL do so also where nothing else of the words changes.

#### Scenario: A changed rule under a planned unit

- **WHEN** a rule's new version leaves one question open, and the planned unit that names the rule keeps its words
- **THEN** the small model amends the unit to the same words under one line `Missing: ` with the question, and a unit that `settle` answers again keeps that line

### Requirement: Version 8 asks nothing that the elaboration knows

Version 8 SHALL be version 7 with what an elaboration has settled, for the Rollway that runs version 7. The prompt of `plan` SHALL have its agent open each `answers.md` that a due rule names before it thinks of a question. It SHALL ask nothing that such a file or a rule settles or says is left out. Its prompts SHALL have an agent write no field that version 7's prompts don't name.

#### Scenario: A rule that names an answers.md

- **WHEN** a due rule names an `answers.md` in which the person answered the elaboration's questions
- **THEN** the session opens the file before it asks, and its set holds nothing that the file says

#### Scenario: A rule with no answers.md

- **WHEN** a due rule names no `answers.md`, and nothing gives the address that a button needs
- **THEN** the session asks for the address

### Requirement: In version 8 the builder chooses what the elaboration left unsaid

In version 8, the prompt of `plan` SHALL leave to the builder what the elaboration neither asked nor left out, and SHALL have its agent ask for it only where the thing would be empty, made up or lead nowhere without it.

#### Scenario: A choice that no answer names

- **WHEN** no `answers.md` and no rule says what a setting is called
- **THEN** the session asks nothing about it, and the builder names it

### Requirement: In version 8 what an answers.md says of a unit stands in the plan

In version 8, the prompt of `plan` SHALL have what an `answers.md` says that a unit shows or does stand in that unit's outcome. Where the words don't fit, the outcome SHALL name the file.

#### Scenario: A page's words that are too long for an outcome

- **WHEN** an `answers.md` holds the words of a page, and they don't fit into the 400 characters
- **THEN** the unit's outcome names the file, and the builder opens it there

### Requirement: In version 8 each unit leaves something whole

In version 8, the prompt of `plan` SHALL have its agent plan units of which each, once it and the units that it waits for have merged, leaves nothing half done that a person sees or uses. A change of what is stored that a later unit needs, and that does no harm alone, can be a unit of its own.

#### Scenario: One small page

- **WHEN** a due rule asks for one small page, and no planned unit makes a part of it
- **THEN** the plan holds one unit for it, with its text, its pictures and the way to it

### Requirement: In version 8 nothing is made up about a person

In version 8, the prompts of `plan`, `answer` and `settle` SHALL have their agent write about a person only what that person, a member or the repository says, a pronoun too. Where nobody gave a pronoun, it SHALL write the person's name, or `they`.

#### Scenario: A person whose pronoun nobody gave

- **WHEN** an outcome or a reason is about a person whose name alone is known
- **THEN** it says their name, or `they`

### Requirement: Versions 3 to 8 answer changed work with a small model

In versions 3 to 8, `answer` and `answer-first` SHALL each be a stage of one agent whose `model` is `haiku`, with the prompt `prompts/answer.md` and the deliverable `committed:.rollway-planning/answers.json`. The pass of `answer` SHALL go to `propose`, and that of `answer-first` to `plan`.

#### Scenario: The packets' stages

- **WHEN** the statecharts of `rollway/plan@3`, `rollway/plan@4`, `rollway/plan@5`, `rollway/plan@7` and `rollway/plan@8` are read
- **THEN** the two stages differ in where their pass goes, and in nothing else

### Requirement: Versions 3 to 8 send each refusal to the session that wrote it

In versions 3 to 8, `propose` SHALL be a command stage whose command is `rollway planning change {{params}}` and whose `max_send_backs` is 2. Its pass SHALL go to `done`, its exit 4 to `plan` and its exit 3 to `settle`. No transition SHALL read any other failure of it. `settle` SHALL be a stage of one agent on `opus` with the deliverable `committed:.rollway-planning/settled.json`, whose pass goes to `propose`.

#### Scenario: The propose stage of versions 3 to 8

- **WHEN** the statecharts of `rollway/plan@3`, `rollway/plan@4`, `rollway/plan@5`, `rollway/plan@7` and `rollway/plan@8` are read
- **THEN** `main.propose` runs that command with those three transitions and that bound, and `main.settle` goes back to it

### Requirement: The agents of versions 3 to 8 can run again

In versions 3 to 8, each prompt SHALL give its agent a commit that is made also where the file stands committed as the agent would write it.

#### Scenario: An agent stage that runs again

- **WHEN** an agent of version 3, 4, 5, 7 or 8 writes the file that its branch holds already and commits it as its prompt says
- **THEN** git makes the commit

### Requirement: The agents of versions 3 to 8 set the window of a stage that judges

In versions 3 to 8, the agent of each stage SHALL set `autoCompactWindow` to 600000 in `programs.claude.settings`, and `done` SHALL be final.

#### Scenario: The windows of versions 3 to 8

- **WHEN** the statecharts of `rollway/plan@3`, `rollway/plan@4`, `rollway/plan@5`, `rollway/plan@7` and `rollway/plan@8` are read
- **THEN** each of its agents gives `autoCompactWindow` as 600000, and `main.done` is final with no transition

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

### Requirement: Version 10 is version 9 with titles and contexts

Version 10 SHALL be version 9 with a title on each unit and each goal that an agent writes, and with a list of what each agent starts with, for the Rollway that reads a goal's first line as its title. Each requirement here that holds for version 9 SHALL hold for version 10 too. Rollway SHALL launch version 9 until a change makes it launch version 10.

#### Scenario: The statechart of version 10

- **WHEN** the statecharts of `rollway/plan@9` and `rollway/plan@10` are read
- **THEN** they are the same, state for state, but for the `context`, the `skills` and the `tools` of each agent stage of version 10

### Requirement: In version 10 each agent stage lists what its agent starts with

In version 10, `plan`, `answer`, `answer-first` and `settle` SHALL each list the same `context`, in this order: `goals`, the invariants, decisions and assumptions of the repository from the source `boom`, `intent` and `brief`. Each SHALL list the skill `boom:using-boom` and the tools `shell`, `wait`, `skill`, `read`, `edit` and `write`. `plan` SHALL list `search` and `fetch` too, since it looks on the web before it asks, and no stage SHALL list another. No prompt SHALL ask for `{{brief}}`.

#### Scenario: The lists of version 10

- **WHEN** the statechart of `rollway/plan@10` is read
- **THEN** each of its four agent stages gives that context in that order, that skill and those tools, and `plan` alone gives `search` and `fetch`

### Requirement: In version 10 each unit and each goal opens with a title

In version 10, the prompts of `plan`, `answer` and `settle` SHALL have their agent open each unit's words and each new bolt's goal with a title: one line of at most 72 characters, in sentence case, with no full stop at its end, then an empty line, then the words. The title SHALL say by itself what the work is, and hold no name of a rule, no file, no id, no secret and no private name.

#### Scenario: What the prompts show

- **WHEN** the example plan and the example answers of version 10's prompts are read
- **THEN** each unit's words and each goal in them open with a line of at most 72 characters with no full stop, an empty line, and words under it

### Requirement: In version 10 a title stands with the unit's words

In version 10, the title of a unit SHALL stand after its lines `Missing: ` and count toward the 400 characters of its words. An agent that writes new words for a unit SHALL keep the title that the unit has, unless its work is another now.

#### Scenario: What the prompts say of a unit's title

- **WHEN** version 10's prompts of `answer` and `settle` are read
- **THEN** each says that the title stands after the lines `Missing: `, and when a unit keeps its title

### Requirement: In version 10 each answer ends as a proposed rule or as why it needs none

In version 10, the prompts of `plan`, `answer` and `settle` SHALL have their agent end each answer that a person gave it in one of two ways: a rule that it proposes in Boom, where an agent that does other work in the repository would make a mistake without it, or else one line that says why it needs none. The agent SHALL give each in `answered` of its file.

#### Scenario: What the prompts show

- **WHEN** the example plan and the example answers of version 10's prompts are read
- **THEN** each holds one answer with a `rule` and one with a `why`, and none with both

### Requirement: In version 10 the plan's session asks as every kind asks

In version 10, the prompt of `plan` SHALL hold, word for word, the core plugin's one text on how an agent asks a person. Its own text SHALL say only what planning asks, when it asks, and how it gives the set to flume. Each question of a set SHALL be `optional`, so that the person can leave it open. What only a person can say SHALL be asked, and never stand in `missing` unasked.

#### Scenario: The set that the prompt shows

- **WHEN** the example set of version 10's prompt of `plan` is read
- **THEN** each question is `optional` and is the last line of its `text`, with at most 15 words, and each advice names one of its question's options and says why

### Requirement: In version 10 an answer holds up no run and is asked for once

In version 10, the prompts of `plan`, `answer` and `settle` SHALL have their agent go on without waiting for a yes in Boom to a rule that it proposed from an answer. The prompt of `plan` SHALL have its agent ask nothing that `given.md` gives as answered before.

#### Scenario: A question that an earlier run asked

- **WHEN** `given.md` gives a question as answered before
- **THEN** the prompt of `plan` has the agent take that answer and not ask again

### Requirement: In version 10 a new bolt's name has five words at most

In version 10, the prompts of `plan`, `answer` and `settle` SHALL have their agent name each new bolt in kebab case with five words at most.

#### Scenario: The names that the prompts show

- **WHEN** the example plan and the example answers of version 10's prompts are read
- **THEN** each new bolt in them has a name of five words or fewer

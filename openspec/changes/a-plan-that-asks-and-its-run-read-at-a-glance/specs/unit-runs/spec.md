# Spec Delta

## ADDED Requirements

### Requirement: A follow names each unit by its title

The text of a follow SHALL name each unit by its title, and a bolt and its fix by the bolt's goal. In a terminal with color, a line with the time of day and the title SHALL stand above the records of a unit, again only where the unit changes, and each record SHALL give the time where it differs from the last one's, a mark of its state and what happened. No name of a stage and no id SHALL stand there, but in a command. Where the title is not known, the name SHALL stand.

#### Scenario: A made-up run

- **WHEN** a made-up run of six units, with a check that fails, a mended unit, a question and a unit on hold, is printed in color and plain, at 80 and at 120 columns
- **THEN** each is its snapshot; that in color gives each title above its unit's records and no stage; and in the plain one each record starts with its first word, and a longer one wraps at the width

#### Scenario: Two units in turn

- **WHEN** an agent of one unit writes a commit, then one of another, and then the first writes again, in a terminal
- **THEN** each title stands above its commit, the first unit's twice

### Requirement: In a terminal a run opens with how much it works on

In a terminal with color, the text of a follow SHALL open with `Rollway works on <n> units`, of the units of the plan that have not ended, or `1 unit`, with how many are at work and how many are to come at the right edge. Elsewhere, and with `--json`, it SHALL give no such line.

#### Scenario: Six units

- **WHEN** a follow starts in a terminal on a plan with three units at work and three queued
- **THEN** its first line is `Rollway works on 6 units`, with `3 at work, 3 to come` at the right edge

### Requirement: A follow says each check that failed with its reason

Where the merge queue fails a unit or a bolt, a follow SHALL ask sluice once for the checks that failed, and SHALL say each by name, with the reason that sluice gives: why it could not run, or which check it needs failed. Where sluice gives none, it SHALL give the command that shows what the check printed (`a-wait-or-a-failure-shows-where-the-person-acted@7b25f335a677`), and SHALL take no reason from that. Where sluice gives no answer in time or names no check, the queue's words SHALL stand.

#### Scenario: A check with a reason and one without

- **WHEN** the merge queue fails a unit, and sluice says that `check-static` failed and that `check-openspec` could not run since no host took it
- **THEN** the follow says `check-static failed` with the command that shows what it printed, and `check-openspec failed: could not run, no host took it`, each once

#### Scenario: A sluice that does not answer

- **WHEN** the merge queue fails a unit, and sluice gives no answer within its limit
- **THEN** the follow gives the words that flume holds of the failure, and goes on

### Requirement: A follow says a hold as a hold

Where a place that a follow looks at is on hold, the follow SHALL say once `on hold, by <who>, until <what>`, with the hold's reason, as `rollway plan` says it (`each-wait-names-whom-or-what-it-waits-on@0428f3710b9c`), and SHALL give no command that answers it. It SHALL say it again only where the hold changes. The record's first word SHALL stay `waits`, and its JSON SHALL have each field that it has, with `command` as null.

#### Scenario: One on hold beside one that asks

- **WHEN** a follow looks at one place that the role `planner` holds back and at one whose agent asks a question
- **THEN** it says the hold with its reason and no command, and the question with the `flume retry` that answers it, and in a terminal the live line says `1 asks you, 1 on hold`

### Requirement: A follow says whom a question is for

Where flume says that an agent addressed its question to a role, the text of a follow SHALL say `asks <role>` with the question and no command, and its live line SHALL count it apart from what asks the person (`each-wait-names-whom-or-what-it-waits-on@0428f3710b9c`). Its first word SHALL stay `waits`, and its JSON SHALL be that of each question.

#### Scenario: A question to a role

- **WHEN** an agent asks the role `design` a question, and another agent one that names nobody
- **THEN** the follow says `asks design` with the first question and no command, and `asks you` with the second and its `flume retry`, and in a terminal the live line says `1 asks you, 1 asks an agent`

### Requirement: A follow says which try mends a failure

Where an agent starts on a unit after the merge queue failed it, the text of a follow SHALL say that the agent mends it, and which try that is, counted from flume's number of the unit's submissions. Where flume gives no such number, it SHALL name no try.

#### Scenario: A second try

- **WHEN** the merge queue failed the first submission of a unit, and its agent starts again
- **THEN** the follow says `a Claude mends it, second try`

#### Scenario: A number that flume does not give

- **WHEN** the same happens and flume's status gives no number of submissions
- **THEN** the follow says `a Claude mends it`

## MODIFIED Requirements

### Requirement: A follow says each change of a bolt's fix

Where flume's status of a bolt whose merge was asked for names a live fix, a follow SHALL look at the fix's place too, and SHALL say its stages, what it asks of the person with the command that answers it, and its end, as it does of a unit. Its text SHALL name it by the bolt's goal, and its JSON as `fix/<the fix's name>`.

#### Scenario: A fix that asks

- **WHEN** flume launches a fix of a bolt that was sent back, and the fix waits for an answer
- **THEN** the follow says the question once, with the `flume retry` that answers it, then the stage that works, and then the landing on the bolt's branch

### Requirement: A follow says what each agent was given

Where an agent begins a stage of a unit, a follow SHALL say so in one record: that the agent plans, where the stage writes a plan, writes, where it writes the work, or else works. For the first stage of a unit's place it SHALL name what the unit's launch gave: the unit's words, and the claims that the unit makes hold, as the first one's name and how many more. Of a later stage, a later start or a fix it SHALL name nothing given. A later start that mends no failure SHALL read `goes on`.

#### Scenario: A unit with one claim

- **WHEN** a follow launches the unit titled `Greet a friend`, which makes `a-greeting-is-friendly` hold, and its agent begins the stage `code`
- **THEN** the plain follow says `code      Greet a friend  a Claude writes, with your words and the rule a-greeting-is-friendly`

#### Scenario: A unit with three claims, and one with none

- **WHEN** the agents of a unit with three claims and of a unit with no claim begin
- **THEN** the first line ends with the first claim's name and `and 2 more`, and the second with `with your words`

#### Scenario: A later stage

- **WHEN** a unit's place goes on from the stage `propose` to the stage `apply`, each with an agent of its own
- **THEN** the record of `propose` says that a Claude plans, and that of `apply` that a Claude writes, which names no words and no rule

#### Scenario: A follow that comes later

- **WHEN** a follow starts while a unit's agent is at work in its first stage, whose start flume gives
- **THEN** it says what the agent does, with the unit's words and its rules, and in a terminal at the time when the agent began

### Requirement: A follow says each new commit of an agent once

While an agent works at a stage, and once the stage has ended, a follow SHALL say each commit that is new on the unit's branch, oldest first, by its subject. It SHALL take the branch's head from flume's status, and the subjects from the host's clone. It SHALL pass over merges and the commits of the branch that the place was cut from. Where the clone does not give the commits, it SHALL say none and ask at the next look.

#### Scenario: Two commits between two looks

- **WHEN** an agent at `code` makes the commits `test: greet a friend` and `feat: say hello friend` between two looks at the unit titled `Greet a friend`
- **THEN** the plain follow says `code      Greet a friend  wrote: test: greet a friend`, then the same of `feat: say hello friend`, and neither again

#### Scenario: A branch that takes its base

- **WHEN** a unit's branch gains a merge of its base with two commits of another unit, and then one commit of its agent
- **THEN** the follow says the agent's commit alone

#### Scenario: A clone that does not answer

- **WHEN** the clone does not give the commits at one look, and gives them at the next
- **THEN** the follow says nothing of them at the first, and each once at the next

### Requirement: A follow says how many of a unit's tasks are done

Where flume's status gives the tasks of a unit, a follow SHALL say how many of them are done, at the stage that works, at each change of that number. It SHALL say nothing of a unit with no tasks, and nothing before the first task is done.

#### Scenario: Tasks that are ticked

- **WHEN** looks at the unit titled `Greet a friend` at `apply` find 0, then 3, then 3 and then 4 of 13 tasks done
- **THEN** the plain follow says `apply     Greet a friend  3 of 13 tasks done` once and then `4 of 13 tasks done` once

### Requirement: A follow says how each agent ended

Where a stage at which a follow said an agent has delivered, the follow SHALL say that the agent is done, how many commits it made at the stage, and how long it took. It SHALL say that the agent made no commit only where the branch's head did not move. It SHALL leave out the count where it does not know each commit, and the time where neither flume nor a look of its own gives the start. An agent that stopped short SHALL be said by what its place waits for alone.

#### Scenario: One commit

- **WHEN** a follow sees an agent of the unit titled `Greet a friend` begin `code`, make one commit and deliver 92 seconds after it began
- **THEN** the plain follow says `code      Greet a friend  done, 1 commit in 1 min 32 s`

#### Scenario: No commit

- **WHEN** an agent delivers and the branch's head is where it was at the agent's start
- **THEN** the follow says `done`, with no commit, and how long it took

#### Scenario: A start that nobody saw

- **WHEN** a follow starts while an agent works at a stage whose start flume does not give, and the agent then delivers
- **THEN** the follow says `done` and gives no time

### Requirement: In a terminal the last line says what an agent does now

Where a follow prints text to a terminal with color, its last line SHALL be the look's live line: how many agents work and for how long the longest, how many ask, the person or an agent, and how many are on hold, with the note `Ctrl-C: nothing new starts, begun work goes on`. Where one agent alone works and waits for something it started, it SHALL say so, with since when and what. Records SHALL stand above it, and it SHALL be gone at the end. Elsewhere, and with `--json`, there SHALL be none.

#### Scenario: An agent at work

- **WHEN** 2 minutes and 10 seconds have passed since the one agent at work began, in a terminal
- **THEN** the live line's words are `1 at work for 2 min`

#### Scenario: An agent that waits for its checks

- **WHEN** flume's status gives the one agent at work as waiting, with its own task `run the suite` running since 4 minutes and 35 seconds
- **THEN** the live line's words are `1 waits for what it started 4 min ago: run the suite`

#### Scenario: Several agents

- **WHEN** three agents are at work at once, the first for 13 minutes, one unit asks the person and one is on hold
- **THEN** the live line's words are `3 at work for 13 min, 1 asks you, 1 on hold`

#### Scenario: A pipe

- **WHEN** the same run is followed with no terminal
- **THEN** it prints each record, no line that counts and no control sequence

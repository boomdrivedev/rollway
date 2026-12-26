# Spec Delta

## ADDED Requirements

### Requirement: A follow says what each agent was given

Where an agent begins a stage of a piece, a follow SHALL say so in one record. For the first stage of a unit's place it SHALL name what the unit's launch gave: the piece's words, and the claims that the unit makes hold, as the first one's name and how many more. Of a later stage, a later start or a fix it SHALL name nothing given. It SHALL say `begins` only where it saw the stage begin, and else `works`, or `works again` for a later start.

#### Scenario: A unit with one claim

- **WHEN** a follow launches the unit `greeting`, which makes `a-greeting-is-friendly` hold, and its agent begins the stage `code`
- **THEN** the follow says `code      greeting  a Claude begins, with the piece's words and the rule a-greeting-is-friendly`

#### Scenario: A unit with three claims, and one with none

- **WHEN** the agents of a unit with three claims and of a unit with no claim begin
- **THEN** the first line ends with the first claim's name and `and 2 more`, and the second with `with the piece's words`

#### Scenario: A later stage

- **WHEN** a unit's place goes on from the stage `propose` to the stage `apply`, each with an agent of its own
- **THEN** the record of `apply` says that a Claude begins, and names no words and no rule

#### Scenario: A follow that comes later

- **WHEN** a follow starts while a unit's agent is at work in its first stage
- **THEN** it says that a Claude works, with the piece's words and its rules, and not that one begins

### Requirement: A follow says each new commit of an agent once

While an agent works at a stage, and once the stage has ended, a follow SHALL say each commit that is new on the piece's branch, oldest first, by its subject. It SHALL take the branch's head from flume's status, and the subjects from the host's clone. It SHALL pass over merges and the commits of the branch that the place was cut from. Where the clone does not give the commits, it SHALL say none and ask at the next look.

#### Scenario: Two commits between two looks

- **WHEN** an agent at `code` makes the commits `test: greet a friend` and `feat: say hello friend` between two looks
- **THEN** the follow says `code      greeting  a Claude wrote: test: greet a friend`, then the same of `feat: say hello friend`, and neither again

#### Scenario: A branch that takes its base

- **WHEN** a piece's branch gains a merge of its base with two commits of another piece, and then one commit of its agent
- **THEN** the follow says the agent's commit alone

#### Scenario: A clone that does not answer

- **WHEN** the clone does not give the commits at one look, and gives them at the next
- **THEN** the follow says nothing of them at the first, and each once at the next

### Requirement: A follow says how many of a piece's tasks are done

Where flume's status gives the tasks of a piece, a follow SHALL say how many of them are done, at the stage that works, at each change of that number. It SHALL say nothing of a piece with no tasks, and nothing before the first task is done.

#### Scenario: Tasks that are ticked

- **WHEN** looks at a piece at `apply` find 0, then 3, then 3 and then 4 of 13 tasks done
- **THEN** the follow says `apply     greeting  3 of 13 tasks done` once and then `4 of 13 tasks done` once

### Requirement: A follow says how each agent ended

Where a stage at which a follow said an agent has delivered, the follow SHALL say that the agent is done, how many commits it made at the stage, and how long it took. It SHALL say that the agent made no commit only where the branch's head did not move. It SHALL leave out the count where it does not know each commit, and the time where neither flume nor a look of its own gives the start. An agent that stopped short SHALL be said by what its place waits for alone.

#### Scenario: One commit

- **WHEN** a follow sees an agent begin `code`, make one commit and deliver 92 seconds after it began
- **THEN** the follow says `code      greeting  a Claude is done, 1 commit in 1m 32s`

#### Scenario: No commit

- **WHEN** an agent delivers and the branch's head is where it was at the agent's start
- **THEN** the follow says that a Claude is done, with no commit, and how long it took

#### Scenario: A start that nobody saw

- **WHEN** a follow starts while an agent works at a stage whose start flume does not give, and the agent then delivers
- **THEN** the follow says that a Claude is done and gives no time

### Requirement: In a terminal the last line says what an agent does now

Where a follow prints text to a terminal, its last line SHALL say, while an agent works and nothing new comes, how long the agent has been at work, changed in place. Where flume's status says that the agent waits while something it started runs, the line SHALL say so instead, with since when and what where flume names them. Each record SHALL take the line's place, and the line SHALL be gone at the end. Into a file, a pipe or with `--json`, a follow SHALL print no such line.

#### Scenario: An agent at work

- **WHEN** 2 minutes and 10 seconds have passed since an agent began, in a terminal
- **THEN** the last line is `code      greeting  at work for 2m 10s`

#### Scenario: An agent that waits for its checks

- **WHEN** flume's status gives an agent as waiting, with its own task `run the suite` running since 4 minutes and 35 seconds
- **THEN** the last line is `code      greeting  waits for what it started 4m 35s ago: run the suite`

#### Scenario: Several agents

- **WHEN** three agents are at work at once
- **THEN** the last line names the one at work longest and says that 2 more agents run

#### Scenario: A pipe

- **WHEN** the same run is followed with no terminal
- **THEN** it prints each record, no line that counts and no control sequence

### Requirement: A follow says once that flume is slow, and asks again

Where flume gives no answer to a read within the read's limit, a follow SHALL say `Flume is slow to answer; asked again in 30 s`, and ask again after that time, its first pass included. In a terminal that SHALL be the last line, changed in place, and elsewhere one record until flume answers. Of such a read it SHALL NOT say that a piece is not recorded or not started.

#### Scenario: One slow status

- **WHEN** flume gives no answer in time to one status of a piece, and answers the next
- **THEN** the follow says once that flume is slow, never says `not recorded`, and goes on until the piece lands

#### Scenario: A slow read after a launch

- **WHEN** flume takes a unit's launch and gives no answer in time to the read after it
- **THEN** the follow says that flume is slow, a later pass records the unit's start, and flume holds one launch of it

### Requirement: A follow ends where flume stays silent

Where flume gave no answer to any read for 30 minutes, a follow SHALL end with exit 1. It SHALL say that what flume did since is not recorded, that what runs goes on, and the command that follows it again.

#### Scenario: Flume stays silent

- **WHEN** flume gives no answer to any read for 30 minutes
- **THEN** the follow ends with exit 1, says once that what flume did since is not recorded, and gives `rollway run --follow` for the drive

### Requirement: A follow with --json gives the facts of an agent as fields

With `--json`, each record of an agent SHALL give its facts as fields beside those that each record has: the agent's program, the claims given by name and version and whether the piece's words were, a commit with its subject, the tasks done and in all, the number of commits, and the start and the end. The record of a slow flume SHALL give when it is asked again. Each time SHALL be RFC 3339 in UTC in a field whose name ends in `_at`, and a fact that is not known SHALL be null.

#### Scenario: The end of an agent as JSON

- **WHEN** a follow with `--json` says that an agent is done with one commit
- **THEN** the object gives `change` as `done`, `commits` as 1, `started_at` and `finished_at`, and `subject` and `tasks` as null

## MODIFIED Requirements

### Requirement: A pass that cannot read flume first does nothing

Where flume does not answer the first read of a pass, or refuses it, `rollway run` SHALL be refused with flume's words, and SHALL ask for no launch and write nothing. Where the read after the launches fails, or its write does, the answer SHALL name each unit that flume launched and why its start is not recorded, and the next pass SHALL record it. With `--follow`, a read that gets no answer in time SHALL be asked again instead.

#### Scenario: flume does not answer

- **WHEN** flume refuses the first read of a pass
- **THEN** `rollway run` is refused with flume's words, flume is asked to run nothing, and the store gains no event

#### Scenario: The read after the launches fails

- **WHEN** flume takes a unit's launch and refuses the read after it
- **THEN** the answer names the unit as launched and not recorded, with flume's words

#### Scenario: A follow whose first read is slow

- **WHEN** flume gives no answer in time to the first read of a follow, and answers the next
- **THEN** the follow is not refused, and its next pass does what is due

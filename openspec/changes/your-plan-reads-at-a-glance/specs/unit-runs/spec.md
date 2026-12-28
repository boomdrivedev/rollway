# Spec Delta

## MODIFIED Requirements

### Requirement: In a terminal the last line says what an agent does now

Where a follow prints text to a terminal with color, its last line SHALL be the look's live line. While an agent works and nothing new comes, it SHALL say how long the agent has been at work, changed in place. Where flume's status says that the agent waits while something it started runs, it SHALL say so instead, with since when and what where flume names them. Each record SHALL stand above it, and it SHALL be gone at the end. Elsewhere, and with `--json`, a follow SHALL print no such line.

#### Scenario: An agent at work

- **WHEN** 2 minutes and 10 seconds have passed since an agent began, in a terminal
- **THEN** the live line's words are `code greeting: at work for 2 min`

#### Scenario: An agent that waits for its checks

- **WHEN** flume's status gives an agent as waiting, with its own task `run the suite` running since 4 minutes and 35 seconds
- **THEN** the live line's words are `code greeting: waits for what it started 4 min ago: run the suite`

#### Scenario: Several agents

- **WHEN** three agents are at work at once
- **THEN** the last line names the one at work longest and says that 2 more agents run

#### Scenario: A pipe

- **WHEN** the same run is followed with no terminal
- **THEN** it prints each record, no line that counts and no control sequence

### Requirement: A follow says once that flume is slow, and asks again

Where flume gives no answer to a read within the read's limit, a follow SHALL say that flume is slow to answer and is asked again in 30 s, and ask again after that time, its first pass included. In a terminal with color that SHALL be the live line, with how long flume has been slow, and elsewhere one record, `Flume is slow to answer; asked again in 30 s`, until flume answers. Of such a read it SHALL NOT say that a unit is not recorded or not started.

#### Scenario: One slow status

- **WHEN** flume gives no answer in time to one status of a piece, and answers the next
- **THEN** the follow says once that flume is slow, never says `not recorded`, and goes on until the piece lands

#### Scenario: A slow read after a launch

- **WHEN** flume takes a unit's launch and gives no answer in time to the read after it
- **THEN** the follow says that flume is slow, a later pass records the unit's start, and flume holds one launch of it

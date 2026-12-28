# Spec Delta

## ADDED Requirements

### Requirement: In a terminal the live line says that flume is slow

Where a follow prints text to a terminal with color, its live line SHALL say that flume is slow, with for how long, and no record SHALL say it. Elsewhere one record SHALL say it.

#### Scenario: A slow place in a terminal

- **WHEN** flume takes longer than 30 seconds for the place of a unit at work, in a terminal with color
- **THEN** the live line says `Flume is slow to answer; the work goes on` with for how long, and no record says it

## MODIFIED Requirements

### Requirement: In a terminal the last line says what an agent does now

Where a follow prints text to a terminal with color, its last line SHALL be the look's live line. While an agent works and nothing new comes, it SHALL say how long the agent has been at work, changed in place. Where the look read the whole status, and it says that the agent waits for something it started, it SHALL say so instead, with since when and what. Each record SHALL stand above it, and it SHALL be gone at the end. Elsewhere, and with `--json`, a follow SHALL print no such line.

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

Where flume takes longer than 30 seconds for a read of a place, a follow SHALL say `Flume is slow to answer; the work goes on`, and SHALL go on with the other places, launches and ends. Where a read of its launches or of a clone gets no answer in time, it SHALL say `Flume is slow to answer; asked again in 30 s`, and ask again then, its first pass included. It SHALL say either once until flume answers in time.

#### Scenario: One slow status

- **WHEN** flume gives no answer in time to one status of a unit, and answers the next
- **THEN** the follow says once that flume is slow, never says `not recorded`, and goes on until the unit lands

#### Scenario: Three units under a flume that takes a minute

- **WHEN** flume takes 60 seconds for each answer about a place, and three units are at work, one of which asks a question
- **THEN** each unit is said as started and as landed, the question is said, flume's slowness is said once, and nothing reads as lost

#### Scenario: A slow read after a launch

- **WHEN** flume takes a unit's launch and gives no answer in time to the read after it
- **THEN** the follow says that flume is slow, a later pass records the unit's start, and flume holds one launch of it

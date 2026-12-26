# Spec Delta

## ADDED Requirements

### Requirement: An ask that waits says what its planning agent reads and does

While an ask waits, it SHALL say of its run's agents what a follow says of a unit's: each commit, the end, and in a terminal the last line. At an agent's start it SHALL say that the agent plans, with the claims that the ask named, as the first one's name and how many more. A stage of the run that Rollway itself works at SHALL stay one line.

#### Scenario: A planning run with one claim

- **WHEN** an ask to make `a-greeting-is-friendly` hold waits, and the run's agent begins the stage `answer`
- **THEN** the ask says `answer    planning  a Claude plans, with the rule a-greeting-is-friendly`

#### Scenario: The run's own stages

- **WHEN** the run goes through `walk`, `answer` and `propose`, and the agent makes one commit at `answer`
- **THEN** the ask says that Rollway works at `walk` and at `propose`, and between them the agent's start, its commit and its end

### Requirement: An ask that waits asks a slow flume again

Where flume gives no answer in time while an ask waits, the ask SHALL say so and ask again as a follow does. Where flume gave no answer for 30 minutes, the ask SHALL end with exit 1, saying that the planning run goes on and the command that gives its proposal.

#### Scenario: A slow status of the run

- **WHEN** flume gives no answer in time to one status of the run, and answers the next
- **THEN** the ask says once that flume is slow, and goes on until the proposal stands

#### Scenario: Flume stays silent

- **WHEN** flume gives no answer for 30 minutes while an ask waits
- **THEN** the ask ends with exit 1, says that the planning run goes on, and gives `rollway proposals` for the drive

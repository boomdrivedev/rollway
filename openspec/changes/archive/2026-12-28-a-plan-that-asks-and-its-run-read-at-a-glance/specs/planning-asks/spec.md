# Spec Delta

## MODIFIED Requirements

### Requirement: An ask that waits says what its planning agent reads and does

While an ask waits, it SHALL say of its run's agents what a follow says of a unit's: each commit, the end, and in a terminal the last line. At an agent's start it SHALL say that the agent plans, with the claims that the ask named, as the first one's name and how many more. A stage of the run that Rollway itself works at SHALL stay one line. In a terminal with color these SHALL stand under `Your plan is being made`, and no name of a stage SHALL stand there.

#### Scenario: A planning run with one claim

- **WHEN** an ask to make `a-greeting-is-friendly` hold waits, and the run's agent begins the stage `answer`
- **THEN** the ask says `answer    planning  a Claude plans, with the rule a-greeting-is-friendly`

#### Scenario: The run's own stages

- **WHEN** the run goes through `walk`, `answer` and `propose`, and the agent makes one commit at `answer`
- **THEN** the ask says that Rollway works at `walk` and at `propose`, and between them the agent's start, its commit and its end

#### Scenario: An ask in a terminal

- **WHEN** the same run is waited for in a terminal with color
- **THEN** `Your plan is being made` stands once with the time, and under it that Rollway works on it and that a Claude plans, with no `walk`, `answer` or `propose`

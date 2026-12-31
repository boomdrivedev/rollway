# Spec Delta

## MODIFIED Requirements

### Requirement: An answer that approves names the command that follows the work

Where an answer approves the proposal on a drive with no cloud and the command returns, it SHALL give `rollway run --follow` as the command to run next, after `See it:`, or after `Start it:` where the run did not start and no resident runs. A drop of the last part that waited approves a proposal whose other parts have a yes. It starts no run, so its text SHALL give that command as the one that starts the work, or, while the resident runs, say that Rollway starts it within a minute.

#### Scenario: A drop of the last part

- **WHEN** a member approves one part of a proposal of two on a drive with no cloud, and another then drops the other part
- **THEN** no run is started, and the second answer says that the proposal is approved and ends with `Start it and watch: rollway run --follow`

#### Scenario: A drop of the last part while the resident runs

- **WHEN** the same is done while `rollway host` runs
- **THEN** the second answer says `Rollway starts it by itself within a minute.` and ends with `See it: rollway run --follow`

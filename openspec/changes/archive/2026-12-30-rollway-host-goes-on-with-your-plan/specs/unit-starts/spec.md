# Spec Delta

## MODIFIED Requirements

### Requirement: A signed unit starts at once and is followed

Once the yes is written, on a drive with no cloud, the command SHALL say the unit's name and start the drive's run in the background, as an approval does. It SHALL then print the run's lines and end as the run ends, as `rollway run --follow` does. Where the run cannot start, the yes SHALL stand, and it SHALL say why, as an approval does. On a drive with the cloud, whose broker starts the unit, it SHALL say so and exit 0. With `--json` each value SHALL be one object on a line.

#### Scenario: From words to the landing

- **WHEN** a person starts a unit on a drive with no cloud and nothing else in its plan, and Flume lands it
- **THEN** the command says the unit's name, that it started and that it landed, and exits 0, with no second command

#### Scenario: The person stops the following

- **WHEN** the person presses Ctrl-C while the command follows the unit
- **THEN** the unit goes on, and the command gives `rollway run --follow`

#### Scenario: A run that does not start

- **WHEN** the run's program does not start after the yes of a start is written
- **THEN** the command exits 0, says the unit's name and why nothing started, and gives `rollway run --follow`, and the plan holds the unit queued with its signed yes

#### Scenario: A drive with the cloud

- **WHEN** a person starts a unit on a drive that an account's `host.toml` attaches to the cloud
- **THEN** the store holds the signed yes, Flume is asked to launch nothing, and the command says that the cloud starts the unit

#### Scenario: A run that does not start while the resident runs

- **WHEN** the same happens while `rollway host` runs
- **THEN** the command says why nothing started and `Rollway starts it by itself within a minute.`, and gives `rollway run --follow` after `See it:`

# Spec Delta

## MODIFIED Requirements

### Requirement: A signed unit starts at once and is followed

Once the yes is written, on a drive with no cloud, the command SHALL say the unit's name, print the lines of the resident's run and end as that run ends, as `rollway run --follow` does. It SHALL start no run. Where no resident answers and none can be started, or no run reads the yes in time, the yes SHALL stand, and it SHALL say so as an approval does. On a drive with the cloud, whose broker starts the unit, it SHALL say so and exit 0. With `--json` each value SHALL be one object on a line.

#### Scenario: From words to the landing

- **WHEN** a person starts a unit on a drive with no cloud and nothing else in its plan, and Flume lands it
- **THEN** the command says the unit's name, that it started and that it landed, and exits 0, with no second command

#### Scenario: The person stops the following

- **WHEN** the person presses Ctrl-C while the command follows the unit
- **THEN** the resident's run and the unit go on, and the command gives `rollway run --follow`

#### Scenario: A run that does not start

- **WHEN** no resident answers after the yes of a start is written, and none can be started
- **THEN** the command exits 0, says the unit's name and `Nothing started: no rollway host runs.`, and gives `Start it: rollway host`, and the plan holds the unit queued with its signed yes

#### Scenario: A drive with the cloud

- **WHEN** a person starts a unit on a drive that an account's `host.toml` attaches to the cloud
- **THEN** the store holds the signed yes, Flume is asked to launch nothing, and the command says that the cloud starts the unit

#### Scenario: A run that does not start while the resident runs

- **WHEN** the resident runs, and no run reads the yes within 30 seconds
- **THEN** the command exits 0, says the unit's name and that no run has said yet that it read it, and gives `rollway run --follow` after `See it:`

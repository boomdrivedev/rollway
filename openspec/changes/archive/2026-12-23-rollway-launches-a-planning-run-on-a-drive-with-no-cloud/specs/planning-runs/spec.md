## ADDED Requirements

### Requirement: A run whose brief names no place takes its place from flume

Where a brief names no place, a planning command SHALL take as the brief's place the one that `FLUME_PLACE_ID` names, the id that flume gives a command stage's run, an empty value passed over. A value that is not 32 lowercase hexadecimal digits SHALL be refused, naming the variable, before a store is opened. A place that the brief names SHALL stand.

#### Scenario: The place that flume gives

- **WHEN** `rollway planning propose` runs on a brief with a null place, with `FLUME_PLACE_ID` naming a place
- **THEN** the proposal that the store holds names that place

#### Scenario: A brief that names its place

- **WHEN** a planning command runs on a brief that names one place, with `FLUME_PLACE_ID` naming another
- **THEN** the run's place is the brief's

#### Scenario: A value of another form

- **WHEN** a planning command runs on a brief with a null place, with `FLUME_PLACE_ID` set to `a/b`
- **THEN** it is refused with words that name `FLUME_PLACE_ID`, exit 1, and no store is opened

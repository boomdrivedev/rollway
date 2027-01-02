# Spec Delta

## ADDED Requirements

### Requirement: The module gives of a waiting proposal what still waits

For a proposal that waits, the module's `proposed`, `part_standings` and the readings beside them SHALL give only the bolts and units that still wait, and for one that ended all that it held, each as its own answer found it. A standing whose text has none of the fields that say what is work SHALL read as one of which nothing is work.

#### Scenario: One of three bolts is work

- **WHEN** a JavaScript host gives `proposed` and `part_standings` the standing that `judge` leaves at a yes for one of three bolts
- **THEN** each gives the other two bolts and their units, with the `state` `waiting`

#### Scenario: A yes for one bolt in the module

- **WHEN** the module's `judge` and the machine's build each judge the table of cases, those of a yes for some bolts among them
- **THEN** both give the same verdicts

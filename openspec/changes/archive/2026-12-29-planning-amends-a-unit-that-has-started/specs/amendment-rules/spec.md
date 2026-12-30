# Spec Delta

## ADDED Requirements

### Requirement: One function says what an attempt rests on

One function of the rules SHALL give, from a unit's claims in the plan, the amendments of one attempt in the store's order and the ids of those that were refused, the versions that the attempt rests on, and the last amendment that counts. Each amendment that counts SHALL put its newer versions in the place of those that it replaces.

#### Scenario: Two amendments in a row

- **WHEN** a unit's plan names version 1 of a rule, one amendment replaces it by version 2, and a second follows the first and replaces version 2 by version 3
- **THEN** the attempt rests on version 3, and the second is the last that counts

#### Scenario: No amendment

- **WHEN** an attempt has no amendment
- **THEN** it rests on what the plan names, and none is the last

### Requirement: An amendment that cannot stand does not count

An amendment SHALL NOT count where it was refused, where it follows another than the last one that counts, or where it replaces a version that the attempt does not rest on. One that waits SHALL count.

#### Scenario: A refused amendment and one that follows it

- **WHEN** the first of two amendments was refused, and the second follows it
- **THEN** neither counts, and the attempt rests on what the plan names

#### Scenario: An amendment that takes the place of a refused one

- **WHEN** an amendment was refused, and a later one follows none and replaces the same version
- **THEN** the later one counts

#### Scenario: The same line as the judge's

- **WHEN** any amendments of an attempt are judged, and each that the judge refuses is given as refused
- **THEN** the versions rested on are those that the judge's hand-overs and waits leave

# Spec Delta

## ADDED Requirements

### Requirement: A brief gives the notes that were written on the unit's bolt

Where a member wrote notes on a yes for some bolts of a proposal, the brief of a unit's launch SHALL give them only to the units that the yes named. It SHALL give no notes of a send back that came once the unit was work.

#### Scenario: Two yeses with notes

- **WHEN** a member approves bolt A with one note and then bolt B with another, and a unit of each is launched
- **THEN** each brief holds the note of its own yes alone

## MODIFIED Requirements

### Requirement: A brief with no answer from Boom names the intents of its part

Where nobody read the claims' intents in Boom, the brief of a unit's launch SHALL name the intents of the unit's part of the newest proposal that made work of it, also while the rest of that proposal waits, by their versions, and SHALL say that they are the part's. A proposal that nobody approved SHALL give none, and nor SHALL a part with no yes, as one that a member dropped.

#### Scenario: A Boom that does not answer

- **WHEN** the brief is composed of a unit whose part of an approved proposal names an intent, and nobody read its claims in Boom
- **THEN** the brief names the intent by its version as one of the part's, with `boom intent show` and its name

#### Scenario: A waiting proposal that names another intent

- **WHEN** a proposal that waits names another intent for the same unit, with no yes for its bolt, and nobody read its claims in Boom
- **THEN** the brief names the approved proposal's intent alone

#### Scenario: A dropped part that names another intent

- **WHEN** a member dropped the unit's part of a newer proposal, which another part's yes approved, and nobody read the unit's claims in Boom
- **THEN** the brief names the intent of the earlier proposal's approved part alone

#### Scenario: A unit of a proposal that still waits

- **WHEN** a member approved one bolt of a proposal, new work with a new parts set then joined the rest, and a unit of that bolt is launched
- **THEN** the brief names the intent that the proposal's parts name for the unit

# Spec Delta

## ADDED Requirements

### Requirement: An end's words are cleaned before they are written

Where Flume's words for the end of a unit's launch hold a path of the computer or a secret, Rollway SHALL write the end with a stand-in in the place of each, `<path>`, `<home>` or `<secret>`. It SHALL cut words of more than 4,000 characters and end them with `…`. This SHALL hold for a refusal in Flume's answer and for an end that Flume's store holds. No words of Flume's SHALL keep the store from taking the end.

#### Scenario: A refusal with a path in its words

- **WHEN** flume refuses a unit's launch with the reason `the clone at /Users/ada/code/atlas has no branch bolt/the-bolt`
- **THEN** the unit came back, and its end and the answer hold `the clone at <path> has no branch bolt/the-bolt`

#### Scenario: A refusal with a secret in its words

- **WHEN** flume refuses a unit's launch in words that hold a token
- **THEN** the unit came back, and neither its end nor the answer holds the token

#### Scenario: An end of flume's store with a path in its reason

- **WHEN** flume's store holds the end of a started unit's place, dropped or refused, with a reason that holds a path
- **THEN** the pass writes the end with `<path>` in the path's place, and the unit came back

#### Scenario: Any words

- **WHEN** the property runs over words of any characters and any length, with paths and secrets among them
- **THEN** the store's check takes the end that Rollway makes of each

### Requirement: Each refusal of a pass is written by itself

Where flume refuses the launches of several units in one pass, Rollway SHALL write the end of each in a write of its own. Where the store does not take one, the answer SHALL name that unit as not recorded, with why, and the end of each other SHALL be written.

#### Scenario: Two refusals, one with a path in its words

- **WHEN** flume refuses the launches of two units in one pass, the first in words that hold a path
- **THEN** the plan holds the end of each, and both units came back with their own words

#### Scenario: Two refusals, one that the store does not take

- **WHEN** flume refuses the launches of two units in one pass, and another command ended the first one's try meanwhile, so that the rules refuse its end
- **THEN** the second unit's end is written and it came back, and the answer names the first alone as not recorded

## MODIFIED Requirements

### Requirement: A unit that flume does not start stops no other

Where flume refuses to run a unit, also since no lock records its kind or since flume does not know an option of the launch, the unit SHALL come back, and the answer SHALL name it with flume's words and the command that locks the kind, where that is why. Where flume did not run, broke or gave no answer, the unit SHALL stay started, the answer SHALL name it with why, and each later pass SHALL ask for the same launch again. Rollway SHALL go on to the next unit whose turn has come.

#### Scenario: A bolt whose branch does not stand

- **WHEN** flume refuses the launch of one unit because its base is gone, and takes the launch of the next
- **THEN** the first unit came back and the answer gives flume's words for it, and the second is started

#### Scenario: A kind that no lock records

- **WHEN** flume refuses a unit's launch because no lock records its kind, a person locks it, and another pass runs
- **THEN** the first answer says that the unit came back, with flume's words and the command that locks the kind, the second pass asks flume for nothing of it, and a pass after `rollway retry` starts it by the id of a second try

#### Scenario: A flume that did not run

- **WHEN** flume does not run at a unit's launch, and runs at the next pass
- **THEN** no end is written, the first answer names the unit as not started with why, and the next pass asks by the same id and starts it

### Requirement: A unit's launch is never asked for without its id

Where flume does not take the id of a unit's launch, Rollway SHALL NOT ask for the launch with none, since nothing would tell its place from another. Where flume refuses the launch for its id, or does not know the option, the unit SHALL come back with flume's words.

#### Scenario: A flume that gives the ids itself

- **WHEN** flume refuses a unit's launch because the launches of the drive get their ids from flume
- **THEN** flume was asked once, and the unit came back with flume's words

#### Scenario: A flume that knows no id

- **WHEN** flume answers a unit's launch with the error of an option that it does not know
- **THEN** flume was asked by the id alone, one end of the try is written, refused, and the unit came back with flume's words

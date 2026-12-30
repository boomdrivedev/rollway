# Spec Delta

## ADDED Requirements

### Requirement: rollway status names each amendment that is not taken

On a drive with no cloud, `rollway status` SHALL give, after what is queued, each amendment that no place took, judged as a pass judges it, and SHALL hand none over. Its JSON SHALL hold them as `amendments`, each with its unit's repository and name, its launch, its id, `answer` as `due`, `waits` or `refused`, its `reason` and its words. The `reason` of a refusal SHALL be the published one: `landed`, `ended`, `follows`, `claims` or `made_by`; else null.

#### Scenario: One refused for each reason

- **WHEN** the store holds an amendment that fails each of the five checks and one that Flume holds, and `rollway status --json` is run
- **THEN** `amendments` holds the five, each `reason` is its word of the published answer, and the one that Flume holds is not named

#### Scenario: One that the next pass hands over

- **WHEN** a good amendment and one whose accept is not read stand for two units, and `rollway status --json` is run
- **THEN** the first is `due` and the second `waits`, each `reason` is null, and Flume is asked to keep nothing

#### Scenario: A place that Flume removed

- **WHEN** an amendment came to work that had landed, Flume then removed the place, and `rollway status --json` is run
- **THEN** the amendment is `refused` with `landed`

### Requirement: rollway status asks Flume to keep nothing

`rollway status` SHALL NOT ask Flume to keep an amendment. So it SHALL give one that Flume would not keep as `due`, since Flume says so only when it is asked to keep it.

#### Scenario: One that Flume would not keep

- **WHEN** a pass had the answer `not_kept` for an amendment, and `rollway status --json` is run
- **THEN** the amendment is `due`, and Flume is asked to keep nothing

### Requirement: rollway status judges no amendment where the cloud does

On a drive with the cloud, whose broker answers each amendment, `rollway status` SHALL give `amendments` as null and SHALL ask Boom and Flume for nothing of one. On a drive whose store holds no amendment it SHALL give an empty list, and SHALL ask Boom and Flume for nothing of one either.

#### Scenario: A drive with the cloud and one with no amendment

- **WHEN** `rollway status --json` runs on an attached drive that holds an amendment, and on a drive with no cloud that holds none
- **THEN** the first gives `amendments` as null and the second as an empty list, and neither reads Boom's log

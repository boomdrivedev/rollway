# Spec Delta

## MODIFIED Requirements

### Requirement: In a session with a place a start only proposes

Where `--place`, `FLUME_PLACE_ID` or `FLUME_PLACE` gives the session a place, `rollway start` SHALL only propose the unit, as a draft of it does: it SHALL join the proposal that waits for the repository, else make one. It SHALL ask no key and start nothing. The proposal, or the change that joins, SHALL name the place by the id of `--place`, else of `FLUME_PLACE_ID`, else none. The answer SHALL give the proposal's id and sheet, and the `rollway approve` with which a person answers it.

#### Scenario: An agent types it

- **WHEN** `rollway start` runs with `FLUME_PLACE` set, and again in another repository with `--place` and a place's id
- **THEN** each exits 0 with a waiting proposal of the words and `rollway approve <id>`, the second names the place, no key is asked, and Flume is asked to launch nothing

#### Scenario: An agent types it while a proposal waits

- **WHEN** `rollway start` runs with `--place` and a place's id, in a repository that a waiting proposal covers
- **THEN** it exits 0, no second proposal is made, the unit is a change of the waiting proposal that names the place, the answer gives that proposal's id and `rollway approve` with it, no key is asked, and Flume is asked to launch nothing

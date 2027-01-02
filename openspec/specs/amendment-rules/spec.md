# amendment-rules Specification

## Purpose
Says which amendments of a unit's running attempt go to its place, which wait and which are refused. It decides from the drive's own records, by one function that the command line and the cloud share.

## Requirements

### Requirement: One function judges the amendments of an attempt

Rollway's rules SHALL judge the amendments of one attempt of a unit from what the caller gives alone, and SHALL read and keep nothing else. The answer SHALL hold, for each amendment in the store's order, that it is handed over, that it waits with what it waits for, or that it is refused with one reason and the words of why. An amendment whose id the attempt has already taken, or that an earlier one of the list has, SHALL get no answer.

#### Scenario: An amendment behind which all stands

- **WHEN** an open attempt has one amendment, made by a planning run of its writer, whose one claim is in force by a member's signed accept and replaced the version that the unit's plan names
- **THEN** the answer is to hand it over

#### Scenario: The same id twice

- **WHEN** the list holds one amendment twice, and another whose id the attempt has taken
- **THEN** the answer holds the first alone, once

### Requirement: An amendment of work that is over is refused

Where the attempt landed, each of its amendments SHALL be refused with `landed`, and where it ended in another way, with `ended`, whatever else is wrong with it. An attempt that waits for room or in the merge queue SHALL count as open. Where the attempt has no place yet, an amendment that no other check refuses SHALL wait for the place.

#### Scenario: Work that landed

- **WHEN** an attempt landed, and its amendment names no planning run
- **THEN** the amendment is refused with `landed`

#### Scenario: Work that ended

- **WHEN** an attempt was dropped, and an amendment of it follows
- **THEN** the amendment is refused with `ended`

#### Scenario: An attempt with no place

- **WHEN** an attempt has no place yet, and its amendment passes every other check
- **THEN** the amendment waits, and the answer says that it waits for the place

### Requirement: A planning run of the amendment's writer made it

An amendment SHALL be refused with `made_by` where it names no planning run, or one that the caller's records do not give to the host that wrote the amendment. A drive with no cloud SHALL have one writer, which has no host id. This check SHALL come before any wait, so that an amendment which no planning run made holds back no other.

#### Scenario: Who made it

- **WHEN** one amendment names no planning run, a second a place that is no planning run, and a third a planning run of another host than its writer
- **THEN** each is refused with `made_by`

#### Scenario: One that no run made comes before a good one

- **WHEN** an amendment that names no planning run, and whose accept is not read, comes before one behind which all stands
- **THEN** the first is refused with `made_by`, and the second is handed over

### Requirement: Each amendment follows the last one that was taken

An amendment SHALL be refused with `follows` unless it names the newest amendment that its attempt has taken, or none where it has taken none. One that the same answer hands over SHALL count as taken for those after it. Behind an amendment that waits, each later one of the attempt that `made_by` does not refuse SHALL wait too, and its answer SHALL name the one that it waits for.

#### Scenario: Two written at once

- **WHEN** two good amendments of one attempt follow the same one
- **THEN** the first in the store's order is handed over, and the second is refused with `follows`

#### Scenario: Two in a row

- **WHEN** a good amendment follows the last one taken, and a second good one follows the first and replaces the version that the first names
- **THEN** both are handed over, in that order

#### Scenario: One that follows an amendment left out

- **WHEN** the caller leaves out an amendment that its host did not keep, and gives a later one that follows it and a good one that follows none
- **THEN** the first is refused with `follows`, and the second is handed over

#### Scenario: One behind another that waits

- **WHEN** the accept of an attempt's first amendment is not read yet, and a second amendment follows the first
- **THEN** both wait, and the second waits for the first by its id

### Requirement: Each claim of an amendment is the newest in force

Each `claim` of an amendment SHALL be a version that Boom holds as accepted. The amendment SHALL wait where Boom gives no such version yet, or gives it as proposed. It SHALL be refused with `claims` where that version was rejected, withdrawn or replaced. A refusal for one claim of an amendment SHALL stand before a wait for another.

#### Scenario: The state of the newer version

- **WHEN** amendments name a version that Boom does not give, one that is proposed, one that was rejected, one that was withdrawn and one that a newer version replaced
- **THEN** the first two wait and the other three are refused with `claims`, each naming the version

#### Scenario: One claim waits and another is wrong

- **WHEN** an amendment names one claim whose version is proposed, and one whose version was replaced
- **THEN** it is refused with `claims`, naming the second

### Requirement: A member's signed accept stands behind each claim

An accept of a version SHALL count only where Boom counts its entry, its signed text accepts that version, its signature verifies in Boom's namespace, and the drive's ledger gives the member of its key. The amendment SHALL wait where no such entry was read yet, or where the ledger is not complete and does not know the key. It SHALL be refused with `claims` where entries accept the version and none of them is a member's.

#### Scenario: An accept that has not arrived

- **WHEN** Boom gives a version as accepted, and no entry that accepts it was read
- **THEN** the amendment waits for the accept, and the answer names the version

#### Scenario: An accept that no member signed

- **WHEN** the one entry that accepts a version has no signature, a signature of other bytes, or a key that a complete ledger does not hold
- **THEN** the amendment is refused with `claims`

#### Scenario: A ledger that is not complete

- **WHEN** an accept verifies by a key that the ledger does not hold, and the ledger says why it is not complete
- **THEN** the amendment waits, with the ledger's words

#### Scenario: An accept of one version and an accept of several

- **WHEN** one accept names its version alone, and another names a list of versions
- **THEN** each counts for each version that its signed text names

### Requirement: Each claim replaced the version that the unit rests on

A unit SHALL rest on the claims that its plan names, as each amendment that its attempt took moved them. Each `replaces` of an amendment SHALL be a version that the unit rests on, and its `claim` SHALL have replaced it, directly or through the versions between, where a version of another claim that supersedes it counts as a newer one. Else the amendment SHALL be refused with `claims`. It SHALL wait where Boom's answer does not reach from one version to the other.

#### Scenario: Through the versions between

- **WHEN** a unit rests on a claim's first version, and an amendment names the third, which is based on the second, which is based on the first
- **THEN** the amendment is handed over

#### Scenario: A claim of another name

- **WHEN** a unit rests on a claim that a claim of another name superseded, and an amendment names the two
- **THEN** the amendment is handed over

#### Scenario: A version that a person took out of force

- **WHEN** an amendment names a version whose status in Boom is `deprecated`
- **THEN** it is refused with `claims`, and the words say that the version is deprecated

#### Scenario: A version that the unit does not rest on

- **WHEN** an amendment replaces a version that the plan named and that an amendment already taken moved, or one that the unit never rested on
- **THEN** it is refused with `claims`, naming that version

#### Scenario: Two versions with no line between them

- **WHEN** an amendment names an accepted version, and the version that it says it replaced is of another claim that nothing superseded
- **THEN** it is refused with `claims`

### Requirement: A version names each claim that it superseded

A version that the rules are given SHALL give in `supersedes` the list of each version of another claim that it took the place of, empty where there is none. It SHALL count as the newer one of each of them.

#### Scenario: A claim that superseded several

- **WHEN** a unit rests on one of three claims that one version superseded, and an amendment names that version in its place
- **THEN** the amendment is handed over

### Requirement: The same records give the same answer

For the same attempt, the same amendments in the store's order and the same records, the rules SHALL give the same answer each time, with the same reason and the same words, whatever the order of the planning runs, the versions, the accepts and the ledger's keys. The answer SHALL depend on no time and on no earlier answer.

#### Scenario: The records in another order

- **WHEN** a generated attempt is judged, and is judged again with its planning runs, versions, accepts and keys each in another order
- **THEN** the two answers are the same text

### Requirement: No amendment passes with one check failed

For every attempt and every list of amendments, the rules SHALL hand over none for which any one check fails or cannot be judged, and SHALL hand over at most one of those that follow the same amendment.

#### Scenario: One fault in a good amendment

- **WHEN** a generated good amendment gets one fault of any check, or loses one record that a check reads
- **THEN** no answer hands it over

#### Scenario: Many amendments of one attempt

- **WHEN** a list of generated amendments of one attempt is judged
- **THEN** each one handed over follows the one handed over before it, and the first follows the last one taken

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

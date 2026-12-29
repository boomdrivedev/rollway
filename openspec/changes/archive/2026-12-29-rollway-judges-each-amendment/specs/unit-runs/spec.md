# Spec Delta

## ADDED Requirements

### Requirement: A pass judges each amendment that Flume does not hold

On a drive with no cloud, a pass SHALL judge, after its launches are recorded, each amendment of the store that Flume does not hold with the place of its attempt, by the one function of Rollway's rules. It SHALL give the function what Rollway's store, Boom, the drive's ledger and Flume's own records hold. An amendment whose id Flume gives with the place SHALL be neither judged nor handed over again.

#### Scenario: A good amendment of a running unit

- **WHEN** a pass finds one amendment of a started unit, and the place's `amendments` in Flume are empty
- **THEN** Flume is asked once to keep the amendment, and the answer names it as handed over

#### Scenario: One that Flume holds

- **WHEN** a pass stopped after Flume kept an amendment, and a next pass runs
- **THEN** the next pass reads the amendment in the place's status, asks Flume to keep nothing, and names nothing of it

#### Scenario: A drive with no amendment

- **WHEN** a pass runs on a drive whose store holds no amendment
- **THEN** it reads Boom's log for none, and asks Flume for the status of no place for one

### Requirement: Flume's own records say what a planning run is

A pass SHALL count an amendment's `made_by` as a planning run only where this host's Flume holds a place of that id, in this drive, whose kind is Rollway's planning kind, live or ended. It SHALL read Flume's records from their start for this, wherever its own position is. An amendment that names a host SHALL be refused with `made_by`, since a drive with no cloud gives none.

#### Scenario: A planning run that ended before the last pass

- **WHEN** an amendment names a planning run whose end Rollway read in an earlier pass
- **THEN** the pass finds it in Flume's records, and hands the amendment over

#### Scenario: A place that is no planning run

- **WHEN** an amendment names the place of the unit's own agent as its planning run
- **THEN** it is refused with `made_by`, and Flume is asked to keep nothing

### Requirement: An amendment goes to Flume whole and as it was written

A pass SHALL hand an amendment over by `flume amend <place> --amendment <file> --json`, whose file holds the event's whole `amendment`, unchanged. Flume's answer `kept` SHALL count as handed over, and the pass SHALL say where it is `queued`, that the work can land without it. Flume's answer `refused` SHALL count as a refusal for its reason, `landed` or `ended`. After a hand-over with none of the published answers, the attempt's later amendments SHALL wait for the next pass.

#### Scenario: Work in the merge queue

- **WHEN** Flume answers `kept` with `queued` as true
- **THEN** the amendment is handed over, and its words say that the work can land without it

#### Scenario: Work that landed meanwhile

- **WHEN** Flume answers `refused` with `landed`
- **THEN** the answer names the amendment as refused with `landed`

#### Scenario: Flume does not answer

- **WHEN** an attempt has two good amendments, and Flume gives no answer to the first
- **THEN** both wait, the first with Flume's words, the second is not handed over, and the next pass reads the place's status before it asks again

### Requirement: An amendment that Flume does not keep stops none after it

Flume's answer `not_kept` SHALL be final for that amendment's id: the pass SHALL name it as `not_kept` with Flume's reason, one of `secret_in_words`, `secret_in_change`, `path_in_words`, `path_in_change`, `no_agent`, `follows` and `other`. The pass SHALL then judge the attempt's later amendments as if that one was not there, and SHALL hand over those that the rules let through. The words SHALL NOT repeat what Flume found.

#### Scenario: A path in the first of three

- **WHEN** an attempt has three amendments, Flume answers the first `not_kept` with `path_in_words`, the second follows the first, and the third follows none
- **THEN** the answer names the first as `not_kept` with that reason and the second as refused with `follows`, and the third is handed over

#### Scenario: Each reason

- **WHEN** Flume answers `not_kept` with each of its seven reasons
- **THEN** the answer gives each reason as Flume's word, and words that say what it means

### Requirement: What cannot be read makes an amendment wait

Where Boom, the ledger or the status of an open attempt's place cannot be read, or Flume's status gives no `amendments`, each amendment that needs it SHALL wait, with the words of what did not read, and SHALL NOT be refused. The rest of the pass SHALL go on.

#### Scenario: Boom does not answer

- **WHEN** a pass launches one unit, and Boom does not answer for an amendment of another
- **THEN** the unit is started, and the answer names the amendment as waiting, with Boom's words

#### Scenario: Boom answers for a claim and not for what it superseded

- **WHEN** a unit rests on two claims, a newer version of the first supersedes the second, and Boom gives the versions of the first and does not answer for what the newer one supersedes, for one amendment that names both or for two that name one each
- **THEN** the amendment that replaces the second claim waits, with Boom's words, and each later one of the attempt waits for it

#### Scenario: A Flume that knows no amendments

- **WHEN** Flume's status of the place has no `amendments`
- **THEN** the amendment waits, the words say that this Flume takes none, and Flume is asked to keep nothing

### Requirement: Work that is over stays answered after its place is gone

Where Flume removed the place of an attempt that is over, a pass SHALL read from Flume's store how the place ended and which amendments it took, since the store keeps both. Each amendment that the place did not take SHALL stay refused with `landed` or `ended`, as before the removal, and one that it took SHALL NOT be named. Where Flume's store does not say which amendments the place took, the amendment SHALL wait with words that say so.

#### Scenario: A place that Flume removed

- **WHEN** a pass refuses an amendment with `landed`, Flume removes the place, and a second pass runs
- **THEN** the second pass refuses the amendment with `landed`, in the same words

#### Scenario: One that the removed place took

- **WHEN** a place took one amendment and landed before a second came, and Flume removed it
- **THEN** a pass names the second alone, as refused with `landed`

#### Scenario: Another attempt of the same name

- **WHEN** an attempt was dropped and its place removed, and the unit's next attempt works in a place of the same name
- **THEN** an amendment of the first attempt is refused with `ended`, and Flume is asked to keep nothing for the second

### Requirement: The answer gives each amendment and why

The answer of `rollway run` SHALL give `amendments`, each with its unit's repository and name, its launch, its id, `answer` as `handed_over`, `waits`, `refused` or `not_kept`, its `reason` where it is refused or not kept, and its words. It SHALL hold an empty list where there is none. As text each SHALL be one line. Rollway SHALL write no event of a refusal, and each pass SHALL judge again what Flume does not hold.

#### Scenario: One of each, as JSON

- **WHEN** a pass with `--json` hands one amendment over, finds one that waits for an accept and refuses one with `claims`
- **THEN** `amendments` holds the three with their `answer`, and `reason` is `claims` for the third and null for the others

#### Scenario: The same refusal in a next pass

- **WHEN** a second pass runs after one that refused one amendment for each of the five reasons, and no record changed
- **THEN** its `amendments` are the same JSON, and the store gained no event

### Requirement: A follow says each answer for an amendment once

A follow SHALL give a record where an amendment is handed over, waits, is refused or is not kept, and SHALL give it again only where its answer, reason or words changed. It SHALL keep the amendments of one unit apart by their ids. It SHALL read an attempt that is over once.

#### Scenario: A refusal that stays

- **WHEN** three passes of a follow refuse the same amendment for the same reason
- **THEN** the follow says it once

#### Scenario: Two amendments of one unit

- **WHEN** one amendment of a unit is refused and another waits, over two passes, and then the second is handed over
- **THEN** the follow gives three records: the refusal, the wait and the hand-over

### Requirement: A follow looks again while an amendment waits

While work of the plan runs and an amendment waits, a follow SHALL make its next pass no later than a minute and one look after the last one, though neither Flume's records nor Rollway's store moved.

#### Scenario: The accept arrives while the agent works

- **WHEN** an amendment waits for an accept, the unit's agent works on, and Boom's log then gives the accept
- **THEN** the follow hands the amendment over within two minutes, with nothing else changed

### Requirement: The store is shut while a pass reads for an amendment

A pass SHALL hold the drive's store for no call to Boom or to Flume that it makes for an amendment.

#### Scenario: Another command during a hand-over

- **WHEN** Boom is asked for a claim, or Flume to keep an amendment, and another opening of the drive's store is made before the answer
- **THEN** that opening reads the plan

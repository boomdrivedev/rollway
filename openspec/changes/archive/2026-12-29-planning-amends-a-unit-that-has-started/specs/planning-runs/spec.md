# Spec Delta

## MODIFIED Requirements

### Requirement: A unit whose work has begun is not moved

An answer about a unit of a sent-back part, and `plan.json` where a part was sent back, MAY name in `begun` each unit that has started or came back and that the note asks to move. A name of no such unit SHALL be refused. `rollway planning change` SHALL move no begun unit, and no proposal of it SHALL change one.

#### Scenario: A note that asks to move a started unit

- **WHEN** a part is sent back with a note, and the answer about its unit names a started unit in `begun`
- **THEN** the run says that the started unit is not moved since its work has begun, with the member who asked, and the proposal does not touch it

### Requirement: The find sorts each due rule

A rule SHALL be new where no unit in work or waiting for a yes names it, changed where one names it at another version or a started unit rests on another, and else left out. `found.json` SHALL give each unit that stays on another version with why no question asks of it: it came back, or a proposal waits in its repository. A rule of a unit that a sent-back part changes, moves or drops SHALL be changed where the unit is asked of at it, at whatever version.

#### Scenario: A started unit

- **WHEN** the find reads a changed rule that one queued unit, one started unit and one that came back name
- **THEN** the rule is changed, and `found.json` gives the one that came back alone as one that stays

#### Scenario: A started unit beside one on the due version

- **WHEN** a queued unit names a due rule's version, and a started unit rests on an older one
- **THEN** the rule is changed, and a packet asks of the started unit

#### Scenario: A started unit that has merged

- **WHEN** a rule changed while the one unit that names it was at work, and the unit has merged
- **THEN** the rule is new, and `given.md` gives the session what the rule leaves open under `Still open:`

### Requirement: Changed work is asked in packets

`questions.json` SHALL ask what becomes of each queued unit on another version of a due rule where no proposal waits in its repository, of each that a sent-back part changes, moves or drops, and of each started unit that rests on another version, whatever waits in its repository. It SHALL ask nothing else. The questions of one bolt SHALL follow each other.

#### Scenario: What a packet asks

- **WHEN** a changed rule that binds one context is named by one queued unit and one started unit, and a new rule is due too
- **THEN** `questions.json` holds two questions, one of each unit, with the lines that differ and no crossing

#### Scenario: A started unit while a proposal waits

- **WHEN** a proposal waits in a repository, and a queued unit and a started unit of it are on an older version of a due rule
- **THEN** `questions.json` asks of the started unit alone, and `found.json` gives the queued one as one that stays

### Requirement: The run writes new and changed work as one proposal

Where nothing is refused and nothing clashes, `rollway planning change` SHALL write the new work and the answers about units that have not started as the acts of a planning run, in one proposal for the repositories that no proposal waits on, and joined to the waiting proposal of each other. It SHALL commit `planned.json`, with each choice and its reason, and `proposed.json`.

#### Scenario: New and changed work together

- **WHEN** one rule is new, one changed under a queued unit, and the answer amends that unit
- **THEN** one proposal holds the new unit and the amended one

#### Scenario: An answer that adds only what is missing

- **WHEN** the small model amends a unit to the words that it has, under one line `Missing: `
- **THEN** the proposal changes the unit to those words with that line, at the rule's new version

#### Scenario: Nothing due

- **WHEN** no rule is new or changed and no `plan.json` is there
- **THEN** the command proposes each due elaboration, if any, and exits 0

## ADDED Requirements

### Requirement: The find takes a started unit as its amendments leave it

The find SHALL take a started unit to rest on what the rules' function gives for its present attempt. An amendment SHALL count as refused where the brief's `refused_amendments` names it, and nowhere else, on a drive with the cloud and on one with none. The find SHALL read none of flume's records of amendments.

#### Scenario: A unit that was amended to the due version

- **WHEN** a started unit's amendment put it on a due rule's version, and nothing refused the amendment
- **THEN** no question asks of the unit for that rule

#### Scenario: A refused amendment

- **WHEN** the amendment of a started unit is named in the brief's `refused_amendments`
- **THEN** a question asks of the unit again, with the version that it rested on before as `names`

#### Scenario: A unit that is tried again

- **WHEN** a unit was amended in its first attempt, came back, and started again
- **THEN** it rests on what its plan names, and a question asks of it

### Requirement: A rule reaches the units on a claim that it supersedes

Where a due rule supersedes a claim of another name, by any version of the rule that Boom gives, the find SHALL take each unit in work on that claim as one on another version of the rule, and its question SHALL give the superseded version as `names`. Where Boom does not answer, the find SHALL fail and name the rule.

#### Scenario: A claim of another name

- **WHEN** a due rule supersedes a claim that one started unit and one queued unit name
- **THEN** the rule is changed and not new, and a packet asks of each of the two units

### Requirement: One question gives each version whose place a rule takes

Where a unit names more than one version whose place a due rule takes, its own other versions and those of the claims that it supersedes, the unit's one question SHALL give the rule once for each, with that version as `names`. An answer that keeps or amends the unit SHALL replace them all.

#### Scenario: A unit on the rule and on the claim that it supersedes

- **WHEN** a started unit rests on an older version of a due rule and on a claim that the rule supersedes, and the answer keeps or amends it
- **THEN** its question gives the rule with both versions as `names`, one amendment replaces both, and the next find asks nothing of the unit

#### Scenario: Two superseded claims in one unit

- **WHEN** a started unit rests on two claims that a due rule supersedes
- **THEN** its question gives the rule with each of the two as `names`

### Requirement: A question says that its unit has begun

A question about a started unit SHALL have `begun` as true, and SHALL give the unit's present words, the launch of its attempt and the amendments of the attempt that the find read. Its `rules` SHALL give each changed rule of the brief together, with the version rested on as `names`. It SHALL give no bolt to move to.

#### Scenario: Two changed rules of one started unit

- **WHEN** a started unit rests on older versions of two rules of the brief
- **THEN** one question asks of it, with `begun` true and both rules

### Requirement: An answer keeps or amends a started unit by an amendment

For each started unit that an answer keeps or amends, `rollway planning change` SHALL write one `v1.WorkAttemptAmended` of the unit's present attempt, and SHALL change nothing of the unit in the plan. A keep SHALL give the unit's present words and a `change` that says that the work stays as it is. An amend SHALL give the answer's `words` and `change`.

#### Scenario: Two rules under one started unit

- **WHEN** two rules changed under one started unit, and the answer amends it
- **THEN** the store holds one amendment of its launch, whose `claims` has both pairs, with the answer's words and change, and the plan is as it was

#### Scenario: A kept unit

- **WHEN** the answer keeps a started unit, and the find reads the same brief again
- **THEN** the store holds one amendment with the unit's words unchanged, and no question asks of the unit

#### Scenario: An amend that says no change

- **WHEN** an answer of `rollway/plan@8` amends a started unit with `words` alone
- **THEN** the amendment's `change` names each rule with both of its versions

### Requirement: An amendment says who made it and what it follows

An amendment that a run writes SHALL give the run's place as `made_by`, the last amendment of the attempt that counts as `follows`, or null, and as `host` the computer's id from its attachment to the drive's cloud, or null on a drive with no cloud. A run that knows no place, or no such id on a drive with the cloud, SHALL write nothing and exit 1 with why.

#### Scenario: A second accept

- **WHEN** a started unit was amended for one accept, and a later run amends it for the next
- **THEN** the second amendment follows the first, and replaces the versions that the first gave

#### Scenario: What the run writes passes the judge

- **WHEN** a run on a drive with no cloud amends a started unit for a version that a member accepted, and `rollway run` passes
- **THEN** the pass hands the amendment over

#### Scenario: A drive with the cloud

- **WHEN** a run on a computer that is attached to the drive's cloud amends a started unit
- **THEN** the event's `host` is the computer's id

### Requirement: An amendment waits for no yes

The run SHALL write its amendments also where a proposal waits in the repository, and SHALL put none of them into a proposal. A run that has nothing but amendments SHALL make no proposal.

#### Scenario: An amendment beside a waiting proposal

- **WHEN** a proposal waits in a repository, and the answer amends a started unit there
- **THEN** the store holds the amendment, and the proposal is as it was

### Requirement: A split or a cancel of a started unit is a member's

An answer that splits, cancels or moves a started unit SHALL clash as `unit-started`, and the run SHALL write nothing until a settled answer keeps or amends the unit, or the unit has ended.

#### Scenario: A split of a started unit

- **WHEN** the small model answers a question about a started unit with a split
- **THEN** the command exits 3 with the clash `unit-started`, and with an amend settled it writes the amendment

#### Scenario: A split that is settled while the unit runs

- **WHEN** `settled.json` splits a unit that is still started
- **THEN** the command exits 1 with the unit's name and that a member ends its place, and the store holds no new event

### Requirement: A run leaves a started unit that changed since the find

Where a unit that a question gives as begun is no longer started, or its launch is another or has an amendment that the find did not read, the run SHALL write nothing of it, SHALL say why, and SHALL give it in `left` of `planned.json` with its rules. The run SHALL count as one that left those rules for later.

#### Scenario: A unit that merged before the change

- **WHEN** a started unit merges after the find, and its answer is an amend
- **THEN** the run says that it left the unit, the store holds no amendment and no `v1.RepositoriesPlanned` of its repository, and the rest of the run is written

### Requirement: A run says each unit that it amended

`rollway planning change` SHALL say each started unit that it kept or amended, with the rules' new versions, its words and the change. `planned.json` SHALL give them in `amended`.

#### Scenario: One kept and one amended

- **WHEN** a run keeps one started unit and amends another
- **THEN** its answer and `planned.json` give both, the first as work that stays as it is

### Requirement: An amendment is written once

The run SHALL write its amendments in one write, after its proposal and before its next elaborations and `v1.RepositoriesPlanned`, with ids that `proposed.json` keeps before the write.

#### Scenario: A run that stopped before its amendments

- **WHEN** a run stopped after the store took its proposal, and the command runs again
- **THEN** the store holds one proposal and each amendment once

#### Scenario: A run that amends the last unit behind

- **WHEN** a run of every due rule amends the one started unit that is behind, and leaves nothing
- **THEN** the amendment comes before `v1.RepositoriesPlanned`, which names the repository

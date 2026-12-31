# unit-starts Specification

## Purpose
How a person starts one unit of any Flume kind from words, with one command that their key signs once, and how the same command only proposes in an agent's session.

## Requirements

### Requirement: A run starts only what the store's log approves

A run SHALL take the plan, and where each unit stands, from the store's log, each act counted by the one check of its signature, and never from the store's tables alone. A row of the tables that no act of the log made SHALL start nothing. Where the tables lack a unit that the log leaves queued or started, the run SHALL be refused and name the unit.

#### Scenario: A unit that the log does not hold

- **WHEN** another program wrote a queued unit into the store's tables, in a bolt that a member approved with one unit, and `rollway run` makes a pass
- **THEN** it launches the approved unit and no other

### Requirement: One command starts a unit from words

`rollway start <kind> <repository> "<words>"` SHALL bring one unit of that kind and those words into the plan of the command's drive, in the open bolt that `--bolt` names by its name or its id, else in no bolt. The store SHALL hold it as a proposal of one unit with its signed yes. It SHALL write no parts set, which its yes could not have read, so the unit is in the part of no owner. Rollway SHALL name the unit from its words, with a part of a fresh id, so that the same words start a second unit.

#### Scenario: A unit with no bolt

- **WHEN** a person starts `flume/chore` in a repository with the words "Fix the typo in the README"
- **THEN** the plan holds one unit of the kind `flume/chore` with those words, no bolt and a name that begins `fix-the-typo-in-the-readme-`

#### Scenario: A unit in a bolt

- **WHEN** a person starts `flume/fix` with `--bolt` naming an open bolt of the repository, once by its name and once by its id
- **THEN** each unit is a unit of that bolt, and is launched from the bolt's branch

#### Scenario: The same words twice

- **WHEN** a person starts the same words twice, one start after the other
- **THEN** the plan holds two units with two names

### Requirement: A start passes the kind on as it was typed

Rollway SHALL give Flume the kind of a start as the person typed it, and SHALL hold no list of the kinds that a start takes. It SHALL refuse the kind only where Flume says that it lands nothing. Where Flume refuses the launch, the command SHALL give Flume's words.

#### Scenario: A kind that Rollway never heard of

- **WHEN** a person starts a unit of the kind `acme/polish`
- **THEN** Flume is asked to launch `acme/polish`

#### Scenario: A kind that Flume does not know

- **WHEN** Flume refuses the launch of the kind that the person typed
- **THEN** the command gives Flume's words and exits 1, and the plan holds the unit as come back, with Flume's words and its signed yes

### Requirement: One signature of the key is the whole yes

A start SHALL ask the person's key for one signature, by the key and the form of `rollway approve`, and SHALL print no sheet and ask nothing else. It SHALL write the proposal and the yes in one write, after the key has signed, and SHALL hold no store while the key waits.

#### Scenario: One touch

- **WHEN** a person starts a unit
- **THEN** the key signs once, what it was told holds the kind, the repository, the words and, with no bolt, that the unit goes to main by itself, and no sheet, and the store gains `v1.ProposalMade` and `v1.ProposalPartAnswered` before the unit's start

#### Scenario: No touch

- **WHEN** the key does not sign
- **THEN** the command is refused, the store holds what it held, and Flume is asked to launch nothing

### Requirement: A start says before the key signs what it starts

Before the key signs, a start SHALL say in one line the kind, the repository, the bolt if any and the words. The line that names each earlier unit that starts with it, as an approval's does, SHALL come before that one. For a unit with no bolt, a line after it SHALL say that the unit goes to main by itself once its checks pass.

#### Scenario: A start beside a unit from before

- **WHEN** nothing runs the plan, which holds one approved unit that never started, and a person starts a unit with no bolt
- **THEN** the words told are `This also starts 1 unit that you approved before:` with its title, then the line of the unit, then `Goes to main by itself once its checks pass.`

### Requirement: A start of a kind that lands nothing is refused

A start SHALL be refused, with no key asked and nothing written, where Flume says that its kind lands nothing in the repository (`a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged`).

#### Scenario: A kind that lands nothing

- **WHEN** a start names a kind that Flume says lands nothing in the repository, once by a person and once in a session with a place
- **THEN** each is refused as `invalid_input` with words that name the kind and the repository, no key is asked, and nothing is written

### Requirement: A start that cannot stand is refused before the key is asked

A start SHALL be refused, with no key asked and nothing written, where its words are empty, where `--bolt` names no open bolt of the repository, or where Rollway's rules refuse its proposal or its yes. Before the key is told or asked anything, a start SHALL also check its two events, whole but for the signature, by the checks that the store makes at the commit, and SHALL be refused where one of them does not pass, as where its words are too long.

#### Scenario: Each start that cannot stand

- **WHEN** a person starts a unit with words of spaces alone, with a bolt that the repository does not have, and in a repository that a waiting proposal covers
- **THEN** each is refused with words that say why, the last under `repository-waits` with `rollway proposals` as the command that helps, no key is asked, and the store holds what it held

### Requirement: A start's words that hold a secret are refused by their place

Words that hold what looks like a key or a password SHALL be refused by their place before the store is read, for a person and in a place's session alike.

#### Scenario: Words that hold a secret

- **WHEN** a person, and an agent in a place, start a unit whose words hold a secret
- **THEN** each is refused with words that name `/words`, the line and the form and do not repeat it, the key is told nothing and signs nothing, and the store holds what it held

### Requirement: A start's words may name a path

A start SHALL take words that name a file or a folder of a computer by its whole path, and SHALL keep them as they were written.

#### Scenario: Words that name a path

- **WHEN** a person starts a unit whose words name a file and a folder of a computer by their whole paths
- **THEN** the unit starts, and the plan holds its words as they were written

### Requirement: A signed unit starts at once and is followed

Once the yes is written, on a drive with no cloud, the command SHALL say the unit's name, print the lines of the resident's run and end as that run ends, as `rollway run --follow` does. It SHALL start no run. Where no resident answers and none can be started, or no run reads the yes in time, the yes SHALL stand, and it SHALL say so as an approval does. On a drive with the cloud, whose broker starts the unit, it SHALL say so and exit 0. With `--json` each value SHALL be one object on a line.

#### Scenario: From words to the landing

- **WHEN** a person starts a unit on a drive with no cloud and nothing else in its plan, and Flume lands it
- **THEN** the command says the unit's name, that it started and that it landed, and exits 0, with no second command

#### Scenario: The person stops the following

- **WHEN** the person presses Ctrl-C while the command follows the unit
- **THEN** the resident's run and the unit go on, and the command gives `rollway run --follow`

#### Scenario: A run that does not start

- **WHEN** no resident answers after the yes of a start is written, and none can be started
- **THEN** the command exits 0, says the unit's name and `Nothing started: no rollway host runs.`, and gives `Start it: rollway host`, and the plan holds the unit queued with its signed yes

#### Scenario: A drive with the cloud

- **WHEN** a person starts a unit on a drive that an account's `host.toml` attaches to the cloud
- **THEN** the store holds the signed yes, Flume is asked to launch nothing, and the command says that the cloud starts the unit

#### Scenario: A run that does not start while the resident runs

- **WHEN** the resident runs, and no run reads the yes within 30 seconds
- **THEN** the command exits 0, says the unit's name and that no run has said yet that it read it, and gives `rollway run --follow` after `See it:`

### Requirement: In a session with a place a start only proposes

Where `--place`, `FLUME_PLACE_ID` or `FLUME_PLACE` gives the session a place, `rollway start` SHALL only propose the unit, as a draft of it does: it SHALL join the proposal that waits for the repository, else make one. It SHALL ask no key and start nothing. The proposal, or the change that joins, SHALL name the place by the id of `--place`, else of `FLUME_PLACE_ID`, else none. The answer SHALL give the proposal's id and sheet, and the `rollway approve` with which a person answers it.

#### Scenario: An agent types it

- **WHEN** `rollway start` runs with `FLUME_PLACE` set, and again in another repository with `--place` and a place's id
- **THEN** each exits 0 with a waiting proposal of the words and `rollway approve <id>`, the second names the place, no key is asked, and Flume is asked to launch nothing

#### Scenario: An agent types it while a proposal waits

- **WHEN** `rollway start` runs with `--place` and a place's id, in a repository that a waiting proposal covers
- **THEN** it exits 0, no second proposal is made, the unit is a change of the waiting proposal that names the place, the answer gives that proposal's id and `rollway approve` with it, no key is asked, and Flume is asked to launch nothing

### Requirement: A start by hand is refused while the drive joins a cloud

While the command's drive joins a cloud, `rollway start` SHALL be refused with `This drive is joining a cloud. New work starts there.`, before the store is read and before the key is asked. Where it is not known whether the drive is joining, it SHALL be refused with why. In a session with a place it SHALL propose as at any other time, since a proposal starts nothing.

#### Scenario: A person starts a unit

- **WHEN** a person runs `rollway start` on a drive that is joining a cloud, and again with `--json`
- **THEN** each exits 1 with those words, no key is asked, and the store holds no new event

#### Scenario: An agent proposes a unit

- **WHEN** the same command runs in a session with a place
- **THEN** the unit is proposed and waits for a person

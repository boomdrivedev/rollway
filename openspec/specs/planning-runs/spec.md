# planning-runs Specification

## Purpose
A planning run's code on the command line: the brief that a launch gives it, the walk from the brief and the plan to one question for each thing touched, the check of the models' answers, and the proposal, the joined work and the next elaborations that the run writes into Rollway's store.

## Requirements

### Requirement: A planning command reads its brief and the drive that the brief names

`rollway planning walk` and `rollway planning propose` SHALL each read a brief, JSON, from the file that they name, and SHALL read and write the store of the drive that the brief names. A brief that does not read SHALL be refused with words that say why, exit 1, and SHALL leave the store and the place's branch as they were.

#### Scenario: Each kind of refusal of a brief

- **WHEN** each case of the brief's table of cases, a brief's text, is read
- **THEN** each answer, the brief that it reads or the refusal's words, equals its snapshot

#### Scenario: A brief that names no drive

- **WHEN** `rollway planning walk` is given a brief that names no drive
- **THEN** it exits 1 naming `drive`, no store is opened, and the place's branch holds no new commit

### Requirement: The intents' states steer which claims are planned

The walk SHALL plan a claim of a due repository where the brief says that it held there before, where it names no intent, or where one of its intents is in progress. It SHALL leave every other claim unplanned, listed with why, and ask no question of it.

#### Scenario: Claims of done, slipped and intentless work

- **WHEN** a repository's claims are one whose only intent is done, one whose only intent is done and that held before, one with no intent, and one whose intents are done and in progress
- **THEN** the walk asks of the last three, and lists the first as unplanned because its intents are all done or canceled

### Requirement: A claim that a unit already makes hold gives no question

The walk SHALL ask nothing of a planned claim where a queued or started unit of its repository, or a unit that a waiting proposal of its repository adds or changes, names the claim at the version that the brief gives.

#### Scenario: A claim that a queued unit names

- **WHEN** a planned claim is named at its version by a queued unit of its repository
- **THEN** the walk asks no question of it

### Requirement: A claim that no unit makes hold asks where its unit goes

For a planned claim that no unit of its repository names, the walk SHALL ask which unit makes it hold and in which bolt, giving the claim, its words, the repository's open bolts and their queued units each on one line, and the kinds that the brief names.

#### Scenario: A claim with no unit

- **WHEN** a planned claim of `boomdrivedev/rollway` is named by no unit, and the repository has one open bolt with one queued unit
- **THEN** the walk asks one question of the claim, which gives the claim and its words, the open bolt's name and goal, the queued unit's name, bolt, kind and claims, and the brief's kinds

### Requirement: A queued unit on another version of a claim asks what becomes of it

For a queued unit that names, at another version, a planned claim of a repository that no proposal waits on, the walk SHALL ask whether to keep, amend, split or cancel the unit. A started unit that does so SHALL be listed in flight, with no question.

#### Scenario: A queued unit and a started unit on an older version

- **WHEN** a queued unit and a started unit of a repository that no proposal waits on each name an older version of a planned claim
- **THEN** the walk asks one question of the queued unit, giving the unit, the claim's version and the version that the unit names, and lists the started unit in flight

### Requirement: The walk commits its questions in the place

The walk SHALL write its questions, the next elaborations that are due, the claims left unplanned and the units in flight to `.rollway-planning/questions.json` of the folder that it runs in, and SHALL commit that file alone. It SHALL exit 0, and answer how many questions it asked.

#### Scenario: The questions committed

- **WHEN** the walk runs in a git worktree on a brief with one due repository
- **THEN** the worktree's branch holds one new commit, which holds `.rollway-planning/questions.json` alone, and the command exits 0

### Requirement: An intent in progress with no waiting elaboration is due one

The walk SHALL give a next elaboration for each intent of the brief that is in progress and has no next elaboration waiting in the store, with the kind that the brief gives it. It SHALL give none for any other intent of the brief.

#### Scenario: Two intents, one with an elaboration waiting

- **WHEN** the brief names two intents in progress, and the store holds a waiting next elaboration of the second at an older version
- **THEN** the walk gives a next elaboration for the first alone

### Requirement: Each answer answers its question in the form of its kind

`rollway planning propose` SHALL read the answers that the small model committed and, where they are there, the settled answers, each of which takes the place of the answer to its question. Each question SHALL have one answer in the form of its kind.

#### Scenario: A settled answer in place of a clashing one

- **WHEN** two answers give one new unit two bolts, and a settled answer gives the second question the first answer's bolt
- **THEN** the run proposes the unit once, in that bolt, naming both claims

### Requirement: Answers that clash are committed for the larger model and nothing is written

Where an answer does not read, a question has no answer or two, two answers give one unit or one new bolt of a repository different forms, an answer names a unit or a bolt of another repository, or the rules refuse an act that the answers give, the run SHALL write nothing to the store, commit `.rollway-planning/clashes.json` naming each clash, and exit 3.

#### Scenario: Each kind of clash

- **WHEN** each case of the answers' table of cases, a standing, questions and answers, is checked
- **THEN** each answer, the acts that it gives or the clashes' words, equals its snapshot

#### Scenario: A clash committed

- **WHEN** `rollway planning propose` runs on answers that give one new bolt two goals
- **THEN** the branch holds one new commit, of `.rollway-planning/clashes.json` alone, naming the bolt, the store holds the events that it held before, and the command exits 3

### Requirement: The run proposes once for the repositories that no proposal waits on

Where no answer clashes, the run SHALL write one `v1.ProposalMade` that covers each due repository that no proposal waits on and that the answers give work, with the brief's reasons for it, the brief's place, and each unit naming the claims that it makes hold by version.

#### Scenario: Two repositories, one claim each

- **WHEN** a brief's two due repositories each have a claim with no unit, and the answers put each in a new bolt
- **THEN** the store holds one `v1.ProposalMade` that covers both repositories, with a new bolt in each, each unit naming its claim at the brief's version, and the brief's reasons and place

### Requirement: Keep, amend, split and cancel change a queued unit through the proposal

The proposal SHALL leave a kept unit as it is, change an amended unit's words and the claim's version, drop a split unit and add each of its parts in its bolt naming the claim's version, and drop a cancelled unit.

#### Scenario: Each answer about a queued unit

- **WHEN** four queued units on an older version are answered keep, amend, split into two, and cancel
- **THEN** the proposal does not touch the first, changes the second with its new words and the claim's version, drops the third and adds its two parts in its bolt, and drops the fourth

### Requirement: New work for a repository that waits joins its waiting proposal

For a due repository that a waiting proposal covers, the run SHALL write its new work as changes to that proposal, each new bolt and then each new unit, numbered from one past the proposal's last change, each naming the brief's place and no signature.

#### Scenario: New work joins a waiting proposal

- **WHEN** a waiting proposal of `boomdrivedev/rollway` holds one change, and the answers put a claim of that repository in a new bolt
- **THEN** the store holds two new `v1.ProposalChanged` on that proposal, numbered 2 and 3: the new bolt, then the unit added in it

### Requirement: The run proposes each due intent's next elaboration

The run SHALL write one `v1.ElaborationProposed` for each next elaboration that the walk gave, naming the intent by version, the kind that the brief gives it, and the brief's place.

#### Scenario: An elaboration proposed

- **WHEN** the walk gave a next elaboration of one intent in progress, with the kind `research`
- **THEN** the store holds one `v1.ElaborationProposed` naming the intent at the brief's version, the kind `research` and the brief's place

### Requirement: The run writes each act at the head and commits what it wrote

The run SHALL write each act through Rollway's store, judged at the head of the host's copy. Where the store refuses one, it SHALL stop, commit the clashes naming that act and its refusal, and exit 3. Otherwise it SHALL commit `.rollway-planning/proposed.json`, naming each event that it wrote, and exit 0.

#### Scenario: A run that proposes

- **WHEN** `rollway planning propose` runs in a git worktree on answers that clash nowhere
- **THEN** the branch holds one new commit, of `.rollway-planning/proposed.json` alone, naming the proposal that the store holds, and the command exits 0

### Requirement: The built command line walks and proposes in a worktree

The built `rollway` SHALL run a planning run's two commands in a git worktree on a brief, with answers written between them, and SHALL leave the proposal in the drive's store that the brief names.

#### Scenario: A run end to end

- **WHEN** the built `rollway` runs `planning walk` on a brief, answers are committed for its one question, and it runs `planning propose` on the same brief
- **THEN** each exits 0, the branch holds the three files' commits, and `rollway --json proposals` on the brief's drive lists one proposal waiting

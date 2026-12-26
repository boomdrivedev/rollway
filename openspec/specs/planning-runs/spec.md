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

For a due repository that a waiting proposal covers, the run SHALL write its new work as changes to that proposal, each new bolt and then each new unit, numbered from one past the proposal's last change, each naming the brief's place and no signature. It SHALL write all of one proposal's changes, their new bolts' owners and the proposal's parts set after them in one write.

#### Scenario: New work joins a waiting proposal

- **WHEN** a waiting proposal of `boomdrivedev/rollway` holds one change, and the answers put a claim of that repository in a new bolt
- **THEN** one commit of the store holds two new `v5.ProposalChanged` on that proposal, numbered 2 and 3: the new bolt, then the unit added in it, with the bolt's owner, and then the proposal's parts set at change 3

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

### Requirement: A brief gives the owner of each intent and of each due repository's new bolts

A brief SHALL give each intent that a claim serves with its owner: a member's id, or null for none. It SHALL give each due repository with the member whom the drive names for the repository's new bolts, or null where the drive names none. A brief that lacks an owner, or that gives an owner in another form than a member's id, SHALL be refused with words that name the field.

#### Scenario: A brief with its owners

- **WHEN** a brief gives an intent that a member owns, an intent with no owner, and a due repository whose new bolts the drive gives to a member
- **THEN** the brief reads, with each owner as it gives it

#### Scenario: An owner in another form

- **WHEN** a brief gives an intent's owner as empty text, and another brief gives a due repository with no owner field
- **THEN** each is refused with words that name the field, exit 1, and no store is opened

### Requirement: Each new bolt takes the drive's member, else the one owner of its intents

For each new bolt that the run proposes, the owner SHALL be the member whom the brief names for the bolt's repository, from `drive`. Where the brief names none, the owner SHALL be the one owner of the intents that the claims of the bolt's units serve, from `intent`, naming the first such intent. Where no such intent has an owner, or they have more than one owner, the bolt SHALL have no owner, from `intent`, naming no intent.

#### Scenario: The drive's member

- **WHEN** the brief names member A for the new bolts of a due repository, and the claim of a new bolt's unit serves an intent that member B owns
- **THEN** the bolt's owner is A, from `drive`, naming no intent

#### Scenario: The owner of the bolt's intents

- **WHEN** the brief names no member for a due repository, and the claims of a new bolt's two units serve an intent that member B owns and an intent with no owner
- **THEN** the bolt's owner is B, from `intent`, naming B's intent

#### Scenario: Intents of two owners

- **WHEN** the brief names no member for a due repository, and the claims of a new bolt's units serve an intent that member A owns and an intent that member B owns
- **THEN** the bolt has no owner, from `intent`, naming no intent

#### Scenario: A claim that serves no intent

- **WHEN** the brief names no member for a due repository, and a new bolt's one unit makes hold a claim that serves no intent
- **THEN** the bolt has no owner, from `intent`, naming no intent

### Requirement: The run writes each new bolt's owner with the act that proposes the bolt

The run SHALL write one `v5.BoltOwnerSet` for each new bolt that it proposes, naming the bolt, its repository, its branch `bolt/<name>`, its owner, where the owner came from and its intent. It SHALL write it in the same commit as the `v1.ProposalMade` or the `v5.ProposalChanged` that proposes the bolt, after that event. The run SHALL set no owner of an open bolt. `.rollway-planning/proposed.json` SHALL name each owner that the run wrote.

#### Scenario: A proposal with a new bolt

- **WHEN** `rollway planning propose` runs on answers that put a claim of a due repository in a new bolt, and no proposal waits on the repository
- **THEN** one commit of the store holds the `v1.ProposalMade` and then one `v5.BoltOwnerSet` of the new bolt, on the branch `bolt/<the bolt's name>`, and `.rollway-planning/proposed.json` names both events

#### Scenario: A new bolt that joins a waiting proposal

- **WHEN** a waiting proposal of `boomdrivedev/rollway` holds one change, and the answers put a claim of that repository in a new bolt
- **THEN** one commit of the store holds the `v5.ProposalChanged` numbered 2, which makes the new bolt, and then the bolt's `v5.BoltOwnerSet`, and the change numbered 3 adds the unit in it

#### Scenario: A unit in an open bolt

- **WHEN** the answers put a claim of a due repository in an open bolt of the plan
- **THEN** the run writes no `v5.BoltOwnerSet`, and the open bolt keeps the owner that it had

### Requirement: The run puts each unit in the part of each owner of its intents

The run SHALL put each unit that it proposes in the part of each owner of the intents that the brief gives for the claims that the unit names. A unit whose intents have no owner, or that has no intent in the brief, SHALL be in the part of no owner. Each part SHALL name its intents of its owner or of no owner, and each bolt that its units are in.

#### Scenario: Units of two owners in one bolt

- **WHEN** the answers put two units in one new bolt, the first making hold a claim that serves member A's intent and an intent with no owner, the second a claim that serves member B's intent
- **THEN** the parts are A's, with the first unit, A's intent, the intent with no owner and the bolt, and B's, with the second unit, B's intent and the bolt

#### Scenario: A unit of two owners' intents

- **WHEN** the answers give a unit that makes hold a claim that serves member A's intent and member B's intent
- **THEN** the unit is in A's part and in B's part

#### Scenario: A unit of no owner

- **WHEN** the answers give a unit that makes hold a claim that serves no intent
- **THEN** the unit is in the part of no owner

### Requirement: The run writes a proposal's parts with the act that makes it or joins work to it

The run SHALL write one `v5.ProposalPartsSet` for each proposal that it makes, at change 0, and for each waiting proposal that it joins work to, at the last change that it writes, in the same write as those acts and after them. A unit that the waiting proposal's newest parts set names SHALL keep its parts. `.rollway-planning/proposed.json` SHALL name each parts set that the run wrote.

#### Scenario: A proposal with its parts

- **WHEN** `rollway planning propose` runs on answers that put a claim of a due repository in a new bolt, and no proposal waits on the repository
- **THEN** one commit of the store holds the `v1.ProposalMade`, the bolt's `v5.BoltOwnerSet` and the proposal's `v5.ProposalPartsSet` at change 0, and `.rollway-planning/proposed.json` names each of them

#### Scenario: Earlier units keep their parts

- **WHEN** a waiting proposal's parts set puts its one unit in member A's part, and the answers join a unit of member B's intent to it
- **THEN** the new parts set gives A's part with the earlier unit and B's part with the new unit

### Requirement: A sent-back part's new units are placed again

The walk SHALL take no claim as covered by a unit that a waiting proposal adds and that is in a part whose send back stands. Each claim that only such units covered SHALL ask where its unit goes, with each such part's owner, its units' names and the send back's notes. For each such claim that the answers place, the run SHALL drop each such unit that names it before it joins the new work.

#### Scenario: The walk asks again with the notes

- **WHEN** a waiting proposal's member A part, whose one unit makes hold a claim of a due repository, is sent back with the notes "Make it a unit of the parser's bolt.", and the walk runs
- **THEN** the walk asks where the claim's unit goes, giving A, the unit's name and the notes

#### Scenario: A sent-back part placed again

- **WHEN** the answers place that claim in an open bolt of the plan, and `rollway planning propose` runs
- **THEN** one commit of the store holds the drop of the sent-back unit, the new unit added in the open bolt, and the proposal's parts set, and A's part then waits on a member

### Requirement: A run whose brief names no place takes its place from flume

Where a brief names no place, a planning command SHALL take as the brief's place the one that `FLUME_PLACE_ID` names, the id that flume gives a command stage's run, an empty value passed over. A value that is not 32 lowercase hexadecimal digits SHALL be refused, naming the variable, before a store is opened. A place that the brief names SHALL stand.

#### Scenario: The place that flume gives

- **WHEN** `rollway planning propose` runs on a brief with a null place, with `FLUME_PLACE_ID` naming a place
- **THEN** the proposal that the store holds names that place

#### Scenario: A brief that names its place

- **WHEN** a planning command runs on a brief that names one place, with `FLUME_PLACE_ID` naming another
- **THEN** the run's place is the brief's

#### Scenario: A value of another form

- **WHEN** a planning command runs on a brief with a null place, with `FLUME_PLACE_ID` set to `a/b`
- **THEN** it is refused with words that name `FLUME_PLACE_ID`, exit 1, and no store is opened

### Requirement: Clashes with --json are an error of kind conflict

Where the answers of a run clash, `rollway planning propose` with `--json` SHALL print an `error` of kind `conflict` on standard output, with why as `message`, an empty `next`, and the members `clashes`, `written` and `committed`: each clash, what the run wrote before it, and the commit of `clashes.json`. It SHALL still exit 3, and the file `clashes.json` SHALL keep its form.

#### Scenario: One bolt with two goals

- **WHEN** `rollway planning propose` runs with `--json` on answers that give one new bolt two goals
- **THEN** it exits 3, `error` holds the kind `conflict`, one clash `bolt-differs` in `clashes` and the commit in `committed`, and the committed `clashes.json` holds `clashes` and `written` at its top

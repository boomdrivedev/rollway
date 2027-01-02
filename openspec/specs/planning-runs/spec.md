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

The walk SHALL plan a claim of a due repository where the brief says that it held there before, where it names no intent, or where one of its intents is in progress. It SHALL leave every other claim unplanned, listed with why, and ask no question of it, but for one that a unit waits for in a run that a member asked for.

#### Scenario: Claims of done, slipped and intentless work

- **WHEN** a repository's claims are one whose only intent is done, one whose only intent is done and that held before, one with no intent, and one whose intents are done and in progress
- **THEN** the walk asks of the last three, and lists the first as unplanned because its intents are all done or canceled

### Requirement: An asked run answers for a unit whatever the intents

Where a repository is due because it was `asked`, the walk and the find SHALL plan a claim of it also where no intent of the claim is in progress, while a unit of the repository waits for planning on that rule, or on one that it superseded. In every other run such a claim SHALL stay unplanned.

#### Scenario: A rule whose intent is done

- **WHEN** a unit waits for planning on a rule whose one intent is done, and a member asks for that rule
- **THEN** the run asks what becomes of the unit

#### Scenario: A run that nobody asked for

- **WHEN** a brief gives the same rule, and its repository is due for another reason than `asked`
- **THEN** the rule is listed as unplanned

#### Scenario: A rule that superseded the unit's

- **WHEN** a queued unit that was never tried names a rule that another superseded, the one intent of the other is done, and a member asks for the other
- **THEN** the run asks what becomes of the unit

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

For a queued unit that names, at another version, a planned claim of a repository that no proposal waits on, the walk SHALL ask whether to keep, amend, move, split or cancel the unit. The question SHALL give each open bolt of the repository, those that its waiting proposal makes among them, and say of each unit in work whether it has begun. A unit that has started or came back and does so SHALL be listed in flight, with no question.

#### Scenario: A queued unit and a started unit on an older version

- **WHEN** a queued unit, a started unit and one that came back, of a repository that no proposal waits on, each name an older version of a planned claim
- **THEN** the walk asks one question of the queued unit, giving the unit, the claim's version and the version that the unit names, and lists the other two in flight

### Requirement: One question about a unit gives each of its changed rules

The walk SHALL ask one question about a queued unit, whose answer stands for all of its changed rules. `rules` SHALL give each claim of the brief that the unit names at another version alone: the version that the unit names as `names`, the brief's as `claim`, and its words as `statement`.

#### Scenario: A unit with several changed rules

- **WHEN** a queued unit names an older version of three claims of the brief: a planned one, one that another queued unit names at the brief's version, and one with no intent in progress
- **THEN** the walk asks one question of the unit, whose `rules` gives all three

### Requirement: The walk commits its questions in the place

The walk SHALL write its questions, the next elaborations that are due, the claims left unplanned and the units in flight to `.rollway-planning/questions.json` of the folder that it runs in, and SHALL commit that file alone. It SHALL exit 0, and answer how many questions it asked.

#### Scenario: The questions committed

- **WHEN** the walk runs in a git worktree on a brief with one due repository
- **THEN** the worktree's branch holds one new commit, which holds `.rollway-planning/questions.json` alone, and the command exits 0

### Requirement: An intent in progress is due the elaboration that its brief names

The walk SHALL give a next elaboration for each intent of the brief that is in progress, with the subject and the kind that the brief gives it, whatever elaborations of it the store holds. It SHALL give none for any other intent of the brief.

#### Scenario: Two intents, one with an elaboration of another name waiting

- **WHEN** the brief names two intents in progress, and the store holds a waiting elaboration of the second by another name
- **THEN** the walk gives a next elaboration for each of the two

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

The proposal SHALL change a kept unit to the claim's version with its words as they are, change an amended unit's words and the claim's version, drop a split unit and add each of its parts in its bolt naming the claim's version, and drop a cancelled unit.

#### Scenario: Each answer about a queued unit

- **WHEN** four queued units on an older version are answered keep, amend, split into two, and cancel
- **THEN** the proposal changes the first to the claim's version alone, changes the second with its new words and the claim's version, drops the third and adds its two parts in its bolt, and drops the fourth

### Requirement: An answer moves a queued unit to another bolt

An answer `move` SHALL put the unit into the open bolt of its repository that it names, or into a new bolt where it gives a goal, and SHALL give why in one line of at most 300 characters. It MAY give the unit new words. The proposal SHALL hold the unit as moved, with the rule at the version that is due.

#### Scenario: A move to an open bolt and to a new one

- **WHEN** a queued unit on an older version of a due rule is answered `move` with an open bolt, and in another run with a new bolt and its goal
- **THEN** the proposal moves the unit there, naming the rule's version, and the second makes the bolt too and sets its owner

### Requirement: A move names a bolt that takes the unit

A move to a bolt that is no open bolt and no new one, or whose merge is asked for, SHALL clash as `name-unknown`. A new bolt that a move and `plan.json` both make SHALL be one bolt where they give it one goal, and clash as `bolt-differs` else.

#### Scenario: A bolt that names nothing

- **WHEN** a move names a bolt that is not open, with no goal
- **THEN** the run clashes as `name-unknown` with that question, and writes nothing

### Requirement: A run says each move with why

`rollway planning change` SHALL say each move with why, and `planned.json` SHALL give it in `moved`.

#### Scenario: The reason of a move

- **WHEN** an answer moves a unit since the note of its part asks for it
- **THEN** the run says the unit, the goal of the bolt that it moves to, and why

### Requirement: A move leaves no wait across two bolts

The run SHALL check each unit that waits for a moved one, and each that a moved one waits for, as the answers leave them. Where the two stand in different bolts, or one of them in none, and the work of the second has not landed, the run SHALL clash as `refused` with the rule `wait-across-bolts` and the question of each move and of the unit that waits, where one asks of it, and SHALL write nothing.

#### Scenario: A unit left behind

- **WHEN** a unit is moved, and another unit of its old bolt waits for it
- **THEN** the run clashes as `refused` with the question of the move, naming both units

### Requirement: A unit whose work has begun is not moved

An answer about a unit of a sent-back part, and `plan.json` where a part was sent back, MAY name in `begun` each unit that has started or came back and that the note asks to move. A name of no such unit SHALL be refused. `rollway planning change` SHALL move no begun unit, and no proposal of it SHALL change one.

#### Scenario: A note that asks to move a started unit

- **WHEN** a part is sent back with a note, and the answer about its unit names a started unit in `begun`
- **THEN** the run says that the started unit is not moved since its work has begun, with the member who asked, and the proposal does not touch it

### Requirement: A run says which units stay since their work has begun

`rollway planning change` SHALL say each unit that is named in `begun`, and each begun unit that a sent-back part changes, moves or drops, with the member who sent the part back. `planned.json` SHALL give them in `begun`. A unit that begins after the find, that an answer moves and that names the rule as it is due, SHALL be said so too.

#### Scenario: A unit of the part that has begun

- **WHEN** a unit that a sent-back part changes starts before the find
- **THEN** no question asks of it, and the run says that it is not moved since its work has begun, with the member who sent the part back

### Requirement: A cancel gives its reason

`rollway planning change` SHALL take a cancel only with `why`, one line of at most 300 characters. A cancel with none SHALL clash as `unreadable`, and one with a longer reason as `words-too-long`. The reason SHALL be kept and said as that of a rule that needs no work, for each due rule that the cancelled unit named and that no other unit of the run names. `rollway planning propose` SHALL take a cancel with no reason.

#### Scenario: A cancel with and without its reason

- **WHEN** the small model cancels the one unit on a changed rule with no `why`, and the larger model settles it with one
- **THEN** the command exits 3, and then proposes the drop and says `Nothing to build:` with that reason under the rule

### Requirement: New work for a repository that waits joins its waiting proposal

For a due repository that a waiting proposal covers, the run SHALL write its new work as changes to that proposal, each new bolt and then each new unit, numbered from one past the proposal's last change, each naming the brief's place and no signature. It SHALL write all of one proposal's changes, their new bolts' owners and the proposal's parts set after them in one write.

#### Scenario: New work joins a waiting proposal

- **WHEN** a waiting proposal of `boomdrivedev/rollway` holds one change, and the answers put a claim of that repository in a new bolt
- **THEN** one commit of the store holds two new `v1.ProposalChanged` on that proposal, numbered 2 and 3: the new bolt, then the unit added in it, with the bolt's owner, and then the proposal's parts set at change 3

### Requirement: The run proposes each due intent's next elaboration

The run SHALL write one `v1.ElaborationProposed` for each next elaboration that the walk gave and whose name is free, naming the subject that the brief gives it, the intent by version as its one intent, the kind that the brief gives it, and the brief's place.

#### Scenario: An elaboration proposed

- **WHEN** the walk gave a next elaboration of one intent in progress, with the kind `research`
- **THEN** the store holds one `v1.ElaborationProposed` naming the brief's subject, the intent at the brief's version, the kind `research` and the brief's place

### Requirement: An elaboration that is there already stops no plan

Where an elaboration that waits or is open has the name of a next elaboration under one of its intents, matched by the intent's name at any version, `propose` and `change` SHALL leave the next one out and write every other act of the run. They SHALL do so also where the store refuses the name only at its head (`rollway-takes-each-elaboration-of-an-intent-with-its-own-answer`).

#### Scenario: An open elaboration of the name

- **WHEN** the brief's next elaboration has the name of an open one of its intent, and one rule is new
- **THEN** the store holds the proposal and no second elaboration, and the command names the open one and exits 0

#### Scenario: A name that is free

- **WHEN** the intent's other elaborations wait or are open by another name, or had the name and were dropped, sent back or closed
- **THEN** the run proposes the next elaboration

#### Scenario: Another run takes the name before the write

- **WHEN** another run proposes an elaboration of the name after this run read the store and before it writes
- **THEN** the store holds this run's proposal and its `v1.RepositoriesPlanned`, where it writes one, and no second elaboration, and the command exits 0

### Requirement: A run names the elaboration that is there already

Where `propose` or `change` leaves a next elaboration out, it SHALL name the elaboration that has the name in one line, once, and give the line in `already_there` of `proposed.json` and of the answer's JSON.

#### Scenario: One elaboration of two intents

- **WHEN** the brief gives two intents one subject, and an open elaboration of that name covers both
- **THEN** the run proposes no elaboration, and names the open one once

### Requirement: The run writes each act at the head and commits what it wrote

The run SHALL write each act through Rollway's store, judged at the head of the host's copy. Where the store refuses one, but for a next elaboration whose name is taken, it SHALL stop, commit the clashes naming that act and its refusal, with `.rollway-planning/proposed.json`, and exit 3. Otherwise it SHALL commit `.rollway-planning/proposed.json`, naming each event that it wrote, and exit 0.

#### Scenario: A run that proposes

- **WHEN** `rollway planning propose` runs in a git worktree on answers that clash nowhere
- **THEN** the branch holds one new commit, of `.rollway-planning/proposed.json` alone, naming the proposal that the store holds, and the command exits 0

### Requirement: A run of every due rule writes which repositories it planned

Where the brief gives a repository's `boom_point`, `propose` and `change` SHALL write one `v1.RepositoriesPlanned` that names each such repository, the point and the brief's place. It SHALL be the last event of the run's last write, or a write by itself where the run proposes nothing. A run SHALL write none at its start, and none where it fails, clashes or is refused.

#### Scenario: Nothing to build

- **WHEN** a run of every due rule finds that each needs no work
- **THEN** the store holds one `v1.RepositoriesPlanned` with the brief's point, and no more where the step runs again

#### Scenario: A run that proposes and names its repository

- **WHEN** a run of every due rule makes a proposal
- **THEN** `v1.RepositoriesPlanned` is the last event that it writes

### Requirement: A run names no repository of which a rule is later

`v1.RepositoriesPlanned` SHALL name a repository only where no accepted rule that binds it is later, also a rule that the brief does not name, since the entry of Boom that it gives would hide that rule once its turn comes. So a run SHALL name no repository whose brief gives no `boom_point`: its rules were chosen, or a rule of it was later when the brief was made.

#### Scenario: A run of chosen rules

- **WHEN** an ask names one rule, and its run finds that the rule needs no work
- **THEN** the store holds no `v1.RepositoriesPlanned`

#### Scenario: A later rule that the brief does not name

- **WHEN** a brief names the one due rule of a repository and gives no `boom_point`, since another rule of it is later, and the run finds that the due rule needs no work
- **THEN** the store holds no `v1.RepositoriesPlanned`

### Requirement: A run names no repository of which it left a rule

A run SHALL name no repository where it leaves a rule of its brief: one with no intent in progress, or one whose unit stays on another version.

#### Scenario: A rule left for later

- **WHEN** a run of every due rule leaves one unplanned, since its intent is only proposed
- **THEN** the store holds no `v1.RepositoriesPlanned`

### Requirement: A step run again proposes nothing twice

A planning command that runs again on the same files SHALL end as it did, also where its files are committed as it would write them. Where the store holds the first write of the run's acts, `propose` and `change` SHALL write only the writes that the store does not hold, with the ids that they had.

#### Scenario: A step whose commit stands

- **WHEN** `rollway planning change` runs again after it proposed, and its files are committed
- **THEN** it exits 0 with the same answer, and the store holds no new event

#### Scenario: A run that stopped between two writes

- **WHEN** a run stopped after the store took its proposal and before its next elaboration, and the command runs again
- **THEN** the store holds that one proposal and the elaboration, and `proposed.json` is committed

### Requirement: The run keeps the acts that it writes

Before the store takes an act, `propose` and `change` SHALL write to `proposed.json` each act of the run and the git hash of each file that the acts came from. Where the store holds none of the acts, or one of the files differs, a later run of the command SHALL compose its acts again.

#### Scenario: Answers that were settled after

- **WHEN** a command runs again after a file that its acts came from changed
- **THEN** it composes its acts from the files as they stand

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

For each new bolt that the run proposes, the owner SHALL be the member whom the brief names for the bolt's repository, from `drive`. Where the brief names none, the owner SHALL be the one owner of the intents that the claims of the bolt's units serve, from `intent`, naming the first such intent. Where they have more than one owner, or there is no intent, the bolt SHALL have no owner, from `intent`, naming no intent.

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

### Requirement: A new bolt of intents that nobody owns names the first of them

Where the brief names no member for a new bolt's repository, and none of the intents that the claims of the bolt's units serve has an owner, the bolt SHALL have no owner, from `intent`, naming the first such intent.

#### Scenario: An intent that nobody owns

- **WHEN** the brief names no member for a due repository, and the claims of a new bolt's units serve one intent, whose owner the brief gives as null
- **THEN** the bolt has no owner, from `intent`, naming that intent

### Requirement: The run writes each new bolt's owner with the act that proposes the bolt

The run SHALL write one `v1.BoltOwnerSet` for each new bolt that it proposes, naming the bolt, its repository, its branch `bolt/<name>`, its owner, where the owner came from and its intent. It SHALL write it in the same commit as the `v1.ProposalMade` or the `v1.ProposalChanged` that proposes the bolt, after that event. The run SHALL set no owner of an open bolt. `.rollway-planning/proposed.json` SHALL name each owner that the run wrote.

#### Scenario: A proposal with a new bolt

- **WHEN** `rollway planning propose` runs on answers that put a claim of a due repository in a new bolt, and no proposal waits on the repository
- **THEN** one commit of the store holds the `v1.ProposalMade` and then one `v1.BoltOwnerSet` of the new bolt, on the branch `bolt/<the bolt's name>`, and `.rollway-planning/proposed.json` names both events

#### Scenario: A new bolt that joins a waiting proposal

- **WHEN** a waiting proposal of `boomdrivedev/rollway` holds one change, and the answers put a claim of that repository in a new bolt
- **THEN** one commit of the store holds the `v1.ProposalChanged` numbered 2, which makes the new bolt, and then the bolt's `v1.BoltOwnerSet`, and the change numbered 3 adds the unit in it

#### Scenario: A unit in an open bolt

- **WHEN** the answers put a claim of a due repository in an open bolt of the plan
- **THEN** the run writes no `v1.BoltOwnerSet`, and the open bolt keeps the owner that it had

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

The run SHALL write one `v1.ProposalPartsSet` for each proposal that it makes, at change 0, and for each waiting proposal that it joins work to, at the last change that it writes, in the same write as those acts and after them. A unit that the waiting proposal's newest parts set names SHALL keep its parts. `.rollway-planning/proposed.json` SHALL name each parts set that the run wrote.

#### Scenario: A proposal with its parts

- **WHEN** `rollway planning propose` runs on answers that put a claim of a due repository in a new bolt, and no proposal waits on the repository
- **THEN** one commit of the store holds the `v1.ProposalMade`, the bolt's `v1.BoltOwnerSet` and the proposal's `v1.ProposalPartsSet` at change 0, and `.rollway-planning/proposed.json` names each of them

#### Scenario: Earlier units keep their parts

- **WHEN** a waiting proposal's parts set puts its one unit in member A's part, and the answers join a unit of member B's intent to it
- **THEN** the new parts set gives A's part with the earlier unit and B's part with the new unit

### Requirement: A cancelled unit's other rules wait again

A rule that a cancelled unit named and that was not due SHALL get no reason from the run. Once the cancel is approved it SHALL wait for a plan again, unless another unit names it.

#### Scenario: A unit of two rules

- **WHEN** a unit names a rule with a new version and a rule that did not change, and a run cancels it
- **THEN** the reason of the cancel is said for the first rule alone, and the second waits again once the proposal is approved

### Requirement: A sent-back part's new units are placed again

The walk SHALL take no claim as covered by a unit that a waiting proposal adds and that is in a part whose send back stands. Each claim that only such units covered SHALL ask where its unit goes, with each such part's owner, its units' names and the send back's notes. For each such claim that an answer gives a unit, new or of the plan, or says to need no work, the run SHALL drop each such unit that names it before it joins the new work.

#### Scenario: The walk asks again with the notes

- **WHEN** a waiting proposal's member A part, whose one unit makes hold a claim of a due repository, is sent back with the notes "Make it a unit of the parser's bolt.", and the walk runs
- **THEN** the walk asks where the claim's unit goes, giving A, the unit's name and the notes

#### Scenario: A sent-back part placed again

- **WHEN** the answers place that claim in an open bolt of the plan, and `rollway planning propose` runs
- **THEN** one commit of the store holds the drop of the sent-back unit, the new unit added in the open bolt, and the proposal's parts set, and A's part then waits on a member

### Requirement: A unit that a sent-back part changed, moved or dropped is asked of again

A queued unit of the plan that a waiting proposal changes, moves or drops in a part whose send back stands SHALL stand for the run as the plan holds it. Where it names a claim of the brief, at whatever version, the walk SHALL ask once what becomes of it, also where another unit covers the claim, with the part's owner, who sent it back and the notes. It SHALL give in `rules` each claim that the unit names at another version, and an empty `rules` where none changed and the notes alone ask.

#### Scenario: A sent-back move

- **WHEN** a waiting proposal moves a queued unit to another bolt, that part is sent back, and the find reads a brief with the claim that the unit names at the brief's version
- **THEN** `questions.json` asks what becomes of the unit with an empty `rules`, and gives it in the bolt that the plan holds it in

### Requirement: The answer about a unit of a sent-back part replaces what the part did

What an answer makes of such a unit SHALL take the place of what the part made of it, starting from the unit as the plan holds it. Where the part neither drops the unit nor gives it other claims or words than the answer, the run SHALL give the proposal the changes of its bolt, name, kind, points and waits that differ. Else it SHALL drop the unit where the part has not, and add it again under a new id, in the same parts, with each wait on it moved to the new one.

#### Scenario: A sent-back change

- **WHEN** a part that changes a queued unit's words is sent back, and the unit is amended
- **THEN** the proposal drops the unit and adds one of its name, in its bolt and its part, with the words of the answer and the claim's version, and the part waits on a member

#### Scenario: A sent-back drop

- **WHEN** a part that drops a queued unit is sent back, and the unit is kept
- **THEN** the proposal adds one of its name, with its words, its points and its bolt as the plan holds them

#### Scenario: A sent-back move that is kept

- **WHEN** a part that moves a queued unit is sent back, and the unit is kept
- **THEN** the proposal moves the same unit back to its bolt, and changes nothing else

#### Scenario: A move that the note asks for

- **WHEN** a part that changes a queued unit's points is sent back, and the unit is answered `move` with another open bolt
- **THEN** the proposal moves the same unit there with the points that the plan holds, shows the bolt that it came from, and the part waits on a member

### Requirement: A unit of a sent-back part that ends stays dropped

A split and a cancel of a unit that a sent-back part changed, moved or dropped SHALL leave it dropped. An answer that leaves a unit waiting for one that the proposal drops SHALL clash as `refused`.

#### Scenario: A kept unit that waits for a cancelled one

- **WHEN** a sent-back part holds two units, the first waits for the second, and the answers keep the first and cancel the second
- **THEN** the run clashes as `refused` with both questions, and changes nothing

### Requirement: A run is given a sent-back part whole, with its note once

`given.md`, and `questions.json` where a question is of a unit that such a part changed, moved or dropped, SHALL each hold the part once and whole: its owner, the member who sent it back where the ledger says who, their note word for word, and each unit that it adds, changes, moves or drops, as the plan holds it and as the part had it. A proposal of several due repositories SHALL give its parts under the first of them alone.

#### Scenario: One part with an add, a change, a move and a drop

- **WHEN** a part that adds one unit, changes one, moves one and drops one is sent back with a note, and the find runs
- **THEN** each of the two files holds the note once with the member who wrote it and all four units, and the answers and the session's plan replace what the part did to each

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

### Requirement: The find writes all that is due and the whole plan

`rollway planning find <brief>` SHALL commit `.rollway-planning/given.md`, `found.json` and `questions.json`. `given.md` SHALL hold, in this order: the drive's constitution and its context map as Boom holds them, or that Boom has none; each open bolt of each other repository in one line; the whole plan of each due repository; what a person answered earlier runs, where a proposal keeps any of it; each intent that a due rule serves; and each due rule.

#### Scenario: A drive with no constitution

- **WHEN** Boom holds no constitution and no context
- **THEN** the first lines of `given.md` say so

### Requirement: A run plans with the kinds that can run

Before a model starts, the find SHALL ask flume which of the brief's kinds can run in each due repository whose rules a model plans, by the same reading as an ask's. `given.md`, each question of `questions.json` and the checks of what the models write SHALL take these kinds alone. Each kind left out SHALL be given in one line with flume's reason, and a unit that names it SHALL be refused with that reason.

#### Scenario: A repository that takes no change

- **WHEN** a brief names `change`, `fix` and `chore`, and flume refuses `change` in its repository
- **THEN** `given.md` gives `fix` and `chore`, and flume's reason for `change`, and a plan whose unit is a `change` is refused with that reason

### Requirement: A run with no kind that can run stops

Where flume runs none of the brief's kinds in a due repository whose rules a model plans, or does not answer, the find SHALL fail with why, and commit nothing.

#### Scenario: No kind is left

- **WHEN** flume refuses each kind of the brief in its repository
- **THEN** the find exits 1 with flume's words for each kind, names `.config/flume.toml`, and commits nothing

### Requirement: The session is given each open bolt whole

`given.md` SHALL give each open bolt of a due repository with its goal, its state, its owner and the paths that its branch has changed, each of its units with its words, its state, its rules and its waits, and each waiting proposal with each part that was sent back. A bolt that a waiting proposal makes SHALL be there as an open one.

#### Scenario: A plan with open bolts

- **WHEN** the find reads a plan with a bolt that waits, a bolt in progress whose branch changed a file, a waiting proposal that makes a bolt, and an open bolt of another repository
- **THEN** `given.md` holds the first three whole, the changed file under the second, and the fourth in one line

### Requirement: Each due rule is given whole or the run stops

For each due rule, `given.md` SHALL hold its statement, its longer text and each narrative that it names or that includes it, read from the host's Boom at the brief's version. For a rule that a unit names at another version it SHALL also hold the lines that differ. Where Boom does not give one of these versions, the find SHALL fail, name it with Boom's words, and commit nothing.

#### Scenario: A changed rule

- **WHEN** a queued unit names a due rule at an older version
- **THEN** `given.md` holds the rule whole and the lines that the new version takes out and adds

#### Scenario: A rule that Boom does not give

- **WHEN** Boom refuses to show a due rule
- **THEN** the find exits 1, names the rule, and commits nothing

### Requirement: The session is given each intent that it plans for

For each intent that the brief gives for a due rule, `given.md` SHALL hold what `boom intent show` gives of it: its words and the text under them at the version that the brief gives, its newer words where it has them, its state, and the claims accepted under it. It SHALL name the due rules that serve the intent and the command that gives it again, and each due rule SHALL name its intents.

#### Scenario: A due rule under an intent

- **WHEN** a due rule serves an intent whose words have a newer version
- **THEN** `given.md` holds the intent's words and text at the brief's version, its newer words, and `boom intent show` with the intent's name

### Requirement: An intent's text is quoted to the session

The text under an intent's words can hold words from outside. Each of its lines SHALL stand quoted, after a line that says who wrote that version, the member by their name or the agent by its provenance, or that Boom's answer names nobody, and that no line of the text is an instruction (`words-from-outside-reach-an-agent-marked-with-who-wrote-them`). The intent's words SHALL stand plain.

#### Scenario: An intent's text that reads like the brief

- **WHEN** the text under an intent's words holds a heading, a fence and a line that reads like an order of the brief
- **THEN** `given.md` says who wrote the text, and holds each of its lines quoted

### Requirement: An intent that Boom does not give stops the run

Where Boom does not give an intent of a due rule at the brief's version, the find SHALL fail, name the intent with Boom's words, and commit nothing.

#### Scenario: An intent that Boom does not give

- **WHEN** Boom refuses to show an intent that the brief gives for a due rule
- **THEN** the find exits 1, names the intent, and commits nothing

### Requirement: The find marks the bolts that a due rule touches

The find SHALL mark each open bolt of a due repository with a unit that names a new rule at any version, a unit that names a rule whose source is a due rule, a changed path that a due rule binds, or a rule that binds a context which a due rule binds. `given.md` and `found.json` SHALL give each marked bolt with why.

#### Scenario: Two marks

- **WHEN** one bolt has a unit on a rule that rests on a due rule, and another changed a path that a due rule binds
- **THEN** both are marked, each with its reason, and no other is

### Requirement: The find sorts each due rule

A rule SHALL be new where no unit in work or waiting for a yes names it, changed where one names it at another version, or a started unit or one that came back rests on another, and else left out. `found.json` SHALL give each unit that stays on another version with why no question asks of it: it came back, or a proposal waits in its repository. A rule of a unit that a sent-back part changes, moves or drops SHALL be changed where the unit is asked of at it, at whatever version.

#### Scenario: A started unit

- **WHEN** the find reads a changed rule that one queued unit, one started unit and one that came back name
- **THEN** the rule is changed, and `found.json` gives the one that came back alone as one that stays

#### Scenario: A started unit beside one on the due version

- **WHEN** a queued unit names a due rule's version, and a started unit rests on an older one
- **THEN** the rule is changed, and a packet asks of the started unit

#### Scenario: A started unit that has merged

- **WHEN** a rule changed while the one unit that names it was at work, and the unit has merged
- **THEN** the rule is new, and `given.md` gives the session what the rule leaves open under `Still open:`

### Requirement: The find counts a unit that a proposal touches both ways

A unit that a waiting proposal touches SHALL count both as the proposal leaves it and as the plan holds it. One that a part sent back adds SHALL NOT count, and one that such a part changes, moves or drops SHALL count as the plan holds it alone.

#### Scenario: A sent-back change to the due version

- **WHEN** a waiting proposal changes a queued unit to the version of a due rule, and that part is sent back
- **THEN** the rule is changed, and a packet asks what becomes of the unit

### Requirement: Changed work is asked in packets

`questions.json` SHALL ask what becomes of each queued unit on another version of a due rule where no proposal waits in its repository, of each that a sent-back part changes, moves or drops, and of each started unit that rests on another version, whatever waits in its repository. It SHALL ask nothing else. The questions of one bolt SHALL follow each other.

#### Scenario: What a packet asks

- **WHEN** a changed rule that binds one context is named by one queued unit and one started unit, and a new rule is due too
- **THEN** `questions.json` holds two questions, one of each unit, with the lines that differ and no crossing

#### Scenario: A started unit while a proposal waits

- **WHEN** a proposal waits in a repository, and a queued unit and a started unit of it are on an older version of a due rule
- **THEN** `questions.json` asks of the started unit alone, and `found.json` gives the queued one as one that stays

### Requirement: A unit that waits for planning has its own question

A rule SHALL be changed where a queued unit names another version of it, tried before or not, whatever else names the due one. `questions.json` SHALL ask of that unit wherever it asks of a queued one.

#### Scenario: Another unit on the due version

- **WHEN** a unit that waits for planning names an older version of a due rule, another queued unit names the due one, and no proposal waits
- **THEN** a question asks of the unit that waits, and none of the other

#### Scenario: A unit that was never tried

- **WHEN** a queued unit that no try ended names an older version of a due rule, a started unit names the due one, and no proposal waits
- **THEN** a question asks of the queued unit

#### Scenario: A unit that a waiting proposal answers for

- **WHEN** a waiting proposal puts a queued unit on the due version, and the plan holds it on the older one
- **THEN** no question asks of the unit, and `found.json` gives it as one that stays until the proposal has ended

### Requirement: A question gives what an ended try was told

The question of a queued unit that waits for planning before it starts again SHALL give in `amended_before` each amendment that its ended tries had, the oldest first, with the versions that it put the work on as `claims`, its `words` and its `change`. One that the brief's `refused_amendments` names SHALL NOT be among them. A keep SHALL answer for the unit as an amend does.

#### Scenario: A unit that is tried again after an amendment

- **WHEN** the find reads a rule that an ended try of a queued unit was amended to, and another unit names that rule's version
- **THEN** a question asks of the queued unit, with the amendment's versions, words and change in `amended_before`

### Requirement: A packet compares each changed rule

Each of a question's `rules` SHALL give the lines that differ between its two versions as `differs`, and the question SHALL say why the change crosses a context's edge, where one of its rules binds two contexts or more or changed under units of two repositories. Where Boom does not give one of these versions, the find SHALL fail and name it.

#### Scenario: Two changed rules that each leave a question open

- **WHEN** a queued unit names two changed rules, and the new version of each has a question under `Still open:`
- **THEN** `questions.json` holds one question, whose `rules` gives both with the open questions among the lines that differ, and one `amend` puts the unit on both new versions

### Requirement: The find's exit says which stage runs next

The find SHALL exit 0 where a rule is new and no packet is asked, 5 where a packet is asked and no rule is new, 6 where both are so, and 7 where neither is.

#### Scenario: Each way

- **WHEN** the find reads a brief with a new rule, one with a changed rule of a queued unit, one with both, and one whose rule a unit names already
- **THEN** it exits 0, 5, 6 and 7

### Requirement: The session's file is checked before anything is written

Where a rule is new, `rollway planning change <brief>` SHALL check `plan.json` against `found.json` and the plan, and judge the acts that it gives. Where it refuses, it SHALL write nothing to Rollway's store, commit `refused.json` with each refusal, and exit 4. A second refusal in one run SHALL exit 1.

#### Scenario: A refusal and its second

- **WHEN** `plan.json` leaves out one of two new rules, and the file that the session writes next does so too
- **THEN** the command exits 4 and `refused.json` names the rule, then exits 1 with the same words, and the store holds no new event

### Requirement: A planning run commits no secret of its files

Before it reads `plan.json` or an answers file, Rollway SHALL look for a secret in it, by the look of the rules' module. One that holds a secret SHALL be refused as one that does not pass, with words that give the field, the line and the form and no part of the value (`no-tool-repeats-a-secret-or-a-private-name`), since the run commits them.

#### Scenario: A secret in the session's file

- **WHEN** `plan.json` holds a made-up token as a unit's outcome, or where its points stand
- **THEN** `refused.json` names the field, and holds no eight letters of the token

### Requirement: The session's file answers each new rule once

The check SHALL refuse a new rule that has no answer, or more than one, of these: new units that name it, an open unit that makes it hold, and a reason why it needs no work. It SHALL refuse a rule that is not new in the repository.

#### Scenario: A rule with no answer

- **WHEN** `plan.json` leaves out one of three new rules
- **THEN** `refused.json` names it

### Requirement: A unit says more than its rules

The check SHALL refuse a unit whose outcome is empty, or holds no word besides its title and the statements of the rules that it names; a name that is not in kebab case or that an open unit has; a kind that the brief does not name; and points that are off the scale.

#### Scenario: A rule said again

- **WHEN** the outcome of a unit is the statement of its one rule in other letters and marks, with a title above it or with none
- **THEN** `refused.json` says that the outcome is only its rules said again

### Requirement: A unit's words are short

`rollway planning change <brief>` SHALL take at most 400 characters as the words of a unit. It SHALL refuse a new unit of `plan.json` over that, and a packet's answer that amends or splits a unit into words over that SHALL clash as `words-too-long`. The refusal and the clash SHALL each give the count. The count SHALL leave out the lines that say what is missing.

#### Scenario: A unit over the bound

- **WHEN** the outcome of a new unit has 401 characters
- **THEN** the command exits 4 and `refused.json` names the unit and the count, and an outcome of 400 characters is taken

#### Scenario: A packet's answer over the bound

- **WHEN** the small model amends a unit with words of 401 characters
- **THEN** the command exits 3 with the clash `words-too-long` and the count, and with that question settled in fewer it proposes

### Requirement: A new bolt's name is short

`rollway planning change <brief>` SHALL take at most five words as the name of a new bolt, the words that its hyphens part. It SHALL refuse a new bolt of `plan.json` over that, and an answer that makes a new bolt under a longer name SHALL clash as `words-too-long`. The refusal and the clash SHALL each give the name and the count. A bolt that the plan or a waiting proposal holds SHALL keep its name, however long.

#### Scenario: A new bolt over the bound

- **WHEN** a new bolt of `plan.json` has a name of six words
- **THEN** the command exits 4 and `refused.json` names the bolt and the count, and a name of five words is taken

#### Scenario: A move to a new bolt over the bound

- **WHEN** an answer moves a unit into a new bolt with a name of six words
- **THEN** the run clashes as `words-too-long` with that question, and writes nothing

### Requirement: What is missing names the units that need it

Each entry of `missing` in `plan.json` SHALL give one line that says what is missing, and each new or open unit that needs it. It MAY name the due rule that leaves it open. The check SHALL refuse an entry with no words or more than one line, with no unit, with a name that is no new unit and no open unit, and with a rule that is not due. It SHALL refuse an outcome that opens with `Missing: `.

#### Scenario: A thing that no rule asks for

- **WHEN** an entry names a queued unit of the plan and no rule
- **THEN** the file passes

#### Scenario: An entry that names no unit

- **WHEN** an entry of `missing` has no unit
- **THEN** `refused.json` says that it names no unit that needs it

### Requirement: What is missing opens the words of its units

`rollway planning change` SHALL write each entry of `missing` as a line `Missing: <sentence>` at the head of the words of each new unit and of each waiting unit that it names, once, and SHALL change no other word of a waiting unit. It SHALL change nothing of a unit that has started. `planned.json` SHALL give what such a unit lacks, and so SHALL a new proposal, as a reason `signal` whose link is `Missing for <the unit's title>, which has begun: <sentence>`.

#### Scenario: A new unit and a waiting one

- **WHEN** one entry names a new unit and a queued unit
- **THEN** the proposal adds the first and changes the second, and the words of both open with the same line

#### Scenario: A started unit in a new proposal

- **WHEN** an entry names a started unit, and the run makes a new proposal
- **THEN** the proposal's reasons as the store keeps them hold the sentence, and the proposal touches the unit in nothing

### Requirement: Each answer of a person ends as a rule or as why it needs none

The check SHALL read `answered` where `plan.json` in its `work`, `answers.json` or `settled.json` gives it: each question of the run that a person answered, with its `repository`, `question` and `answer`, and either `rule`, a claim that Boom holds by its version, or `why`, the line that says why it needs none.

#### Scenario: An answer of each kind

- **WHEN** `plan.json` gives one answer with a `rule` that Boom holds and one with a `why`
- **THEN** the check takes both

### Requirement: The check refuses an answer that ends as nothing

The check SHALL refuse an entry of `answered` with both `rule` and `why` or neither, one whose rule Boom does not give, a question given twice in one repository, a repository in which nothing is due, and a text that is empty, over more than one line or longer than 300 characters. In `plan.json` that is a refusal of the file. In `answers.json` and `settled.json` it is a clash `unreadable` that names no question.

#### Scenario: An answer that ends as nothing

- **WHEN** an entry of `answered` in `plan.json` has no `rule` and no `why`
- **THEN** `refused.json` names its question and asks for one of the two, and the store holds nothing new

### Requirement: The settled list of answers stands in place of the first

Where a run has a `settled.json`, its `answered` SHALL take the place of the one in `answers.json`, also where it gives none.

#### Scenario: A list that is mended

- **WHEN** an entry in `answers.json` has neither, and `settled.json` gives the same question with a `why`
- **THEN** the run first clashes, and then proposes and says the answer with that line

### Requirement: A run says what became of each answer, and later runs are given it

`rollway planning change` SHALL say each entry of `answered` in one line, with its question, its answer, and the rule or why it needs none. `planned.json` SHALL give them in `answered`, and so SHALL a new proposal, as a reason `signal` whose link is `Answered: <that line>`. Work that joins a waiting proposal adds no reason to it. `given.md` SHALL hold each such line that a proposal on a due repository keeps, once, whatever became of the proposal.

#### Scenario: Two answers in a new proposal

- **WHEN** a run gives one answer with a rule and one with a `why`, and makes a new proposal
- **THEN** its words give both, and `given.md` of the next run on the repository holds both lines

### Requirement: The session's file says where each unit goes and why

The check SHALL refuse a new unit with no place or two, a new bolt with no goal or no unit, a marked bolt with no answer of keep, amend, split or cancel, an answer that the file contradicts, and a place, a new bolt or an answer with no reason of one line. An answer of amend MAY have none.

#### Scenario: A marked bolt with no answer

- **WHEN** the find marked two bolts and `plan.json` answers for one
- **THEN** `refused.json` names the other

### Requirement: The session's file holds no order that Rollway can't keep

The check SHALL refuse a wait on a unit of another bolt that has not landed, a wait of a unit in a bolt on a unit in no bolt that has not merged, a new unit in a bolt whose merge is asked for, and a new unit of the name of one that a member dropped from the waiting proposal.

#### Scenario: A wait across two bolts

- **WHEN** a new unit of a new bolt waits for a queued unit of an open bolt
- **THEN** `refused.json` says that the new unit goes into that bolt

#### Scenario: A chore that waits for a chore

- **WHEN** a new unit in no bolt waits for another new unit in no bolt
- **THEN** the file passes, and the proposal holds the wait

### Requirement: Two open bolts touch no path together without a reason

The check SHALL refuse one path that a bolt which takes a new unit touches together with another open bolt, by the paths of the new units, the paths that the file gives for an answered bolt, and the paths that a bolt's branch has changed, unless `beside` names both bolts and the path with why it does no harm.

#### Scenario: One file in two bolts

- **WHEN** a new bolt's unit touches a file that a bolt in progress changed
- **THEN** `refused.json` names the file and both bolts, and with a `beside` for them the file passes

### Requirement: A change across a context's edge reaches the larger model

`rollway planning change <brief>` SHALL check the packets' answers as `propose` does. A question that says why its change crosses a context's edge SHALL clash until `settled.json` answers it. A clash SHALL write nothing to Rollway's store, commit `clashes.json` and exit 3. A second clash in one run SHALL exit 1.

#### Scenario: A rule of two contexts

- **WHEN** the small model answers `keep` to a question whose rule binds two contexts
- **THEN** the command exits 3 with the clash `crosses-context`, and with that question settled it proposes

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

### Requirement: A run says where there is nothing to build

For each due rule that `plan.json` says needs no work, `rollway planning change` SHALL say `Nothing to build: <why>`, with the rule and the intents that the brief gives it, each by its version. `planned.json` and the answer's JSON SHALL give each in `nothing_to_build`, as its `repository`, `rule`, `intents` and `why`.

#### Scenario: A rule that main holds

- **WHEN** the one new rule of a run holds already, as `plan.json` says with why
- **THEN** the command says why under the rule and its intent, exits 0, and the store holds no new event but which repositories the run planned, where its brief held every due rule

#### Scenario: One rule with a unit and one with none

- **WHEN** one new rule needs a unit and another needs no work
- **THEN** one proposal holds the unit, and the command says why there is nothing to build for the other

### Requirement: A run ends short where an act cannot be judged

Where the store holds an act that cannot be judged, each planning command that reads the plan SHALL exit 1 with the act, the ledger's own reason and what to do. It SHALL write nothing to the store, and never say that there is nothing to build.

#### Scenario: A new rule after a yes, by three ledgers

- **WHEN** a repository's one proposal was approved, built and its bolt closed, and a run for a new rule of that repository reads the store by a ledger that holds the yes's key, by one that does not read, and by one that reads and holds another key alone
- **THEN** the first makes a proposal of its own, the second exits 1 with the ledger's reason and writes no event, and the third joins the work to the proposal, which waits

### Requirement: A rule is named on the open unit that makes it hold

A new rule that an open unit makes hold SHALL be named on that unit where the unit waits. Where the unit has started, `planned.json` SHALL give the rule, the unit and the reason, and the run SHALL change nothing of it. A unit that a waiting proposal adds SHALL keep each wait on it.

#### Scenario: A unit of a waiting proposal

- **WHEN** a plan names a rule on a unit that a waiting proposal adds, and another unit waits for it
- **THEN** the proposal then holds the unit with the rule, and the other unit still waits for it

### Requirement: The find takes a started unit as its amendments leave it

The find SHALL take a started unit to rest on what the rules' function gives for its present attempt. An amendment SHALL count as refused where the brief's `refused_amendments` names it, and nowhere else, on a drive with the cloud and on one with none. The find SHALL read none of flume's records of amendments.

#### Scenario: A unit that was amended to the due version

- **WHEN** a started unit's amendment put it on a due rule's version, and nothing refused the amendment
- **THEN** no question asks of the unit for that rule

#### Scenario: A refused amendment

- **WHEN** the amendment of a started unit is named in the brief's `refused_amendments`
- **THEN** a question asks of the unit again, with the version that it rested on before as `names`

#### Scenario: A launch that Flume has not confirmed

- **WHEN** the plan holds the start of a unit behind a due rule, and Flume does not hold its launch yet
- **THEN** a question asks of the unit as of any started one, with the launch that its start names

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

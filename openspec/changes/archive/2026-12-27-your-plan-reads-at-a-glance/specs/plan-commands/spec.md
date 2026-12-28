# Spec Delta

## ADDED Requirements

### Requirement: The plan says first how much is done, at work and to come

The text of `rollway plan` SHALL begin with `Your plan` and, at the right edge, how many units are done, at work and to come, each number of 0 left out. A merged unit is done, a started one at work, and a queued one to come. A dropped unit SHALL count nowhere. Where no unit is at work or to come, no bolt whose units have merged is still to land, and nothing waits for the person, the plan SHALL say that nothing is left to do.

#### Scenario: The counts

- **WHEN** a plan with four merged units, two started, six queued and one dropped is printed
- **THEN** its first line is `Your plan` with `4 done, 2 at work, 6 to come` at the right edge

#### Scenario: A plan with no work left

- **WHEN** a plan whose units have all merged, with no proposal that waits, is printed
- **THEN** its first line gives how many are done and no other number, and it says that nothing is left to do

### Requirement: The plan gives next what waits for the person

After its counts, the plan's text SHALL give how many things wait for the person, and each on one line in the person's words with the one command that answers it: that nothing runs the work, each waiting proposal, each manual bolt that lacks its approval, each question of an agent, each merge that came back and that no agent mends, each approval that does not verify, and each unit that its bolt landed without, in this order. Where nothing waits, it SHALL give none of these lines.

#### Scenario: A question and a merge that came back

- **WHEN** the agent of a started unit asks a question, the merge of another bolt came back, and the plan is printed
- **THEN** the lines after the counts say that 2 wait, and give each with one command, before the first repository

#### Scenario: Nothing waits

- **WHEN** a plan with one started unit whose agent asks nothing is printed while a run is at work
- **THEN** the first repository follows the counts

### Requirement: What waits is answered by the command beside it

The command of what waits SHALL be `rollway approve` for a proposal, with the start of its id only where several wait, `rollway approve --bolt <name>` for a manual bolt, `rollway run --follow` where nothing runs, and else `rollway show <name>` of the unit, or of the bolt's first unit, whose answer gives the question or the words whole with the command that answers them. Each SHALL name the command's drive where `--drive` gave it, and SHALL run as it stands.

#### Scenario: One proposal, then two

- **WHEN** the plan is printed while one proposal waits, and again while two do
- **THEN** the first gives `rollway approve`, and the second gives each proposal with a start of its id that names it alone

#### Scenario: A name that two repositories have

- **WHEN** the agents of two started units with one name in two repositories each ask a question
- **THEN** the command of each names its own unit, and neither is refused as a name of several

### Requirement: The plan gives each repository's units by title, one line for each

After what waits, the plan's text SHALL give each repository with a unit that is not dropped, by its name with no owner, or with its owner where two repositories share the name, and at the right edge how many of its units are done. Under it, each started and queued unit SHALL have one line: its state's mark, its title, and at the right edge where it stands. The title is that of a proposal's sheet. Under 70 columns the right part stands below the title.

#### Scenario: A repository with a unit in each state

- **WHEN** a repository with one unit that asks, one at work, two queued and two merged is printed at 80 columns
- **THEN** its line gives `2 done`, and under it are four lines, each with its mark, its title and where it stands, and none names a unit by its name

#### Scenario: Two repositories with one name

- **WHEN** a plan holds units of `example/kit` and of `sample/kit`
- **THEN** each is headed with its owner, and a third repository of another name without

### Requirement: A unit's line says where it stands or what it waits for

A started unit's line SHALL say `asks you` where its agent waits for the person, `checks run` where the merge queue tests it, and else `at work`. A queued unit's SHALL say `held` in a held bolt, `after` and the title of the first unit that it waits for and that has not merged, with how many more, `next` where its turn has come, and else `later`.
#### Scenario: Queued units

- **WHEN** a plan holds a queued unit whose turn has come, one that waits for it, one that waits for both, and one in a held bolt
- **THEN** they say `next`, `after` with the first's title, `after` with the first's title and `and 1 more`, and `held`

### Requirement: A unit that failed has the mark of a failure

A started unit that the merge queue sent back, and whose place waits for the person, SHALL have the mark of a failure and say `came back`. A unit whose approval does not verify SHALL have that mark and say that its yes does not verify.

#### Scenario: Two units that failed

- **WHEN** a plan holds a started unit that the merge queue sent back and that flume waits on the person for, and a queued unit whose approval does not verify
- **THEN** each has the mark of a failure, the first with `came back` and the second with the words that its yes does not verify

### Requirement: A bolt whose units have merged has a line until it lands

An open bolt that holds a merged unit and no queued or started one SHALL have a line under its repository by its goal, with the mark of its state. It SHALL say `asks for your yes` where it lacks an approval that its policy needs, `came back` where the merge queue sent it back, `held` where it is held, `checks run` where its merge is under test, that its yes does not verify where that of its units does not, and else `goes to main next`. The counts of units SHALL not count it.

#### Scenario: Three bolts that have ended

- **WHEN** three bolts whose units have merged are printed, one manual with no approval, one under test and one that came back
- **THEN** each has one line by its goal, with `asks for your yes`, `checks run` and `came back`

### Requirement: A bolt of which flume is slow says that it is on its way

Where flume gives no answer in time on the merge of a bolt whose units have merged, and nothing in Rollway's store says that the bolt waits for the person or is held, its line SHALL say `on its way to main` with the mark of work.

#### Scenario: A slow flume and an ended bolt

- **WHEN** flume gives no answer in time for the place of a bolt whose units have merged and that needs no approval, and `rollway plan` is run
- **THEN** the bolt's line says `on its way to main`, and nothing of it waits for the person

### Requirement: A bolt that an agent mends says so

Where a fix of an ended bolt is at work, the bolt's line SHALL say `came back, and an agent mends it` with the mark of work, and the plan SHALL not give the merge among what waits for the person. Where the fix's agent waits for the person, the line SHALL say `asks you` instead, and the question waits.

#### Scenario: A merge that an agent mends

- **WHEN** the merge queue sent a bolt back, a fix of it is at work, and the plan is printed before and after the fix's agent asks a question
- **THEN** the bolt's line says first `came back, and an agent mends it`, and nothing of it waits for the person, and then `asks you`, and its question waits

### Requirement: The units under a repository stand by what they need

Under a repository, the lines SHALL stand in this order: what waits for the person or failed, what is at work, what has its turn, and what comes later. Within each, the bolts stand in the order of the repository's line, then the units with no bolt.

#### Scenario: A question in the second bolt

- **WHEN** the first bolt of a line holds a started unit, and the second one whose agent asks a question
- **THEN** the second bolt's unit stands above the first's

### Requirement: The done units are listed with --done

`rollway plan --done` SHALL give the plan's first line, then each repository that has a done unit with each one by its title, in the order in which they merged, with `on` and the branch where its bolt has landed, `in its bolt` where its bolt is open, and `landed` where it has no bolt. The plan without `--done` SHALL end with that command where a unit is done, beside `rollway show <name>` where a unit is left. With `--json`, `--done` SHALL change nothing.

#### Scenario: Done units

- **WHEN** a plan with a merged unit of a bolt that landed on `main`, one of an open bolt, one with no bolt and a queued unit is printed with `--done`
- **THEN** the three have a line each, with `on main`, `in its bolt` and `landed`, and the queued unit has none

#### Scenario: The same JSON

- **WHEN** `rollway --json plan` and `rollway --json plan --done` are run on one plan
- **THEN** both print the same value

### Requirement: The plan's text names no id and no stage

The plan's text SHALL hold no id, no commit, no event's name and no name of a kind's stage, but for the start of an id or a commit in a command that cannot run without it. It SHALL say `unit` and never `piece`, and SHALL hold the words `for you` only in the plain word of the state that waits.

#### Scenario: A unit at a stage

- **WHEN** a plan is printed whose started unit works at the stage `propose` and has an id, a name and a claim
- **THEN** the text gives its title and `at work`, and neither the stage, the id nor the claim

### Requirement: A unit is shown by its title too

Where the word that `rollway show` is given names no proposal and no unit by its id, its name or a start of its id, it SHALL take the unit whose title it is, else the one whose title starts with it, whatever the letters' case, a unit in work before one that ended. Where several match, it SHALL refuse the command naming each by its name and its repository.

#### Scenario: A title from the plan

- **WHEN** `rollway show` is given the title of a queued unit in small letters, and then its first two words, which no other title starts with
- **THEN** both give the unit

### Requirement: A unit's text gives its bolt whole

The text of `rollway show` given a unit SHALL give of its bolt whether it is held, its policy, its newest approval with each approver, and its owner with where the owner came from, or that Rollway recorded none. Of a unit with no bolt it SHALL say that Rollway records no owner. The JSON SHALL keep its form.

#### Scenario: A unit of a manual bolt

- **WHEN** `rollway show` is given a unit of a manual bolt that `member-7f3a` approved and that member A owns by an intent
- **THEN** the text gives `manual`, the approval's short commit with `member-7f3a`, and A as the owner of that intent

### Requirement: A unit's text gives what waits for the person on it

On a drive with no cloud, the text of `rollway show` given a unit SHALL ask flume where the unit stands, or where its bolt's merge stands once its units have ended. It SHALL give the question of its agent or of a fix's agent, or the merge queue's words, whole, with the whole command that answers them. It SHALL say why an approval of the unit does not verify. Where flume gives no answer in time, it SHALL say once `Flume is slow to answer; the work goes on`.

#### Scenario: A question whole

- **WHEN** the agent of a started unit asks which color to take, and `rollway show` is given the unit
- **THEN** the text gives the question and the `flume retry` that answers it, which reads as one command when its lines are joined

#### Scenario: A merge that came back

- **WHEN** the merge queue failed the merge of a bolt, and `rollway show` is given a unit of it
- **THEN** the text gives the merge queue's words and the `flume retry` that asks again

### Requirement: The line that nothing runs has no color of its own

The line that says that nothing runs the drive's work SHALL be in the look's bold, with its command as the look gives a command. It SHALL begin with `Nothing runs on this drive` with a terminal and without one.

#### Scenario: The proposals into a pipe

- **WHEN** `rollway proposals` prints to a pipe on a drive whose work nothing runs
- **THEN** its first word is `Nothing`, and it holds no code of a color

## MODIFIED Requirements

### Requirement: The plan gives each repository's line of open bolts

`rollway --json plan` SHALL give, for each repository of the plan, its open bolts in the order of its line, each with its name, its goal, whether it is held, its policy, and each of its units with its name, its kind, its points, its state and the units that it waits for. A policy SHALL be `auto`, `manual`, or null where none is set, with its newest approval's artifact and each approver of it. It SHALL give each unit of the repository with no bolt that is queued or started.

#### Scenario: Two open bolts and a chore

- **WHEN** a repository's line holds the open bolts A and B in that order, B held, and a unit of the repository with no bolt is queued
- **THEN** the JSON gives A, then B marked held, each with its units, and the unit with no bolt under the repository's `no_bolt`; and the text gives each unit by its title, B's as `held`

#### Scenario: A manual bolt approved at its head

- **WHEN** the open bolt A is manual and approved at one head by `member-7f3a`, then at the same head by `member-91c2`, the open bolt B has no policy, and `rollway --json plan` is run
- **THEN** the JSON gives A's `policy` `manual` and `approved` with the full artifact and both approvers, and B's `policy` and `approved` null

### Requirement: The plan stands in the order in which it was made

`rollway plan` SHALL give a bolt's units, and a repository's units with no bolt, in the order of their ids, which sort in the order in which Rollway made them. Its text SHALL keep that order among the units that need the same. It SHALL give the repositories in the order in which the approved proposals name them, then by name.

#### Scenario: An approved draft in the plan

- **WHEN** a draft that names `boomdrivedev/rollway` before `boomdrivedev/flume`, and the unit `zinc` before the unit `iron` of one bolt, is proposed and approved, and `rollway plan` is run
- **THEN** the plan gives `boomdrivedev/rollway` first, and `zinc` before `iron`

### Requirement: The plan gives where a bolt's merge stands

`rollway --json plan` SHALL give, for each repository, the five bolts that merged last, each with its commit and its branch. On a drive with no cloud `rollway plan` SHALL ask flume for the place of each open bolt whose units have ended. The JSON SHALL give under that bolt that its merge is under test, or was sent back with the merge queue's words, and the command that answers it where flume waits for the person, and the text the bolt's line.

#### Scenario: A merged bolt

- **WHEN** a bolt's close is recorded, and `rollway --json plan` is run
- **THEN** the bolt is in no line of open bolts, and is given as merged with its commit

#### Scenario: A bolt sent back

- **WHEN** the merge queue failed a bolt's merge, and flume waits on the person to ask again
- **THEN** the JSON gives, under the open bolt, the merge queue's words and the `flume retry` that answers, and the text says that it came back and gives `rollway show` with the name of its first unit

### Requirement: The plan gives what a unit's agent asks

On a drive with no cloud, `rollway plan` SHALL ask flume for the place of each started unit, and of each live fix of a bolt whose units have ended. Its text SHALL say which agent waits for the person, and its JSON SHALL give what the agent waits for, with the command that answers it, a unit's as `asks`.

#### Scenario: A question of an agent

- **WHEN** the agent of a started unit asks which color to take, and `rollway plan` is run
- **THEN** the text says that an agent asks a question, with `rollway show` and the unit's name, and the unit's `asks` holds the question and the `flume retry` that answers it

### Requirement: A slow flume makes nothing of the plan read as lost

`rollway plan` SHALL ask for a unit's place by its one line first, and for its whole status only where the place can wait for a person. Where flume gives no answer in time, the text SHALL say once, below its first line, `Flume is slow to answer; the work goes on`, and the JSON SHALL give this as `slow`. The plan SHALL give nothing of it as not recorded. Where a one line got no answer, it SHALL ask flume for no other unit.

#### Scenario: A slow flume

- **WHEN** flume gives no answer in time for the first of two started units
- **THEN** the plan says once that flume is slow, gives both as at work and neither as not recorded, and flume is not asked for the second

#### Scenario: A question whose words come late

- **WHEN** flume gives the line of a unit that waits on an answer, and not its whole status in time
- **THEN** the plan says once that flume is slow, its text says that an agent asks a question, with `rollway show` and the unit's name, and the unit's `asks` holds the `flume status` that shows the question

### Requirement: The plan gives each bolt's owner, and each unit its bolt's owner

`rollway --json plan` SHALL give each open bolt with its owner as the standing holds it: the member, or no owner, with where the owner came from and its intent. Where the standing holds no owner of the bolt, its `owner` SHALL be null. Each unit of a bolt SHALL give its bolt's owner as its own. Each unit with no bolt SHALL give null. The plan's text SHALL give no owner, and a unit's read SHALL give it in words.

#### Scenario: A bolt that a member owns

- **WHEN** `rollway --json plan` is run, and an open bolt's owner is member A from `intent`, naming an intent
- **THEN** the bolt gives A, `intent` and the intent as its owner, and each of its units gives the same owner

#### Scenario: A bolt with no owner and a bolt with none recorded

- **WHEN** `rollway show` is given a unit of a bolt that has no owner from `drive`, and then a unit of a bolt of which the standing holds no owner
- **THEN** the first text gives no owner, from the drive's choice for its repository, and the second gives that Rollway recorded no owner for it

#### Scenario: A bolt whose owner left

- **WHEN** `rollway show` is given a unit of a bolt that has no owner from `left`, and `rollway --json plan` is run
- **THEN** the text gives the bolt no owner, as its owner left the account, and the JSON gives its owner's `member` null and `from` `left`

### Requirement: A read gives each act passed over with who took it, on which host, its rule and its words

Where a read gives an act that the store passed over, it SHALL give, in the store's order, the event's number and name, the proposal, bolt and unit that it is on, who took it, the client id of the copy that took it and whether that copy is this host's own, the rule and its words, as `passed_over` of its JSON, and as text in every read but the plan's. Who took it SHALL be the place, the member, or the SHA-256 fingerprint of the key that the signature carries, as the event gives them.

#### Scenario: A hold passed over that another host took

- **WHEN** `rollway show` is given a unit, and then `rollway --json plan` is run, on a store whose order holds two `v1.BoltHeld` of the unit's bolt, the second by the member `m2`, committed by another host's copy
- **THEN** the text gives the second hold's number, `v1.BoltHeld`, the bolt by its name, the member `m2`, the other copy's client id, `bolt-held` and its words, and the JSON's `passed_over` gives the same, marked as no act of this host

#### Scenario: A signed act passed over names its key

- **WHEN** `rollway --json show` is run for a waiting proposal whose second `v1.ProposalChanged` numbered 1 the store passed over, signed by a member's key on this host
- **THEN** its `passed_over` gives that change with the SHA-256 fingerprint of the key that its signature carries, no place and no member, marked as an act of this host

### Requirement: The plan gives the acts passed over on bolts and units

`rollway plan` SHALL give, after the repositories, each act that the store passed over that is on no proposal, in the store's order: each event but a proposal's making, change, answer, parts set and part's answer. Its text SHALL give each in one line, the unit's title or the bolt's goal with the rule's words, and then `rollway --json plan`, which gives who took it and where. Where the store passed over no such act, it SHALL give none, and its JSON's `passed_over` SHALL be empty.

#### Scenario: A hold and a proposal passed over

- **WHEN** the store passed over a `v1.BoltHeld` of an open bolt and a `v1.ProposalMade`, and the plan is read
- **THEN** the plan gives the hold among its acts passed over, naming the bolt by its goal, and gives nothing of the proposal

#### Scenario: No act passed over

- **WHEN** the plan is read, with `--json`, from a store that passed over no event
- **THEN** the text gives no act passed over, and the JSON's `passed_over` is empty

### Requirement: A command that reads the drive says first where nothing runs its work

On a drive with no cloud, where no run is at work and approved work waits for one, `rollway proposals`, `rollway approve` and `rollway run --follow` SHALL say so first, and `rollway plan` first of what waits for the person. Each SHALL give since when, with the day where that is not today, how many units and bolts wait, and `rollway run --follow`, which itself SHALL say that it goes on. With `--json` none SHALL print it, and the plan and the proposals SHALL give the same as `run`.

#### Scenario: Two units and a run that died

- **WHEN** a run was last at work at 3:51 PM, one unit has started, another has its turn, and `rollway plan` is run
- **THEN** the first of what waits is `Nothing runs on this drive since 3:51 PM, and 2 units wait for it` with the command `rollway run --follow`

#### Scenario: Three units and no run ever

- **WHEN** three queued units have their turn, no run was ever at work, and `rollway --json plan` is run
- **THEN** its `run` gives `at_work` false, `since_at` null, `with_turn` 3, `started` 0, `merges` 0 and the command in `next`

#### Scenario: A yes beside work that nothing runs

- **WHEN** a member approves a second proposal while nothing runs the first one's unit
- **THEN** the line comes before the sheet that the key is to sign

#### Scenario: A follow after a run that died

- **WHEN** a run died while a unit's agent worked, and `rollway run --follow` is started
- **THEN** its first line says since when nothing runs and ends with `This goes on with it.`, and the unit lands

#### Scenario: A run at work, and a plan with nothing to do

- **WHEN** `rollway plan` is run while a run is at work, and again once the plan holds no work and no run
- **THEN** neither gives such a line, and the JSON's `run` gives `at_work` true and then false, each with an empty `next`

#### Scenario: A drive with the cloud

- **WHEN** `rollway plan` is run on a drive that an account's `host.toml` attaches, with a queued unit whose turn has come
- **THEN** it gives no such line, and the JSON's `run` is null

#### Scenario: Work that a run would not start

- **WHEN** no run is at work, and the plan's queued units are one whose approval does not verify and one in a held bolt
- **THEN** the plan gives no such line, and `with_turn` is 0

### Requirement: The plan gives each unit that its bolt landed without

`rollway plan` SHALL give each queued unit of a merged bolt, however many bolts merged after it, and say that its bolt has landed without it, so that a new plan moves it to another bolt or drops it. The JSON SHALL give it under the merged bolt. The text SHALL give it under its repository with the mark of a failure, and among what waits for the person with `rollway show` and its name.

#### Scenario: A merged bolt that landed without a unit

- **WHEN** a bolt's close is recorded while a unit of it is queued, and `rollway plan` is run, then `rollway --json plan`
- **THEN** the text gives the unit by its title with the words that its bolt landed without it, and the JSON gives it under the merged bolt with the same reason

### Requirement: Work waits for a run where a run would take it further

A queued unit whose turn has come and whose approval verifies SHALL count as a unit that waits for a run, and so SHALL a started unit. A bolt that is not held SHALL count where its units have ended and its merge lacks no approval.

#### Scenario: A bolt whose units have landed

- **WHEN** the one unit of a bolt with the policy `auto` has landed, no run is at work, and `rollway plan` is run
- **THEN** the first of what waits for the person says that 1 bolt waits for a run

## REMOVED Requirements

### Requirement: The line that nothing runs is yellow in a terminal

**Reason**: The family's look colors a mark and never words, and Rollway has no color of its own.
**Migration**: The line is bold in a terminal, and begins with the same words with a terminal and without one.

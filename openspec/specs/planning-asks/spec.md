# planning-asks Specification

## Purpose
A member's ask for work at the command line, on a drive with or without the cloud: the repository and the accepted claims to make hold there, which reach a planning run as its brief through flume.

## Requirements

### Requirement: An ask launches a planning run for one repository

`rollway ask <owner/name> <claim>...` SHALL compose a brief of that repository and those claims, and SHALL ask flume to launch the kind `rollway/plan` with the brief's text, byte for byte, as the launch's parameters. The launch SHALL name the command's drive and the folder of the repository, and SHALL carry a short line of words that names the repository and the claims. Each launch SHALL have a name of its own, also where two asks come within a minute.

#### Scenario: An ask for two claims

- **WHEN** `rollway ask boomdrivedev/rollway` is given two claims that Boom accepts for the repository
- **THEN** flume is asked once to launch `rollway/plan` in the repository's folder on the drive `local`, and the parameters that it is given read as a brief of the drive `local`, that repository and those two claims

#### Scenario: Two asks

- **WHEN** one ask is made twice within a minute
- **THEN** the two launches name two places, so the second is not refused for the first's name

### Requirement: Boom says which version of a claim is accepted and whether it binds

The ask SHALL take each claim, its version and its statement from what `boom` gives as standing for the repository on the command's drive. Where that drive is `local`, the ask SHALL name no drive to `boom`, which then answers from the drive that it reads by default on the host. A claim named with a version SHALL be refused where Boom accepts another, naming both. A name that is no decision or invariant that stands for the repository SHALL be refused, naming it.

#### Scenario: A claim by its name alone

- **WHEN** an ask names a claim with no version
- **THEN** the brief gives the claim at the version that Boom accepts, with Boom's statement

#### Scenario: The drive that Boom is asked for

- **WHEN** an ask is made on the drive `local`, and another on the drive `d1`
- **THEN** each call of `boom` for the first gives no `--drive`, and each for the second gives `--drive d1`

#### Scenario: A version that is not the accepted one

- **WHEN** an ask names a claim at a version that Boom no longer accepts
- **THEN** it is refused with words that name the version asked and the version accepted, and flume is asked nothing

#### Scenario: A name that stands for no rule or decision of the repository

- **WHEN** an ask names a claim that Boom does not give for the repository, and another names a narrative that it does
- **THEN** each is refused with words that name it, and flume is asked nothing

### Requirement: The ask finds the repository in Boom by its address

The ask SHALL find the repository's name in Boom as the one that Boom registers with a remote of that `owner/name`. Where Boom registers none, or more than one, it SHALL refuse the ask, naming the repository, before it reads a claim.

#### Scenario: A repository that Boom does not register

- **WHEN** an ask names a repository that no remote of Boom's gives
- **THEN** it is refused with words that name the repository and `boom repo add`, and no claim is read

### Requirement: An asked claim is due because a member asked

The brief of an ask SHALL give the repository the reason `asked` with no link, and each claim `held` false. It SHALL give no member for the repository's new bolts, and no due intent. It SHALL give as the kinds that a unit may name each kind that `--kind` names, else each kind that flume says can run in the repository.

#### Scenario: The brief of an ask

- **WHEN** an ask with no `--kind` names one claim, and flume says that `flume/change@13` and `flume/chore@2` can run there
- **THEN** the brief gives the reason `asked` with a null link, the claim with `held` false, a null owner, no due intent, and the kinds `change` and `chore`

#### Scenario: The kinds named

- **WHEN** an ask is given `--kind change --kind fix`, and flume refuses neither
- **THEN** the brief gives the kinds `change` and `fix`

### Requirement: An asked claim keeps its intents

The brief of an ask SHALL give each claim the intents that `boom show` gives for its accepted version, each by its version and with its state, as the brief of a claim that does not hold does. An intent that was rejected or split SHALL read `canceled`. Boom gives an intent's maker by their name in Boom and not by a member's id, so the ask SHALL give each intent a null owner. Where Boom's answer does not say which intents a claim names, the ask SHALL be refused, naming the claim.

#### Scenario: A claim under an intent

- **WHEN** an ask names a claim whose accepted version names an intent in progress
- **THEN** the brief gives the claim that intent by the version that the claim names, `in-progress`, with a null owner

#### Scenario: An answer that does not say

- **WHEN** Boom's answer for an asked claim has no list of intents
- **THEN** the ask exits 1 with words that name the claim and the field

### Requirement: An ask that planning would leave unplanned launches nothing

Where the states of their intents leave every claim of an ask unplanned, the ask SHALL be refused before flume launches anything. Its words SHALL give each claim with why, and the command that shows each of its intents. A claim SHALL NOT count as unplanned while a unit of the repository waits for planning on its rule.

#### Scenario: A claim of a done intent

- **WHEN** an ask names one claim, whose one intent is done
- **THEN** it exits 1, says that the claim's intents are all done or canceled, and names `boom intent show` of that intent

### Requirement: The run's place is made in the repository's clone on the host

The launch SHALL name the folder that `--folder` names, else the folder that flume gives as the host's clone of the repository. Where neither gives one, the ask SHALL be refused, naming the repository and `--folder`, and SHALL launch nothing.

#### Scenario: No clone that flume knows

- **WHEN** an ask is given no `--folder`, and flume gives no clone of the repository
- **THEN** it is refused with words that name the repository and `--folder`, and no launch is asked

#### Scenario: A folder named

- **WHEN** an ask is given `--folder`
- **THEN** the launch names that folder, and flume is asked for no clone

### Requirement: An ask that cannot launch says why and exits 1

Where the composition refuses the brief, `boom` or `flume` does not run, refuses, or gives an answer that does not read, the ask SHALL be refused with words that name the program and give its own reason, and SHALL exit 1. An ask SHALL make no store of Rollway's before its run is launched.

#### Scenario: flume refuses the launch

- **WHEN** flume refuses the launch
- **THEN** the ask exits 1 with flume's reason, and the drive has no store of Rollway's

#### Scenario: A kind that is not locked

- **WHEN** flume refuses the launch because no lock records the kind `rollway/plan@9`
- **THEN** the ask exits 1, says that nothing was launched, and gives the whole command `flume kinds lock --host rollway/plan@9 rollway/bolt@1`, which locks the bolt's kind too

#### Scenario: A program that is not there

- **WHEN** `boom` is not on `PATH`
- **THEN** the ask exits 1 with words that name `boom`

### Requirement: An ask answers with the run that it launched

An ask that launches SHALL give the repository, each claim at its version, the kind that flume launched at its version, and the place by its location and its id. With `--json` it SHALL give the brief too. With `--json` or `--no-wait` it SHALL then exit 0.

#### Scenario: The answer as JSON

- **WHEN** `rollway --json ask` launches a run
- **THEN** standard output holds one JSON value with the repository, the claims, the kind, the place, its id and the brief

### Requirement: An ask says which claims are planned already

Once its run is launched, an ask SHALL say of each of its claims, at its version, whether it is planned already in the repository, whether an earlier planning run found that it needs no work there, or whether another planning run plans it now, by the function that says which rules wait for a plan. It SHALL give that function the states of the claim's intents, and each claim as not judged, since Boom's store on the computer holds no judgment. With `--json` it SHALL give them as `already`.

#### Scenario: A claim that a unit names

- **WHEN** an ask names a claim that a unit of a waiting proposal names at the same version
- **THEN** its run is launched, and the ask says that the claim is planned already

#### Scenario: A claim that needed no work

- **WHEN** an ask names a claim that an earlier run on the host found to need no work
- **THEN** its run is launched, and the ask says that an earlier planning run found that the claim needs no work

#### Scenario: A claim that a run of another host planned

- **WHEN** an ask names a claim that Boom accepted at or before the entry to which Rollway's store says that the repository was planned
- **THEN** its run is launched, and the ask says that the claim is planned already

### Requirement: What an ask can't read of the plan refuses nothing

An ask SHALL read the units, and the entry of Boom to which the repository was planned, from Rollway's store, and the earlier runs from the places that flume holds on the host, and SHALL make no store where the drive has none. What does not read SHALL be said, in JSON as `already_unread`, and SHALL refuse nothing: a member may ask again.

#### Scenario: A flume that does not answer

- **WHEN** flume does not give its places after the launch
- **THEN** the ask says that it is not known whether each claim was planned already, and exits as it would without

### Requirement: An ask waits for its proposal

Without `--json` and `--no-wait`, an ask SHALL say each stage of its run in a line, and what the run asks of the person with the command that answers it, until the run's proposal stands. It SHALL then print the proposal's sheet and the command that approves it, and exit 0. Where the run ends with no proposal and no reason why there is nothing to build, or waits for a retry of a stage that failed, it SHALL exit 1 with what the run printed.

#### Scenario: A run that proposes

- **WHEN** a run goes through its stages and makes a proposal
- **THEN** the ask gives a line for each stage, the sheet, and `rollway approve`

#### Scenario: A run that clashes

- **WHEN** a run ends on answers that clash
- **THEN** the ask exits 1 with the words of the clash

#### Scenario: The person stops the waiting

- **WHEN** the person presses Ctrl-C while the ask waits
- **THEN** the ask says that the planning run goes on, and ends nothing of it

### Requirement: An ask says where there is nothing to build

Where the run is over with no proposal and its `planned.json` gives a rule that needs no work, the ask SHALL say `Nothing to build: <why>` with the rule and its intents by their versions, give each in its JSON as `nothing_to_build`, and exit 0.

#### Scenario: A run that finds nothing to build

- **WHEN** a run is over, made no proposal, and left why its one rule needs no work
- **THEN** the ask says why, with the rule and its intent, and exits 0

### Requirement: The built command line asks and its run walks the brief

The built `rollway` SHALL launch through the `boom` and the `flume` on its `PATH`, with parameters that `rollway planning walk` takes as its brief.

#### Scenario: An ask end to end

- **WHEN** the built `rollway` asks for one claim, with programs in place of `boom` and `flume` that answer as those tools do and keep the parameters, and then runs `planning walk` on the parameters kept
- **THEN** each exits 0, and the walk asks one question, of that claim

### Requirement: An ask reads a program's reason in each form that it prints

Where `boom` or `flume` refuses an ask and prints JSON, the ask SHALL give as the program's reason the `message` of its `error`. Where the JSON has none, it SHALL give the `reason` of its `refused`, of its `not_run` or of the `refusal` in its `refused`, and else what the program printed. A member of `error` that the ask does not know, and a `kind` that it does not know, SHALL change nothing.

#### Scenario: A reason in each form

- **WHEN** `boom` refuses with one reason, once as the `message` of an `error` of a kind that Rollway does not know, once under `refused`, and once under `not_run`
- **THEN** the ask is refused each time in the same words, which hold that reason and no JSON

#### Scenario: flume refuses the launch in the one form

- **WHEN** `flume` refuses the launch and prints an `error` with a `kind`, a `message` and a `next`
- **THEN** the ask exits 1 with that `message` as flume's reason

### Requirement: An ask that waits says what its planning agent reads and does

While an ask waits, it SHALL say of its run's agents what a follow says of a unit's: each commit, the end, and in a terminal the last line. At an agent's start it SHALL say that the agent plans, with the claims that the ask named, as the first one's name and how many more. A stage of the run that Rollway itself works at SHALL stay one line. In a terminal with color these SHALL stand under `Your plan is being made`, and no name of a stage SHALL stand there.

#### Scenario: A planning run with one claim

- **WHEN** an ask to make `a-greeting-is-friendly` hold waits, and the run's agent begins the stage `answer`
- **THEN** the ask says `answer    planning  a Claude plans, with the rule a-greeting-is-friendly`

#### Scenario: The run's own stages

- **WHEN** the run goes through `walk`, `answer` and `propose`, and the agent makes one commit at `answer`
- **THEN** the ask says that Rollway works at `walk` and at `propose`, and between them the agent's start, its commit and its end

#### Scenario: An ask in a terminal

- **WHEN** the same run is waited for in a terminal with color
- **THEN** `Your plan is being made` stands once with the time, and under it that Rollway works on it and that a Claude plans, with no `walk`, `answer` or `propose`

### Requirement: An ask that waits asks a slow flume again

Where flume gives no answer in time while an ask waits, the ask SHALL say so and ask again as a follow does. Where flume gave no answer for 30 minutes, the ask SHALL end with exit 1, saying that the planning run goes on and the command that gives its proposal.

#### Scenario: A slow status of the run

- **WHEN** flume gives no answer in time to one status of the run, and answers the next
- **THEN** the ask says once that flume is slow, and goes on until the proposal stands

#### Scenario: Flume stays silent

- **WHEN** flume gives no answer for 30 minutes while an ask waits
- **THEN** the ask ends with exit 1, says that the planning run goes on, and gives `rollway proposals` for the drive

### Requirement: An ask's calls end at their limits

An ask SHALL end its launch at one hour, and each other call to `boom` or `flume` at 30 seconds. A call that ends at its limit SHALL refuse the ask with words that name the call and its limit.

#### Scenario: The limits of an ask's calls

- **WHEN** an ask reads a claim in Boom and then launches its run
- **THEN** the read has a limit of 30 seconds and the launch a limit of one hour

### Requirement: The sheet of an ask says why

Where the run left its reasons, the sheet that an ask prints SHALL say, under the goal of each bolt that the new work touches, why the bolt is new or stays as it is, and why each unit goes into it. It SHALL say which planned unit makes a rule hold and why two bolts can go on side by side. Before these it SHALL say `Nothing to build: <why>` for each rule that needs no work, with the rule and its intents. Under `For you to decide` it SHALL give each bolt that could be split or cancelled.

#### Scenario: A run that left its reasons

- **WHEN** a run's place holds a `planned.json`
- **THEN** the sheet gives each of its reasons under the bolt that it is of, or by the rule that it is of

### Requirement: The reasons name work as the sheet does, and once

The reasons of an ask's sheet SHALL name each bolt by its goal and each unit by its title, as the sheet below them does. They SHALL give no reason for a bolt that takes work besides the reasons of that work.

#### Scenario: A unit in an open bolt

- **WHEN** `planned.json` has a unit that goes into an open bolt, with a reason for each of the two
- **THEN** the sheet gives the bolt's goal, and under it the unit's title with the unit's reason alone

### Requirement: An ask says what a started unit lacks

Where the run's plan says that a unit which has started lacks something, and the proposal's reasons do not hold it, since the proposal waited before the run, the sheet that an ask prints SHALL give the unit and what is missing, and SHALL say that its agent is not told.

#### Scenario: A unit that has started

- **WHEN** the plan's `missing` names a started unit, and the work joins a proposal that waited already
- **THEN** the words before the sheet give the unit's title with the sentence, and the proposal changes nothing of the unit

### Requirement: An ask plans with the kinds that can run

Before it launches, an ask SHALL ask flume once, with `flume status --binding --json --repository <folder>`, which kinds can run in the repository's folder. A kind can run where flume gives its newest version there with no refusal and says that it lands. Where no kind can run, or `--kind` names one that flume refuses or does not give, the ask SHALL be refused with flume's words for each and the file to change, and SHALL launch nothing.

#### Scenario: A kind that can't run

- **WHEN** an ask names `--kind change`, and flume refuses `flume/change@13` there with words of its own
- **THEN** the ask exits 1 with those words, and launches nothing

#### Scenario: No kind that fits

- **WHEN** flume refuses each kind of the repository
- **THEN** the ask exits 1 with the words for each kind and names `.config/flume.toml`

### Requirement: An ask names the refused amendments in its brief

On a drive with no cloud, the brief of an ask SHALL name in `refused_amendments` each amendment of the present attempt of a started unit of its repository that `rollway status` gives as refused for `follows`, `claims` or `made_by` there, and no other but those of ended tries. One that does not read SHALL NOT be named. On a drive with the cloud the brief of an ask SHALL leave the field out.

#### Scenario: A refused amendment and one that waits

- **WHEN** a drive with no cloud has two started units in the asked repository, the amendment of one is refused for `claims`, and that of the other waits
- **THEN** the brief names the first alone

#### Scenario: A refused amendment in another repository

- **WHEN** the only refused amendment is of a started unit of another repository
- **THEN** the brief names none

#### Scenario: A drive with the cloud

- **WHEN** an ask is made on a computer of a drive with the cloud, whose store holds an amendment
- **THEN** the brief has no `refused_amendments`, and flume and Boom are not asked of the amendment

### Requirement: An ask names the refused amendments of ended tries

On a drive with no cloud, `refused_amendments` of an ask's brief SHALL also name each amendment of an ended try that is refused for `follows`, `claims` or `made_by`, judged as if the try worked still, of a unit of the asked repository that came back or is tried again and that still names a version which the amendment replaced.

#### Scenario: An amendment that no planning run made

- **WHEN** the amendment of an ended try names no planning run of the drive, and the unit is tried again
- **THEN** the brief names the amendment, so the find takes the unit as any queued one

#### Scenario: An amendment that no place took

- **WHEN** an amendment that a planning run made was written for a try whose place ended without it, and the unit is tried again
- **THEN** the brief does not name it, and the find asks of the unit

### Requirement: An ask says of no rule that a unit is behind that it needs no work

Where a unit that has started, that came back or that waits for planning is behind a rule, an ask SHALL NOT say that an earlier planning run found that the rule needs no work, nor that the rule is planned already.

#### Scenario: A run that found no work before

- **WHEN** a run found that a rule needs no work, a unit waits for planning on an older version of it, and a member asks for the rule
- **THEN** the ask launches its run and says nothing of the earlier one

### Requirement: Refused amendments that do not read refuse no ask

Where Rollway's store does not read, an ask on a drive with no cloud SHALL launch its run with a brief that names no refused amendment, and SHALL say why, in JSON as `refused_unread`.

#### Scenario: A store that does not read

- **WHEN** an ask is made, and Rollway's store of the drive does not open
- **THEN** its run is launched, the brief has no `refused_amendments`, and the ask says why

### Requirement: An ask says which started units its run amended

Where the run's `planned.json` gives amended units, an ask that waits SHALL say each by its title, with its new words and what its agent is to change, or that its work stays as it is. Where the run is over with no proposal, the ask SHALL say so too, give them in its JSON, and exit 0.

#### Scenario: A run that amended a unit and proposed nothing

- **WHEN** the one rule of an ask changed under a started unit alone, and its run amended the unit
- **THEN** the ask says the unit with its new words and the change, and exits 0

#### Scenario: A run that amended one unit and proposed another

- **WHEN** a run amended a started unit and made a proposal
- **THEN** the words before the sheet say the amended unit, and the sheet follows with the command that approves it

### Requirement: A claim that a started unit is behind is not planned already

An ask SHALL give the function that says which rules wait each started unit with the versions that it rests on, by its plan and its amendments. A claim that such a unit rests on at another version SHALL NOT be said to be planned already.

#### Scenario: One unit on the new version and one behind

- **WHEN** a queued unit names an asked claim's version, and a started unit rests on an older one
- **THEN** the ask launches its run and does not say that the claim is planned already

### Requirement: An ask is refused while the drive joins a cloud

While the command's drive joins a cloud, `rollway ask` SHALL be refused with `This drive is joining a cloud. New work starts there.`, before Boom or flume is asked for anything. Where it is not known whether the drive is joining, it SHALL be refused with why. A planning run that was launched before SHALL go on, and its proposal SHALL be taken.

#### Scenario: An ask during a join

- **WHEN** a member runs `rollway ask` on a drive that is joining a cloud
- **THEN** it exits 1 with those words, and neither `boom` nor `flume` was called

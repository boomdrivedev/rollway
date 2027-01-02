# plan-rules Specification

## Purpose
Rollway's rules judge each act on a drive's plan against the plan and its proposals as they stand, and hold the state machines of a bolt and a unit, so that the command line, the page and the cloud take and refuse the same acts.

## Requirements

### Requirement: The rules judge each act against the plan and its proposals as they stand

Rollway's rules SHALL judge one act at a time on a drive's plan, on its milestones or on a waiting proposal, against the plan and its proposals as they stand. The rules SHALL take an act whole and give the plan and the proposals as the act leaves them, or refuse the act. A refusal SHALL name its rule and give its reason in words, and SHALL leave the plan and the proposals as they stood.

#### Scenario: A refused act changes nothing

- **WHEN** any act is judged against any plan and proposals that taken acts made, and the rules refuse it
- **THEN** the refusal names one rule of the rules' list, and the plan and the proposals are equal to the plan and the proposals before the act

#### Scenario: A taken act gives what it leaves

- **WHEN** a move of an open bolt to the head of its repository's line is judged
- **THEN** the rules take it, and give the plan with that bolt first in the line and every bolt, unit and proposal as it stood

### Requirement: The plan keeps its shape after each taken act

After each act that the rules take, each unit in a bolt SHALL be of the bolt's repository, and no unit SHALL wait for itself through the units that it waits for, where a wait for where a unit's work runs is one for each unit of that unit's bolt. Each open bolt SHALL stand once in its repository's line and a closed bolt in none. Each repository SHALL be in at most one waiting proposal.

#### Scenario: Any sequence of taken acts

- **WHEN** any sequence of acts is judged from an empty plan, each against what the acts before it left
- **THEN** after each act that the rules take, the plan and its proposals hold each of these properties

### Requirement: A queued unit waits only for work that its base will hold

Each queued unit SHALL wait to merge only for units in its own bolt, for units whose work has landed, or, where it has no bolt, for units of its repository with no bolt. The work of a unit has landed once it merged and its bolt closed, or once it merged where it has no bolt. The rules SHALL refuse each act that would leave another wait.

#### Scenario: A unit in no bolt that waits for one that has not merged

- **WHEN** a proposal adds a unit with no bolt that waits for a queued or started unit of its repository with no bolt
- **THEN** the rules take it

#### Scenario: A unit of a bolt that waits for one in no bolt that has not merged

- **WHEN** a proposal adds a unit in a bolt that waits for a queued or started unit with no bolt
- **THEN** the rules refuse it under the rule that a wait is across bolts, and take it once that unit has merged

### Requirement: A wait has one of three shapes

A unit's wait SHALL name one unit, and that it merged, that a channel holds its work, or that an installation runs it, with the seconds that the installation must have run it where the wait gives them. A wait on a channel or an installation SHALL name the repository whose policy declares it and the component (`a-unit-can-wait-for-where-another-units-work-runs@c53c924d0ac1`).

#### Scenario: A wait for a channel

- **WHEN** a member sets a unit to wait for a channel to hold the work of a unit of another bolt
- **THEN** the unit's wait names that unit, the channel, its component and the repository that declares it

### Requirement: A hash holds each wait whole

Each hash that holds a unit SHALL hold its waits whole, in the order of the bytes of each one's own RFC 8785 JSON.

#### Scenario: Two waits in another order

- **WHEN** two units differ only in the order of their waits
- **THEN** their hashes are the same

### Requirement: The rules refuse a wait that can never end

The rules SHALL refuse two equal waits of one unit, a wait on a channel or an installation for a unit of the same bolt or for work that was dropped, and each act that would close a circle of waits.

#### Scenario: A wait for a unit of the same bolt to run

- **WHEN** a member sets a unit to wait for a channel to hold the work of a unit of its own bolt
- **THEN** the rules refuse it under the rule that a wait is within a bolt

#### Scenario: A circle through two bolts

- **WHEN** a unit of the first bolt waits for the work of the second to run, and a unit of the second is set to wait for the work of another unit of the first to run
- **THEN** the rules refuse it under the rule that waits make a circle

### Requirement: A member sets what a queued unit waits for

The rules SHALL take a member's `v1.UnitWaitsSet` only for a queued unit that no waiting proposal touches, and only where its `work_hash` names the unit as the plan holds it, with no dependents. The unit SHALL then wait for the act's list alone. The rules SHALL refuse a proposal that changes or moves a unit whose waits were set by an event after the proposal's `point`.

#### Scenario: Waits set on a unit that a waiting proposal touches

- **WHEN** a waiting proposal changes a queued unit, and a member sets that unit's waits
- **THEN** the rules refuse it under the rule that the unit is in a proposal

#### Scenario: A proposal made before the waits were set

- **WHEN** a member set a unit's waits by event 9, and a proposal made after event 8 changes the unit
- **THEN** the rules refuse the proposal under the rule that the waits were set since, and take it where its `point` is 9

### Requirement: A member adds a unit to an open bolt

The rules SHALL take a unit that a member adds to a bolt only where the bolt is open in the plan and of the unit's repository, the unit's id names no unit of the plan, and each unit that it waits for to merge is in that bolt or its work has landed. The unit SHALL then stand queued in that bolt. The rules SHALL not ask whether a waiting proposal covers the bolt's repository.

#### Scenario: A unit added to an open bolt

- **WHEN** a member adds a unit to an open bolt of its repository, while a waiting proposal covers that repository
- **THEN** the rules take it, and the unit stands queued in the bolt

#### Scenario: A unit that waits for a merge into another open bolt

- **WHEN** a member adds a unit that waits for a unit that merged into another bolt, which is open
- **THEN** the rules refuse it under the rule that a wait is across bolts, name the unit waited for and its bolt, and say to put the new unit into that bolt or to plan it once that bolt has landed

#### Scenario: A unit added to a closed bolt

- **WHEN** a member adds a unit to a bolt that has closed
- **THEN** the rules refuse it under the rule that a bolt is not open

#### Scenario: A unit added to a bolt of another repository

- **WHEN** a member adds a unit of one repository to an open bolt of another
- **THEN** the rules refuse it under the rule that a bolt is of another repository

### Requirement: An act on a bolt names it as its maker read it

A move of a bolt and a unit added to one SHALL each name the bolt by `bolt_hash`, the hash of the form `rollway-work/1` with no dependents: the bolt's `bolt`, `repository`, `name` and `goal`, and none of its units. The rules SHALL refuse either act where that is not the bolt's hash, under the rule that work changed since it was read. An agent's move SHALL name it too.

#### Scenario: A bolt whose goal changed

- **WHEN** a move of an open bolt, or a unit added to it, names the bolt by the hash that it had before its goal changed
- **THEN** the rules refuse it under the rule that work changed since it was read, and take the act that names the bolt's hash as it is now

### Requirement: An open bolt moves in its repository's line

The rules SHALL move an open bolt `to` the head of its repository's line, `first`, or to the place `after` another open bolt of the same repository. The rules SHALL refuse a move of a bolt that is not open, a move after a bolt of another repository or after a bolt that is not open, and a move after the bolt itself.

#### Scenario: A bolt moved after another

- **WHEN** a repository's line holds the open bolts A, B and C in that order, and C is moved after A
- **THEN** the rules take it, and the line holds A, C and B

#### Scenario: A bolt moved after a bolt of another repository

- **WHEN** an open bolt is moved after an open bolt of another repository
- **THEN** the rules refuse it under the rule that a bolt is of another repository

### Requirement: The work of all repositories has one order

The rules SHALL give each open bolt and each unit in work with no bolt in one order over all repositories, by the number of the event whose yes put it in the plan (`a-bolt-stands-in-the-order-of-the-first-milestone-it-serves`). A repository's bolts SHALL keep the order of its line within the places that their yeses gave them. What starts, which merge is asked for and what the plan lists SHALL take this order.

#### Scenario: The later repository of the alphabet approved first

- **WHEN** a bolt of `acme/zephyr` was approved before a bolt of `acme/atlas` that was drafted earlier
- **THEN** the start of the first is due before that of the second, and so is the ask for its merge

#### Scenario: A moved bolt

- **WHEN** the bolts A of one repository, B of another and C of the first were approved in that order, and a member moves C to the head of its line
- **THEN** the order is C, B and A

### Requirement: Work of one yes stands as its proposal has it

Where one yes put several things in the plan, they SHALL stand by their repositories, as the proposals with work in the plan name them, a repository's bolts before its units with no bolt. Work of an earlier yes SHALL stand before that of a later one, also of one proposal. What has no number, as in a standing of an older build, SHALL stand after what has one.

#### Scenario: One yes over two repositories

- **WHEN** one yes approves a bolt and a unit with no bolt of `acme/zephyr` and a bolt of `acme/atlas`, which its proposal names in that order
- **THEN** the order is the bolt and the unit of `acme/zephyr`, and then the bolt of `acme/atlas`

#### Scenario: Two yeses of one proposal

- **WHEN** a member approves the third bolt of a proposal, and then the first
- **THEN** the third stands before the first

### Requirement: A bolt that a member moved is theirs until they give it back

The standing SHALL mark a bolt that a member moved, `first` or `after` another, as placed by a member, until a member moves it `to` the order of the `milestones`. That move SHALL leave the line as it is. A move with no signature is an agent's, and SHALL leave the mark as it is (`a-bolt-stands-in-the-order-of-the-first-milestone-it-serves`).

#### Scenario: A bolt given back

- **WHEN** a member moved a bolt to the head of its line, and a member then moves it to the order of the milestones
- **THEN** the rules take it, the line is as it was, and no member placed the bolt

### Requirement: A bolt closes once none of its units runs

The rules SHALL close an open bolt of whose units none is started. A closed bolt SHALL leave its repository's line and take no unit. A unit that is queued at the close SHALL stay queued in the closed bolt, where the rules refuse its start, until an approved proposal moves it to another bolt or drops it. The rules SHALL refuse the close of a bolt that is not open, and of a bolt with a unit that is started.

#### Scenario: A bolt with a queued unit

- **WHEN** the close of an open bolt is judged, and one of its units is queued and none is started
- **THEN** the rules take it, and the unit is queued in the closed bolt

#### Scenario: A bolt with a started unit

- **WHEN** the close of an open bolt is judged, and one of its units is started
- **THEN** the rules refuse it under the rule that a bolt has work

### Requirement: A unit that came back stays so in a closed bolt

A unit that came back SHALL stay so when its bolt closes. The rules SHALL refuse its retry there, and SHALL take a member's removal of it.

#### Scenario: A bolt that landed without a unit

- **WHEN** a bolt closes while a unit of it came back, and a retry of that unit is judged
- **THEN** the rules refuse the retry under the rule that a bolt is not open

### Requirement: A unit starts once each unit it waits for has merged

The rules SHALL start a queued unit whose bolt is open, or which has no bolt, once each unit that it waits for has merged in its own bolt or has landed. The rules SHALL refuse the start of a unit that is not queued, of a unit whose bolt is not open, and of a unit that waits for a unit that has not merged or that merged into another bolt that has not landed.

#### Scenario: A unit whose wait has not merged

- **WHEN** the start of a queued unit is judged, and a unit that it waits for is started
- **THEN** the rules refuse it under the rule that a wait has not merged

#### Scenario: A wait that an older build took

- **WHEN** a standing holds a queued unit that waits for a unit merged into another bolt, and that bolt is open or dropped
- **THEN** the rules refuse its start under the rule that a wait has not merged, and take it once the open bolt has closed

#### Scenario: A unit in no bolt that waits for another

- **WHEN** a queued unit with no bolt waits for a unit of its repository with no bolt, which is started and then merges
- **THEN** the rules refuse its start under the rule that a wait has not merged, and take it once the other has merged

### Requirement: A unit that waits for where work runs stays queued

The rules hold no reading of where work runs, so a unit that waits for a channel or an installation SHALL stay queued, and the refusal of its start SHALL say what it waits for.

#### Scenario: A unit that waits for where work runs

- **WHEN** the start of a queued unit is judged, and the unit waits for a channel to hold another unit's work
- **THEN** the rules refuse it under the rule that a wait is not running, and name the channel, its component and its repository

### Requirement: No unit that waits for planning starts

A host SHALL be able to give a standing the amendments of ended tries, as `amended`, each `{ "launch", "amendment" }`. The rules SHALL refuse the start of a queued unit that names a version which such an amendment of one of its own tries replaced, under the rule that the unit waits for planning. The refusal SHALL give as `next` the command that lets the unit go on, and none where a proposal waits in its repository. No act SHALL put an amendment into the standing.

#### Scenario: The start of a unit that waits for planning

- **WHEN** the start of a unit that is tried again is judged, and `amended` holds an amendment of its ended try that replaced a version which the unit names
- **THEN** the rules refuse it under `unit-waits-for-planning`, with `rollway ask <repository> <rule>` as `next`, and take it once the plan names no such version

### Requirement: The refused start of a unit that waits for planning gives a command that is taken

The command that lets a unit go on SHALL be the whole `rollway ask` of the rules in force in the place of the versions that were replaced, by `newest`, and of no rule whose place another took. Where `newest` says nothing of a version, the rule SHALL be the last one that the amendments put in its place.

#### Scenario: Another rule took the place of the amended one

- **WHEN** the start of a unit is refused whose ended try was amended to a version of a rule, and `newest` gives a version of the rule that superseded it
- **THEN** `next` is the `rollway ask` of the superseding rule alone

### Requirement: The refused start of a unit gives the drop where no rule stands in the place of one

A host SHALL be able to give a standing `stands_for`, for each repository the names of the rules that stand there. Where `newest` gives null for a replaced version, or `stands_for` gives the repository and lacks the rule in force, the command SHALL be the `rollway drop --unit` of the unit, and the refusal's words SHALL say that no rule stands in that one's place. A repository that `stands_for` lacks SHALL have no unit dropped for that.

#### Scenario: The rule in force no longer stands for the repository

- **WHEN** `stands_for` gives the unit's repository without the rule in force
- **THEN** `next` is `rollway drop --unit <name>`, and the words name the unit's rule that has none in its place

### Requirement: A unit that has started goes on

A unit that has started SHALL go on, whatever it waited for (`a-unit-can-wait-for-where-another-units-work-runs@c53c924d0ac1`).

#### Scenario: A started unit whose wait has not landed

- **WHEN** a started unit waits for a unit that merged into another bolt, which is open, and the end of its launch is judged as landed
- **THEN** the rules take it, and the unit is merged

### Requirement: A started unit merges or comes back

The end of a unit's launch SHALL merge the unit where it landed or was done, and SHALL bring it back where it was dropped, refused or canceled. The rules SHALL also bring back a queued unit whose turn has come and whose launch was refused.

#### Scenario: A queued unit merged

- **WHEN** the merge of a queued unit that never ran is judged
- **THEN** the rules refuse it under the rule that a unit is not started

#### Scenario: Each end of a launch

- **WHEN** a started unit's launch ends landed, done, dropped, refused or canceled
- **THEN** the unit is merged after the first two and came back after each other, and only after the first two has a unit that waits for it its turn

### Requirement: A landing merges a unit in any of its tries

The rules SHALL merge a unit that has run, whether it runs, came back or is queued again. They SHALL refuse the end of any other unit, and an end that the plan holds already.

#### Scenario: A landing of an earlier try

- **WHEN** a unit came back, is tried again and runs, and the landing of its first try is judged
- **THEN** the unit is merged, and the rules refuse a later end of its second try

### Requirement: Work that came back is tried again or dropped

A retry SHALL queue a unit that came back, and SHALL name the unit's last launch that ended. A removal SHALL drop a unit that is queued or came back, with each queued unit that waits for it, directly or through others. The rules SHALL refuse a removal that does not name just those units, or whose work changed since its maker read it. All of this SHALL hold of a unit with no bolt too (`a-unit-that-came-back-is-tried-again-or-dropped`).

#### Scenario: A drop with what waits for it

- **WHEN** a bolt has one merged unit, one that came back and one that waits for that one, and a member's removal of the second names the third
- **THEN** both are dropped, and the bolt's merge is due

#### Scenario: A removal that leaves a unit out

- **WHEN** a removal of a unit names no unit, and a queued unit waits for it
- **THEN** the rules refuse it under the rule that the dependents differ

### Requirement: A removed bolt takes what waits for its units along

A removal of a bolt SHALL drop each of its units that is queued or came back, with each queued unit of any other bolt that waits for one of its units, directly or through others.

#### Scenario: A bolt dropped that a unit of another bolt waits for

- **WHEN** a member drops a bolt, and a queued unit of another bolt waits for the work of one of its units to run
- **THEN** the unit goes with the bolt, and the rules refuse a removal that does not name it

### Requirement: A bolt that came back is tried again or dropped by a member

The end of an open bolt's launch SHALL bring the bolt back where it was dropped, refused or canceled. The bolt SHALL stay open, its units SHALL stay as they are, and none of them SHALL have its turn, until a member's retry of the bolt or a removal.

#### Scenario: A bolt whose launch was refused

- **WHEN** a bolt's launch ends refused, and a member's retry of the bolt is judged and then a second
- **THEN** nothing of the bolt is due before the first, the bolt's place is due after it, and the rules refuse the second under the rule that a bolt did not come back

### Requirement: A bolt's retry answers its last end, and is a member's

The rules SHALL refuse a retry of a bolt that did not come back, one from an agent's place, and one that names another launch than the bolt's last that ended. A retry that names a request to merge SHALL be taken while the bolt is open, and SHALL change nothing.

#### Scenario: An agent's retry of a bolt

- **WHEN** a bolt came back, and a retry of it that names a place is judged
- **THEN** the rules refuse it, since a bolt's retry is a member's, and the bolt still waits for its answer

### Requirement: A removal counts only by its member's signature

A removal SHALL count only where it is an act of the form `rollway-act/1` that a key signed which the drive's ledger holds for a member, by the check that a member's answer has. One that does not count SHALL be refused under `act-not-counted` and SHALL drop nothing.

#### Scenario: A removal that no member signed

- **WHEN** a removal of a queued unit is judged with no signature, with a time changed after its signature, or with the signature of a key that the ledger holds for no member
- **THEN** each is refused under `act-not-counted`, the unit stays queued, and the member's own removal after them drops it

### Requirement: A removal can drop a bolt

A removal of a bolt SHALL take each of its units that is queued or came back, and SHALL be refused while one runs. An open bolt that a unit's removal leaves with nothing to do and nothing merged SHALL be dropped, and so SHALL each other open bolt that a removal of a unit or of a bolt leaves so. A bolt that holds a unit that is queued, runs, merged or came back SHALL stay open.

#### Scenario: A bolt with nothing left

- **WHEN** a removal takes the last unit of a bolt of which nothing merged
- **THEN** the bolt is dropped and leaves its repository's line

#### Scenario: Another bolt with nothing left

- **WHEN** a member drops a bolt, and the one unit of another bolt waits for its work
- **THEN** the unit and both bolts are dropped, and neither bolt stands in its repository's line

### Requirement: An open bolt and a unit in work each have their own name in their repository

No two open bolts of one repository SHALL share a name, and no two units of one repository that are queued, started or came back SHALL share a name. The rules SHALL refuse each act that would give a bolt or a unit such a name, in the plan or in the plan as a waiting proposal leaves it.

#### Scenario: A unit added under a queued unit's name

- **WHEN** a member adds a unit to an open bolt under the name of a queued unit of the same repository
- **THEN** the rules refuse it under the rule that a name is taken

#### Scenario: A name that a merged unit had

- **WHEN** a member adds a unit under the name of a merged unit of the same repository
- **THEN** the rules take it

### Requirement: A unit's points are on Flume's Fibonacci scale

A unit's points SHALL be one of 1, 2, 3, 5, 8, 13, 21, 34, 55 and 89. The rules SHALL refuse each act that gives a unit other points.

#### Scenario: Points off the scale

- **WHEN** a member adds a unit of 4 points, or of 0 points
- **THEN** the rules refuse each under the rule that points are off the scale

### Requirement: An open bolt's promotion policy is set, and a manual bolt keeps its policy

The rules SHALL set the promotion policy, `auto` or `manual`, of an open bolt. A bolt that no policy names SHALL take its branch's policy, which the rules do not hold. The rules SHALL refuse a policy of a bolt that is not open, every policy of a bolt whose policy is manual, and `auto` for a bolt whose policy is auto.

#### Scenario: A bolt set manual

- **WHEN** a policy of `manual` for an open bolt that no policy names is judged
- **THEN** the rules take it, and give the plan with that bolt manual and every other bolt, unit and proposal as it stood

#### Scenario: A manual bolt set back to auto

- **WHEN** a policy of `auto` for a bolt whose policy is manual is judged
- **THEN** the rules refuse it under the rule that a bolt is manual

#### Scenario: An auto bolt set auto again

- **WHEN** a policy of `auto` for a bolt whose policy is auto is judged
- **THEN** the rules refuse it under the rule that a policy is unchanged

#### Scenario: A policy of a closed bolt

- **WHEN** a policy of `manual` for a bolt that has closed is judged
- **THEN** the rules refuse it under the rule that a bolt is not open

#### Scenario: A manual bolt stays manual

- **WHEN** any sequence of acts is judged from an empty plan, each against what the acts before it left
- **THEN** each bolt whose policy a taken act set to manual is manual after each later act that the rules take

### Requirement: An approval names one artifact of an open bolt whose policy is not auto

The rules SHALL take an approval of an open bolt whose policy is manual or that no policy names, and SHALL keep each approval on its bolt, with its artifact and its approver, in the order taken. The rules SHALL refuse an approval of a bolt that is not open, and of a bolt whose policy is auto. Whether an approval's signature counts is judged before these rules.

#### Scenario: A manual bolt approved

- **WHEN** an approval of one artifact of an open bolt whose policy is manual is judged
- **THEN** the rules take it, and give the plan with that approval on the bolt and every other bolt, unit and proposal as it stood

#### Scenario: Two approvers of one head

- **WHEN** two approvals of one artifact of a manual bolt, by two approvers, are judged in turn
- **THEN** the rules take each, and the bolt holds both approvals in that order

#### Scenario: A bolt that no policy names approved

- **WHEN** an approval of an open bolt that no policy names is judged
- **THEN** the rules take it

#### Scenario: An auto bolt approved

- **WHEN** an approval of a bolt whose policy is auto is judged
- **THEN** the rules refuse it under the rule that a bolt is auto

#### Scenario: A closed bolt approved

- **WHEN** an approval of a bolt that has closed is judged
- **THEN** the rules refuse it under the rule that a bolt is not open

### Requirement: A bolt's owner is set on an open bolt or on a bolt that a waiting proposal makes

The rules SHALL take a bolt's owner set only where its bolt is an open bolt of the plan, or a bolt that a waiting proposal makes, and where the bolt is of the event's repository. The standing SHALL then hold the bolt's owner, which is a member or none, where the owner came from, and its intent, in place of any owner before. The rules SHALL take the owner whatever member it names.

#### Scenario: An owner set on a bolt that a waiting proposal makes

- **WHEN** a proposal that makes a bolt waits, and the bolt's owner is set to a member from `intent`, naming the intent
- **THEN** the rules take it, and the standing holds that member as the bolt's owner, from `intent`, with the intent

#### Scenario: The owner stays once the yes makes the bolt

- **WHEN** a bolt that a waiting proposal makes has an owner, and a member approves the proposal
- **THEN** the rules take the yes, and the standing holds the open bolt's owner as it was set

#### Scenario: A bolt owned again

- **WHEN** an open bolt's owner is a member from `intent`, and its owner is then set to no member from `drive`
- **THEN** the rules take it, and the standing holds no owner for the bolt, from `drive`, with no intent

#### Scenario: An owner set on a closed bolt

- **WHEN** the owner of a bolt that has closed is set
- **THEN** the rules refuse it under the rule that a bolt is not open

#### Scenario: An owner set on a bolt that no waiting proposal makes

- **WHEN** the owner of a bolt is set, and the bolt is neither in the plan nor in a waiting proposal, because its proposal was sent back
- **THEN** the rules refuse it under the rule that a bolt is not open

#### Scenario: An owner set under another repository

- **WHEN** the owner of an open bolt of one repository is set by an event that names another repository
- **THEN** the rules refuse it under the rule that a bolt is of another repository

#### Scenario: Each owner names a bolt

- **WHEN** any sequence of acts is judged from an empty plan, each against what the acts before it left
- **THEN** after each act that the rules take, each owner that the standing holds names a bolt of the plan or a bolt that a proposal makes

### Requirement: A member hands an intent on

`v1.IntentOwnerSet` SHALL set the owner of an intent, by its name with no version: a member, or nobody. The standing SHALL give the newest under `intent_owners`, in the order of the intents' names. Whom a proposal counts for SHALL follow it in place of the member who made the intent (`work-takes-the-owner-of-the-intent-it-comes-from`, `an-item-has-one-owner-or-none`).

#### Scenario: An intent that is handed on twice

- **WHEN** an intent is handed to one member, and then to nobody
- **THEN** the rules take both, and the standing gives the intent nobody as its owner

#### Scenario: A plan of an intent that was handed on

- **WHEN** a member made an intent, another member was handed it, and a proposal's one part serves it
- **THEN** the proposal counts for the member who was handed it

### Requirement: A bolt is left with no owner when its owner leaves

The rules SHALL take a bolt left with no owner, `v1.BoltOwnerRemoved`, only where its bolt is an open bolt of the plan, or a bolt that a waiting proposal makes, and where the bolt is of the event's repository. The standing SHALL then hold no owner for the bolt, from `left`, with no intent, in place of any owner before.

#### Scenario: An open bolt whose owner left

- **WHEN** an open bolt's owner is member A from `intent`, and the bolt is left with no owner because A left
- **THEN** the rules take it, and the standing holds no owner for the bolt, from `left`, with no intent

#### Scenario: A closed bolt whose owner left

- **WHEN** a bolt that has closed is left with no owner
- **THEN** the rules refuse it under the rule that a bolt is not open

#### Scenario: A bolt left with no owner under another repository

- **WHEN** an open bolt of one repository is left with no owner by an event that names another repository
- **THEN** the rules refuse it under the rule that a bolt is of another repository

### Requirement: A member changes the drive's milestones

The standing SHALL hold the drive's milestones in the drive's order. `v1.MilestonesChanged` SHALL make, describe, move or drop a milestone, or give one a target or take one off it, in the order of its list, all of them or none. Each milestone SHALL be left with one target or more, no two with one id, and a dropped one's id SHALL stay taken (`a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once`).

#### Scenario: A milestone left with no target

- **WHEN** a member takes the only target off a milestone
- **THEN** the rules refuse it under the rule that a milestone has a target

#### Scenario: Several changes at once

- **WHEN** a member describes one milestone, moves another first and drops a third in one act
- **THEN** the rules take the act, and the order holds the first two alone

### Requirement: An act on the milestones names them by their hash

The hash of the form `rollway-milestones/1` SHALL hold each milestone that is not dropped, in the drive's order, with `milestone`, `name`, `says`, `reached`, and its targets by their ids as the events that set them have them. The rules SHALL refuse a change of the milestones, and the end of a target, that names another hash.

#### Scenario: Milestones that changed since

- **WHEN** a member drops a milestone, naming the milestones by the hash that they had before a move
- **THEN** the rules refuse it under the rule that the milestones changed since

### Requirement: A target in words ends by its member's word

`v1.MilestoneTargetEnded` SHALL end a target in words of an open milestone, once, and only where the member that the target names signed it. It SHALL end no target that names a claim (`a-target-in-words-ends-by-the-word-of-the-member-it-names`).

#### Scenario: The word of another member

- **WHEN** a target in words names member B, and member A signs its end
- **THEN** the act does not count, and the target has not ended

### Requirement: A milestone is reached once

The rules SHALL take `v1.MilestoneReached` of an open milestone only where it names exactly the targets that the milestone has, each with the same claim by name and the same place, and where each target in words has ended. The claim's version may be another. A reached milestone SHALL stay reached, and SHALL gain and lose no target.

#### Scenario: Reached with a newer version

- **WHEN** a milestone's one target names a claim, and the milestone is reached with a newer version of the claim at the same place
- **THEN** the rules take it, and the milestone keeps the target as it was set

#### Scenario: A word that is owed

- **WHEN** a milestone is said to be reached while a target in words has not ended
- **THEN** the rules refuse it under the rule that a target is not met

### Requirement: No event says that a claim's target is met

That a target which names a claim is met SHALL be no event of the store and SHALL stand in no table. Whoever reads an open milestone SHALL give at each read which of those targets are met. Of a milestone's progress the store SHALL keep only the word that ended each target in words, and when and with which versions the milestone was reached (`a-milestones-state-is-worked-out-and-only-its-reaching-is-stored`). What is left SHALL be a count of targets, and never a percent.

#### Scenario: A target that is met no more

- **WHEN** an open milestone is read with its claim's target named as met, and then read again with no target named
- **THEN** the second read counts that target among those left

### Requirement: The start of a unit's try names its launch and its number

The rules SHALL take a `v1.WorkAttemptStarted` of a unit where they would start the unit, its `attempt` is one past the unit's tries that ended, and none of those names its `launch`. Its `branch` SHALL be the branch of the unit's bolt, and no bolt's branch for a unit with none. The unit is then started. They SHALL refuse any other, and the plan stays as it stood.

#### Scenario: A first and a second start

- **WHEN** the start of a queued unit's first try is judged, and then the same start again
- **THEN** the rules take the first, and refuse the second under the rule that a unit is not queued

#### Scenario: A start with the number of another try

- **WHEN** a unit came back once and is queued again, and a start with the attempt 1 is judged, and then one with the attempt 2 and a new launch
- **THEN** the rules refuse the first under the rule that a launch is not the last, and take the second

#### Scenario: A start from the branch of another bolt

- **WHEN** a unit was moved to another bolt, and a start that names the branch of its old bolt is judged
- **THEN** the rules refuse it under the rule that the work changed since

#### Scenario: A drop after the start

- **WHEN** a unit's start is taken, and then a member's removal of the unit is judged
- **THEN** the rules refuse the removal under the rule that a unit is not queued

### Requirement: The start of a bolt's try names its launch and its number

The rules SHALL take a `v1.WorkAttemptStarted` of a bolt where the bolt is open, has not started and did not come back, its `attempt` is one past the bolt's tries that ended, and none of those names its `launch`. Its `branch` SHALL be no bolt's branch. The bolt has then started, until its launch ends with nothing merged. They SHALL refuse any other, and the plan stays as it stood.

#### Scenario: A bolt's start

- **WHEN** a `v1.WorkAttemptStarted` of an open bolt with a queued unit is judged, and then the same start again
- **THEN** the rules take the first, which changes nothing of the bolt but that it has started, and refuse the second under the rule that a launch is not the last

#### Scenario: A bolt's start with the number of another try

- **WHEN** a bolt came back and a member tried it again, and a start with the attempt 1 is judged, and then one with the attempt 2 and a new launch
- **THEN** the rules refuse the first under the rule that a launch is not the last, and take the second

#### Scenario: A start of a bolt that waits for its answer

- **WHEN** a bolt came back, and a start of it is judged before a member's retry
- **THEN** the rules refuse it under the rule that a launch is not the last, and the bolt still waits for its answer

#### Scenario: A start of a bolt that is not open

- **WHEN** a start of a dropped bolt, and one of a closed bolt, is judged
- **THEN** the rules refuse each under the rule that a bolt is not open

#### Scenario: A bolt's start from a bolt's branch

- **WHEN** a start of a bolt that names the branch `bolt/another` is judged
- **THEN** the rules refuse it under the rule that the work changed since

### Requirement: A unit on a replaced rule waits for planning before its first start

A host SHALL be able to give a standing `newest`, for each version of a rule that a queued unit names `{ "claim", "in_force" }`: the version in force in its place, of the same rule or of one that superseded it, or null where none is. The rules SHALL refuse the start of a queued unit that names a `claim` with another version `in_force`, tried before or not, under `unit-waits-for-planning`, with the `next` that they give for an amendment. A null alone SHALL hold nothing back.

#### Scenario: A unit that never started

- **WHEN** the start of a queued unit that no try ended is judged, and `newest` gives a newer version in force for a rule that it names
- **THEN** the rules refuse it under `unit-waits-for-planning`, with `rollway ask <repository> <rule>` as `next`, and the unit has no turn

#### Scenario: Planning has answered

- **WHEN** the plan puts that unit on the version in force, and `newest` gives that version for itself
- **THEN** the rules take the start, and the unit has its turn

#### Scenario: A rule of another name

- **WHEN** `newest` gives, for a rule that the unit names, a version of the rule that superseded it
- **THEN** the start is refused, and `next` names the rule in force

#### Scenario: A rule that nothing replaced and that is no longer in force

- **WHEN** `newest` gives null for the one rule that a unit names, and does not give it as deprecated
- **THEN** the rules take the start

### Requirement: No unit starts on a rule that a person took out of force

An entry of `newest` with null SHALL give `"deprecated": true` where a person took the rule, or the last one that superseded it, out of force with nothing in its place. The rules SHALL refuse the start of a queued unit that names such a `claim`, under `unit-waits-for-planning`, with the `rollway drop --unit` of the unit as `next`, in words that say so.

#### Scenario: A rule that a person took out of force

- **WHEN** `newest` gives null for a rule that a queued unit names, with `"deprecated": true`
- **THEN** the start is refused under `unit-waits-for-planning`, with `rollway drop --unit <name>` as `next`, and the words name the rule as taken out of force

### Requirement: No start rests on a version that nothing told of

Where a standing has `newest`, and it gives nothing for a version that a queued unit names, the rules SHALL refuse the unit's start under `rule-not-known`, in words that name each such version. Any other refusal of the start SHALL come first. A unit that names no rule SHALL start.

#### Scenario: A version that the list lacks

- **WHEN** `newest` is an empty list, and the start of a queued unit with one rule is judged, and that of one with none
- **THEN** the first is refused under `rule-not-known` with the rule's version in its words, and the second is taken

#### Scenario: A unit that waits for another too

- **WHEN** `newest` is an empty list, and the unit waits for one that has not merged
- **THEN** the start is refused under the rule that a wait has not merged

### Requirement: A standing without the versions in force is judged as before

Where a standing has no `newest`, the rules SHALL take and refuse each start as they do with no such list. No act SHALL put `newest` into a standing or change it. So a start that a store's log holds stays taken, whatever version came into force since.

#### Scenario: A start in the log of a rule that changed since

- **WHEN** a store's log holds the start of a unit, a newer version of its rule is accepted later, and the tables are built again from the log
- **THEN** the unit is started

#### Scenario: Each act over a standing with the list

- **WHEN** the property runs each generated act over a standing with `newest`
- **THEN** the standing after it has the same `newest`, and each unit that has its turn names no replaced version and none that the list lacks

# milestone-commands Specification

## Purpose
What the terminal shows of a drive's milestones: their order, what is known of each target and why, and what a program reads of them as JSON.

## Requirements

### Requirement: rollway milestones lists the drive's milestones

`rollway milestones` SHALL give each open milestone in the drive's order, and then each reached one in that order with the day on which it was reached. Each SHALL have its name, its one sentence, how many of its targets are met, and its targets in their order. A dropped milestone SHALL be left out (`a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once@800fce569cd8`).

#### Scenario: Two milestones, one reached

- **WHEN** the first milestone of a drive was reached, the second is open with three targets, a third was dropped, and `rollway milestones` is run
- **THEN** the second stands first with its sentence and its three targets, the first stands after it with the day on which it was reached, and the third is not there

### Requirement: Each target says what is known of it

Each target SHALL read as `met`, `left`, `no work planned` or `not known`, with why, and a target of a claim SHALL name the claim and its place. The state SHALL be worked out at each read, and the command SHALL write nothing (`a-milestones-state-is-worked-out-and-only-its-reaching-is-stored@ae97321c65a9`). Each target of a reached milestone SHALL read as `met`.

#### Scenario: A state that changes with the plan

- **WHEN** `rollway milestones` is run, the one unit of a target's claim then merges and its bolt lands, and the command is run again
- **THEN** the first says that 0 of 1 units landed, the second does not, and the store holds no event of either read

#### Scenario: A reached milestone whose place moved back

- **WHEN** a milestone was reached, and timber then says that the channel of its target is at an older version
- **THEN** the target reads as `met`

### Requirement: The work of a target is found through its claim

A unit SHALL count for a target where it is on the target's claim at the target's version, by the plan or by an amendment that stands, and was not dropped. Where none counts, no proposal with a unit for the claim waits, and no amendment is unjudged, the target SHALL read as `no work planned`. It SHALL then give each reason of planning why a repository needs no work for that version, and how many units are on another version alone.

#### Scenario: A claim with no unit

- **WHEN** no unit of the plan or of a waiting proposal names the claim of a target
- **THEN** the target reads as `no work planned`, and timber is not asked

#### Scenario: Work on another version

- **WHEN** the one unit that names the claim names an older version than the target
- **THEN** the target reads as `no work planned` and says that 1 unit is for another version

#### Scenario: Planning said that no work is needed

- **WHEN** no unit names the claim, and an approved proposal says why `acme/globe` needs no work for it at the target's version
- **THEN** the target reads as `no work planned`, is not met, and gives `acme/globe` with that reason

### Requirement: A unit that planning amended or kept counts at the newer version

An amendment that stands SHALL have its unit count at each version that it puts the unit on, a keep as much as a change, and the unit SHALL go on counting at its plan's version. For work that merged, an amendment stands where the unit's place took it. For a unit at work or back from a try, it stands where the judge of the amendments does not refuse it (`a-milestones-state-is-worked-out-and-only-its-reaching-is-stored@ae97321c65a9`).

#### Scenario: A unit at work that was amended

- **WHEN** the plan has the one unit of a claim on the older version, the unit works, and planning amended it to the target's version
- **THEN** the target reads as `left`, says that 0 of 1 units landed, and its `units` hold the unit

#### Scenario: A kept unit that landed

- **WHEN** planning kept that unit at the target's version with its words as they were, its place took the amendment, and the unit landed
- **THEN** the unit counts as landed, and the target does not read as `no work planned`

#### Scenario: An amendment that was refused

- **WHEN** the amendment of that unit names a planning run that the drive does not have
- **THEN** the target reads as `no work planned` and says that 1 unit is for another version

#### Scenario: Work that landed before its amendment

- **WHEN** the unit landed, and its place never took the amendment
- **THEN** the target reads as `no work planned` and says that 1 unit is for another version

### Requirement: An amendment that nobody can judge is said

Where nobody can tell whether an amendment stands that would have a unit count, the target SHALL name the unit with why, and SHALL read as `not known` unless it is `left` by a waiting proposal or by a unit that counts. On a drive with the cloud each amendment SHALL be such a one. Where no amendment would have a unit count for a target that is looked at, nothing SHALL be asked about amendments.

#### Scenario: An amended unit on a drive with the cloud

- **WHEN** the one unit of a claim was amended to the target's version on a drive with the cloud
- **THEN** the target reads as `not known`, names the unit, and says that the cloud judges its amendment, and no program was asked

#### Scenario: A place that does not read

- **WHEN** the one unit of a claim landed with an amendment to the target's version, and flume gives no answer about its place
- **THEN** the target reads as `not known`, names the unit, and gives the reason, and the command exits 0

#### Scenario: An amendment to another claim

- **WHEN** a unit of the plan was amended to a claim that no target names
- **THEN** flume and Boom are asked nothing about it

### Requirement: A target names each unit that a member dropped

A target of a claim SHALL name each unit for its claim, at any version, that a member dropped, by itself or with its bolt, in whatever state the target is, and its JSON SHALL hold each as `dropped`. Such a unit SHALL NOT count (`a-milestones-state-is-worked-out-and-only-its-reaching-is-stored@ae97321c65a9`, `a-target-with-no-work-asks-for-it-once@f0ac15ba6be9`).

#### Scenario: The one unit was dropped

- **WHEN** a member dropped the one unit `the-code-mail` of a target's claim
- **THEN** the target reads as `no work planned`, says that a member dropped `the-code-mail`, and does not say that no unit names it

#### Scenario: A dropped unit beside one that landed

- **WHEN** one of a target's two units landed in a version that the place holds, and a member dropped the other
- **THEN** the target reads as `met`, its `units` hold the first alone, and its text and its `dropped` name the second

### Requirement: A target says what is left of its work

A target SHALL read as `left` while a waiting proposal holds a unit for its claim, and say that a proposal waits for its answer, or while one of its units has not landed, and say how many of them landed. A unit SHALL count as landed once it merged and its bolt landed, or once it merged where it has no bolt.

#### Scenario: A unit merged into an open bolt

- **WHEN** one of a target's two units landed, and the other merged into a bolt that is still open
- **THEN** the target reads as `left` and says that 1 of 2 units landed

#### Scenario: A proposal that waits

- **WHEN** each unit of a target landed, and a waiting proposal adds one more that names the claim
- **THEN** the target reads as `left` and says that a proposal waits for its answer

### Requirement: A target is not met while planning has not answered

Where each unit of a target landed, the target SHALL read as `not known` while a repository of the plan has neither a unit of the target nor a reason of planning that stands why it needs no work for the claim at that version, and Boom gives the claim as one that stands there, or a unit there names another version of it. It SHALL name each such repository. Where Boom gives no answer, it SHALL read as `not known` with Boom's words.

#### Scenario: A second repository with no answer

- **WHEN** the claim of a target stands for two repositories of the plan, the work of one landed, and the other has no unit and no reason for it
- **THEN** the target reads as `not known` and names the second repository

#### Scenario: A reason for the second repository

- **WHEN** an approved proposal says why the second repository needs no work for the claim, and the place holds the work of the first
- **THEN** the target reads as `met`

### Requirement: A target is met once its place holds all of its work

On a drive with no cloud, once each unit of a target landed and planning has answered, Rollway SHALL ask timber on this computer which version the channel is at, or the installation runs. The target SHALL read as `met`, with that version, where the commit that the version's tag names holds each landing. In every other case it SHALL read as `not known` with why, and never as not met.

#### Scenario: A channel that holds the work

- **WHEN** timber says that `stable` is at a version whose tag holds the landings of both units
- **THEN** the target reads as `met` and names the version

#### Scenario: A version whose commit lacks a landing

- **WHEN** the tag of the version that `stable` is at does not hold one of the landings
- **THEN** the target reads as `not known`, names the version, and says that timber does not say whether it holds the work through what it pins

#### Scenario: Work of another repository

- **WHEN** a unit of the target landed in another repository than the one that declares the channel
- **THEN** the target reads as `not known` and names that repository

### Requirement: A place that nobody can tell leaves the command its answer

Where timber's process does not answer on its socket within 10 seconds, refuses, or knows nothing of the place, or the clone lacks the version's tag, the target SHALL read as `not known` with that reason. The command SHALL give every other target and exit 0. It SHALL start no process of timber's, and SHALL ask once for each repository at most.

#### Scenario: No timber on the computer

- **WHEN** nothing listens on timber's socket, the work of two targets of one repository landed, and `rollway milestones` is run
- **THEN** each of the two says that timber's process gave no answer, timber was asked once, no program `timber` was started, and the command exits 0

#### Scenario: A channel that timber has no record of

- **WHEN** timber answers for the repository and names no head of the channel
- **THEN** the target says that timber on this computer knows of no version there

### Requirement: On a drive with the cloud no place is asked for

On a drive with the cloud, `rollway milestones` and `rollway status` SHALL ask timber nothing. A target whose work landed and for which planning has answered SHALL read as `not known`, and say that the cloud knows where the work runs.

#### Scenario: A synced drive

- **WHEN** each unit of a target landed on a drive with the cloud, and `rollway milestones` is run
- **THEN** the target reads as `not known` and names the cloud, and timber was not asked

### Requirement: A target in words says who ends it

A target in words SHALL give its sentence and the member that it names. Until that member ended it, it SHALL read as `left` and say that it ends by that member's word. Once they did, it SHALL read as `met` and say who ended it and on which day (`a-target-in-words-ends-by-the-word-of-the-member-it-names@896111c2d6d0`).

#### Scenario: Before and after the word

- **WHEN** a target in words names `member-7f3a`, and the list is given before and after that member ends it
- **THEN** the first says `left` and that it ends by the word of `member-7f3a`, and the second says `met` and that `member-7f3a` ended it, with the day

### Requirement: An open milestone with nothing left says so

An open milestone whose targets are all met SHALL stay among the open ones, and say that each target is met and that nobody has written it as reached yet.

#### Scenario: Each target met

- **WHEN** the two targets of an open milestone are met
- **THEN** it stands among the open ones, and says that it is not yet written as reached

### Requirement: A drive with no milestone says how to make one

Where a drive has no milestone that is not dropped, `rollway milestones` SHALL say so in one line with `rollway milestone make <file>`, which names the drive where `--drive` gave it. With `--json` it SHALL give an empty list.

#### Scenario: A drive with none

- **WHEN** `rollway milestones` and `rollway milestones --json` are run on a drive with no milestone
- **THEN** the first prints one line that holds `rollway milestone make <file>`, the second gives `milestones` as an empty list, and both exit 0

### Requirement: The JSON gives each milestone and each target as data

With `--json` the command SHALL give `milestones`, in the order of the text, each with `milestone`, `name`, `says`, `state`, `left`, `not_known`, `reached_at` and `targets`. `left` SHALL count each target that is not met, and `not_known` those of them that are not known. Each target SHALL have `target` as the store holds it, `state`, `met`, `why`, `units`, `dropped`, `not_judged` and `ended_at`. Each time SHALL be RFC 3339 in UTC or null.

#### Scenario: One met, one left and one not known

- **WHEN** an open milestone has a target of each kind, and `rollway milestones --json` is run
- **THEN** its `left` is 2 and its `not_known` is 1, its `reached_at` is null, and the `state` of its targets are `met`, `left` and `not-known`

### Requirement: The list gives the acts on milestones that were passed over

Where the store passed over an act on the milestones, `rollway milestones` SHALL give it after the milestones, with who took it, on which host, its rule and its words, and the JSON SHALL hold each as `passed_over` (`each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows@1a346a0e0ed1`).

#### Scenario: Two changes at once

- **WHEN** the store passed over a change of the milestones, since they had changed, and an act on a bolt, and `rollway milestones` is run
- **THEN** the change stands after the milestones with its rule and its words, and the act on the bolt is not there

### Requirement: The list of milestones has the one look

The text SHALL be in the look that weir gives every tool, with the mark of what is done for a target that is met and of what comes next for any other. It SHALL hold no id of a milestone, a target or a unit, and no version of a claim.

#### Scenario: Four snapshots

- **WHEN** made-up milestones with a target of each state are printed with color and plain, at 80 and at 120 columns
- **THEN** each is, letter for letter, its snapshot, the two at 120 laid out for 96 columns, and the plain ones hold no code and no mark

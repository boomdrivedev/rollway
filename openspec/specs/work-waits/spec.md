# work-waits Specification

## Purpose
What each unit and each bolt that does not run waits for, and since when, as `rollway status`, `rollway plan` and `rollway show` say it: which waits are long, what made a bolt wait for an approval, and when a state is not known.

## Requirements

### Requirement: Work that has waited for over ten minutes is listed, the longest first

`rollway plan` SHALL list, after what waits for the person, each unit and each open bolt that has waited for more than ten minutes, under `Waits for over ten minutes`, with its title, since when and what it waits for. `rollway status` SHALL list the same by name after what came back, each line with the first word `waited`. The longest wait SHALL stand first. Where none is that long, neither SHALL say anything of it (`each-wait-names-whom-or-what-it-waits-on@0976537a1238`).

#### Scenario: Two long waits

- **WHEN** one unit has waited for a seat for 20 minutes and another for an answer for 3 hours, and `rollway plan` and `rollway status` are run
- **THEN** each lists both, the one that waits for an answer first, each with since when and for what

#### Scenario: At ten minutes

- **WHEN** one unit has waited for exactly ten minutes and another for one second more
- **THEN** the second is listed and the first is not

#### Scenario: Nothing waits long

- **WHEN** the one wait of a plan began 2 minutes ago
- **THEN** neither command lists a long wait, and `long_waits` is empty

#### Scenario: Two widths, with color and without

- **WHEN** a made-up plan with a long wait of each kind is printed at 80 and at 120 columns, with color and plain
- **THEN** each is its snapshot, and no line is wider than the width

### Requirement: The JSON gives each long wait

The JSON of `rollway plan` and of `rollway status` SHALL hold `long_waits`, the same waits in the same order. Each SHALL have `work` as `unit` or `bolt`, its `id`, `repository`, `name` and `title`, `waits_on` and `since_at`. `waits_on` SHALL have a `kind`: `person`, `agent`, `work`, `merge-queue`, `room`, `hold`, `planning`, `boom`, `join` or `run`, with the fields of that kind.

#### Scenario: A long wait as JSON

- **WHEN** a unit has waited for a seat for 20 minutes, second in a line of 3, and `rollway --json status` is run
- **THEN** `long_waits` holds it with its `name`, `since_at` in RFC 3339 and UTC, and `waits_on` with `kind` as `room`, `place_in_line` as 2 and `in_line` as 3

#### Scenario: The same from both commands

- **WHEN** `rollway --json plan` and `rollway --json status` are run at one moment on one plan
- **THEN** their `long_waits` are equal

### Requirement: The JSON of a unit gives its wait, long or not

The JSON of each queued or started unit in `rollway plan`, `rollway status` and `rollway show` SHALL have `wait`, with `waits_on` and `since_at`, or null where it waits for nothing or its state is not known, and `not_known`, why its state is not known, or null. In `rollway plan` a bolt whose units have ended SHALL have both too.

#### Scenario: A wait of two minutes

- **WHEN** a unit has waited for a seat for 2 minutes, and `rollway --json plan` is run
- **THEN** its `wait` gives the seat and since when, its `not_known` is null, and `long_waits` is empty

#### Scenario: A unit at work

- **WHEN** the agent of a started unit works
- **THEN** its `wait` and its `not_known` are null

### Requirement: A unit that waits for a seat never reads as at work

A started unit whose agent Flume has queued for room SHALL say `waits for a free seat` with its place in Flume's line, as `2 of 3 in line`, in `rollway plan`, `rollway status` and `rollway show`, also where it stands beside the unit that is shown. It SHALL have the mark of what comes next, and no count SHALL give it as at work. Its wait SHALL be since the moment that Flume gives. So SHALL a fix of a bolt that waits for a seat.

#### Scenario: A queued unit beside one at work

- **WHEN** Flume has one started unit at work and another queued for a seat, and `rollway plan` and `rollway status` are run
- **THEN** the first reads `at work` in the plan and `runs` in the status, and the second says in both that it waits for a free seat, 1 of 1 in line

#### Scenario: Shown beside another unit

- **WHEN** `rollway show` is given a unit of a bolt whose other started unit waits for a seat
- **THEN** the other unit has the mark of what comes next, and not that of work

#### Scenario: A fix that waits for a seat

- **WHEN** the merge queue sent a bolt back, and the fix of it waits for a seat
- **THEN** the bolt's line says that its fix waits for a free seat, and not that an agent mends it

#### Scenario: Room that is no seat

- **WHEN** Flume queues a unit for a reason whose word Rollway does not know
- **THEN** the unit says that it waits for room, and `waits_on` gives Flume's word as `room`

### Requirement: Work in the merge queue says that it waits there

A unit or a bolt whose submission the merge queue holds and does not test yet SHALL say `waits for the merge queue`, since it was submitted, as sluice gives it. One under test SHALL wait for nothing.

#### Scenario: Submitted, then under test

- **WHEN** a unit's submission has stood in the merge queue untested for 15 minutes, and `rollway plan` is run, and again once it is under test
- **THEN** the first lists it as waiting for the merge queue since it was submitted, and the second reads `checks run` and lists nothing of it

### Requirement: A queued unit has waited since it came to stand queued

A queued unit's wait SHALL be since the later of the yes that put it in the plan and its last retry, whatever it waited for before. What it waits for SHALL be what holds it now: its bolt that came back, each unit whose work it needs by name, planning, Boom, the drive's join to a cloud, or else a run that starts it. One whose bolt landed without it SHALL wait for the person's move, since no run starts it.

#### Scenario: A unit that waits for another

- **WHEN** a unit approved 2 hours ago waits for the unit `tidy`, which has not merged
- **THEN** it is listed as waiting for `tidy`, since the time of the yes

#### Scenario: A unit tried again

- **WHEN** a unit approved 2 hours ago came back, was tried again 5 minutes ago and is queued
- **THEN** its `since_at` is the time of the retry, and it is not listed

#### Scenario: A turn that nothing takes

- **WHEN** a unit approved 2 hours ago waits for nothing else, and no run has started it
- **THEN** it is listed as waiting for a run

#### Scenario: A bolt that landed without its unit

- **WHEN** a queued unit's bolt landed without it, and the unit was approved 2 hours ago
- **THEN** it is listed as waiting for the person's move, with `rollway show` and its name as the command

### Requirement: A wait for a person or an agent says for what

A wait for a person or for an agent's role SHALL say whether it is for an answer or for a move, as `waits for your answer`, `waits for an answer from design` or `waits for your move`. An agent's question SHALL be for an answer. A stage or a merge to be tried again, and a unit or a bolt that came back, SHALL be for a move. The JSON SHALL give it as `for`, with the command that answers a person's as `command`. Each SHALL be since the time that Flume or the plan gives.

#### Scenario: A question to the person and one to a role

- **WHEN** one agent asked the person a question an hour ago, and another asked the role `design` one 2 hours ago
- **THEN** the second stands first as `waits for an answer from design`, and then the first as `waits for your answer`

#### Scenario: A unit that came back

- **WHEN** a unit's launch ended without its work 3 hours ago, and nobody answered
- **THEN** it is listed as waiting for a move since that end, with `for` as `move`

### Requirement: A bolt that waits for an approval names what made it wait

Where a bolt whose units have ended waits for an approval, `rollway plan` and `rollway status` SHALL say what made it wait and since when: the member who set it to manual, or the policy of the branch that it lands on. One that an agent's place set SHALL say that an agent did. The JSON SHALL give this as `made_by` in `waits_on`, with `source` and, where somebody set it, `set_at` (`a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed@0a22210d8e8a`).

#### Scenario: Set by a member

- **WHEN** `member-7f3a` set a bolt to manual at 2:10 PM, and its last unit merged at 3:51 PM
- **THEN** the bolt says that it needs approval, that `member-7f3a` set it to wait at 2:10 PM, and that it has waited since 3:51 PM, and `made_by` has the `source` `member`

#### Scenario: Set by an agent's place

- **WHEN** the store holds the setting of a bolt by a place's id, and its units have ended
- **THEN** the bolt says that an agent set it to wait, and `made_by` has the `source` `agent` and the `place`

### Requirement: A bolt that its branch's policy holds says so

Where no act set a bolt to manual and sluice gives its submission as awaiting an approval of its head, the bolt SHALL say that it needs approval by the policy of the branch, which it names, since Rollway asked for the merge. So SHALL a unit, since it was submitted. `made_by` SHALL have the `source` `branch`, the `branch` and its `approvers`. The plan SHALL give `rollway show` of the bolt's first unit as its command.

#### Scenario: A manual branch

- **WHEN** a bolt with no policy of its own was submitted to `main` an hour ago, and sluice lists its submission as awaiting approval by `@release`
- **THEN** the bolt says that it needs approval by the policy of `main`, and is listed as waiting since the ask for its merge

#### Scenario: An auto branch

- **WHEN** the same bolt's submission waits in the queue and sluice lists no approval that it awaits
- **THEN** the bolt says that it waits for the merge queue

### Requirement: A bolt's wait counts from the latest act that it follows

A bolt that a member or an agent set to wait SHALL have waited since the latest of that setting, the end of its last unit and its last approval. One whose merge nobody has asked for yet SHALL wait for a run since the end of its last unit.

#### Scenario: Set to wait after its units ended

- **WHEN** a bolt's last unit merged at 1:00 PM, and a member set the bolt to manual at 2:10 PM
- **THEN** it has waited since 2:10 PM

#### Scenario: A merge that no run asks for

- **WHEN** an auto bolt's last unit merged 30 minutes ago, and no run has asked for its merge
- **THEN** it is listed as waiting for a run, since that merge

### Requirement: A state that Flume does not give reads as not known

On a drive with no cloud, where Flume gives no answer about a started unit or an ended bolt's merge, or refuses one, and no run recorded a wait of it, it SHALL read `not known` in `rollway plan`, `rollway status` and `rollway show`, with no mark of work, and be counted as `not known`. The JSON SHALL give why as `not_known`. The command SHALL still give the rest of the plan and exit 0.

#### Scenario: Flume does not run

- **WHEN** Flume does not run, a plan has one started and one queued unit, and `rollway status` and `rollway plan` are run
- **THEN** both exit 0, give the started unit as not known and the queued one with what it waits for, and the JSON gives Flume's words as `not_known`

#### Scenario: A last known wait

- **WHEN** Flume gives no answer in time, and a run recorded that the unit's agent asks the person
- **THEN** the unit reads as asking, with since when that is known, and not as `not known`

### Requirement: A wait whose beginning nobody gives says so

Where neither the store, Flume nor sluice gives since when work has waited, its line SHALL say what it waits for and no time, `since_at` SHALL be null, and `since_unread` SHALL give the reason. It SHALL not stand among the long waits (`a-figure-a-tool-cannot-measure-is-absent-with-its-reason@dcc7ca47e4d6`).

#### Scenario: A merge queue that does not answer

- **WHEN** Flume says that a unit is in the merge queue untested, and sluice gives no answer
- **THEN** the unit says that it waits for the merge queue, its `since_at` is null with sluice's words as `since_unread`, and `long_waits` does not hold it

### Requirement: On a drive with the cloud only the store's waits are given

On a drive with the cloud, `rollway plan` and `rollway status` SHALL ask neither Flume nor sluice for a wait. They SHALL give the waits that the store holds alone: those of queued units, of work that came back and of bolts that a setting holds for an approval. A started unit SHALL stand as it did, with `wait` and `not_known` null.

#### Scenario: A drive that an account attaches

- **WHEN** a drive with the cloud has a started unit and a unit queued for an hour behind it, and `rollway --json status` is run
- **THEN** Flume and sluice are not asked, and `long_waits` holds the queued unit alone

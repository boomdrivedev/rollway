# Spec Delta

## ADDED Requirements

### Requirement: The plan and the status say that a drive is joining a cloud

While a drive joins a cloud, `rollway status` SHALL say as its first line, and `rollway plan` below its first, `This drive is joining a cloud since <time>. What has started goes on, and nothing new starts here.`, with the day where it is not today. Where it is not known whether the drive is joining, they SHALL say that nothing new starts, and why. They SHALL count it as nothing that waits for the person, and give no command for it.

#### Scenario: A drive that joins

- **WHEN** a drive began to join a cloud today, and another yesterday, and `rollway status` and `rollway plan` are run on each
- **THEN** each says so once, with the time for the first, and with the time and the day for the second

#### Scenario: No join

- **WHEN** new work may start in the drive
- **THEN** neither says anything of a join

### Requirement: A unit that waits for a join says so wherever the plan is shown

A queued unit that would have its turn but for its drive's join to a cloud SHALL say `waits for this drive to join a cloud`. `rollway plan`, `rollway status`, `rollway show`, `rollway retry`, `rollway run` and a follow SHALL each say so. A unit that waits for something else as well SHALL say that instead. No command SHALL count such a unit among what waits for a run.

#### Scenario: Three queued units

- **WHEN** a drive is joining a cloud, and of three queued units one waits for nothing else, one waits for the first, and one waits for planning
- **THEN** the first says that it waits for the join, the second `after` with the first's title, and the third that it waits for planning, and no line says that a run would start one

#### Scenario: A unit tried again

- **WHEN** a member runs `rollway retry` on a unit that came back, on a drive that is joining a cloud
- **THEN** the retry is written, and its answer says that the unit waits for this drive to join a cloud

### Requirement: The JSON says whether new work may start

The JSON of `rollway plan` and `rollway status` SHALL hold `new_work`, an object with `starts`, true or false, `joining_since_at`, the time in RFC 3339 in UTC or null, and `why`, why it is not known or null. On a drive with the cloud it SHALL be null. The JSON of a unit in `rollway plan`, in `rollway show` and among the queued ones of `rollway status` SHALL give `waits_for_join`, true or false.

#### Scenario: Each answer

- **WHEN** `rollway --json plan` and `rollway --json status` run on a drive where new work may start, on one that is joining a cloud, on one where it is not known, and on one with the cloud
- **THEN** `new_work` has `starts` true, then false with the time, then false with why, and is null for the last

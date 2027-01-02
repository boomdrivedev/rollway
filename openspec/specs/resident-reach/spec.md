# resident-reach Specification

## Purpose
What a command of Rollway does with the resident `rollway host` that answers it, or where none answers: when it has an older one end, when it starts one and by what, when it waits for the service's next one, when it goes on by itself, and what it then tells the person.

## Requirements

### Requirement: A newer command has an older resident end

A command that finds a resident of an older version SHALL ask it to give way before it reads or writes, one time, a read too. It SHALL then go on with the next resident. A command that is not newer, or that is older than the newest that has run as the resident, SHALL use the resident as it is and ask it nothing that ends it. Versions SHALL order by SemVer, a prerelease below its release.

#### Scenario: An update

- **WHEN** a resident of 0.8.0 that a command started answers, and `rollway plan` of 0.9.0 is run
- **THEN** the resident of 0.8.0 ends, one of 0.9.0 is started, and the plan is read through it

#### Scenario: An older command

- **WHEN** a resident of 0.9.0 answers, and commands of 0.8.0 and of no version read and write
- **THEN** each has its answer, and the resident runs on by the same process ID

#### Scenario: A resident that refuses

- **WHEN** the resident refuses the ask, or knows no such ask
- **THEN** the command asks no second time, and reads and writes as beside a resident of another build

### Requirement: A process that Rollway starts by itself has no resident end

A run that the resident started, and the process that gives a head to Timber, SHALL use a resident as it is, SHALL start none, and SHALL say nothing of it. Else the resident's own run would have its owner end, and end with it before the next one is there.

#### Scenario: The program was replaced under the resident

- **WHEN** an installer writes 0.9.0 in the place of the program of a resident of 0.8.0, which then starts a run
- **THEN** the run reads and writes through that resident, and asks it nothing that ends it

### Requirement: A command waits for the service's next resident

Where the resident that a command had end is one that a service keeps, the command SHALL start none, and SHALL wait for the next one for up to 30 seconds from its ask. After 2 seconds it SHALL say in a line what it waits for. Where none answers in time, it SHALL say that the service started none and to look at the service, and go on by itself.

#### Scenario: The service starts the next one

- **WHEN** a command of 0.9.0 has the service's resident of 0.8.0 end, and one of 0.9.0 answers 4 seconds later
- **THEN** the command goes on through that one, and started none

#### Scenario: The service starts none

- **WHEN** no resident answers within the 30 seconds
- **THEN** the command says so, opens the store by itself, and has its answer

### Requirement: A service that starts the older version again is named

Where the service's next resident is older than the command too, the command SHALL use it, and SHALL say both versions and to update the service. For an hour after that, no command of that version SHALL ask a resident of that older version to end, and each SHALL say the same line, so that the plan's runs are not ended at each command.

#### Scenario: A service that was not updated

- **WHEN** a command of 0.9.0 has the service's resident of 0.8.0 end, the next one is of 0.8.0 again, and ten more commands of 0.9.0 are run
- **THEN** the resident was asked once, and each command says that the service still starts 0.8.0, which is older than 0.9.0, and to update the service

#### Scenario: After the hour

- **WHEN** a command of 0.9.0 finds a resident of 0.8.0 more than an hour after that
- **THEN** it asks it to give way

### Requirement: The first command that changes something starts the resident

Where no resident answers and no service keeps one, a command that can change something SHALL start one before its first read of the store, and go on through it once it answers. `proposals`, `show`, `plan`, `status` and `run --follow` only read, and SHALL start none, except in place of one that they had end. Two commands at once SHALL start one. Where it does not answer within 5 seconds, the command SHALL say so and go on by itself.

#### Scenario: The first yes on a bare install

- **WHEN** no service starts the resident, none runs, and a member approves a proposal
- **THEN** one resident runs after it, the yes is written, and Flume holds one launch of its unit

#### Scenario: A read on a bare install

- **WHEN** none runs, and each of the five commands that only read is run
- **THEN** none is started, and each has its answer from the store that it opened by itself

#### Scenario: Two commands at once

- **WHEN** two commands that change something start at the same moment and none runs
- **THEN** one resident runs, and both have their answers

#### Scenario: A resident that does not come up

- **WHEN** the resident that a command started ends at its start
- **THEN** the command says so with the path of its log, and its act is written

### Requirement: A command starts no resident where a service keeps it

Where the last resident of the computer was one that a service kept, a command that did not have it end SHALL start none and wait for none. It SHALL say, a read too, that the service starts the resident and that none answers now, give `rollway host` as the command that starts one by hand, and go on by itself. After a resident without `--managed` ran, commands SHALL start one again.

#### Scenario: The service is stopped

- **WHEN** the service's resident got SIGTERM and none follows, and a member approves a proposal
- **THEN** no resident is started, the answer's yes is written, and the command says that none answers

#### Scenario: The service is gone for good

- **WHEN** a person then runs `rollway host` by hand, it ends, and a command changes something
- **THEN** that command starts a resident

#### Scenario: A read while the service is stopped

- **WHEN** the service's resident got SIGTERM and none follows, and `rollway plan` is run
- **THEN** no resident is started, the plan is shown, and the command says at once that the service starts the resident and that none answers now

### Requirement: A read that no resident answers says that none runs

Where no resident answers a command that only reads, and it had none end, it SHALL say so before its answer, with no wait, and go on by itself. Where no service keeps the resident and a command of its version may start one, its words SHALL be that no `rollway host` runs and that the next command that changes something starts one.

#### Scenario: Each read on a bare install

- **WHEN** no service starts the resident, none runs, and `rollway proposals`, `show`, `plan` and `status` are run
- **THEN** each says once on standard error `No rollway host runs. The next command that changes something starts one.`, starts none, and gives its answer

#### Scenario: A read after the resident was idle

- **WHEN** a resident that a command started has ended for being idle, no approved work waits, and `rollway status` is run twice
- **THEN** each says that no `rollway host` runs, until a command that changes something has started one

#### Scenario: A program that reads the plan

- **WHEN** `rollway --json plan` is run on a drive with no cloud while no resident runs
- **THEN** its standard error is empty, and `run.resident` is null in its answer

### Requirement: An older command starts no resident

A command that is older than the newest version that has run as the resident, or that gives no version where one has run, SHALL start none. Where none answers and no service keeps one, it SHALL say, a read too, that none runs and why it starts none, with the newer version and the file whose removal lets it, and go on by itself.

#### Scenario: An older command with none running

- **WHEN** 0.9.0 has run as the resident, none runs, and a member approves a proposal with 0.8.0
- **THEN** none is started, the command names 0.9.0, and the yes is written

#### Scenario: An older read with none running

- **WHEN** 0.9.0 has run as the resident, none runs, and `rollway plan` of 0.8.0 is run
- **THEN** it says that none runs and that 0.8.0 starts none, as it is older than 0.9.0, and the plan is shown

### Requirement: The service manager starts the resident that a command wakes

A command SHALL have launchd or systemd start the resident, for that start alone: nothing SHALL start it at the next sign-in. The resident SHALL be no child of the command, and SHALL hold none of its variables. Its `PATH` SHALL be made of the user's own and the system's folders of programs, and of the folder of each program of the family that only the command's `PATH` finds. Its lines SHALL go to `host.log` in Rollway's state folder.

#### Scenario: A yes in an agent's session

- **WHEN** a command in a session with `FLUME_PLACE`, `ROLLWAY_DRIVE` and a `PATH` of its own starts a resident
- **THEN** what launchd or systemd is given holds the program, `host`, the made `PATH` and the log's path, and neither of the two variables

#### Scenario: A program that only the command finds

- **WHEN** `flume` is in none of the usual folders, and the command's `PATH` finds it
- **THEN** the resident's `PATH` ends with the folder that holds it

#### Scenario: A start after one that ended

- **WHEN** a resident that a command had launchd start has ended, and another command starts one of a newer version
- **THEN** launchd is told to forget the first and is given the second, while no resident holds the lock

### Requirement: A service manager that refuses leaves the command to itself

Where launchd or systemd refuses the start, as inside a sandbox, the command SHALL start no resident in any other way. It SHALL say that none runs, why, and that `rollway host` starts one, and go on by itself.

#### Scenario: Inside a sandbox

- **WHEN** a command that changes something runs where launchd refuses it
- **THEN** no resident is started, the act is written, and its words give the refusal and `rollway host`

### Requirement: A resident of another folder or with no service manager is the command's own

Where Rollway's folders are not those of the user's own home, as in a test or a scratch home, or where the system has no launchd and no systemd, the command SHALL start the resident itself, in a session of its own, with the variables that it has but those of its window. No service manager SHALL be asked.

#### Scenario: A scratch home

- **WHEN** a command with `HOME` or an `XDG_*_HOME` of another folder starts a resident
- **THEN** it asks neither launchd nor systemd, and the resident is in another session, with those folders as its own

### Requirement: What a command says of the resident is no part of its answer

Each line that a command says of the resident SHALL go to standard error, once for a command. With `--json` it SHALL say none. No such line SHALL change the command's exit code, and none SHALL hold a secret.

#### Scenario: A program that reads the answer

- **WHEN** `rollway --json approve` is run where each of these lines would be said
- **THEN** its standard output is the JSON of the answer, its standard error is empty, and it exits 0

### Requirement: An answer that brings work looks for the resident again after its write

After the write of a yes, a retry or a drop that leaves something due on a drive with no cloud, the command SHALL look whether a resident answers. One that holds its lock and answers nothing SHALL count as none. Where none answers, the command SHALL start one by the rules of its first look, ask none to end, and say no line of the resident a second time. No resident and no connection SHALL be waited on while the key waits.

#### Scenario: A resident that was idle while the key waited

- **WHEN** a command started the resident, the key waits for its touch for 15 minutes, the resident ends for being idle, and the yes is then signed
- **THEN** one resident is started after the write, and Flume holds one launch of the yes's unit

#### Scenario: A resident that is about to end

- **WHEN** the resident lets its socket go before the yes is written, and holds its lock for 2 seconds more
- **THEN** the command waits for that, one resident is started, and it starts the yes's unit

#### Scenario: A service manager that refuses

- **WHEN** launchd refuses the start before the first read and again after the write
- **THEN** the refusal is said once on standard error, and the answer says that nothing started and gives `Start it: rollway host`

#### Scenario: A service that is stopped

- **WHEN** the service's resident got SIGTERM while the key waited, and none follows
- **THEN** no resident is started, the yes stands, and the answer says that nothing started and gives `Start it: rollway host`

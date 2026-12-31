# Spec Delta

## ADDED Requirements

### Requirement: A command reads and writes through the resident

Where `rollway host` serves a drive's store, each command of Rollway's, a run that the resident started among them, SHALL read and write the store on the resident's socket, and SHALL open no store of the drive. Its answer, its refusals and its waits for the cloud SHALL be those that it gives where it opens the store by itself.

#### Scenario: Each answer with and without a resident

- **WHEN** `rollway plan`, `show`, `status` and `proposals`, an approval, a drop and a refused act are run on one plan, with a resident and without one
- **THEN** each gives the same answer both ways, and with a resident no command opens the store

#### Scenario: The resident's own run

- **WHEN** the resident starts a run, which records a unit's start and its landing
- **THEN** the run's events go through the resident, and it holds the store from its start to its end

### Requirement: One read gives the store at one moment

What a command reads through the resident SHALL be the store's log and tables as they stood at one event, whatever is written meanwhile.

#### Scenario: A write during a read

- **WHEN** an act is written while a command reads a plan of a thousand events
- **THEN** the command's answer holds the act in its log and in its tables, or in neither

### Requirement: An act is judged again where another write came first

A write through the resident SHALL be judged at the store's last event and SHALL commit only where that is still the last. Where another write came first, it SHALL read and judge again, up to 32 times, and then refuse, saying that others write the store.

#### Scenario: Two approvals at once

- **WHEN** two commands judge the same proposal as waiting, and one commits its answer first
- **THEN** the other judges again, is refused by the rule that an answered proposal takes no answer, and the store holds one answer

### Requirement: A commit with no answer is looked for and not repeated

Where the resident ends, or says that it does not know whether it holds a commit, before the command has its answer, the command SHALL read the store again. Where the store holds the events, the write SHALL stand. Otherwise the command SHALL fail, SHALL say that nobody knows yet whether it was written and how to see it, and SHALL NOT write it a second time.

#### Scenario: The resident is killed after a commit

- **WHEN** the resident takes a commit and is killed before it answers
- **THEN** the command reads the store by itself, finds its events, and answers as for any write

### Requirement: A command opens the store where the resident does not serve it

Where no resident answers, or it does not hold the drive's store, a command SHALL open the store by itself. While it waits for a store that another process holds, it SHALL ask the resident again at each try, and go on through it once it serves the store.

#### Scenario: No resident

- **WHEN** a command runs where nothing answers on the resident's socket
- **THEN** it opens the store, reads or writes it once, and shuts it

#### Scenario: A resident that starts meanwhile

- **WHEN** a command finds no resident, and one starts and takes the store before the command opens it
- **THEN** the command reads through the resident, and is not refused

### Requirement: The store counts by the ledger that the command read

Each read and each write through the resident SHALL count its members' acts by the drive's ledger as the command read it just now. Of a drive that counts by the computer's own ledger, the command SHALL hand Timber's answer to the resident, which SHALL check it from the first entry as a command does, and refuse one that does not go on from the last that Rollway took. Where the ledger changed, the tables SHALL be made again before the answer.

#### Scenario: A key that is revoked

- **WHEN** the owner revokes a key while the resident runs, and `rollway show` is run on a proposal that this key approved past the last head
- **THEN** its answer says that the approval does not count, with no new start of the resident

#### Scenario: A ledger that another program made

- **WHEN** a caller hands the resident a ledger that begins with another owner's entry
- **THEN** the resident counts no act by it, and the next command that gives Timber's own answer reads the plan as before

### Requirement: A command of another build borrows the store

A command whose build is not the resident's SHALL read none of its tables. It SHALL ask the resident to lend the store, which then shuts it, and SHALL open it by itself for its one read or act. The resident SHALL take the store back once the command's connection ends, or after 2 minutes. It SHALL go on running.

#### Scenario: A newer command beside an older resident

- **WHEN** `rollway plan` of another build is run while the resident holds the store
- **THEN** it answers from tables that its own build filled, and the resident then serves the store again from tables that its build filled

#### Scenario: A command that dies with the store

- **WHEN** a command that borrowed the store is killed
- **THEN** the resident serves the store again, and the log holds each event that it held

## MODIFIED Requirements

### Requirement: timber answers on its socket, else by its command

A command of Rollway's SHALL ask timber on the socket of its serving process, `timber/drive-store.sock` in the folder of the tools' state. Where no answer comes there within 5 seconds, or the process speaks a protocol older than 15, it SHALL ask timber's command, `timber ledger entries --json` for the ledger. The resident SHALL ask on that socket alone.

#### Scenario: No timber, or one that is too old

- **WHEN** no process answers on timber's socket, and timber is not on the computer's PATH, or does not know the command
- **THEN** the ledger does not read, the refusal says to install timber or to update it, and it does not say that there is no ledger

#### Scenario: A process of an older protocol

- **WHEN** timber's serving process speaks a protocol older than 15
- **THEN** Rollway asks timber's command, and takes its answer

### Requirement: A command holds the store only while it reads or writes it

Where no resident serves a drive's store, a command SHALL open it only to read it or to write one act, and SHALL shut it after. While another process holds the store, the command SHALL wait for it up to 30 seconds, then refuse, naming the store and that another process holds it.

#### Scenario: Two writes at once

- **WHEN** one write holds the drive's store, and a second write opens it
- **THEN** the second waits, writes its act once the first shuts the store, and the store holds both events

#### Scenario: A store held past the wait

- **WHEN** another process holds the store `rollway_local` for longer than 30 seconds
- **THEN** the write is refused, naming `rollway_local` and that another process holds it

# Spec Delta

## MODIFIED Requirements

### Requirement: A command that reads the drive says first where nothing runs its work

On a drive with no cloud, where approved work waits, no run is at work and no resident runs, `rollway proposals`, `rollway approve` and `rollway run --follow` SHALL say so first, and `rollway plan` first of what waits for the person. Each SHALL give since when, with the day where that is not today, how many units and bolts wait, and `rollway run --follow`, which itself SHALL say that it goes on. With `--json` none SHALL print it, and the plan and the proposals SHALL give it as `run`.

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

- **WHEN** no run is at work, and the store passed over the yes of the one unit that is proposed
- **THEN** the plan gives no such line, and `with_turn` is 0

#### Scenario: The resident runs

- **WHEN** a run died a moment ago with a unit in work, `rollway host` runs, and `rollway plan`, `rollway status`, `rollway proposals` and `rollway --json plan` are run
- **THEN** none says that nothing runs or gives `rollway run --follow` to start it, and the JSON's `run` gives an empty `next`

## ADDED Requirements

### Requirement: The plan says why the resident starts no run

While the resident runs and no run is at work, where a drive's runs end soon, `rollway plan` SHALL say after its counts since when, why, and when the next start is. Where a `host.toml` does not read, it SHALL say that nothing starts, and which file and why. The line SHALL give no command and SHALL not count among what waits for the person.

#### Scenario: Runs that die at their start

- **WHEN** each run since 3:51 PM died at once with the words `git is not there`, the next start is at 4:01 PM, and `rollway plan` is run
- **THEN** it says `Rollway's run ends at once since 3:51 PM: git is not there. The next try is at 4:01 PM.`

#### Scenario: A file that does not read

- **WHEN** an account's `host.toml` does not read, the resident runs, and `rollway plan` is run on the computer's own drive
- **THEN** it says that Rollway starts nothing until that file reads, with its path and why

### Requirement: The JSON of a run gives the resident

On a drive with no cloud, the `run` of `rollway --json plan`, `status` and `proposals` SHALL give `resident`: null where none runs, and else an object with `since_at`, `why` and `next_at`, each null where the drive's runs do not end soon. `next_at` SHALL be null too where a file that does not read holds the start back.

#### Scenario: With and without a resident

- **WHEN** `rollway --json plan` is run with no resident, with one whose runs go well, and with one whose runs die at their start
- **THEN** `resident` is null, then an object of three nulls, and then one with the two moments in RFC 3339 and the reason

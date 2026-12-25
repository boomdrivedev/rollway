# Spec Delta

## MODIFIED Requirements

### Requirement: A refusal writes nothing and exits 1

A command that is refused SHALL write no event, SHALL give why on standard error, or as the JSON `{"error": ...}` on standard output with `--json`, and SHALL exit 1. A refusal by Rollway's rules SHALL give the rule, its words and each change that it offers.

#### Scenario: A proposal that the rules refuse

- **WHEN** an agent proposes work for `boomdrivedev/rollway` with `--json`, while a proposal that covers `boomdrivedev/rollway` waits
- **THEN** it exits 1, standard output holds an `error` of kind `refused` with the rule `repository-waits` and a `message` that names the waiting proposal, and the store holds the events that it held before

## ADDED Requirements

### Requirement: With --json an error is one object named error

With `--json`, a command that gives no answer SHALL print one JSON object on standard output, whose `error` holds `kind`, a word in snake case, `message`, the reason for a person, and `next`, a list of commands, empty where none helps. It SHALL print nothing on standard error. An error of kind `refused` SHALL also hold `rule` and `offer`, the changes that the rules offer, and an error of another kind SHALL hold neither.

#### Scenario: A refusal of the rules

- **WHEN** the rules refuse a move under `wait-across-bolts` and offer one change, and the outcome is printed with `--json`
- **THEN** `error` holds the kind `refused`, the rules' words as `message`, `next`, the rule `wait-across-bolts` and the one change in `offer`

#### Scenario: An error that is not the rules'

- **WHEN** a command fails because the drive's store does not open, and the outcome is printed with `--json`
- **THEN** `error` holds the kind `failed`, the reason as `message` and an empty `next`, and no other member

### Requirement: The kind of an error says what went wrong

The `kind` of an error SHALL be `refused` where Rollway's rules refuse the act, `invalid_input` where something that the command was given does not read or is not of its form, `not_found` where nothing has the name or the id that it was given, `ambiguous` where several have it or a choice between several is missing, `conflict` where a planning run's answers clash, and `failed` for any other error.

#### Scenario: Something given that does not read

- **WHEN** a command is given, with `--json`, a draft that is not JSON, the drive `a/b`, a place of no id's form, an artifact that is no full commit id, or a brief that does not read
- **THEN** each error is of kind `invalid_input`

#### Scenario: A name that nothing has

- **WHEN** a command is given, with `--json`, an id of no proposal, a name of no bolt, or an owner of no part of the proposal
- **THEN** each error is of kind `not_found`

#### Scenario: A name that several have

- **WHEN** a command is given, with `--json`, a prefix of two proposals' ids, a name that open bolts of two repositories have, or no part of a proposal of two parts
- **THEN** each error is of kind `ambiguous`

#### Scenario: A program that does not answer

- **WHEN** `flume` refuses the first read of `rollway run`
- **THEN** the error is of kind `failed`, and its `message` holds flume's words

### Requirement: An error names the commands that help on its drive

An error that names a proposal, a bolt, a unit or a part that is not there, that several match, or whose state the rules refuse SHALL give in `next` the command that shows the proposals, the plan or the proposal's sheet. Where the command was given `--drive`, each command of Rollway's in `next` SHALL name that drive. Each entry SHALL be a whole command line with no placeholder. The text without `--json` SHALL NOT show `next`.

#### Scenario: No such proposal on a named drive

- **WHEN** `rollway --json --drive d1 show ffff` is run, and no proposal's id begins so
- **THEN** `next` is `rollway proposals --all --drive d1` alone

#### Scenario: No such bolt

- **WHEN** a bolt is named that the plan does not hold, with `--json` and no `--drive`
- **THEN** `next` is `rollway plan` alone

#### Scenario: A rule about a waiting proposal

- **WHEN** the rules refuse a proposal under `repository-waits`
- **THEN** `next` is `rollway proposals` alone, and the text without `--json` is the text that names the rule and its words, with no command after it

### Requirement: A command line that does not read prints its usage as text

A command line that Rollway does not understand SHALL print why and its usage as text on standard error, SHALL print nothing on standard output, and SHALL exit 2, with `--json` too.

#### Scenario: An option that Rollway does not have

- **WHEN** `rollway --json plan --no-such-option` is run
- **THEN** it exits 2, standard error holds the usage as text, and standard output is empty

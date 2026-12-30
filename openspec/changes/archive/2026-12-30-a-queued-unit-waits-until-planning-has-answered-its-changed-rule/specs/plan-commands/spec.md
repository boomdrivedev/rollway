# Spec Delta

## MODIFIED Requirements

### Requirement: A unit that waits for planning reads so wherever the plan is shown

A queued unit SHALL say `waits for planning: a rule of it changed`, where it waits for planning, tried before or not. `rollway plan`, `rollway status`, `rollway show`, `rollway retry`, `rollway run` and a follow SHALL each say so. No command SHALL count the unit among what waits for a run or among what a yes starts, nor name a command that tries it again.

#### Scenario: A unit that waits for planning

- **WHEN** a unit whose ended try had an amendment is tried again, and planning has not answered
- **THEN** `rollway plan` gives its line as `waits for planning: a rule of it changed`, `rollway status` and `rollway show` say so too, and none says that a run would start it

#### Scenario: A unit that never started

- **WHEN** a newer version of a queued unit's rule is accepted, and planning has not answered
- **THEN** `rollway plan`, `rollway status` and `rollway show` give the unit so, and no count of what waits for a run holds it

## ADDED Requirements

### Requirement: A unit whose versions in force Boom does not give reads so

A queued unit whose start only `rule-not-known` refuses SHALL say `waits for Boom: it does not say whether a rule of it changed`, wherever a unit that waits for planning says so. `rollway status`, `rollway show` and `rollway run` SHALL add Boom's words. The command SHALL still show the rest of the plan and exit as it does with Boom there. No command SHALL count the unit among what waits for a run or among what a yes starts.

#### Scenario: The plan with Boom away

- **WHEN** `rollway plan` is run, Boom does not run, and the plan has a queued unit with a rule and one that waits for it
- **THEN** it exits 0, the first line says that the unit waits for Boom, and the second says after which unit it comes

#### Scenario: The refused start

- **WHEN** the rules refuse a start under `rule-not-known`, with `--json` and no `--drive`
- **THEN** `next` is `rollway status` alone

### Requirement: The JSON of a unit says why its versions in force are not known

The JSON of a unit that gives `waits_for_planning` SHALL give `rules_unread` too: the words of why Boom did not give a version in force, for a queued unit that names one such rule, and else null. Such a unit SHALL have `waits_for_planning` as true only where another rule or an amendment has it wait.

#### Scenario: A unit with Boom away and with Boom there

- **WHEN** `rollway --json plan` gives a queued unit with a rule, once with Boom away and once with Boom there and the rule unchanged
- **THEN** `rules_unread` holds Boom's words the first time and is null the second, and `waits_for_planning` is false both times

### Requirement: What a yes starts counts only units on rules in force

A command that says what a yes, an approval or a start brings SHALL read the versions in force for the units of the plan and for those that the yes would queue.

#### Scenario: A yes to a unit on a replaced version

- **WHEN** a member is asked for their key on a proposal of two units, one of which names a replaced version
- **THEN** the words say that the yes starts the other alone

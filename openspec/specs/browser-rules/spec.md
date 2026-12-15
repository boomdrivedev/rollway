# browser-rules Specification

## Purpose
Rollway's rules built for the browser: the WebAssembly module that the page and the cloud run, the JSON text that it takes and gives, and its answers held to the answers of the machine's build.

## Requirements

### Requirement: The rules build as a WebAssembly module that speaks JSON text

Rollway's rules SHALL build from the same source for the machine and as a WebAssembly module for a JavaScript host. The module's `judge` SHALL take the plan and its proposals as they stand, and one act, each as JSON text, and SHALL give its verdict as JSON text, in the form that the machine's build gives.

#### Scenario: The module judges an act

- **WHEN** a JavaScript host loads the module and gives `judge` a plan with an open bolt and the JSON text of a hold of that bolt
- **THEN** `judge` gives JSON text whose verdict takes the hold, with the bolt held in the plan that it gives

### Requirement: An act is an event of Rollway's store as its log holds it

The JSON text of an act SHALL be an event of version 1, 2, 4 or 5 of Rollway's store as its log holds it: the event's `name`, such as `v1.ProposalChanged`, `v2.BoltApproved`, `v4.BoltOwned` or `v5.PartAnswered`, and its `args`. The rules SHALL read the arguments that they judge. They SHALL judge an event alike whatever its other arguments hold, such as its signature, its notes, its place, its branch, its time and a unit run's `seq`.

#### Scenario: A change with its signature and its time

- **WHEN** a change to a waiting proposal is judged once with its `signature`, `place` and `at` and once without them
- **THEN** the two verdicts are equal

#### Scenario: An approval with its signature and its time

- **WHEN** an approval of a manual bolt is judged once with its `signature` and `at` and once without them
- **THEN** the two verdicts are equal, and each takes the approval

#### Scenario: A bolt's owner with another branch and time

- **WHEN** a `v4.BoltOwned` of an open bolt is judged once with one `branch` and `at`, and once with another `branch` and `at`
- **THEN** the two verdicts are equal

#### Scenario: The module judges a bolt's owner

- **WHEN** a JavaScript host gives the module's `judge` a plan with an open bolt and the JSON text of a `v4.BoltOwned` of that bolt
- **THEN** `judge` gives JSON text whose verdict takes the act, with the bolt's owner in the standing that it gives

#### Scenario: A part's answer with its notes, signature and time

- **WHEN** a `v5.PartAnswered` of a waiting proposal's one part is judged once with one `notes`, `signature` and `at`, and once with others
- **THEN** the two verdicts are equal

#### Scenario: The module judges a part's answer

- **WHEN** a JavaScript host gives the module's `judge` a standing whose waiting proposal has two parts, and the JSON text of a yes of one of them
- **THEN** `judge` gives JSON text whose verdict takes the act, with the part's yes in the standing that it gives and the plan as it stood

### Requirement: Text that the rules cannot read is refused with its reason

The rules SHALL refuse text that is not JSON, an event that is no act on the plan or a proposal, and an act or a plan that lacks a field the rules read, each with words that say why. The module SHALL throw an `Error` with those words, and the machine's build SHALL give them as an error.

#### Scenario: An event of no act

- **WHEN** the module's `judge` is given a `v1.UnitRenamed` event, which no version of Rollway's store holds
- **THEN** it throws an `Error` whose words say that the event is no act on the plan or a proposal

#### Scenario: An elaboration's event

- **WHEN** the module's `judge` is given a `v1.ElaborationProposed` event and a standing with no next elaboration
- **THEN** it gives JSON text whose verdict takes the act, with the elaboration waiting in the standing that it gives

### Requirement: The module answers each case as the machine's build does

Each case of the rules' table of cases SHALL be judged by the machine's build, whose answer its snapshot holds, and by the WebAssembly module, built in release, whose answer SHALL equal the snapshot's.

#### Scenario: Each case in both builds

- **WHEN** the module judges each case of the table in bun
- **THEN** each answer equals the answer that the case's snapshot holds

## ADDED Requirements

### Requirement: The module reads each proposal as its changes leave the plan

The module's `proposed` SHALL take a standing as JSON text and SHALL give JSON text of a list with one entry for each proposal of the standing, in the standing's order. Each entry SHALL hold the proposal's id as `proposal`, its last change as `changes`, 0 for a proposal with no change, and as `bolts` and `units` the bolts and units that the machine's build reads for the proposal at that change.

#### Scenario: A changed proposal

- **WHEN** a JavaScript host gives the module's `proposed` a standing whose one proposal has one change, the rename of one of its units
- **THEN** `proposed` gives JSON text of one entry, which names the proposal, holds 1 as its `changes` and holds that unit under its new name

#### Scenario: A standing with no proposal

- **WHEN** a JavaScript host gives the module's `proposed` and its `part_standings` a standing that holds no proposal
- **THEN** each gives JSON text of an empty list

### Requirement: The module reads where each part of each proposal stands

The module's `part_standings` SHALL take a standing as JSON text and SHALL give JSON text of a list with one entry for each proposal of the standing, in the standing's order. Each entry SHALL hold the proposal's id as `proposal`, its last change as `changes`, and as `parts` each part at that change with its state, its newest answer and whether that answer stands, as the machine's build reads them.

#### Scenario: A yes beside a part that waits

- **WHEN** a JavaScript host gives the module's `part_standings` a standing whose waiting proposal has two parts, one of them with a yes
- **THEN** `part_standings` gives JSON text whose one entry holds that part as approved with its yes standing, and the other part waiting with no answer

#### Scenario: A yes that no longer stands

- **WHEN** a JavaScript host gives the module's `part_standings` a standing whose waiting proposal has a part with a yes, followed by a change to that part's unit
- **THEN** `part_standings` gives JSON text whose entry holds that part waiting, with its yes as its newest answer and the answer not standing

### Requirement: The module reads each case of the readings as the machine's build does

Each case of the rules' table of the readings' cases SHALL be read by both readings of the machine's build, whose two answers the case's two snapshots hold, and by the WebAssembly module's `proposed` and `part_standings`, built for size by `crates/rules/build-wasm.sh`, whose answers SHALL equal the snapshots'.

#### Scenario: Each reading's case in both builds

- **WHEN** the module that `crates/rules/build-wasm.sh` builds for size reads each case of the readings' table in bun
- **THEN** the answer of `proposed` and the answer of `part_standings` each equal the answer that the case's snapshot of that reading holds

## MODIFIED Requirements

### Requirement: Text that the rules cannot read is refused with its reason

The rules SHALL refuse text that is not JSON, an event that is no act on the plan or a proposal, and an act or a plan that lacks a field the rules read, each with words that say why. Each reading SHALL refuse a standing that it cannot read in the same way. The module SHALL throw an `Error` with those words, and the machine's build SHALL give them as an error.

#### Scenario: An event of no act

- **WHEN** the module's `judge` is given a `v1.UnitRenamed` event, which no version of Rollway's store holds
- **THEN** it throws an `Error` whose words say that the event is no act on the plan or a proposal

#### Scenario: An elaboration's event

- **WHEN** the module's `judge` is given a `v1.ElaborationProposed` event and a standing with no next elaboration
- **THEN** it gives JSON text whose verdict takes the act, with the elaboration waiting in the standing that it gives

#### Scenario: A standing that the readings cannot read

- **WHEN** the module's `proposed` and its `part_standings` are each given a standing that lacks its `proposals`
- **THEN** each throws an `Error` whose words say that the standing cannot be read, and name the field that it lacks

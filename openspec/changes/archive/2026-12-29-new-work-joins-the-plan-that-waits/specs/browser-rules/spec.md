# Spec Delta

## ADDED Requirements

### Requirement: The module gives what came into each proposal since it was made

The module's `since_made` SHALL take a standing and, for each proposal, the numbers of its changes that a member signed, each as JSON text. It SHALL give the JSON text of a list with one entry for each proposal, in the standing's order: its id as `proposal`, its last change as `changes`, the mark of each unit, `added` or `changed`, as `marks`, and each unit taken out as `taken_out`, by the rule that marks the command line's sheet. An answered proposal SHALL have no mark.

#### Scenario: A proposal that a draft and a member changed

- **WHEN** a JavaScript host gives `since_made` a standing whose waiting proposal had a unit added, one reworded and one taken out by unsigned changes, and one unit's points set by a signed change
- **THEN** the entry marks the first as `added` and the second as `changed`, holds the third in `taken_out`, and has no mark for the fourth

#### Scenario: An answered proposal

- **WHEN** a JavaScript host gives `since_made` a standing whose one proposal was changed and then approved
- **THEN** its entry has no mark and no unit taken out

### Requirement: The module names each new bolt that taken-out units left empty

Each entry of `since_made` SHALL hold as `emptied_bolts` the id of each new bolt of a waiting proposal whose units were all taken out. The command line's sheet SHALL leave out the same bolts by the same function of the rules.

#### Scenario: The one unit of a new bolt taken out

- **WHEN** a JavaScript host gives `since_made` a standing whose waiting proposal makes a bolt whose one unit an unsigned change dropped
- **THEN** the entry's `emptied_bolts` holds that bolt's id

### Requirement: The module refuses to mark changes whose signer it was not told

`since_made` SHALL throw an `Error` whose words say why where a text cannot be read, and where the signed changes do not name a waiting proposal that has changes, with that proposal's id.

#### Scenario: A changed proposal that the signed changes do not name

- **WHEN** a JavaScript host gives `since_made` a standing whose waiting proposal has one change, and an empty list of signed changes
- **THEN** it throws an `Error` whose words hold that proposal's id

### Requirement: The module marks each case as the machine's build does

Each case of the table `crates/rules/tests/since` SHALL be read by the machine's build, whose answer its snapshot holds, and by the module's `since_made`, whose answer SHALL equal the snapshot's.

#### Scenario: Each case in both builds

- **WHEN** the module that `crates/rules/build-wasm.sh` builds reads each case of the table in bun
- **THEN** each answer equals the answer that the case's snapshot holds

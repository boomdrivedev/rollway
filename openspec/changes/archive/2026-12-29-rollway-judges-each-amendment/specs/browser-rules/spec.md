# Spec Delta

## ADDED Requirements

### Requirement: The module judges the amendments of an attempt

The module's `amendments` SHALL take the text of one attempt's records and the text of the drive's ledger, in the form that `judge_event` takes, and SHALL give the JSON text of a list with one answer for each amendment judged: `amendment_id`, `answer` as `hand_over`, `wait` or `refuse`, `reason` as one reason of the published answer or null, and `words` or null. A text that does not read SHALL be thrown as an `Error` that names it.

#### Scenario: The cases of the machine's build

- **WHEN** bun gives `amendments` each case of the rules' table of amendments
- **THEN** each answer is the JSON that the machine's build gives, and each refused text throws the machine's words

#### Scenario: A reason that the cloud publishes

- **WHEN** a case refuses an amendment
- **THEN** its `reason` is one of `landed`, `ended`, `follows`, `claims` and `made_by`

### Requirement: The caller of `amendments` proves the records that it gives

The module's documentation SHALL say what a caller proves of the records that it gives to `amendments`: that they come from the drive's own stores and never from an amendment, that the planning runs are those that the caller itself gave to a host, that Boom's versions are as Boom's own judge gives them, and that an amendment which was answered before is left out, by the caller or by the drive before it joined an account.

#### Scenario: The records of a case

- **WHEN** each case of the table names its planning runs, its versions and its accepts apart from its amendments
- **THEN** a case whose amendment alone claims what the records do not hold is refused or waits

### Requirement: The caller of `amendments` stops where one is not kept

The module's documentation SHALL say that the caller hands over in the order of the answers and stops at the first that is not kept. It SHALL say that after an answer of `not_kept` the caller asks again for the rest, without that amendment and with those that were kept as taken.

#### Scenario: The first of three left out

- **WHEN** bun gives `amendments` a case that leaves out an amendment which was not kept, with a later one that follows it and a good one that follows none
- **THEN** the first is refused with `follows` and the second is handed over, as the machine's build answers

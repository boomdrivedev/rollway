# Spec Delta

## MODIFIED Requirements

### Requirement: An answer names what the member read and the member's last act

Each answer SHALL be an act of the form `rollway-act/1`. It SHALL name the drive, the proposal and the part by their hashes as the member read them, how far the store was read by its number and its head, and the hash of the last act that the member signed in the store, by any of their keys, a revoked one too, or none. One library of rules SHALL make the bytes that are signed and the hashes, and SHALL check them.

#### Scenario: A member's second answer

- **WHEN** a member approves one part of a proposal and then the other, with one key
- **THEN** the first answer names no act before it, the second names the first by its hash, and both count

#### Scenario: A member with two keys

- **WHEN** a member signs one answer with one of their keys, the ledger revokes that key, and the member signs the next with another
- **THEN** the second counts where it names the first by its hash, and not where it names none

#### Scenario: An answer to a proposal that changed since

- **WHEN** a proposal changes after a member read it, and the member's answer, which names the hash that it had, is judged
- **THEN** the rules refuse it under the rule that a proposal changed since, and the answer says so

#### Scenario: A field changed after its signature

- **WHEN** any field of a signed answer is changed and the answer is checked
- **THEN** it does not count

#### Scenario: A draft that joins while the key waits

- **WHEN** a member approves a proposal, and an agent's draft adds a unit to it while the key waits for its touch
- **THEN** the yes is refused under `proposal-changed-since`, with words that say to read the proposal again, no answer is written, the plan stands as it stood, and a second approve reads the added unit and is taken

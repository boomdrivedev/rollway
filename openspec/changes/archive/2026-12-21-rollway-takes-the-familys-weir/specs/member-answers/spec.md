## MODIFIED Requirements

### Requirement: Rollway checks the signature before it writes the answer

Rollway SHALL check the answer's signature with weir-sign's check in the namespace `rollway`, and SHALL write the answer only where its signature is in the namespace `rollway`, hashed with SHA-512, by the key that was asked, verifies over the bytes that were signed, and has its user-presence flag set, so that a touch made it. Otherwise, or where the signing program fails, the command SHALL be refused, saying why in weir-sign's words or naming the key's type, and nothing SHALL be written.

#### Scenario: A signature with no user-presence flag

- **WHEN** the key signs an answer with its user-presence flag unset
- **THEN** the command is refused saying that the signature does not show its person present, and nothing is written

#### Scenario: A plain key's signature

- **WHEN** a signature that a key of the type `ssh-ed25519` made is checked
- **THEN** it is refused saying that a key of type `ssh-ed25519` signs without showing its person present

#### Scenario: Each kind of refusal of a signature

- **WHEN** each case of the signature's table of cases, a signature and the bytes and key that it is checked against, is checked
- **THEN** each answer, verified or the refusal's words, equals its snapshot

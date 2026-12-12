## MODIFIED Requirements

### Requirement: The member's security key signs the answer

The answer's `signature` SHALL be an armored SSH signature in the namespace `rollway`, made by `ssh-keygen -Y sign` with the member's key through weir's signing crate, `weir-sign`, over the RFC 8785 canonical JSON of the event's arguments without `signature`. Rollway SHALL hold no store while the key waits for its touch.

#### Scenario: The bytes that are signed

- **WHEN** a member approves a proposal with a security key made in software
- **THEN** the event's signature verifies by that key, in the namespace `rollway`, over the RFC 8785 JSON of the event's arguments without `signature`

### Requirement: Rollway checks the signature before it writes the answer

Rollway SHALL check the answer's signature with weir-sign's check in the namespace `rollway`, and SHALL write the answer only where its signature is in the namespace `rollway`, hashed with SHA-512, by the key that was asked, verifies over the bytes that were signed, and has its user-presence flag set. Otherwise, or where the signing program fails, the command SHALL be refused, saying why in weir-sign's words, and nothing SHALL be written.

#### Scenario: A signature with no user-presence flag

- **WHEN** the key signs an answer with its user-presence flag unset
- **THEN** the command is refused saying that the signature does not show its person present, and nothing is written

#### Scenario: Each kind of refusal of a signature

- **WHEN** each case of the signature's table of cases, a signature and the bytes and key that it is checked against, is checked
- **THEN** each answer, verified or the refusal's words, equals its snapshot

# Spec Delta

## MODIFIED Requirements

### Requirement: Work of one yes stands as its proposal has it

Where one yes put several things in the plan, they SHALL stand by their repositories, as the proposals with work in the plan name them, a repository's bolts before its units with no bolt. Work of an earlier yes SHALL stand before that of a later one, also of one proposal. What has no number, as in a standing of an older build, SHALL stand after what has one.

#### Scenario: One yes over two repositories

- **WHEN** one yes approves a bolt and a unit with no bolt of `acme/zephyr` and a bolt of `acme/atlas`, which its proposal names in that order
- **THEN** the order is the bolt and the unit of `acme/zephyr`, and then the bolt of `acme/atlas`

#### Scenario: Two yeses of one proposal

- **WHEN** a member approves the third bolt of a proposal, and then the first
- **THEN** the third stands before the first

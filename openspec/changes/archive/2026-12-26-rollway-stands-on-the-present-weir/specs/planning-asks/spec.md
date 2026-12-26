# Spec Delta

## ADDED Requirements

### Requirement: An ask's calls end at their limits

An ask SHALL end its launch at one hour, and each other call to `boom` or `flume` at 30 seconds. A call that ends at its limit SHALL refuse the ask with words that name the call and its limit.

#### Scenario: The limits of an ask's calls

- **WHEN** an ask reads a claim in Boom and then launches its run
- **THEN** the read has a limit of 30 seconds and the launch a limit of one hour

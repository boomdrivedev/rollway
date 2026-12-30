# Spec Delta

## MODIFIED Requirements

### Requirement: A start passes the kind on as it was typed

Rollway SHALL give Flume the kind of a start as the person typed it, and SHALL hold no list of the kinds that a start takes. It SHALL refuse the kind only where Flume says that it lands nothing. Where Flume refuses the launch, the command SHALL give Flume's words.

#### Scenario: A kind that Rollway never heard of

- **WHEN** a person starts a unit of the kind `acme/polish`
- **THEN** Flume is asked to launch `acme/polish`

#### Scenario: A kind that Flume does not know

- **WHEN** Flume refuses the launch of the kind that the person typed
- **THEN** the command gives Flume's words and exits 1, and the plan holds the unit as come back, with Flume's words and its signed yes

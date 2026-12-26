# Spec Delta

## MODIFIED Requirements

### Requirement: A unit starts once each unit it waits for has merged

The rules SHALL start a queued unit whose bolt is open, or which has no bolt, once each unit that it waits for has merged. The rules SHALL refuse the start of a unit that is not queued, of a unit whose bolt is not open, and of a unit that waits for a unit that has not merged.

#### Scenario: A unit whose wait has not merged

- **WHEN** the start of a queued unit is judged, and a unit that it waits for is started
- **THEN** the rules refuse it under the rule that a wait has not merged

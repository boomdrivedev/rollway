# Spec Delta

## REMOVED Requirements

### Requirement: A drop says what flume was asked for already

**Reason**: A unit's start is in the plan before flume is asked for its launch, so a unit that can be dropped is one that flume was not asked for.

**Migration**: None. The drop of a started unit is refused, and the answer of a drop no longer gives `launched`.

### Requirement: A drop says where flume does not answer

**Reason**: A drop of a unit asks flume nothing, since no queued unit has a launch.

**Migration**: None. The answer of a drop no longer gives `launched_unread`.

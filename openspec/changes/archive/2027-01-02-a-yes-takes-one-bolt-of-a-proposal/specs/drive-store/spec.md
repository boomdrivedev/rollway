# Spec Delta

## ADDED Requirements

### Requirement: The tables hold what of a proposal is work

The store's tables SHALL hold, of each proposal, which bolts and units each answer made work or took out, with what of the plan they touch as that answer found it, and each yes that stands for a bolt that is not work yet. The standing that the tables give SHALL be the one that the rules leave.

#### Scenario: One bolt of three read back

- **WHEN** a store takes a yes for one of a proposal's three bolts, is shut, and is read again
- **THEN** the standing has that bolt as work and the other two in the waiting proposal, and a yes for one of them is taken

## MODIFIED Requirements

### Requirement: The tables hold what an answered proposal found

The store's tables SHALL hold, for each proposal that an answer ended, what the proposal touches of the plan as the answers found it, each bolt and unit as the answer that settled it did. While the proposal waits they SHALL hold that only of what is settled.

#### Scenario: A yes read back

- **WHEN** a proposal that changes a queued unit's words is approved
- **THEN** the tables give the unit with its new words, and the proposal with the unit's words before

### Requirement: The tables hold the position and when each unit entered the plan

The store's tables SHALL hold the greatest `seq` of the unit runs in the store that the rules took, and 0 where it took none. A run that the rules passed over SHALL not move it, and nor SHALL the end of a bolt's launch, which changes nothing of the plan. They SHALL hold when each unit entered the plan: the time of the answer that made it work. An answer that the rules passed over SHALL NOT change that time.

#### Scenario: The greatest number of a run

- **WHEN** the store takes proposals, then runs with `seq` 20, 131 and 44 in that order
- **THEN** the position is 0 before the runs, 20 after the first, and 131 at the end

#### Scenario: A run that the rules passed over

- **WHEN** the store holds a merge of a unit that the plan does not hold, with `seq` 9007199254740991
- **THEN** the rules pass it over, and the position stays as it was

#### Scenario: The end of a bolt's launch

- **WHEN** the store takes the end of the launch of a bolt that the plan holds, with `seq` 9007199254740991
- **THEN** the position stays as it was

#### Scenario: When each unit entered

- **WHEN** a proposal is approved and answered again later, and another proposal of one bolt is approved in two parts
- **THEN** the first proposal's unit entered at the first answer, and the units of both parts at the last part's answer

### Requirement: The tables hold by which event work entered the plan

The store's tables SHALL hold of each bolt and each unit the number, in the store's order, of the event that put it in the plan: the yes or the drop that made it work, or the act that added the unit.

#### Scenario: Two yeses read back

- **WHEN** a proposal is made, a second one is made and approved, and then the first is approved
- **THEN** the tables give the second one's unit a lower number than the first one's

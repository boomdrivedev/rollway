# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A rule is later until a started unit on another version has ended`
- TO: `### Requirement: A rule is later until a unit that came back has ended`

## MODIFIED Requirements

### Requirement: A unit or a run takes a rule at its version

A rule SHALL be taken where a unit of the plan or of a waiting proposal names its version in the repository, or where a run that wrote a plan or found nothing to build had it there, whoever started the run, unless a started unit is behind it. A run that failed or was dropped SHALL take nothing, and its rule SHALL be told apart, since only a member starts the next.

#### Scenario: A rule found done by a run that another started

- **WHEN** a planning run that a cloud started, and another that a computer started, each found that a rule needs no work
- **THEN** neither rule waits, and a newer version of each does

#### Scenario: A run that failed

- **WHEN** the one run that had a rule failed
- **THEN** the rule is given as failed, and nothing is started for it

### Requirement: What else keeps a rule back is said before the minute

Where an intent, a unit, a proposal or a missing ask keeps a run from planning a rule, the rule SHALL be later for that, and SHALL give no `held`. A rule whose run failed SHALL be given as failed.

#### Scenario: A started unit on another version

- **WHEN** a started unit rests on an older version of a rule, and a related rule waits for its answer
- **THEN** the rule waits and gives `held`, as any other rule that waits

#### Scenario: A unit that came back on another version

- **WHEN** a unit that came back names an older version of a rule, and a related rule waits for its answer
- **THEN** the rule is later until that unit has ended

### Requirement: A rule is later until a unit that came back has ended

A rule of which a unit of the repository names another version SHALL be later until `a-started-unit-has-ended`, where the unit came back and waits for a member's answer, and no started unit is behind the rule. Where no intent of the rule is in progress either, `until` SHALL say that first. A queued unit SHALL leave the rule waiting where no proposal waits in the repository.

#### Scenario: A started unit on another version

- **WHEN** a started unit and one that came back are both on an older version of a rule
- **THEN** a run is started for the rule, and once the started unit is amended, the rule is later until the other has ended

#### Scenario: A unit that came back on another version

- **WHEN** a unit that came back names an older version of a rule
- **THEN** the rule is later until that unit has ended, and a run is started for it once the unit is merged or dropped

#### Scenario: A queued unit on another version

- **WHEN** a queued unit names an older version of a rule, and no proposal waits in the repository
- **THEN** a run is started for the rule

### Requirement: A rule is later until the proposal in its way has ended

Where a proposal waits in the repository, a rule that no started unit is behind SHALL be later until `a-waiting-proposal-has-ended` where a queued unit of the plan, or a unit that the proposal adds or changes, names another version of it. The proposal waits until it is approved, dropped or sent back whole. A rule that no such unit names SHALL wait. A caller that gives no repository of which a proposal waits SHALL get no rule as later for this.

#### Scenario: A queued unit on another version while a proposal waits

- **WHEN** a queued unit names an older version of a rule, and a proposal waits in its repository
- **THEN** the rule is later until that proposal has ended, and nothing is started for it

#### Scenario: A new rule while a proposal waits

- **WHEN** no unit names a rule at any version, and a proposal waits in its repository
- **THEN** a run is started for the rule

### Requirement: What a run leaves and what waits for later are one list

For each state of a unit on an older version of a due rule, and of the repository's proposal, the find SHALL leave the rule exactly where the function gives it as later once each started unit is answered for, and for the same reason. The exception is a rule that is later since a sent-back part touches its unit: the send back's run asks of the unit. The same SHALL hold for each state of the rule's intents. A member's ask plans a rule that is later until a member asks.

#### Scenario: Each state of a unit and of a proposal

- **WHEN** a unit on an older version is queued, started, came back, merged or dropped, with no proposal, one that waits, or one with a part sent back
- **THEN** the find and the function give one outcome

### Requirement: A repository that a run planned whole takes each rule accepted before

The function SHALL take, for each repository of each `v1.RepositoriesPlanned`, the entry of Boom's store that it gives, and for each rule the entry that accepted its version. A rule accepted at or before an entry to which its repository was planned SHALL be given as planned there, also where a run of it failed, unless a started unit is behind it. A rule accepted after it, and one whose entry the caller does not give, SHALL stand as the units and the runs leave it.

#### Scenario: A rule accepted at the entry and one after it

- **WHEN** a repository is planned to the entry 4725, and a rule of it was accepted in the entry 4725 and another in 4726
- **THEN** the first is planned, and a run is started for the second

#### Scenario: Another repository of a rule

- **WHEN** a rule binds two repositories, and one of them is planned to an entry after its accept
- **THEN** a run is started for the rule in the other alone

## ADDED Requirements

### Requirement: A rule waits while a started unit is behind it

A started unit is behind a rule where it rests on another version of it, or on a claim that the rule supersedes. Such a rule SHALL wait in the unit's repository, also where another unit names it, a proposal waits, or the repository was planned to a later entry. A caller SHALL give the rules of a started unit as its amendments that were not refused leave them.

#### Scenario: A started unit on another version

- **WHEN** a started unit rests on an older version of a rule, with or without a proposal that waits in its repository
- **THEN** a run is started for the rule

#### Scenario: Another unit names the rule

- **WHEN** a queued unit names a rule's version, and a started unit rests on an older one
- **THEN** a run is started for the rule

#### Scenario: A unit that was amended

- **WHEN** a started unit's plan names an older version, and the caller gives it on the rule's version, as its amendment leaves it
- **THEN** the rule is planned, and nothing is started for it

### Requirement: A rule that supersedes another gives its name

A caller SHALL be able to give `supersedes` for a rule, the name of each claim that it took the place of. A unit that names such a claim, at any version, SHALL count as one on another version of the rule.

#### Scenario: A claim of another name

- **WHEN** a started unit rests on a claim, and an accepted rule of another name gives that claim in `supersedes`
- **THEN** a run is started for the rule

### Requirement: What needs a member still does with a started unit behind

A rule that a started unit is behind SHALL be given as planning while a run has it, as failed where the last run that had it failed or was dropped, and as later where no intent of it is in progress, where a part sent back names it, or where it needs a member's ask.

#### Scenario: A failed run

- **WHEN** a run that had a rule failed, and a started unit rests on an older version of it
- **THEN** the rule is given as failed, and nothing is started for it

#### Scenario: No intent in progress

- **WHEN** a started unit rests on an older version of a rule whose one intent is done
- **THEN** the rule is later until an intent is in progress

### Requirement: Two runs at most answer for a started unit by themselves

A rule that two or more runs took, and that a started unit is still behind, SHALL be later until `a-member-asks`. After one such run it SHALL wait again, so that planning answers once more for a refused amendment.

#### Scenario: One refused amendment

- **WHEN** one run wrote a plan with a rule, and a started unit is still behind the rule since its amendment was refused
- **THEN** a run is started for the rule

#### Scenario: Two refused amendments

- **WHEN** two runs wrote a plan with a rule, and a started unit is still behind it
- **THEN** the rule is later until a member asks, and nothing is started for it

### Requirement: A brief names the amendments that were refused

What is due and a brief SHALL be able to give `refused_amendments`, the id of each amendment that the drive's broker refused, 32 lowercase hexadecimal digits each. The composition SHALL give them as it was given them. A brief with none SHALL read as one that names none, and an id of another form SHALL be refused in words that name the field.

#### Scenario: Two refused amendments

- **WHEN** what is due gives two ids in `refused_amendments`
- **THEN** the composed brief gives both, and its reader reads both

#### Scenario: An id of another form

- **WHEN** a brief gives an id of 31 digits
- **THEN** it is refused, and the words name `refused_amendments`

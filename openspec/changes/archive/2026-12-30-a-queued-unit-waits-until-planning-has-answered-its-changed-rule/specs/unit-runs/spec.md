# Spec Delta

## ADDED Requirements

### Requirement: A queued unit starts only on rules in force

Before it starts anything, a pass SHALL ask Boom which version is in force in the place of each that a queued unit names. A unit that names a replaced one SHALL NOT start, tried before or not, and the answer SHALL name it as not started, since it waits for planning, with the command that lets it go on. It SHALL start by itself once an approved plan puts it on the versions in force, with those words and versions in its brief.

#### Scenario: A rule accepted anew while the unit is queued

- **WHEN** a unit is queued, a member accepts a newer version of its rule, and a pass runs
- **THEN** flume is asked to run nothing of the unit, and the answer says that it waits for planning, with the `rollway ask` of that rule

#### Scenario: Planning keeps the unit

- **WHEN** an approved plan changes that unit's versions and keeps its words
- **THEN** the next pass starts the unit, and its brief names the version in force and not the older one

#### Scenario: A yes to a plan on an older version

- **WHEN** a proposal waits, a newer version of its unit's rule is accepted, and a member approves the proposal
- **THEN** the next pass does not start the unit, and says that it waits for planning

#### Scenario: A rule that another superseded

- **WHEN** a rule of another name superseded the one that a queued unit names, and was itself amended since
- **THEN** the unit waits for planning, and its command names the rule in force

### Requirement: A pass asks Boom again right before it writes a start

After it has gathered all else of a unit's launch, and before it writes the unit's start, a pass SHALL ask Boom anew for the unit's rules. It SHALL write no start of a unit that then waits for planning or whose rules Boom does not give.

#### Scenario: An accept while an earlier launch is made

- **WHEN** two units are due, and a newer version of the second's rule is accepted while flume is asked for the first
- **THEN** the pass starts the first alone, and says that the second waits for planning

### Requirement: A start with Boom away says so

Where Boom does not run, does not answer in time or does not give a version that a unit names, the pass SHALL NOT start the unit, and SHALL name it as not started, with that it waits for Boom, and Boom's words. It SHALL still start each unit that names no rule, and do all else that it does. After a call that Boom did not answer, the pass SHALL make no other call for the versions in force.

#### Scenario: Boom does not run

- **WHEN** a pass runs with two queued units with rules and one with none, and Boom does not run
- **THEN** flume is asked to run the one with no rule, the answer names the other two as waiting for Boom with why, and Boom was asked once for the versions in force

#### Scenario: Boom answers again

- **WHEN** the next pass runs, Boom answers, and nothing was replaced
- **THEN** it starts both units

#### Scenario: A version that Boom does not hold

- **WHEN** Boom answers for a rule, and does not hold the version that the unit names
- **THEN** the unit is not started, and the words name that version

### Requirement: A follow asks Boom again while a unit waits for it

While work of the plan runs and a unit is not started because Boom did not say its versions in force, a follow SHALL make its next pass no later than a minute and one look after the last one. Where nothing else runs, it SHALL end with exit 1, naming the unit with Boom's words.

#### Scenario: Boom comes back while an agent works

- **WHEN** Boom does not answer for a queued unit, another unit's agent works on, and Boom then answers
- **THEN** the follow starts the unit within two minutes, with nothing else changed

#### Scenario: Nothing else runs

- **WHEN** the one unit of a plan waits for Boom
- **THEN** the follow ends with exit 1, and its words name the unit and that it waits for Boom

### Requirement: The store is shut while a pass asks for the versions in force

A pass SHALL hold the drive's store for no call to Boom that it makes for the versions in force.

#### Scenario: Another command during the call

- **WHEN** Boom is asked for a rule's version in force, and another opening of the drive's store is made before the answer
- **THEN** that opening reads the plan

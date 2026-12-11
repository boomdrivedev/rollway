# proposal-rules Specification

## Purpose
Rollway's rules for a proposal, a suggested change to a drive's plan: what a proposal covers and holds when it is made, how each change to a waiting proposal is judged, what a refused change offers, and how a yes, a send back and a drop end it.

## Requirements

### Requirement: A proposal covers repositories that no waiting proposal covers

A proposal SHALL cover one or more repositories, and the rules SHALL refuse a proposal that covers a repository that a waiting proposal covers. Each bolt and each unit of a proposal SHALL be of a repository that it covers. The rules SHALL refuse a proposal whose id names a proposal already made.

#### Scenario: A repository in a waiting proposal

- **WHEN** a proposal is made for a repository while another proposal that covers that repository waits
- **THEN** the rules refuse it under the rule that a repository waits in a proposal

#### Scenario: One proposal across two repositories

- **WHEN** a proposal is made that covers two repositories, with a new bolt in each and a unit in each bolt
- **THEN** the rules take it, and the proposal waits, covering both repositories

#### Scenario: A unit of a repository that the proposal does not cover

- **WHEN** a proposal is made whose unit is of a repository that the proposal does not cover
- **THEN** the rules refuse it under the rule that a repository is not covered

### Requirement: A proposal's bolts and units are each its own

Each bolt that a proposal makes SHALL have an id that names no bolt of the plan, and each open bolt that it names SHALL be open in the plan, of the same repository. Each unit in a bolt SHALL be in a bolt that the proposal makes or names, of the unit's own repository. A proposal SHALL name each bolt and each unit once.

#### Scenario: A unit in a bolt of another repository

- **WHEN** a proposal is made whose unit of one repository is in a bolt of another
- **THEN** the rules refuse it under the rule that a bolt is of another repository

#### Scenario: An open bolt that has closed

- **WHEN** a proposal is made that adds a unit to a bolt that has closed
- **THEN** the rules refuse it under the rule that a bolt is not open

### Requirement: A proposal adds new units and changes only queued units

A unit that a proposal adds SHALL have an id that names no unit of the plan. A unit that a proposal changes, moves or drops SHALL be a queued unit of the plan, and SHALL keep its repository. The rules SHALL refuse a proposal that changes a unit that has started, merged or been dropped.

#### Scenario: A started unit changed

- **WHEN** a proposal is made that changes the words of a started unit
- **THEN** the rules refuse it under the rule that a unit is not queued

### Requirement: A proposal leaves the plan in shape

The plan as a proposal leaves it SHALL hold no circle of waits, each unit that it leaves queued SHALL wait only for units in its own bolt or merged, and no unit that it leaves queued SHALL wait for a unit that it drops. Each name and each unit's points SHALL hold to the plan's rules of names and points.

#### Scenario: A unit that waits across bolts

- **WHEN** a proposal is made whose unit in one bolt waits for a queued unit in another bolt
- **THEN** the rules refuse it under the rule that a wait is across bolts

#### Scenario: Two units that wait for each other

- **WHEN** a proposal is made whose two units in one bolt each wait for the other
- **THEN** the rules refuse it under the rule that waits make a circle

### Requirement: Each change to a waiting proposal is its own act, in the proposal's order

The rules SHALL take a change only on a proposal that waits, and only where its number is one more than the number of the proposal's last change, or 1 for its first. The rules SHALL judge each change alone, against the proposal as the changes before it leave it and against the plan as it stands.

#### Scenario: A change out of order

- **WHEN** a proposal holds two changes, and a change numbered 4 is judged
- **THEN** the rules refuse it under the rule that a change is out of order

#### Scenario: A change to an answered proposal

- **WHEN** a change to a proposal that a member approved is judged
- **THEN** the rules refuse it under the rule that a proposal does not wait

### Requirement: A change may touch a queued unit or an open bolt of a repository that the proposal covers

A change SHALL act on a unit or a bolt that the proposal touches, or on a queued unit or an open bolt of the plan in a repository that the proposal covers, which then joins the proposal. The rules SHALL refuse a change on a unit or a bolt of a repository that the proposal does not cover, and on a unit that the proposal drops.

#### Scenario: A queued unit that the proposal did not touch

- **WHEN** a member changes the points of a queued unit of a repository that the proposal covers, which the proposal did not touch
- **THEN** the rules take it, and the proposal changes that unit with its new points

### Requirement: A move keeps a unit in its repository and takes its waits along

A move SHALL put a unit in a bolt of its own repository that the proposal makes or that is open, or make it a chore. Each unit that it waits for SHALL be in that bolt or merged, and the rules SHALL refuse the move otherwise. A unit that stays and waits for the moved unit SHALL not refuse the move.

#### Scenario: A move to a bolt of another repository

- **WHEN** a member moves a unit to a bolt of another repository
- **THEN** the rules refuse it under the rule that a bolt is of another repository, and offer no change

#### Scenario: A move that leaves a wait behind

- **WHEN** a member moves unit B to a new bolt, and B waits for queued unit A of its old bolt
- **THEN** the rules refuse it under the rule that a wait is across bolts, and offer the move of A to the new bolt

### Requirement: A refused change offers the changes that take its dependent units along

A refused move SHALL offer to move each unit that the moved unit waits for, and that is neither in the target bolt nor merged, to that bolt, the farthest wait first. A refused drop SHALL offer to drop each unit that stays and waits for the dropped unit, the last waiter first. Where the offered changes, made in order, are each taken, the refused change made after them SHALL be taken.

#### Scenario: An offer taken

- **WHEN** a move or a drop that the rules refuse offers changes, and each offered change and then the refused change are judged in order
- **THEN** the rules take each of them

#### Scenario: No offer where none can help

- **WHEN** a member moves a unit that waits for a started unit of its old bolt
- **THEN** the rules refuse it under the rule that a wait is across bolts, and offer no change

### Requirement: A new bolt, a rename, a kind and points change only what they name

A new bolt SHALL take a repository that the proposal covers and an id that names no bolt. A rename SHALL change only the name of its unit or its bolt, and a change of kind or of points only the unit's kind or points, each leaving every wait as it was. The rules SHALL refuse a rename to a taken name and points off the scale.

#### Scenario: A rename to a taken name

- **WHEN** a member renames a unit to the name of a queued unit of the same repository
- **THEN** the rules refuse it under the rule that a name is taken

#### Scenario: A kind changed

- **WHEN** a member gives a unit that waits for another unit of its bolt another kind
- **THEN** the rules take it, and the unit waits for the same unit with its new kind

### Requirement: A change of waits makes no circle and stays in one bolt

A change of a unit's waits SHALL name units of the plan or of the proposal. The waits SHALL make no circle, and each unit waited for SHALL be in the unit's bolt or merged. The rules SHALL refuse the change otherwise.

#### Scenario: A wait that closes a circle

- **WHEN** unit A waits for unit B, and a member makes B wait for A
- **THEN** the rules refuse it under the rule that waits make a circle

### Requirement: A drop is refused while a unit that stays waits for the dropped unit

The rules SHALL drop a unit from the plan as the proposal leaves it only where no unit that stays waits for it, and SHALL refuse the drop otherwise.

#### Scenario: A drop of a unit that another waits for

- **WHEN** a member drops unit A, and unit B of the proposal waits for A
- **THEN** the rules refuse it under the rule that a unit is waited for, and offer the drop of B

### Requirement: New work joins the waiting proposal of its repository

An added unit SHALL join the waiting proposal whole, judged as a unit that the proposal adds, in a repository that the proposal covers. The changes before it SHALL stay as they were. The rules SHALL refuse new work for a repository that the proposal does not cover.

#### Scenario: New work after a member's change

- **WHEN** a member changes a unit's points, and new work for the same repository is then added to the proposal
- **THEN** the rules take the new work, and the proposal holds the member's change and the new unit

#### Scenario: New work for a repository that the proposal does not cover

- **WHEN** new work for a repository that the proposal does not cover is added to it
- **THEN** the rules refuse it under the rule that a repository is not covered

### Requirement: A yes applies the proposal as the change that it names leaves it, all or none

A yes SHALL apply the proposal as its change numbered as the yes names leaves it, and the changes after that number SHALL not be part of the yes. Where each bolt and unit of it applies to the plan as it stands, the yes SHALL apply all of them. Where one does not, the rules SHALL refuse the yes and change nothing.

#### Scenario: A yes after a unit that it moves has started

- **WHEN** a proposal moves a queued unit, the unit then starts, and a member approves the proposal
- **THEN** the rules refuse the yes under the rule that a unit is not queued, and the plan and the proposal stand as before the yes

#### Scenario: A yes taken

- **WHEN** a member approves a proposal that makes a bolt with two units and moves a queued unit to an open bolt
- **THEN** the rules take it: the new bolt is open at the end of its repository's line, its units are queued in it, the moved unit is queued in the open bolt, and the proposal is approved

#### Scenario: A yes that read two changes of three

- **WHEN** a proposal holds three changes, and a member approves it naming change 2
- **THEN** the rules take it, and the plan holds the first two changes and not the third

#### Scenario: A yes with a wait left across bolts

- **WHEN** a member moved a unit that another unit of its old bolt waits for, and then approves the proposal
- **THEN** the rules refuse the yes under the rule that a wait is across bolts

### Requirement: A yes names each unit that it makes or changes with its claims

A yes SHALL name each unit that the proposal, at the change that the yes names, adds, changes or moves, and no other unit, each with the claims that the proposal gives it. A send back and a drop SHALL name no unit. The rules SHALL refuse an answer that names other units or other claims.

#### Scenario: A yes that names another claim

- **WHEN** a member approves a proposal, and the yes names a unit with a claim at another version than the proposal gives it
- **THEN** the rules refuse it under the rule that an answer's units differ from the proposal's

### Requirement: A send back or a drop ends a waiting proposal and leaves the plan

A send back and a drop SHALL end a proposal that waits, and SHALL leave the plan as it stood. Each repository that the proposal covered SHALL then be free for a new proposal. The rules SHALL refuse an answer to a proposal that does not wait, and an answer that names a change past the proposal's last.

#### Scenario: A proposal sent back

- **WHEN** a member sends a waiting proposal back, and a new proposal for one of its repositories is then made
- **THEN** the rules take both, and the plan stands as before the send back

#### Scenario: An answer past the last change

- **WHEN** a member answers a proposal of two changes, naming change 3
- **THEN** the rules refuse it under the rule that a change is unknown

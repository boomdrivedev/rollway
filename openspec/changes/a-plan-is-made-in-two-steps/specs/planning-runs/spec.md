# Spec Delta

## ADDED Requirements

### Requirement: The find writes all that is due and the whole plan

`rollway planning find <brief>` SHALL commit `.rollway-planning/given.md`, `found.json` and `questions.json`. `given.md` SHALL hold, in this order: the drive's constitution and its context map as Boom holds them, or that Boom has none; each open bolt of each other repository in one line, with its goal and its state; the whole plan of each due repository; and each due rule. The plan of a repository SHALL give each open bolt with its goal, its state, its owner and the paths that its branch has changed, each of its pieces with its words, its state, its rules and its waits, and each waiting proposal with the notes of a send back. A bolt that a waiting proposal makes SHALL be there as an open one.

#### Scenario: A plan with open bolts

- **WHEN** the find reads a plan with a bolt that waits, a bolt in progress whose branch changed a file, a waiting proposal that makes a bolt, and an open bolt of another repository
- **THEN** `given.md` holds the first three whole, the changed file under the second, and the fourth in one line

#### Scenario: A drive with no constitution

- **WHEN** Boom holds no constitution and no context
- **THEN** the first lines of `given.md` say so

### Requirement: Each due rule is given whole or the run stops

For each due rule, `given.md` SHALL hold its statement, its longer text and each narrative that it names or that includes it, read from the host's Boom at the brief's version. For a rule that a piece names at another version it SHALL also hold the lines that differ from that version. Where Boom does not give a due rule or its other version, the find SHALL fail, name it with Boom's words, and commit nothing.

#### Scenario: A changed rule

- **WHEN** a queued piece names a due rule at an older version
- **THEN** `given.md` holds the rule whole and the lines that the new version takes out and adds

#### Scenario: A rule that Boom does not give

- **WHEN** Boom refuses to show a due rule
- **THEN** the find exits 1, names the rule, and commits nothing

### Requirement: The find marks the bolts that a due rule touches

The find SHALL mark each open bolt of a due repository with a piece that names a due rule at any version, a piece that names a rule whose source is a due rule, a changed path that a due rule binds, or a rule that binds a context which a due rule binds. `given.md` and `found.json` SHALL give each marked bolt with why.

#### Scenario: Two marks

- **WHEN** one bolt has a piece on an older version of a due rule, and another changed a path that a due rule binds
- **THEN** both are marked, each with its reason, and no other is

### Requirement: The find's exit says what is left to do

A rule SHALL be new where no piece in work or waiting for a yes names it, changed where one names it at another version, and left out where one names it at the brief's version. The find SHALL exit 0 where a rule is new. Where rules are changed alone, it SHALL exit 5 where each piece that names one is queued, in a repository that no proposal waits on, and no such rule touches pieces of two repositories or binds two contexts; else it SHALL exit 6. It SHALL exit 7 where no rule is new or changed. `questions.json` SHALL ask of each such queued piece what becomes of it, and SHALL ask nothing else.

#### Scenario: Each way

- **WHEN** the find reads a brief with a new rule, one with a changed rule of a queued piece, one with a changed rule of a started piece, and one whose rule a piece names already
- **THEN** it exits 0, 5, 6 and 7

### Requirement: The work's file is checked before the plan is made

`rollway planning pieces <brief>` SHALL check `work.json` against `found.json` and the plan. It SHALL refuse a new rule that no piece, no open piece and no reason answers; a rule that is not due; a piece whose outcome is empty or longer than 400 characters; two pieces of one name in a repository, or a name that a piece in work has; a need that names no piece; and a file of another form, a bolt in it among them. Where it refuses, it SHALL commit `refused.json` with each refusal and exit 3. Else it SHALL commit `pieces.json` and exit 0.

#### Scenario: A rule with no answer

- **WHEN** `work.json` leaves out one of three new rules, and gives one piece 401 characters
- **THEN** the command exits 3 and `refused.json` names both

### Requirement: The plan's file changes the plan and code holds it to what Rollway keeps

`rollway planning change <brief>` SHALL check `plan.json` against `found.json`, `work.json` where the run has one, and the plan, and SHALL refuse:

- a due rule that no piece names and that has no reason, and a marked bolt with no answer of keep, amend, split or cancel, or whose answer the changes contradict
- a new piece, a new bolt, a change or an answer with no reason
- a piece whose outcome is empty or longer than 400 characters, and a kind that the brief does not name
- a wait on a piece of another bolt that has not merged, and a need of `work.json` that is no wait of its piece
- a new piece in a bolt whose pieces have all merged
- a change to a piece that has started
- a change that undoes one made to a waiting proposal
- one path that two open bolts touch, where `beside` does not name both bolts with a reason

Where it refuses, it SHALL write nothing to Rollway's store, commit `refused.json` with each refusal, and exit 3.

#### Scenario: Each refusal

- **WHEN** a `plan.json` holds each of these in turn
- **THEN** the command exits 3, `refused.json` names it, and the store holds no new event

### Requirement: The run writes the plan's change as one proposal

Where the plan's file passes, `rollway planning change` SHALL write what it says as the acts of a planning run: new bolts and pieces, and pieces that wait changed, moved or dropped, in one proposal for the repositories that no proposal waits on, and joined to the proposal that waits for each other. A rule that an open piece makes hold SHALL be named on that piece where it waits, and SHALL be given with its reason where it has started. It SHALL commit `planned.json` with each choice and its reason, and `proposed.json`. Where Rollway's rules refuse an act, it SHALL be refused as the plan's file is.

#### Scenario: Four rules, four ways

- **WHEN** a plan puts one piece in a bolt that waits, one in a bolt in progress with a wait on a piece there, one in a new bolt, and names a fourth rule on a queued piece
- **THEN** one proposal holds the three pieces in those bolts and the changed piece with its new rule

#### Scenario: A piece of a waiting proposal

- **WHEN** a plan names a rule on a piece that a waiting proposal adds, and another piece waits for it
- **THEN** the proposal then holds the piece with the rule, and the other piece still waits for it

#### Scenario: Nothing due

- **WHEN** no rule is new or changed and no `plan.json` is there
- **THEN** the command proposes each due elaboration, if any, and exits 0

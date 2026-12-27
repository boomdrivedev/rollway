# Spec Delta

## ADDED Requirements

### Requirement: The find writes all that is due and the whole plan

`rollway planning find <brief>` SHALL commit `.rollway-planning/given.md`, `found.json` and `questions.json`. `given.md` SHALL hold, in this order: the drive's constitution and its context map as Boom holds them, or that Boom has none; each open bolt of each other repository in one line; the whole plan of each due repository; and each due rule.

#### Scenario: A drive with no constitution

- **WHEN** Boom holds no constitution and no context
- **THEN** the first lines of `given.md` say so

### Requirement: The sessions are given each open bolt whole

`given.md` SHALL give each open bolt of a due repository with its goal, its state, its owner and the paths that its branch has changed, each of its pieces with its words, its state, its rules and its waits, and each waiting proposal with the notes of a send back. A bolt that a waiting proposal makes SHALL be there as an open one.

#### Scenario: A plan with open bolts

- **WHEN** the find reads a plan with a bolt that waits, a bolt in progress whose branch changed a file, a waiting proposal that makes a bolt, and an open bolt of another repository
- **THEN** `given.md` holds the first three whole, the changed file under the second, and the fourth in one line

### Requirement: Each due rule is given whole or the run stops

For each due rule, `given.md` SHALL hold its statement, its longer text and each narrative that it names or that includes it, read from the host's Boom at the brief's version. For a rule that a piece names at another version it SHALL also hold the lines that differ. Where Boom does not give one of these versions, the find SHALL fail, name it with Boom's words, and commit nothing.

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

### Requirement: The find sorts each due rule

A rule SHALL be new where no piece in work or waiting for a yes names it, changed where one names it at another version, and left out where one names it at the brief's version. `questions.json` SHALL ask of each queued piece on another version, that no proposal waits on, what becomes of it, and nothing else.

#### Scenario: What a packet asks

- **WHEN** the find reads a changed rule that one queued piece and one started piece name
- **THEN** `questions.json` holds one question, of the queued piece

### Requirement: The find's exit says which stage runs next

The find SHALL exit 0 where a rule is new. Where rules are changed alone, it SHALL exit 5 where each piece that names one is queued, in a repository that no proposal waits on, and no such rule touches pieces of two repositories or binds two contexts; else it SHALL exit 6. It SHALL exit 7 where no rule is new or changed.

#### Scenario: Each way

- **WHEN** the find reads a brief with a new rule, one with a changed rule of a queued piece, one with a changed rule of a started piece, and one whose rule a piece names already
- **THEN** it exits 0, 5, 6 and 7

### Requirement: The work's file is checked before the plan is made

`rollway planning pieces <brief>` SHALL check `work.json` against `found.json` and the plan. Where it refuses, it SHALL commit `refused.json` with each refusal and exit 3. Else it SHALL commit `pieces.json` and exit 0. It SHALL refuse a file of another form, a bolt in it among them.

#### Scenario: A rule with no answer

- **WHEN** `work.json` leaves out one of three new rules, and gives one piece 401 characters
- **THEN** the command exits 3 and `refused.json` names both

### Requirement: The work answers each new rule with pieces that hold

The check SHALL refuse a new rule that no piece, no open piece and no reason answers; a rule that is not due; a piece whose outcome is empty or longer than 400 characters; two pieces of one name in a repository, or a name that a piece in work has; and a need that names no piece.

#### Scenario: A need of nothing

- **WHEN** a piece of `work.json` needs a name that is no piece of the file or of the plan
- **THEN** `refused.json` names the piece and the need

### Requirement: The plan's file changes the plan and code holds it to what Rollway keeps

`rollway planning change <brief>` SHALL check `plan.json` against `found.json`, `work.json` where the run has one, and the plan. Where it refuses, it SHALL write nothing to Rollway's store, commit `refused.json` with each refusal, and exit 3. A new piece, a new bolt, a change and an answer SHALL each have a reason.

#### Scenario: Each refusal

- **WHEN** a `plan.json` breaks each rule of the plan's file in turn
- **THEN** the command exits 3, `refused.json` names it, and the store holds no new event

### Requirement: The plan's file answers each rule and each marked bolt

The check SHALL refuse a due rule that no piece names and that has no reason, a marked bolt with no answer of keep, amend, split or cancel, an answer that the changes contradict, a piece whose outcome is empty or longer than 400 characters, and a kind that the brief does not name.

#### Scenario: A marked bolt with no answer

- **WHEN** the find marked two bolts and `plan.json` answers for one
- **THEN** `refused.json` names the other

### Requirement: The plan's file holds no order that Rollway can't keep

The check SHALL refuse a wait on a piece of another bolt that has not merged, a need of `work.json` that is no wait of its piece, a new piece in a bolt whose pieces have all merged, a change to a piece that has started, and a change that undoes one made to a waiting proposal.

#### Scenario: A wait across two bolts

- **WHEN** a new piece of a new bolt waits for a queued piece of an open bolt
- **THEN** `refused.json` says that the new piece goes into that bolt

### Requirement: Two open bolts touch no path together without a reason

The check SHALL refuse one path that two open bolts of a repository touch, by the paths of the plan's pieces, the paths that the plan gives for an answered bolt, and the paths that a bolt's branch has changed, unless `beside` names both bolts with why it does no harm.

#### Scenario: One file in two bolts

- **WHEN** a new bolt's piece touches a file that a bolt in progress changed
- **THEN** `refused.json` names the file and both bolts, and with a `beside` for them the file passes

### Requirement: The run writes the plan's change as one proposal

Where the plan's file passes, `rollway planning change` SHALL write it as the acts of a planning run, in one proposal for the repositories that no proposal waits on, and joined to the waiting proposal of each other. It SHALL commit `planned.json`, with each choice and its reason, and `proposed.json`. Where Rollway's rules refuse an act, the file is refused.

#### Scenario: Four rules, four ways

- **WHEN** a plan puts one piece in a bolt that waits, one in a bolt in progress with a wait on a piece there, one in a new bolt, and names a fourth rule on a queued piece
- **THEN** one proposal holds the three pieces in those bolts and the changed piece with its new rule

#### Scenario: Nothing due

- **WHEN** no rule is new or changed and no `plan.json` is there
- **THEN** the command proposes each due elaboration, if any, and exits 0

### Requirement: A rule is named on the open piece that makes it hold

A rule that an open piece makes hold SHALL be named on that piece where the piece waits. Where the piece has started, `planned.json` SHALL give the rule, the piece and the reason, and the run SHALL change nothing of it. A piece that a waiting proposal adds SHALL keep each wait on it.

#### Scenario: A piece of a waiting proposal

- **WHEN** a plan names a rule on a piece that a waiting proposal adds, and another piece waits for it
- **THEN** the proposal then holds the piece with the rule, and the other piece still waits for it

# Spec Delta

## ADDED Requirements

### Requirement: The find writes all that is due and the whole plan

`rollway planning find <brief>` SHALL commit `.rollway-planning/given.md`, `found.json` and `questions.json`. `given.md` SHALL hold, in this order: the drive's constitution and its context map as Boom holds them, or that Boom has none; each open bolt of each other repository in one line; the whole plan of each due repository; and each due rule.

#### Scenario: A drive with no constitution

- **WHEN** Boom holds no constitution and no context
- **THEN** the first lines of `given.md` say so

### Requirement: The session is given each open bolt whole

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

The find SHALL mark each open bolt of a due repository with a piece that names a new rule at any version, a piece that names a rule whose source is a due rule, a changed path that a due rule binds, or a rule that binds a context which a due rule binds. `given.md` and `found.json` SHALL give each marked bolt with why.

#### Scenario: Two marks

- **WHEN** one bolt has a piece on a rule that rests on a due rule, and another changed a path that a due rule binds
- **THEN** both are marked, each with its reason, and no other is

### Requirement: The find sorts each due rule

A rule SHALL be new where no piece in work or waiting for a yes names it, changed where one names it at another version, and left out where one names it at the brief's version. `found.json` SHALL give each piece that stays on another version of a due rule with why no question asks of it: it has started, or a proposal waits in its repository.

#### Scenario: A started piece

- **WHEN** the find reads a changed rule that one queued piece and one started piece name
- **THEN** the rule is changed, and `found.json` gives the started piece as one that stays

### Requirement: Changed work is asked in packets

`questions.json` SHALL ask of each queued piece on another version of a due rule, that no proposal waits on, what becomes of it, and nothing else. The questions of one bolt SHALL follow each other. Each SHALL give the lines that differ between the two versions, and why the change crosses a context's edge, where the rule binds two contexts or more or changed under pieces of two repositories.

#### Scenario: What a packet asks

- **WHEN** a changed rule that binds one context is named by one queued piece and one started piece, and a new rule is due too
- **THEN** `questions.json` holds one question, of the queued piece, with the lines that differ and no crossing

### Requirement: The find's exit says which stage runs next

The find SHALL exit 0 where a rule is new and no packet is asked, 5 where a packet is asked and no rule is new, 6 where both are so, and 7 where neither is.

#### Scenario: Each way

- **WHEN** the find reads a brief with a new rule, one with a changed rule of a queued piece, one with both, and one whose rule a piece names already
- **THEN** it exits 0, 5, 6 and 7

### Requirement: The session's file is checked before anything is written

Where a rule is new, `rollway planning change <brief>` SHALL check `plan.json` against `found.json` and the plan, and judge the acts that it gives. Where it refuses, it SHALL write nothing to Rollway's store, commit `refused.json` with each refusal, and exit 4. A second refusal in one run SHALL exit 1.

#### Scenario: A refusal and its second

- **WHEN** `plan.json` leaves out one of two new rules, and the file that the session writes next does so too
- **THEN** the command exits 4 and `refused.json` names the rule, then exits 1 with the same words, and the store holds no new event

### Requirement: The session's file answers each new rule once

The check SHALL refuse a new rule that has no answer, or more than one, of these: new pieces that name it, an open piece that makes it hold, and a reason why it needs no work. It SHALL refuse a rule that is not new in the repository.

#### Scenario: A rule with no answer

- **WHEN** `plan.json` leaves out one of three new rules
- **THEN** `refused.json` names it

### Requirement: A piece says more than its rules

The check SHALL refuse a piece whose outcome is empty, or holds no word besides the statements of the rules that it names; a name that is not in kebab case or that an open piece has; a kind that the brief does not name; and points that are off the scale.

#### Scenario: A rule said again

- **WHEN** the outcome of a piece is the statement of its one rule in other letters and marks
- **THEN** `refused.json` says that the outcome is only its rules said again

### Requirement: A piece's words are short

`rollway planning change <brief>` SHALL take at most 400 characters as the words of a piece. It SHALL refuse a new piece of `plan.json` over that, and a packet's answer that amends or splits a piece into words over that SHALL clash as `words-too-long`. The refusal and the clash SHALL each give the count.

#### Scenario: A piece over the bound

- **WHEN** the outcome of a new piece has 401 characters
- **THEN** the command exits 4 and `refused.json` names the piece and the count, and an outcome of 400 characters is taken

#### Scenario: A packet's answer over the bound

- **WHEN** the small model amends a piece with words of 401 characters
- **THEN** the command exits 3 with the clash `words-too-long` and the count, and with that question settled in fewer it proposes

### Requirement: The session's file says where each piece goes and why

The check SHALL refuse a new piece with no place or two, a new bolt with no goal or no piece, a marked bolt with no answer of keep, amend, split or cancel, an answer that the file contradicts, and a place, a new bolt or an answer with no reason of one line.

#### Scenario: A marked bolt with no answer

- **WHEN** the find marked two bolts and `plan.json` answers for one
- **THEN** `refused.json` names the other

### Requirement: The session's file holds no order that Rollway can't keep

The check SHALL refuse a wait on a piece of another bolt that has not merged, a new piece in a bolt whose merge is asked for, and a new piece of the name of one that a member dropped from the waiting proposal.

#### Scenario: A wait across two bolts

- **WHEN** a new piece of a new bolt waits for a queued piece of an open bolt
- **THEN** `refused.json` says that the new piece goes into that bolt

### Requirement: Two open bolts touch no path together without a reason

The check SHALL refuse one path that a bolt which takes a new piece touches together with another open bolt, by the paths of the new pieces, the paths that the file gives for an answered bolt, and the paths that a bolt's branch has changed, unless `beside` names both bolts and the path with why it does no harm.

#### Scenario: One file in two bolts

- **WHEN** a new bolt's piece touches a file that a bolt in progress changed
- **THEN** `refused.json` names the file and both bolts, and with a `beside` for them the file passes

### Requirement: A change across a context's edge reaches the larger model

`rollway planning change <brief>` SHALL check the packets' answers as `propose` does. A question that says why its change crosses a context's edge SHALL clash until `settled.json` answers it. A clash SHALL write nothing to Rollway's store, commit `clashes.json` and exit 3. A second clash in one run SHALL exit 1.

#### Scenario: A rule of two contexts

- **WHEN** the small model answers `keep` to a question whose rule binds two contexts
- **THEN** the command exits 3 with the clash `crosses-context`, and with that question settled it proposes

### Requirement: The run writes new and changed work as one proposal

Where nothing is refused and nothing clashes, `rollway planning change` SHALL write the new work and the packets' answers as the acts of a planning run, in one proposal for the repositories that no proposal waits on, and joined to the waiting proposal of each other. It SHALL commit `planned.json`, with each choice and its reason, and `proposed.json`.

#### Scenario: New and changed work together

- **WHEN** one rule is new, one changed under a queued piece, and the answer amends that piece
- **THEN** one proposal holds the new piece and the amended one

#### Scenario: Nothing due

- **WHEN** no rule is new or changed and no `plan.json` is there
- **THEN** the command proposes each due elaboration, if any, and exits 0

### Requirement: A rule is named on the open piece that makes it hold

A new rule that an open piece makes hold SHALL be named on that piece where the piece waits. Where the piece has started, `planned.json` SHALL give the rule, the piece and the reason, and the run SHALL change nothing of it. A piece that a waiting proposal adds SHALL keep each wait on it.

#### Scenario: A piece of a waiting proposal

- **WHEN** a plan names a rule on a piece that a waiting proposal adds, and another piece waits for it
- **THEN** the proposal then holds the piece with the rule, and the other piece still waits for it

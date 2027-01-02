# Spec Delta

## ADDED Requirements

### Requirement: A member approves bolts by their names

`rollway approve --only <bolt>`, given once or several times, SHALL sign a yes for those bolts alone, each given by its name as the proposal leaves it. Without `--only` the yes SHALL be for the whole part. `rollway send-back` and `rollway drop` SHALL take no `--only`, and it SHALL not stand beside `--bolt`.

#### Scenario: One bolt of three

- **WHEN** a member approves with `--only checkout-takes-gift-cards` a proposal of three bolts
- **THEN** the store holds one `v1.ProposalPartAnswered` whose `units` are the units of that bolt, the plan holds that bolt with its units queued, and the proposal waits with the other two

#### Scenario: Two bolts in one yes

- **WHEN** a member approves with `--only` twice, for two bolts of one part
- **THEN** the key signs once, and both bolts are work

#### Scenario: No bolt named

- **WHEN** a member approves the same proposal with no `--only`
- **THEN** each of its bolts is work, and the proposal is approved

### Requirement: A name that gives no waiting bolt is refused with the names that wait

Where a name that `--only` gives is of no bolt that waits in the proposal, the command SHALL be refused naming it and each bolt that waits, and SHALL say of one that is work already that it is. Where bolts of two repositories have the name, it SHALL be refused giving each as `<owner>/<name>:<bolt>`, which `--only` SHALL take. No key SHALL be asked, and nothing SHALL be written.

#### Scenario: A title in place of a name

- **WHEN** a member gives `--only "Checkout takes gift cards"` for the bolt `checkout-takes-gift-cards`
- **THEN** the command is refused with the names of the bolts that wait, no key is asked, and the store holds the events that it held before

#### Scenario: Each kind of refusal

- **WHEN** each case of the table of names is given: one that is unknown, a title, one that is work already, one of two repositories, one with its repository, and one of a bolt with no unit to name
- **THEN** each answer, the bolt or the refusal's words, equals its snapshot

### Requirement: A yes for some bolts is never signed as one for the whole

Where the bolts that `--only` names hold every unit that a yes for the whole part names, and the part has a bolt beside them with no unit to name, the command SHALL be refused before a key is asked, naming that bolt, since the signed answer would take it too. It SHALL give `rollway approve` as what takes all.

#### Scenario: A bolt that only loses a unit

- **WHEN** a part adds a unit to bolt A and drops a unit of open bolt B, and a member approves with `--only A`
- **THEN** the command is refused naming B and giving `rollway approve`, and no key is asked

### Requirement: Bolts of several parts take one signature each

With no `--part`, a bolt that `--only` names SHALL be approved for the one part that it is in. Where a named bolt is in several parts, the command SHALL be refused naming their owners. Where the named bolts are in several parts, the command SHALL ask for one signature for each part, saying which of how many it is, and SHALL write all of them in one write after the last, or none.

#### Scenario: Two bolts of two owners

- **WHEN** a member approves with `--only` a bolt of member A's part and a bolt of member B's part
- **THEN** the key signs twice, one write holds two `v1.ProposalPartAnswered`, the second naming the first as its signer's last act, and both bolts are work

#### Scenario: The second touch does not come

- **WHEN** the key signs the first of the two and not the second
- **THEN** the command is refused, and the store holds the events that it held before

#### Scenario: A bolt of two owners

- **WHEN** a member approves with `--only` a bolt that is in two parts, with no `--part`
- **THEN** the command is refused naming both owners, and no key is asked

### Requirement: The member reads the bolts that a yes is for before the key signs

Before the key signs a yes with `--only`, the sheet SHALL draw the named bolts alone, its question SHALL count their units, and a line SHALL say how many bolts of the proposal stay and wait. What the sheet says of a bolt that closes and of units that start SHALL be of this yes.

#### Scenario: One bolt of four

- **WHEN** a member approves with `--only` a bolt of three units in a proposal of four bolts
- **THEN** the words told before the signature ask `Build these 3 units?`, draw that bolt and no other, and say that 3 bolts stay and wait

### Requirement: An answer says which bolts are work and how many wait

An answer that makes some bolts of a proposal work SHALL name each, or give their number where they are more than three, and SHALL say how many wait. Where a bolt that the yes is for is not work yet, it SHALL say for whose yes or for which bolt it waits. The JSON SHALL give as `bolts` those that are work with the answer, and as `bolts_waiting` those that wait.

#### Scenario: One bolt, then two

- **WHEN** a member approves one bolt of four, and then two
- **THEN** the first answer says `checkout-takes-gift-cards is work now. 3 bolts wait.`, and the second names both and says `1 bolt waits.`

#### Scenario: A bolt that waits for another owner

- **WHEN** a member approves with `--only` and `--part` a bolt that is in two parts
- **THEN** the answer says that the bolt waits for the other owner's yes, and that no unit starts yet

### Requirement: A large proposal is approved in seconds

`rollway approve --only` and `rollway show` SHALL answer in under 5 seconds each, without the time that a person takes to touch the key, on a store where three proposals wait and one of them has 444 units, half of which came by changes. How often a yes reads the proposal's changes again SHALL not grow with the number of its bolts.

#### Scenario: Four bolts and forty

- **WHEN** a yes for one bolt is judged on a proposal of four bolts, and on one of forty
- **THEN** the changes are replayed as many times for the one as for the other

## MODIFIED Requirements

### Requirement: A member approves, sends back or drops one part of a waiting proposal

`rollway approve`, `rollway send-back` and `rollway drop` SHALL each write one signed `v1.ProposalPartAnswered` for each part that they answer, judged by Rollway's rules at the head of the host's copy. The answer SHALL read the proposal's changes up to its last when the command read it, and SHALL carry the notes of `--notes`, empty where none are given. Its `read_up_to` SHALL be the number of the sheet that the command showed, not of the moment of the touch.

#### Scenario: A yes

- **WHEN** a member approves a waiting proposal of one part that makes a bolt with two units, with `--notes "Yes."`
- **THEN** the store holds one `v1.ProposalPartAnswered`, approved, naming the part's owner and reading the proposal's last change, with the notes `Yes.`, and the plan holds the bolt open with its two units queued

#### Scenario: A proposal sent back

- **WHEN** a member sends one part of a waiting proposal of two parts back
- **THEN** the store holds one `v1.ProposalPartAnswered`, sent back, naming that part's owner and no unit, the proposal waits, and the plan stands as it stood

#### Scenario: The first yes of two parts

- **WHEN** a member approves member A's part of a waiting proposal of two parts, each with a unit in its one bolt, with `--part` naming A
- **THEN** the store holds one `v1.ProposalPartAnswered` of A's part, the answer says that the proposal waits on the other part, and the plan stands as it stood

### Requirement: The member reads which earlier units start with the yes

Where a yes makes work while no run is at work, and the run that takes it up also starts units that the plan held before and that the yes does not name, a line right above the sheet's question SHALL say `This also starts <n> units that you approved before:`, or `1 unit`, with the title of each. The JSON's `from_before` SHALL give each by its unit, its repository and its name.

#### Scenario: Two units from before

- **WHEN** nothing runs the plan, which holds two approved units that never started, and a member approves a proposal of three units
- **THEN** the words told before the signature open with `This also starts 2 units that you approved before: Mend the gate, sweep up.` and then the question, and the answer says `5 units start now, 2 of them from before.`

### Requirement: An answer says when it was signed and what starts now

After the signature, the command SHALL give the time of day of the answer, in the host's zone, or in UTC, saying so, where the host gives none. The same line SHALL say how many units start now with a yes that makes work, and how many of them are from before, and else what the proposal still waits on. The proposal's id, the changes that the answer read and the key's fingerprint SHALL stand in the text with `--full` alone, and in the JSON always.

#### Scenario: The line after the touch

- **WHEN** a member approves without `--full`, at 15:51 on the host's clock, a proposal of one part that gives three units their turn
- **THEN** the first line after the signature is `Approved, signed at 3:51 PM. 3 units start now.`, and the text names no id and no fingerprint

#### Scenario: A yes that gives nothing its turn

- **WHEN** a member approves a proposal whose one unit waits for a unit that runs, and then one part of a proposal of two in one bolt
- **THEN** the first says `No unit starts yet.` after the time, and the second names the part that the proposal waits on

### Requirement: An answer that approves names the command that follows the work

Where an answer makes work on a drive with no cloud and the command returns, it SHALL give `rollway run --follow` after `See it:`, whether or not the proposal still waits. Where something is due and no resident answers, it SHALL say that nothing started and give `rollway host` after `Start it:`. A drop of the last part that waited can make work of a bolt that has every other yes, and its text SHALL say the same.

#### Scenario: A drop of the last part

- **WHEN** a member approves one part of a proposal of two in one bolt on a drive with no cloud, another then drops the other part, and no resident runs or can be started
- **THEN** the second answer says that the proposal is approved and that nothing started, and ends with `Start it: rollway host`

#### Scenario: A drop of the last part while the resident runs

- **WHEN** the same is done while `rollway host` runs
- **THEN** the resident starts the run, and the second answer says that the proposal is approved and ends with `See it: rollway run --follow`

#### Scenario: One bolt of a proposal that waits

- **WHEN** a member approves one bolt of three while the resident runs
- **THEN** the resident starts the run of that bolt's units, and the answer gives `rollway run --follow` and `rollway show`

### Requirement: A part's yes names each unit of the part that it makes or changes with its claims

A part's yes SHALL name each unit of the part, in the bolts that it is for, that the proposal, at its last change, adds, changes or moves, each with the claims by version that the proposal gives it. A send back and a drop SHALL name no unit.

#### Scenario: A yes after a change

- **WHEN** a proposal of one part adds two units, each naming a claim, a change then sets one unit's points, and a member approves it
- **THEN** the yes reads that change, and names both units, each with its claim at the version that the proposal gives it

### Requirement: A command names a part by its owner

An answer command SHALL answer the part that `--part` names by its owner's member id, or the part of no owner where `--part` is `none`. Where it gives neither `--part` nor `--only`, it SHALL answer the proposal's one part. Where the proposal has several parts and `--part` names none of them, or neither is given, the command SHALL be refused, naming each part's owner, before it asks for a key or writes anything.

#### Scenario: No part named of two

- **WHEN** a member approves a waiting proposal of member A's and member B's parts, with no `--part`
- **THEN** the command is refused naming A and B, no key is asked to sign, and the store holds the events that it held before

#### Scenario: The part of no owner

- **WHEN** a member approves a proposal of member A's part and a part of no owner, with `--part none`
- **THEN** the store holds one `v1.ProposalPartAnswered` whose `owner` is null

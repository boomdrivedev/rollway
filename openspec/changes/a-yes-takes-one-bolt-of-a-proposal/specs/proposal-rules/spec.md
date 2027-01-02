# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A changed reason asks each part again`
- TO: `### Requirement: The yes that ends a proposal has read its reasons`

- FROM: `### Requirement: A part's newest answer stands while the part is as it read it`
- TO: `### Requirement: A yes stands for a bolt while the bolt is as it read it`

- FROM: `### Requirement: The plan changes at the answer that leaves every part with a yes or a drop that stands`
- TO: `### Requirement: A bolt becomes work once each part that it is in has a yes for it`

- FROM: `### Requirement: A yes and a drop have read each parts set and each no before them`
- TO: `### Requirement: A yes has read each no before it, and a drop each parts set too`

- FROM: `### Requirement: A dropped part's work stays out of the plan`
- TO: `### Requirement: A drop takes its part's units out of the proposal`

## ADDED Requirements

### Requirement: A yes is for the bolts whose units it names

A part's yes SHALL be for each bolt of which it names a unit, and for each unit with no bolt that it names. Of each such bolt it SHALL name every unit that the part adds, changes or moves there, else the rules SHALL refuse it under the rule that an answer's units differ. One that names every such unit of its part SHALL be for the whole part, and SHALL take the bolts of which the part only drops units too.

#### Scenario: One bolt of three

- **WHEN** a waiting proposal of one part makes three bolts, two of two units and one of one, and a member approves it naming the two units of the first
- **THEN** the rules take it, and the first bolt is open in the plan with its two units queued

#### Scenario: Half of a bolt

- **WHEN** a member's yes names one of the two units that the part adds to a bolt
- **THEN** the rules refuse it under the rule that an answer's units differ, naming the bolt and the unit left out

#### Scenario: A bolt with no unit to name

- **WHEN** a part adds a unit to one bolt and only drops a unit of another, and a member approves it naming the added unit
- **THEN** the yes is for the whole part, and both bolts change

### Requirement: A bolt with no yes stays in the proposal and nothing of it starts

A yes SHALL leave each bolt that it is not for in the proposal, as it was. Nothing of such a bolt SHALL be in the plan, no unit of it SHALL have its turn, and a start of one SHALL be refused. The proposal SHALL wait, and each repository that it covers SHALL stay in it.

#### Scenario: The other two of three bolts

- **WHEN** a proposal makes three bolts and a member approves one
- **THEN** for each unit of the other two, the plan does not hold it, it has no turn, and the rules refuse its start, and the proposal waits with those two bolts as they were

#### Scenario: A second yes

- **WHEN** a member then approves one of the two that wait
- **THEN** that bolt becomes work, and the third still waits

### Requirement: A yes that leaves out a bolt that it waits for is refused

Where a unit that a yes is for waits for a unit of a bolt that still waits, the rules SHALL refuse the yes under the rule `bolt-left-out` where that bolt is in the same part, the yes is not for it, and the part has no standing yes for it. The refusal SHALL name each such bolt. The same SHALL hold for a unit with no bolt.

#### Scenario: A bolt after another

- **WHEN** a unit of bolt B waits for where the work of a unit of bolt A runs, both wait in one part, and a member approves B alone
- **THEN** the rules refuse it under `bolt-left-out`, naming A, and take a yes that names both, and a yes for B once A is work

### Requirement: A bolt waits for the yes of a bolt that it waits for

Where a bolt has a yes of each part that it is in, and a unit of it waits for a unit of a bolt that lacks one, it SHALL stay approved in the proposal. It SHALL become work with the yes that makes the other bolt work.

#### Scenario: Two owners' bolts in order

- **WHEN** member B's bolt waits for where a unit of member A's bolt runs, a member approves B's part, and a member then approves A's part
- **THEN** the rules take the first and the plan stands as it stood, and both bolts become work at the second

### Requirement: A later change refuses a yes only where it touches one of its bolts

The rules SHALL refuse a part's yes under the rule that a proposal changed since where a change after the one that it read, or a later parts set, left one of its bolts otherwise, naming the bolt: another name or goal, a unit more, less or changed, a unit in another part, or another place in a milestone of a claim that its units name. Any other change SHALL refuse no yes but the one that ends the proposal.

#### Scenario: New work in another bolt

- **WHEN** a member reads a proposal of bolts A and B, an agent's draft then adds a unit to B and sets the parts, and the member's yes for A, which read the proposal before that, comes after it
- **THEN** the rules take it, A is work, and B waits with the new unit

#### Scenario: New work in its own bolt

- **WHEN** the draft adds its unit to A
- **THEN** the rules refuse the yes under the rule that a proposal changed since, naming A, and nothing becomes work

### Requirement: A yes passes over what is work already

Units that a yes names and that became work since its member read them SHALL be passed over, and the yes SHALL count for its other bolts. Where each of its bolts is work already, the rules SHALL refuse it under the rule `bolt-already-work`.

#### Scenario: Two members and one bolt

- **WHEN** two members read a proposal of bolts A and B, the first approves A, and the second's yes names both
- **THEN** the rules take both, and A and B are work, each once

#### Scenario: The same bolt twice

- **WHEN** two members each approve A alone
- **THEN** the second is refused under `bolt-already-work`, and the plan stands

### Requirement: What became work is the plan's

Once a bolt of a proposal is work, its units SHALL start, merge, come back and be dropped as any other, while the rest of the proposal waits. A change of the proposal to such a bolt or unit SHALL be judged as one to an open bolt or a queued unit of the plan, which then joins the proposal anew.

#### Scenario: A unit added to a bolt that is work

- **WHEN** bolt A of a waiting proposal became work, and new work for it joins the proposal
- **THEN** A waits in the proposal as an open bolt with the new unit alone, its other units go on, and a yes for A queues the new unit

#### Scenario: A started unit changed

- **WHEN** a unit that became work has started, and a change of the proposal sets its points
- **THEN** the rules refuse it under the rule that a unit is not queued

### Requirement: A proposal ends once nothing of it waits

A proposal SHALL end at the yes or the drop after which none of its units waits: approved where any of its work became work, and else dropped. A bolt that it only renames SHALL get its name at the yes that ends it. An open bolt that the proposal took the last unit out of SHALL be dropped only once no unit that waits in the proposal goes into it.

#### Scenario: The last bolt approved

- **WHEN** a proposal of three bolts has a yes for two, one after the other, and a member approves the third
- **THEN** the proposal is approved, and a new proposal for its repository is taken

#### Scenario: The rest dropped

- **WHEN** a proposal of three bolts has a yes for one, and a member drops the part
- **THEN** the proposal is approved, the first bolt is work, and the plan holds nothing of the other two

#### Scenario: A bolt emptied by one yes and filled by a later one

- **WHEN** a proposal moves the one unit of open bolt X to bolt Y and adds a unit to X, and a member approves Y and then X
- **THEN** X stays open after the first yes, and holds the added unit after the second

### Requirement: A proposal of an older Rollway takes a yes for one bolt

The rules SHALL read each event of an older Rollway's log in its own form. The hash of a proposal and of a part SHALL be what it was. A proposal that waits there SHALL take a yes for one bolt, and work that a yes of that log made SHALL be in the plan.

#### Scenario: A proposal that waited

- **WHEN** a log that an older Rollway wrote holds a waiting proposal of three bolts, and a member approves one
- **THEN** that bolt is work, and the other two wait

#### Scenario: Two parts approved in turn

- **WHEN** such a log holds a proposal of two parts, a yes of the first, new work in a third bolt for the second part with a parts set, and a yes of the second part
- **THEN** each bolt is work, and the proposal is approved

## MODIFIED Requirements

### Requirement: The yes that ends a proposal has read its reasons

The hash of a proposal and the hash of each of its parts SHALL hold the proposal's whole list of reasons, in the order of their repositories and then of their claims. A yes that ends the proposal and did not read its last change SHALL be refused under the rule that a proposal changed since. A changed reason SHALL take no yes away.

#### Scenario: A reason changed after a part's yes

- **WHEN** a proposal has two parts with a unit each in one bolt, one has its yes, and a change gives a reason in other words
- **THEN** that yes stands, a yes of the other part that read the proposal before the change is refused, and one that read the change ends the proposal

### Requirement: A proposal's reasons stand by its yes

The reasons of a proposal SHALL stand once the proposal ended approved, as its last change leaves them, and never while it waits, or after a send back of the whole, a drop or a withdrawal. The reasons that a withdrawal gives SHALL stand with no yes.

#### Scenario: A proposal sent back with a reason

- **WHEN** a member sends back a proposal that gives a reason
- **THEN** the reason does not stand

#### Scenario: A proposal of which one bolt is work

- **WHEN** a proposal that gives a reason has a yes for one of its two bolts, and then for the other
- **THEN** the reason stands after the second yes, and not before

### Requirement: A changed place asks the parts of its claim again

The hash of a proposal SHALL hold the whole of its `milestones`. The hash of a part SHALL hold the places of the claims that its units name, and the new milestones that those are in. Both SHALL hold the new ones in the order of the event's own list, which nobody sorts, since the yes gives them that order. A changed place SHALL take away each yes for a bolt whose units name its claim.

#### Scenario: A place changed after a yes of each part

- **WHEN** two parts hold units of one claim each, each in a bolt that also waits for a third part's yes, and a change moves the place of one claim
- **THEN** the part of that claim waits for its yes again, and the hash of the other part is as it was

#### Scenario: Two new milestones in the other order

- **WHEN** a member makes a yes over a proposal of two new milestones, and the store holds that proposal with the two in the other order
- **THEN** its hash is another, and the rules refuse the yes

### Requirement: The yes sets the places

The yes that makes a bolt work SHALL put each new milestone that holds a place of its units' claims last in the drive's order, and SHALL give each such place to its milestone as a target, but where the milestone has one of the same claim, by name, and the same place. It SHALL leave out each place in a milestone that was reached or dropped since, and the proposal SHALL say which. Nothing that a proposal offers SHALL stand before that yes.

#### Scenario: A milestone reached in the meantime

- **WHEN** a proposal offers a place in an open milestone, the milestone is reached, and a member approves the proposal
- **THEN** the rules take the yes, the milestone keeps its targets, and the proposal names the place as left out

#### Scenario: A place of a bolt that waits

- **WHEN** a proposal offers a place in one new milestone to a claim of bolt A and to a claim of bolt B, and a member approves A and then B
- **THEN** the milestone stands after the first yes with A's target alone, and has B's too after the second, in the same place in the order

### Requirement: A parts set holds the proposal's work at its last change

The rules SHALL take a proposal's parts set only where the proposal waits and the set follows its last change. Each part SHALL have its own owner, a member or none, name each bolt and unit once, and hold a unit. Each unit that waits SHALL be in a part, each unit that a part names SHALL be one that the proposal touches or touched before an answer settled it, and each part's bolts SHALL be those that its units are in. The rules SHALL refuse any other set under the rule that parts differ.

#### Scenario: Two parts and a bolt in both

- **WHEN** a waiting proposal makes a bolt with two units, and its parts are set with member A's part holding one unit and member B's part holding the other, each part naming the bolt
- **THEN** the rules take it, and the proposal's parts are A's and B's, each with the bolt

#### Scenario: A set that follows an earlier change

- **WHEN** a waiting proposal holds two changes, and its parts are set as of change 1
- **THEN** the rules refuse it under the rule that parts differ

#### Scenario: A unit in no part

- **WHEN** a waiting proposal adds two units, and its one part names only one of them
- **THEN** the rules refuse it under the rule that parts differ

#### Scenario: A part's bolts that its units are not in

- **WHEN** a waiting proposal makes two bolts with a unit in each, and a part that holds one unit names both bolts
- **THEN** the rules refuse it under the rule that parts differ

#### Scenario: Two parts of one owner

- **WHEN** a waiting proposal's parts are set with two parts of member A
- **THEN** the rules refuse it under the rule that parts differ

#### Scenario: A set beside work

- **WHEN** one bolt of a waiting proposal is work, and its parts are set once with the units of that bolt and once without them
- **THEN** the rules take both, and the proposal's parts hold what still waits

### Requirement: Work that no part names is in the part of no owner

The parts of a proposal, as its change M leaves it, SHALL be those of its newest parts set at or before M, each with its units that still wait. A unit that waits and that no part names SHALL be in the part of no owner, so a proposal with no parts set has one part of no owner. A part SHALL hold the bolts that its units are in, and a part with no unit SHALL be no part.

#### Scenario: A proposal with no parts set

- **WHEN** a proposal is made with no parts set, and a member approves its part of no owner, naming each unit that it adds, changes or moves
- **THEN** the rules take it, and the plan changes as a whole yes would change it

#### Scenario: A unit that a change joins

- **WHEN** a waiting proposal's parts are member A's alone, and a change then changes the points of a queued unit that the proposal did not touch
- **THEN** the proposal has A's part and a part of no owner, which holds that unit

### Requirement: A part's answer names a part of the proposal and its units

Where the proposal, as the change that a part's answer read leaves it, has no part of the answer's owner, the rules SHALL refuse the answer under the rule that a part is unknown, but SHALL take a send back that names the part's hash. A part's yes SHALL name only units that the part then adds, changes or moves, with the claims that it gives them, and a part's send back or drop SHALL name none, else the rules SHALL refuse it under the rule that an answer's units differ.

#### Scenario: A part that the proposal does not have

- **WHEN** a waiting proposal's parts are member A's and member B's, and a member approves the part of member C
- **THEN** the rules refuse it under the rule that a part is unknown

#### Scenario: A send back of a part that is gone

- **WHEN** a member reads member A's part, which has a yes, a parts set then names the part's owner as member C, and the member's send back of A's part names the hash that they read
- **THEN** the rules take it, and once the first parts set is written again, A's part is sent back

#### Scenario: A yes that names another part's unit

- **WHEN** a member approves member A's part, naming a unit of member B's part beside each unit of A's part
- **THEN** the rules refuse it under the rule that an answer's units differ

### Requirement: A yes stands for a bolt while the bolt is as it read it

A yes of a part for a bolt that is not work yet SHALL stand while the bolt, each of its units and the parts that hold them are as it read them. A part SHALL be approved while a yes of it stands for each of its bolts, sent back while a send back that no yes for all of it followed stands, and SHALL wait on a member otherwise. A send back SHALL stand while the part has the hash that it read. A yes that a later send back or drop took away SHALL never stand again.

#### Scenario: A yes kept through another owner's new work

- **WHEN** member A's part is approved at change 0 for a bolt that also waits for member C's yes, and new work for member B then joins the proposal in another bolt with a new parts set
- **THEN** A's part stays approved, and B's part waits

#### Scenario: A yes undone by a change to its part

- **WHEN** member A's part is approved at change 0 for a bolt that is also in member B's part, and a change then sets the points of a unit of A's part
- **THEN** A's part waits on a member

#### Scenario: A yes undone by another parts set at the same change

- **WHEN** member A's part is approved, a second parts set at the same change then puts a unit of member B's part in the same bolt into A's part, and a member approves the rest of B's part
- **THEN** A's part waits on a member, and the plan stands as it stood

#### Scenario: A second answer of one part

- **WHEN** member A's part is approved for a bolt that is also in member B's part, and a member then sends it back
- **THEN** the rules take both, and A's part is sent back

#### Scenario: One bolt approved of a part that was sent back

- **WHEN** a part of two bolts is sent back, and a member then approves one of them
- **THEN** that bolt is work, and the part, with the other bolt, is sent back still

### Requirement: A send back takes away each yes before it

A part's send back SHALL take away each yes before it that has made no work yet, whoever gave it and whichever part it is for. Those bolts SHALL wait on a member again, and SHALL take a new answer at once. What is work SHALL stay work. A yes SHALL take away no other part's answer.

#### Scenario: A yes taken back under another owner's name

- **WHEN** a proposal has one bolt with member A's part with unit U1 and member B's part with unit U2, A's part is approved, a parts set at the same change names the owner of U1 as member C, a member sends C's part back, the first parts set is written again, and B's part is approved
- **THEN** A's part waits on a member, and the plan stands as it stood

#### Scenario: A yes taken back under another unit's id

- **WHEN** member A's part of unit U1 is approved in a bolt that is also in member B's part, unsigned changes drop U1 and add U9 with the same content, a member sends back the part that holds U9, more changes drop U9 and add U1 as it was, and member B's part is approved
- **THEN** A's part waits on a member, and the plan stands as it stood

#### Scenario: A unit in two owners' parts

- **WHEN** a unit is in member A's part and in member B's part, and a member approves the one and then the other
- **THEN** both yeses stand, and the proposal is approved

#### Scenario: A send back beside work

- **WHEN** one bolt of a proposal is work, a second has one of the two yeses that it needs, and a member sends a part back
- **THEN** the first bolt stays work and its units go on, and the second has no yes and can take one at once

### Requirement: A drop takes away each yes that does not stand and each for a unit that it drops

A part's drop SHALL take away each yes that does not stand at that moment, and each yes of a part for a bolt where the two parts share a unit that it drops. Every other yes SHALL stay, and SHALL stand for its bolt as the drop leaves it.

#### Scenario: A member who drops the rest

- **WHEN** a waiting proposal has the parts of members A, B and C, B's part is approved, and A approves A's part and then drops C's part
- **THEN** both yeses stand, and the plan holds the work of A's and B's parts and not C's

#### Scenario: A drop of a unit in two parts

- **WHEN** a unit is in member A's part and in member B's part, beside another unit of A's in the same bolt, A's part is approved, and a member drops B's part
- **THEN** the unit is out of the proposal, A's part waits on a member with its other unit, and the plan stands as it stood

### Requirement: A bolt becomes work once each part that it is in has a yes for it

A part's yes or drop SHALL make work, in one step, of each bolt and each unit with no bolt that then has a standing yes of every part with a unit in it, and that waits for no bolt without one. The rules SHALL apply all of them as the proposal leaves them, or none. Where they do not apply to the plan as it stands, the rules SHALL refuse the answer and change nothing. An answer that makes no bolt work SHALL change no plan.

#### Scenario: The first of two yeses

- **WHEN** a waiting proposal has member A's and member B's parts, each with a unit in one bolt, and a member approves A's part
- **THEN** the rules take it, the plan stands as it stood, and the proposal waits on B's part

#### Scenario: The last yes

- **WHEN** a waiting proposal has member A's and member B's parts, A's part is approved, and a member then approves B's part
- **THEN** the rules take it, the plan holds each bolt and unit of both parts as the proposal leaves them, and the proposal is approved

#### Scenario: A last yes after a unit has started

- **WHEN** a waiting proposal has member A's and member B's parts in one bolt, A's part, which moves a queued unit, is approved, the unit then starts, and a member approves B's part
- **THEN** the rules refuse the yes under the rule that a unit is not queued, and the plan and the proposal stand as before the yes

#### Scenario: A yes whose other part changed

- **WHEN** a waiting proposal has member A's and member B's parts in one bolt, A's part is approved at change 0, a change then sets the points of a unit of A's part, and a member approves B's part at change 1
- **THEN** the rules take it, the plan stands as it stood, and the proposal waits on A's part

#### Scenario: Two owners' bolts

- **WHEN** a waiting proposal has member A's part with a bolt of its own, member B's part with a bolt of its own, and a third bolt with a unit of each, and a member approves A's part
- **THEN** A's own bolt is work, and the third bolt and B's own wait on B's part

### Requirement: An answer or a change that names an older proposal is refused

A `v1.ProposalAnswered`, a `v1.ProposalPartAnswered` and a `v1.ProposalChanged` each name the proposal by its hash as their maker read it, and a part's answer the part by its own. The rules SHALL refuse one whose hash is not that of the proposal, or of the part, as it stands, or for a part's yes as the change that it read left it, under the rule that a proposal changed since, but for a part's send back. An event of these names that lacks a hash SHALL be refused as unreadable, naming the field.

#### Scenario: A yes after a change

- **WHEN** a member reads a waiting proposal, a bolt of it changes, and the member's yes for that bolt names the hash that the proposal had
- **THEN** the rules refuse the yes under the rule that a proposal changed since, and the proposal waits

### Requirement: A yes has read each no before it, and a drop each parts set too

The rules SHALL keep, for each proposal, the number in the store's order of its newest part's send back or part's drop that they took, and that of its newest parts set, whether or not each still stands. They SHALL refuse a part's yes whose `read_up_to` names a lower number than the first, and a part's drop that names a lower one than either, under the rule that a proposal changed since. Another member's yes SHALL refuse none.

#### Scenario: A yes that a send back overtook

- **WHEN** a member reads a waiting proposal of member A's and member B's parts, another member's send back of B's part is taken, and the first member's yes to A's part, which read the store before the send back, comes after it
- **THEN** the rules refuse the yes, A's part waits, and a yes that read the send back is taken

#### Scenario: A yes after another member's yes

- **WHEN** a member reads a waiting proposal of two parts, another member's yes to the other part is taken, and the first member's yes, which read the store before it, comes after it
- **THEN** the rules take it, and the proposal is approved

#### Scenario: A last drop that a change to no part overtook

- **WHEN** member A's part is approved, a member reads member B's part, the last that waits, a change then renames an open bolt that no part holds, and the member's drop of B's part names the hashes that they read
- **THEN** the rules refuse the drop under the rule that a proposal changed since, and the bolt keeps its name

### Requirement: A part's send back leaves the proposal waiting

A part's send back SHALL leave the proposal waiting and the plan as it stood. Each repository that the proposal covers SHALL stay in the proposal.

#### Scenario: One part sent back

- **WHEN** a waiting proposal has member A's and member B's parts in one bolt, A's part is approved, a member sends B's part back, and a new proposal for one of the proposal's repositories is then made
- **THEN** the rules take the send back, A's part waits on a member, B's part is sent back, and the rules refuse the new proposal under the rule that a repository waits

### Requirement: A drop takes its part's units out of the proposal

A part's drop SHALL take each unit of the part that waits out of the proposal. The plan SHALL get no unit that such a part adds, and SHALL keep each unit that it changes, moves or drops as it holds it. A yes SHALL make a new bolt only where a unit goes into it. The rules SHALL refuse a drop where a unit that stays in the proposal waits for a unit that the drop takes out. What is work already SHALL stay.

#### Scenario: One part dropped and one approved

- **WHEN** a waiting proposal's member A's part makes a bolt with one unit, member B's part makes another bolt with one unit, A's part is approved and B's part is then dropped
- **THEN** the rules take the drop, the plan holds A's bolt and unit and neither B's bolt nor B's unit, and the proposal is approved

#### Scenario: Each part dropped

- **WHEN** a waiting proposal has member A's and member B's parts, A's part is dropped, and a member then drops B's part
- **THEN** the rules take it, the plan stands as it stood, and the proposal is dropped

#### Scenario: A unit that waits for a dropped part's unit

- **WHEN** a unit of member A's part waits for a unit of member B's part in their one bolt, A's part is approved, and a member drops B's part
- **THEN** the rules refuse the drop under the rule that a wait is unknown, and the plan and the proposal stand as before the drop

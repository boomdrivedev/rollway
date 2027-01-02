# browser-rules Specification

## Purpose
Rollway's rules built for the browser: the WebAssembly module that the page and the cloud run, the JSON text that it takes and gives, and its answers held to the answers of the machine's build.

## Requirements

### Requirement: The rules build as a WebAssembly module that speaks JSON text

Rollway's rules SHALL build from the same source for the machine and as a WebAssembly module for a JavaScript host. The module's `judge` SHALL take the plan and its proposals as they stand, and one act, each as JSON text, and SHALL give its verdict as JSON text, in the form that the machine's build gives. Beside the plan that a removal leaves, the verdict SHALL name in `closed_bolts` each bolt that closed with it, by its id, repository and name, and SHALL leave the field out where none did.

#### Scenario: The module names a bolt that a removal closed

- **WHEN** a JavaScript host gives `judge` the removal of a bolt with which the one unit of another bolt goes
- **THEN** the verdict's `closed_bolts` names the other bolt and not the removed one

#### Scenario: The module judges an act

- **WHEN** a JavaScript host loads the module and gives `judge` a plan with an open bolt and the JSON text of a move of that bolt to the head of its line
- **THEN** `judge` gives JSON text whose verdict takes the move, with the bolt first in the line of the plan that it gives

### Requirement: The module folds a store's events by their numbers

The module's `judge_at` SHALL judge an act as `judge` does, given its number in the store's order, and the standing that it leaves SHALL keep that number where a later act is held to it: an elaboration's `last_event`, a unit's `waits_set` and a proposal's `must_read`. Whoever folds a store's events SHALL call it, and `judge` SHALL say so. A number that is no whole number from 1 to 9007199254740991 SHALL be thrown as an `Error` that says so.

#### Scenario: An answer over a folded standing

- **WHEN** a JavaScript host folds an elaboration's proposal with `judge_at` as event 7, and a member's answer is made over the standing that it leaves
- **THEN** that standing gives the elaboration `last_event` 7, and `judge_at` takes the answer as event 8

#### Scenario: A number that is none

- **WHEN** `judge_at` is given 0, 1.5 or no number
- **THEN** it throws an `Error` that names the numbers that it takes

### Requirement: An act is an event of Rollway's store as its log holds it

The JSON text of an act SHALL be an event of version 1 of Rollway's store as its log holds it: the event's `name`, such as `v1.BoltApproved`, `v1.ProposalChanged` or `v1.BoltOwnerSet`, and its `args`. The rules SHALL read the arguments that they judge, a proposal's hash among them. The module's `judge` SHALL judge an event alike whatever the others hold, such as its notes and time. It SHALL check no signature, and SHALL read only of a bolt's move whether it has one.

#### Scenario: A change with its signature and its time

- **WHEN** a change to a waiting proposal is judged once with its `signature`, `place` and `at` and once without them
- **THEN** the two verdicts are equal

#### Scenario: An approval with its signature and its time

- **WHEN** an approval of a manual bolt is judged once with its `signature` and `at` and once without them
- **THEN** the two verdicts are equal, and each takes the approval

#### Scenario: A bolt's owner with another branch and time

- **WHEN** a `v1.BoltOwnerSet` of an open bolt is judged once with one `branch` and `at`, and once with another `branch` and `at`
- **THEN** the two verdicts are equal

#### Scenario: The module judges a bolt's owner

- **WHEN** a JavaScript host gives the module's `judge` a plan with an open bolt and the JSON text of a `v1.BoltOwnerSet` of that bolt
- **THEN** `judge` gives JSON text whose verdict takes the act, with the bolt's owner in the standing that it gives

#### Scenario: A part's answer with its notes, signature and time

- **WHEN** a `v1.ProposalPartAnswered` of a waiting proposal's one part is judged once with one `notes`, `signature` and `at`, and once with others
- **THEN** the two verdicts are equal

#### Scenario: The module judges a part's answer

- **WHEN** a JavaScript host gives the module's `judge` a standing whose waiting proposal has two parts, and the JSON text of a yes of one of them
- **THEN** `judge` gives JSON text whose verdict takes the act, with the part's yes in the standing that it gives and the plan as it stood

### Requirement: The module makes and checks a signed act

The module SHALL give `made_act`, which makes an act's arguments and the text that its member signs from a standing, the act's own fields and what its maker read, and `check_act`, which checks an act's arguments against the standing and the log before it and gives its hash and its signed text. Each act of the form `rollway-act/1` SHALL be one that both take. Both SHALL be the functions that the command line calls. Neither checks the signature, which `judge_event` does.

#### Scenario: An act made and checked in a JavaScript host

- **WHEN** a JavaScript host makes an answer with `made_act`, and gives it to `check_act` with the same standing and log
- **THEN** the check takes it, and gives the same signed text

### Requirement: The module refuses to make an act that holds a secret

The module's `made_act` SHALL refuse, before any other look at the act's own fields, a text of them that holds what looks like a key or a password, by weir's forms alone (`a-capability-is-built-once-in-the-context-responsible-for-it`). In a field that holds an identifier or a name of a repository, a long run of mixed characters SHALL be none.

#### Scenario: Another refusal

- **WHEN** `made_act` is given a standing that does not read
- **THEN** the `Error` has no `secret`

### Requirement: The module's refusal for a secret names its place

The `Error` of that refusal SHALL say "This looks like a key or a password, so it isn't kept. Take it out and send again.", and it alone SHALL have `secret`: `field`, the JSON Pointer in the act's own fields, `line`, from 1, `from` and `to`, the letters of the field's text that hold it, as JavaScript's `slice` counts them, and `form`, the form's name. No part of the value SHALL stand in the `Error` (`no-tool-repeats-a-secret-or-a-private-name`).

#### Scenario: A secret in the notes of an answer

- **WHEN** a JavaScript host gives `made_act` an answer whose notes hold, on their second line and behind letters of two UTF-16 units, a made-up token, a mixed run or a private key
- **THEN** it throws an `Error` whose `secret` names `/notes`, line 2 and the form, `slice` of the notes by `from` and `to` is the secret, and no eight letters of the secret stand in the `Error`

### Requirement: The module looks for a secret in what is about to be sent

The module SHALL give `secret_in`, which takes any JSON text and gives the place of the first secret in it, in the form of `made_act`'s `secret`, or undefined. It SHALL pass over an event's `signature`. The page can ask it of words that no `made_act` takes, and the cloud of an event that it is asked to store and does not hold.

#### Scenario: A signed event

- **WHEN** a JavaScript host gives `secret_in` each event of the published example of a signed answer
- **THEN** it gives undefined

### Requirement: What a store holds already is never refused for a secret

No reading and no judging of the rules SHALL look for a secret, so that an event of a store's log reads and counts as it did.

#### Scenario: An old answer whose notes hold a secret

- **WHEN** the module's `judge` is given a yes whose notes hold a made-up token
- **THEN** it takes the yes, with the answers that it gives for other notes

### Requirement: The module gives what a yes starts

The module SHALL give `starts`, which takes an elaboration as its card shows it and the accepts of intents that count. It SHALL give the text that is hashed, its digest, and each intent of the elaboration that no accept holds with that digest. A text with one of `questions` and `answers` and not the other, or with no intent, SHALL be refused.

#### Scenario: The table of examples in a JavaScript host

- **WHEN** a JavaScript host gives `starts` each example of `crates/rules/tests/starts/cases.json` with no accept
- **THEN** it gives the example's text and digest, byte for byte, and each of the elaboration's intents as waited for

### Requirement: The module gives an elaboration's ids

The module SHALL give `first_elaboration`, the id of an intent's first elaboration on a drive, and `elaboration_launch`, the id of an elaboration's launch by the cause of its start. Both SHALL be the functions that the command line's rules hold.

#### Scenario: The launch of a published start in a JavaScript host

- **WHEN** a JavaScript host gives `elaboration_launch` the drive, the elaboration and the cause of the published example of `v1.ElaborationStarted`
- **THEN** it gives the example's `launch`

### Requirement: The module judges a store's event with its signature

The module SHALL give `judge_event`, which judges an event of a store with its signature, by the check that the command line makes. It SHALL give the verdict, the key's fingerprint, the member who signed, and the hash to keep as that member's last act. An act that does not count SHALL be refused under `act-not-counted`, and one that the ledger does not let anybody judge under `act-not-judged`, which says neither that it counts nor that it does not. Neither SHALL change the standing.

#### Scenario: A yes with other words than were signed

- **WHEN** a member's signed yes is judged as it was signed, and again with other notes
- **THEN** the first verdict takes it and names the member, and the second refuses it under `act-not-counted` and names no member

### Requirement: The caller of `judge_event` gives the store's place and the ledger

The caller of `judge_event` SHALL give the standing before the event, the drive, the event's number, the store's head at the number that the act says it read, and each member's last act. It SHALL give each key that the drive's ledger ever held for a member, with the entries that registered and revoked it, and the heads of the store that the ledger holds.

#### Scenario: A revoked key

- **WHEN** the ledger revoked a key after it held a head of the store of size 4, and an act numbered 5 that the key signed and that names its member's last act is judged
- **THEN** the verdict refuses it under `act-not-counted`, and names the act's hash as its member's last act

### Requirement: The module says what the caller of `judge_event` proves

The module's text SHALL say that the head comes from the caller's own tree and never from the event, that the heads are only those that the store's own object wrote and that the caller's own tree has, and that the keys are complete up to a head of the ledger that the caller checked.

#### Scenario: The text of the export

- **WHEN** the author of a caller reads the module's declaration of `judge_event`
- **THEN** it names each of the three, and what `incomplete` says where the keys are not complete

### Requirement: A caller says where its list of keys is not complete

The ledger's text SHALL always have `incomplete`: null, or why the ledger can hold more keys than the list. Where it says why, a key SHALL count only for the acts that the largest of the heads holds, and a later act by it, and an act by a key that the list lacks, SHALL be refused under `act-not-judged` with that reason.

#### Scenario: A list of keys that is not complete

- **WHEN** the caller's `incomplete` says that an entry of the ledger does not read, and an act by a key that the list lacks is judged
- **THEN** the verdict refuses it under `act-not-judged`, with those words

### Requirement: An event that does not read never stops the caller of `judge_event`

`judge_event` SHALL refuse an event that is not JSON, that lacks a field or that is no act, under `unreadable`, with why. It SHALL throw only where the standing, the place or the ledger cannot be read, a key of the ledger among them.

#### Scenario: One bad event in a log

- **WHEN** `judge_event` is given an event whose arguments do not read
- **THEN** it gives a verdict that refuses the event under `unreadable`, with a null last act, and throws nothing

### Requirement: Text that the rules cannot read is refused with its reason

The rules SHALL refuse text that is not JSON, an event that is no act on the plan or a proposal, and an act or a plan that lacks a field the rules read, each with words that say why. Each reading SHALL refuse a standing that it cannot read in the same way. The module SHALL throw an `Error` with those words, and the machine's build SHALL give them as an error.

#### Scenario: An event of no act

- **WHEN** the module's `judge` is given a `v1.UnitRenamed` event, which no version of Rollway's store holds
- **THEN** it throws an `Error` whose words say that the event is no act on the plan or a proposal

#### Scenario: An elaboration's event

- **WHEN** the module's `judge` is given a `v1.ElaborationProposed` event and a standing with no next elaboration
- **THEN** it gives JSON text whose verdict takes the act, with the elaboration waiting in the standing that it gives

#### Scenario: A standing that the readings cannot read

- **WHEN** the module's `proposed` and its `part_standings` are each given a standing that lacks its `proposals`
- **THEN** each throws an `Error` whose words say that the standing cannot be read, and name the field that it lacks

### Requirement: The module answers each case as the machine's build does

Each case of the rules' table of cases SHALL be judged by the machine's build, whose answer its snapshot holds, and by the WebAssembly module, built for size by `crates/rules/build-wasm.sh`, whose answer SHALL equal the snapshot's. The module that a version carries SHALL be one that passed this.

#### Scenario: Each case in both builds

- **WHEN** the module that `crates/rules/build-wasm.sh` builds for size judges each case of the table in bun
- **THEN** each answer equals the answer that the case's snapshot holds

### Requirement: The module is built for size

`crates/rules/build-wasm.sh` SHALL build the module optimised for size and with no debug data, and SHALL run wasm-opt for size over the module that wasm-bindgen writes. The module SHALL hold no custom section: no debug data, no names, no producers and no target features. The command line's build SHALL stay optimised for speed.

#### Scenario: No custom section

- **WHEN** `rules:test` builds the module with `crates/rules/build-wasm.sh` and bun reads the module's bytes
- **THEN** the module holds no custom section

#### Scenario: A module that holds a custom section

- **WHEN** `rules:test` reads, in bun, a module that holds one custom section named `name`
- **THEN** the reader of custom sections finds that section, so a module that holds one fails the test

### Requirement: The module reads each proposal as its changes leave the plan

The module's `proposed` SHALL take a standing as JSON text and SHALL give JSON text of a list with one entry for each proposal of the standing, in the standing's order. Each entry SHALL hold the proposal's id as `proposal`, its `repositories` and its `state`, its last change as `changes`, 0 for a proposal with no change, and as `bolts` and `units` the bolts and units that the machine's build reads for the proposal at that change.

#### Scenario: A changed proposal

- **WHEN** a JavaScript host gives the module's `proposed` a standing whose one proposal has one change, the rename of one of its units
- **THEN** `proposed` gives JSON text of one entry, which names the proposal, holds 1 as its `changes` and holds that unit under its new name

#### Scenario: A standing with no proposal

- **WHEN** a JavaScript host gives the module's `proposed` and its `part_standings` a standing that holds no proposal
- **THEN** each gives JSON text of an empty list

### Requirement: The module gives what each proposal offers the milestones

Each entry of `proposed` SHALL hold as `milestones` what the proposal offers the drive's milestones at its last change, and as `left_out` each of its places whose milestone was reached or dropped since, which its yes leaves out, or left out.

#### Scenario: A place in a reached milestone

- **WHEN** a JavaScript host gives `proposed` a standing whose waiting proposal offers places in an open milestone and in a reached one
- **THEN** the entry holds both places in `milestones`, and the second alone in `left_out`

### Requirement: The module says what is left of each milestone

The module's `milestones` SHALL take a standing and a list of the ids of the targets that the caller found met, each as JSON text. It SHALL give the JSON text of a list of the milestones that are not dropped, in the drive's order, each with its `state`, how many targets are `left`, and each target with whether it is `met`. A target in words SHALL be met once it has ended, and each target of a reached milestone SHALL be.

#### Scenario: A milestone with none left

- **WHEN** a JavaScript host gives `milestones` an open milestone whose target in words has ended, and names its other target as met
- **THEN** it gives the milestone as `open` with 0 `left`

### Requirement: The module says what each proposal changes of the plan

Each entry of the module's `proposed` SHALL hold, beside its `bolts` and `units`, one entry of `unit_changes` for each unit that the proposal touches and one of `bolt_changes` for each bolt that it makes, names, puts a unit in or takes one from (`a-bolt-plans-change-is-computed-by-code`). Once an answer ends the proposal, each entry SHALL stay as that answer found it, however the plan goes on.

#### Scenario: A bolt in work that gets more, less and other work

- **WHEN** a JavaScript host gives the module's `proposed` a waiting proposal that adds a unit of 3 points to an open bolt, changes one from 2 points to 3 and drops one, where two other units of the bolt are in work, one has merged and one was dropped before
- **THEN** the bolt is changed with 4 more points and the two units in work that stay, the changed unit gives its words and its 2 points before, and the dropped unit is dropped

#### Scenario: The same proposal after its yes

- **WHEN** the module's `judge` takes a yes of that proposal, and the plan it leaves goes on
- **THEN** `proposed` gives the same `bolt_changes` and `unit_changes` as before the yes

#### Scenario: A moved unit

- **WHEN** a waiting proposal's change moves a unit from one open bolt to another
- **THEN** the unit is changed and names the bolt that it came from, both bolts are changed, the unit's points count in the second alone, and the first names the second as where one unit moves to

### Requirement: The module says how each changed unit was

A unit's entry of `unit_changes` SHALL say whether the unit is new, changed or dropped, a moved one being changed. It SHALL give the unit as the plan held it before the proposal, and the bolt that a moved one came from.

#### Scenario: A changed unit and a new one

- **WHEN** a JavaScript host gives the module's `proposed` a proposal that changes the words of one unit and adds another
- **THEN** the first unit's entry is changed and gives its words before, and the second's is new and gives none

### Requirement: The module says what each touched bolt gets

A bolt's entry of `bolt_changes` SHALL say whether the bolt is new, changed or only named. It SHALL give its name and goal before, the points that it gets, each of its units in work that the proposal leaves as it is, null where that is not known, and each bolt that units of it move to, with those units.

#### Scenario: A bolt that the proposal only names

- **WHEN** a JavaScript host gives the module's `proposed` a proposal that names an open bolt and changes neither it nor a unit of it
- **THEN** the bolt's entry is only named, with no more points

### Requirement: The module gives a bolt's points only where it gets some

The points that a bolt gets SHALL be those of its new units and of the units that move to it, with what its other changed units gained. A unit dropped or moved away SHALL take nothing off. Where the bolt gets none, or nothing says how many a changed unit had, its entry SHALL give null and never 0.

#### Scenario: A bolt with only dropped work

- **WHEN** a JavaScript host gives the module's `proposed` a proposal that only drops a unit of an open bolt
- **THEN** the bolt's `more_points` is null

### Requirement: The module says why a unit is dropped only where it is known

Where a rule that a dropped unit names was replaced, the unit's entry of `unit_changes` SHALL give that rule and the one that replaced it, each by its name and version. A rule was replaced where the host gives the module's `proposed`, as its second text, that another rule or a newer version replaced it, or where the proposal newly gives another version of it to a unit that it adds, changes or moves. Else the entry SHALL give null, and a host SHALL be able to leave the second text out.

#### Scenario: A rule that another replaced

- **WHEN** a JavaScript host gives `proposed` a proposal that drops a unit, and the text that another rule replaced the unit's rule
- **THEN** the unit's entry gives both rules, and without that text it gives null

### Requirement: The module gives each proposal's repositories and state as the rules left them

Each entry of the module's `proposed` SHALL hold as `repositories` the repositories that the standing holds for the proposal, in the standing's order, and SHALL derive none from the proposal's bolts and units. It SHALL hold as `state` where the proposal stands, `waiting`, `approved`, `sent-back` or `dropped`, as the rules left it at the last act that they took on it, and SHALL compute no state of its own.

#### Scenario: A proposal that covers a repository it holds no work in

- **WHEN** a JavaScript host gives the module's `proposed` a standing whose proposal covers two repositories, and whose bolts and units are all of one of them
- **THEN** `proposed` gives JSON text whose entry holds both repositories as its `repositories`, in the standing's order

#### Scenario: A proposal that lacks its repositories

- **WHEN** a JavaScript host gives the module's `proposed` and its `part_standings` a standing whose proposal lacks its `repositories`
- **THEN** each throws an `Error` whose words say that the standing cannot be read, and name `repositories`

#### Scenario: The state that each answer leaves

- **WHEN** a JavaScript host gives the module's `proposed` the standing that the module's `judge` leaves at an answer to a proposal
- **THEN** the entry's `state` is `waiting` after a yes of one part beside a part that waits, `approved` after the last yes of its parts, `dropped` after the drop of its last part, and `sent-back` after a send back of the whole proposal

#### Scenario: A part sent back

- **WHEN** a JavaScript host gives the module's `proposed` the standing that the module's `judge` leaves at a send back of one part of a proposal beside a part with a yes
- **THEN** the entry's `state` is `waiting`, as the rules leave the proposal, and the module's `part_standings` gives that part as `sent-back` and the other part as `waiting`, its yes taken away

### Requirement: The module reads where each part of each proposal stands

The module's `part_standings` SHALL take a standing as JSON text and SHALL give JSON text of a list with one entry for each proposal of the standing, in the standing's order. Each entry SHALL hold the proposal's id as `proposal`, its last change as `changes`, and as `parts` each part at that change with its state, its newest answer and whether that answer stands, as the machine's build reads them.

#### Scenario: A yes beside a part that waits

- **WHEN** a JavaScript host gives the module's `part_standings` a standing whose waiting proposal has two parts, one of them with a yes
- **THEN** `part_standings` gives JSON text whose one entry holds that part as approved with its yes standing, and the other part waiting with no answer

#### Scenario: A yes that no longer stands

- **WHEN** a JavaScript host gives the module's `part_standings` a standing whose waiting proposal has a part with a yes, followed by a change to that part's unit
- **THEN** `part_standings` gives JSON text whose entry holds that part waiting, with its yes as its newest answer and the answer not standing

### Requirement: The module reads whom each proposal counts for

The module's `owners` SHALL take a standing, the entries of Boom's log on intents, the intents that claims name in Boom, and the drive's ledger, each as JSON text. It SHALL give the JSON text of a list with one entry for each proposal, `{ "proposal", "changes", "owner", "parts" }`, each part `{ "part", "owner", "intents" }` with each intent's own owner, as the machine's build reads them.

#### Scenario: Boom's log that does not read

- **WHEN** a JavaScript host gives `owners` a log whose entry lacks its `signed`
- **THEN** it throws an `Error` whose words name Boom's log

### Requirement: An intent's owner is the member who signed the yes that put it in progress

An intent's owner SHALL be the member for whom the ledger holds the key whose signature verifies, in Boom's namespace, on the first counted entry that put the intent in progress: a person's accept of a version of it, or a person's own version. Where that member is not known, the intent SHALL have no owner, whoever signed a later act on it.

#### Scenario: An agent's intent that a member accepted

- **WHEN** a proposal's one part, of no member, names an intent that an agent proposed and member A accepted, and member B signed a later version of it
- **THEN** `owners` gives A as the owner of the proposal, of its part and of the intent

#### Scenario: A key of no known member

- **WHEN** the ledger holds the key that signed the yes for no member, or the signature does not verify
- **THEN** `owners` gives no owner

### Requirement: A proposal and its parts take the owner of their intents

A part's intents SHALL be those that it names, else those of its units' claims. A part's owner SHALL be the one owner of its intents, or the member whose part it is where one of its intents is theirs. A proposal's owner SHALL be the one owner of its parts. Where an owner is not known or several differ, `owner` SHALL be null, and the work counts for each member.

#### Scenario: A part for each of two intents

- **WHEN** a proposal has a part for the intent of A and a part for the intent of B
- **THEN** `owners` gives A and B each as the owner of their part, and no owner of the proposal

### Requirement: The module keeps which event put work in the plan

The standing that `judge_at` and `judge_event` leave SHALL hold the event's number as `entered_event` on each bolt and each unit that the act puts in the plan. By it `due` SHALL give the work of all repositories in the order of their yeses.

#### Scenario: Two yeses folded

- **WHEN** a JavaScript host folds the yes of a bolt of `acme/zephyr` as event 3 and that of a bolt of `acme/atlas` as event 4, and asks what is `due`
- **THEN** the start of the bolt of `acme/zephyr` comes first

### Requirement: The module gives what is due of a plan

The module's `due` SHALL take a standing and a list of what is known of its bolts' places, each `{ "bolt", "stage", "head_commit" }`, as JSON text, and SHALL give the JSON text of a list, in the order in which each is done: `{ "start_bolt": <id> }`, `{ "start_unit": <id> }`, `{ "request_merge": <id> }` or `{ "cancel_merge": <id> }`. A `stage` SHALL be `branch-created`, `merge-requested`, `merge-failed`, `merged` or `dropped`.

#### Scenario: A bolt whose units have ended

- **WHEN** a JavaScript host gives `due` a bolt with one merged and one dropped unit, its place at `branch-created`
- **THEN** `due` gives `[{ "request_merge": <the bolt's id> }]`

#### Scenario: A stage that is not known

- **WHEN** a JavaScript host gives `due` a place whose `stage` is `landed`
- **THEN** it throws an `Error` whose words name the stages

### Requirement: The module holds back a unit that waits for planning

A host SHALL be able to give `due` a third text, a list of the amendments of ended tries, each `{ "launch", "amendment" }` with the event's whole `amendment`. A unit that waits for planning by one of them SHALL NOT be due. Where the host leaves the text out, the `amended` of its standing SHALL stand, by which `judge` and `judge_event` refuse the unit's start too.

#### Scenario: A unit that is tried again after an amendment

- **WHEN** a JavaScript host gives `due` a queued unit whose ended try had an amendment that replaced a version which the unit names
- **THEN** `due` gives no `start_unit` of it, and gives it once the plan names the newer version

### Requirement: The module gives the brief of a unit's launch

The module's `unit_brief` SHALL take a standing as JSON text, the id of a unit and the id of the launch's drive, and SHALL give the brief of the unit's launch as the machine's build gives it, in Markdown. It SHALL also take, where a host gives it, the JSON text of the intents of the unit's claims as Boom holds them, a list of `{ "intent", "words" }`. Where the plan holds no such unit it SHALL throw an `Error` that names the id.

#### Scenario: A unit that the plan does not hold

- **WHEN** a JavaScript host gives `unit_brief` the id of no unit of the standing
- **THEN** it throws an `Error` whose words hold that id

### Requirement: The module reads each case of the readings as the machine's build does

Each case of the rules' table of the readings' cases SHALL be read by both readings of the machine's build, whose two answers the case's two snapshots hold, and by the WebAssembly module's `proposed` and `part_standings`, built for size by `crates/rules/build-wasm.sh`, whose answers SHALL equal the snapshots'.

#### Scenario: Each reading's case in both builds

- **WHEN** the module that `crates/rules/build-wasm.sh` builds for size reads each case of the readings' table in bun
- **THEN** the answer of `proposed` and the answer of `part_standings` each equal the answer that the case's snapshot of that reading holds

### Requirement: The module judges the amendments of an attempt

The module's `amendments` SHALL take the text of one attempt's records and the text of the drive's ledger, in the form that `judge_event` takes, and SHALL give the JSON text of a list with one answer for each amendment judged: `amendment_id`, `answer` as `hand_over`, `wait` or `refuse`, `reason` as one reason of the published answer or null, and `words` or null. A text that does not read SHALL be thrown as an `Error` that names it.

#### Scenario: The cases of the machine's build

- **WHEN** bun gives `amendments` each case of the rules' table of amendments
- **THEN** each answer is the JSON that the machine's build gives, and each refused text throws the machine's words

#### Scenario: A reason that the cloud publishes

- **WHEN** a case refuses an amendment
- **THEN** its `reason` is one of `landed`, `ended`, `follows`, `claims` and `made_by`

### Requirement: The caller of `amendments` proves the records that it gives

The module's documentation SHALL say what a caller proves of the records that it gives to `amendments`: that they come from the drive's own stores and never from an amendment, that the planning runs are those that the caller itself gave to a host, that Boom's versions are as Boom's own judge gives them, and that an amendment which was answered before is left out, by the caller or by the drive before it joined an account.

#### Scenario: The records of a case

- **WHEN** each case of the table names its planning runs, its versions and its accepts apart from its amendments
- **THEN** a case whose amendment alone claims what the records do not hold is refused or waits

### Requirement: The caller of `amendments` stops where one is not kept

The module's documentation SHALL say that the caller hands over in the order of the answers and stops at the first that is not kept. It SHALL say that after an answer of `not_kept` the caller asks again for the rest, without that amendment and with those that were kept as taken.

#### Scenario: The first of three left out

- **WHEN** bun gives `amendments` a case that leaves out an amendment which was not kept, with a later one that follows it and a good one that follows none
- **THEN** the first is refused with `follows` and the second is handed over, as the machine's build answers

### Requirement: The module says what an attempt rests on

The module's `rests_on` SHALL take the JSON text of a unit's `claims`, the attempt's `amendments` and the ids in `refused`, and SHALL give the JSON text of `claims` and `last`, the id of the last amendment that counts or null. A text that does not read SHALL be thrown as an `Error` that names it.

#### Scenario: The cases of the machine's build

- **WHEN** bun gives `rests_on` each case of the rules' table
- **THEN** each answer is the JSON that the machine's build gives, and each refused text throws the machine's words

### Requirement: The module gives what came into each proposal since it was made

The module's `since_made` SHALL take a standing and, for each proposal, the numbers of its changes that a member signed, each as JSON text. It SHALL give the JSON text of a list with one entry for each proposal, in the standing's order: its id as `proposal`, its last change as `changes`, the mark of each unit, `added` or `changed`, as `marks`, and each unit taken out as `taken_out`, by the rule that marks the command line's sheet. An answered proposal SHALL have no mark.

#### Scenario: A proposal that a draft and a member changed

- **WHEN** a JavaScript host gives `since_made` a standing whose waiting proposal had a unit added, one reworded and one taken out by unsigned changes, and one unit's points set by a signed change
- **THEN** the entry marks the first as `added` and the second as `changed`, holds the third in `taken_out`, and has no mark for the fourth

#### Scenario: An answered proposal

- **WHEN** a JavaScript host gives `since_made` a standing whose one proposal was changed and then approved
- **THEN** its entry has no mark and no unit taken out

### Requirement: The module names each new bolt that taken-out units left empty

Each entry of `since_made` SHALL hold as `emptied_bolts` the id of each new bolt of a waiting proposal whose units were all taken out. The command line's sheet SHALL leave out the same bolts by the same function of the rules.

#### Scenario: The one unit of a new bolt taken out

- **WHEN** a JavaScript host gives `since_made` a standing whose waiting proposal makes a bolt whose one unit an unsigned change dropped
- **THEN** the entry's `emptied_bolts` holds that bolt's id

### Requirement: The module refuses to mark changes whose signer it was not told

`since_made` SHALL throw an `Error` whose words say why where a text cannot be read, and where the signed changes do not name a waiting proposal that has changes, with that proposal's id.

#### Scenario: A changed proposal that the signed changes do not name

- **WHEN** a JavaScript host gives `since_made` a standing whose waiting proposal has one change, and an empty list of signed changes
- **THEN** it throws an `Error` whose words hold that proposal's id

### Requirement: The module marks each case as the machine's build does

Each case of the table `crates/rules/tests/since` SHALL be read by the machine's build, whose answer its snapshot holds, and by the module's `since_made`, whose answer SHALL equal the snapshot's.

#### Scenario: Each case in both builds

- **WHEN** the module that `crates/rules/build-wasm.sh` builds reads each case of the table in bun
- **THEN** each answer equals the answer that the case's snapshot holds

### Requirement: The module takes the versions in force

A host SHALL be able to give `due` a fourth text, the list `newest` of `{ "claim", "in_force" }`, and SHALL get no `start_unit` of a unit that the rules then hold back. Where the host leaves it out, the `newest` of its standing SHALL stand, by which `judge` and `judge_event` refuse the start too. An entry without `in_force`, or with a field that the rules do not know, SHALL throw an `Error` whose words name the list.

#### Scenario: A queued unit whose rule was replaced

- **WHEN** a JavaScript host gives `due` a queued unit that was never tried, and a `newest` with a newer version in force for a rule of it
- **THEN** `due` gives no `start_unit` of it, and gives it once the plan names the version in force

#### Scenario: A list that says nothing of the unit's rule

- **WHEN** a JavaScript host gives `due` the empty list as `newest`, and a queued unit with a rule
- **THEN** `due` gives no `start_unit` of it

#### Scenario: The same answers from both builds

- **WHEN** the machine's build and the module's `due` each read a case of the table with `newest`
- **THEN** each gives the text that the case's snapshot holds

#### Scenario: An entry that does not read

- **WHEN** a JavaScript host gives an entry of `newest` with no `in_force`
- **THEN** `due` throws an `Error` whose words name the versions in force and the field

### Requirement: The module gives of a waiting proposal what still waits

For a proposal that waits, the module's `proposed`, `part_standings` and the readings beside them SHALL give only the bolts and units that still wait, and for one that ended all that it held, each as its own answer found it. A standing whose text has none of the fields that say what is work SHALL read as one of which nothing is work.

#### Scenario: One of three bolts is work

- **WHEN** a JavaScript host gives `proposed` and `part_standings` the standing that `judge` leaves at a yes for one of three bolts
- **THEN** each gives the other two bolts and their units, with the `state` `waiting`

#### Scenario: A yes for one bolt in the module

- **WHEN** the module's `judge` and the machine's build each judge the table of cases, those of a yes for some bolts among them
- **THEN** both give the same verdicts

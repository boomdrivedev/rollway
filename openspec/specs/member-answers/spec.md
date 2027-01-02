# member-answers Specification

## Purpose
How a member answers a waiting proposal with Rollway's commands, approving it, sending it back or dropping it, each answer signed by the member's own key and checked before Rollway records it, and which answers count.

## Requirements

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

### Requirement: An answered proposal's planning run waits on nobody

Once a proposal is answered whole, approved, sent back or dropped, the place of the planning run that made it SHALL be over in flume, and nothing of it SHALL wait on a person. The answer SHALL declare the place done. Where flume does not take that, the answer SHALL stand, and the next `rollway run` SHALL ask again.

#### Scenario: The place of an answered proposal's run

- **WHEN** a member answers a proposal that a planning run made, once while flume answers and once while it does not
- **THEN** the first answer declares the run's place done in flume, and the second is taken, says that the place is still open, and the next `rollway run` declares it done

### Requirement: The member reads the sheet before the key signs

Before the key is asked to sign, the command SHALL print the proposal's sheet, whose first line asks for the answer and whose units each name what they come after. Where the proposal then still waits on another part, it SHALL say so. With `--full` it SHALL also name each unit whose turn comes with the answer.

#### Scenario: A yes that starts work

- **WHEN** a member approves a proposal whose one part holds a unit that waits for nothing, while the resident runs
- **THEN** the words told before the signature hold the sheet, which asks whether to build the unit, and the answer, with no terminal, ends with `rollway run --follow`

### Requirement: The member reads which earlier units start with the yes

Where a yes makes work while no run is at work, and the run that takes it up also starts units that the plan held before and that the yes does not name, a line right above the sheet's question SHALL say `This also starts <n> units that you approved before:`, or `1 unit`, with the title of each. The JSON's `from_before` SHALL give each by its unit, its repository and its name.

#### Scenario: Two units from before

- **WHEN** nothing runs the plan, which holds two approved units that never started, and a member approves a proposal of three units
- **THEN** the words told before the signature open with `This also starts 2 units that you approved before: Mend the gate, sweep up.` and then the question, and the answer says `5 units start now, 2 of them from before.`

### Requirement: An answer names no earlier unit that its yes does not start

Where a run is at work, which starts the earlier units without the yes, or where the drive has the cloud, neither the words before the signature nor the answer SHALL speak of earlier units. They SHALL name no unit whose approval does not verify.

#### Scenario: A run at work

- **WHEN** a plan with two approved units that never started has a run at work, or its drive has the cloud, and a member approves a proposal of one unit
- **THEN** the words told open with the question, and the answer counts the one unit alone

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

### Requirement: A yes that drops a bolt gives the command that gives its place up

Where a yes takes the last work out of an open bolt that had started, and so drops it, the answer SHALL give the `flume drop` that gives up the place that the bolt's launch made, where that place still stands. It SHALL name no place that another launch made. Its JSON SHALL hold each such command in `give_up`. Rollway SHALL give up no place itself.

#### Scenario: A yes that drops a bolt with a place

- **WHEN** a member approves a proposal that drops the one unit of a bolt whose place flume holds, or moves it to another bolt
- **THEN** the bolt is dropped, and the answer names the bolt and the `flume drop` of its place

#### Scenario: A place that another launch made

- **WHEN** a member approves such a proposal, and the place of the bolt's name was made by another launch than the bolt's
- **THEN** the answer names no `flume drop`

### Requirement: A yes that drops a bolt stands whatever flume says

Where a yes drops a bolt that had started and flume does not say whether the bolt's place stands, the yes SHALL stand. The answer SHALL say so with flume's words, and SHALL give the `flume drop` of the place too.

#### Scenario: A yes while flume is away

- **WHEN** a member approves a proposal that drops a bolt that had started, and flume gives no answer
- **THEN** the yes is taken, and the answer says that flume does not say whether the place stands, and gives the command

### Requirement: A part's yes names each unit of the part that it makes or changes with its claims

A part's yes SHALL name each unit of the part, in the bolts that it is for, that the proposal, at its last change, adds, changes or moves, each with the claims by version that the proposal gives it. A send back and a drop SHALL name no unit.

#### Scenario: A yes after a change

- **WHEN** a proposal of one part adds two units, each naming a claim, a change then sets one unit's points, and a member approves it
- **THEN** the yes reads that change, and names both units, each with its claim at the version that the proposal gives it

### Requirement: An answer that the rules refuse is refused before the key is asked

Rollway SHALL judge the answer against the plan and its proposals as the host's copy holds them before it asks the member's key to sign. Where the rules refuse it, the command SHALL be refused with the rule, its words and its offer, and no key SHALL be asked.

#### Scenario: An answer to an answered proposal

- **WHEN** a member approves a proposal that a member already dropped
- **THEN** the command is refused under `proposal-not-waiting`, no key is asked to sign, and the store holds the events that it held before

### Requirement: A yes to a changed kind that lands nothing is refused before the key is asked

Before the key is told or asked anything, `rollway approve` SHALL ask flume, as `rollway propose` does, whether the kind lands of each unit that the yes makes or changes and whose kind a change of the proposal set. Where flume says that it lands nothing, the command SHALL be refused as `invalid_input`, naming the unit, its kind, its repository and the command that sends the proposal back (`a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged`).

#### Scenario: A signed change to a kind that lands nothing

- **WHEN** a member's signed change gives a unit a kind that flume says lands nothing in its repository, and a member approves the proposal
- **THEN** the command is refused naming the unit, the kind and the repository, no key is asked to sign, and the store holds the events that it held before

### Requirement: A yes is taken where flume does not say whether a changed kind lands

Where flume does not say whether such a kind lands, `rollway approve` SHALL take the yes, and SHALL name the kind, the repository and why: in a warning, and with `--json` in the answer's `kinds_not_read`.

#### Scenario: A signed change to a kind that flume does not know

- **WHEN** a member's signed change gives a unit a kind that flume does not hold for its repository, and a member approves the proposal
- **THEN** the yes is signed and written, and the answer names the kind and why it is not known whether it lands

### Requirement: An answer that the store would refuse is refused before the key is asked

Before the key is told or asked anything, Rollway SHALL check the answer's event, whole but for the signature, by the checks that the store makes at the commit. Where the event does not pass, as where the notes are too long, the command SHALL be refused. Notes that hold a secret SHALL be refused by their place before the store is read. Notes that name a file or a folder of a computer by its whole path SHALL be taken, and kept as they were written.

#### Scenario: Notes that the store refuses

- **WHEN** a member approves, sends back or drops a proposal with notes that hold a secret, or that are longer than the event takes
- **THEN** each is refused with words that say why and do not repeat the notes, the key is told nothing and signs nothing, and the store holds the events that it held before

#### Scenario: Notes that name a path

- **WHEN** a member sends back a proposal with notes that name a file and a folder of a computer by their whole paths
- **THEN** the answer is signed and written, and the store holds the notes as they were written

### Requirement: The member's own key signs the answer

The answer's `signature` SHALL be an armored SSH signature in the namespace `rollway`, made by `ssh-keygen -Y sign` with the member's key through weir's signing crate, `weir-sign`, over the RFC 8785 canonical JSON of the event's arguments without `signature`. Rollway SHALL hold no store while the key waits for its touch.

#### Scenario: The bytes that are signed

- **WHEN** a member approves a proposal with a security key made in software
- **THEN** the event's signature verifies by that key, in the namespace `rollway`, over the RFC 8785 JSON of the event's arguments without `signature`

### Requirement: The key comes from --key, else from timber

The key SHALL be the private key file that `--key` names, else the file that timber names as the key that signs for the person on this computer, which Rollway asks as it asks for the ledger, by the command `timber keys signing --json` where the socket does not answer (`rollway-signs-with-the-key-that-timber-names@d5f190da9546`). Where the public half beside that file is not the key that timber names, the command SHALL be refused naming both fingerprints and the file, before any key signs.

#### Scenario: The key that timber names

- **WHEN** timber names a key and its file, and a member approves with no `--key`
- **THEN** the signing program is given that file

#### Scenario: A file that is of another key

- **WHEN** the file that timber names holds another key than the one that timber names, and a member approves with no `--key`
- **THEN** the command is refused naming both fingerprints, no key is asked to sign, and nothing is written

#### Scenario: No key

- **WHEN** a member approves with no `--key`, and timber names no key
- **THEN** the command is refused naming `--key` and `timber init --key <file>`, and nothing is written

### Requirement: The passphrase comes from the program that timber names

Where timber names a program for the passphrase of the key that signs, `ssh-keygen` SHALL run it as `SSH_ASKPASS`, with `SSH_ASKPASS_REQUIRE=force`, in the call that signs alone, and SHALL ask it in its own words, unchanged (`rollway-signs-with-the-key-that-timber-names@d5f190da9546`). Rollway SHALL read no passphrase, and no text that it prints SHALL hold one. Where timber names no program, `ssh-keygen` SHALL ask as it does by itself.

#### Scenario: A key with a passphrase

- **WHEN** timber names a key that has a passphrase and the program that gives it, and a member approves with no `--key`
- **THEN** the key signs, and nobody is asked for the passphrase, at a terminal and at none

#### Scenario: A program that answers one question alone

- **WHEN** the program answers only a question that holds the word "passphrase", and is silent to any other
- **THEN** the key signs, with a touch where it asks for one, and the approval counts

#### Scenario: A program that gives another passphrase

- **WHEN** the program that timber names gives a passphrase that is not the key's
- **THEN** the command is refused in one sentence that names the program and does not hold what it gave, and nothing is written

#### Scenario: A program that does not run

- **WHEN** the program that timber names is not there, can't run or fails
- **THEN** the command is refused in one sentence that names the program, and nothing is written

### Requirement: Rollway asks for the touch itself

Before a security key signs, Rollway SHALL tell its holder in a line of its own that the key waits for a touch, whether or not a program gives the key's passphrase. `ssh-keygen` can give its own notice of the touch to that program, with `SSH_ASKPASS_PROMPT=none`, and what the program answers to it SHALL count for nothing: the signature's user-presence flag alone says that a touch made it.

#### Scenario: A key with a passphrase and a touch

- **WHEN** timber names a security key and the program that gives its passphrase, the program fails at the notice of the touch, and the member touches the key
- **THEN** Rollway's line asked for the touch before the key signed, and the approval counts

#### Scenario: A notice answered and no touch

- **WHEN** the program answers the notice and the signature has no user-presence flag
- **THEN** the approval is refused, and nothing is written

### Requirement: Rollway has no settings

Rollway SHALL take no setting from a file. Where a command that needs a person's key is given none, and `$XDG_CONFIG_HOME/rollway/config.toml`, else `~/.config/rollway/config.toml`, holds a setting, it SHALL be refused naming the file and the setting, before timber is asked. For the setting `key` it SHALL name `timber init --key` with the setting's path, and `--askpass` with its program where it has one, and say to remove the setting. A missing or empty file SHALL change nothing.

#### Scenario: A file that names a key

- **WHEN** the file holds `key = { path = "~/.ssh/id_ecdsa_sk" }`, and a member approves with no `--key`
- **THEN** the command is refused naming the file and `timber init --key ~/.ssh/id_ecdsa_sk`, and nothing is written

#### Scenario: Each kind of file

- **WHEN** each case of the settings' table of cases, the variables and the file's text, is read
- **THEN** each answer, that there is no setting or the refusal's words, equals its snapshot

### Requirement: A plain key signs an answer only by a computer's own ledger

Rollway SHALL read the key's public half from `<key>.pub`. On a drive that an account names it SHALL refuse a key that is not of the type `sk-ssh-ed25519@openssh.com` or `sk-ecdsa-sha2-nistp256@openssh.com`, naming its type, before it runs the signing program. By a computer's own ledger it SHALL take a plain SSH key too, whose signature has no user-presence flag to check.

#### Scenario: A plain key on an account's drive

- **WHEN** a member approves on a drive that an account names with `--key` naming a key whose public half is of the type `ssh-ed25519`
- **THEN** the command is refused naming `ssh-ed25519`, no signing program runs, and nothing is written

### Requirement: An act says where no touch signed it

Before a plain SSH key signs, Rollway SHALL tell its holder that the key asks for no touch and signs at once. The JSON of an answer, of an approval, of a drop and of a start that such a key signed SHALL hold `touch` as false, and that of any other SHALL hold no `touch`. The act's signature holds the key, so every later reader can tell the same.

#### Scenario: A yes by a plain key

- **WHEN** a member approves with a plain SSH key that this computer's own ledger holds for its owner
- **THEN** the key's holder is told before it signs that it asks for no touch, and the answer's JSON holds `touch` as false

### Requirement: Rollway checks the signature before it writes the answer

Rollway SHALL check the answer's signature with weir-sign's check in the namespace `rollway`, and SHALL write the answer only where its signature is in that namespace, hashed with SHA-512, by the key that was asked, verifies over the bytes that were signed, and has a security key's user-presence flag set, so that a touch made it. Otherwise, or where the signing program fails, the command SHALL be refused, saying why in weir-sign's words or naming the key's type, and nothing SHALL be written.

#### Scenario: A signature with no user-presence flag

- **WHEN** the key signs an answer with its user-presence flag unset
- **THEN** the command is refused saying that the signature does not show its person present, and nothing is written

#### Scenario: A plain key's signature

- **WHEN** a signature that a key of the type `ssh-ed25519` made is checked for a drive that an account names
- **THEN** it is refused saying that a key of type `ssh-ed25519` signs without showing its person present

#### Scenario: Each kind of refusal of a signature

- **WHEN** each case of the signature's table of cases, a signature and the bytes and key that it is checked against, is checked
- **THEN** each answer, verified or the refusal's words, equals its snapshot

### Requirement: An answer names what the member read and the member's last act

Each answer SHALL be an act of the form `rollway-act/1`. It SHALL name the drive, the proposal and the part by their hashes as the member read them, how far the store was read by its number and its head, and the hash of the last act that the member signed in the store, by any of their keys, a revoked one too, or none. One library of rules SHALL make the bytes that are signed and the hashes, and SHALL check them.

#### Scenario: A member's second answer

- **WHEN** a member approves one part of a proposal and then the other, with one key
- **THEN** the first answer names no act before it, the second names the first by its hash, and both count

#### Scenario: A member with two keys

- **WHEN** a member signs one answer with one of their keys, the ledger revokes that key, and the member signs the next with another
- **THEN** the second counts where it names the first by its hash, and not where it names none

#### Scenario: An answer to a proposal that changed since

- **WHEN** a proposal changes after a member read it, and the member's answer, which names the hash that it had, is judged
- **THEN** the rules refuse it under the rule that a proposal changed since, and the answer says so

#### Scenario: A field changed after its signature

- **WHEN** any field of a signed answer is changed and the answer is checked
- **THEN** it does not count

#### Scenario: A draft that joins while the key waits

- **WHEN** a member approves a proposal, and an agent's draft adds a unit to it while the key waits for its touch
- **THEN** the yes is refused under `proposal-changed-since`, with words that say to read the proposal again, no answer is written, the plan stands as it stood, and a second approve reads the added unit and is taken

### Requirement: Only an act that follows its member's last act becomes the last

An act SHALL become its member's last act only where it names this drive and names the member's last act before it, whether or not it then counts. A copy of an older act, and an act on another drive, SHALL change nothing of what the member's next act names.

#### Scenario: A copy of an older act

- **WHEN** a member answers one proposal and then sends a part of another back, and the store's order then holds a copy of the first answer and a yes to the part that names it
- **THEN** each is passed over under `act-not-counted`, the part stays sent back, and the member's last act is the send back

### Requirement: An answer counts only by its member's own signature

An answer SHALL count only where its signature verifies by weir-sign's check, shows a touch unless a plain SSH key made it and the ledger is a computer's own, and is by a key that the drive's ledger holds for a member, over an act of the form `rollway-act/1` that names this drive, the proposal's hash and the part's as they stand, or for a part's send back neither, the store's head and the member's last act. An answer that does not count SHALL change nothing, and its proposal SHALL wait.

#### Scenario: A yes that is not the member's own

- **WHEN** a yes is judged that names another drive, holds other words than were signed, or carries the signature of a key that the ledger holds for no member
- **THEN** it is passed over under `act-not-counted` saying why, the proposal waits, and the member's own yes after it is taken

#### Scenario: A yes to an older reading

- **WHEN** a proposal changes after a member signed a yes to it, and the yes is judged
- **THEN** it is passed over under `act-not-counted`, and the proposal waits

#### Scenario: A drive whose ledger does not read

- **WHEN** a member approves a proposal of the drive `local` on a computer whose own ledger does not read
- **THEN** the command is refused saying so, no key is asked to sign, and nothing is written

### Requirement: A key that is no member's is sent to the drive's page

Each command that has a member sign SHALL ask the drive's ledger whose the key is before the key is told or asked anything. Where the ledger was read just now and holds the key for no member, and the store syncs with a cloud, the command SHALL be refused with "This key isn't yours on this drive yet. Answer on the drive's page:" and that page's address, `<cloud's origin>/a/<account>/d/<drive>`. Any other refusal of the key SHALL be the act's check's own.

#### Scenario: An answer with a key that the ledger lacks

- **WHEN** a member approves, sends back or drops a part on a drive of an account, with a security key that the account's ledger holds for no member
- **THEN** the command is refused saying that the key isn't theirs on the drive yet, with the address of the drive's page, no key is asked to sign, and nothing is written

#### Scenario: A ledger that could not be read just now

- **WHEN** the cloud gives no head of the ledger just now, and a member approves with a key that the ledger as last read holds for no member
- **THEN** the command is refused before a touch, saying that the drive's ledger holds the key for no member

### Requirement: A yes is proven where the ledger's copy is out of other programs' reach

A yes is proven to each host and cloud that keeps its own copy of the ledger where no other program can write. On a host where an agent runs as the person, that agent can make this host count a yes that no member gave. No other host and no cloud takes it. Each host SHALL count a yes by its own copy of the ledger, and by no other host's count.

#### Scenario: A host whose copy another program wrote

- **WHEN** a program that runs as the person writes a key of its own into one host's copy of the ledger, and a yes by that key reaches another host, whose copy does not hold the key
- **THEN** the other host passes the yes over under `act-not-counted`

### Requirement: An answer that the store passed over is told as passed over

After the push of a signed act, the command SHALL read from the store's log whether the act counted. Where the store passed it over, as where another event came before it in the store's order, the command SHALL be refused, saying that the store passed it over, why, that what stood before it still stands, and what to do. It SHALL say of no such act that it is signed.

#### Scenario: A send back that another event reached the store before

- **WHEN** a member sends a part back, and a change to that part reaches the cloud before the send back does
- **THEN** the send back counts, and the command says that the part is sent back

#### Scenario: A yes or a drop that another event reached the store before

- **WHEN** a member approves or drops a part, and a change of the proposal, or its same parts set anew, reaches the cloud before the answer does
- **THEN** the command is refused saying that the store passed the answer over and that `rollway show` shows how things stand, and says nowhere that it is signed

### Requirement: A signed act that has not reached the cloud is told as waiting

Where the push of a signed act has not ended once the write's wait of 30 seconds ends, the command SHALL say that the act waits to reach the cloud, which can still pass it over, and SHALL give the command that shows how things stand. It SHALL say of no such act that it is signed, and SHALL say of nothing that it starts, is approved or is dropped. The JSON SHALL give `waits_for_cloud` as true, and an answer's `state` as `waiting`. The place of the proposal's planning run SHALL stay as it is.

#### Scenario: An answer whose push does not end

- **WHEN** a member approves, sends back or drops the one part of a proposal, and the cloud takes no push within the wait
- **THEN** the command says that the answer waits to reach the cloud, and says nowhere that it is signed

### Requirement: An answer says from when the ledger is where it was not read just now

Where the cloud gave no head of the drive's ledger just now, the words told before the signature and the answer SHALL say from when the ledger is, and that a key revoked since then still counts here. Where the computer keeps no key for the cloud, they SHALL give that as why the ledger is not newer. The JSON's `ledger_as_last_read` SHALL give that time as `since`, null where this host kept none, and SHALL be absent where the ledger was read just now.

#### Scenario: A yes while the ledger is as last read

- **WHEN** a member approves a proposal on a host that last took a head of the ledger at a known time, and the cloud gives none now
- **THEN** the words told before the touch and the answer each name that time

### Requirement: Each signed act of the store has one form

A whole answer, a part's answer, a change, a removal, an answer to an elaboration, a unit added, a move of a bolt, an approval of one, a change of the milestones and a target in words ended SHALL each hold `format`, `rollway-act/1`, `act`, `drive`, `read_up_to`, `signers_last_act` and `signature` (`a-signed-act-links-only-what-is-fixed-when-it-is-signed`). A signed act that lacks the form, or whose form does not hold, SHALL not count, and SHALL not stop the store.

#### Scenario: A copy of each act

- **WHEN** a member's signed unit, move, answer to an elaboration and approval each count, and the store's log then holds a copy of each
- **THEN** each copy is passed over under `act-not-counted`, since the member has acted since, and the member's next act counts

#### Scenario: An act of no form

- **WHEN** a member signs a unit added, a move, an answer to an elaboration or an approval that names no form
- **THEN** it is passed over under `act-not-counted`

### Requirement: An act names what its member read by its hash

A unit added and a move of a bolt SHALL name the bolt by `bolt_hash`, and an answer to an elaboration SHALL name it by `elaboration_hash`. An act on the milestones SHALL name them by `milestones_hash`. An approval SHALL name its head by `artifact`, the commit's id, which is its hash. The rules SHALL make each hash, for the command line and for the module alike, and an act that names another SHALL not count.

#### Scenario: A move by an agent

- **WHEN** an agent moves a bolt by its place, with `signature` and `signers_last_act` null, and names the bolt by its hash
- **THEN** the rules take it, and refuse the same move that names another hash

### Requirement: A key counts for the acts of its time

A key SHALL count for an act where it stood when the first head that holds the act entered the ledger, and for an act that no head holds while the key stands.

#### Scenario: An act after its key was revoked

- **WHEN** the ledger revoked a key after it held a head of the store's first 4 events, and the event numbered 5 is an answer by that key that names its member's last act
- **THEN** the answer does not count, and it is its member's last act still

### Requirement: A ledger that is not read to its end judges no later act

Where the ledger holds an entry that Rollway's build cannot read, a key SHALL count only for the acts that the largest of the store's heads before that entry holds. A later act by the key SHALL not be judged, saying at which entry the read stopped, and no command SHALL ask the key to sign.

#### Scenario: An entry of a later version

- **WHEN** the ledger holds a head of the store's first 3 events and then an entry that the build cannot read, and the events numbered 3 and 4 are answers by one member's key
- **THEN** the first counts, and the second cannot be judged, under `act-not-judged`, naming the entry before which the read stopped

### Requirement: The sheet gives the key of each answer that it gives

The full sheet SHALL give a whole answer, and each part's newest answer, with what it answered, the changes that it read, its notes and the SHA-256 fingerprint of the key that signed it. Each answer that it gives counts, by the one check that the store's tables and a write make, or is said to be one that cannot be judged, with why. It SHALL give an answer that does not count among the acts passed over, with why.

#### Scenario: An answer that verifies

- **WHEN** a proposal whose one part a member approved with a security key is shown with `--full`
- **THEN** the sheet gives the part approved, the key's fingerprint, and that the signature verifies

#### Scenario: An answer that does not count

- **WHEN** a proposal is shown for which the store's log holds an answer with a signature over other bytes
- **THEN** the sheet gives the proposal waiting, and the answer among its acts passed over under `act-not-counted`, with the key's fingerprint and why

### Requirement: A command names a part by its owner

An answer command SHALL answer the part that `--part` names by its owner's member id, or the part of no owner where `--part` is `none`. Where it gives neither `--part` nor `--only`, it SHALL answer the proposal's one part. Where the proposal has several parts and `--part` names none of them, or neither is given, the command SHALL be refused, naming each part's owner, before it asks for a key or writes anything.

#### Scenario: No part named of two

- **WHEN** a member approves a waiting proposal of member A's and member B's parts, with no `--part`
- **THEN** the command is refused naming A and B, no key is asked to sign, and the store holds the events that it held before

#### Scenario: The part of no owner

- **WHEN** a member approves a proposal of member A's part and a part of no owner, with `--part none`
- **THEN** the store holds one `v1.ProposalPartAnswered` whose `owner` is null

### Requirement: A yes says that its work waits for the drive's join to a cloud

While a drive joins a cloud, a yes SHALL be taken as at any other time. Where a unit would start with it but for the join, the words before the key signs and the answer SHALL each say `Nothing new starts yet: this drive is joining a cloud`, with since when. Neither SHALL count a unit as one that starts now, nor name one as started from before.

#### Scenario: A proposal approved during a join

- **WHEN** a member approves a proposal of one unit on a drive that is joining a cloud, whose plan holds an approved unit that never started
- **THEN** the yes is written, the words before the signature and the answer say that nothing new starts yet and since when, and neither says that a unit starts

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

# drive-store Specification

## Purpose
Rollway's store for a drive: where the command line keeps each drive's proposals, bolts and units as events, when the store syncs, the events it speaks, how each act is judged before it is committed, and how its tables hold the plan in the store's order.

## Requirements

### Requirement: Each drive's plan is Rollway's store for the drive

Rollway SHALL keep each drive's proposals, bolts and units, with no bolt or in one, with their order and their waits, as events of the store `rollway_<drive>`, in `stores/rollway_<drive>/` of Rollway's data folder, `$XDG_DATA_HOME/rollway`, else `~/.local/share/rollway`, or of its state folder, `$XDG_STATE_HOME/rollway`, else `~/.local/state/rollway`. Rollway SHALL keep none of them on a branch, in a file of its own, in a database of its own, or in Boom.

#### Scenario: The local drive's store

- **WHEN** an act is written to the drive `local`, with Rollway's data folder and state folder in a scratch folder, and no account's `host.toml` names `local`
- **THEN** `stores/rollway_local/` of the data folder holds the store, the state folder holds no store, and the store holds the act's event

#### Scenario: The state folder

- **WHEN** Rollway's state folder is found with `XDG_STATE_HOME` set to `/s`, and then with `XDG_STATE_HOME` unset and `HOME` set to `/h`
- **THEN** the first is `/s/rollway`, and the second is `/h/.local/state/rollway`

#### Scenario: The data folder

- **WHEN** Rollway's data folder is found with `XDG_DATA_HOME` set to `/d`, and then with `XDG_DATA_HOME` unset and `HOME` set to `/h`
- **THEN** the first is `/d/rollway`, and the second is `/h/.local/share/rollway`

### Requirement: The store syncs while an account's host.toml names its drive

The store SHALL have the cloud's backend where an account's `host.toml` names its drive and lists `rollway` among the drive's stores: the first account, in the order of its folder's name under `$XDG_CONFIG_HOME/flume/accounts/`, else `~/.config/flume/accounts/`, whose file reads, names the drive and lists `rollway`. The store SHALL have no backend for a drive that no account's file names with `rollway` among its stores, whatever the drive's id.

#### Scenario: No account names the drive

- **WHEN** the store of a drive is opened, and no account's `host.toml` names the drive
- **THEN** the store has no backend

#### Scenario: Two accounts name the drive

- **WHEN** the accounts `a` and `b` each hold a `host.toml` that names the drive and lists `rollway` among its stores
- **THEN** the store syncs through `a`'s `host.toml`

#### Scenario: A drive whose stores leave out rollway

- **WHEN** an account's `host.toml` names the drive with the stores `timber` alone, and another names it with no stores
- **THEN** the store has no backend

#### Scenario: The drive local takes the same rule

- **WHEN** an account's `host.toml` names the drive `local` and lists `rollway` among its stores
- **THEN** the store of `local` syncs through that `host.toml`

### Requirement: A store that host.toml does not list stays on the host

The store SHALL sync only where the `host.toml` that names its drive lists `rollway` among the drive's `stores`. Where the drive's `stores` does not list `rollway`, or is not given, the store SHALL have no backend, and SHALL open, take each act and be read as any other, on the host alone.

#### Scenario: The drive lists no store of Rollway's

- **WHEN** an act is written to a drive that an account's `host.toml` names with no `stores`, with `stores = []`, or with `stores = ["timber"]`
- **THEN** the store takes the act with no backend and waits for no push, and a read gives the act

### Requirement: The store's events are the published schema that Rollway pins

The store's events SHALL be `stores/rollway/` of the copy of `boomdrivedev/schemas` that Rollway's devenv shell pins, and the repository SHALL hold no schema folder of its own. The Rust that reads and writes the events SHALL be what weir's generator writes from that copy into Rollway's rules, which the command line takes from them. Each copy of a published example that the rules' tests hold SHALL be the one that the pinned copy gives.

#### Scenario: The pinned copy and its Rust

- **WHEN** the devenv shell pins a commit of `boomdrivedev/schemas` whose `stores/rollway/` holds `v1.WorkAttemptAmended`
- **THEN** `moon run command:test` passes, and the generated Rust holds version 1 alone, that event among it

#### Scenario: A schema changed and its Rust not

- **WHEN** the pin moves to a commit whose `stores/rollway/` differs, and the Rust is not written again
- **THEN** `moon run command:test` fails, naming the generated file that differs

#### Scenario: A published example changed and the rules' copy not

- **WHEN** the pin moves to a commit that gives another form of an example that `crates/rules/tests/signed/` or `crates/rules/tests/starts/` holds
- **THEN** `moon run command:test` fails, naming the event or the case that differs

#### Scenario: Each example reads as Rollway's rules read it

- **WHEN** each example of each event of the Rust's list of names is read by Rollway's rules
- **THEN** `v1.RepositoriesPlanned`, an amendment of that work and the events of a bolt's branch and merge read as no act, and each example of each other event reads as the act of its event

### Requirement: An amendment's words may name a path

The store SHALL take an amendment whose words, or whose text of what to change, name a file or a folder of a computer by its whole path, and SHALL keep them as they were written. It SHALL refuse one that holds a secret in either.

#### Scenario: A unit whose words name a path

- **WHEN** planning amends a started unit whose words name a file by its whole path
- **THEN** the store takes the amendment, with that path in its words

### Requirement: The store holds each ask for a bolt's merge by its number

Rollway SHALL write `v1.BoltMergeRequested` before it asks flume for a bolt's merge, and `v1.BoltMergeCancelRequested` before it takes that ask back, each with the bolt, its launch and the ask's number. A bolt's asks SHALL be numbered from 1. An ask that is made again for the same head, with no cancel between, SHALL keep its number and write nothing. The two events SHALL change nothing of the plan. A cancel of an ask that the store does not hold SHALL name the number 1.

#### Scenario: An ask, its cancel and the next ask

- **WHEN** the merge of a bolt is asked for, the ask is taken back, and the merge is asked for again
- **THEN** the store gains `v1.BoltMergeRequested` numbered 1, `v1.BoltMergeCancelRequested` numbered 1 and `v1.BoltMergeRequested` numbered 2, and the plan is as before

### Requirement: The store speaks version 1, and names the maker of no event

Rollway SHALL open each store speaking version 1, which `marks.json` of the pinned copy marks, and naming the maker of no event, since a host pushes none that the cloud holds to its maker. The store SHALL refuse a commit that holds an event that the version does not have, naming the store and the event, and SHALL hold nothing of that commit.

#### Scenario: A commit of an event that the version does not have

- **WHEN** the store `rollway_local` is given `v1.BoltPolicySet` and `v3.BoltPolicySet` in one commit
- **THEN** the commit is refused naming `rollway_local` and `v3.BoltPolicySet`, as a name that the cloud does not speak, and the store holds neither event

#### Scenario: The makers of the store's events

- **WHEN** the makers that Rollway gives at the opening of its store are read
- **THEN** there is none

#### Scenario: A policy and an approval in one commit

- **WHEN** the store `rollway_local` is given the first example of `v1.BoltPolicySet` and the first example of `v1.BoltApproved` in one commit
- **THEN** the store takes the commit, and its log holds both events in that order

#### Scenario: A proposal and a bolt's owner in one commit

- **WHEN** the store `rollway_local` is given a `v1.ProposalMade` that makes a bolt, and a `v1.BoltOwnerSet` of that bolt, in one commit
- **THEN** the store takes the commit, and its log holds both events in that order

#### Scenario: A proposal and its parts in one commit

- **WHEN** the store `rollway_local` is given a `v1.ProposalMade` and a `v1.ProposalPartsSet` of that proposal at change 0, in one commit
- **THEN** the store takes the commit, and its log holds both events in that order

### Requirement: A store that holds an event in another form is not read

Rollway SHALL read one form of each event (`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`). Where a store holds an event of a version that Rollway does not speak, or an event of a name that it knows in another form, each command that opens the store SHALL be refused, and SHALL show and write no part of a plan. An event of version 1 whose name Rollway does not know SHALL be passed over.

#### Scenario: An event of an older name

- **WHEN** a store that an earlier Rollway left holds a `v5.PartAnswered`, and the plan is read and an act is written, two times each
- **THEN** each is refused in that sentence, naming the folder and `v5.PartAnswered`

#### Scenario: An older form under a name that stands

- **WHEN** a store that an earlier Rollway left holds a `v1.UnitStarted` with no `seq`, and the plan is read and an act is written, two times each
- **THEN** each is refused in that sentence, naming the folder and `v1.UnitStarted`

### Requirement: The refusal of a store in another form says how to start over

The refusal SHALL be one sentence that names the store's folder and one event that Rollway does not read. It SHALL say to start over with an empty plan by moving that folder to another place, which keeps it as the person's copy, or, where the cloud keeps the drive, by making a new drive. It SHALL say to update Rollway where a newer one wrote the event. Rollway SHALL move, change and empty no such store.

#### Scenario: The folder moved to another place

- **WHEN** the folder of such a store is moved to another place, and the plan is read and an act is written
- **THEN** the plan is empty, and a new store takes the act

### Requirement: Each act of a write is judged at the head of the host's copy before the write commits

Rollway SHALL judge each act of a write by its rules, in the write's order. It SHALL judge each act against the plan and its proposals that the tables of the host's copy hold at its head, as the acts before it in the write leave them. Where the rules refuse an act, the write SHALL commit nothing, and SHALL give the rule, its words and its offer. Where the rules take each act, the write SHALL commit the acts' events in one commit.

#### Scenario: A refused act

- **WHEN** a proposal for `boomdrivedev/rollway` is written, while a proposal that covers `boomdrivedev/rollway` waits in the store
- **THEN** the act is refused under `repository-waits`, and the store holds the events that it held before

#### Scenario: A taken act

- **WHEN** a proposal is written to an empty store
- **THEN** the store holds one `v1.ProposalMade`, and its tables hold the proposal, waiting

#### Scenario: A write whose second act is refused

- **WHEN** a write gives a proposal that makes a bolt, then that bolt's owner set under another repository
- **THEN** the write is refused under `bolt-of-another-repository`, and the store holds the events that it held before

#### Scenario: A proposal and its bolt's owner in one write

- **WHEN** a write gives a proposal that makes a bolt, then that bolt's owner set, to an empty store
- **THEN** the store holds the `v1.ProposalMade` and then the `v1.BoltOwnerSet`, and its tables hold the proposal waiting and the bolt's owner

### Requirement: A member's act is written only where it counts at the head

Before a write commits an answer, a unit added, an approval of a bolt or another act that carries a signature, Rollway SHALL check at the head of the host's copy that it counts: its signature, by a key that the drive's ledger holds for a member, and what an act of the form `rollway-act/1` names, as the rules hold it. Where one does not hold, nothing SHALL be written, and the command SHALL say which.

#### Scenario: An act that names another head

- **WHEN** an act names a head that the store's log did not have at that number
- **THEN** it does not count, though its signature verifies

### Requirement: No key signs while the store's events wait to reach the cloud

Of a store that syncs, a command that has a member sign SHALL wait for the store's own events to reach the cloud, where the cloud answers. While one still waits, no key SHALL be asked to sign, no signed act SHALL be written, and the refusal SHALL say how many events wait. The cloud can order other events before one that waits, and the head that the act names is then no head of the store.

#### Scenario: A yes while the cloud does not answer

- **WHEN** a proposal that this host made waits to reach a cloud that does not answer, and a member approves it
- **THEN** the command is refused saying that 1 event waits, no key is asked for a touch, and the store holds the events that it held before

### Requirement: The store counts each member's act by the drive's ledger

Each opening of a store SHALL read the drive's ledger first. A drive that an account names SHALL have the account's ledger, which Rollway reads through weir-ledger from a copy in its own state folder, up to the newest head that the cloud signed, or up to the last head that it took where the cloud gives none.

#### Scenario: A cloud that gives no head

- **WHEN** the host's copy of an account's ledger took a head that holds a member's key, and the cloud then gives no head
- **THEN** the key is the member's still, and a key that the ledger does not hold is no member's

### Requirement: A drive that no account names counts by its computer's own ledger

A drive that no account names SHALL have its own computer's ledger, which `timber init` makes and timber alone opens. At each read of the ledger, Rollway SHALL ask timber for its entries, judge them through weir's reader, from the first, and keep none. No setting of Rollway's SHALL stand in for the ledger (`a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself@2a570aa54b42`). A drive that an account names SHALL count by the account's ledger, with nothing asked of timber.

#### Scenario: A yes by the owner's plain key

- **WHEN** a member approves a proposal of the drive `local`, which no account names, with the plain SSH key by which this computer's own ledger begins
- **THEN** the yes counts, and the proposal is approved

#### Scenario: A computer with no ledger

- **WHEN** timber answers that this computer has no ledger, Rollway never took one there, and a member approves a proposal of the drive `local`
- **THEN** the command is refused before a touch, saying that no account names the drive and naming `timber init --key <file>`

### Requirement: A drive that an account may name does not count by the computer's own ledger

Where no account that reads names the drive, and an account's `host.toml` does not read, or the folder of the accounts is unknown or does not read, nothing says whose the drive is: its ledger SHALL not read, and the refusal SHALL say why.

#### Scenario: An account's file that does not read

- **WHEN** the one `host.toml` of this computer does not read, and a member approves a proposal of a drive with the plain SSH key by which this computer's own ledger begins
- **THEN** the command is refused before a touch, naming the file

### Requirement: timber answers on its socket, else by its command

A command of Rollway's SHALL ask timber on the socket of its serving process, `timber/drive-store.sock` in the folder of the tools' state. Where no answer comes there within 5 seconds, or the process speaks a protocol older than 15, it SHALL ask timber's command, `timber ledger entries --json` for the ledger. The resident SHALL ask on that socket alone.

#### Scenario: No timber, or one that is too old

- **WHEN** no process answers on timber's socket, and timber is not on the computer's PATH, or does not know the command
- **THEN** the ledger does not read, the refusal says to install timber or to update it, and it does not say that there is no ledger

#### Scenario: A process of an older protocol

- **WHEN** timber's serving process speaks a protocol older than 15
- **THEN** Rollway asks timber's command, and takes its answer

### Requirement: One form of timber's answers is read

From the socket and from the command alike, Rollway SHALL read one form: `answer`, `"ok"`, with its `value`, or `error` with its `kind` and its `message` (`every-tool-prints-an-error-in-one-json-form@964c1dff6018`). Only an `error` of the kind `absent` SHALL say that there is no ledger. Any other error, and an answer that does not come or does not read, SHALL be told with why, whatever the command's exit code.

#### Scenario: An exit code with no answer to the ledger

- **WHEN** `timber ledger entries --json` ends with the exit code of an absence, and prints nothing that reads
- **THEN** the ledger does not read, with why, and nothing says that there is none

### Requirement: timber's words control no terminal

Rollway SHALL give timber's words as one line, with each character that controls a terminal or turns the text's direction as its escape.

#### Scenario: Words that control a terminal

- **WHEN** timber answers `unreadable`, and its words hold an escape character
- **THEN** the refusal shows it as `\u{1b}`, and no terminal obeys it

### Requirement: Only the owner's keys sign a person's act by a computer's own ledger

A computer's own ledger holds one person, its owner. By it, an act of a person SHALL count only by a key that stood for the owner at the act's place, a plain SSH key among them. A machine's key SHALL sign no person's act, and the refusal SHALL name the machine. By an account's ledger no plain SSH key SHALL count.

#### Scenario: A machine's key on a yes

- **WHEN** a yes is signed by a key that this computer's own ledger holds for the machine `deploy`
- **THEN** it does not count, and the refusal names `deploy`

#### Scenario: A plain key by an account's ledger

- **WHEN** a yes on a drive that an account names is signed by a plain SSH key
- **THEN** it does not count, saying that the key signs without showing its person present

### Requirement: A computer's own ledger goes on from the one last taken

Rollway SHALL keep in `ledgers/own/` of its data folder, for each drive that counts by the computer's own ledger, the digest of the ledger's first entry, and in `last.json` there the digest, the size and the root of the ledger as it last took it. It SHALL give them to weir's reader at each read, and SHALL keep `last.json` before the drive's digest. Where another process kept more of the ledger during a read, Rollway SHALL ask timber again and judge the answer by what is kept then.

#### Scenario: A ledger that grew

- **WHEN** Rollway took 2 entries of the ledger, and timber then gives those 2 and a third
- **THEN** the ledger reads, and Rollway keeps the size and the root of the 3

#### Scenario: Two reads at once

- **WHEN** timber gives Rollway 2 entries of the ledger, and before Rollway keeps them another process takes a third, which revokes a key
- **THEN** Rollway asks timber again, and the key is revoked in what it reads

### Requirement: A computer's own ledger that does not go on is refused

Rollway SHALL refuse a computer's own ledger that begins with another entry than the one it keeps, that has fewer entries, or whose first entries do not give the root that it keeps. Each refusal SHALL say which it is, and change nothing that is kept. Where any of it is kept, timber's answer that there is no ledger SHALL be told as a ledger that is lost, and never as one to make.

#### Scenario: Another ledger in its place

- **WHEN** Rollway took this computer's own ledger, and timber then gives one with another first entry
- **THEN** the ledger does not read, saying that another ledger stands in its place

#### Scenario: A ledger whose end was cut

- **WHEN** Rollway took 3 entries of the ledger, and timber then gives its first 2
- **THEN** the ledger does not read, saying that its end was cut, that it has 2 entries and that Rollway took 3

#### Scenario: A ledger with a changed entry

- **WHEN** Rollway took 3 entries of the ledger, and timber then gives 3 of which the second is another
- **THEN** the ledger does not read, saying that an entry was changed

#### Scenario: A ledger that is lost

- **WHEN** Rollway took this computer's own ledger, and timber then answers that there is none
- **THEN** the ledger does not read, saying that it is lost, and the refusal does not name `timber init`

### Requirement: A computer's own ledger is refused where how far it was taken is gone

Where a drive's digest is kept in `ledgers/own/` and `last.json` is not, nothing shows that the ledger is whole. The ledger SHALL not read for any drive of the computer, and nothing SHALL be kept anew. The refusal SHALL name the file, and the folder that the person removes to have the ledger taken as it is.

#### Scenario: The file is removed

- **WHEN** Rollway took this computer's own ledger, `last.json` is then removed, and timber gives the ledger without its last entry
- **THEN** no drive counts by it, and the refusal says that `last.json` is gone

### Requirement: A drive that lost its account does not count by the computer's own ledger

Where Rollway keeps the domain of an account's ledger for a drive that no account names now, the ledger SHALL not read. The refusal SHALL say that the drive's ledger was an account's, and name the file that keeps its domain.

#### Scenario: An account that is gone from the computer

- **WHEN** a drive's acts counted by an account's ledger, the account's files are then gone, and this computer has a ledger of its own
- **THEN** no act of the drive is judged by the computer's own ledger, and the refusal names the file

### Requirement: A ledger whose head is refused is not read

Where the cloud gives a head of the ledger that the copy's events do not give, or whose signature or origin does not verify, the ledger SHALL not read, and the refusal SHALL say why. The last head that the copy took SHALL not stand in for it.

#### Scenario: A head that another key signed

- **WHEN** the copy of an account's ledger took a head, and the cloud then gives one that is signed by another key than the one it serves
- **THEN** the ledger does not read, and no act of a member can be judged

### Requirement: A drive keeps the domain of its ledger

Rollway SHALL keep the domain of the ledger of each drive that an account names, the digest of the ledger's first entry, in `ledgers/` of its data folder at the first read of the ledger. A ledger of another domain SHALL not be read for that drive, and the refusal SHALL name both domains and the file that keeps the drive's. Where the domain cannot be kept or read back, the ledger SHALL not read.

#### Scenario: An account of the same name with another ledger

- **WHEN** a drive's ledger was read once, and the drive's account then gives a ledger with another first entry
- **THEN** the ledger does not read, naming the file that keeps the drive's domain

### Requirement: A kept domain that is empty is told as empty

A file that keeps a drive's domain and holds nothing SHALL be told as empty, and never as another ledger.

#### Scenario: A file with nothing in it

- **WHEN** a drive's acts counted by this computer's own ledger, and the file that keeps the drive's domain is then empty
- **THEN** the ledger does not read, and the refusal says that the file is empty and not that another ledger stands in its place

### Requirement: Only a head of the store's own tree proves an act

Of a store that syncs, Rollway SHALL take from the ledger only the heads that the store's own object in the cloud wrote. Of any other store it SHALL take only the heads that its own host wrote, and from a computer's own ledger those that a machine's key of that ledger signed. A head SHALL make an act count only where its root is the root of the store's own tree at its size.

#### Scenario: A head that a host wrote for a synced store

- **WHEN** an account's ledger holds a head of a synced store's first 2 events from the store's object, and a head of 40 events that names a host
- **THEN** Rollway takes the first alone

#### Scenario: A head with another root

- **WHEN** a ledger that revoked a key holds two heads of the store before that, and the second's root is not that of the store's tree at its size
- **THEN** the key counts for the acts that the first head holds, and for none after them

#### Scenario: A head past the host's copy

- **WHEN** a ledger that revoked a key holds a head of the store before that, of more events than the host's copy holds
- **THEN** an act by the key past the heads that the copy proves cannot be judged, and is not taken as one past the revocation

### Requirement: Rollway gives timber the head of a store that counts by the computer's own ledger

After a write that added events to the store of a drive that counts by the computer's own ledger, Rollway SHALL give timber the store's newest head where one is due, which timber checks, signs and writes into that ledger (`a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself@2a570aa54b42`). After a write that added none it SHALL give none, and where several wait it SHALL give the newest alone. A drive that an account names SHALL give none to timber.

#### Scenario: Three processes at once

- **WHEN** three processes are to give the head of one store at one moment
- **THEN** one gives it, one waits and finds it given, and one ends

### Requirement: A signed act and a store's first head are due at once

A head SHALL be due where the ledger holds none of the store, and where the store holds a signed act past the ledger's last one, whichever write added that act. So the next write of any sort makes good a head of a signed act that was not taken.

#### Scenario: A signed act soon after a head

- **WHEN** the ledger holds a head from a moment ago, and a member approves a proposal
- **THEN** Rollway gives a head that covers the yes at once

#### Scenario: The first write of a store that stood for a year

- **WHEN** a store stood for a year on a computer with no ledger, the person makes the ledger, and a command then writes an event that nobody signs
- **THEN** Rollway gives one head, which covers every event of the store

#### Scenario: A yes, its head and a revocation

- **WHEN** a member approves a proposal of the drive `local`, timber takes the store's head, and the owner then revokes the key that signed
- **THEN** the yes counts still

#### Scenario: A yes with no head before the revocation

- **WHEN** a member approves a proposal of the drive `local`, and the owner revokes the key that signed before timber takes a head of the store
- **THEN** the yes does not count, nor once timber takes one

### Requirement: Events that nobody signed give one head a day at most

A write after which the store holds no signed act past the ledger's last head SHALL give a head only where that one is more than a day old, by the time that the ledger holds of it, or is from after now, as when the clock was set back. Rollway SHALL judge the day at a write alone, by no timer and no serving process, so a store that nobody writes to gives none. Such events since the last head can change with no trace in the ledger.

#### Scenario: A day of writes that nobody signs

- **WHEN** a store with a new head takes a write every four hours that nobody signs, and one more a second after the day ended
- **THEN** the last write alone gives a head

#### Scenario: The clock is set back by a day

- **WHEN** the clock is set back by a day after a head, and two writes follow that nobody signs
- **THEN** the first gives a head, and the second does not

### Requirement: No command waits for a head

A process of its own, `rollway give-head`, SHALL give the head, started by the command that wrote, which waits for nothing of it. No write SHALL fail for a head. That process SHALL judge again whether a head is due, once no other gives one. A read SHALL start none.

#### Scenario: A process that ended before it gave the head

- **WHEN** the process that a yes started ends before timber takes the head, and a command then writes an event that nobody signs
- **THEN** that write starts another, which gives the newest head, and the yes counts for good

### Requirement: A head goes on from the ledger's last

A head SHALL carry the store, the drive, the size and the root, and no signature. Where the ledger holds a head of the store, it SHALL carry the edge of the tree there and each event since. The first head SHALL carry neither, and covers each event before it. Rollway SHALL read the last head from the ledger, and SHALL give none where that one is not of the store's own tree.

#### Scenario: The first head of a store that stood before

- **WHEN** a store holds 1000 events and the ledger holds no head of it, and one more event is written two days after timber took the first head
- **THEN** the first head is at size 1000 with no event, and the next at size 1001 with one

### Requirement: Each answer of timber to a head has its own end

Rollway SHALL give a head as `store_head` on timber's socket where the process speaks protocol 15 or later, and else to `timber ledger head --json`. A head that is taken SHALL end what was kept of the last one, and so SHALL a computer with no ledger, with nothing told. One that is refused with another last head than it went on from SHALL be given again from that one.

#### Scenario: An exit code with no answer

- **WHEN** timber's command ends with the exit code of an absence, and prints nothing that reads
- **THEN** the head is not taken, with why, and nothing says that the computer has no ledger

#### Scenario: Another process gave a head meanwhile

- **WHEN** Rollway gives a first head, and timber refuses it and names a head of the store's first 2 events
- **THEN** Rollway gives the head again with the edge there and each event since

### Requirement: A head that timber did not take is told once

Any other refusal, an answer that does not read, no timber and one that is too old SHALL be kept with why. The next command that prints text to a terminal SHALL tell the person, and none after it SHALL say the same words again until timber took a head. It SHALL say nothing where a head in the ledger covers each signed act by then, where nobody signed what no head covers, or where the drive counts by an account's ledger.

#### Scenario: An answer that went astray

- **WHEN** timber writes a head into the ledger, its answer does not reach Rollway, and the person then runs a command in a terminal
- **THEN** the command says nothing of the head

#### Scenario: A refusal at each of two writes

- **WHEN** timber refuses the heads of two signed acts with the same words, and the person runs a command after each in a terminal
- **THEN** the first says why, and the second does not

#### Scenario: A timber that knows no such command

- **WHEN** timber's process speaks protocol 12, and its command does not know `ledger head`
- **THEN** a member's yes stands, and the next command in a terminal says to update timber

### Requirement: An act that is not for good yet says so

Where a member's signed act counts by the computer's own ledger and no head in the ledger covers it, `rollway show` of its proposal or of a unit that it is about, and `rollway status`, SHALL say in their first lines that it counts and is not for good yet (`an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation@efe950d61624`), and their JSON SHALL hold `not_for_good` with `why`, timber's last reason, or null. The lines SHALL hold it too. The next requirement is an exception.

#### Scenario: A yes before its head

- **WHEN** a member approves a proposal of the drive `local`, and runs `rollway show` for it before timber took the head, and again after
- **THEN** the first says that it is not for good yet, and the second does not

#### Scenario: Events that nobody signed

- **WHEN** no head covers an event that nobody signed, and one covers each signed act
- **THEN** `rollway status` says nothing of it, and its JSON holds no `not_for_good`

### Requirement: The resident's log holds timber's words for a head not taken

While timber's last answer to a head of a drive with no cloud is that it did not take it, the log of `rollway host` SHALL hold one line with the drive and timber's own words, once for each cause.

#### Scenario: A refused head over many looks

- **WHEN** timber refused a drive's head as "the host's signer has no key to sign it", and the resident looks at the drive ten times
- **THEN** its log holds one line with those words

### Requirement: A computer with no key of its own is said in one line

Where timber did not take the last head as this computer has no key of its own in the ledger, the lines on an act that is not for good yet, and the notice of a terminal, SHALL be "What you signed counts. If you revoke your key, it stops counting: this computer has no key of its own yet." and, on a line of its own, `timber init --key <file>`. They SHALL hold none of timber's words, which `why` keeps whole. Words that Rollway does not know SHALL be no such case.

#### Scenario: A host's key that the ledger does not know

- **WHEN** a member approves a proposal of the drive `local`, timber refuses the head as "the host's key SHA256:abc stands for no machine of the domain", and the member runs `rollway status`
- **THEN** its first line says that what they signed counts and that the computer has no key of its own yet, `timber init --key <file>` stands below it, and `not_for_good.why` in its JSON holds timber's sentence whole

#### Scenario: A signer with no key

- **WHEN** timber refuses the head as "the host's signer has no key to sign it"
- **THEN** `rollway show` of the proposal says the same line and command

#### Scenario: A refusal in other words

- **WHEN** timber does not take the head, as "it is busy"
- **THEN** `rollway status` says that the act is not for good yet, with that reason

### Requirement: The status takes the place of a terminal's notice

In front of `rollway status` a terminal SHALL say no notice of a head that timber did not take, since the status says it in its first lines. The notice SHALL then count as told.

#### Scenario: The status, and then another command

- **WHEN** timber did not take the head of a signed act, and the person runs `rollway status` in a terminal and then `rollway plan`
- **THEN** the status says it once, and no notice stands in front of either

### Requirement: An act in another store than the ledger's says what it waits for

Where the ledger's last head is not of the store's own tree, the lines on an act that is not for good yet SHALL say so and what puts it right, and SHALL NOT say that Rollway gives the head again.

#### Scenario: A yes in a store put back from an earlier backup

- **WHEN** the ledger holds a head of 12 events of the store, the store is put back from a backup of 10, and a member then approves a proposal
- **THEN** `rollway status` says that the ledger holds a head of another store, and that a later backup puts it right

### Requirement: A key counts for no act from before it was registered

An act that a head of the ledger says the store held before a key was registered SHALL not count by that key, whether or not the head is the store's own tree's.

#### Scenario: A key that is registered after a head

- **WHEN** the ledger holds a head of the store's first 3 events and then registers a key, and the third event is an act by that key
- **THEN** the act does not count by the key

### Requirement: A store opens whatever its ledger gives

Where the drive's ledger does not read, the store SHALL open, and no act of a member SHALL be judged by it. Once the ledger reads, or registers or revokes a key, the next opening SHALL make the tables again from the store's log.

#### Scenario: A host with no copy of the ledger

- **WHEN** a store of the drive `local` whose log holds a member's signed yes is opened on a computer that has no ledger of its own
- **THEN** the store opens, the proposal is shown approved, and `not_judged` holds the yes under `act-not-judged`, saying that no account names the drive and naming `timber init --key <file>`

### Requirement: An act that cannot be judged is neither a yes nor none

An act SHALL be one that cannot be judged where the ledger does not read or is not known up to it, and all of it that needs no ledger holds. The tables SHALL hold such an act as its member gave it, where the rules take it, and `not_judged` SHALL hold it under `act-not-judged` with the ledger's own reason. An act that is wrong by itself, or by a ledger that was read, SHALL count for nothing and be passed over.

#### Scenario: A plan built after a yes, by three ledgers

- **WHEN** a store holds a proposal, a member's signed yes to its part, its unit started and merged and its bolt closed, and is read by a ledger that holds the yes's key, by one that does not read, and by one that reads and holds another key alone
- **THEN** the first gives the proposal approved and the unit merged, the second gives the same with the yes in `not_judged`, and the third gives the proposal waiting and the yes passed over under `act-not-counted`

### Requirement: Nothing is written while the store holds an act that cannot be judged

While the store holds an act that cannot be judged, no command SHALL write an event, ask a key to sign or start a unit. The refusal SHALL name the act, give the ledger's own reason, and say what to do.

#### Scenario: A proposal while a yes cannot be judged

- **WHEN** a store holds a yes that cannot be judged, and an agent proposes
- **THEN** the command is refused with the ledger's reason, and the store holds no new event

#### Scenario: The ledger reads again

- **WHEN** the ledger of that store then reads and holds the yes's key, and the agent proposes again
- **THEN** the store takes the proposal

### Requirement: The tables hold the plan as the rules leave it in the store's order

The store's tables SHALL hold the plan, its proposals with their parts and answers, and each bolt's owner that Rollway's rules leave, judging each event's act in the store's order against what the events before it left. Each event SHALL change them only as its act does, and by what it adds: a proposal's place, point and reasons, an answer's notes, each act's signature, a unit's launch, place, branch, where a unit or a bolt landed, a policy's setter, a bolt owner's branch, and each event's time.

#### Scenario: Read back as written

- **WHEN** a proposal that makes a bolt with two units is made and approved, and one unit is then started and merged
- **THEN** the tables give the bolt open at the head of its repository's line, made by the proposal, the merged unit with its place, branch and revision, the other unit queued, and the proposal approved

#### Scenario: A policy and two approvals read back

- **WHEN** an open bolt is set manual by `member-7f3a`, then approved at one head by `member-7f3a` and at the same head by `member-91c2`
- **THEN** the tables give the bolt manual, set by `member-7f3a` at the policy's time, and both approvals in the store's order, each with its artifact, its approver, its time and its signature

#### Scenario: A unit's run

- **WHEN** a queued unit is started by a `v1.UnitStarted` and merged by a `v1.UnitMerged`
- **THEN** the tables give the unit merged with its place, branch and revision

#### Scenario: A unit's try

- **WHEN** a queued unit is started by a `v1.WorkAttemptStarted` and merged by a `v1.UnitMerged`
- **THEN** the tables give the unit merged with its launch, its branch and its revision, and no place

#### Scenario: A bolt's owner read back

- **WHEN** a proposal that makes a bolt is made with that bolt's owner from `intent`, the bolt is then owned again from `drive`, and the proposal is approved
- **THEN** the tables give the bolt open, with its newest owner, from `drive`, and the branch and the time of the second `v1.BoltOwnerSet`

#### Scenario: A proposal's parts and answers read back

- **WHEN** a proposal is made with two parts, member A's and member B's, A's part is sent back with notes and then approved, and B's part is approved
- **THEN** the tables give the proposal approved, its parts set with each part's owner, intents, bolts and units, and each part's answers in the store's order, each with whether the rules keep it, its notes, signature and time, and the standing's reader gives each part's newest answer

#### Scenario: A bolt left with no owner read back

- **WHEN** an open bolt owned by member A from `intent` is left with no owner by a `v1.BoltOwnerRemoved`
- **THEN** the tables give the bolt with no owner, from `left`, with no intent, and the branch and the time of the `v1.BoltOwnerRemoved`

#### Scenario: Any sequence of acts

- **WHEN** any sequence of acts is committed to a store in turn, each whether the rules take it or not
- **THEN** after each event, the plan, the proposals with their parts and answers, and the owners that the tables give equal those that the rules give, judging the same acts in the same order and passing over each act that they refuse

### Requirement: The tables hold what an answered proposal found

The store's tables SHALL hold, for each proposal that an answer ended, what the proposal touches of the plan as the answers found it, each bolt and unit as the answer that settled it did. While the proposal waits they SHALL hold that only of what is settled.

#### Scenario: A yes read back

- **WHEN** a proposal that changes a queued unit's words is approved
- **THEN** the tables give the unit with its new words, and the proposal with the unit's words before

### Requirement: Each planning object has tables of its own

The store SHALL hold bolts, units, proposals, elaborations and milestones each in tables of its own, and the rules SHALL give each its own states. No table SHALL hold two of them told apart by a text, and no kind, plugin or setting SHALL add one or change its form (`planning-objects-are-fixed-in-code`). A table SHALL name an intent by its name or its version and hold none of its words, and SHALL hold no stage of a unit's or an elaboration's kind.

#### Scenario: A unit and an elaboration of one intent

- **WHEN** a unit and a next elaboration of one intent are in the store
- **THEN** `units` holds the first and `next_elaborations` the second, each with its own state, and the elaboration's row names the intent by its version

### Requirement: The tables hold the drive's milestones

The store's tables SHALL hold each milestone that the rules leave, by its place in the drive's order, with its targets and its state, a dropped one too. They SHALL hold the word that ended each target in words, with its signature and time, and the targets, each at its version, and the time with which a milestone was reached.

#### Scenario: A milestone reached read back

- **WHEN** a member makes a milestone of a target in words and a claim's target, ends the first with words, and the milestone is reached
- **THEN** the tables give it reached, with the versions and the time, and the word with its signature

### Requirement: The tables hold each try that merged nothing

The store's tables SHALL hold each launch of a unit that ended with nothing merged, in the order of the tries: its outcome, the words of its end, the head that flume kept, the launch, the place where its start named one, and the branch where it ran, and the words and the time of the retry after it, with the member or the place that asked. They SHALL hold the same of a bolt's launch, but no place and no branch, and whether the bolt came back.

#### Scenario: A try read back

- **WHEN** a started unit's launch ends dropped, and the unit is tried again with words
- **THEN** the tables give the unit queued, with one try that holds its launch, its outcome, its branch, the place where its start named one, and the retry's words, its time and who asked

### Requirement: An event that the rules refuse in the store's order is passed over

Where Rollway's rules refuse an event's act against what the events before it in the store's order left, the store SHALL pass the event over. The tables of the plan and its proposals SHALL stay as they were, and `passed_over` SHALL hold the event's number in the store's order, its name, the rule and its words, the client id of the copy that committed it, the proposal, bolt and unit that it names, and the place, the member and the signature that it gives.

#### Scenario: Two hosts propose for one repository

- **WHEN** the store's order holds two `v1.ProposalMade` for `boomdrivedev/rollway`, each made at the same head on its own host
- **THEN** the tables hold the first proposal, waiting, and no row of the second, and `passed_over` holds the second event under `repository-waits`, with the client id of the second host's copy, the second proposal's id and its place

#### Scenario: A yes that does not count

- **WHEN** the store's order holds a yes whose notes changed after its signature, and then the member's own yes
- **THEN** `passed_over` holds the first under `act-not-counted`, and the tables hold the proposal approved by the second

#### Scenario: What an event passed over names

- **WHEN** the store's order holds two `v1.BoltPolicySet` of `manual` of one open bolt, each by a member on their own host, and two `v1.ProposalChanged` numbered 1 of one waiting proposal, each signed by a member
- **THEN** `passed_over` holds the second policy under `bolt-manual`, with its bolt, its member and no place, and the second change under `change-out-of-order`, or under `act-not-counted` where its signature does not count, with its proposal, its signature and no place, each with the client id of the copy that committed it

#### Scenario: A wait on a merge into another open bolt, from an older build

- **WHEN** the store's order holds a `v1.UnitAdded` or a `v1.ProposalMade`, and its yes, whose unit waits for a unit that merged into another bolt, which is then still open, and after them the start and the merge of that unit and an act on another bolt
- **THEN** the store opens, `passed_over` holds the unit's event under `wait-across-bolts` and each later event that needs it, the tables hold no row of that unit, and the act on the other bolt is taken

### Requirement: The store's tree grows with every event

The store's tree, by whose heads a signed act says how far its member read, SHALL grow with every event of the store's log, one that is no act and one that Rollway reads nowhere among them. An event of version 1 whose name Rollway's build does not know SHALL stop no opening and no later event. The build's heads SHALL then end at the event before it, and an act that the build makes SHALL name that head as how far its member read.

#### Scenario: An event that Rollway reads nowhere

- **WHEN** the store's order holds a `v1.BoltMergeStatusChanged` and then a `v1.ProposalMade`
- **THEN** the tables hold the proposal, waiting, and a yes that reads up to the last of them counts

#### Scenario: An event of a name that the build does not know

- **WHEN** the store's order holds a proposal and then an event of version 1 whose name the build does not know, and a member approves the proposal
- **THEN** the yes names the head at the event before the unknown one, and it counts

### Requirement: A command holds the store only while it reads or writes it

Where no resident serves a drive's store, a command SHALL open it only to read it or to write one act, and SHALL shut it after. While another process holds the store, the command SHALL wait for it up to 30 seconds, then refuse, naming the store and that another process holds it.

#### Scenario: Two writes at once

- **WHEN** one write holds the drive's store, and a second write opens it
- **THEN** the second waits, writes its act once the first shuts the store, and the store holds both events

#### Scenario: A store held past the wait

- **WHEN** another process holds the store `rollway_local` for longer than 30 seconds
- **THEN** the write is refused, naming `rollway_local` and that another process holds it

### Requirement: A write waits for its events to reach the cloud

Where the store has a backend, a write SHALL wait for its events to reach the cloud, up to 30 seconds, before it shuts the store. An event not pushed by then SHALL stay on the host's copy, and the write SHALL say that its events wait. The answer of a command that wrote no signed act SHALL be as it would have been.

#### Scenario: A write while the cloud does not answer

- **WHEN** an act is written to a drive that an account's `host.toml` names with `rollway` among its stores, and the cloud does not answer
- **THEN** the write takes the act once the wait of 30 seconds ends, and the host's copy holds its event, waiting to be pushed

### Requirement: A command begins from what the cloud holds

Where the store has a backend, each read and each write of a command SHALL first wait, up to 10 seconds, until the host's copy holds every event that the store's object held when the sync connected. A planning run's commands SHALL do the same. A command that only reads SHALL wait less, as the requirements of such a command say. A store with no backend SHALL wait for no pull (`a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up`).

#### Scenario: A unit that the cloud started

- **WHEN** the host's copy holds a queued unit, the cloud's broker then writes its `v1.UnitStarted`, and `rollway plan` or `rollway show` of the unit runs
- **THEN** its first answer gives the unit as started

#### Scenario: A planning run's look

- **WHEN** the host's copy holds a queued unit that names a claim of the brief at another version, the cloud's broker then writes its `v1.UnitStarted`, and `rollway planning walk` runs
- **THEN** the walk gives the unit as in flight

#### Scenario: A read of a drive with no cloud

- **WHEN** `rollway plan` runs on a drive that no account's `host.toml` attaches
- **THEN** it answers with no wait for a pull

### Requirement: A command that only reads answers at once without the cloud

`rollway plan`, `rollway show`, `rollway proposals`, `rollway milestones` and `rollway status` only read. On a drive with the cloud, each SHALL first try one connection to the cloud, for up to 1,000 milliseconds. Where there is none, it SHALL answer from the copy as last read with no other wait. The sync SHALL ask the cloud for the newest events while the command reads.

#### Scenario: A read with no network

- **WHEN** no connection to the cloud can be made, and `rollway plan` runs on a drive whose copy caught up before
- **THEN** it answers from the host's copy with no wait for a pull, and its first line says that the cloud can't be reached and how old the copy is

#### Scenario: The milestones with no network

- **WHEN** no connection to the cloud can be made, and `rollway milestones` runs on a drive whose copy caught up before
- **THEN** it answers from the host's copy with no wait for a pull, and its first line says that the cloud can't be reached and how old the copy is

### Requirement: A command that only reads waits the cloud's usual time

Where a command that only reads has a connection to the cloud, it SHALL wait up to 2,000 milliseconds for the ledger's head, and up to 2,000 milliseconds for the copy to catch up. Where the first gets no answer, it SHALL NOT wait for the second. Where the host never read the one that it waits for, that wait SHALL be up to 10 seconds.

#### Scenario: A read that the cloud answers in its usual time

- **WHEN** the cloud answers the pull of `rollway plan` within 2,000 milliseconds
- **THEN** the answer holds what the cloud held, and says nothing of a last reading

### Requirement: A computer with no key for the cloud waits for no answer of it

On a drive with the cloud, each command SHALL look once whether the computer keeps the key that its `host.toml` signs in with. Where it keeps none, the command SHALL wait for no answer of the cloud: not for the ledger's head, the store's events or a push. A key store that does not answer SHALL NOT count as one that keeps no key.

#### Scenario: A computer with no key

- **WHEN** an account's `host.toml` attaches the drive, the computer keeps no key for it, and `rollway plan` runs
- **THEN** it answers from the host's copy with no wait for the cloud

#### Scenario: A key store that does not answer

- **WHEN** the computer's key store does not answer whether it keeps the key
- **THEN** the command does not say that the computer has no key for the cloud

### Requirement: A computer with no key for the cloud says so and what to do

Where the computer keeps no key for the cloud, and a command goes on from the copy as last read or is refused as a planning run is, its words SHALL say so, and not that the cloud can't be reached or that the copy did not catch up. They SHALL say to attach the computer again with an attach code from the account's Machines page, whose address they give, by the command that the page shows (`a-wait-or-a-failure-shows-where-the-person-acted`).

#### Scenario: The first line on a computer with no key

- **WHEN** an account's `host.toml` attaches the drive, the computer keeps no key for it, and `rollway plan` runs
- **THEN** its first line says that the computer has no key for the cloud, how to attach it again and how old the copy is

### Requirement: A command that waits for the cloud says so

Where a wait for the cloud's events, for its ledger's head or for a push lasts longer than 2,000 milliseconds, a command SHALL say on standard error what it waits for, each such thing once. With `--json`, and in a planning run, it SHALL say nothing of it.

#### Scenario: A command that writes says that it waits

- **WHEN** the cloud does not answer, and `rollway propose` runs
- **THEN** it says after 2,000 milliseconds that it waits for the cloud, and waits on to the end of its bound

### Requirement: A copy that has not caught up answers as last read

Where the host's copy does not catch up in that time, a command other than a planning run's SHALL go on from the copy as it is, SHALL NOT fail for it, and SHALL wait for no other pull. Its answer's first line, or the end of its refusal's words, SHALL say that it is as last read, with when the copy last held all that the cloud held and how long ago that is, or that it never did on this host. The answer's JSON SHALL have `as_last_read`: that moment or null as `since`, and why as `why`.

#### Scenario: A read while the cloud does not answer

- **WHEN** the cloud takes the connection and answers no pull, and `rollway plan` runs on a drive whose copy caught up before
- **THEN** it answers from the host's copy once the wait ends, its first line gives the moment at which the copy last caught up, and its JSON gives that moment as `as_last_read.since`

### Requirement: A planning run plans only from a copy that caught up

Where the host's copy does not catch up in that time, each command of `rollway planning` SHALL be refused with why, and SHALL commit and write nothing from that copy, since the run acts on what it reads (`a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up`).

#### Scenario: A planning run while the cloud does not answer

- **WHEN** the cloud answers no pull, and `rollway planning walk` runs
- **THEN** it exits 1 saying that the copy of the store has not caught up with its object, and commits nothing

### Requirement: The moment at which a copy caught up is kept

Rollway SHALL keep the moment at which a drive's copy last caught up with the cloud in `read/rollway_<drive>` of its state folder. An answer from a copy that caught up SHALL have no `as_last_read`.

#### Scenario: A read that the cloud answers

- **WHEN** the cloud answers the pull of `rollway plan`
- **THEN** `read/rollway_<drive>` of the state folder holds the moment, and the answer's JSON has no `as_last_read`

### Requirement: A drive's store opens in the folder that holds it

Rollway SHALL open a drive's store in the folder that holds it, its data folder first, then its state folder. A store that neither folder holds SHALL be made in the data folder where it has no backend, and in the state folder where its backend is the cloud's object. Rollway SHALL move no store's folder.

#### Scenario: A synced drive's new store

- **WHEN** an act is written to a drive that an account's `host.toml` names with `rollway` among its stores, and neither folder holds the drive's store
- **THEN** `stores/rollway_<drive>/` of the state folder holds the store, and the data folder holds no store of the drive

#### Scenario: A store that the state folder holds

- **WHEN** the state folder holds a drive's store with an act's event, and no account's `host.toml` names the drive
- **THEN** a read of the drive gives the plan with that act, from the store in the state folder, and the data folder holds no store of the drive

### Requirement: The store's tables name the build that filled them

Rollway SHALL open a drive's store with its build, the tree id and the build that `rollway --version` names, so that the store's tables name the build that filled them. Where the tables were filled by another build, they SHALL be built again from the store's events before Rollway reads them.

#### Scenario: The build that an opening gives

- **WHEN** Rollway opens a drive's store
- **THEN** the opening's build is named `revision <id>, built by <build>`, with the tree id and the build that `rollway --version` prints

#### Scenario: Tables that another build filled

- **WHEN** a drive's store holds acts that one build wrote, and another build opens it
- **THEN** the plan that the second build reads is the plan that the store's events give

### Requirement: Rollway names each event by the Rust that weir writes

Rollway's rules and its command line SHALL take each event's name from the Rust that weir writes from the pinned copy, and no expression of their code outside tests SHALL spell an event's name. Each reading of the store that selects events by name SHALL select each event that the rules read as its act, and a test SHALL hold each such selection to the Rust's list of names.

#### Scenario: A unit's landing selects each merge

- **WHEN** the tests read which events of the Rust's list of names the rules read as a unit's merge
- **THEN** it is the event that a unit's landing selects, `v1.UnitMerged`

#### Scenario: The sheet selects each answer

- **WHEN** the tests read which events of the Rust's list of names the rules read as a whole answer, and which as a part's answer
- **THEN** the one is `v1.ProposalAnswered`, and the other `v1.ProposalPartAnswered`, the events that a proposal's sheet selects

### Requirement: The tables keep each wait of a unit as its event names it

The store's tables SHALL hold each wait of a unit, of the plan and of a proposal, by its place in the unit's list, so a unit that names one unit twice among its waits SHALL have the same hash read from the tables as read from the log.

#### Scenario: A wait named twice

- **WHEN** a proposal's unit names one unit twice among its waits, and a member approves the proposal, sends it back or drops it
- **THEN** the answer counts, and the tables and the log give the unit both waits

### Requirement: The tables hold the position and when each unit entered the plan

The store's tables SHALL hold the greatest `seq` of the unit runs in the store that the rules took, and 0 where it took none. A run that the rules passed over SHALL not move it, and nor SHALL the end of a bolt's launch, which changes nothing of the plan. They SHALL hold when each unit entered the plan: the time of the answer that made it work. An answer that the rules passed over SHALL NOT change that time.

#### Scenario: The greatest number of a run

- **WHEN** the store takes proposals, then runs with `seq` 20, 131 and 44 in that order
- **THEN** the position is 0 before the runs, 20 after the first, and 131 at the end

#### Scenario: A run that the rules passed over

- **WHEN** the store holds a merge of a unit that the plan does not hold, with `seq` 9007199254740991
- **THEN** the rules pass it over, and the position stays as it was

#### Scenario: The end of a bolt's launch

- **WHEN** the store takes the end of the launch of a bolt that the plan holds, with `seq` 9007199254740991
- **THEN** the position stays as it was

#### Scenario: When each unit entered

- **WHEN** a proposal is approved and answered again later, and another proposal of one bolt is approved in two parts
- **THEN** the first proposal's unit entered at the first answer, and the units of both parts at the last part's answer

### Requirement: The tables hold by which event work entered the plan

The store's tables SHALL hold of each bolt and each unit the number, in the store's order, of the event that put it in the plan: the yes or the drop that made it work, or the act that added the unit.

#### Scenario: Two yeses read back

- **WHEN** a proposal is made, a second one is made and approved, and then the first is approved
- **THEN** the tables give the second one's unit a lower number than the first one's

### Requirement: The store takes each amendment and judges none

The store SHALL take each `v1.WorkAttemptAmended` that has the published form, also one that it holds already and one of work that is over. The event SHALL change nothing of the plan, and the store SHALL NOT name it among the events that it passed over. A read SHALL give the amendments in the store's order, each whole, with its unit, its launch and its host.

#### Scenario: An amendment, again, and of ended work

- **WHEN** the store is given an amendment of a started unit, the same event again, and an amendment of a unit that merged
- **THEN** its log holds the three, the plan is as before, nothing is passed over, and a read gives the three in that order

#### Scenario: An amendment and the store's tree

- **WHEN** a member approves a proposal after an amendment entered the store
- **THEN** the yes names the head at the amendment, and it counts

### Requirement: The tables hold a bolt's start

The store's tables SHALL hold of each bolt whether it has started, and the launch and the branch that its last start named, as the rules leave them. A bolt's start SHALL not move the position in flume's store. A start that the rules refuse SHALL be passed over, as each act is.

#### Scenario: A bolt's start read back

- **WHEN** a bolt is started by a `v1.WorkAttemptStarted`, its launch ends dropped, a member tries it again, and it is started a second time
- **THEN** the tables give the bolt as started by the first launch, then as back with one try that holds that launch, and at the end as started by the second launch, each start with its branch

#### Scenario: A second start of one try

- **WHEN** the store's order holds two starts of one bolt's first try
- **THEN** the tables hold the first, and `passed_over` holds the second under `launch-not-last` with the bolt's id

### Requirement: The store holds that a bolt's branch was made

The store SHALL take a `v1.BoltBranchCreated` with the bolt, its launch, its branch, and the number and the time of that launch in flume's store. The event SHALL change nothing of the plan and SHALL not move the position in flume's store. The store SHALL give which launches its log holds one of.

#### Scenario: A branch's record read back

- **WHEN** the store takes the `v1.BoltBranchCreated` of a started bolt's launch, whose number is past the position
- **THEN** it gives that launch as one whose branch was made, and the plan and the position are as before

### Requirement: A command reads and writes through the resident

Where `rollway host` serves a drive's store, each command of Rollway's, a run that the resident started among them, SHALL read and write the store on the resident's socket, and SHALL open no store of the drive. Its answer, its refusals and its waits for the cloud SHALL be those that it gives where it opens the store by itself.

#### Scenario: Each answer with and without a resident

- **WHEN** `rollway plan`, `show`, `status` and `proposals`, an approval, a drop and a refused act are run on one plan, with a resident and without one
- **THEN** each gives the same answer both ways, and with a resident no command opens the store

#### Scenario: The resident's own run

- **WHEN** the resident starts a run, which records a unit's start and its landing
- **THEN** the run's events go through the resident, and it holds the store from its start to its end

### Requirement: One read gives the store at one moment

What a command reads through the resident SHALL be the store's log and tables as they stood at one event, whatever is written meanwhile.

#### Scenario: A write during a read

- **WHEN** an act is written while a command reads a plan of a thousand events
- **THEN** the command's answer holds the act in its log and in its tables, or in neither

### Requirement: An act is judged again where another write came first

A write through the resident SHALL be judged at the store's last event and SHALL commit only where that is still the last. Where another write came first, it SHALL read and judge again, up to 32 times, and then refuse, saying that others write the store.

#### Scenario: Two approvals at once

- **WHEN** two commands judge the same proposal as waiting, and one commits its answer first
- **THEN** the other judges again, is refused by the rule that an answered proposal takes no answer, and the store holds one answer

### Requirement: A commit with no answer is looked for and not repeated

Where the resident ends, or says that it does not know whether it holds a commit, before the command has its answer, the command SHALL read the store again. Where the store holds the events, the write SHALL stand. Otherwise the command SHALL fail, SHALL say that nobody knows yet whether it was written and how to see it, and SHALL NOT write it a second time.

#### Scenario: The resident is killed after a commit

- **WHEN** the resident takes a commit and is killed before it answers
- **THEN** the command reads the store by itself, finds its events, and answers as for any write

### Requirement: A command opens the store where the resident does not serve it

Where no resident answers, or it does not hold the drive's store, a command SHALL open the store by itself. While it waits for a store that another process holds, it SHALL ask the resident again at each try, and go on through it once it serves the store.

#### Scenario: No resident

- **WHEN** a command runs where nothing answers on the resident's socket
- **THEN** it opens the store, reads or writes it once, and shuts it

#### Scenario: A resident that starts meanwhile

- **WHEN** a command finds no resident, and one starts and takes the store before the command opens it
- **THEN** the command reads through the resident, and is not refused

### Requirement: The store counts by the ledger that the command read

Each read and each write through the resident SHALL count its members' acts by the drive's ledger as the command read it just now. Of a drive that counts by the computer's own ledger, the command SHALL hand Timber's answer to the resident, which SHALL check it from the first entry as a command does, and refuse one that does not go on from the last that Rollway took. Where the ledger changed, the tables SHALL be made again before the answer.

#### Scenario: A key that is revoked

- **WHEN** the owner revokes a key while the resident runs, and `rollway show` is run on a proposal that this key approved past the last head
- **THEN** its answer says that the approval does not count, with no new start of the resident

#### Scenario: A ledger that another program made

- **WHEN** a caller hands the resident a ledger that begins with another owner's entry
- **THEN** the resident counts no act by it, and the next command that gives Timber's own answer reads the plan as before

### Requirement: A command of another build borrows the store

A command whose build is not the resident's SHALL read none of its tables. Where the resident does not give way to the command, the command SHALL ask it to lend the store. The resident then SHALL shut the store, and the command SHALL open it by itself for its one read or act. The resident SHALL take it back once the command's connection ends, or after 2 minutes, and SHALL go on running.

#### Scenario: A newer command beside an older resident

- **WHEN** `rollway plan` of another build, which gives no newer version, is run while the resident holds the store
- **THEN** it answers from tables that its own build filled, and the resident then serves the store again from tables that its build filled

#### Scenario: A command that dies with the store

- **WHEN** a command that borrowed the store is killed
- **THEN** the resident serves the store again, and the log holds each event that it held

### Requirement: The tables hold what of a proposal is work

The store's tables SHALL hold, of each proposal, which bolts and units each answer made work or took out, with what of the plan they touch as that answer found it, and each yes that stands for a bolt that is not work yet. The standing that the tables give SHALL be the one that the rules leave.

#### Scenario: One bolt of three read back

- **WHEN** a store takes a yes for one of a proposal's three bolts, is shut, and is read again
- **THEN** the standing has that bolt as work and the other two in the waiting proposal, and a yes for one of them is taken

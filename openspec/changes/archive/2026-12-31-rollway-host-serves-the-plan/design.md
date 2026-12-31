# Design

## Context

See `proposal.md` for the reason. Paths are those of `crates/rollway-command/src` unless they name another folder. What stands on the bolt at 5d3fd5ff:

- `store/drive_store.rs`: `DriveStore` opens the store for one read (`reading`, `reading_to_sign`, `read`) or one write (`write_all`) through `opened`, and shuts it. A read is a closure over `Reading`, which runs SQL on LiveStore's tables and log. Every command, `heads::give` and each run go through it.
- `ledger.rs`: the materializers count each member's act by a `Ledger` that the opening is given. Another ledger makes the tables again at the next opening (`Ledger::named`).
- `resident/drive.rs`: a look opens the store where the file of its log changed, and one task keeps one drive.
- `commands/follow.rs`: a run looks again after 2 to 10 seconds. While the drive joins a cloud, it makes a pass at least each minute, since the end of a join is in no store.
- `new_work.rs`: `AskNewWork` answers `NewWork`, whether new work may start in a drive. It is a field of `Host` and of `Hosting`. A look reads the store again where the answer changed, and `Settled::held` says whether new work was held back at a run's end.

Weir at the pin 0b7ebf94 is at `~/.cargo/git/checkouts/weir-*/0b7ebf9/crates/weir-resident/src`. `serve/mod.rs` has `Serving`, which gives the three calls, and the trait `Asks`, by which a tool answers asks of its own on the same socket. `serve/wire.rs` has their lines, and `serve/connection.rs` has `Connection`, which the caller uses too. `OpenStore`'s `commit_at`, `states` and `ending` are private to Weir, so a commit that names the last event goes through the socket.

The pattern is Millpond's. Read it with `git -C /Users/chuck/Code/boomdrive/boomdrivedev/millpond show origin/main:crates/millpond/src/store/led.rs`, and `resident/asks.rs` and `resident/drive.rs` beside it, with their tests.

Flume does not serve Weir's three calls. Its resident's own socket gives what this needs, as `flume-host-serves-status-and-its-subscription-on-its-socket@04e313cc0cc9` says: read `git -C /Users/chuck/Code/boomdrive/boomdrivedev/flume show origin/main:crates/flume/src/served.rs`, whose first 200 lines give each line.

Measured on 2026-12-30: the plan's store of the drive `local` held 97 events with 98 KB of arguments. Flume's document for `{"ask":"subscribe","line":true}` had 9 KB on one Flume and 129 KB on another.

```mermaid
flowchart LR
  cmd["a command, or a run"] -->|"read, commit, settle"| sock["host.sock"]
  page["another caller"] -->|"after, subscribe, commit"| sock
  sock --> host["rollway host"]
  host -->|"holds open"| store[("Rollway's store<br/>of each drive")]
  store -->|"each event"| look["a look at the drive"]
  flume["flume host"] -->|"a change, then its launches"| look
  minute["each minute"] --> look
  look -->|"where due"| run["rollway run --follow"]
  host -->|"news"| run
  timber["timber's socket"] -->|"the ledger, at an opening"| host
```

## Goals / Non-Goals

**Goals:** each rule of a read, a write and a judgement stays in one place for both ways to the store; a read is of one moment; nothing of a silent tool reaches a client, another drive or the stop.

**Non-Goals:** the parts that `proposal.md` leaves out. The resident judges no act for a command. No gain in the speed of a command is claimed.

## Decisions

### 1. The resident leads the stores

`resident/lead.rs` keeps one `Lead` for each drive: the `Arc<OpenStore>`, the ledger that fills its tables, the `host.toml` that attaches it, and whether it is lent. `DriveStore`'s own `opened` makes the opening, so the check of the ledger's heads against the store's tree and the refusals stay as they are. `Holding` keeps its store in an `Arc`.

`Host::until_a_signal` makes one `Serving` after `Children::own` and before a drive is kept, with `About` from `rollway --version`'s tree and build, and listens at `host.sock` in the state folder. Where `listen` fails, the resident ends with that error and has opened nothing. Commands would else wait for a store that nobody serves.

A drive's task opens its store before its first look, where `DriveStore::is_there` finds the store's folder. A drive that an account attaches and whose folder is missing here gets no store by the resident (use the folder, not `is_there`'s second half). An opening that fails is said once in the log, and is tried again each minute. A store that LiveStore shut (`OpenStore::closed`) is let go and opened again the same way.

At the reading of the files each minute, a drive's task compares `Accounts::naming` with what the store was opened with, and opens the store again where they differ. While a file does not read, it does nothing of this. A drive that goes has its store shut. The stop shuts each store within its 10 seconds.

### 2. One turn for each drive

Each `Lead` has one async lock, the drive's turn. Under it are: the copy of a read, an opening and a shut. None of them waits on a tool or the cloud. Before the turn, in the caller's own task, are the wait for the catch-up and the read of an account's ledger copy. The commit is Weir's and takes no turn. It needs none, since it names the last event.

An opening in the turn is given a ledger that was read already. To this end split `opened_by_its_ledger` into the read of the ledger and the opening by it.

### 3. The asks of Rollway's own

`store/led.rs` holds both ends' lines, each with `PROTOCOL`, 1. An ask has the key `ask`, so `Serving` passes it to the `Asks` of `resident/asks.rs`.

| Ask | Answer |
|---|---|
| `{"ask":"read","store":id,"ledger":L,"within_ms":n}` | `head`, then each `table` with its rows, then `read` |
| `{"ask":"settle","store":id,"within_ms":n}` | `{"settled":{"waiting":n}}`, after the store's events reached the cloud or the time passed |
| `{"ask":"news","store":id}` | `{"news":{}}` at each event of the store and each change that Flume tells, until the caller goes |
| `{"ask":"lend","store":id}` | `{"lent":{}}`, once the store is shut |

Each can be answered `{"refused":…}` in Weir's form. `head` gives the client ID, the log's last number, how many events wait for the cloud, whether the copy caught up or why not, and the name of the ledger that fills the tables.

**The copy.** `read` waits up to `within_ms` for `caught_up`, then takes the turn, brings the tables to the ledger `L` (decision 4) and reads whole each table of `tables::tables()` and the log's rows into memory. It gives the statements that made them, from `sqlite_master`, one row on a line. The tables and the log are of two databases, so it reads the log's last number and the newest number of `store_tree` before and after, and reads again where one moved or where `store_tree` differs from the log's newest event of a name that this build knows. The lines are written after the turn, so a slow caller holds nobody.

The command loads the copy into SQLite in memory by `rusqlite`, which LiveStore has in the build at 0.37 already. A new trait in `store/held.rs` has what `Reading` takes of a store: rows of the tables, rows of the log, `events` by names, the client ID, the ID, and how many events wait. `OpenStore` and the copy each implement it, and `Reading`, `Head` and `has_settled` take the trait. One shared suite of tests runs over both, so a query answers the same either way. A value of a type that the copy can't hold is a refusal and never left out.

Not taken: an ask for each query, since a read makes several, and a write between two of them gives a plan that never was. Not taken: the command replays the events by its own materializers, since each of them reads the whole standing, so that a read would cost as much as making the tables again. Not taken: the command opens the files of the store beside its leader (`a-tool-opens-its-store-for-a-drive-through-weir-resident@816b9eb228c1`).

### 4. The ledger comes with the command

The resident may ask Timber on its socket alone, and on a computer with no service of Timber's nobody answers there. Only a command may ask Timber's program. So `L` is one of these:

- `{"own": A}`: Timber's answer to `Question::Ledger` as the command got it, given, absent or unread. The resident reads it through `Source::host` with a `timber::Ask` that gives `A`, so the entries go through the same check from the first entry, the same kept domain and the same `last.json` as in a command. The same `A` as before is read once.
- `{"account": "<name>"}`: the name of the read that the command made of the account's ledger. Where the resident's read has another name, it reads its host's copy again with `Wait::None`, which the command has just brought up to date.
- `{"unread": why}`: neither was there to read, as for an accounts folder that is unknown.

Where the name of the read differs from the one that fills the tables, the resident opens the store again by the new one, in the turn. The command holds its own `Ledger` to the roots of the copy's log (`Ledger::held_to`) and compares names with `head`. Where they differ, it reads its ledger and asks again, `OPENINGS` times in all, and then refuses as today.

Without a command, at its start and as it opens a store, the resident takes the last ledger that it was given, else asks Timber's socket for 5 seconds at most in the drive's own task, else goes on with a ledger that does not read. Where Timber takes the connection and answers nothing, the log says so once for all drives, until an ask is answered or finds nothing that listens. Where nothing listens, it says nothing. Timber is asked again at the next opening, and never by the minute. The tables then hold each act as its member gave it, which is enough for a look: a run is started and judges each act by the ledger that it reads. `timber::OnHost` gets a form with a socket and no program for this. `of_resident`'s `Programs` go.

A caller that hands a wrong ledger changes what the tables show until the next command hands Timber's. It writes nothing by that, and each command judges by its own ledger.

### 5. A command's way to the store

`DriveStore` gets the resident's socket as a field, which `of_host` sets and `new` leaves out. So each test of today opens the store by itself. The resident's own `DriveStore`s have none.

`opened` tries, in turns of `LOOKS_EVERY` until `held_for` has passed: the socket, then the opening by itself. A resident that starts meanwhile is thus found, though it never lets the store go. What the socket gives:

- nothing listens, or the resident ends before its hello, or it answers `unserved`: open the store by itself;
- another `PROTOCOL` or build than its own: decision 7;
- no line within 60 seconds: a refusal that names `rollway host` and its process ID.

`Holding` becomes one of two: an open store of its own, or a copy with its connection. The connection is dropped with the holding, so none is open while a key is asked for. The looks at the key of the computer, the reach of the cloud, `Behind`, the words after 2 seconds and `read/<id>` stay the command's: it gives the time that is left as `within_ms`, and takes `why` from `head`.

A write through the resident reads a copy, judges it with the code of today, and sends Weir's `commit` with the copy's last number:

- `committed`: `settle`, then for a signed act a new copy for `has_counted`, then `shut_written` as today;
- refused as `moved`: a new copy, judged again, 32 times in all;
- refused as `unheld`, or the connection ends after the commit was sent: a new read, by the resident or by itself. Where `Reading::holds` finds each event, the write stands. Else it fails with words that nobody knows yet, and `rollway show`;
- any other refusal: its words.

### 6. When the resident looks

`Hosting::keep` waits for the first of: the minute, the next start that a wait allows, the files that do not read, the watch of its store, and Flume's news.

**Rollway's store.** `OpenStore::watch` over `SELECT max(number) FROM store_tree`, as `resident/drive.rs` of Millpond watches its triggers. Each event of a known name moves it. It is marked as seen before a look reads, so an event during the look brings one more. While a child runs, the task waits for its end, and the look after that end reads what came. `Found` is kept by the log's last number, the ledger's name and the answer on new work, in place of the file's `Stamp`, which goes.

**New work.** Each look asks `Hosting::new_work` in `look_beside`, off the runtime's threads and under the halt, as `NewWork::Starts` for a drive with a cloud. It reads this computer's own files and no tool. The answer goes three ways:

- `Known::hears` takes it before the store is read, also where the lead holds no store now, so a change of it ends the waits after runs that ended soon.
- `found_in` compares it with the one of the last `Found`, and sets it as `standing.new_work` before `for_a_run` judges. The end of a join writes no event, so without the comparison the look would keep the old judgement and start no run.
- A settled value counts only where its `held` is as the answer is now.

Asked apart from the store, it can change between the two reads. The next look, a minute later at most, then compares again.

**Flume's store.** `resident/news.rs` is one task for the whole resident:

1. It connects to Flume's socket, says `{"hello":"rollway/<version>"}`, and asks `{"ask":"subscribe","line":true}`. It reads no word of a document. That one came is the news.
2. At each document, and once after each connection, it asks for each drive with no cloud `{"ask":"launches","drive":id,"after":n}`, on a connection of its own as Flume closes each. It gathers the documents of one second into one round.
3. `n` begins at the position of Rollway's store, `Reading::position`, and is then the greatest number that was read, in memory alone. The position that counts moves only with a run's event, in the same transaction (`a-reader-keeps-its-own-position@a8917cf2f18c`). A resident that starts again asks from there and loses nothing.
4. Where a drive has a new record, its task looks. It is given each record's number and `launch_id`, and takes nothing else from them.
5. Where a document brought the round and a drive has no new record, or Flume refuses the ask for it, `Lead::tells_runs` gives its waiting runs a `news` line all the same, on a channel that the drive's task does not follow. A stage that comes to wait on an answer is such a change: it has no launch and no end.

A line has 60 seconds, as Flume's own clients give it, but the subscription, which can be silent for as long as nothing happens. Where a connection fails, the task says it once in the log and tries again each minute. Each wait ends with the stop's token. No drive's task waits for this one.

The name of the socket is `host-<key>.sock` in `$FLUME_USER_SCRATCH`, else in `flume-<uid>` of `/tmp` resolved. The key is the first 10 hex digits of the SHA-1 of the resolved path of Flume's state folder. The claim above gives it as Flume's contract, and Boomdrive forms it the same way (`crates/boomdrive/src/flume_host.rs`). It stands in `flume.rs`, with `sha1` at the lock's 0.11.

**What was settled.** `Settled` gains `flume`, the last number of Flume's store that the run had read. A value without it counts as 0, and 0 is left out of the text, as `held` is where it is false, so such a value has the text that an earlier Rollway wrote. A look passes over a settled value where a record after that number is the plan's. The new function `is_of_the_plan(standing, launches, record)` of `rollway-rules` says so: its `launch_id` is one that the plan's units, their tries, its bolts or the launches that a member took back name. A record with no launch ID is of other work. The numbers and IDs of the plan's records are kept with `Known`, so a look asks Flume nothing.

A settled value thus holds `count`, `store`, `held` and `flume`. A look starts no run where the first three are as they are now and no later record is the plan's. A later record starts one run during a join too: it takes further only what has started, and settles anew with `held` and the new number.

**The run.** `Screen::stopped_within`, where `passes` waits for its next look, ends at news too, from a `News` that asks `{"ask":"news"}` for the drive. The next look comes 2 seconds (`SOON`) after the last at the earliest. The connection has a task of its own. Where it ends, it is tried again at each look of 10 seconds. Without it the waits are those of today.

### 7. Another build

A copy of tables names the build that filled them, and another build reads none of it. So a command compares `revision` and `build` of the hello with its own. Where they differ, or the protocol does, it asks for `lend`, whose line never changes with `PROTOCOL`, then opens the store by itself as today, and keeps the connection until it has shut the store. The resident shuts the store in the turn, answers, waits for the connection's end or 2 minutes, and opens it again. Meanwhile it answers other callers `unserved`, and they open the store by themselves in turn. LiveStore makes the tables again at each change of the build, as it does today between two builds.

It ends no resident, so it holds for an older command beside a newer resident too (`an-older-client-never-ends-a-newer-resident@6fc174497d27`). The unit `rollway-host-gives-way-to-a-newer-one` adds the hand-over.

### 8. The rules that the code keeps

- `rollway-has-a-resident-rollway-host@809eca224870`: decisions 1 and 6. Its point 4 is kept to the letter by decision 4.
- `each-resident-serves-its-stores-to-a-caller-on-the-host@826b5d406c94`: decision 1. The asks of decision 3 stand beside the three calls, as Weir's `Asks` provides for.
- `a-rollway-command-opens-its-store-only-to-read-or-write-it@6e38ed2cb39b`: decisions 5 and 7. It departs from the claim's words in one case: a command of another build opens the store though a resident answers, since `every-copy-of-a-stores-tables-names-the-build-that-filled-them@ccab99c92dd4` lets it read none of the resident's tables.
- `news-from-outside-wakes-a-tool-and-decides-nothing@7655cc680ce2`, `a-reader-keeps-its-own-position@a8917cf2f18c`: decision 6.
- `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`, `a-call-that-can-wait-never-holds-a-queue@86cf773b3995`: decisions 2, 4 and 6.
- `a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself@0474d94a45d6`, `who-signed-is-read-from-the-key@b2256fbe7d64`: decision 4.
- `a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up@7b369038d109`: decisions 3 and 5.
- `a-store-syncs-with-its-object-while-host-toml-names-its-drive@7903314dfdbc`, `every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml@8cda179f9303`: decision 1.
- `a-drive-joins-the-cloud-by-turning-on-its-sync@3e620b576a47`: a look and a run each ask whether new work may start, in decision 6.
- `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`, `a-tool-holds-no-store-or-connection-while-it-waits-on-a-person@3af6b5408f44`: decision 5.
- `residents-speak-json-lines-over-a-unix-socket@e206fd1f4f9f`: decision 3.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: `is_of_the_plan` in decision 6.
- `each-command-runs-through-a-library-call-that-takes-its-outside-services@884771e851c3`: the socket paths of Rollway, Flume and Timber are fields that a test gives.
- `no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`: the log takes no line of Flume's or of a caller, only which tool does not answer and the system's error.
- `a-resident-writes-why-it-ends@9ad81850ea26`: the stop stays as it is.
- `a-tools-dependencies-leave-its-license-free@2803a3e46579`: `rusqlite` and `sha1` are under MIT or Apache-2.0.

## Risks / Trade-offs

- [A Rollway built before this change waits 30 seconds for the store and is refused while the resident runs] → its words name the store and that another process holds it. The program and its resident come from one installation, and a run that is at work across the update ends with the old resident.
- [A command that can't ask Timber hands a ledger that does not read, and the next one that can hands the right one, so the tables are made twice] → each such opening makes them again today too. The store of the drive `local` has 97 events.
- [Each open of the store again ends the subscriptions to it] → a caller asks again from its number. The run's `news` is an ask of Rollway's own, which goes on across an opening.
- [A busy Flume tells changes all the time] → one round a second at most, and a run's look 2 seconds after the last at the earliest.
- [A store grows far past what a copy should carry] → a copy costs what the acts' check reads at each command today, the whole log.
- [A path of the state folder too long for a socket] → the resident ends and names the path, and each command opens the store by itself.

## Migration Plan

Nothing is migrated. The service starts the new resident, which makes the socket and opens the stores. To go back, the service starts the older Rollway, which leaves `host.sock` unused.

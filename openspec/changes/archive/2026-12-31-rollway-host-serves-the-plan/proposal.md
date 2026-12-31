# Proposal

## Why

Something happens, such as a unit that ends in Flume or an answer in another window, and the plan stands still until `rollway host` looks again, up to a minute later. The resident hears of nothing between two looks, and each command opens the plan's store by itself, so nobody else can hold it open and see what enters it.

## What Changes

- `rollway host` holds Rollway's store open for each drive that the computer's `host.toml` files list and that has one here, with a cloud or without. It serves each on its own socket, `host.sock` in Rollway's state folder: the events after a number, a subscription, and a commit that it checks.
- Each command of Rollway's, the resident's own run too, reads and writes through that socket. Where no resident answers, or it doesn't hold the store, the command opens the store for one read or one act, as today.
- The resident looks at a drive at each new event of Rollway's store, at each new launch or end of the drive in Flume's store, and once each minute still.
- A run at work beside the resident looks again at such news, and no longer waits up to 10 seconds.
- A run that settled is started again where Flume holds a later launch or end of the plan's work, and not only at a new event of Rollway's store.
- The resident asks Flume and Timber through their residents' sockets alone, and starts no command of theirs. A command that reads gives it Timber's answer on the computer's own ledger.
- A command of another build than the resident's borrows the store for one read or one act, so no build reads tables that another build filled.

A yes starts its own run as today. No event, no schema and no rule of the plan changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `resident`: it leads and serves the stores, hears of news at once, and asks each other tool by its socket. The requirement that it hears of news at its looks alone goes.
- `drive-store`: a command reads and writes through the resident, and opens the store only where none serves it.
- `background-runs`: a run's file says at its end how far the run had read Flume's store too, and a later launch or end of the plan's work there ends what the run settled.

## Rules that the work keeps

- `rollway-has-a-resident-rollway-host@809eca224870`: the change builds its points 2 and 4.
- `each-resident-serves-its-stores-to-a-caller-on-the-host@826b5d406c94`: Weir's `Serving` gives the three calls on the resident's Unix socket.
- `a-rollway-command-opens-its-store-only-to-read-or-write-it@6e38ed2cb39b`: a command goes through the resident, waits for the cloud as before, and opens the store alone only where none serves it.
- `news-from-outside-wakes-a-tool-and-decides-nothing@7655cc680ce2`: news of Flume only makes a look or a pass, which reads the fact again.
- `a-drive-joins-the-cloud-by-turning-on-its-sync@3e620b576a47`: each look asks whether new work may start in the drive and judges by the answer, so nothing new starts during a join, and its end starts what waited.
- `a-reader-keeps-its-own-position@a8917cf2f18c`: the position in Flume's store is the one that Rollway's tables hold, written with the act that read it. What the resident remembers past it only saves a second look.
- `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`: Flume's news has a task of its own, Timber is asked at an opening alone with a bound, and the stop ends both waits.
- `a-call-that-can-wait-never-holds-a-queue@86cf773b3995`: a drive's turn holds the read of its own store and its opening, and no wait on a tool or the cloud.
- `every-copy-of-a-stores-tables-names-the-build-that-filled-them@ccab99c92dd4`: only a command of the resident's own build reads its tables.
- `a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself@0474d94a45d6` and `who-signed-is-read-from-the-key@b2256fbe7d64`: the resident checks each entry that a command hands it through Weir's reader, from the first, and keeps none on disk.
- `a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up@7b369038d109`: the resident waits for the catch-up that a command asks for before it answers.
- `a-store-syncs-with-its-object-while-host-toml-names-its-drive@7903314dfdbc` and `every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml@8cda179f9303`: the resident takes its drives from Weir's one reading, and opens a store again where its attachment changed.
- `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`: a commit whose answer is lost is looked for in the store, and never sent twice.
- `a-tool-holds-no-store-or-connection-while-it-waits-on-a-person@3af6b5408f44`: a command's connection ends with its read, before a key is asked.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: whether Flume's news concerns the plan is a function of `rollway-rules`.
- `code-behaves-correctly-under-load@7802bfe8bd6c`, `logic-is-tested-as-units-and-few-tests-run-the-binary@9ba7a748b86b` and `a-test-reads-no-file-of-its-hosts-home@ca9854ac7889`: the tests force each order of events in their own folders.
- `a-tools-dependencies-leave-its-license-free@2803a3e46579`: the two crates that the library now names are in the lock already, and the license check reads them.

## What this leaves out

Each part has its unit already, as `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks. The first and the last are units of the bolt `your-plan-outlives-a-restart`:

| Part of `rollway-has-a-resident-rollway-host@809eca224870` | Its unit |
|---|---|
| Point 1: the hand-over to a newer resident, and the start by a command on a bare install | `rollway-host-gives-way-to-a-newer-one` |
| Point 3: Weir's answer whether a drive joins a cloud, which the bolt's `new_work.rs` stands in for with yes, new work may start | `rollway-asks-weir-whether-a-drive-is-joining`, as the archived change `nothing-new-starts-while-a-drive-joins-a-cloud` says |
| Point 7: a yes starts no process of its own | `a-yes-starts-no-process-of-its-own` |

## Impact

- `crates/rollway-command`: the resident's modules, the opening of a store in `store/drive_store.rs`, the ledger's source, the wait of a follow, and the last value of a run's file.
- `crates/rules`: one function, which says whether a launch or an end of Flume is the plan's.
- `rusqlite` and `sha1`, both in `Cargo.lock` already through other crates, become dependencies of the library.
- `README.md`, `CLAUDE.md` and the skill `using-rollway` say what the resident does now.
- A Rollway that was built before this change knows no socket. While the new resident runs, such a command is refused after 30 seconds, since another process holds the store.

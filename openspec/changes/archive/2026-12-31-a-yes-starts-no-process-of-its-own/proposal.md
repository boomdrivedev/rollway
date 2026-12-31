# Proposal

## Why

Your yes starts a run of its own beside `rollway host`, so two things can run your plan, and `rollway run --follow` is a third, which Ctrl-C ends. The resident now hears of a yes at once and starts where no service starts it, so it can be the one thing that runs the work.

## What Changes

- A yes, a retry and a drop write their event and start no run. `rollway host` hears of the event as it enters the store, and starts the drive's run.
- Where the resident ended while your key waited, the command starts one after the write. Where none runs and none can start, the answer says that nothing started and gives `Start it: rollway host`. The yes stands.
- **BREAKING** `rollway run --follow` only shows the work. It makes no pass, starts no run and no resident, and Ctrl-C ends the watching alone. Where nothing runs, it says why and ends. `--recipient` and `--priority` change nothing beside it, and it says so. `rollway run` still makes one pass with both.
- The window of `rollway approve` and of `rollway start` shows the resident's run, and ends nothing but itself.
- Where approved work waits and no resident runs, each command that gave `rollway run --follow` to start it gives `rollway host`.
- The resident takes a yes up at once in the two moments that the yes's own run covered until now: as a run ends, and as a single pass of `rollway run` lets the drive's lock go.
- What goes: `background::begin`, the hidden option `--for-yes`, and the words of an answer whose run's program did not start.

No event, no schema and no rule of the plan changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `background-runs`: the resident alone starts the run of a yes, and a window and `rollway run --follow` only show it.
- `resident`: no run is a yes's own; the resident looks again at once after a run that a yes outlived, and once the lock is free.
- `resident-reach`: `rollway run --follow` only reads; an answer that brings work looks for the resident once more after its write.
- `member-answers`: what an answer says where no resident runs.
- `unit-starts`: a start shows the resident's run.
- `plan-commands`: a retry and a drop start no run, and the command that starts waiting work is `rollway host`.
- `unit-runs`: a follow is the resident's run; its recipient, its priority, its last line in a terminal and a refused drop's words.

## Rules that the work keeps

- `rollway-has-a-resident-rollway-host@809eca224870`: builds its point 7, the last part that stood out. An answer writes its event, and nothing but the resident starts a run.
- `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@7b248f387bd7`: its point 6 says that `rollway run` asks for one pass, and that `rollway run --follow` shows the work and ends nothing when it is stopped.
- `the-service-manager-starts-each-resident@976f5b94d4e5`: a command that changes something starts the resident, and a read starts none. `rollway run --follow` is a read now.
- `a-resident-that-the-service-manager-runs-belongs-to-the-host@8988bb02fd47`: the second look after the write starts the resident by the starter that stands, and by nothing else where that refuses.
- `an-older-client-never-ends-a-newer-resident@6fc174497d27`: the second look asks no resident to end that answers.
- `a-rollway-command-opens-its-store-only-to-read-or-write-it@6e38ed2cb39b`: a window opens no store while it watches.
- `a-tool-holds-no-store-or-connection-while-it-waits-on-a-person@3af6b5408f44`: the second look comes after the key signed, and no connection is held over the touch.
- `a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553` and `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`: whichever run takes a yes up, Flume holds one launch of its unit.
- `news-from-outside-wakes-a-tool-and-decides-nothing@7655cc680ce2`: an event and a free lock only bring a look, which reads the store.
- `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`: the wait for the lock is of the drive's own task and ends at the resident's stop.
- `each-wait-names-whom-or-what-it-waits-on@0976537a1238` and `a-wait-or-a-failure-shows-where-the-person-acted@7b25f335a677`: an answer whose work does not start says so in its own window, with the command that helps.
- `a-figure-a-tool-cannot-measure-is-absent-with-its-reason@dcc7ca47e4d6`: `starts` is null, never 0, where a run can have started the work.
- `an-agent-ends-only-the-processes-it-started@0512a79835ee`: a window signals no process.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: what a person's follow does next is a function of `rollway-rules`.
- `each-command-runs-through-a-library-call-that-takes-its-outside-services@884771e851c3`, `logic-is-tested-as-units-and-few-tests-run-the-binary@9ba7a748b86b`, `code-behaves-correctly-under-load@7802bfe8bd6c` and `a-test-reads-no-file-of-its-hosts-home@ca9854ac7889`: each race is a test with a forced order in the test's own folder, and three tests run the program.

## Impact

- `crates/rollway-command`: `background.rs`, `command.rs`, `commands/{watch,follow,answer,approval,back,start,idle,bolts}.rs`, `commands/mod.rs`, `resident/drive.rs`, `store/{reach,drive_store}.rs`, the example `begins` and the end-to-end tests.
- `crates/rules`: one function.
- `README.md` and the skill `using-rollway`.
- A script that runs `rollway run --follow` to run a plan has to run `rollway host`, or leave the work to the resident.

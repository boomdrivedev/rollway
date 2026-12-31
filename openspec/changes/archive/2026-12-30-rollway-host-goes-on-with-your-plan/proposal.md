# Proposal

## Why

On a drive with no cloud, a yes starts `rollway run --follow` in the background, and nothing starts it again once the computer ended it. After a restart the approved work stands still until somebody types a command. On 2026-12-30 it stood for 56 minutes.

## What Changes

- A new command, `rollway host`: one process for each user on a computer, which stays. It keeps each drive that the computer's `host.toml` files list. At its start and once each minute it starts `rollway run --follow` as its child where a drive has something due and nothing runs it.
- It starts nothing on a drive that an account attaches, nothing on any drive while a `host.toml` does not read, and nothing where all that is left waits for the person.
- A run that died, or ended since Flume was silent, is started again at a later look. One that ends soon again and again waits longer each time, ten minutes at most, and `rollway plan` says since when and why. A new yes or a restart tries at once.
- After a pause the run's lines begin with one that says since when nothing ran, and with how much Rollway went on by itself. A run that ends as the last one did adds nothing to the file of the lines.
- While the resident runs, no command says that nothing runs, and none gives `rollway run --follow` as the command that starts the work. It stays the command that shows it.
- `README.md` says what the computer's service has to give: the command, the `PATH` and the 20 seconds to stop. Another repository writes the service.

A yes starts its own run as today, and no pass changes.

## Capabilities

### New Capabilities

- `resident`: `rollway host`, the one process of a user on a computer that goes on with the approved work of each drive with no cloud: which drives it keeps, when it starts a run and when not, how it waits after a run that ends soon, and how it ends.

### Modified Capabilities

- `background-runs`: the line after a pause, the lines of a run that ends as the last one did, what a run says at its end of what is left, and the words of a yes and of a dead run while the resident runs.
- `plan-commands`: what the plan and the other reads say while the resident runs, and that runs end soon.
- `member-answers`: the command after an approval while the resident runs.
- `unit-starts`: the words of a start whose run did not begin while the resident runs.
- `terminal-output`: the first word of the line after a pause.

## Rules that the work keeps

- `rollway-has-a-resident-rollway-host@809eca224870`: the change builds its point 1, its point 3 and its point 5, and its look of each minute out of point 4. What it leaves out stands below.
- `the-service-manager-starts-each-resident@976f5b94d4e5`: the resident does not end for being idle, a second one ends at once, and no read starts one.
- `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@7b248f387bd7`: the resident runs on a host alone, and only where no cloud leads the drive.
- `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`: the resident waits for no other tool but Timber, at an opening of the store, with the halt of its stop. Flume, Boom and Sluice are asked by the run, a child that the stop ends.
- `every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml@8cda179f9303`: Weir's one reading lists the drives and names each file that does not read.
- `each-process-a-tool-starts-goes-through-weir-residents-child-call@b238a3f99eb0` and `a-memory-kill-ends-only-the-work-it-kills-in@ef0d2cd86a8d`: each run is a child in a process group of its own, and its death ends no more than itself.
- `a-resident-writes-why-it-ends@9ad81850ea26` and `an-older-client-never-ends-a-newer-resident@6fc174497d27`: Weir's `Run` writes the line of the end, and starts no resident older than the newest that ran.
- `a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553` and `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`: a run that is started again makes the same pass as today, which asks for no launch that Flume holds.
- `each-wait-names-whom-or-what-it-waits-on@0976537a1238`: while a run that ends soon waits, the plan gives why and until when.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: what is due and how long a start waits are functions of `rollway-rules`.
- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`: a proposal has a unit for each part that this leaves out, as the table below says.
- `each-wait-of-a-place-on-its-caller-is-one-question@288cbc33acd4`: the resident's run is a follow, so it asks for the one retry of a stage that a restart cut off, by the key of its question. The resident itself asks for none.

## What this leaves out

These parts of `rollway-has-a-resident-rollway-host@809eca224870` stay in the old way when this lands. Nobody reads them as done. Each has a unit in the proposal `01a2c9f71940ce13a5b53785b783f305` of the drive `local`, as `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks:

| Part | What stays meanwhile | Its unit |
|---|---|---|
| Points 2 and 4: the resident's socket, its lead of the stores, the commands that ask it (`a-rollway-command-opens-its-store-only-to-read-or-write-it@6e38ed2cb39b`), and the events of Rollway's and Flume's stores by which it hears of news | It looks at its start and each minute alone, and each command opens the store | `rollway-host-serves-the-plan` |
| Point 1: the hand-over to a newer resident, which needs the socket, and the start by a command on a bare install (`the-service-manager-starts-each-resident@976f5b94d4e5`) | Only the computer's service starts it, or a person | `rollway-host-gives-way-to-a-newer-one` |
| Point 3: nothing new starts while a drive joins a cloud, before its `host.toml` names Rollway's store | A join under way stops no start | `nothing-new-starts-while-a-drive-joins-a-cloud` |
| Point 7: a yes starts no process of its own | A yes starts its own run | `a-yes-starts-no-process-of-its-own` |

The rule holds once the plan has the four, by a member's yes to that proposal, or once a person says that a part is left out. This change lands after that. No agent gives that yes.

The four are in the bolt of this change, since a unit waits only for units of its own bolt or for work that has landed, and each needs `rollway host`. So the bolt reaches main after them, unless the member moves them on the sheet.

Point 6, a unit that the restart cut off, is the unit `a-unit-that-a-restart-cut-off-runs-again`, which the bolt holds already.

## Impact

- `crates/rules`: what waits for a run, and the wait before the next start.
- `crates/rollway-command`: the new module `resident`, the command `host`, a hidden option of `run --follow` for the resident's child, the file of a run's lines, and the words of the commands that name `rollway run --follow`.
- `README.md`, `CLAUDE.md` and `openspec/config.yaml` say that Rollway has a resident.
- No new dependency: the Weir that Rollway pins, 0b7ebf94, holds all that the resident takes. No event and no schema changes.

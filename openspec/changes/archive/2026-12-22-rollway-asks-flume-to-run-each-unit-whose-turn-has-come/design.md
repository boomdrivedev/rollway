# Design

## Context

See proposal.md, Why. What stands at the change's base:

- The rules start a queued unit whose bolt is open, or a chore, once each
  unit that it waits for has merged, and merge or drop a started unit
  (`crates/rules/src/judge.rs`). They take a start in a held bolt, though
  `v1.BoltHeld` says that no unit of a held bolt starts.
- The store speaks version 2, and its tables take the three unit runs. A
  start sets the unit's `place` and `branch`. No column holds `seq`, which
  stays in the log (`store/materialize.rs`, `store/tables.rs`).
- `DriveStore::reading` opens the store for one read, and `write_all`
  judges a list of events in order and commits all of them or none.
- `Accounts::naming` gives the account's `host.toml` that names a drive,
  and that file lists the drive's stores that sync (`store/open.rs`).
- A command takes what it reads from the host through `Host`, whose
  fields a unit test replaces (`commands/mod.rs`, `commands/support.rs`).
- weir-resident's child call has the seam `Run`, which runs a call to its
  end. `Direct` serves it in a process with no resident, and the kit's
  `Scripted` answers each call by its program and its arguments.
- `flume launches --drive <drive> --after <number> --json` gives each
  launch and end past a number, in the store's order, each with its number
  and its place. A launch gives `name`, `kind` as `<source>/<name>@<version>`,
  `repository`, `branch`, `base` and `launched_at`. An end gives `outcome`,
  `commit` and `ended_at`. The answer's `last` is the number of the last
  event read.
- `flume launch` takes a repository as a folder, and `flume clone
  <owner>/<name> --json` gives that folder, or null where the host keeps
  none. A refusal of any flume command with `--json` is
  `{"refused": {"refusal": {"reason": <words>}}}`, with an exit that is
  not 0.
- flume commits a place's launch to its store before it makes the place
  or answers, so a launch that flume answered is in the next read.

The claims that this design rests on:

| Claim | What it settles here |
|---|---|
| `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci@7616574a9089` | Rollway asks flume and writes the runs where the drive has no cloud |
| `rollway-the-familys-planning-tool@e536d0b51425` | the same, in the narrative of the design |
| `each-drive-has-one-broker-that-hands-its-work-to-its-machines@389b813df8bc` | the broker writes them where it has; each run carries its flume number |
| `flume-never-names-a-bolt@a9ad73ec942e` | Rollway names a branch, and no field of flume's names a bolt |
| `every-change-comes-from-an-approved-plan@a31482724555` | only a unit of the plan, which a yes put there, is launched |
| `a-reader-keeps-its-own-position@7cb11001277a` | the position is saved with the act, and flume's store is read through flume |
| `a-rollway-command-opens-its-store-only-to-read-or-write-it@e272fd0fa0b3` | the store is shut while flume works |
| `a-rule-two-tools-apply-has-one-owner@9141538ac2c2` | flume owns where a repository's folder is |
| `a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071` | the position selects its events by their generated names |
| `each-process-a-tool-starts-goes-through-weir-residents-child-call@b238a3f99eb0` | flume runs through the seam `Run`. The claim binds five tools and not yet Rollway, which follows the family's one design |
| `one-live-place-for-each-repository-kind-and-name@96bd66e9aee7` | flume refuses a second live place of one unit |
| `a-planning-launch-reads-the-drive-only-through-its-brief@ce11bd56bf31` | a planning run never runs `rollway run` |
| `logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26` | the pass is tested with a fake flume, and one test runs the binary |

## Goals / Non-Goals

**Goals:**

- A pass that is stopped at any point, or run twice, starts no unit twice
  and loses no start, merge or drop.
- Every rule of the pass is a function over the plan and flume's records,
  tested with no process.

**Non-Goals:**

- A resident or a loop. A pass is one command, and its caller runs it
  again.
- Making a bolt's branch. No accepted claim gives that act to Rollway.
- Taking up a branch that flume kept from an earlier place. flume's words
  name it, and a person decides.

## Decisions

### 1. `rollway run` is one pass: read, write, launch, read, write

1. Where the drive's store is attached, refuse. Else open the store once,
   read the standing, each unit's place and branch, when each queued unit
   entered the plan, and the position, and shut it.
2. Ask flume for the records past the position. Turn them into runs over
   the standing, in memory (decision 4), and write the runs in one commit.
3. Find the units whose turn has come in the standing that those runs
   leave (decision 2), and ask flume to run each (decision 3).
4. Where the pass asked for a launch, ask for the records past the first
   read's `last`, turn them into runs over the same standing, and write
   them.

The runs of step 2 are written before any launch, so a launch follows
only from a plan that the store holds. A unit whose turn comes from an end
read in step 4 starts in the next pass, so a pass always ends.

A refusal in steps 1 and 2 is the command's refusal: nothing was written
or launched. After step 3 the command answers, whatever fails, because
flume holds launches by then. The answer names each one that is not
recorded, and the next pass reads it from flume.

- Not taken: launching from inside `rollway approve`. A merge brings most
  turns, and no Rollway command runs at a merge.
- Not taken: repeating steps 3 and 4 until nothing moves. It adds a loop
  for a case that the next pass covers.

### 2. The rules crate gives the units whose turn has come

`rollway_rules::turns(&Standing)` gives each queued unit whose start the
judge takes and whose bolt is not held, in the order of the repositories'
names, each repository's line, and then its chores, units of one bolt in
the order of the plan. It asks the judge itself, over a copy of the
standing, so the rule of a start has one home.

- Not taken: refusing a start in a held bolt in the judge. A place that
  started just before a hold is a fact, and the store must take it.

### 3. flume runs through the family's child call, and the launch names the branch

`Host` gains `run`, weir-resident's seam `Run`, through which a command
runs each program of the host. `main.rs` binds it to `programs.rs`, which
runs each call through `Direct` on Rollway's state folder, made where it
does not stand, for the child's record. The unit tests bind it to the
kit's `Scripted`. The program is `flume` of the `PATH`, with standard
input empty.

`crates/rollway/src/flume.rs` holds the arguments of `flume launches`,
`flume clone` and `flume launch`, and the reader of each answer. It knows
no unit, no bolt and no pass, so each command that asks flume calls it.
What a unit's launch names, and its brief, are in `commands/run.rs`.

Each of the two reads has the family's limit, `weir_bounded::TRY_FOR`. The
launch has none: a launch that is killed partway can leave a place that
the answer does not name.

`Scripted` gives one answer for one list of arguments, so a test whose
pass launches gives the first read a `last` past its position. The test
that the store is shut runs `Scripted` behind a `Run` of its own, which
opens the store at each call.

A unit's launch is:

```
flume launch --json --drive <drive> --repository <folder> \
  --kind <the unit's kind> --name <the unit's name> \
  --base bolt/<the bolt's name> --brief=<brief> [--recipient <recipient>]
```

A chore has no `--base`, and flume starts it from the repository's default
branch. The kind goes as the plan names it, and flume picks its version.
`rollway run --recipient <recipient>` passes the recipient of each place's
ends on. Without it flume finds one as it does for any launch, and refuses
where it finds none.

The brief is Markdown: the unit's words, `Claims` with each claim as
`<name>@<version>`, `Merged before this unit` with the names of the units
that it waited for, and `Bolt` with the bolt's name and goal, each part
left out where empty. This is what
`a-units-launch-carries-only-its-unit@b74df167a1c4` asks of the cloud's
briefs. The brief is words for the unit's agent, and flume reads no bolt
from it.

- Not taken: a field of `Host` for flume alone. Rollway would then have two
  ways to start a program.
- Not taken: `flume launch --mark <unit id>`. flume's launch record does
  not give the mark, so it would match nothing.
- Not taken: finding a clone by Rollway's own rule of folders. flume owns
  that answer.

### 4. A record becomes a run over the standing, in flume's order

A pure function takes the standing, each unit's place and branch, when
each queued unit entered the plan, and the records of one read. For each
record in order:

| Record | Run |
|---|---|
| A launch of a queued unit | `v2.UnitStarted`: `place`, `branch` the launch's base, `at` its `launched_at`, `seq` its number |
| An end `landed`, with a commit, of a started unit's place | `v2.UnitMerged`: `branch` the unit's, `revision` the commit, `at` its `ended_at`, `seq` its number |
| An end `dropped` of a started unit's place | `v2.UnitDropped`: `place`, `at`, `seq` |
| Any other end of a started unit's place | none, and the answer names it |
| Any other record | none |

A launch is a queued unit's where its repository and name are the unit's,
its kind's name is the unit's kind, with the source where the unit's kind
names one, its base is `bolt/<name>` for a unit in a bolt, it was made no
earlier than the unit entered the plan, and the same read holds no
`refused` end of its place. A name is one unit's among the units in work
of a repository
(`an-open-bolt-and-a-unit-in-work-have-their-own-name-in-their-repository`),
so at most one unit matches.

A unit entered the plan at the `at` of its `v1.UnitAdded`, or of the last
answer to its proposal, `v1.ProposalAnswered` or `v5.PartAnswered`. Both
that time and flume's come from the clock of the drive's one host. The
time keeps a unit from taking the place of an earlier unit of its name,
whose launch a first read, from 0, gives again.

Each run is judged over the standing before the next record is read. One
that the rules refuse is left out of the write and named in the answer.
So `write_all`, which judges the runs again, refuses only where another
command changed the plan in between. Then nothing of the read is written,
and the next pass reads it again.

- Not taken: writing the start from the launch's answer. The answer holds
  no number, and a pass that stops after flume's launch would lose it.

### 5. The position is the greatest `seq` in Rollway's own log

`Reading::position` gives the greatest `seq` over the events named by a
constant `RUNS`, the generated names of version 2's three runs, or 0. A
test holds `RUNS` to the names of the Rust's list whose schema has `seq`,
as `MERGES` is held. The runs of a read are one commit, so the position
moves with them or not at all. This is the rule that boomdrive-cloud's
broker reads by, so one log reads alike on either kind of drive.

Records of no unit after the position are read again by each pass, until
a run moves it. They change nothing.

- Not taken: a file or a table with the last number read. A file beside
  the store breaks `a-reader-keeps-its-own-position`, and an event for it
  is a change of the published schema.

### 6. No new claim

The decisions here shape one command. The rules that guide other work,
who writes the runs, where a reader's position lives and who names the
branch, are accepted claims already.

## Risks / Trade-offs

- [A new bolt's branch does not stand] → flume refuses each unit of the
  bolt with words that name the base. The units stay queued and start in
  the first pass after the branch stands. Who makes the branch on a drive
  with no cloud is a question for the plan.
- [The host keeps no clone of a unit's repository] → The unit is named
  with that reason, and starts once flume keeps one.
- [A unit's kind lands nothing, and its place ends `done`] → Version 2
  has no run for it. The unit stays started, and the answer names the end
  until a later run moves the position.
- [flume's launch is killed between its record and its place, and a pass
  records the start before flume ends the place `refused`] → The unit
  stays started with no place, and the answer names the end. The window is
  one killed launch.
- [A person launches a unit by hand before its turn] → The rules refuse
  the start and the answer names it. Once its turn comes, flume refuses a
  second live place and says so.
- [flume's command line takes no points] → The place holds none, and the
  plan keeps the unit's.
- [The bolt `rollway-plans-a-drive-with-no-cloud` changes what attaches a
  drive's store] → The pass asks `Accounts` alone, so it follows.
- [That bolt's change calls `flume clone` and `flume launch` too] → Whichever
  merges second takes the first one's reading of both answers from
  `flume.rs`, and its seam `run`, and leaves one of each.

## Migration Plan

Nothing moves. `rollway run` is new, and a store with no run of version 2
is read from 0. Rolling back leaves version 2's runs in the log, which the
base already speaks.

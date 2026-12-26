# Design

## Context

See proposal.md for the reason. Two facts of Weir at `6d8c5e7f` shape the work:
`Call::new` takes a limit and has no form without one, so the launch and the
submit get theirs in the commit that takes Weir; and `OpenStore` gives its
tables and its log (`tables()`, `log()`, `events()`) in place of the leader.

## Goals / Non-Goals

**Non-Goals:** no queue, no new crate, no program that stays up, no new event,
no start written before Flume is asked, and no change to `sheet.rs`. The rules
go on judging inside the materializers.

## Decisions

### 1. The limits: one hour for a launch, five minutes for a submit

`a-call-that-can-wait-never-holds-a-queue@86cf773b3995` asks a limit of each
call that can wait. A launch readies the place before it answers, and Flume
bounds that setup at 55 minutes, so the family's 30 seconds would kill healthy
launches. One hour is the first round limit past Flume's own. A submit runs no
setup; Flume waits 60 seconds for each line of Sluice's answer, and five minutes
leave room for several. The planning ask's launch is the same call, so it takes
the same constant. Both constants stand in `flume.rs`.

A launch that is stopped can leave a place that Flume recorded. The pass reads
Flume's store again after its launches and matches the launch to its unit, so
the unit is recorded and not launched twice. A submit that is stopped is asked
again only while Flume says that nobody asked.

### 2. Weir's check of a commit is taken whole

`OpenStore::commit` checks size, name, secrets, paths and arguments, so
`DriveStore::write_all` keeps only the rules' judging and the signature's check.
Weir reads a signature or a long name as a secret unless the opening says what
the field is. So the opening gives `Fields`:

- `identifiers`: signatures, ids, place and launch ids, records, hashes,
  revisions and members.
- `repository_names`: branches, and the names of repositories, bolts and units.
- `paths` and `folders`: none. No event of Rollway's holds a path, and Weir
  refuses `paths` for a store that can sync.

The lists are read once from the generated `SCHEMA` by each field's definition,
as Flume reads its own, so an event that a later version adds is covered. A
list by hand would be some hundred lines that nothing holds to the schema.
Words, goals, notes and reasons are in neither list: there a secret or a path is
refused, which is Weir's purpose.

`Spoken.names` is `events::NAMES` without version 3's, made once from `SPOKEN`.

### 3. One rule for a bolt that waits for a yes

`due.rs` gives one public function that says whether a bolt at a place waits for
nothing but an approval. `due` asks for the merge where the same conditions hold
and an approval names the head. `needs_approval` goes, and `run` and `follow`
call the rules.

### 4. The records in the rules, the calls and the words in the command

A new module `records.rs` in `rollway-rules` holds the plain types `Record`,
`Fact`, `Launched`, `End` and `Started`, and decides: which unit a launch
starts, which unit an end ends and how, which place is a bolt's newest, live or
ended, which base a piece has, and which launch closes a bolt. `flume.rs` goes
on reading Flume's JSON, into those types. The command keeps the calls, the
events that it writes and every sentence.

The match compares two moments in RFC 3339, so `rollway-rules` takes `time`
with `parsing` alone, which the workspace has already. To compare the texts
would be wrong for moments with different fractions or offsets. The WebAssembly
module does not export the match.

The tests of the match stay in `run.rs`, `bolts.rs` and `follow.rs`, and call it
through the command.

### 5. The position in a table of one row, the entry in a column

A new table holds one number. The materializer of each event of `RUNS` raises it
to the event's `seq` where that is greater, before the rules judge the event, so
a run that is passed over counts, as it does today. The greatest `seq` of
`units` would lose those runs, and a pass would read them again.

`units` gets a column for the time at which the unit entered the plan. The act
that adds a unit sets it, and so does the answer that makes a proposal's units,
where it sets their proposal.

`Reading::position` and `Reading::runs` then read tables. The check of signed
acts still reads the log, because a signature is held to the log's hash tree. `landed` and `merged` are
neither the position nor the runs, and stay.

## Risks / Trade-offs

- [A unit's words name a path of a computer, and its proposal is refused] → The
  refusal names the event and the field, and the planning run can write it
  again.
- [One hung launch holds a pass for an hour] → Flume's own bounds end a slow
  setup sooner. Only a Flume that hangs takes the whole hour.
- [The new revision brings crates that `git-crates.nix` does not hold] →
  `nix:typecheck` fails on each hash that is missing or wrong.

# Design

## Context

See proposal.md for the reason. Each text of Rollway goes out through
`weir-terminal`, whose parts draw both screens whole: `Heading` with its note,
`Item::numbered`, `Command`, and for a run `Line::title`, `Line::state`,
`Line::words` and `LiveLine`. So Weir's revision stays, and no part of a layout
is Rollway's own.

What the tools give today:

- Flume's whole status of a place gives `holds`, each with `on` (`waiting`,
  `stage` or `submission`), `since`, and where it has them `stage`, `by`
  (`<stream>/<role>`) and `words`. Its `waiting_on.why` is `on_hold` where the
  place waits on a hold of a stage or of its submission. A hold gives no time at
  which it ends. The one-line status gives the state `held` and no hold.
- Sluice's `status <id> --branch <branch> --json` gives `failed`, each with its
  `task`, and `not_run`, the words for why it could not run, or `failed_by`, the
  checks that it needs and that failed. Of a check that ran and failed by itself
  it gives no reason, only where its output is kept.

## Goals / Non-Goals

**Goals:** the two screens of the drawing that the person said yes to, from one
account of each fact for the terminal, the plain text and the plan.

**Non-Goals:** a new event, table or JSON field of `--json`; a change of Flume,
Sluice or Weir; the held bolt of Rollway's own plan, whose units say `held`.

## Decisions

### 1. One reading of a hold

`flume::Place` reads `holds`, and one function, `Place::hold()`, gives the hold
that covers the place's next move, or none:

1. the hold `on` `waiting`, where the place waits on a move;
2. else, where `waiting_on.why` is `on_hold`, the hold `on` the `stage` that
   `waiting_on` names, or `on` `submission` where it names none. Where no such
   hold is in `holds`, the words of `waiting_on` stand as the reason.

A hold on a later stage or on the submission covers no question that the place
asks now, so the question stands. `Hold` gives `who`, `until` and `reason`:

| part | from | words |
|---|---|---|
| who | `by`, the role after its last `/` | `by planner` |
| until, `on` `waiting` for an answer or a decision | `waiting_on.why` | `until its question is answered` |
| until, `on` `waiting` for any other move | `waiting_on` | `until it is started again` |
| until, `on` a stage | `on` | `until it is started` |
| until, `on` the submission | `on` | `until it is sent to the merge queue` |
| reason | `words`, whole, with no control character | as they came |

The `until` is what Flume ends that hold by. It is not read out of the reason,
which would be a guess. A part that is not given is left out with its comma.

`Stands` of `bolts.rs` gets the hold, and `unit_stands`, `place_stands` and
`merge_stands` set it in place of what waits for the person, so the plan, the
unit's text and the counts read one fact. `follow::waits` asks the same
function. The mark is that of what comes next, `·`: nothing is at work and
nothing is asked. In the plan the unit stands after those at work, with the hold
as its note and two lines at most of the reason under it; `rollway show` gives
the reason whole and, where a question is held, the question with no command.
Where Flume was slow, the hold is not known, and the words of a slow Flume stand.
Where only the place's one line came, which names neither who holds it nor until
when, it reads `on hold`.

`Line::waits` counts the state `held`, so a follow reads the whole status of a
place that is held, by the rule that it has for a place that waits.

The other way, a word `held` in the counts of what waits, still makes the person
look at a thing that they can't answer
(`each-wait-names-whom-or-what-it-waits-on`: a wait on an agent names the agent).
That claim also says that work has no hold. Flume still records them, and a read
says what the record holds.

### 2. A question to a role

Where an agent stops with a question, Flume gives at that stage's `end` the
`addressee` that the agent named, `<stream>/<role>`, or none. Where
`waiting_on.why` is `answer` and the stage that it names has one, the unit reads
`asks <role>`, with the mark of what comes next, and counts as no wait of the
person: `each-wait-names-whom-or-what-it-waits-on` calls a question to a role that
is shown as the person's wait a breach. `Stands` holds the role beside the hold,
and a hold goes before it. `rollway show` and each JSON keep the question and its
command, since a person can still answer it. A question with no addressee waits
for the person, as that claim says. The recipients of a place are no addressee:
they are who hears of its end.

### 3. The sheet

`sheet.rs` stays the one drawing for `show`, `ask`, `propose` and the answers.

- **The question** is a `Heading`, its note the points of the units that it adds
  and why: `asked` gives `because you asked`, `not-holding` `because a claim does
  not hold yet`, `signal` `because a signal came in`, `proposal-back` `because a
  proposal came back`, `unit-back` `because a unit came back`. Two reasons are
  joined by `and`, and one that comes twice is said once. The link of a reason stands with `--full` alone. Where the
  proposal adds nothing, the reason has a line of its own.
- **The repository** is headed by its short name, by the plan's own function for
  two of one name.
- **The bolt** is its goal with no final period, and dim under it `new bolt <name>` or `open bolt
  <name>`.
- **The unit** is an `Item::numbered` with its note, an empty line before each
  but the first under a heading. Under it: what is missing, whole, with the mark
  of what waits; two lines at most of its words; its own intents where they
  differ; `rule:` or `rules:`; and `after 1`, `after 1 and 3`, `after 1, 3 and
  Mend the gate`. The numbers are given before the drawing, in its order, so a
  unit can name one below it.
- **A changed unit** gives its note `changed: 5 points, was 3`, or `changed`,
  its new words, and `Its words are new too. "rollway show --full" shows both.` A
  moved one gives `moved here from <goal>`, a dropped one its number and
  `dropped`: Weir has no mark for a thing taken away, and its mark of a failure
  would say something false.
- **To main**: `The bolt goes to main by itself when all six have passed their
  checks.`, with a word up to ten and a figure past it, `when both have` for two
  and `when its unit has` for one. An open bolt says `when each of its units has`,
  since it may hold others. A unit with no bolt: `Goes to main by itself when it
  has passed its checks.` A start keeps its own words.
- **The end**, on a proposal that waits: with the mark of what waits, `Touch your
  key to approve.  Ctrl-C leaves, and nothing changes.` where the answer is about
  to be signed, `to send it back` and `to drop it` for the other two, and else
  `Approve it with your key: rollway approve`, which `show.rs` and `ask.rs` no
  longer add. Then the command of every word and the line `Not like this:`. A
  command names the proposal, its part and its drive only where `next_command`
  and the plan's rule for two proposals need it. The line that the key signs now,
  in `answer.rs`, goes from the short sheet and stays with `--full`.

`--full` draws the same page with every word, and with each id, version and
statement that it gives today, the proposal's id among them.

### 4. A record has facts, and two drawings of them

`Change` keeps its fields and its JSON. Beside it a record carries `Shown`: the
title, the time as RFC 3339, the try that mends, the hold, the role that a
question is for, and the failed checks with their reasons. `Change::plain()` gives one part and `Change::lines()` the
parts for a terminal, from the same two values. The look wraps the plain part at
its width, 96 columns in a pipe, since Rollway has no width of its own; so a
record starts with its first word, and a line need not. A program reads the run
with `--json`, which no width breaks. `Answer` gets the page for its
look, so `NO_COLOR` in a terminal gives the plain lines.

| record | plain, after its first word and the title | in a terminal, under the title |
|---|---|---|
| started | `from bolt/x` | the title alone |
| stage | `a Claude writes, with your words and the rule x` | `▶` the same |
| wrote | `wrote: <subject>` | words, the same |
| tasks | `3 of 9 tasks done` | words, the same |
| done | `done, 1 commit in 3 min 40 s` | `✓` the same |
| merging | `Sluice is asked to merge it` | `▶` the same |
| taken back | `a new unit joined it, so it is not merged yet` | `·` the same |
| checks | `Sluice tests it` | `▶` the same |
| sent back | each failed check, joined by `; ` | `✗` a line for each check |
| landed | `on the bolt, 5f1c0ae` | `✓ landed on the bolt, 5f1c0ae` |
| dropped | none | `✗ dropped` |
| waits, asked | `asks you: "<words>"` and the command | `?` the same, `answer:` and the command below |
| waits, asked of a role | `asks design: "<words>"` | `·` the same |
| waits, another move | the words and the command | `? waits for you: <words>`, and the command below |
| waits, on hold | `on hold, by planner, until it is started: <reason>` | `·` the hold, the reason below |
| not started, not recorded, not read, not ended, not given | the words | `✗ not started: <words>`, and so on |

The branch of a landing reads `the bolt` for a unit's bolt, and else by its name.
A length reads `40 s`, `3 min 40 s` or `1 h 5 min`.

**The title** is `sheet::title_of` of the unit's words, and the bolt's goal for a
bolt and its fix. `Followed` holds it from the plan, so no read is added. A title
line stands where the unit differs from that of the last record. The time is the
host's time of day on a clock of 12 hours with no half of the day, since a person
reads it beside the others.

**What an agent does** follows its stage: `propose` and `plan` read `plans`,
`code` and `apply` read `writes`, any other `works`. The start of a stage gives
its time where Flume does, so a follow that comes later says when it began. A
later start reads `a Claude mends it, second try` where the merge queue failed the
submission before it, its number being Flume's `submits` plus one, as a word up
to `tenth` and then a figure; and else `a Claude goes on`.

**The heading** is the run's own, printed once before its first record in a
terminal with color, from the units of the plan that have not ended. The record
of a submission that failed comes before that of the agent that mends it, where
one look finds both.

**The live line** counts places by what the last look gave of them: `3 at work
for 13 min, 1 asks you, 1 asks an agent, 1 on hold`. A count of none is left out. Where none works,
it reads `nothing at work for 4 min, 1 asks you`. The words for a slow Flume, for
one agent's own task and for a window that watches a run with no agent stay.

### 5. Why a check failed

`sluice::failed(run, folder, id, branch)` asks for the submission's status and
reads `failed`. It runs in the task that read the place, with its limit
(`a-call-that-can-wait-never-holds-a-queue`,
`each-process-a-tool-starts-goes-through-weir-residents-child-call`), once for
each submission that Flume says failed.

- `not_run`: `check-openspec failed: could not run, <words>`.
- `failed_by`: `check-fast failed: cli:test failed, which it needs`.
- neither: `check-static failed`, and under it `why:` with the `sluice wait <id>`
  that shows it, once for a submission, under the last such check.

The reason of a check that ran is in its output, and to pick a line of it would
be a guess (`a-figure-a-tool-cannot-measure-is-absent-with-its-reason`). Once
Sluice gives a reason of its own in `failed`, the same function reads it. With no
answer, no field or a conflict, the merge queue's words from Flume stand, as they
do in the JSON.

### 6. The run's file

A run writes `Change` with `shown` beside its fields. `watch.rs` takes `shown`
out before it prints a line as JSON, and draws the text from both. A line of an
older run has none, and its unit is named by its name. The live line of a window
is counted from the same lines. The heading's counts lie in a line that has an
empty `doing` too, which a window of an older version passes over.

### 7. The proof

One made-up plan, of repositories that exist nowhere, in a module of the tests
that the sheet and the run share: two repositories, a new bolt of three units and
an open one, a unit with no bolt, a missing thing, two rules, a wait for two
units, and one unit each changed, moved and dropped. Its run has a commit, tasks,
a failed check with a reason and one without, a second try, a question, a hold
and a landing. Eight snapshots: the sheet and the run, each in color and plain,
at 80 and at 120 columns, written by hand from the drawing and these tables. The
hold has a test beside a question, for the plan, the unit's text and the run, and
so has a question to a role.

### 8. The claims that bind this

The first four are the rules of this unit, and each requirement that rests on one
names it.

| claim | what rests on it |
|---|---|
| `a-decision-reads-as-a-question@f71624c61f1f` | the first line asks one question with what is known of the plan, and the end gives each answer by its verb |
| `a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources@ed1aa7241d3d` | a section for each repository, its bolts by name, new or open, each unit with its points, its rules, what it waits for and the bolt that it came from; `--full` opens it to its sources |
| `each-wait-names-whom-or-what-it-waits-on@0428f3710b9c` | a hold, a question to a role, and a unit that comes after others |
| `a-wait-or-a-failure-shows-where-the-person-acted@7b25f335a677` | the touch of the key, and a failed check with what to do next |

`a-decision-reads-as-a-question` wants beside each answer one line of what
follows. The drawing gives it for the yes alone, as what goes to main by itself,
and names `send-back` and `drop` on one line. The sheet follows the drawing, which
the person said yes to; the claim binds the cloud's pages, and `--help` says what
the two do.

Three more bind the code: `a-figure-a-tool-cannot-measure-is-absent-with-its-reason`,
`a-call-that-can-wait-never-holds-a-queue` and
`each-process-a-tool-starts-goes-through-weir-residents-child-call`. No claim
changes: each decision here is of Rollway's own text.

## Risks / Trade-offs

- [The text of a run changes for a program that reads it] → The first word and
  `--json` stay.
- [Most failed checks have no reason yet] → The check is named with the command
  that shows it, and the reason comes once Sluice gives one.
- [Snapshots are written by hand and run elsewhere] → They come from one made-up
  plan, and the last words of the work say that no test ran.
- [A unit on hold is overlooked] → It stands in the plan, in the run and in the
  live line's count, with who holds it.

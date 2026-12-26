# Design

## Context

See proposal.md for the motivation. What stands today, and shapes the approach:

- `changes(told, piece, place)` in `commands/follow.rs` decides each record on plain values, so that a page can take the same records. `look` and `read` make the calls beside it. `rollway ask` and `rollway plan` (`bolts::merges`) call `changes` too.
- `flume status <place> --json` gives `head`, `base`, `tasks` (`text`, `ticked`, `group`), each stage's `state` and its `end.head`, and the agent's `state`, `own_work` and `own_tasks` (`id`, `description`, `since`). A place of a kind with a statechart gives `statechart.regions`, where the region `<stage>.run` at `working` has `since`. A kind with no statechart, such as `fix` or `chore`, gives no start of a stage. flume prints `since` as a number of seconds.
- flume says that an agent waits while its own work runs. It does not say that the work is a check, and `description` is often null.
- The kind `flume/change` gives the launch's brief to its first stage, `propose`, alone. `apply` and `verify` read the change's files.
- Each read of flume has the family's limit, 30 seconds. A read stopped there comes back as the words of `weir_bounded::stopped`, and today becomes a `not recorded`. `Clones` keeps a refused folder for the whole command.
- The look runs flume synchronously on the command's one thread.

Claims that this design relies on: `a-figure-a-tool-cannot-measure-is-absent-with-its-reason`, `a-recorded-time-is-rfc-3339-in-a-field-named-at`, `each-wait-names-whom-or-what-it-waits-on`, `each-process-a-tool-starts-goes-through-weir-residents-child-call`, `a-reader-keeps-its-own-position`, `a-tool-finds-the-hosts-clone-of-a-repository-through-flume-clone`, `logic-is-tested-as-units-and-few-tests-run-the-binary` and `no-open-source-tool-needs-the-cloud`. The design departs from none, and makes no rule that guides other work, so it proposes no claim.

## Goals / Non-Goals

**Goals:**

- `changes` stays a function of plain values: the moment of the look and the new commits come in as arguments.
- A follow that is stopped and started again says only what flume, the clone and Rollway's store give it. It keeps nothing.

**Non-Goals:**

- The page's drawer, the sheet, and the step to the present Weir.
- An agent's own talk: `last_words` and `screen` are not read.
- Counting on while flume is being asked. The last line stands still for the length of that call.
- `rollway run` with no `--follow` and `rollway plan`: a slow read there is said as it is today, since the command ends with it.

## Decisions

### 1. What an agent was given is a fact of the piece

`Piece` gains `given: Option<Given>`, `Given { plans: bool, claims: Vec<String> }`. `running` fills it from the unit's claims, `ask` from the brief's, and a bolt and a fix have none. A unit's agent was given it where its stage is the first of `stages` and `starts` is 1, since the launch's brief goes to the first stage. Each agent of `rollway/plan` plans for the run's claims, so with `plans` it holds at each agent's stage. The text gives a claim's name with no version, and JSON the whole `<name>@<version>`.

The other way was to say it at every stage. It would say of `apply` what flume does not give it.

A Rollway stage, whose program is `rollway`, is no agent: it keeps "Rollway works", and has no commits, end or count.

### 2. The start of a stage comes from flume, else from a look

`Told` keeps the stage that was said, with its start and its commits. The start is, in this order: the `since` of the region `<stage>.run` at `working`; else the moment of the look that found the stage, where an earlier look of this follow found the piece without it, or this follow's own pass asked for the unit's launch. Else it is unknown. With no known start the line says "works" in place of "begins", the last line says "at work" with no time, and the end gives none. A `since` that is no number, as flume's next form can be, counts as unknown where it does not read as RFC 3339 either.

A look comes at most 10 seconds after the last, so a time from looks is short by at most that. The launch's own time was the other choice for a first stage. It counts the minutes in which flume makes the place ready.

`finished_at` is the moment of the look that found the stage delivered. The clock is the host's (`Host::clock`), and `changes` takes the moment as an argument. The tests' host has a clock that stands still, so a test of a length of time gives it one that moves.

### 3. Commits are a range of the clone

`src/commits.rs` holds one function, which runs `git` through the seam `Run` with the limit `TRY_FOR`, in the clone's folder, whose objects each place shares:

1. `git for-each-ref --format=%(objectname) refs/heads/<base> refs/remotes/origin/<base>` gives the base's commits. Where it gives none, the commits are unknown, so that no history is said as an agent's.
2. `git log --first-parent --no-merges --reverse --format=%H%x00%s <head> --not <from> <each base>` gives the hash and the subject of each.

`<from>` is the head that was last said. At the first look at a stage it is the `end.head` of the stage before it, and for a first stage the base alone. For a later start of one stage it is the head that this follow last read, and where it read none, the commits and their count are unknown. It runs only where `head` moved, or at the first look at a stage. An answer that fails leaves the last head as it is, so the next look asks again.

Commits up to the ended stage's `end.head` are said before that stage's end, and the rest are the next stage's. The count is that of the commits said at the stage. A range that is empty though the head moved, as after a merge or a landing, gives no count. "No commit" is said only where the head did not move.

A subject is another's text: each control character is dropped before it is printed.

A count from flume's `end.commits` was the other choice. flume gives an empty list there for stages that did commit.

### 4. The records

`What` gains `Wrote`, `Tasks`, `Done` and `Slow`, and `Change` gains the fields `agent`, `given` (`{"words", "claims"}`), `subject`, `tasks` (`{"done", "total"}`), `commits`, `started_at`, `finished_at` and `asks_again_at`, each null where it has no value. The word in the first column of an agent's record is its stage. The order in one look is: the ended stage's commits, its tasks, its end, the next stage's start, its commits, its tasks, then what today's records say.

A length of time is written `45s`, `1m 32s` or `2h 5m`, by one function.

### 5. The last line belongs to the screen

`Screen` gains `last: Option<Box<dyn FnMut(Option<&str>)>>`, which draws a line in place or takes it away. `command::screen` gives it where the output is text, standard output is a terminal (`std::io::IsTerminal`) and `TERM` is not `dumb`. It writes `\r`, `ESC[2K`, `ESC[?7l`, the line and `ESC[?7h`: with the wrap off, a line longer than the terminal is cut and does not wrap, so no width is asked for and no dependency is added. `Screen` takes the line away before it says a record, and when it is dropped, so that the answer and a refusal print on a clean line.

`Screen::stopped_within` waits in steps of one second while there is a last line, and draws it at each from what the last look found and the moment. The tests' screen keeps each line that it is given.

With several agents the line is that of the one at work longest, with `, and 2 more agents run`. For an agent whose `state` is `waiting` with `own_work` `yes`, it is "waits for what it started 4m 35s ago: run the suite", of the task that started last, since an older one is often a listener that the agent leaves on. A part that flume does not give is left out: "waits for what it started". The words name no check, as flume names none.

### 6. A slow flume is one state of the loop

`flume::is_slow(words)` says whether words hold those of `weir_bounded::stopped` for a read of flume, beside `finds_no_recipient` and `unlocked`, which read flume's words in the same way. Its test makes the words with `weir_bounded::stopped` itself. An error type through each caller was the other choice. It changes every function of the module and of `bolts.rs` for one question that only the loop asks.

- `Clones` keeps no folder that failed so, so the next pass asks again.
- `passed` says no `NotStarted` and no `NotRecorded` whose words are slow, and gives that the pass was slow. After such a pass the follow waits and makes a pass again, before it looks at what runs or decides that nothing does: a unit that was launched and not recorded would else read as left.
- A look ends at its first slow read, and the next look begins with the pieces that it did not reach, so that one slow place does not hide the others.
- A first pass whose first read is slow is made again too. One that flume refuses ends the follow as today.
- The wait after a slow read is 30 seconds. In a terminal the last line counts it down, and elsewhere one `Slow` record is said until flume answers again.
- The loop keeps, on tokio's clock, when flume last answered anything. At a slow read 30 minutes after that, the follow ends, refused.

30 minutes is long enough for a computer that builds, and a follow that ends starts no next unit. Without an end, a follow over a dead flume would wait for good and say nothing of what to do.

What flume refuses in its own words stays as it is: it answered, and its words say why.

`rollway ask` uses the same wait, line, record and bound, from one type in `follow.rs`.

## Risks / Trade-offs

- [flume's prompt of a foreign kind's first stage may leave out the brief] → The line says what the launch gave, and flume's status shows no prompt to check it by.
- [An agent that amends or rebases gives commits a new hash] → They are said again, as new commits of the branch, and counted so.
- [A stage that begins and delivers between two looks is not said by name] → Its commits are the next stage's to say only from its `end.head` on, so they are left out and never given to another agent.
- [`weir_bounded` changes its words] → The test of `is_slow` uses the same function, so both move together.
- [More records in `--json`] → Fields and values are added, and none that stands changes its meaning.

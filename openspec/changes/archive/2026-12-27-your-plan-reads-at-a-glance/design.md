# Design

## Context

See proposal.md for the reason. The code that this change alters is that of
`bolt/rollway-next`, which holds this bolt whole, so the work begins with a merge
of it. Four facts shape the rest:

- `weir-terminal` lays a page out from parts: `Heading`, `Item`, `Line`,
  `Command` and `Words`. Its `Look` gives no width to a caller, so whatever
  wraps by a width of its own has to become a part.
- `Screen::print` writes to the standard output, and `Screen::live` draws on the
  standard error, only where the look has color.
- Each command answers an `Answer` of `text` and `json`, and each text passes
  through `sheet::shown`, which drops control characters. The look drops them too.
- One status of a place from flume gives both what its agent asks and whether
  the merge queue tests it.

## Goals / Non-Goals

**Goals:** the plan as the drawing has it, and no second way to print in
Rollway.

**Non-Goals:** the drawing's screens for a follow and for a proposal's sheet,
whose words and order stay; a new event, table or JSON field; the colors of the
usage and `--help`, which clap prints.

## Decisions

### 1. An answer holds a page

`Answer` holds a `weir_terminal::Page` and its JSON. `Host.width`, `WIDTH`,
`commands::width`, `sheet::under`, `plan::columns`, `warning`, `has_last_line`
and `last_line` of `command.rs`, and the `termios` feature of `rustix` go.
`Host.warn` takes a page. The one `Screen` of a run is made in `command.rs` from
`NO_COLOR` and `TERM`. JSON is written to the standard output as it is, past the
screen, since a page would break it.

An error is a page too, of `Weight::Plain` alone, written to the standard error
in the plain look, so a file that takes the errors holds no code.

A text of several lines becomes one `Words` for each line, with its own indent as
its inset, since the look makes a line's end a space.

To keep `text` and color it at the end was the other way. It leaves two layouts
and a width of Rollway's own, which the person's brief rules out.

### 2. How the plan is drawn

One pure function takes the standing, the approvals, the merges, the acts, what
flume said and the idle state, and gives the facts of the page: the counts, what
waits, and the repositories with their lines. A second one makes the page of
them. `plan --done` is a third view of the same facts. The JSON stays with the
code that writes it today.

- First line: `Heading::new("Your plan").note("4 done, 2 at work, 6 to come")`.
- What waits: `Item::new(State::Waits, "2 wait on you").bold()`, then one
  `Command` for each, inset 2, its label plain and padded to 32 columns. A label
  longer than that takes two spaces. The command goes below its label where the
  two do not fit.
- A repository: a `Heading` with the note `2 done`, then `Item`s inset 2. An
  empty line stands before each repository and before the last line.
- Last line: `One unit: rollway show <name>` and
  `the done ones: rollway plan --done`, as one `Command` with `and`.

The words of what waits:

| What | Words | Command |
|---|---|---|
| nothing runs | `Nothing runs on this drive since 3:51 PM, and 2 units wait for it` | `rollway run --follow` |
| a proposal | the question of its sheet, with `units` | `rollway approve` |
| a manual bolt | `Send this to main?` and the bolt's goal | `rollway approve --bolt <name>` |
| an agent's question | `An agent asks a question` | `rollway show <unit>` |
| a merge sent back | `A merge came back` | `rollway show <first unit of the bolt>` |
| an approval that does not verify | `A yes does not verify` | `rollway show <unit>` |
| a unit that its bolt landed without | `A bolt landed without its unit` | `rollway show <unit>` |

"What waits" is one list that one function makes, so work that another change
lets wait adds a row there and nowhere else.

`rollway approve --bolt` takes the newest merged unit's commit where it is given
none. Where flume gives another head of the bolt's branch, as after a fix, that
yes would let nothing through. There the command names the head with
`--artifact`. `--repository` is added where open bolts of two repositories share
the name. A unit whose name `rollway show` would refuse as one of several is
named by the shortest start of its id, of 4 digits or more, that names it alone.

### 3. The drawing and the brief where they differ

- The drawing's `2 wait for you` is `2 wait on you`, since no `for you` stands
  where a person reads. In plain output the state's word is weir's own,
  `waits for you`, the same in every tool, and it stays.
- "The first word of each line stays as it is" is read so: in plain output a
  line begins with its state's word as weir gives it, a follow's record with the
  word that it has today, and the line that nothing runs with `Nothing`. A
  unit's line of the plan began with the unit's name, and the plan now names
  units by title, so there the state's word comes first. A program reads
  `--json`.
- The drawing lists one done unit under its repository. The plan counts each and
  lists it with `--done`, as the brief says.
- The drawing shortens a title after `after`. Nothing gives a short title, so the
  line gives it whole. The look puts a note longer than half of the line below
  its title.

### 4. A bolt has a line only between its last unit and main

The drawing has no bolts. While a unit of a bolt is left, its units say all.
Once each has merged, nothing would show that its merge is under test or came
back, so the bolt then has one line by its goal. What else the text gave of a
bolt, its hold, policy, approval and owner, moves to `rollway show` of a unit of
it, and stays in the JSON.

### 5. `rollway show` gives a unit whole, and takes a title

The plan names units by title, so `rollway show` takes a title, or the start of
one that is alone. It comes last, after an id, a name and a start of an id, so
nothing that works today changes.

The question of an agent and the merge queue's words are long, and the command
that answers them holds a folder and words to fill in. So the plan gives
`rollway show`, as the drawing does, and that gives both whole. It asks flume
once for the unit's place or for its bolt's, through the functions with which
the plan asks. flume's command is one string, which the JSON keeps. The page
splits it at the spaces outside quotes, so that a break never cuts a quoted
value. The unit's text leaves out its id, which the JSON gives.

### 6. The acts passed over

`each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows`
asks each read to give who took an act, on which host, its rule and its words.
The plan's text departs from it in part: it gives what the act was on and the
rule's words, and names `rollway --json plan` for the rest, because the rest is
ids, which no line of the plan holds. The JSON, `rollway show` and `rollway
proposals` give all of it as before.

### 7. A sheet's marks become numbers

`+ ~ > -` are marks of Rollway's own. A unit is a numbered `Item`, and its note
says `changed`, `moved` or `dropped` before the kind and the points. What is
missing was `!`, and becomes an `Item` in `State::Waits`, since it waits for the
person's words. Labels such as `was:` and `rule:` start their text, which wraps
under the label.

### 8. The live line

A follow and a window give the look a `LiveLine` with how long the work has
gone on. They call `Screen::live` ten times a second while they wait, so that
the mark turns. The reads of flume, of the file and of the store keep their own
times. The look rounds a time to whole units, `2 min` for `2m 10s`. A `dumb`
terminal, `NO_COLOR` and a pipe have no live line. While flume
is slow with a place, the live line is `Flume is slow to answer; the work goes
on` with for how long, and where it is to be asked again, the seconds that are
left.

### 9. Weir's revision

Every weir crate moves in one commit with `Cargo.lock` and each hash of
`nix/packages/git-crates.nix`, those of new git crates too. `livestore-schema`
stays at the revision that Weir names, `edeedc8a`
(`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`). Weir's
generator changed, so the events of `crates/rules/src/events/` are written again
with it. `weir-terminal` is a dependency of `rollway-command` alone, so an edit
of the look's use runs no check of the rules or the brief.

### 10. Requirements that only the merged specs hold

Three requirements stand in the specs of `bolt/rollway-next` and not in those
that this branch starts from, so the delta can name them only after the merge.
Task 1.2 adds them under `## MODIFIED Requirements` with this text.

In `specs/plan-commands/spec.md`:

```markdown
### Requirement: The plan gives each unit that its bolt landed without

`rollway plan` SHALL give each queued unit of a merged bolt, however many bolts merged after it, and say that its bolt has landed without it, so that a new plan moves it to another bolt or drops it. The JSON SHALL give it under the merged bolt. The text SHALL give it under its repository with the mark of a failure, and among what waits for the person with `rollway show` and its name.

#### Scenario: A merged bolt that landed without a unit

- **WHEN** a bolt's close is recorded while a unit of it is queued, and `rollway plan` is run, then `rollway --json plan`
- **THEN** the text gives the unit by its title with the words that its bolt landed without it, and the JSON gives it under the merged bolt with the same reason
```

In `specs/proposal-commands/spec.md`:

```markdown
### Requirement: What is missing stands above its unit

Where a unit's words open with lines that begin `Missing: `, a sheet SHALL give each above the unit with the look's mark of what waits for the person, as `missing:` with its words, whole, and the unit's other words below. The two lines that a sheet gives of a unit's words SHALL count none of them. The sheet's JSON SHALL give them as the unit's `missing`.

#### Scenario: A unit that lacks something

- **WHEN** a proposal is shown that adds a unit whose words open with `Missing: Which tax a price shows.`
- **THEN** the sheet gives `missing: Which tax a price shows.` with that mark on the line above the unit's title, and the unit's `missing` in the JSON holds that sentence

### Requirement: What a started unit lacks stands under the question

Where a proposal's reason has a link that begins `Missing for `, a sheet SHALL give it on a line of its own above the repositories, with the look's mark of what waits for the person, as `missing for` with the unit's title and the sentence, and not among the words of why the plan is asked for.

#### Scenario: A kept proposal after its run is gone

- **WHEN** a proposal whose reasons and whose units' words say what is missing is shown, with `--full` and without it, and the run that made it has no files left
- **THEN** both sheets give each missing thing, and the JSON holds it
```

### 11. The proof

The snapshots are of one made-up plan with made-up repositories under `example/`,
with a line of each kind, printed with color and plain, at 80 and at 120
columns. The look lays 120 out as 96. A test's helper writes each code as a tag,
such as `<bold>`, so a snapshot holds no control character.

## Risks / Trade-offs

- [Many tests compare a text] → They render the page plain at 96 columns through
  one helper of `commands/support.rs`.
- [A program reads the plan's text] → The JSON keeps its form, and the plugin's
  skill says to read it.
- [flume is slow, and the plan asks it for each started unit] → It asks for a
  place's one line first. After the first line with no answer it asks no more,
  and says once, below its first line, that flume is slow. A unit then reads `at
  work`, and an ended bolt `on its way to main`, which both hold wherever its
  merge stands. `rollway show` says the same once.
- [The first opening by a new build fills a store's tables again] → The look at
  the person's own plan runs on a copy of the store, never on the store.
- [`bolt/rollway-next` moves on before the merge] → Task 1.2 holds each delta to
  the merged specs.

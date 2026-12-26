# Design

## Context

See proposal.md for why. The facts below were read on 24 December 2026 at
`origin/main` `b12e0f7d`, which is also the head of the bolt.

One function prints every outcome: `printed`
(`crates/rollway/src/commands/mod.rs:126-191`). An outcome that is no answer
is a `Refused` (`:93-103`): `Rules`, with the rule, the words and the offer;
`Words`, a text; or `Clashes`, what a planning run committed. `Words` is made
at some 80 places, for each other reason, so nothing tells them apart.

### Who writes Rollway's error, and who reads it

The writer is `rollway` alone, through `printed`.

| Repository | What it runs or holds | Reads the error's JSON |
|---|---|---|
| rollway | the skill `plugins/claude-code/skills/using-rollway/SKILL.md:222-233` shows the form to an agent; `README.md:39-42` names the rule, the words and the offer | the agent does; both change here |
| rollway | the kind `rollway/plan` runs `rollway planning walk` and `propose` with no `--json`; its prompt `settle.md` reads the file `clashes.json` and the exit code | no |
| boomdrive ae5227a35 | `examples/claim-to-main.sh:610-621` reads an answer's `proposal`, `name`, `kind` and `words`; a failure prints the whole output (`:207-215`). `examples/check-claim-to-main.sh:107-175` stubs answers alone. `crates/boomdrive/tests/host_toml.rs:440-453` runs `propose` with no `--json` | no |
| boomdrive ae5227a35 | `flake.nix:415` pins Rollway at a tag; `nix/modules/rollway.nix` installs it | no |
| boomdrive-cloud fb52d63d8c | `packages/store-tables/src/rollway.ts:111`, `:333` and `:582` read `{"refused": {"rule", "words", …}}` from the WebAssembly module's `judge` | no: that is the module's verdict, not an error of a command, and it stays |
| flume, crew, millpond, headwater, boom, sluice, timber, weir, eddy, sluice-action, timber-action, plugin-boomdrive, plugin-boomdrive-alpha, plugin-openspec, the two staging repositories | nothing that runs `rollway` with `--json` | no |

So no file of another repository changes with this one, and no page, action,
Nix module or test drive reads the form.

### What Rollway reads

| Where | From | Forms today |
|---|---|---|
| `crates/rollway/src/flume.rs:177-191`, `refusal` | Flume, for `rollway run` | `refused.refusal.reason`, else the whole JSON, else standard error |
| `crates/rollway/src/commands/ask.rs:397-419`, `reason` | Boom and Flume, for `rollway ask` | `refused.reason`, `not_run.reason`, `refused.refusal.reason`, else standard error, else standard output |

The second reader is not in the readers' list of the formats' reading, and
the rule covers it: Boom changes its form too.

### The claims

| Claim | What it settles here |
|---|---|
| `every-tool-prints-an-error-in-one-json-form@964c1dff6018` | the form, `next` as a list, further members, the page of kinds and exit codes, usage as text |
| `absent-refused-and-unreadable-are-three-answers@828b967a760f` | `message` holds another program's own words unchanged. It binds timber; the rule above takes it for every tool |
| `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245` | Rollway writes the new form alone. Decision 6 departs from it for a time |
| `rollways-rules-judge-each-act-against-the-plan-as-it-stands@482e68584145` | a refusal keeps its rule and its offer |
| `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d` | the kinds are held by tables of cases |
| `logic-is-tested-as-units-and-few-tests-run-the-binary` | one test of the built program is new, for the usage |

`flume-host-attach-takes-json-and-exits-0-1-or-2` binds the logins of other
tools. Rollway has none.

## Goals / Non-Goals

**Goals:**

- A program tells an error from an answer by the key `error`, and one error
  from another by `kind`.
- Nothing that a program reads from an error today is lost.
- Flume and Boom can change their form at any time after this.

**Non-Goals:**

- The verdict of the WebAssembly module's `judge`, and `clashes.json`.
- A reason inside an answer: `why` in `not_started` and `unrecorded` of
  `rollway run` and in a sheet, and `rule` and `words` in `passed_over`. The
  command gave its answer, and these are facts of it.
- `next` in the text without `--json`. The texts name what to do in words.
- Flume's and Boom's `next` handed on in Rollway's. Their `message` stands
  alone, and Rollway keeps another program's reason as one text.

## Decisions

### 1. Where each member of today goes

| Today, in `refused` | Then, in `error` |
|---|---|
| no member | `kind` |
| `words` | `message`, the same text |
| no member | `next` |
| `rule`, a word or null | `rule`, on kind `refused` alone |
| `offer`, a list | `offer`, on kind `refused` alone, an empty list where the rules offer nothing |

```json
{
  "error": {
    "kind": "refused",
    "message": "unit 01 (sign-in) waits for unit 02 (keys), which is neither in bolt 0a nor merged",
    "next": ["rollway plan"],
    "rule": "wait-across-bolts",
    "offer": [{"act": "move", "unit": "02", "bolt": "0a"}]
  }
}
```

`offer` holds changes to a plan as data, not commands, so it is not `next`.

- Not taken: the rule as `kind`. A rule is in kebab-case, the store and the
  page know it by that word, and a reader would need all 38 to know that
  the rules refused.
- Not taken: `rule` null and `offer` empty on every error. A reader passes
  over a member that is not there.

### 2. Six kinds, by what the caller does next

| `kind` | What the caller does | Where, today |
|---|---|---|
| `refused` | reads `rule` and `offer`, and changes the act | `Refused::Rules` |
| `invalid_input` | corrects what it gave | the drive (`main.rs:240`); a draft that is not read or does not resolve, its place included (`propose.rs:31`, `:34`, `:53`); a policy's place (`policy.rs:41`); an artifact (`approval.rs:72`); a brief, `FLUME_PLACE_ID` and the questions' file (`planning.rs:56-68`, `:290-303`); an ask's repository, a claim of another kind or version, and the brief that does not compose or read (`ask.rs:123`, `:157`, `:190`, `:246`, `:253`) |
| `not_found` | looks the name up | `named` and `bolt_named` with none, and a bolt of another repository (`mod.rs:220`, `:249`, `:265`); a part that the proposal does not have (`answer.rs:100`); a proposal that is not made (`answer.rs:185`, `show.rs:86`); a repository or a claim that Boom does not give, and a clone that Flume does not know (`ask.rs:220`, `:241`, `:279`) |
| `ambiguous` | says which one | `named` and `bolt_named` with several (`mod.rs:223`, `:277`); no part named of several (`answer.rs:105`); a repository that Boom registers twice (`ask.rs:223`) |
| `conflict` | reads `clashes` and settles them | `Refused::Clashes` |
| `failed` | reads `message` | each other place: the store, a key or its settings, a file that is not written, `git`, Boom, Flume, a drive that the cloud runs, a bolt with no merged unit to approve |

`failed` is the kind of any error that no finer word names, so a later word
can take one from it and no word's meaning changes.

- Not taken: two kinds, `refused` and `failed`. A program could not tell a
  mistyped id from a store that does not open, and to split `failed` later is
  harder once somebody reads it.
- Not taken: `clash`. A developer knows `conflict`, from git and from HTTP's
  409. The members keep the names that `clashes.json` has.

### 3. `Words` stays, and stands for `failed`

`Refused` gains `InvalidInput(String)`, `NotFound` and `Ambiguous`, the last
two with their words and their `next`. `Words(String)` stays as it is and
prints as `failed`. Only the places of the table above change, and new code
that says `Words`, on another branch too, still compiles and is right.

One function gives a `Refused` its error, and `printed` prints that. The
text without `--json` is the text of today for each, byte for byte.

- Not taken: a kind beside the words in `Words`. It would change some 80
  places and a dozen tests, and meet each other change of these commands.

### 4. `next` is a whole command, on the drive that was named

| The error | `next` |
|---|---|
| `repository-waits` | `rollway proposals` |
| any other rule on a proposal, its changes, its parts or what it covers: `proposal-exists`, `proposal-unknown`, `proposal-not-waiting`, `repository-not-covered`, `change-out-of-order`, `change-unknown`, `answer-units-differ`, `parts-differ`, `part-unknown`, `proposal-has-parts` | `rollway proposals --all` |
| a rule on a bolt, a unit or a wait as the plan holds it: each `bolt-…` and `unit-…` rule, `name-taken`, `wait-unknown`, `wait-across-bolts`, `wait-not-merged`, `policy-unchanged` | `rollway plan` |
| `named-twice`, `line-after-itself`, `points-off-scale`, `waits-circle`, `intent-waits` and the three `elaboration-…` rules | none: the draft alone is wrong, or no command shows it |
| a proposal not found, or several | `rollway proposals --all` |
| a bolt not found, or several | `rollway plan` |
| a part not found, or not named | `rollway show <the proposal's full id>` |
| a repository that Boom registers never or twice | `boom repo show --drive <drive>` |
| a claim that Boom does not give | `boom query --repository <Boom's name of it> --drive <drive>` |
| any other | none |

The function over `Rule` is a `match` with no wildcard, so a new rule fails
the build until somebody says what helps.

`main` alone knows whether `--drive` was given. It prints through a function
beside `printed` that takes that drive, and which adds ` --drive <drive>` to
each entry that begins `rollway `. `printed(outcome, json)` stays, for no
named drive, so its callers do not change. `ROLLWAY_DRIVE` needs nothing: the
caller's next command reads it too. A drive that is not letters, digits, `-`
and `_` is refused as `invalid_input` with an empty `next`, so no entry needs
a quote.

- Not taken: `boom repo add` for a repository that Boom does not register.
  It takes a remote that Rollway does not know, and an entry holds no
  placeholder. The message names it.

### 5. A planning run's clashes are an error

`rollway planning propose` exits 3 there and prints today
`{"clashes", "written", "committed"}` with no `refused`. It did not propose,
and the family's exit 0 alone is an answer. With `--json` the three members
move into `error`, `message` is the text of today without its leading
`rollway: ` and its last new line, and `next` is empty. The text and the file
stay.

- Not taken: leaving it. A program that tests for `error` would take a run
  that proposed nothing for an answer.

### 6. One function reads another program's reason, in each form

A function in `crates/rollway/src/programs.rs` takes the JSON that a program
printed and gives the text at the first of `/error/message`,
`/refused/reason`, `/not_run/reason` and `/refused/refusal/reason`. `refusal`
of `flume.rs` and `reason` of `ask.rs` call it, and each keeps what it does
where it gives none. Neither reads `kind`, so an unknown one changes nothing,
and neither looks for a word in the message.

This keeps code for an older form, against
`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`,
for as long as a Flume or a Boom that a computer runs prints it. The rule on
errors says that Rollway changes with the tools that it reads, and they
change after it.

### 7. The list stands in the README and the skill

Rollway has no site, and its README holds the reference of its commands. The
section "Errors and exit codes" comes after "What Rollway does". It holds an
example with names of no real project, the table of kinds, that `rule` and
`offer` come with `refused` and `clashes`, `written` and `committed` with
`conflict`, that a reader takes a word that it does not know as an error of no
known kind, and the exit codes:

| code | means |
|---|---|
| 0 | an answer |
| 1 | an error, of any kind but `conflict` |
| 2 | the command line does not read: the usage, as text, with `--json` too |
| 3 | an error of kind `conflict` |

The sentence of the README on what the rules do and the skill's section "What
a refusal says" take the new names. The skill says to read `kind` first.

## Order

**Against `rollway-runs-an-approved-plan`: this change goes first.** That bolt
waits for the cloud's record formats in production. This one waits for
nothing. Its first plan,
`rollways-rules-know-how-each-piece-of-work-stands`, was read at `5baff989`.
Its second, `rollway-run-starts-each-unit-in-its-turn`, is not written: no
branch holds it, and only the planner's words for it were read. The two plans'
specs change no requirement that this one changes. What the bolt does once it
has this:

- Each new rule of its first plan takes an arm in the function of decision 4.
  The build names each one that lacks it.
- `rollway propose` refuses a repository of which Flume holds no folder: kind
  `not_found`. Where Flume does not say the kinds, `Words` is right.
- Its call `flume status --binding` goes through `asked` in `flume.rs`, so it
  reads both forms with no more code.
- A kind that merges nothing, in a planning run, is a clash: kind `conflict`.
- The second plan writes its refusals, and what `rollway status` and
  `rollway run --follow` print, by this form from the start.

`rollways-clippy-is-its-type-check`, on `rollway-checks-its-types-once`,
changes the crates' tasks. No task here names one that it removes.

**Among the tools:**

1. This change lands and Rollway is published. Nothing has to come before it:
   no program reads the form that it changes.
2. Boomdrive's set takes that version: `flake.nix:415`, the tag in
   `url = "github:boomdrivedev/rollway/v0.3.2"`, and the node `rollway` of
   `flake.lock`, by an update of the pin. Each computer takes the set.
3. Flume and Boom print the one form, each by its own unit, in any order.
4. Once no computer runs a Flume or a Boom of the old form, a change of
   Rollway's own removes the three old places from decision 6's function.

If 3 comes to a computer before 2, nothing stops: `rollway run` gives Flume's
whole JSON as its words, and `rollway ask` gives what Flume or Boom printed
on standard error, or else the JSON.

No record, store or signature changes, so the cloud in production has no step.

## Facts for the builder to check again

The build waits, and other changes can land first. Before the first task:

1. `printed` is still the one place that prints an outcome:
   `git grep -n '"refused"' -- crates/rollway/src`. The other hits are
   Flume's form in tests, an outcome's word in `run.rs`, and a clash's.
2. The lines of the table in decision 2: `git grep -n "Refused::Words" --
   crates/rollway/src`. Give each place that is new or moved its kind by the
   middle column.
3. The 38 rules of `Rule::ALL` in `crates/rules/src/verdict.rs`. If the bolt
   `rollway-runs-an-approved-plan` landed first after all, its rules need
   their arms here.
4. Each error of `draft::proposal` is about what was given, but for a source
   of random ids that fails. That one can stay `invalid_input`.
5. The global option `--drive` still reads after a subcommand (`main.rs:39`).
6. Flume and Boom still print the forms of the Context: in flume,
   `crates/flume-core/src/answer.rs:48` and `:461`; in boom,
   `crates/boom/src/cli.rs:1714` and `:1719`. If one prints `error` already,
   keep the old places all the same.
7. No new reader: search each repository again for `rollway` with `--json`.

## Risks / Trade-offs

- [A person's own script reads `refused`] → it finds no such key and fails at
  once, by the exit code too. No outside account uses Rollway yet.
- [An agent with an older skill reads the new form] → the skill comes from the
  same tag as the program, and `message`, `rule` and `offer` read alone.
- [A place gets the wrong kind] → the table of decision 2 names each place,
  and tests hold each kind by the command that gives it.
- [`next` names `boom`, which the computer lacks] → an ask runs `boom` first,
  so the error would be `failed`.

To go back, a computer takes the version before. It reads today's Flume and
Boom, and nothing that this version writes stays behind.

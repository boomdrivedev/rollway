# Proposal

## New names

The object that Rollway prints with `--json` where it has no answer. The
first four names are those of the accepted rule
`every-tool-prints-an-error-in-one-json-form@964c1dff6018`:

- `error`: the one object that holds an error.
- `kind`: the fixed word in `error` that names the error for a program.
- `message`: the reason in `error`, for a person to read.
- `next`: the commands in `error` that help, an empty list where none does.

The words of `kind`:

- `refused`: Rollway's rules do not take the act on the plan as it stands.
- `invalid_input`: something that the command was given does not read, or is
  not of its form, such as a draft, a brief or an id.
- `not_found`: nothing has the name or the id that the command was given.
- `ambiguous`: more than one thing has the name that the command was given,
  or a choice between several is missing.
- `conflict`: the answers of a planning run contradict each other or the
  plan, and the run committed each clash.
- `failed`: any other error: a store, a key, a file or another program did
  not do what the command needed.

A section of the README:

- "Errors and exit codes": the list of the words of `kind` and of the exit
  codes.

These names stand today and move into `error` as they are: `rule` and
`offer`, beside the kind `refused`, and `clashes`, `written` and `committed`,
beside the kind `conflict`.

## Why

With `--json`, Rollway prints `{"refused": {"rule", "words", "offer"}}`, a
form that no other tool of the family prints, and which does not tell a draft
that does not read from a name that nothing has. The accepted rule gives every
tool one form. It has to change before anybody outside reads it.

## What Changes

- **BREAKING: an error has one form.** With `--json`, a command that is
  refused prints `{"error": {"kind", "message", "next"}}` on standard output,
  in place of `{"refused": {…}}`.
- **Where today's members go.** `words` becomes `message`. `rule` and `offer`
  stand beside the three, on an error of kind `refused` alone. An error that
  is not the rules' has neither, where today it has `null` and an empty list.
- **Each error has a kind** from the list above.
- **`next` names commands** that show what the error is about: the
  proposals, the plan, one proposal's sheet, or what Boom holds.
- **BREAKING: a planning run whose answers clash prints an error** of kind
  `conflict`, with `--json`. Its members of today move into `error`. It still
  exits 3, and the file `clashes.json` that it commits does not change.
- **Rollway reads the one form from Flume and from Boom**, beside each form
  that they print today, wherever it hands on their reason.
- **The README lists** the words of `kind` and the exit codes, and the skill
  `using-rollway` shows the new form.

What a person reads without `--json`, and each exit code, stay as they are. A
command line that Rollway does not understand still prints its usage as text
and exits 2, with `--json` too.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `plan-commands`: the form of an error with `--json`, its kinds, the commands
  that help, and a command line that does not read.
- `planning-runs`: what a run whose answers clash prints with `--json`.
- `planning-asks`: the forms in which an ask reads why Boom or Flume refused.
- `unit-runs`: the forms in which a pass reads why Flume refused.

## Impact

- `crates/rollway`: the printing of an outcome, the kind of each error, and
  the reading of another program's reason. No store, record, schema or
  signature changes, and `crates/rules` and `crates/brief` do not change.
- `README.md` and `plugins/claude-code/skills/using-rollway/SKILL.md`.
- No program in another repository reads Rollway's error today, so nothing has
  to change before this. Flume and Boom change their own form after each
  computer has this version.
- Goes before the bolt `rollway-runs-an-approved-plan`, which changes the same
  commands.

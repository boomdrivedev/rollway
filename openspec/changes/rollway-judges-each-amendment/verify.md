# Verification

The work falls short of one requirement, so the change is not archived. It was
read at the commit `9f8dd338` of `change/rollway-judges-each-amendment`, against
`bolt/rollway-next` at `45aaace4`.

## What fails

**A read of Boom that fails can refuse an amendment.** `unit-runs`, "What cannot
be read makes an amendment wait", says that where Boom cannot be read, each
amendment that needs it "SHALL wait, with the words of what did not read, and
SHALL NOT be refused".

One version can amend a version of its own claim and supersede another claim. 68
versions in Boom's log do. Take a unit that rests on `x@1` and `y@1`, and an
amendment whose pairs are `x@2` for `x@1` and `x@2` for `y@1`:

1. For the first pair, `boom::versions` (`crates/rollway-command/src/boom.rs`)
   asks `boom show x` alone, and gives `x@2` with `supersedes` as none, though
   nobody asked what it supersedes.
2. For the second pair it asks `boom show x@2`, and that call fails.
   `Boom::reads` (`crates/rollway-command/src/commands/amendments.rs`) keeps why
   in `claims_unread`, and keeps the versions of the first pair in `versions`.
3. The rules walk from `x@2`, find no line to `y@1`, and refuse the amendment
   with `claims`: "x@2 did not replace y@1".
4. `Attempt::judged` puts the words of `claims_unread` only on the first answer
   that waits, so the refusal stands.

The same happens where the two pairs are in two amendments of one attempt. No
test has it: `what_stops_an_amendment_by_flumes_plan` stops the whole of Boom.

What holds the requirement: an amendment with an entry in `claims_unread` is
never refused with `claims` for a line that did not read, and waits with those
words. The amendments after it then wait for it. A test has Boom answer
`show x` and fail `show x@2`, for one amendment and for two. This was found by
reading and was not run.

## The checks

`sluice exec bolt/rollway-next` was started once and stopped before its end, by
an instruction that came while it ran: no tests and no whole gate on this
computer. It gave no verdict. Nothing had failed when it was stopped.

- Ended and passed, 17 of the 19 tasks that it started: the format of `rules`,
  `command`, `brief`, `plugin`, `rollway`, `claude-code` and the root; the lint
  of `rules`, `command`, `plugin`, `nix` and `claude-code`; the type check of
  `nix` and `claude-code`; and `root:commits`, `root:openspec` and
  `root:licenses`.
- Stopped before their end: `brief:lint` and `rollway:lint`.
- Owed, on the Mac Studio at the bolt's newest head: one whole run of the gate,
  and the tests of `rules` and `command` with the module's cases in bun, which no
  gate requires.

No test was run in this stage. Each verdict below is from reading the code, the
tests, the cases and their snapshots.

## OpenSpec

- `openspec instructions apply --change rollway-judges-each-amendment --json`:
  `all_done`, 31 of 31 tasks.
- `openspec validate rollway-judges-each-amendment --strict`: valid.
- `openspec archive`: not run.

## The requirements

| Spec | Verdict |
|---|---|
| `amendment-rules` | Met. Each scenario has a case whose snapshot gives its answer, or one of the three property tests |
| `browser-rules` | Met. The module exports `amendments`, its documentation says what the caller proves and where it stops, and bun's test reads the same snapshots |
| `drive-store` | Met. The pin holds the event, it reads as no act, and `amendments_are_taken_and_change_no_plan` has both scenarios |
| `plan-commands` | Met, but for the fault above, which the status shows too, since it makes the same look |
| `unit-runs` | Met, but for "What cannot be read makes an amendment wait" |

The forms that the code reads of Boom were compared with this host's Boom: the
log's accepts of one version and of several, `boom show <name>`, and
`supersedes` of `boom show <name>@<version>`. They agree. Flume's answers are
examples made after its plan, as the design says.

# Verification

The work meets each requirement of the change, by reading. It was read at the
commit `40d4df93` of `change/rollway-judges-each-amendment`, against
`bolt/rollway-next` at `45aaace4`. No test was run in this stage, and the tests
are owed, as "The checks" says.

## The checks

`sluice exec bolt/rollway-next` was started once, with no command. While it ran,
an instruction came to run no tests and no whole gate on this computer, so it was
ended by its process ID and not started again. Sluice gave no verdict: its exit
code was 143, from that end.

- Its first run had ended by then: 19 of 19 tasks passed, 13 of them from moon's
  cache. They are the format of `rules`, `command`, `brief`, `plugin`, `rollway`,
  `claude-code` and the root; the lint of `rules`, `command`, `brief`, `plugin`,
  `rollway`, `nix` and `claude-code`; the type check of `nix` and `claude-code`;
  and `root:commits`, `root:openspec` and `root:licenses`.
- Sluice then ran the 13 cached ones again, since it had no record of its own for
  them. moon counts the 13 as completed, and none failed.

Owed, on the Mac Studio at the bolt's newest head:

- one whole run of the gate, with sluice's verdict;
- the tests of `rules` and `command`, among them
  `a_line_that_does_not_read_refuses_no_amendment`, which its commit says was not
  run where it was written;
- the module's cases in bun, `crates/rules/tests/wasm/cases.test.mjs`.

No gate requires the tests. The tasks whose check is a test are ticked, and this
stage did not confirm those checks by a run.

## OpenSpec

- `openspec instructions apply --change rollway-judges-each-amendment --json`:
  `all_done`, 32 of 32 tasks.
- `openspec validate rollway-judges-each-amendment --strict`: valid.
- `root:openspec`: the change is valid, and archives to specs that pass.

## The requirements

| Spec | Verdict |
|---|---|
| `amendment-rules` | Met. Each scenario has a case whose snapshot gives its answer, or one of the three property tests |
| `browser-rules` | Met. The module exports `amendments`, its documentation says what the caller proves and where it stops, and bun's test reads the same snapshots |
| `drive-store` | Met. The pin holds the event, it reads as no act, and `amendments_are_taken_and_change_no_plan` has both scenarios |
| `plan-commands` | Met. The status makes the look of a pass, asks Flume to keep nothing, and gives null on a drive with the cloud |
| `unit-runs` | Met. Each scenario has a test in `commands/amendments.rs` or `flume.rs` |

**A read of Boom that fails refuses no amendment that needs it.**
`Attempt::by_the_rules` judges an amendment with an entry in `claims_unread`
again with no version of Boom, and counts those handed over before it as taken.
The rules then refuse it only for what no version changes. Else it waits with
Boom's words, and the later ones wait for it. The test has one amendment with
both pairs, two with one each, and one for a version that the unit does not rest
on.

Flume's answers are examples made after its plan, as the design says. No answer
of a Flume that holds `flume amend` was read.

## One remark, which holds nothing back

An amendment can have one pair whose line did not read and another that is wrong
whatever Boom says, such as a version that the unit does not rest on. It is
rightly refused with `claims`. Its words can come from the first pair, "x@2 did
not replace y@1", which nobody knows yet, since `by_the_rules` keeps the first
answer there and not the one judged with no version. The next pass that reads
Boom gives the right words.

# Verify

Read at `671125f9`. Outcome: found work, two items. The change is not archived.

## Found work

### 1. The bolt moved, and the work conflicts with it

`bolt/rollway-plans-itself-without-help` stands at `e0db6be7`, with three landings that this branch does not hold. A trial merge (`git merge-tree`) conflicts in:

- `crates/rollway-command/src/commands/propose.rs`
- `crates/rollway-command/src/commands/start.rs`
- `plugins/claude-code/skills/using-rollway/SKILL.md`

Take the bolt in with a merge. What the merge must keep, beside the text:

- The bolt's `lands::check` (`commands/lands.rs`) refuses a unit whose kind lands nothing, before the write, and gives `kinds_not_read` in the JSON. It takes the one `Made` proposal that this change replaces by `Resolved`. It must read the units that join a waiting proposal too, reworded ones among them, and those of the new proposal, in `rollway propose` and in an agent's start. The bolt's requirement "A proposal whose unit names a kind that lands nothing is refused" is of every unit of the draft. A test must hold it for a unit that joins.
- This change's delta `specs/unit-starts/spec.md` says "Flume is asked nothing" in two scenarios. The bolt's spec now says "Flume is asked to launch nothing", since a start asks flume which kinds land. The delta replaces the whole requirement, so an archive would undo the bolt's words. The delta, and the test `an_agents_start_joins_the_plan_that_waits`, which holds that flume had no call, need the bolt's words.

### 2. The sheet names one unit twice as taken out

`crates/rules/src/since.rs`, `read_run`: each run that takes a unit out pushes it to `taken_out`, and only units that the proposal holds now are removed at the end. A draft takes a unit out, a member changes another unit, the draft gives the first unit again, which comes back under its id, a member changes something again, and a draft takes the unit out again. The sheet then has the line `Taken out of this plan later: <title>.` twice, and `taken_out` in the JSON holds the unit twice.

A trial test, not kept, gave the changes drop `a2`, signed points of `a1`, add `a2`, signed points of `a1`, drop `a2`:

    assertion `left == right` failed
      left: ["a2", "a2"]
     right: ["a2"]

The requirement "The sheet marks what came in since the proposal was made" names each unit that agents' changes took out, and `taken_out` holds each such unit: once each. A test in `crates/rules/tests/rules/since.rs` should hold it.

## The checks

`sluice exec bolt/rollway-plans-itself-without-help`, run once at `671125f9`: exit 0, 9 tasks passed, recorded. It runs static checks and the specs' check, and no tests. The branch did not hold the bolt's newest head.

The tests that the tasks name, run by name, all pass:

| Tests | Passed |
|---|---|
| rules `joining::` | 6 |
| rules `since::` | 5 |
| command `drafts::`, the table of cases | 1 |
| command `answers::` | 1 |
| command `commands::propose` | 16 |
| command `commands::show` | 34 |
| command `a_draft_joins_while_the_key_waits` | 1 |
| command `the_columns_give_who_made_each_change` | 1 |
| command `commands::start::tests::a…`, the three of task 2.5 among them | 15 |
| end to end, `a_proposal_read_back_refused_and_answered_with_no_security_key` | 1 |

The two `grep` checks of tasks 4.1 and 4.2 give what they ask.

## OpenSpec

- `openspec instructions apply --change new-work-joins-the-plan-that-waits --json`: 15 of 15 tasks done.
- `openspec validate new-work-joins-the-plan-that-waits --strict`: valid.
- `openspec archive`: not run.

## Requirements and scenarios

Each scenario of the four deltas has a test or a case of the drafts' table that holds it, and the code does what each requirement says, but for item 2. The two scenarios of `unit-starts` hold at this head and need the words of item 1.

## The rules and the brief

- No demand was found that no task carried. Item 1 comes from work that landed in the bolt after this change was written.
- Each claim that the change cites is accepted at the version that it cites.
- `a-repository-is-in-at-most-one-waiting-proposal@f536db58d647` speaks, in its consequences, of a mark for what came since the member opened the sheet. The work marks what came since the plan was made, and design decision 10 says why.
- `an-agent-proposes-to-rollway-from-a-draft-that-names-bolts-and-units-by-name@1cbd6c359d74` lists the draft and then the plan as where a name is found. The work looks in the waiting plan between the two, which joining it needs.

## Artifacts

The brief names one, the written plan on `change/a-draft-joins-the-plan-that-waits` (`ab89afe5`). It opened. The work differs from it in these, and each is a decision of this change's design:

- The joining and the marks are decided in `crates/rules`, by `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`.
- An agent's `rollway start` joins too, by `a-repository-is-in-at-most-one-waiting-proposal@f536db58d647`.
- The mark comes from the difference that a run of agents' changes leaves, and not from the newest change.
- The JSON field is `since_made`, and not `since`.

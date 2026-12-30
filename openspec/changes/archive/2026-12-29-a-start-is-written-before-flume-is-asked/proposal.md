# Proposal

## Why

Rollway asks flume to run a unit first, and writes the unit's start later, from the launch that it then finds in flume's store by name, kind, branch and time. Where the computer stops between the two, the plan does not know of the start, a member can drop work that already runs, and a launch by hand can pass for the unit's own. Two accepted claims say otherwise: the start is in the plan first, and the launch belongs to the unit by its id alone.

## What Changes

- A pass writes a unit's start, `v1.WorkAttemptStarted`, before it asks flume for the launch. The start holds the launch's id, the number of the try and the branch that the unit starts from.
- Each unit's launch gives flume that id. A pass that finds a start whose launch flume does not hold asks for the same launch again, by the same id.
- **BREAKING** A launch in flume's store is a unit's only by its id. A launch by hand with a unit's name no longer starts the unit: flume refuses the unit's own launch, and the unit comes back.
- Rollway's rules judge a start's launch, number and branch, and the store's tables hold a unit's launch.
- A unit with no bolt starts from the default branch that flume names, since its start must hold a branch.
- Where flume did not run, gave no answer, or needs a person to lock a kind first, the unit stays started and is asked for again. Before, it stayed queued.
- **BREAKING** A started unit cannot be dropped while flume takes its launch, so the answers for that case go: the pass's `unrecorded` for it, and `launched` and `launched_unread` of `rollway drop`.
- A test stops a run before and after each of its calls and starts it again: no unit starts twice and none is lost.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `unit-runs`: when a unit's start is written, by what a launch is a unit's, what a pass asks again, and what its answer says.
- `plan-rules`: the start of a unit's try is judged by its launch, its number and its branch.
- `drive-store`: the tables hold the launch of a unit and of each of its tries.
- `plan-commands`: a drop no longer says what flume was asked for already.
- `unit-starts`: a unit whose kind flume refuses came back, which the code does already and the spec does not say.

## Left out

A bolt's start is not written into the plan by this change, and a bolt's place is still found by its name, kind and repository. Both `a-unit-starts-in-the-plan-before-its-launch-is-asked-for@13a247e456e4` and `a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553` ask it of bolts too. The unit `a-bolts-start-is-written-before-flume-is-asked` holds that part, in the plan that follows this one (`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`). A bolt's way of today stays as it is.

## The rules that this keeps

| Rule | What this change does to keep it |
|---|---|
| `a-unit-starts-in-the-plan-before-its-launch-is-asked-for@13a247e456e4` | Writes a unit's start at the store's head first, and asks after it |
| `a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553` | Matches a unit's launch by its id alone, and asks again by the same id |
| `a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged@f3cef3380786` | Leaves what each end means for a unit as it is |
| `a-unit-that-came-back-is-tried-again-or-dropped@1836fc544649` | Gives a new id to a try only after a retry |
| `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc` | Reads flume's store for the launch before it asks again |
| `rollways-rules-judge-each-act-against-the-plan-as-it-stands@482e68584145` | Judges the start in the rules' crate, at the store's head |
| `a-rule-two-tools-apply-has-one-owner@9141538ac2c2` | Asks flume for the default branch, and works out none itself |

The design names the others.

## Impact

- `crates/rules`: the act of a start, its judgement, and which record of flume's is a unit's.
- `crates/rollway-command`: the pass, the call `flume launch`, the store's tables, `rollway drop` and the follow.
- The README and the Claude Code plugin's skill `using-rollway`.
- The store's schema does not change: it holds `v1.WorkAttemptStarted` already. The tables are built again from the log.

# Proposal

## Why

A unit's start stands in the plan before flume is asked for its launch, and a bolt's does not. Rollway asks flume for a bolt's place, writes nothing, and later finds the place by name, kind and repository. So a stop in that moment leaves a plan that does not know of the start, and a place that somebody launched by hand passes for the bolt's own. Two accepted claims ask the same of a bolt as of a unit.

## What Changes

- A pass writes a bolt's start, `v1.WorkAttemptStarted`, before it asks flume for the bolt's place. The start holds the launch's id, the number of the try and the branch that the bolt is cut from.
- A pass that finds a bolt's start whose launch flume does not hold asks for the same launch again, by the same id, and writes no second start.
- **BREAKING** A place is a bolt's only by the id of the launch that the bolt's start names. A place that somebody launched by hand serves the bolt no more: flume refuses the bolt's own launch, and the bolt comes back.
- **BREAKING** A bolt whose place was dropped, or whose launch was refused, comes back in the plan: the pass writes the end of its launch. One line says so, with `rollway retry --bolt` and `rollway drop --bolt`. The `flume launch` that a person ran by hand goes.
- A bolt that is tried again takes up the branch that its earlier place left, so what its units landed there stays.
- **BREAKING** A bolt's launch is never asked for without its id. A flume that takes no id refuses it, and the bolt comes back.
- A pass writes `v1.BoltBranchCreated` once flume's store shows the place of a bolt's start, once for each launch, and before it writes that launch's end or the bolt's close.
- Rollway's rules judge a bolt's start: a bolt that has started, came back or is not open takes none. The store's tables hold a bolt's launch.
- A bolt that is under way when this version first runs goes on in its place, with no step by hand, where Rollway launched that place.
- The test that stops a run before and after each of its calls holds a bolt too: no bolt starts twice and none is lost.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `unit-runs`: when a bolt's start is written, by what a place is a bolt's, when its branch is recorded as made, what a pass asks again, and when a bolt comes back.
- `plan-rules`: the start of a bolt's try is judged by its launch, its number and its branch, and changes the bolt.
- `drive-store`: the tables hold the launch of a bolt and the branch that it is cut from, and the store holds that each launch made the bolt's branch.
- `plan-commands`: the status takes a bolt that came back from the plan alone, and a bolt's drop names the launch that the plan holds.

## Left out

Of the two claims of this work nothing is left out. One thing near them stays as it is: the place of a bolt that a yes or a drop takes out of the plan. The unit `a-yes-that-drops-a-bolt-with-a-place-ends-the-place` of this bolt holds it, and it waits for this change.

## The rules that this keeps

| Rule | What this change does to keep it |
|---|---|
| `a-unit-starts-in-the-plan-before-its-launch-is-asked-for@13a247e456e4` | Writes a bolt's start at the store's head first, and asks flume after it |
| `a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553` | Finds a bolt's place by its launch's id alone, and asks again by the same id |
| `a-unit-that-came-back-is-tried-again-or-dropped@1836fc544649` | Brings a bolt back at a refused launch or a dropped place, and starts it again only after a member's retry |
| `a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended@e2c300ed6c28` | Records the branch as made once flume's store shows the bolt's place, takes up a branch that a try of the bolt made, and lets flume refuse one that anything else made |
| `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` | Names the one part left out, with the queued unit that holds it |
| `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc` | Reads flume's store for the launch before it asks again |
| `rollways-rules-judge-each-act-against-the-plan-as-it-stands@482e68584145` | Judges the start in the rules' crate, at the store's head |
| `a-rule-two-tools-apply-has-one-owner@9141538ac2c2` | Asks flume for the default branch, and works out none itself |

The design names the others.

## Impact

- `crates/rules`: the start of a bolt, what is due of a bolt with no place, and which record of flume's is a bolt's. The WebAssembly module `rollway-rules` changes with it.
- `crates/rollway-command`: the pass, the bolts' places, the follow, `rollway status`, `rollway drop --bolt` and the store's tables.
- The README and the Claude Code plugin's skill `using-rollway`.
- The store's schema does not change: it holds `v1.WorkAttemptStarted` and `v1.WorkAttemptFinished` of a bolt, and `v1.BoltBranchCreated`, already. The tables are built again from the log.

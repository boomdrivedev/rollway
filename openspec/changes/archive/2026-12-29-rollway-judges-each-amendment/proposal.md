# Proposal

## Why

A member can accept a newer version of a claim while an agent builds a unit on the version before it. Planning then writes an amendment, and the amendment itself carries no signature. So a drive must find the member's signed accept behind each one before the agent works by it, and read it from the drive's own records, never from the amendment's word.

## What Changes

- Rollway's rules gain one pure function that judges the amendments of one attempt of a unit: hand over, wait, or refuse with `landed`, `ended`, `follows`, `claims` or `made_by`. It keeps nothing and calls nothing.
- The WebAssembly module gives the same function to the cloud, whose broker judges by it on a drive that it serves.
- Rollway pins the published schemas that hold `v1.WorkAttemptAmended`, and its store takes that event as no act on the plan.
- On a drive with no cloud, each pass of `rollway run` judges each amendment that Flume does not hold, and hands over by `flume amend` those that the function lets through. Its answer names each amendment that it handed over, that waits, that it refused and that Flume did not keep, with why. One that Flume does not keep stops none after it.
- `rollway status` names each amendment that no place took, with the reason of its refusal in the published words. One that came to work that landed or ended stays answered after Flume removed the place.
- `rollway run --follow` says each of these once for as long as it stays the same.
- `README.md` and the skill `using-rollway` say what a run does with an amendment, and that a drive with no cloud keeps no record of a refusal.

Rollway writes no amendment in this change, and it writes no event of a refusal.

## Capabilities

### New Capabilities

- `amendment-rules`: which amendments of a unit's running attempt go to its place, which wait and which are refused, and why.

### Modified Capabilities

- `browser-rules`: the module gives a JavaScript host the judging of amendments.
- `drive-store`: the pinned schemas hold `v1.WorkAttemptAmended`, which the store takes and which is no act.
- `plan-commands`: `rollway status` names each amendment that is not taken.
- `unit-runs`: a pass on a drive with no cloud judges each amendment, hands it over through Flume and answers for it.

## Impact

- `crates/rules`: a new module, its JSON door, its WebAssembly export, its table of cases, and the events' Rust written again from the newer pin.
- `crates/rollway-command`: the reads of Boom and Flume, the pass, the follow, `rollway status` and the store's reading of the event.
- `devenv.yaml` and `devenv.lock`: the pin of `boomdrivedev/schemas`. It is `71788b416dba`.
- Flume must hold `flume amend` and the `amendments` of `flume status`, and give the same `amendments` with each place of `flume store`, which holds a place after its removal. With an older Flume an amendment waits, and nothing else of a pass changes.
- No new dependency, crate or tool.

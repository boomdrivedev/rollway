# Proposal

## Why

You move a drive into the cloud, and its work under way finishes first. Today Rollway goes on to start each queued unit whose turn comes, so the work under way never ends and the join finds no end.

## What Changes

- While a drive joins a cloud, no queued unit starts and no bolt starts, by `rollway host` and by `rollway run` alike. What has started goes on to its landing: each started unit, each bolt with work in it, and each merge that was asked for.
- `rollway start` and `rollway ask` are refused meanwhile with `This drive is joining a cloud. New work starts there.` An agent's `rollway start`, which only proposes, is taken.
- `rollway status` and `rollway plan` say that the drive is joining and since when. Each queued unit whose turn would have come says that it waits for the join. A yes says before the key signs that its work waits.
- A join that is given up lets the work go on with no new yes, within a minute where `rollway host` runs.
- Rollway asks one question, whether new work may start in this drive, and since when not. One function answers it, and until Weir's answer is pinned it says yes. So nothing changes for a person when this lands: the cloud takes no join today.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `unit-runs`: what is due, and what a pass and a follow do, while a drive joins a cloud: which bolts and units start, which ask for a merge stands, and what a follow says at its end.
- `resident`: what the resident starts and looks at while a drive joins, and after a join that is given up.
- `background-runs`: what a run's file says at its end where new work waited for a join.
- `unit-starts`: the refusal of a start by hand.
- `planning-asks`: the refusal of an ask.
- `plan-commands`: what the plan, the status, a unit's read and a retry say of the wait.
- `member-answers`: what a yes says that starts nothing yet.

## Rules that the work keeps

- `rollway-has-a-resident-rollway-host@809eca224870`: the change builds the last sentence of its point 3. A run by hand keeps it too.
- `a-drive-joins-the-cloud-by-turning-on-its-sync@3e620b576a47`: the work under way finishes before the join, so nothing that has started is held back.
- `each-wait-names-whom-or-what-it-waits-on@0976537a1238`: each unit that the join holds back says so, and the drive says since when. The wait ends by itself when the join ends, and nobody lifts anything in Rollway.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: what starts while a drive joins is decided in `rollway-rules`, from a value that its caller gives.
- `each-command-runs-through-a-library-call-that-takes-its-outside-services@884771e851c3`: the question is an outside service of a command and of the resident, so a test answers it.
- `every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml@8cda179f9303` and `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: Weir owns the answer. Rollway reads no mark in a `host.toml` by code of its own.
- `a-unit-starts-in-the-plan-before-its-launch-is-asked-for@13a247e456e4`: a start that the plan holds counts as started, so Flume is still asked for its launch.
- `a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended@e2c300ed6c28`: it stands, but for the start, which waits for the join.
- `no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`: the resident asks the question off its runtime's threads, under the halt of its stop.
- `a-recorded-time-is-rfc-3339-in-a-field-named-at@3033ec0a79ec`: the JSON gives the time as `joining_since_at`, in RFC 3339 in UTC.
- `every-tool-prints-an-error-in-one-json-form@964c1dff6018`: the two refusals take that form.
- `a-fake-is-proved-by-its-seams-suite-alone@14e02851c8d2`: the tests' stand-in is a plain value that a test gives, with no logic and no test of its own. The suite of the seam comes with its first real profile, in the unit `rollway-asks-weir-whether-a-drive-is-joining`.
- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`: the next section.

## What this leaves out

| Part | What stays meanwhile | Who holds it |
|---|---|---|
| The mark on the drive in the computer's own `host.toml`, the functions that write it and take it out, and Weir's answer | Nothing marks a drive | Weir's change `a-computer-knows-that-a-drive-is-joining-a-cloud`, built on its branch at 3dfd20a and not landed on 2026-12-31 |
| The body of `answer` in `crates/rollway-command/src/new_work.rs`, which asks Weir, with the pin of that Weir and the seam's suite | It says that new work may start | The unit `rollway-asks-weir-whether-a-drive-is-joining`, in the proposal `01a2ca9e61786f6959ef3f892735fb10` of the drive `local` |
| The command that begins a join and gives it up | No drive joins | No unit. By the answer to this unit's question nobody has it, and no accepted claim names it |

Only the second part is Rollway's own part of `rollway-has-a-resident-rollway-host@809eca224870`. Until it lands, nobody reads point 3 as done. The rule holds for it once the plan has the unit, by a member's yes to that proposal. No agent gives that yes, and this change lands after it.

The unit is in the bolt of this change, since a unit waits only for units of its own bolt or for work that has landed. So the bolt reaches `main` after it, and it needs Weir's change on Weir's `main` first, unless the member moves it on the sheet.

The third part is not Rollway's: the join is the drive's, for every tool. Whoever holds it is named here before this change lands, or a person's word that it is left out.

## Impact

- `crates/rules`: `plan.rs`, `turns.rs` and `due.rs`. The texts that the WebAssembly module reads and gives stay as they are.
- `crates/rollway-command`: a new module `new_work`, and the pass, the follow, the resident's look, the run's file, and the words of the commands named above.
- No event, no schema, no dependency and no pin changes.

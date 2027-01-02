# Proposal

## Why

Rollway's rules and its store keep a drive's milestones, and no command shows one. So nobody can see which results come next or what is left of them, and nobody has a milestone.

## What Changes

- `rollway milestones` lists the drive's milestones: the open ones in the drive's order, then the reached ones, each with the day on which it was reached. Each has its name, its one sentence and its targets.
- Each target says what is known: that it is met, what is left, that no work is planned for it, or that the state is not known, with why.
- A unit that planning amended or kept counts at the version that the amendment puts it on, where the amendment stands.
- A target names each unit of its claim that a member dropped, and gives planning's reason where it said that a repository needs no work.
- A target in words says who ends it, and whether they did.
- On a drive with no cloud, Rollway asks timber's process on this computer which version each place has. Where nothing answers, the target says so, and the command still answers.
- `rollway milestones --json` gives the same as data.
- A drive with none says so in one line, with the command that makes one.
- `rollway status` gives one line more: the next open milestone and how many of its targets are left.

## Capabilities

### New Capabilities

- `milestone-commands`: what the terminal shows of a drive's milestones, and what each target says.

### Modified Capabilities

- `plan-commands`: `rollway status` gives the next open milestone.
- `drive-store`: `rollway milestones` is one of the commands that only read.

## Rules that the work keeps

- `a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once@800fce569cd8`: the list has the drive's order, and a reached milestone stays reached. The units are found through the claims that they name, at the read.
- `a-milestones-state-is-worked-out-and-only-its-reaching-is-stored@ae97321c65a9`: each state is worked out at each read, and the command writes nothing. It gives no percent. What no tool answers is not known, never "not met". A unit that planning amended or kept counts at the newer version, and a target names each unit that a member dropped.
- `a-changed-claim-reaches-work-in-flight-as-an-amendment@4956387d6110`: an amendment proves nothing of itself, so one counts only as the one judge of the rules answers it, and for work that merged only where its place took it.
- `a-target-with-no-work-asks-for-it-once@f0ac15ba6be9`, points 2 and 3: the target names what was dropped, and shows planning's reason while it stays not met. The rest of that rule is left out below.
- `a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553`: an amendment is of a unit's attempt by the launch that its start names.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: `rests_on` and the judge of `commands/amendments.rs` say what an amendment does, and no second rule is written.
- `a-rollway-command-opens-its-store-only-to-read-or-write-it@6e38ed2cb39b`: the store is shut while flume and Boom are asked about an amendment.
- `a-target-in-words-ends-by-the-word-of-the-member-it-names@896111c2d6d0`: such a target names its member, and is met only by that member's word.
- `timber-answers-what-runs-where-and-rollways-rules-take-the-answer@81accb293a2e`: Rollway asks timber on the host and never reads timber's store. The design's decision 3 departs from it in one point and says why.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: `rollway-rules` decides each state, from answers that its caller gives.
- `each-command-runs-through-a-library-call-that-takes-its-outside-services@884771e851c3`: timber's answer comes through the seam that `Host` has already.
- `each-of-rollways-reads-shows-the-acts-the-store-passed-over-on-what-it-shows@1a346a0e0ed1`: the list ends with each act on the milestones that the store passed over.
- `each-wait-names-whom-or-what-it-waits-on@0976537a1238` and `a-figure-a-tool-cannot-measure-is-absent-with-its-reason@dcc7ca47e4d6`: a target that is not met says what it waits for, and one that is not known says why.
- `a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071`: the acts on milestones are selected by their generated names, and a test holds that selection to the definition's list of names.
- `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`: one table holds how timber's answer gives the version at a place, with one case for each kind of refusal and each answer as a snapshot.
- `a-recorded-time-is-rfc-3339-in-a-field-named-at@3033ec0a79ec`: the JSON has `reached_at` and `ended_at`.
- `the-service-manager-starts-each-resident@976f5b94d4e5`: the command starts no process of timber's.

## What this leaves out

| Part | What stays meanwhile | Who holds it |
|---|---|---|
| Making and changing a milestone | The line for a drive with none names `rollway milestone make <file>`, which this change does not build | The unit `a-person-makes-and-orders-milestones`, in this same bolt. The bolt reaches main with both |
| Who writes that a milestone was reached | An open milestone whose targets are all met says that it is not yet written as reached | The unit `a-reached-milestone-is-written-once` of Rollway |
| timber's own answer whether a place holds a landing, through pins too, and whether work can reach the place (`timber-answers-what-runs-where-and-rollways-rules-take-the-answer@81accb293a2e`, point 1). With it goes the name of a unit whose work can never reach the place (`a-milestones-state-is-worked-out-and-only-its-reaching-is-stored@ae97321c65a9`) | Such a target reads as not known, with why | The unit `timber-answers-what-runs-where` of timber, and the unit `rollway-asks-timber-what-runs-where` of Rollway, which also names a unit whose work can never reach the place |
| The ask for work of a target that has none, its offer as one act, and the order of planning (`a-target-with-no-work-asks-for-it-once@f0ac15ba6be9`, points 1, 2, 4 and 5) | The target says that no work is planned, and a member asks with `rollway ask` | The unit `a-target-with-no-work-asks-for-it-once` of Rollway |
| The move of a target to its claim's new version, with the list of what moved and joined (`a-target-moves-to-its-claims-new-version-once-planning-has-answered@5437484da85b`) | A target keeps the version that it was set with, and a unit counts at its plan's version and at each that it was amended to | The unit `a-target-moves-to-its-claims-new-version` of Rollway |

`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks for a planned piece of work for each part before the change lands. Each has the unit that the table names.

## Impact

- `crates/rules`: a new module, `targets`, and one function beside `rests_on`. No published form, no event and no answer of the WebAssembly module changes.
- `crates/rollway-command`: the new command, its line in the status, one more question to timber, one more read of the store, and the judge of the amendments asked for the units of a target.
- `README.md`: one row, and two sentences that name the commands that only read.
- No new dependency and no moved pin.

# Verify

Outcome: stopped short, and the change is not archived. The checks pass, OpenSpec passes and the code meets the specs as far as this stage read it. One demand is open: no planned work holds the part of the design that the change leaves out.

## The open demand, which no task carried

`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks that a planned piece of work holds each part that is left out before the change lands, or that a person agreed to leave it out.

- `proposal.md` ("Left out of this change", and the table of rules), `design.md` (Non-Goals, and Risks) and `tasks.md` (the rules for each task) say that the unit `a-member-signs-a-bolts-wait` holds the part.
- `rollway show a-member-signs-a-bolts-wait --drive local` gives that unit as `dropped`. In the plan's JSON the only other unit under `a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed` is `status-names-each-long-wait`, dropped too. No queued or started unit names that claim but this one.
- So nothing in the plan holds two parts of that claim:
  1. A bolt takes the policy that its approved plan names, and the line of a bolt that waits names that plan. The brief of this work asks for the name too. The proposal says that the pinned schema set, `8636a05e`, gives a plan no field for it.
  2. Only a member's signed act makes a bolt wait, and an unsigned setting counts for nothing. Until then an agent's setting still holds a bolt, and this change says `an agent set it to wait`.
- This stage found no record of why the unit was dropped, nor of a person who agreed to leave the two parts out. That is a fact outside the repository, so it needs an answer. The texts above are to be mended by that answer.

## The checks

`sluice exec bolt/long-waits-are-named`, once, at `63c9f6701`: passed, exit 0, `passed: 7 tasks`. These are the checks of a merge into a bolt, which run no tests. This stage ran no test, and read the tests in the code.

## OpenSpec

- `openspec validate each-long-wait-says-for-what --strict`: `Change 'each-long-wait-says-for-what' is valid`.
- `openspec instructions apply --change each-long-wait-says-for-what --json`: `all_done`, 22 of 22 tasks.
- `openspec archive` was not run.

## The specs against the code

Read in the diff from `5ea0a352c`, the head of the bolt. Each requirement of `work-waits` and of `plan-commands` has code that does what it says. Most scenarios have a test that holds them. These have less:

- "Room that is no seat": a test holds that Flume's unknown word is read, and none holds the text `waits for room` (`commands/for_what.rs`).
- "A bolt that landed without its unit": a test holds the wait for the person's move, and none holds `rollway show` and the name as its command (`with_show` in `commands/standing_now.rs`).

Neither is a fault in what the code does.

## The rules

| Rule | Found |
|---|---|
| `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` | Not met: see above |
| `a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed@0a22210d8e8a` | Met for the member and the branch's policy, with since when. The approved plan and the signature are the open parts |
| `each-wait-names-whom-or-what-it-waits-on@0976537a1238` | Met: each wait has one kind, and one for a person or an agent says for what |
| `a-figure-a-tool-cannot-measure-is-absent-with-its-reason` | Met: `since_unread` and `not_known` |
| `a-recorded-time-is-rfc-3339-in-a-field-named-at` | Met: `since_at`, `set_at`, `until_at`, in UTC |
| `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database` | Met: `long` and `queued` are in `rollway-rules` and call nothing |

## Artifacts

The brief names no artifact that shows what the work builds. The layouts in `design.md`, decision 7, agree with the snapshots at 80 and at 120 columns in their words and their order.

## Also seen

- Sluice says that the branch `would conflict` with `main` at `8787a58` in `README.md`, `flume.rs`, and `bolts.rs`, `plan.rs`, `plan/glance.rs`, `plan/glance/tests.rs` and `unit.rs` of `commands`. The bolt has not moved, so this meets the bolt on its way to main.
- `rollway show <unit>` marks a dropped unit beside it as `done`, as it did before this change. So the page of this unit shows `a-member-signs-a-bolts-wait` as `done`, which hides the open demand.

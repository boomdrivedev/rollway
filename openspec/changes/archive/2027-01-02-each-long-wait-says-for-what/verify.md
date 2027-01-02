# Verify

Outcome: the work holds, and the change is archived. The checks pass, OpenSpec passes, the code meets the specs as far as this stage read it, and a planned unit holds each part that the change leaves out.

## The parts left out

`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks that a planned piece of work holds each part. This stage found that the unit which the change named, `a-member-signs-a-bolts-wait`, was dropped, and stopped short. The answer names the units that hold the parts of `a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed@0a22210d8e8a`:

- `rollway-speaks-the-new-forms`: a bolt takes its policy from its approved plan, and with a member's signature, once the published schemas have the fields.
- `only-a-member-sets-a-bolt-to-wait`: only a member sets a bolt to wait.

The proposal, the design and the tasks now name these two. That they are planned is the answer's word, and this stage did not read the units. No code changed after the checks.

## The checks

`sluice exec bolt/long-waits-are-named`, once, at `63c9f6701`: passed, exit 0, `passed: 7 tasks`. These are the checks of a merge into a bolt, which run no tests. This stage ran no test, and read the tests in the code.

## OpenSpec

- `openspec validate each-long-wait-says-for-what --strict`: `Change 'each-long-wait-says-for-what' is valid`.
- `openspec instructions apply --change each-long-wait-says-for-what --json`: `all_done`, 22 of 22 tasks.
- `openspec archive each-long-wait-says-for-what --yes`: it applied the specs, in the commit that holds this report.

## The specs against the code

Read in the diff from `5ea0a352c`, the head of the bolt. Each requirement of `work-waits` and of `plan-commands` has code that does what it says. Most scenarios have a test that holds them. These have less:

- "Room that is no seat": a test holds that Flume's unknown word is read, and none holds the text `waits for room` (`commands/for_what.rs`).
- "A bolt that landed without its unit": a test holds the wait for the person's move, and none holds `rollway show` and the name as its command (`with_show` in `commands/standing_now.rs`).

Neither is a fault in what the code does.

## The rules

| Rule | Found |
|---|---|
| `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` | Met by the answer: see above |
| `a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed@0a22210d8e8a` | Met for the member and the branch's policy, with since when. The approved plan and the signature are left to the two units above |
| `each-wait-names-whom-or-what-it-waits-on@0976537a1238` | Met: each wait has one kind, and one for a person or an agent says for what |
| `a-figure-a-tool-cannot-measure-is-absent-with-its-reason` | Met: `since_unread` and `not_known` |
| `a-recorded-time-is-rfc-3339-in-a-field-named-at` | Met: `since_at`, `set_at`, `until_at`, in UTC |
| `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database` | Met: `long` and `queued` are in `rollway-rules` and call nothing |

## Artifacts

The brief names no artifact that shows what the work builds. The layouts in `design.md`, decision 7, agree with the snapshots at 80 and at 120 columns in their words and their order.

## Also seen

- Sluice says that the branch `would conflict` with `main` at `8787a58` in `README.md`, `flume.rs`, and `bolts.rs`, `plan.rs`, `plan/glance.rs`, `plan/glance/tests.rs` and `unit.rs` of `commands`. The bolt has not moved, so this meets the bolt on its way to main.
- `rollway show <unit>` marks a dropped unit beside it as `done`, as it did before this change. So the page of this unit shows `a-member-signs-a-bolts-wait` as `done`.

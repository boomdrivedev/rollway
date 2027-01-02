# Proposal

## Why

Work stands still for hours and no command says so. `rollway plan` reads a unit that Flume has queued for a seat as `at work`, `rollway status` prints every started unit as `runs`, and neither says since when anything has waited. A finished bolt that needs an approval says so, but not who or what made it wait. So finished and stuck work reaches nobody.

## What Changes

- `rollway status` and `rollway plan` list each unit and bolt that has waited for over ten minutes, the longest first, each with what it waits for and since when. Their JSON gives the same as `long_waits`.
- A started unit that Flume has queued for a seat says that it waits for one, with its place in line. It has no mark of work and is not counted as at work, in `rollway plan`, `rollway status` and `rollway show`.
- A unit or a bolt whose work is in the merge queue and not yet under test says that it waits for the queue.
- Where Flume gives no answer, and no run recorded a wait, the state reads `not known`, where it read `at work` or `on its way to main`. The command still answers.
- The first line of the plan counts the started units that wait and those whose state is not known apart from those at work.
- A bolt that waits for an approval names what made it wait, and since when: the member who set it, or the policy of the branch that it lands on. One that an agent set says that an agent did.
- A unit's JSON gives its wait as `wait`, and why its state is not known as `not_known`.

### Left out of this change

**The policy that an approved plan names.** A bolt can wait by the member, by the approved plan or by its branch's policy. This change names the first and the last. In the schema set that Rollway pins (`boomdrivedev/schemas` at `8636a05e`), a proposal's bolt holds `bolt`, `goal`, `name`, `new` and `repository` alone. So no plan can name a policy, and no bolt waits because of one today. The unit `rollway-speaks-the-new-forms` holds that part, with the member's signature on a bolt's policy: both come once the published schemas have the fields. The unit `only-a-member-sets-a-bolt-to-wait` holds that only a member sets a bolt to wait. The words and the JSON here leave room for that third source, and nothing is built for it (`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`).

Also not in it: who may set a bolt to wait, a message or a card when something waits too long, and any change in Flume or sluice.

## Capabilities

### New Capabilities

- `work-waits`: what each unit and each bolt that does not run waits for and since when, which waits are long, what made a bolt wait for an approval, and when a state is not known.

### Modified Capabilities

- `plan-commands`: the plan's counts, a unit's line, the order of the lines, what a slow Flume leaves of a unit and of a bolt, and what `rollway status` gives after what waits for a person.

## The rules that this work keeps

| Rule | What the work does to keep it |
|---|---|
| `each-wait-names-whom-or-what-it-waits-on@0976537a1238` | Each wait names a person, an agent, other work, the merge queue, an approval, room or who stopped it. A wait for a person or an agent says for what: an answer or a move |
| `a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed@0a22210d8e8a` | Each place that shows a bolt that waits says who or what made it wait, and since when. The approved plan and the member's signature are left to `rollway-speaks-the-new-forms`, and that only a member sets a bolt to wait to `only-a-member-sets-a-bolt-to-wait` |
| `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` | Each part left out is named above, with the unit that holds it |
| `a-figure-a-tool-cannot-measure-is-absent-with-its-reason@dcc7ca47e4d6` | A time or a state that no tool gives is absent, with the reason, and never a guess |
| `a-recorded-time-is-rfc-3339-in-a-field-named-at@3033ec0a79ec` | Each time in the JSON is RFC 3339 in UTC, in `since_at`, `set_at` or `until_at` |
| `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f` | Which waits are long, their order and a queued unit's wait are decided in `rollway-rules`, which calls nothing |
| `a-member-is-named-by-id-in-records-and-by-alias-to-people@c078bd263153` | The JSON names a member by the id. The text does too, as Rollway's other texts do: the store holds no alias |
| `each-command-runs-through-a-library-call-that-takes-its-outside-services@884771e851c3` | Flume and sluice are asked through the seam that the commands have, so each test runs a whole command on fakes |

## Impact

- `crates/rules`: one new module, which the WebAssembly modules do not export.
- `crates/rollway-command`: the reads of Flume and sluice, `status`, `plan`, `show` and the store's reads. No table, no event and no schema changes.
- `rollway status` asks Flume where each started unit stands, as `rollway plan` does, on a drive with no cloud.
- The JSON gains fields and loses none.
- `README.md`.

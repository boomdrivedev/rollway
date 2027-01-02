# Verify

Read at b15d0aebe, against `bolt/say-yes-to-one-bolt`.

**Outcome:** the checks pass and the work meets the specs. The change is not archived: `proposal.md` leaves out two parts of the accepted design, and no planned work that this stage could find holds them. That needs an answer from the planner.

## Checks

- `sluice exec bolt/say-yes-to-one-bolt`, run once: passed, 13 tasks, recorded for b15d0aebe.
- These are the bolt's checks: format, lint, types and specs. They run no tests, and this stage ran none. That the tests pass rests on the apply stage's ticked tasks. What is said of tests below comes from reading them.

## OpenSpec

- `openspec instructions apply --change a-yes-takes-one-bolt-of-a-proposal --json`: 34 of 34 tasks done.
- `openspec validate a-yes-takes-one-bolt-of-a-proposal --strict`: valid.

## Needs an answer: the parts left out

`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` asks that planned work holds each part left out before the change lands. `proposal.md`, "What this leaves out", names two:

| Part | What was found on 2027-01-02 |
|---|---|
| An owner by name and alias in the list of bolts, as the decision's example shows (`a-member-is-named-by-id-in-records-and-by-alias-to-people@c078bd263153`). `proposal.md` says that the planner names a unit before this change lands | `rollway plan --drive local` has no such unit. `local` is the one drive that this host lists |
| The page of Boomdrive Cloud, on which a member picks bolts. `proposal.md` gives it to `boomdrive-cloud` | That repository's plan is not on this host, so this was not seen either way |

No task carries this. A task could not: a unit enters the plan by a proposal and a member's yes.

## The decision's eight points

| Point of `a-proposal-takes-a-yes-for-each-owners-part@0870518a8970` | Code | Tests read |
|---|---|---|
| 1. A yes names its bolts | `answering.rs` `shares_of_yes`, `commands/only.rs` | `one_bolt_of_three`, `only_one_bolt_of_several`, `only_names_a_bolt_that_waits` |
| 2. A unit is in the part of each owner | `shares.rs` `Reading::of` | `a_drop_of_a_unit_in_two_parts` |
| 3. A bolt becomes work in one step, the others wait | `answering.rs` `settle`, `shares.rs` `ready` | `one_bolt_of_three` looks at each unit of the other two; `no_unit_that_waits_is_work` over every sequence |
| 4. A bolt left out that a unit waits for | `leaves_out_none` | `a_bolt_after_another`, `only_a_bolt_that_waits_for_one_left_out` |
| 5. Any member answers any part, its owner shown | `waiting_list.rs` | `the_list_of_bolts` |
| 6. A yes stands for its bolts as read | `shares_of_yes`, `has_read_each_no` | `new_work_in_another_bolt`, `a_bolt_that_changed_since_its_yes_was_read`, `a_yes_that_a_send_back_overtook` |
| 7. A send back | `send_back` | `a_send_back_beside_work` |
| 8. A drop, and the end | `drop_part`, `settle` | `the_rest_dropped`, `a_drop_of_what_another_bolt_waits_for` |

Where the bolt left out is in another owner's part, the yes is taken and the bolt stays approved until the other is work. Design decision 4 and the specs say so.

## The other rules of the brief

- `a-repository-is-in-at-most-one-waiting-proposal@ba534bfb2629`: met. The rest stays in the same proposal, and a second proposal for the repository is refused meanwhile.
- `a-bolt-plans-yes-makes-all-or-nothing@f4f79c61a4a7`: met. One check and one step; `a_yes_that_the_plan_refuses` changes nothing. <!-- boom: allow bolt plan -->
- No event, schema, pin or dependency changed.
- A proposal of an older Rollway: `an_older_log_is_read` and `an_older_proposal_takes_a_yes_for_one_bolt`.
- Speed, from the message of 2d79fe8e9 and not measured here: 0.46 s for the sheet and 1.41 s for a yes, by the release build over 444 units, at a host load of 23 to 54. The bound is 5 s.

## Artifacts

The brief's artifacts are its three claims. Each opened with `boom show <name>@<version>`. The example of `rollway show` and `rollway approve --only` in the first was held against the snapshots:

- An owner is given by id, not as `yours` or `Amy's`: the part left out above.
- The heading gives `rollway`, not `boomdrivedev/rollway`, as the sheet's sections do. No rule asks for the owner's name there.
- The answer also gives the time and the units that start. The specs ask for both.

## Found beside the work

- The header of `crates/rules/src/answering.rs` cites `a-parts-answer-stands-while-its-part-is-as-the-answer-read-it` and `a-dropped-parts-work-stays-out-of-the-plan`. No version of either is accepted, and the first says that the plan changes once every part has its answer, which is no longer so. `act.rs`, `proposal.rs` and `store/tables.rs` cite the first too. The citations are older than this change, which moved them from `parts.rs`. It does not hold the change back.

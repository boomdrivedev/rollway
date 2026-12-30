# Verify

Read at `6438322b`. Outcome: the checks pass and the work holds. No demand is without a task. The change is archived in the commit that holds this report.

## The found work of the report before

- **The marks on the drive's page.** The rules' module gives them now: `since_made` in `crates/rules/src/wasm.rs`, over `since_made_json` in `crates/rules/src/json.rs`, held to seven cases in both builds. The part that stays out, the cloud's rows and the page's drawing, is named in design.md with its claim and its unit, `the-page-marks-what-joined-a-waiting-plan` of boomdrive-cloud. The unit stands in the list that design.md names, read for this report, with the same rules and the same wait. So `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45` is met.
- **A claim cited with no version.** Decision 14 and task 2.7 give it now. Each of the 28 claims that the proposal, the design and the tasks cite by version is accepted at that version.

## The checks

`sluice exec bolt/rollway-plans-itself-without-help`, run once at `6438322b`: exit 0, 13 tasks passed, 2 of them run again since sluice held no result, 11 results recorded. It runs static checks and the specs' check, and no tests.

The tests that the tasks name, run by name through sluice, all pass:

| Tests | Passed |
|---|---|
| rules `since::` | 8 |
| rules `joining::`, the property among them | 6 |
| the module in bun, `the module gives what came in since a proposal was made` | 8 |
| command `commands::propose` | 16 |
| command `commands::show` | 34 |
| command `commands::lands` | 4 |
| command `commands::start::tests::a…`, `an_agents_start_joins_the_plan_that_waits` among them | 16 |
| command `a_draft_joins_while_the_key_waits` | 1 |
| command `the_columns_give_who_made_each_change` | 1 |
| the command's test programs: `drafts::`, `answers::`, `a_proposal_read_back_refused_and_answered_with_no_security_key` | 3 |

The bolt moved to `e349bec0` after this branch took it in. The two merge with no conflict, by a trial that wrote nothing here, and the bolt's newer specs change none of the requirements that this change alters. The checks and the tests above ran without those newer commits.

## OpenSpec

- `openspec instructions apply --change new-work-joins-the-plan-that-waits --json`: every task done.
- `openspec validate new-work-joins-the-plan-that-waits --strict`: valid.
- `openspec archive new-work-joins-the-plan-that-waits --yes`: run after this report was written. The commit exists only where it applied the specs.

## Requirements and scenarios

Read against the code and the tests, each requirement of the five deltas is met, and each scenario has a test or a case of a table. The four requirements of `browser-rules`:

| Requirement | Where it is met |
|---|---|
| What came into each proposal since it was made | `since_made_json`; cases `a-draft-and-a-member-changed-it` and `an-answered-proposal` |
| Each new bolt left empty | `Since::emptied_bolts`, which the sheet calls too; case `a-new-bolt-left-empty` |
| Refused where the signer is not told | case `a-changed-proposal-that-the-signed-changes-do-not-name`, and one for each text that cannot be read |
| Each case in both builds | `each_case_reads_as_its_snapshot`, and bun over the same snapshots |

## The rules and the brief

No rule is broken. Noted, and no part of any found work:

- `a-repository-is-in-at-most-one-waiting-proposal@f536db58d647` speaks of a mark for what came since the member opened the sheet. The work marks what came since the plan was made, and design decision 10 says why.
- `an-agent-proposes-to-rollway-from-a-draft-that-names-bolts-and-units-by-name@1cbd6c359d74` lists the draft and then the plan as where a name is found. The work looks in the waiting plan between the two, which joining needs.
- A person's `rollway start` is still refused while a plan of its repository waits. The refusal stood before this change, and the design leaves it as it is.

## Artifacts

The brief names one, the written plan on `change/a-draft-joins-the-plan-that-waits` (`ab89afe5`). It opened. The work differs from it in these, and each is a decision of this change's design:

- The joining and the marks are decided in `crates/rules`, by `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`.
- An agent's `rollway start` joins too, by `a-repository-is-in-at-most-one-waiting-proposal@f536db58d647`.
- The module gives the marks to the cloud's copy, by `a-stores-materializers-write-what-a-view-reads@1ae076e20c17`.
- The mark comes from the difference that a run of agents' changes leaves, and not from the newest change. No rule asks for either way.

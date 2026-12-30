# Verify

Read at `4e24d7cf`, which holds the bolt at `e0db6be7`, its newest head. Outcome: found work, one demand that no task carried. The change is not archived.

## Found work

### A demand that no task carried: the marks on the drive's page

`a-repository-is-in-at-most-one-waiting-proposal@f536db58d647` asks that work that joins a waiting proposal be marked as added. The change builds the marks for the command line's sheet alone. Its design leaves the page out, under Non-Goals: "The drive page's drawing of the marks is boomdrive-cloud's. What decides them is in `crates/rules`, which the page's build can take."

- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`: a planned piece of work holds each part that a change leaves out, before the change lands. A list of parts out of scope with no work for one of them breaks it. No unit of the plan that this place reads (`rollway plan --done`, five units) holds this part, and the design names no unit and no person's word that leaves it out. A plan of another drive was not readable from here.
- The page's build can't take it as the change stands. `crates/rules/src/wasm.rs` gives the page and the cloud each reading by an export, such as `proposed` and `part_standings`. None gives `since::since_made`, so the part that is left out is in this repository too.
- `a-stores-materializers-write-what-a-view-reads@1ae076e20c17` binds Rollway, and the design does not name it: the cloud's materializer works the marks out once for each event, and the page does not work them out as it reads.

Until then a person who answers on the page gets no mark from the rules for what a draft brought in, and with this change drafts join.

What mends it: a task that gives the marks and the units taken out through the rules' WebAssembly module, held to its cases as the other exports are, and a named unit for the cloud's rows and the page's drawing. Or the design names the planned unit that holds all of it, or the person's word that leaves it out.

### Beside it, in the same texts

Design decision 14 and task 2.7 cite `a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged` with no version. `a-plan-and-a-brief-name-each-rule-that-their-work-must-keep@0276964a54f4` asks for it. The accepted version is `f3cef3380786`.

## The two items of the report before

- The bolt is merged in. `lands::check` reads each unit that joins or is reworded, in `rollway propose` and in an agent's start, and `a_unit_that_joins_the_plan_that_waits` holds it. The delta of `unit-starts` has the bolt's words.
- A unit taken out twice is named once, and `a_unit_taken_out_twice_is_named_once` holds it.

## The checks

`sluice exec bolt/rollway-plans-itself-without-help`, run once at `4e24d7cf`: exit 0, 9 tasks passed, 9 results recorded. It runs static checks and the specs' check, and no tests.

The tests that the tasks name, run by name through sluice, all pass:

| Tests | Passed |
|---|---|
| rules `joining::` and `since::` | 12 |
| the command library: `commands::propose`, `commands::show`, `commands::lands`, `commands::start::tests::a…`, `a_draft_joins_while_the_key_waits`, `the_columns_give_who_made_each_change` | 72 |
| the command's test programs: `drafts::`, `answers::` and `a_proposal_read_back_refused_and_answered_with_no_security_key` | 3 |

The two `grep` checks of tasks 4.1 and 4.2 give what they ask.

## OpenSpec

- `openspec instructions apply --change new-work-joins-the-plan-that-waits --json`: 17 of 17 tasks done.
- `openspec validate new-work-joins-the-plan-that-waits --strict`: valid.
- `openspec archive`: not run.
- Each modified requirement was held against the spec as it stands: the deltas drop no scenario, and change only what the change is about.

## Requirements and scenarios

Read against the code and the tests, each requirement of the four deltas is met, and each scenario has a test or a case of the drafts' table.

## The rules and the brief

- Each claim that the design, the proposal and the tasks cite by version is accepted at that version.
- The decision speaks of a mark for what came since the member opened the sheet. The work marks what came since the plan was made, and design decision 10 says why.
- `an-agent-proposes-to-rollway-from-a-draft-that-names-bolts-and-units-by-name@1cbd6c359d74` lists the draft and then the plan as where a name is found. The work looks in the waiting plan between the two, which joining needs.
- A person's `rollway start` is refused while a plan of its repository waits. The decision says that a member's own act waits for no proposal. The refusal stood before this change, `unit-starts` states it, and the design leaves it as it is. It is noted, and is no part of the found work.

## Artifacts

The brief names one, the written plan on `change/a-draft-joins-the-plan-that-waits` (`ab89afe5`). It opened. The work differs from it in these, and each is a decision of this change's design:

- The joining and the marks are decided in `crates/rules`, by `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`.
- An agent's `rollway start` joins too, by `a-repository-is-in-at-most-one-waiting-proposal@f536db58d647`.
- The mark comes from the difference that a run of agents' changes leaves, and not from the newest change. No rule asks for either way.
- The marks are lines of their own under a unit's title, and not words beside it. No rule asks for either way.
- The JSON field is `since_made`, and not `since`. No rule asks for either name.

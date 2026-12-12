# Verify: a-planning-run-proposes-from-the-claims-that-do-not-hold

Verified on `change/a-planning-run-proposes-from-the-claims-that-do-not-hold` at `07e153c`, 2026-12-11. The work holds. The change is ready to archive.

## The whole checks

The whole checks ran once, through sluice, as CLAUDE.md names them: `sluice exec main -- moon run :#check-fast`. Every task tagged `check-static` is also tagged `check-fast`, so this one run covers the gate's layer and the tests. It also covers `rollway:schema-generated`, `plugin:test` and `root:changes`, which the tasks' workflow follow-up names. All 16 tasks passed, exit 0.

| Task | Outcome |
|---|---|
| `root:format` (treefmt) | pass: 255 files, 0 changed |
| `root:specs` | pass: 7 specs valid under `--strict` |
| `root:changes` | pass: 1 open change, valid under `--strict`, archives to specs that validate |
| `rules:format` (rustfmt, Biome) | pass: Biome checked 115 files, no fixes |
| `rules:lint` (clippy for the machine and for wasm32, Biome lint) | pass |
| `rules:typecheck` (the machine and wasm32) | pass |
| `rules:test` | pass: unit tests 3, `cases` 1, `properties` 8, and bun 117 tests, 0 failures |
| `rollway:format` (rustfmt, Biome) | pass: Biome checked 63 files, no fixes |
| `rollway:lint`, `rollway:typecheck` | pass |
| `rollway:schema-generated` | pass: `src/events` is what weir writes from the schema |
| `rollway:test` | pass: unit tests 64, `answers` 1 (18 cases), `binary` 2, `briefs` 1 (17 cases), `drafts` 1, `properties` 3, `settings` 1, 0 failures |
| `plugin:format`, `plugin:lint`, `plugin:typecheck` | pass |
| `plugin:test` | pass: `kind` 6, 0 failures |

moon logged 32 warnings from sluice's sandbox. It could not write the shared cache (15) or the outputs archive (16), and it had no network to install dependencies (1). These warnings are about caching. No task failed because of them.

## OpenSpec

- `openspec instructions apply --change a-planning-run-proposes-from-the-claims-that-do-not-hold --json`: `state: all_done`. All 13 tasks are done: 1.1 to 1.3, 2.1, 2.2, 3.1 to 3.3, 4.1, 4.2, 5.1, 5.2 and 6.1.
- `openspec validate a-planning-run-proposes-from-the-claims-that-do-not-hold --strict`: `Change 'a-planning-run-proposes-from-the-claims-that-do-not-hold' is valid`.

## Requirements and scenarios

A named test proves each scenario, and each test ran in the checks above. Each test was read against its scenario's THEN clause.

### planning-kind

`plugins/boomdrive/tests/kind.rs` reads `plugins/boomdrive/kinds/plan@1/` through `weir-kinds`'s `read_package_dir` as `rollway/plan@1`.

| Scenario | Proof | Holds |
|---|---|---|
| The package read as flume reads it | `the_package_read_as_flume_reads_it` | yes: one statechart kind `plan`, version 1, `lands` false. Its states are walk, answer, propose, settle and done, and each prompt is a file inside the package |
| The walk stage's command | `the_walk_stages_command` | yes: `command`, `["rollway", "planning", "walk", "{{params}}"]`, its one transition `passed` to `answer`, and none that reads `failed` |
| The answer stage's form | `the_answer_stages_form` | yes: `stage`, one agent on `haiku`, `prompts/answer.md`, `committed:.rollway-planning/answers.json`, `passed` to `propose` |
| The propose stage's command | `the_propose_stages_command` | yes: `command`, `["rollway", "planning", "propose", "{{params}}"]`, `max_send_backs` 1, `passed` to `done`, `failed` to `settle` |
| The settle stage's form | `the_settle_stages_form` | yes: `stage`, one agent on `opus`, `prompts/settle.md`, `committed:.rollway-planning/settled.json`, `passed` to `propose` |
| The final state | `the_final_state` | yes: `done` is final with no transition, and the kind does not land |

Each prompt asks its agent to commit its one file alone. Each prompt also says that stopping short with `flume needs` is the agent's one way to ask. `settle.md` stops short on a clash that is no answer's (a refusal by the store at its head), and on a failure that is not this run's.

### planning-runs

| Scenario | Proof | Holds |
|---|---|---|
| Each kind of refusal of a brief | `tests/briefs.rs`, 17 cases | yes: a brief that reads, a brief of intents alone, and a refusal for each kind that decision 3 names. These are not JSON, a field it does not hold, no drive, no kind, no repository and no intent, a repository named twice, and a drive, place, claim, intent, state, reason, kind, repository or link of another form |
| A brief that names no drive | `commands::planning::tests::a_brief_that_names_no_drive` | yes: exit 1, its words name `` `drive` ``, no store is made (`made` stays 0), no new commit, and no `.rollway-planning/` |
| Claims of done, slipped and intentless work | `planning::walk::tests::claims_of_done_slipped_and_intentless_work` | yes: the slipped, intentless and done-and-in-progress claims are asked, numbered 1 to 3. The done claim is unplanned "its intents are all done or canceled" |
| A claim that a queued unit names | `planning::walk::tests::a_claim_that_a_queued_unit_names` | yes: no question. A waiting proposal's added unit asks none either |
| A claim with no unit | `planning::walk::tests::a_claim_with_no_unit` | yes: one `place` question with the claim, its words, the bolt's name and goal, the unit's line (name, bolt, kind, claims) and the brief's kinds |
| A queued unit and a started unit on an older version | `planning::walk::tests::a_queued_unit_and_a_started_unit_on_an_older_version` | yes: one `version` question of the queued unit, the unit whole and the version that it names. The started unit is in `in_flight` |
| The questions committed | `commands::planning::tests::the_questions_committed` | yes: exit 0, it answers "asked 1 question", one new commit holding `.rollway-planning/questions.json` alone, and a clean tree |
| Two intents, one with an elaboration waiting | `planning::walk::tests::two_intents_one_with_an_elaboration_waiting` | yes: one next elaboration, of the first intent, with its kind `research`. The second intent's elaboration waits at an older version, matched by name |
| A settled answer in place of a clashing one | `answers` case `a-settled-answer-in-place-of-a-clashing-one` | yes: one `v1.ProposalMade` with the unit `sign-each-act` once, in `a-member-signs`, naming both claims |
| Each kind of clash | `tests/answers.rs`, 13 clash cases | yes: `unreadable` (a file that is not JSON, an answer of another form), `unanswered` (no answers file, a question with no answer), `answered-twice`, `unit-differs`, `bolt-differs`, `kind-unknown`, `name-unknown` (a bolt or a wait that names nothing), `other-repository` (a bolt, a wait) and `refused` |
| A clash committed | `commands::planning::tests::a_clash_committed` | yes: exit 3, one new commit of `.rollway-planning/clashes.json` alone, `bolt-differs` on questions 1 and 2 naming `acts-are-kept`, and the store's log is empty as before |
| Two repositories, one claim each | `answers` case `two-repositories-one-claim-each` | yes: one `v1.ProposalMade` covering both repositories, with a new bolt in each. Each unit names its claim at the brief's version, with both repositories' reasons and the brief's place |
| Each answer about a queued unit | `answers` case `each-answer-about-a-queued-unit` | yes: the kept unit is absent. The amended unit is `change` with its new words and the claim's new version. The split unit is `drop`, with its two parts `add` in its bolt. The cancelled unit is `drop` |
| New work joins a waiting proposal | `answers` case `new-work-joins-a-waiting-proposal` | yes: two `v1.ProposalChanged` on the waiting proposal: number 2 `new-bolt`, then number 3 `add` in it. Each names the brief's place, and `signature` is null |
| An elaboration proposed | `answers` case `an-elaboration-proposed` | yes: one `v1.ElaborationProposed` naming the intent at the brief's version, the kind `research` and the brief's place |
| A run that proposes | `commands::planning::tests::a_run_that_proposes` | yes: exit 0, one new commit of `.rollway-planning/proposed.json` alone, naming the proposal that the store holds, waiting, and its next elaboration |
| A run end to end | `tests/binary.rs` `a_planning_run_end_to_end` | yes: the built binary's walk and propose each exit 0. The last three commits are questions, answers and proposed, in that order, and `rollway --json proposals` lists one proposal, waiting |

`commands::planning::tests::a_second_act_that_the_store_refuses` covers the store's refusal at its head (task 4.2). Two acts come between the run's read and its write: the waiting proposal is sent back, and another proposal of that repository is made. The store takes the run's first act and refuses its second under `proposal-not-waiting`. The run commits that clash, names the proposal that it wrote, and exits 3.

### next-elaborations

| Scenario | Proof | Holds |
|---|---|---|
| An elaboration proposed beside a waiting proposal | rules case `an-elaboration-proposed-beside-a-waiting-proposal`, in both builds | yes: taken, the elaboration waits, and the plan and the proposals are as they stood |
| A second elaboration of a waiting intent | rules case `a-second-elaboration-of-a-waiting-intent` | yes: `members-sign-every-act@0a1b2c3d4e5f` refused under `intent-waits` while `@5e6f7a8b9c0d` waits |
| An id that names an elaboration | rules case `an-elaboration-under-the-id-of-an-elaboration` | yes: refused under `elaboration-exists` |
| An elaboration answered twice | rules case `an-elaboration-answered-twice` | yes: the yes taken, the drop refused under `elaboration-not-waiting` |
| A new elaboration after a send back | rules case `a-new-elaboration-after-a-send-back` | yes: both taken, the new one waits |
| Any sequence of taken acts | rules `properties` `the_next_elaborations_keep_their_shape`, over `generate::sequences()` with elaborations' acts | yes: after each taken act, no intent has two waiting, and no answered elaboration changes. An elaboration's act leaves the plan and the proposals as they stood, and no other act changes an elaboration |
| Read back as written | `store::tables::tests::an_elaboration_read_back_as_written` | yes: one row, `approved`, with its intent, kind, place, `at`, notes, signature and `answered`. The plan's and the proposals' rows are unchanged, and nothing is passed over |
| Two hosts propose for one intent | `store::tables::tests::two_hosts_propose_for_one_intent` | yes: the second is committed under another client id. The table holds the first, waiting. `passed_over` holds event 2 under `intent-waits`, naming the first |

The cases `an-answer-to-no-elaboration` (`elaboration-unknown`), `an-elaboration-approved` and `an-elaboration-sent-back` cover the remaining rule and the taken answers. The rules' `Elaboration` holds its id, intent, kind and state. The store's row adds its place, as decisions 8 and 9 divide them. `tests/properties.rs` of `rollway` holds the tables equal to the rules' next elaborations over every generated sequence (task 2.2).

### drive-store

| Scenario | Proof | Holds |
|---|---|---|
| A schema changed and its Rust not | `rollway:schema-generated` | yes: the check compares `src/events` with weir's output from `schema/v1/` and passes. The scenario itself is carried over unchanged |
| Each example reads as Rollway's rules read it | `tests::each_example_reads_as_the_rules_read_it` | yes: every example of the 13 events reads as an act. Those of `v1.ElaborationProposed` and `v1.ElaborationAnswered` read as `ProposeElaboration` and `AnswerElaboration` |

The removed requirement "An intent's next elaboration stays in the store's log" no longer holds in the code. The materializers judge both events, and fill `next_elaborations`.

### browser-rules

| Scenario | Proof | Holds |
|---|---|---|
| An event of no act | bun `the module throws an Error for an event of no act`, and case `an-event-of-no-act` | yes: `v1.UnitRenamed` throws an `Error` saying that it is no act on the plan or a proposal |
| An elaboration's event | bun `the module takes an elaboration's event, and gives the elaboration waiting` | yes: `v1.ElaborationProposed` is taken, and the standing it gives holds the elaboration waiting |

## Outside the change

Boom holds the three claims that the design proposed. They wait for the person's accept: the decisions `a-planning-run-takes-booms-part-of-its-brief-from-its-launch` (version `e351e82b0532`) and `a-planning-runs-code-writes-each-act-and-a-clash-reaches-the-larger-model` (`c7cea822a5cc`), and the invariant `an-intent-has-at-most-one-next-elaboration-waiting` (`b1b31e18d71c`). The tasks name work for other changes:

- composing a brief: Boom's list of the claims that do not hold, Boom's intents, and a launcher
- flume giving a command stage its place's id
- the flake or set that carries the plugin to each host

None of these hold back this archive.

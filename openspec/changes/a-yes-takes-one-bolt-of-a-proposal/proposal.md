# Proposal

## Why

All open work of a repository stands in its one waiting proposal, and one of them has 444 units. Today a yes starts all of it, so a person keeps work out of the plan to keep it from starting, and it is lost.

## What Changes

- `rollway approve --only <bolt's name>`, given once or several times, makes those bolts work at once. The other bolts of the proposal stay and wait, unchanged. A yes with no `--only` is for the whole part, as today.
- `rollway show` counts the bolts that wait in each repository, and gives each by its name with its units, the bolts that it waits for and whose it is. An unknown name is refused with the names that wait.
- A yes is refused where it leaves out a bolt that one of its units waits for, and names that bolt. It is refused where a later change touched one of its own bolts. New work in another bolt refuses nothing.
- **BREAKING** A bolt becomes work once each part that it is in has a yes for it. Before, no bolt of a proposal of several owners became work until every part had its answer.
- A send back takes away each yes that has made no work yet, and leaves what is work. A drop takes the part's units out of the proposal at once.
- The proposal ends once nothing of it waits.
- A proposal that today's Rollway made is read, and is approved bolt by bolt.
- The signed answer keeps its form. Its `units` say which bolts it is for, and its `changes` what its member had read. No published schema changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `proposal-rules`: what a yes is for, when a bolt becomes work, what refuses a yes, what a send back and a drop leave, and when a proposal ends.
- `member-answers`: `--only`, its refusals, what the member reads before the key signs, and what the answer says.
- `proposal-commands`: the list of bolts that wait, in the sheet and its JSON, and what a sheet says of a proposal of which some is work.
- `plan-rules`: the order of work that several yeses of one proposal made.
- `drive-store`: what the tables hold of a proposal of which some is work.
- `browser-rules`: what the module gives of such a proposal.
- `unit-runs`: the intents and the notes in the brief of a unit whose proposal still waits.
- `planning-briefs`: a unit that a yes for its bolt dropped from the plan.

## Rules that the work keeps

- `a-proposal-takes-a-yes-for-each-owners-part@0870518a8970`: its eight points, each by a requirement of `proposal-rules` and its scenarios. `design.md` has the table.
- `a-repository-is-in-at-most-one-waiting-proposal@ba534bfb2629`: what still waits stays in the same proposal, and new work joins it. A yes applies every change that it is for, or none.
- `a-bolt-plans-yes-makes-all-or-nothing@f4f79c61a4a7`: the bolts of a yes become work in one act of the judge, or none does. None is made whose unit would wait for one that is neither made with it nor in the plan. A drop that leaves such a wait is refused. <!-- boom: allow bolt plan -->
- `a-proposal-covers-one-or-more-repositories-and-each-bolt-belongs-to-one@f90a005137c9`: a name that bolts of two repositories have is given with its repository.
- `no-rule-gives-one-owners-work-to-another-by-the-order-of-its-intents@d9420916885f`: where a named bolt is in several parts, the command asks for `--part`, and picks none.
- `a-released-schema-version-only-grows@0255d45b5e20`: no event and no schema changes.
- `a-signed-act-links-only-what-is-fixed-when-it-is-signed@79d6c4af8c36`: the answer names the proposal and the part by their hashes as the change that it read left them.
- `what-a-member-signed-is-handed-on-whole@f326c3935538`: one signed answer is for one part. Bolts of two parts take two signed answers, and no tool splits one.
- `the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it@b9d4bdbf4131` and `rollways-rules-judge-each-act-against-the-plan-as-it-stands@482e68584145`: one function of `rollway-rules` decides what becomes work, and the sheet reads what a yes does from it.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: the command line asks the rules which bolts wait and which a name gives.
- `no-event-stops-a-stores-tables@f83c9deecc3f`: an answer that the rules refuse is passed over and named.
- `every-copy-of-a-stores-tables-names-the-build-that-filled-them@ccab99c92dd4`: the tables gain columns, and each copy is built again from its events by the new build, as today.
- `a-tool-holds-no-store-or-connection-while-it-waits-on-a-person@3af6b5408f44`: the store is shut while a key waits, also between two touches.
- `each-wait-names-whom-or-what-it-waits-on@0976537a1238`: each bolt that waits says for which bolt and for whose yes.
- `a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources@424ace2dfd18`: the sheet keeps its section for each repository.
- `a-wait-or-a-failure-shows-where-the-person-acted@7b25f335a677`: each refusal says what to do next.
- `a-speed-figure-measures-the-shipped-build-on-a-working-drive@b200cc13babd` and `code-behaves-correctly-under-load@7802bfe8bd6c`: the figure is taken with the release build over 444 units, and the test in the gate counts work and no time.
- `a-rule-over-every-input-is-one-property-test@e907c4f925b9`, `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`, `logic-is-tested-as-units-and-few-tests-run-the-binary@9ba7a748b86b` and `a-test-reads-no-file-of-its-hosts-home@ca9854ac7889`: the form of the tests, as `tasks.md` names them.

## What this leaves out

| Part | What stands meanwhile | Who holds it |
|---|---|---|
| The words `yours` and `Amy's` of the decision's example. A screen gives a member by name and alias (`a-member-is-named-by-id-in-records-and-by-alias-to-people@c078bd263153`) | The list gives an owner by the member's id, as every line of the sheet does today. Neither the store nor the ledger that Rollway reads holds a name | No unit of the drive `local` holds it on 2027-01-02. The planner names one before this change lands (`a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`) |
| The page of Boomdrive Cloud, on which a member picks bolts | The page answers a whole part, which the rules take as today | `boomdrive-cloud`, which the same decision binds |

## Impact

- `crates/rules`: `proposal.rs`, `proposing.rs`, `parts.rs`, `signed.rs`, `milestones.rs`, `tries.rs`, and the readers of a proposal: `written.rs`, `brief.rs`, `order.rs`, `since.rs`, `joining.rs`, `json.rs`.
- `crates/rollway-command`: `command.rs`, `commands/answer.rs`, `commands/show.rs`, `commands/starts.rs`, `commands/taken.rs`, `sheet.rs`, and the store's tables.
- `README.md` and the skill `using-rollway`.
- The standing's JSON text gains fields that are left out where they hold nothing. No event, schema, dependency or pin changes.

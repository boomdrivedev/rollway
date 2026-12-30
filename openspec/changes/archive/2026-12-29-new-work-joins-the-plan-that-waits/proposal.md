# Proposal

## Why

A repository is in at most one plan that waits for a member, and `rollway propose` refuses a draft for a repository that is in one. So more work, or a better plan, waits until the person has answered the plan that waits, and costs them a second touch. The accepted rule `a-repository-is-in-at-most-one-waiting-proposal@f536db58d647` says that new work joins the plan that waits, marked as added, and that the member's changes stay. The rules and a planning run do so already; a draft does not, and no sheet marks what came in.

## What Changes

- `rollway propose` adds a draft's bolts and units to the plan that waits for their repository, each as a change of its own. A repository that no waiting plan covers gets a new plan, as today.
- `rollway start` in an agent's session, which only proposes, joins the plan that waits in the same way. A person's start does not change.
- A draft rewords a unit that the same proposer put in and that no member changed, by giving it again under its name, and takes one out with the new field `take_out`.
- What a member changed stays as they left it, and the answer to the draft says so.
- The sheet marks what came in since the plan was made: added, changed or taken out. A planning run's work gets the same marks.
- A draft that would take out the last unit of a waiting plan is refused before anything is written, with words that say what can be done.
- The rules' WebAssembly module gives the same marks, so the cloud's copy of the store can keep them as rows for the drive's page.
- A yes to a plan that a draft joined meanwhile is refused, as today, and a test now holds it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `proposal-commands`: a draft joins the plan that waits, rewords or takes out its own units, and the sheet marks what came in since.
- `plan-commands`: the example of a refusal by the rules is another one, since a draft for a waiting repository is no longer refused.
- `member-answers`: a yes that is signed while a draft joins is refused and changes nothing.
- `unit-starts`: a start in an agent's session joins the plan that waits.
- `browser-rules`: the module gives what came into each waiting proposal since it was made.

## Impact

- **Code:** `crates/rules` gains what decides a joining and what the marks are; `crates/rollway-command` reads the draft, writes the events, answers and draws the marks.
- **Interfaces:** a draft may hold `take_out`. The JSON of `rollway propose` gains `proposals` and `left`, and a sheet's JSON gains `since_made` on each unit and `taken_out`. No field goes away. The module gains the export `since_made`, and no other export changes.
- **Store:** no event, no table and no schema version changes.
- **Another repository:** the drive's page shows the marks once boomdrive-cloud keeps them as rows and draws them. That is a unit of its own, which design.md names under "The part that this change leaves out".
- **Texts:** `README.md` and the skill of `plugins/claude-code`.

## Rules that the work keeps

- `a-repository-is-in-at-most-one-waiting-proposal@f536db58d647`: new work joins as changes of their own, marked, and a member's changes stay.
- `an-agent-proposes-to-rollway-from-a-draft-that-names-bolts-and-units-by-name@1cbd6c359d74`: a draft names what it joins, rewords and takes out by name, and one that does not resolve writes nothing.
- `a-proposal-covers-one-or-more-repositories-and-each-bolt-belongs-to-one@f90a005137c9`: a draft is split by repository, and no bolt or wait crosses the split.
- `a-proposal-takes-a-yes-for-each-owners-part@3be53ae37375`: what a draft adds is in the part of no owner, and each other unit keeps its part.
- `rollways-rules-judge-each-act-against-the-plan-as-it-stands@482e68584145`: the rules judge each change, and the write judges all of them again.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: what decides is in `crates/rules`.

- `a-stores-materializers-write-what-a-view-reads@1ae076e20c17`: the module's export is made for a materializer, which calls it once for each event, and nothing calls it as a page reads.
- `a-change-that-leaves-a-part-of-a-design-out-plans-that-part@202a00f68a45`: the design names the one part left out, its claim and its unit.

The design names the others, with what each asks.

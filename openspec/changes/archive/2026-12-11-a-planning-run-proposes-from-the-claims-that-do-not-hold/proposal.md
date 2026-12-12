# Proposal

## Why

Rollway keeps a drive's plan, and an agent can propose to it with `rollway propose`, but nothing yet turns the claims that do not hold in a repository into a proposal. Planning plans from the claims that do not hold in each repository that is due (`planning-plans-each-repository-from-what-does-not-hold-there@5925a027fe52`). A planning run is one flume kind whose stages climb the ladder, code, a small model, and a larger model for the answers that clash, and it ends with one proposal that Rollway checks and keeps (`a-planning-run-is-one-kind-whose-stages-climb-the-ladder@af07e2abcd40`). Rollway also proposes an intent's next elaboration and holds it for a member's yes (`rollway-holds-an-intents-next-elaboration-for-a-members-yes@317348813fab`), but its store keeps `v1.ElaborationProposed` in its log alone, with no table and no rule. The narrative `rollway-the-familys-planning-tool@3a151fcc3bf6` holds all three.

## What Changes

- Rollway's Boomdrive plugin, `plugins/boomdrive/`, holds the kind `rollway/plan@1`: a statechart kind that does not land, with the command stage `walk`, the stage `answer` of one agent on a small model, the command stage `propose`, and the stage `settle` of one agent on a larger model, which only a clash reaches. Each agent stage names its model, and the drive's settings for the kind set it.
- A planning run reads the drive only through its brief: the launch's parameters give Boom's part, each due repository with why it is due and the claims that do not hold there, each with its intents and their states, the intents whose next elaboration is due, and the kinds that a plan can name. `rollway planning walk` reads Rollway's part from the drive's store.
- `rollway planning walk <brief>` walks the brief and the plan to the things touched, steered by each claim's intents, and writes one short question for each: a claim that no unit makes hold, and a queued unit that names another version of a claim of the list. It commits the questions in the place.
- `rollway planning propose <brief>` reads the small model's answers and any that the larger model settled, finds the answers that clash or cross repositories and the acts that Rollway's rules refuse, and, where none remains, writes one proposal for the repositories that no proposal waits on, the new work for a repository that waits joined to its waiting proposal, and an intent's next elaboration for each due intent. Otherwise it commits the clashes and exits 3, so the run reaches `settle`.
- An intent's next elaboration is a planning object of Rollway's rules: `v1.ElaborationProposed` and `v1.ElaborationAnswered` are acts, an intent has at most one next elaboration waiting, and an answer ends only one that waits. The store keeps each in the table `next_elaborations`, and passes over one that the rules refuse.

## Capabilities

### New Capabilities

- `planning-kind`: the kind `rollway/plan@1` in Rollway's Boomdrive plugin: its package, its stages and their models, and the transitions that climb the ladder.
- `planning-runs`: a planning run's brief, the walk from the brief and the plan to the questions, the answers and their checks, and what the run writes into Rollway's store.
- `next-elaborations`: an intent's next elaboration as Rollway's planning object: the rules that judge its proposal and its answer, and the table that holds it.

### Modified Capabilities

- `drive-store`: the examples of `v1.ElaborationProposed` and `v1.ElaborationAnswered` read as acts, and the store keeps an intent's next elaboration in its table, judged in the store's order, in place of its log alone.
- `browser-rules`: an elaboration's event is an act, so the module's refusal of an event that is no act names another event.

## Impact

- `plugins/boomdrive/`: a new crate, `rollway-boomdrive`, and a moon project of its own, holding the package `kinds/plan@1/` with its `kind.toml` and its two prompts, and a test that reads the package through weir's `weir-kinds`, taken at the revision of weir that the workspace names.
- `crates/rules/`: the acts, the standing, the rules and the table of cases for an intent's next elaboration, in both builds.
- `crates/rollway/src/store/`: the table `next_elaborations`, and the materializers of the two events that judge them.
- `crates/rollway/src/planning/` and `src/commands/planning.rs`: the brief, the questions, the answers, the clashes and the acts that a run writes, and the commands `rollway planning walk` and `rollway planning propose`, which commit their file in the place's tree with git.
- No change to `schema/`: version 1's events hold all that a run writes.
- Out of scope: Boom's list of the claims that do not hold in each repository and Boom's intents, which no tool composes into a brief yet; the launcher that composes a brief and launches a run when a repository is due; a member's answer to an elaboration on the command line; an amendment to a started unit, which version 1 holds no event for; and the flake or set that carries the plugin to each host.

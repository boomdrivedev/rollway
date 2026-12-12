# Design

## Context

See proposal.md, "Why". The code at the branch's base, and what the family does today:

- `crates/rollway` proposes from a draft (`src/draft.rs`, `src/commands/propose.rs`), reads the plan and the proposals, and answers a proposal with a member's signed key. `store::DriveStore::write(&Event)` judges an event's act at the head of the host's copy and commits it, or gives the `Refusal`. `read()` gives the `Standing`. The materializers judge each event in the store's order and pass over one that the rules refuse. `v1.ElaborationProposed` and `v1.ElaborationAnswered` are materialized as nothing (`src/store/materialize.rs`).
- `rollway-rules` reads eleven events as acts (`crates/rules/src/act.rs`). `Act::from_event` refuses every other name as no act, the two elaboration events among them. `Standing` is the plan and its proposals, and its JSON is what the module takes and gives.
- Version 1 of Rollway's schema holds all that a run writes. `v1.ProposalMade` names its `place`, its `point`, its `reasons` (`not-holding`, `asked`, `signal`, `proposal-back` and `unit-back`, each with a link), and units that it adds, changes, moves or drops, each with its claims by version. `v1.ProposalChanged` carries one change, `new-bolt` and `add` among them, with its `place` and a `signature` that is null for an agent. `v1.ElaborationProposed` names the elaboration, the intent by version, the kind with no version, and the place.
- headwater's Boomdrive plugin holds the kind `headwater/bump@1` as a package, `plugins/boomdrive/kinds/bump@1/`, which flume reads from the source `headwater`. Its first stage is a command, `headwater bump {{params}}`. A pass lands the place, and a failure, which the bump gives where a step needs a hand, takes the place to an agent stage that starts with the failure's words. A test reads the package through `weir-kinds`.
- flume's command stage fills `{{params}}` with the path of the place's `params` file, which holds the launch's parameters whole, and runs no word of them. A command's run delivers once it exits 0 and the place's branch holds a commit made since it started. An agent stage's `agents` entries give each agent's settings, `model` and `mode` among them, and a launch, or the host's settings for a kind, set them for a stage (`--agent <stage>.model=<model>`). A deliverable `committed:<path>` is a file of the tree that the stage commits.
- Boom lists no claims that do not hold in a repository yet, and keeps no intent yet. No tool composes a planning run's brief.

## Goals / Non-Goals

**Goals:**

- A launch of `rollway/plan@1` with a brief ends with one proposal in Rollway's store for the due repositories that no proposal waits on, the new work for one that waits joined to its proposal, and a next elaboration for each due intent, each judged by Rollway's rules.
- Code decides all that code can. A model is asked one short question for each thing touched, and the larger model only what clashes.
- An intent's next elaboration is a planning object with its own rules, state machine and table, in both builds of the rules.

**Non-Goals:**

- Composing the brief: Boom's list of the claims that do not hold, Boom's intents, and the launcher that launches a run when a repository is due. The brief is the run's one input, so a launcher of any tool composes it later.
- An amendment to a started unit, which `a-changed-claim-reaches-work-in-flight-as-an-amendment@c86ebdebdab2` keeps with the unit as a record that version 1 holds no event for. The walk lists such a unit in flight.
- A change to a queued unit of a repository that a proposal waits on. Version 1's changes add new work and touch no unit's words, so the run asks nothing of such a unit until the member answers.
- A member's answer to an elaboration on the command line. The rules judge it, so the page's answer, or a later command, is checked as the store checks it.
- The flake and the set that carry the plugin to each host. Rollway has no flake yet (`plugins-come-from-the-tools-flake@78305fd0bae0`).

## Decisions

### 1. The kind is a package of Rollway's Boomdrive plugin

The plugin is `plugins/boomdrive/`, as headwater's is. It holds the package `kinds/plan@1/`: `kind.toml` and the prompts `prompts/answer.md` and `prompts/settle.md`. flume reads it from the plugin's kinds folder as `rollway/plan@1`. The plugin is a crate of its own, `rollway-boomdrive`, whose library gives the path of its kinds folder, and whose test reads the package through `weir-kinds`, taken from weir at the revision that the workspace names. It is a moon project, `plugin`, with a task for each check (`each-part-is-a-moon-project@561ca40fb85c`, `one-task-per-check@1c550fb50c1d`). taplo, which treefmt runs on each `*.toml`, lays out `kind.toml`, and the prompts are Markdown, which treefmt leaves to their writers.

```mermaid
stateDiagram-v2
  [*] --> walk
  walk --> answer: passed
  answer --> propose: passed
  propose --> done: passed
  propose --> settle: failed (a clash), once
  settle --> propose: passed
  done --> [*]
```

| State | Machine | What it runs | Its end |
|---|---|---|---|
| `walk` | command | `rollway planning walk {{params}}` | commits `.rollway-planning/questions.json` |
| `answer` | stage, one agent, `model = "haiku"`, `mode = "full"` | `prompts/answer.md` | `committed:.rollway-planning/answers.json` |
| `propose` | command, `max_send_backs = 1` | `rollway planning propose {{params}}` | commits `proposed.json`, exit 0; or `clashes.json`, exit 3 |
| `settle` | stage, one agent, `model = "opus"`, `mode = "full"` | `prompts/settle.md` | `committed:.rollway-planning/settled.json` |
| `done` | final | | |

The kind does not land: its branch holds the run's files and merges nowhere. The place lies in the repository that the launch names, and the run reads none of that repository's files. Each agent stage names its model, and the drive's settings for the kind set another (`a-planning-run-is-one-kind-whose-stages-climb-the-ladder@af07e2abcd40`). Each agent runs in `full`, as flume's own kinds give their agents, with stopping short its one way to ask. No session can make, change or start a bolt or a unit: a proposal makes none, and only a member's key signs the yes that does.

Not taken:
- A kind for each step. The decision takes one kind.
- A model stage that writes to Rollway's store. Code writes every act, so the rules judge what the models answered before any of it is written.

### 2. A clash reaches the larger model as a failed command

A command stage ends `passed` or `failed`, and no guard reads a file. `propose` exits 3 where the answers clash, and the kind takes that failure to `settle`, whose agent starts with the failure's words, as headwater's bump reaches `carry`. `max_send_backs = 1` bounds it: after `settle`, a second clash leaves the place waiting on its caller. Any other failure of `propose`, a brief that does not read or a git that fails, reaches `settle` too, and its prompt stops short where `clashes.json` is not this run's.

`walk` passes on any brief that reads, with no question or with many. Where it asks none, `answer` writes an empty list. A run starts only where something is due, so an empty walk is rare, and one short session costs less than a second path through the chart. A brief that does not read fails `walk`, which no transition takes, so the place waits on its caller.

This change proposes decisions 1, 2 and 7 to Boom as `a-planning-runs-code-writes-each-act-and-a-clash-reaches-the-larger-model`.

Not taken:
- An agent stage that decides whether to call the larger model. It pays a model for what code knows.
- Always running `settle`. The larger model takes only what clashes.

### 3. The brief

The launch's parameters are the brief, JSON. It gives Boom's part, which a launcher composes, and names the drive and the run's place. `rollway planning walk` reads Rollway's part, the plan and the waiting proposals and next elaborations, from the drive's store, so the run reads the drive only through the brief and Rollway's own store (`a-planning-launch-reads-the-drive-only-through-its-brief@c52013dd288c`).

```json
{
  "drive": "local",
  "place": "0af7651916cd43dd8448eb211c80319c",
  "kinds": ["change", "chore"],
  "repositories": [
    {
      "repository": "boomdrivedev/rollway",
      "reasons": [
        { "why": "not-holding", "link": "members-sign-every-act@0c1d2e3f4a5b" }
      ],
      "claims": [
        {
          "claim": "members-sign-every-act@0c1d2e3f4a5b",
          "statement": "Each act of a member is signed by their key.",
          "held": false,
          "intents": [
            { "intent": "a-drive-trusts-its-acts@5e6f7a8b9c0d", "state": "in-progress" }
          ]
        }
      ]
    }
  ],
  "intents": [
    { "intent": "a-drive-trusts-its-acts@5e6f7a8b9c0d", "state": "in-progress", "kind": "research" }
  ]
}
```

- `drive` is a drive's id. A planning command takes its drive from the brief alone, since a command's words hold only `{{params}}`.
- `place` is the run's place, 32 lowercase hexadecimal digits, or null. The proposal, its joined changes and each next elaboration name it.
- `kinds` are the kinds that a unit may name, one or more.
- Each repository, one or more, gives its reasons, in the schema's form, and its claims that do not hold there, each by version with its statement, whether it held there before, and its intents by version with their states: `proposed`, `in-progress`, `done` or `canceled`.
- `intents` are the intents whose next elaboration is due, each with its state and the kind that runs it. The launcher picks the kind: a member's pick, else a finding's, else curation's, else the drive's default.

A brief that is not JSON, holds a field that it does not hold, lacks one that it needs, names a drive, a place, a claim, an intent, a state, a reason or a kind of the wrong form, names one repository twice, or gives no repository and no intent, is refused with words, as a draft is (`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`). This change proposes the brief to Boom as `a-planning-run-takes-booms-part-of-its-brief-from-its-launch`.

Not taken:
- Rollway asks Boom for its list. Boom keeps none yet, and the run would then read the drive through more than its brief.
- The brief gives the plan too. Rollway's store is the plan, and the copy that the walk reads is the one that the proposal is judged against.

### 4. The walk

`planning::walk` is a function of the brief and the standing. For each due repository:

1. **Steer.** A claim is planned where it held before, names no intent, or has an intent in progress. Each other claim is listed unplanned, with why (`an-intents-state-steers-what-planning-plans@c48eb3f0f9f7`).
2. **Covered.** A planned claim is covered where a queued or started unit of the repository names it at the brief's version, or a waiting proposal's unit that adds or changes one does. A covered claim asks nothing.
3. **Another version.** A queued unit that names a planned claim at another version, in a repository that no proposal waits on, asks `keep, amend, split or cancel` (`a-changed-claim-reaches-work-in-flight-as-an-amendment@c86ebdebdab2`). A started unit that does so is listed in flight. A claim with such a unit asks nothing else.
4. **No unit.** Each other planned claim asks which unit makes it hold, and in which bolt.

Each question gives what one small model needs and no more: the claim by version and its statement; the repository's open bolts, each as its name and goal; their queued and started units, each as one line of name, bolt, kind and claims; the brief's kinds; and, for a unit on another version, the unit whole and the version that it names. A longer design is a pointer, the claim by version, which the model reads with `boom show` only where it must (`code-finds-a-cheap-model-answers-and-a-larger-model-takes-what-clashes@5d533f3d78c1`). The questions are numbered from 1 in the order of the brief's repositories and claims, so a run over one brief and one standing asks the same questions.

Next elaborations: each intent of the brief's `intents` that is in progress, and whose name no waiting next elaboration of the store names at any version, gives one, with its kind (`rollway-holds-an-intents-next-elaboration-for-a-members-yes@317348813fab`, `an-intent-has-versions-and-work-keeps-the-version-it-started-with@e9843020fe97`).

```json
{
  "drive": "local",
  "point": 41,
  "questions": [
    {
      "question": 1,
      "repository": "boomdrivedev/rollway",
      "ask": "place",
      "claim": "members-sign-every-act@0c1d2e3f4a5b",
      "statement": "Each act of a member is signed by their key.",
      "bolts": [{ "name": "a-member-signs", "goal": "A member signs each answer." }],
      "units": [{ "name": "approve-signs", "bolt": "a-member-signs", "kind": "change", "claims": ["members-sign-an-answer@1a2b3c4d5e6f"] }],
      "kinds": ["change", "chore"]
    }
  ],
  "elaborations": [{ "intent": "a-drive-trusts-its-acts@5e6f7a8b9c0d", "kind": "research" }],
  "unplanned": [],
  "in_flight": []
}
```

### 5. The run's files live on its place's branch

Each file of a run is under `.rollway-planning/` of the folder that the command runs in, the place's tree: `questions.json`, `answers.json`, `settled.json`, `clashes.json` and `proposed.json`. A command writes its one file, runs `git add -- <file>` and `git commit -m <subject> -- <file>` there, and commits nothing else. Its subject is a Conventional Commit, `chore(planning): <what>`, since the place's repository may hold a hook that refuses another. A command's run thus delivers as flume's command stage asks, and the branch holds the run's record in order: the questions, the answers, any clashes and settled answers, and what was proposed. Each file is the run's working paper, not a record that Rollway keeps: the proposal, the changes and the next elaborations are events of Rollway's store (`every-tools-records-for-a-drive-are-its-livestore-store@97ca19913d11`).

Not taken: the place's own folder, `{{state}}`. A command's run delivers only with a commit, and the stages read one another's files from one tree.

### 6. The answers, and the checks that find a clash

The small model writes `{"answers": [...]}`, one answer to each question, in the form of its ask:

```json
{ "question": 1, "unit": "answer-signs", "bolt": "a-member-signs", "goal": null,
  "kind": "change", "words": "rollway approve signs the answer.", "points": 3, "waits": ["approve-signs"] }
{ "question": 2, "answer": "keep" }
{ "question": 3, "answer": "amend", "words": "The answer names the key that signed it." }
{ "question": 4, "answer": "split", "units": [{ "unit": "sign-a-change", "kind": "change", "words": "…", "points": 2, "waits": [] }] }
{ "question": 5, "answer": "cancel" }
```

A place answer's `bolt` names an open bolt of the repository, with `goal` null, or a new bolt, with its goal, or is null for a chore. Several answers that name one unit of one repository make one unit that makes each of their claims hold. A wait names a unit of the repository's answers, else a queued or started unit of the repository. `settled.json` holds answers of the same forms, each taking the place of its question's answer.

`planning::answers` checks them against the questions and the standing, and gives the acts or every clash at once:

| Clash | What it names |
|---|---|
| `unreadable` | the answers file, or an answer, that is not of its question's form, with serde's words |
| `unanswered` | a question with no answer |
| `answered-twice` | a question with two |
| `unit-differs` | a unit that two answers give another bolt, kind, words, points or waits |
| `bolt-differs` | a new bolt that two answers give two goals |
| `kind-unknown` | a kind that the brief does not name |
| `name-unknown` | a bolt with no goal that names no open bolt, or a wait that names no unit |
| `other-repository` | a bolt or a wait that names a bolt or a unit of another of the brief's repositories |
| `refused` | an act that Rollway's rules refuse, with the rule and its words |

`clashes.json` gives each clash with its questions, so the larger model reads only those questions and answers (`code-finds-a-cheap-model-answers-and-a-larger-model-takes-what-clashes@5d533f3d78c1`).

### 7. The acts that a run writes, judged before any is written

`planning::acts` composes, in order:

1. One `v1.ProposalMade` for the due repositories that no proposal waits on and that the answers give work: the brief's reasons for each, its place, the store's count as its point, each new bolt with an id, each unit added with an id and its claims by the brief's version, each amended unit changed with its new words and its claims moved to the brief's version, each split unit dropped and its parts added in its bolt, and each cancelled unit dropped. A kept unit is not touched (`a-proposal-covers-one-or-more-repositories-and-each-bolt-belongs-to-one@f90a005137c9`).
2. For each due repository that a waiting proposal covers, its new work as `v1.ProposalChanged` on that proposal: each new bolt as `new-bolt`, then each unit as `add`, numbered from one past the proposal's last change, with the brief's place and no signature (`a-repository-is-in-at-most-one-waiting-proposal@f536db58d647`).
3. One `v1.ElaborationProposed` for each next elaboration of the walk.

Each id is 32 lowercase hexadecimal digits from `getrandom`, as a draft's are. The run judges every act in turn against a copy of the standing that it read, and writes nothing where the rules refuse one: that refusal is a clash. Then it writes each through `DriveStore::write`, judged again at the head. Where the store refuses one, because another act came first on this host or on a synced one, the run stops, commits the clash naming the act and the refusal, and exits 3. The acts that it wrote stay, and a second pass finds their repositories waiting, joins its work there, and the rules refuse any unit that would come twice under one name (`an-open-bolt-and-a-unit-in-work-have-their-own-name-in-their-repository`).

`proposed.json` names the proposal, each joined change by its proposal and number, and each next elaboration.

### 8. An intent's next elaboration in the rules

`Act` gains `ProposeElaboration { elaboration, intent, kind }` and `AnswerElaboration { elaboration, answer }`, each read from its event's arguments, the rest ignored. `Standing` gains `elaborations`, each with its id, intent, kind and state, `waiting`, `approved`, `sent-back` or `dropped`. Its JSON field defaults to none, so a standing written before reads as it did. The rules add four, in the list's order after the plan's:

| Rule | Refuses |
|---|---|
| `elaboration-exists` | a proposed elaboration whose id names one |
| `intent-waits` | a proposed elaboration of an intent, by its name, whose next elaboration waits |
| `elaboration-unknown` | an answer to no elaboration |
| `elaboration-not-waiting` | an answer to one that does not wait |

An intent is matched by its name, so a new version of an intent with an elaboration waiting gives no second one (`one-proposal-of-an-intent-waits-on-a-person-at-a-time@485c7cc970d4`, which holds the same for Boom's proposals). This change proposes the rule to Boom as `an-intent-has-at-most-one-next-elaboration-waiting`. The acts touch the plan and the proposals not at all, and the plan's acts touch no elaboration. The rules' words for a name that no version holds stay "no act on the plan or a proposal". The rules' table of cases gains a case for each refusal and for each taken act, judged in both builds (`a-rule-over-every-input-is-one-property-test@e907c4f925b9`).

### 9. The store's table of next elaborations

`next_elaborations` has the columns `elaboration` (its key), `intent`, `kind`, `place`, `state`, `at`, `notes`, `signature` and `answered`, each of the last three null until an answer. `brought` writes a row's `intent`, `kind` and `state` from the standing, as it writes the plan's rows. The materializer of `v1.ElaborationProposed` writes `place` and `at`, and that of `v1.ElaborationAnswered` writes `notes`, `signature` and `answered`, each only where the rules took the act. An event that they refuse is passed over, as the plan's are. A store opened after the change builds its tables again from its log, as LiveStore does when its tables change, so the elaborations that a store already holds fill the table.

### 10. The commands

```text
rollway [--json] planning walk <brief>
rollway [--json] planning propose <brief>
```

Each answers as text, or as JSON with `--json`: the walk how many questions it asked in each repository, the next elaborations, the claims unplanned and the units in flight; the proposal what it wrote, or each clash. Exit 0 is a pass, 3 a clash, and 1 every other refusal, writing nothing. The commands take the folder that they run in, the store of the brief's drive, the clock, the source of ids and git, so a unit test runs them in a scratch worktree on weir-resident's kit with a fixed clock and fixed ids.

### 11. The tests

- `plugins/boomdrive/tests/kind.rs` reads the package as flume does and proves the scenarios of `planning-kind`.
- `crates/rollway/tests/briefs.rs` reads each case of `tests/briefs/*.json`, and `tests/answers.rs` each case of `tests/answers/*.json`, a standing, questions, answers and settled answers, comparing each answer with insta to its snapshot.
- `planning::walk`'s unit tests prove the walk's scenarios from a brief and a standing, with no store.
- `commands::planning`'s tests run each command in a scratch git worktree on weir-resident's kit.
- `tests/binary.rs` runs the built `rollway` through one run.
- The rules' cases and their property prove `next-elaborations` in both builds, and the store's tests its table.

## Risks / Trade-offs

- [A run's place has no id that the launcher can give before the launch] → The brief's `place` may be null, and the proposal then names no planning run. flume giving a command stage its place's id is a change of flume's, which the run takes once it exists.
- [The brief has no composer yet] → The kind and its commands run on any brief that a person or an agent writes. Boom's list and a launcher are changes of their own, which compose the same brief.
- [A model's answer may name what does not exist] → Code checks every answer against the questions and the standing, and the rules judge every act before any is written.
- [A race with another act leaves part of a run written] → The acts written stay valid, as the rules judged each at the head, and the clash goes to the larger model, then to the caller.
- [The run's files sit on a branch that never lands] → They are the run's record, and go with the place at its tidy.
- [`intent-waits` matches intents by name] → An intent's new version waits for the member's answer to the elaboration of its older one, as a waiting proposal of a repository takes new work.

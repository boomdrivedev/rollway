# Design

## Context

See `proposal.md` for why. What stands today and is used as it is:

- `v1.WorkAttemptAmended` holds `unit`, `launch`, `host`, `amendment` and `at`. Its `amendment` holds `id`, `follows`, `made_by`, `claims` (one or more of `claim` and `replaces`), `words` and `change`, the last two of 1 to 8000 characters. The rules read the event as no act, and the store takes it, also twice.
- `crates/rules/src/amendments.rs` judges an attempt's amendments. `crates/rollway-command/src/commands/amendments.rs` reads what stands behind them on a drive with no cloud (`looked`), and `rollway run` hands them over. On a drive with the cloud, the broker does both, and Rollway's store holds no answer of it.
- `planning/find.rs` sorts the due rules, asks packets and lists in `held` each unit that stays. `planning/answers.rs` drafts the answers, and `planning/acts.rs` composes the acts, each judged by the rules. `commands/planning.rs` writes them and keeps them in `proposed.json`.
- `crates/rules/src/waiting.rs` says which rules wait. The brief's module gives it to the cloud.

Paths below are inside `crates/rollway-command/src` where they name no crate.

## Goals / Non-Goals

**Goals:**

- Each started unit on a replaced version gets one answer from each accept, and its agent gets one amendment.
- What planning takes a unit to rest on is what the judge of the amendments takes it to rest on.
- No amendment that keeps being refused starts planning runs without end.

**Non-Goals:**

- The broker's own part: giving the refused amendments in the brief and the units' amended rules to `waiting`. Its repository builds it on this module.
- Telling a started unit's agent of a new rule or of a missing thing, for which no version of a claim was replaced. An amendment needs a replaced version.
- An amendment that flume answers `not_kept`. That is a fault of its text and no refused check. `rollway run` says it, and planning does not answer again by itself on a drive with no cloud.
- Ending or splitting running work. A member ends a place through flume.

## Decisions

### 1. One function says what an attempt rests on

`rests_on(claims, amendments, refused)` in `crates/rules/src/amendments.rs` takes the unit's claims in the plan, the attempt's amendments in the store's order and the ids of those refused. It gives the claims that the attempt rests on and the last amendment that counts. It walks the list as the judge does. An amendment does not count where it is refused, where its `follows` is not the last one that counted, or where a `replaces` of it is not rested on. One that waits counts, since its answer has been given.

`waiting`, the find and the broker all need this. Each writing its own walk would drift from the judge. (`a-rule-two-tools-apply-has-one-owner`)

An attempt is one launch: `launch_id(drive, Unit, unit, tries + 1)`. A unit that is tried again starts from its plan's claims, so its rule is due again and the new attempt gets an amendment of its own.

### 2. Who says that an amendment was refused

The brief says it: its optional field `refused_amendments` names each by id, the composition takes it as it takes what is due, and a brief without it names none. The find and the change read that list and nothing else for it, on every drive. Who composes the brief fills the field:

- With the cloud, the broker, which judges the amendments of the drive.
- With no cloud, `rollway ask`, which composes that brief by the same crate. It asks `looked()`, which `rollway status` and `rollway run` use, and names each amendment of the present attempts of its repository's started units that is answered `refused` for `follows`, `claims` or `made_by`. `landed` and `ended` do not count, since that work takes no other amendment. What does not read makes an amendment wait, so it counts as given.

An ask on a computer of a drive with the cloud leaves the field out, since only the broker holds each host's planning runs.

So a run reads its brief, Rollway's store and its host's Boom, and nothing of flume's records, as `a-planning-launch-reads-the-drive-only-through-its-brief@ddf8c56736be` says. A refusal that comes after the ask is found by the next ask.

The ask reads Rollway's store before its launch for this, and makes none where the drive has none. flume and Boom are asked only where a started unit of the repository has an amendment. A store that does not read refuses no ask: the brief names none, and the ask says why, as it does for the claims that were planned already.

### 3. The find asks of started units

`due()` takes a started unit's claims as decision 1 gives them. A started unit that rests on another version of a due rule makes the rule changed, also where another unit names the due version: each such unit needs its own answer. A question about it is of the ask `Version` and has `begun: true`, the `launch`, and `amended`, the ids of the launch's amendments that the find read. Its `rules` gives each changed rule of the brief, `names` being the version rested on. It offers no `bolts` to move to.

It is asked also while a proposal waits in the repository, since an amendment changes no plan. A unit that came back stays in `held`. The walk of versions 1 and 2 stays as it is: the find adds these questions itself.

For each due rule, each started unit is asked of whenever any of its claims is behind the rule: an older version of the rule's own name, or any version of any claim that the rule supersedes, whatever other claims the same unit or another unit names. One answer replaces all of those claims of the unit at once, so `waiting()` and the next find count it as answered.

One function of the rules gives that list for a rule and what a unit names: `behind(rule, supersedes, cited)` in `crates/rules/src/waiting.rs`. The question names the list, `names` being each version in turn, the amendment replaces the list, and `waiting()` asks whether it is empty. Where one claim is behind two due rules, the rule of its own name has it, else the first, since an amendment replaces a version once.

Boom's versions of the due rule give what it supersedes. The find and the ask read them where that same function says that a unit in work could be behind by a claim of another name, had the rule superseded each claim that the unit names. A queued unit on a superseded claim counts as on another version too, and is asked of as before: where no unit names the version that is due.

### 4. A keep is an amendment too

A kept unit gets an amendment with the unit's present words, whose `change` says that nothing of the work changes. The present words are those of the last amendment that counts, else the plan's.

The sheet's claim `a-proposal-shows-each-repositorys-bolts-and-each-unit-opens-to-its-sources@ed1aa7241d3d` says that such a unit "keeps the version that it started with". This design keeps the unit's work and words, and records that they make the new version hold. The sheet's claim, in its point 7, and `a-changed-claim-reaches-work-in-flight-as-an-amendment@a46d5061b2e4`, in its point 2, do not yet say that a keep is an amendment. The design's next signed set changes both sentences, and until then this is a departure from their letter. That answer is what `a-target-moves-to-its-claims-new-version-once-planning-has-answered@5437484da85b` counts, and without a record each later run would ask again. Not taken: a reason in `planned.json` alone, which no other host reads. Not taken: a new event, since the published set has none and the amendment says all of it.

The cost is one short message to the agent, and in a short window a wait. An amendment that comes after the unit's last agent has ended and before its submission leaves the place waiting on its caller, for a keep too (Flume's `amendments` spec, "Work whose amendment no agent is left to take waits on its caller"). Work that is in the merge queue already lands without it. The window is short, so this is accepted, and nothing changes in Flume.

### 5. What an amendment holds

| Field | From |
|---|---|
| `id` | the run's ids, kept in `proposed.json` before the write |
| `follows` | the last amendment that counts, by decision 1 |
| `made_by` | the run's place. A run with no place exits 1 where it has an amendment to write |
| `claims` | each of the question's `rules`: `claim`, and `names` as `replaces` |
| `words` | the answer's `words`, or the present words for a keep |
| `change` | the answer's `change`. For a keep, and for an amend with none, words that code composes from the rules' versions |
| `host` | the attachment's `host_id` where the drive has a cloud, else null |

An amend with no `change` is what `rollway/plan@8` writes, since its prompt knows no such field. The composed words name each rule with both versions and say that the unit's new words hold.

### 6. A split or a cancel goes to a member

The rules refuse to drop a started unit, and the claim makes a split or a cancel a card. So such an answer, and a move, of a started unit is the clash `unit-started`. The settle stage's agent looks for a keep or an amend that is right. Where there is none, it stops short with `flume needs`, naming the unit, its rules, why and what the member can choose. Flume puts that on a card. The answer decides: words for an amend, a keep, or that the member ended the unit's place.

Where the unit has ended by then, the settled split or cancel changes nothing, and decision 8 applies. Where the unit still runs, the clash stands a second time, and the command exits 1 as each second clash does. The run then counts as failed, so only a member starts the next one. Nothing goes round.

Not taken: a proposal that carries the split as a reason. Approving it would change nothing, since a proposal cannot touch a started unit.

The run's other work waits for the answer too, as it does for a session's questions.

### 7. The write

`change` composes the amendments beside the acts, past the judge of acts, as `with_planned` adds `v1.RepositoriesPlanned`. They are one write of their own after the proposal and before the elaborations, and `v1.RepositoriesPlanned` stays the last event. `proposed.json` keeps them, and a step that runs again finds each by its id in the store and writes only what is not there.

The store judges none of them, so a unit can merge between the read and the write. The amendment is then refused as `landed` or `ended`, which harms nothing.

### 8. What changed since the find

At the change, a question about a started unit is left where the unit is no longer started, its launch is another, or its launch has an amendment that the question's `amended` does not name. The run writes nothing of it, says why, and lists it in `left` of `planned.json`. It names no `v1.RepositoriesPlanned` for that repository, so the rule waits again. `taken.rs` gives the run without those rules, as it does for `held` of `found.json`.

A unit that was queued at the find and has started since stays the clash that it is now.

### 9. When a rule waits

In `waiting()`, a started unit *behind* a rule rests on another version of it, or on a claim that it supersedes: `Accepted` takes an optional `supersedes`, the names of those claims. The caller gives a started unit's `rules` by decision 1. For such a rule, the first that applies:

1. A run that goes on has it: `planning`.
2. The last run that had it failed or was dropped: `failed`.
3. A part sent back names it, or no intent of it is in progress: as now.
4. Two or more runs took it: later until `a-member-asks`.
5. Its yes is older than the broker, or it is from no intent and was not judged: as now, until `a-member-asks`.
6. Else it waits, whatever unit names it, whatever proposal waits and whatever entry its repository was planned to.

Point 4 bounds the refusals. The first run answers, a refusal lets a second answer again, and a second refusal needs a person. Without the bound, an accept that no check will ever pass would start runs without end.

A unit that came back keeps `a-started-unit-has-ended`, whose word stays for the cloud's readers. It applies only where no started unit is behind.

### 10. Version 9 of the kind

A drive's lock can hold version 8, so its files stay and `kinds/plan@9` is a copy with changed prompts (`a-version-that-a-drive-has-taken-never-changes` is the plugin's test). `answer.md` says what `begun: true` on a question means, that an amend of it gives `words` and `change`, and that a move is no answer. `settle.md` has `unit-started` and how to ask the member. `plan.md` says that a small model answers for started units. Words and `change` name no path outside the repository and hold no secret, since flume keeps no such amendment. The statechart is version 8's.

### Claims relied on

`a-changed-claim-reaches-work-in-flight-as-an-amendment@a46d5061b2e4`, `a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets@d65d32e41037`, `code-finds-a-cheap-model-answers-and-a-larger-model-takes-what-clashes@5d533f3d78c1`, `a-unit-starts-in-the-plan-before-its-launch-is-asked-for@13a247e456e4`, `a-planning-runs-code-writes-each-act-and-a-clash-reaches-the-larger-model@37bab4e96358`, `a-planning-run-gives-each-due-claim-work-or-says-why-it-needs-none@337261aa3480`, `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database`.

No rule here guides another change beyond those claims, so none is proposed to Boom.

## Risks / Trade-offs

- [No person reads an amendment's words before the agent does] → The claim accepts this. The run says each one, and an ask prints it.
- [A cloud that gives no `refused_amendments` leaves a refused one counted, so the unit is not answered again] → The unit's rule is as it is today until the broker gives them. An ask from a computer on a cloud drive does not name them either.
- [An ask with no cloud reads the store, and then flume and Boom, before it launches] → Only where a started unit of the repository has an amendment does it ask the two, and what does not answer refuses nothing.
- [An unanswered card holds the drive's one planning run] → The same is so of a session's questions. The prompt asks only where neither a keep nor an amend is right.
- [An older broker reads `waiting` as before] → `supersedes` is optional, and each word of the answer exists already.
- [More runs start, since a started unit's rule no longer waits] → Each is a small model's packet, and decision 9 bounds them.

## Migration Plan

A host that takes the new version locks the kind with `flume kinds lock --host rollway/plan@9 rollway/bolt@1`. A run of version 8 that goes on works with the new command line by decision 5.

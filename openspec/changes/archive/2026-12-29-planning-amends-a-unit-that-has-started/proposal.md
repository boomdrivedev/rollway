# Proposal

## Why

When a member accepts a new version of a rule while a unit's agent builds on the old one, planning says only that the rule waits until the unit has ended. The agent builds to the old rule, and new work mends it afterwards. Flume, the store and `rollway run` can already carry an amendment to that agent, but nothing writes one. Boom's `a-changed-claim-reaches-work-in-flight-as-an-amendment@a46d5061b2e4` says that planning does.

## What Changes

- The find of a planning run asks what becomes of each started unit that rests on a replaced version of a due rule, as it asks of a queued one. A claim of another name that supersedes the rule counts as its newer version.
- What a started unit rests on is what its plan names, and then what each amendment of its attempt names that was not refused. So a refused amendment makes planning answer for the unit again.
- `rollway planning change` writes one `v1.WorkAttemptAmended` for each started unit that is kept or amended, however many of its rules changed. It waits for no yes, also where a proposal waits in the repository.
- A split or a cancel of a started unit writes nothing. The larger model takes it to a member, whose answer decides.
- The function that says which rules wait for a plan starts a run for a rule while a started unit rests on another version of it. A second refusal starts no third run by itself.
- A brief can name the amendments that were refused. On a drive with the cloud the broker gives them, and with no cloud `rollway ask` does, which composes that brief. The find reads the brief alone.
- The kind `rollway/plan@9` has the prompts that ask these questions, and an ask launches it.
- An ask says each unit that its run amended, also where the run made no proposal.

A unit that came back still waits for its member's answer. A merged unit's rule is planned as new work, and a queued unit takes the newer version through the proposal, both as they do now.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `planning-runs`: the find asks of started units, and the change writes their amendments.
- `amendment-rules`: one function says what an attempt rests on.
- `browser-rules`: the module gives that function.
- `planning-briefs`: a rule waits while a started unit rests on another version of it, and a brief names refused amendments.
- `planning-kind`: the plugin holds `rollway/plan@9`.
- `planning-asks`: an ask launches version 9, names the refused amendments in its brief, and says what its run amended.

## Impact

- `crates/rules`: `amendments.rs`, `waiting.rs`, `wasm.rs` and their tables of cases.
- `crates/brief`: the composition and the reading of a brief.
- `crates/rollway-command`: `planning/`, `commands/planning.rs`, `commands/taken.rs`, `commands/ask.rs`, `commands/amendments.rs`, `boom.rs`, `flume.rs`, `store/drive_store.rs`.
- `plugins/boomdrive/kinds/plan@9`, `README.md` and the skill `using-rollway`.
- The published schemas stay as they are pinned. The cloud's broker takes the new module in its own repository, and gives the refused amendments there.

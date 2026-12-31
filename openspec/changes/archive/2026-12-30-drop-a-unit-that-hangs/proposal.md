# Proposal

## Why

Where Flume gives no answer to a unit's launch, the plan holds the unit as started, and no command takes it out: `rollway drop --unit` refuses a started unit, and `flume drop` has no place to end. The member waits for as long as Flume is silent. Since 29 December the accepted rule lets a member take back a launch that Flume never answered for, so one drop, with one touch of the key, can end it.

## What Changes

On a drive with no cloud:

- `rollway drop --unit` of a started unit reads Flume's launches once, by the id of the unit's start. It never asks for the launch again.
- Where Flume holds a place for that launch, nothing is dropped, as today, and the refusal gives the `flume drop` that ends the place first.
- Where Flume gives no answer or holds no such launch, one write holds two records: the end of the launch as `canceled`, saying that Flume never confirmed it, and the member's signed drop with each queued unit that waits for the unit. The rules judge both before the key is asked.
- Each later pass looks for that launch by its id. Where Flume then holds a live place for it, the pass has Flume drop the place before it asks Flume for anything else, and says so. Where the work has landed, the pass says that and undoes nothing.
- A run with nothing else left looks once more for such a launch, until Flume has answered.

A drive with the cloud drops as today. A new try has a new id, as today. No published record, schema or option changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `plan-commands`: what `rollway drop --unit` does with a started unit.
- `unit-runs`: how a pass and a follow look for a launch that a member took back, and what a drop during a unit's launch leaves.

## Impact

- `crates/rules`: `src/records.rs` gains one function that says where each canceled launch stands. No verdict of the rules changes.
- `crates/rollway-command`: `src/flume.rs`, `src/commands/back.rs`, `src/commands/run.rs`, `src/commands/bolts.rs`, `src/commands/planned.rs`, `src/commands/follow.rs`, and tests, `src/commands/amendments.rs` among them.
- `README.md`, `design/signed-acts.md` and `plugins/claude-code/skills/using-rollway/SKILL.md`: each says today that a started unit is never dropped.

## Rules

- `a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged@fcbe02b90112`: a member takes back a launch that Flume never answered for. The writer gives the end's words itself, with no `seq`. A place that Flume names later is dropped, unless its work landed.
- `a-unit-that-came-back-is-tried-again-or-dropped@1836fc544649`: only a member drops, by their signature, with each queued unit that waits. The end brings the unit back first, and the drop in the same write answers it.
- `a-unit-starts-in-the-plan-before-its-launch-is-asked-for@13a247e456e4`: the rules still refuse to drop a unit that is started. The end comes before the drop in the write.
- `a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553`: the command and each pass find the launch by its id alone, never by a name.
- `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`: a pass reads Flume's store before it has a place dropped, and again before it asks a second time.
- `a-tool-holds-no-store-or-connection-while-it-waits-on-a-person@3af6b5408f44` and `a-rollway-command-opens-its-store-only-to-read-or-write-it@87276305dbab`: the store is shut while Flume is read, while the key waits and while Flume drops a place.
- `rollways-rules-judge-each-act-against-the-plan-as-it-stands@482e68584145`: both acts are judged before the key is asked, and again at the head as they are written.
- `a-wait-or-a-failure-shows-where-the-person-acted@7b25f335a677`: each refusal gives the command that comes next.
- `no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`: Flume's words are cleaned before they are written.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: which launches to look for, and where each stands, is a function of `crates/rules`.
- `a-released-schema-version-only-grows@0255d45b5e20`: no event, property or schema changes.

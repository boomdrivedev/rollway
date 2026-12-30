# Proposal

## Why

When Flume refuses to start a unit, the unit should come back with the reason, to be tried again or dropped. Today some of Flume's words prevent that: the store refuses an end whose words hold a path, such as the folder of a clone with no base branch. The end is then not written, the other refusals of the same write are lost with it, and nobody can drop the unit, since it reads as started for good. A Flume that is too old for a launch's id, or that finds the unit's kind in no lock, leaves the unit started too, though it made nothing.

## What Changes

- Flume's words for the end of a unit's launch are cleaned before they are written: a stand-in takes the place of each path of the computer and of each secret, and words that are very long are cut. This holds for a refusal in Flume's answer and for an end that is read from Flume's store.
- Each refusal of a pass is written by itself, so one that the store does not take loses no other.
- A Flume that does not know an option of the launch, such as `--id`, has refused the launch: the unit comes back with those words.
- A Flume that finds the unit's kind in no lock has refused the launch: the unit comes back with those words and the command that locks the kind. After the lock, `rollway retry` starts the unit again. A later pass no longer does so by itself.
- A Flume that did not run, gave no answer in time or broke has refused nothing, as today: the unit stays started and the next pass asks again by the same id.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `unit-runs`: which answers of Flume are a refusal, how a refusal's words are cleaned, and that each refusal is written by itself.

## Impact

- `crates/rollway-command`: `src/flume.rs`, `src/commands/run.rs`, `src/commands/back.rs`, `src/commands/follow.rs` and their tests.
- `Cargo.toml`, `crates/rollway-command/Cargo.toml` and `Cargo.lock`: `weir-words` becomes a direct dependency, at the revision of weir that the workspace already builds.
- `README.md` and `plugins/claude-code/skills/using-rollway/SKILL.md`: what a unit does whose kind no lock records.
- No event, schema or option changes. A unit that such a refusal left started comes back at the next pass.

## Rules

- `a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged@f3cef3380786`: a refused launch brings the unit back with Flume's words. This change makes that hold for each refusal.
- `a-unit-starts-in-the-plan-before-its-launch-is-asked-for@13a247e456e4`: the start is still written before Flume is asked, and the refusal ends that try.
- `no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`: a secret in Flume's words reaches neither the store nor the answer for a unit that came back.
- `a-unit-that-came-back-is-tried-again-or-dropped@1836fc544649`: nothing tries the unit again without an answer, also once its kind is locked.
- `a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553`: a unit's launch is never asked for without its id.
- `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`: an end whose write fails is said, and the next pass asks by the same id and writes it.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: weir decides what a path or a secret is, and weir's own cleaner removes it.

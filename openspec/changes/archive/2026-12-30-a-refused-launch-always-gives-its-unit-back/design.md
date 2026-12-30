# Design

## Context

See `proposal.md` for why. All of it is in `crates/rollway-command/src`.

- `commands/run.rs`: `Plan::launch` asks Flume for each launch, and `Plan::ask` sorts the answer. A refusal goes to `Asked::refused`. Any other failure goes to `Pass::not_started`, and so does a refusal for a kind in no lock (`flume::unlocked`). After all launches, `pass` calls `Plan::refused`, which makes every end and moves the plan in memory, and then writes all of them in one `write_all`. One event that is not taken loses them all (`Pass::lost`).
- `Plan::finished` makes the arguments of each `v1.WorkAttemptFinished`, for a refusal in Flume's answer and for an end of Flume's store. It copies Flume's words as they are.
- `flume.rs`: `Unlaunched::is_refusal` is true only where Flume printed JSON with a reason. An option that Flume does not know is an error of its argument parser on standard error, so it counts as no refusal today.
- `store/mod.rs`: `fields()` gives `/words` of `v1.WorkAttemptFinished` no exception, so weir's check refuses it for a path, for a secret and for a mixed run. The check also refuses an event of more than 900,000 bytes. That stays: the store can sync, and Flume's words are for no other computer.

## Goals / Non-Goals

**Goals:** each refusal that Flume gives ends the try and brings the unit back, whatever its words.

**Non-Goals:**

- A Flume that did not run, was stopped at its limit, or failed with neither a reason nor an unknown option. Nobody knows what it did, so the unit stays started and the next pass asks by the same id, which makes nothing twice.
- A bolt's own launch. Its refusal is written by no pass, and it is asked for again without an id where Flume takes none (`Bolts::start`). `flume::takes_no_id` stays for that.
- The words of answers for units that stay not started. They are not written to the store.

## Decisions

**1. weir's cleaner cleans the words, in `Plan::finished`.** `flume.rs` gains `pub fn recorded(words: &str) -> String`, which gives `weir_words::clean(words, &Known::default()).words`, cut to 4,000 characters with `…` as the last where it was longer. `finished` puts `end.reason` through it. Both kinds of end pass there, so neither can miss it, and the plan in memory, which the answer reads, holds the same words as the store. The cut comes after the cleaning, since weir says that no beginning of cleaned words holds a path or a secret.
- weir's check of an event uses the same `weir_words` patterns, so what one cleans the other takes (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`). Not taken: patterns of Rollway's own, which would drift from the check.
- Not taken: `/words` among the `written` fields of `fields()`. A path would then stand in a store that can sync, and a secret would still stop the write.
- `weir-words` is in `Cargo.lock` and `nix/packages/git-crates.nix` already, through `weir-resident`. It becomes a direct dependency at the same revision, so no hash moves (`a-tools-flake-takes-each-git-dependency-from-its-lock@8d969524aeed`).

**2. Flume that knows no option has refused.** `flume::launched` sets `is_refusal` also where a line of the words begins with `error: unexpected argument '`. Flume reads its arguments before it does anything, so it made nothing. This covers `--id` and each other option that an older Flume lacks. `flume::launch` still asks again without the priority, or with a recipient, before it gives up, since it looks at the words first.

**3. A kind in no lock is a refusal like any other.** `Plan::ask` sends each `is_refusal` to `Asked::refused`. A person who locks the kind then answers with `rollway retry`, since nothing is tried again without an answer (`a-unit-that-came-back-is-tried-again-or-dropped@1836fc544649`). `back::units` appends `; lock its kind first: <command>` to the words where `flume::unlocked` gives a command for them, so `rollway run`, a follow and `rollway status` all give it. The change's `command` stays `rollway retry`, the unit's answer. The code that gave the lock command for `not_started` in `run.rs` and `follow.rs` can match nothing then, and goes. A bolt's lock command (`Bolts::start`) stays.

**4. Each refusal is a write of its own.** `pass` goes through `asked.refused` one by one: it makes the end, writes it with `DriveStore::write`, and only then moves the plan in memory, as `Plan::start` does. Where the write fails, the unit goes to `Pass::unrecorded` with why and `ASKS_AGAIN`, and the loop goes on. The next pass finds the unit started with no launch in Flume and asks by the same id (`an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`).
- The ends of one read of Flume's store stay one write. The position is the highest `seq` that the plan holds, so a write apart could put the position past an end that failed. Their words can stop them no more.

**5. Tests** are unit and subcutaneous ones on the scripted Flume and the kit's store, and no new end-to-end test (`logic-is-tested-as-units-and-few-tests-run-the-binary@9ba7a748b86b`). That any words are taken is one property (`a-rule-over-every-input-is-one-property-test@e907c4f925b9`).

This change proposes no claim to Boom: its choices guide no other work. `openspec/config.yaml` asks for a last task that runs each touched project's checks. The unit's brief asks for single tests by name, and the verify stage runs the gate, so each task names its own tests instead.

## Risks / Trade-offs

- [The person sees `<path>` and not which folder] → The unit's repository stands beside the words, and `flume clone` gives its folder.
- [A name in Flume's words can look like a secret and read `<secret>`] → The rest of the words stands, and the unit comes back.
- [A unit whose kind was not locked needs a retry after the lock] → The words give the lock command, and the retry stands beside them.

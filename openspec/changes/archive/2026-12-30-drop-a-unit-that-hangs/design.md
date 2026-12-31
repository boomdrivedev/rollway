# Design

## Context

See `proposal.md` for why. What stands today, under `crates/rollway-command/src` unless it says otherwise:

- `drop` (`commands/back.rs`) reads the head and the runs, makes `WorkRemoved` with `made`, judges it, asks for the signer, has it sign with `signing::signed`, and writes. It asks Flume nothing for a unit. `remove` (`crates/rules/src/tries.rs`) refuses a unit that is neither queued nor back.
- The end `canceled` is in the published record and in the rules: `finish` brings the unit back with `TryEnd::Canceled`. Nothing on a drive with no cloud writes it today.
- `signing::signed` takes the events that come before the signed act in one write, and checks them all at the head before the key is asked. An answer to a proposal uses it so. `DriveStore::write_all` judges and commits several events as one.
- `pass` (`commands/run.rs`) reads Flume's launches first, from 0 where the plan has something that can be older than the position. Then it writes ends, starts bolts, asks for launches and asks for merges. `Bolts` (`commands/bolts.rs`) keeps Flume's records, `places`, from pass to pass of a follow.
- `passes` (`commands/follow.rs`) ends a follow once `running` gives no place. A first read that Flume refuses ends it, and one refused later does not.
- `planned::Answered::end` finds a place on the host by `flume list` and the `store_id` of its status, and then asks `flume done`.

## Goals / Non-Goals

**Goals:** one command and one touch end a unit whose launch Flume never confirmed, and no work goes on for it unseen.

**Non-Goals:**

- A drive with the cloud. Its broker takes an offer back.
- A bolt whose own launch hangs, and a proposal's yes that drops a started unit. Both stay as they are.
- A new option, event, property or schema version.
- `rollway retry` of a started unit. It stays refused.

## Decisions

**1. The end comes first in the write, and the rules stay as they are.** `drop` makes the end of the launch, judges it over the head's standing, and makes and judges `WorkRemoved` over what that leaves. The removal's `launch` is then the launch that ended, as `answers_last` asks. Both go through `signing::signed`, the end as `before`, and then through one `write_all`.
- `a-unit-starts-in-the-plan-before-its-launch-is-asked-for@13a247e456e4` says that the rules refuse to drop a started unit, and they still do. A removal that comes alone is refused, also from another build.
- Not taken: `remove` that takes a started unit. The cloud and the page run the same rules, and there the broker holds the launch.
- Not taken: two writes. A stop between them would leave a unit that came back, which nobody asked for.

**2. What the end says.** `outcome` `canceled`, `words`, `seq`, `branch`, `revision` and `head` null, `at` the moment that the removal is signed with. The words are `Flume never confirmed the launch: <why>`, where why is Flume's own words or `its store holds no such launch`. They pass through `flume::recorded`, as `finished` in `run.rs` does with each end, so no path and no secret reaches the store (`no-tool-repeats-a-secret-or-a-private-name@05fee066a88b`). Use `finished` itself.

**3. The command reads Flume once, from 0, with the store shut.** The read is `flume::launches(run, drive, 0)`, taken into a `Places`, and `of_launch` of the start's launch decides:

| Flume's store | The drop |
|---|---|
| no answer, or `NotHeld` | takes the launch back and drops |
| `Live` | refused: the rules' own refusal of the started unit, then `flume drop <place>` with its `--repository`, and that the drop can be asked again once a run has recorded the end |
| any other end | refused in the same way, with `rollway run`, since `flume drop` has nothing to end |

- The refusal stays `Refused::Rules` with `Rule::UnitNotQueued`, so its form does not change.
- A start from an old `v1.UnitStarted` names a place and no launch. It is refused as today, with `flume drop`, and Flume is not read.
- Where `flume clone` gives no folder, the command goes without `--repository`.
- Flume is not read again after the touch. A place that comes meanwhile is found by the next pass, and a merge recorded meanwhile has the store refuse both events.
- The words before the key say that Flume never confirmed the launch and that it is taken back, beside what they say today. The answer's JSON gains `canceled`, with `launch` and `words`, and is otherwise that of any drop.

**4. The plan says which launches to look for.** On a drive with no cloud, each try of a unit that ended `canceled` is one that a member took back. So `crates/rules/src/records.rs` gains `canceled_launches(standing, places)`, which gives each such unit and launch with its `OfLaunch`, whatever the unit's state is now (`decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`). No new record is needed, and a run that starts anew looks again.
- `pass` counts such a try in `has_places`, so its first read goes from 0. The launch's record can be older than the position, since the read before the drop can have failed.
- An end that Flume itself recorded as `canceled` reads as `CameBack`, for which nothing is done.

**5. The pass acts right after its first read is written,** before `refused_before`, the starts, the launches and the merges. A new unit can have the old one's name, and Flume refuses two live places of one name. For each launch of `canceled_launches`:

| `OfLaunch` | The pass |
|---|---|
| `Live` | has Flume drop the place; says `dropped` with the unit: `Flume made a place for its launch, which you took back, so the place is dropped` |
| `Landed`, or an end that landed with no commit, of a dropped unit | where this read gives that end: says `landed` with the unit, the branch and the commit, that it landed after the drop, and that nothing is undone |
| `Landed`, of a unit in work | nothing: `ended_unit` merges the unit already |
| `NotHeld`, `CameBack`, other | nothing |

- Each is a `Change` in `pass.bolts` under the unit's id, as the places of planning runs are. `Change::plain` gives the words of `What::Landed` only where `branch` and `commit` are none, so put both into the words.
- `Bolts` keeps the launches that Flume dropped or that were said as landed, so a follow acts on each once, also before Flume's store shows the end.
- The end `dropped` that Flume then records is of an ended try, which `ended_unit` passes over. So the plan does not change.
- `rollway run` can say a landing again until a later record of Flume's is in the plan, since the position moves only then. No record of Rollway's says that it was told, and none is added for it.

**6. The place is found by its id, and dropped by its location.** The search of `Answered::end` moves to `flume.rs` and both callers use it: `flume list`, then the status of each place of that name, until `store_id` is the place's id. So a launch by hand of the same name is never dropped (`a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553`). `flume::drop(run, folder, place, force)` runs `flume drop <place> [--force] --json --repository <folder>`, ended at five minutes, since Flume can wait on the merge queue there. A live place that Flume does not list is said as not dropped, and the next pass reads its end.

**7. An agent at work gets 60 seconds, then `--force`.** Flume refuses an unforced drop with `not quiet` in its words. The family's runner waits 60 seconds and asks again with `--force` (`a-drop-refused-as-not-quiet-is-asked-again-forced-after-a-wait@bb9998a6d062`, which binds the runner alone). A pass does the same, on tokio's clock, with the store shut. The member has signed that drop, and Flume keeps the branch.
- Not taken: only the unforced drop. The agent of a new place is at work, so the drop would be refused until its work lands.
- Not taken: `--force` at once. The family has one way, and an agent about to be quiet ends by itself.

**8. A drop that did not happen is left to the next pass.** Why goes into a `Change` of `What::NotEnded` with the `flume drop` command, and the pass goes on. The next pass reads the store before it asks again (`an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`). A read of `flume list` or of the status that ran out of time holds words that `flume::is_slow` knows, so a follow waits and asks again by itself.

**9. When a follow looks once more.** `Made` gives the launches that are not settled: not held by Flume, or live and not dropped. `passes` keeps the ids that had their extra look. Where `running` is empty and an unsettled launch has had none, it notes the id, waits `SOON`, and makes the next pass. A later pass whose first read fails is made again until Flume answers, which is the behavior asked for.
- For the first pass, the arm `Unmade::Unread(why) if has_passed` also takes a plan that holds a `canceled` try, read from the store. With no such try the first refused read still ends the follow.
- Where the second read of a pass shows a live place for such a launch, `turned` is true, so the next pass comes at once.
- `over` names each place that was not dropped among what is left, so the follow ends with exit 1. A launch that Flume does not hold is not left over: it ends with exit 0, and the next run looks again.

**10. Tests** are unit tests in `crates/rules` and subcutaneous ones over the scripted Flume and `World`, with a key made in software (`logic-is-tested-as-units-and-few-tests-run-the-binary@9ba7a748b86b`, `no-gate-task-signs-with-a-persons-key@f5cd565f21e0`). The 60 seconds pass on the kit's paused clock. `openspec/config.yaml` asks for a last task that runs each touched project's checks. The brief of this unit asks for single tests by name, and the verify stage runs the gate, so each task names its own tests.

This change proposes no claim to Boom: the accepted rules already say what it does, and its own choices guide no other work.

## Risks / Trade-offs

- [Flume is making the place while its store does not show it, since a launch first readies its place] → The drop goes through, and a later pass has the place dropped. The agent can work for a short time.
- [No run is at work when the place appears] → The drop starts the drive's run, which looks once more. After that, the next `rollway run` finds it.
- [The work lands before a pass sees the place] → The rule lets the landing stand. The pass says so.
- [The wait of 60 seconds holds the rest of the pass] → It comes only where such a place has an agent at work, once for each place.
- [A plan with a `canceled` try has each pass read Flume's records from the start, and each follow look once more] → A follow reads from the start once, and the look costs two seconds.

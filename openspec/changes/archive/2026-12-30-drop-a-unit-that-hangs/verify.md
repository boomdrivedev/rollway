# Verify: drop-a-unit-that-hangs

Verified on `change/drop-a-unit-that-hangs` at `2f2b7fe7`, 2026-12-30, over the base `7277052f`. The gate passes, each requirement and scenario is met by the code, and no demand is left without a task. The change is archived with this report.

## The gate

`sluice exec bolt/approved-work-is-never-lost` ran once, with no command after it, and exited 0: "passed: 9 tasks (2 replayed)", "recorded 7 results under their keys for 2f2b7fe". sluice held no result of its own for `command:format` and `command:lint`, so it ran those two again, and both passed.

The gate runs no test, and this stage ran none. Below, a test is one that was read against its scenario. That it passes rests on the ticked tasks of the apply stage.

## OpenSpec

- `openspec instructions apply --change drop-a-unit-that-hangs --json`: `state` is `all_done`, 16 of 16 tasks.
- `openspec validate drop-a-unit-that-hangs --strict`: "Change 'drop-a-unit-that-hangs' is valid".

## The base

The branch holds the bolt's head, `7277052f`. Each requirement that the change modifies was compared with the spec as that base has it: the deltas differ from it only in the words that this change means to alter, and no added requirement has the name of one that stands. In `passes` of `follow.rs` the base's wait for a flume whose host is not up comes first, and any other refused first read is asked again only where the plan holds a launch that was taken back.

## Requirements and scenarios

| Requirement | Scenario | Proof | Met |
|---|---|---|---|
| `rollway drop` takes work out of the plan | A drop with a unit that waits | `a_drop_that_takes_a_launch_back_and_what_waits` for a started unit; the path of a unit that came back is as before | yes |
| A drop of a started unit reads flume's launches once | One read and no launch | `a_started_unit_that_a_member_drops` | yes |
| | A place by hand of the unit's name | the same test | yes |
| | A started unit on a drive with the cloud | `a_started_unit_dropped_on_a_drive_with_the_cloud` | yes |
| A started unit that flume holds is not dropped | A live place; a place that ended | `a_started_unit_that_a_member_drops` | yes |
| One drop takes back a launch that flume never confirmed | A flume that gives no answer | `a_unit_dropped_that_flume_never_confirmed`; the one write is `write_all` in `drop` of `back.rs` | yes |
| | A flume that holds no such launch | `a_started_unit_that_a_member_drops` | yes |
| | A unit that waits for one that hangs | `a_drop_that_takes_a_launch_back_and_what_waits` | yes |
| | A key that does not sign | `a_drop_whose_key_does_not_sign` | yes |
| Each launch is asked for by the plan as it stands then | Work dropped while flume launches other work | `work_dropped_while_a_pass_launches` | yes |
| | A drop during the unit's own launch | the same test refuses the drop that comes alone; `a_unit_dropped_that_flume_never_confirmed` has the one behind the end taken | yes |
| A read begins past the greatest number that Rollway holds | its three scenarios | their behavior is unchanged; `has_canceled` in `pass` adds the read from the start, which `a_unit_dropped_that_flume_never_confirmed` holds as `launches 0` | yes |
| An amendment waits for the launch that a unit's start names | A launch that Flume has not confirmed | the first pass of `a_drop_between_a_start_and_its_launch` holds the wait; the hand-over is unchanged code | yes |
| | A drop between the start and the launch | `a_drop_between_a_start_and_its_launch` | yes |
| A pass has flume drop the place of a launch that was taken back | A place that flume made after the drop | `a_unit_dropped_that_flume_never_confirmed` | yes |
| | Before other work; another place of the same name | `a_launch_taken_back_and_what_flume_holds` | yes |
| A place whose agent works is dropped by force after a wait | An agent at work | `a_place_whose_agent_works_is_dropped_by_force` | yes |
| Work that landed after its launch was taken back stands | A landing after the member's drop | `a_launch_taken_back_and_what_flume_holds`, `a_landing_after_the_drop_is_said_once` | yes |
| A place that flume did not drop is named with its command | A drop that flume refuses | `a_place_that_flume_does_not_drop` | yes |
| | A drop with no answer that happened | `a_launch_taken_back_and_what_flume_holds` | yes |
| A follow looks once more for a launch that was taken back | A place that shows at the second look | `a_place_that_shows_at_the_second_look` | yes |
| | A flume that is away at first | `a_launch_taken_back_with_flume_away_at_first`, for a store that is held and for a host that is not up | yes |
| | A follow with nothing taken back | `a_bolt_dropped` | yes |
| An ask that flume drop a place ends at five minutes | The limit of the drop | `the_limit_of_each_call` | yes |

## The brief

Each of its four points is built, and the red test that it asks for stands as `a_unit_dropped_that_flume_never_confirmed`. The test and the example that it says must turn round have both turned. No published record, schema or dependency changes, and `crates/rules/src/tries.rs` is untouched. The brief names no artifact as showing what the work builds, so none was opened.

## The rules

- `a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged@fcbe02b90112`: kept. The writer gives the end's words with no `seq`, a place that comes later is dropped, and a landing stands.
- `a-unit-that-came-back-is-tried-again-or-dropped@1836fc544649`: kept. The drop is signed by a member's key, and names each queued unit that goes with it before the key signs.
- `a-unit-starts-in-the-plan-before-its-launch-is-asked-for@13a247e456e4`: kept. The rules still refuse the removal of a started unit that comes alone.
- `a-launch-belongs-to-the-unit-whose-start-names-its-id@658354c4d553`: kept. The launch is found by its id, and `flume::find` picks the place on the host by its `store_id`.
- `an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated@a7a4a351f5bc`: kept. A drop that did not happen is asked again only by a pass that has read flume's store first.
- `a-tool-holds-no-store-or-connection-while-it-waits-on-a-person@3af6b5408f44` and `a-rollway-command-opens-its-store-only-to-read-or-write-it@87276305dbab`: kept. The store is read in one closure and written in one call, and neither is open while flume is asked, the key waits or the pass sleeps.
- `rollways-rules-judge-each-act-against-the-plan-as-it-stands@482e68584145`: kept. Both events are judged before the signer is asked, and again by `signing::signed` and the store.
- `a-wait-or-a-failure-shows-where-the-person-acted@7b25f335a677`: kept. Each refusal gives the command that comes next.
- `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`: kept. `canceled_launches` is in `crates/rules`.
- `a-drop-refused-as-not-quiet-is-asked-again-forced-after-a-wait@bb9998a6d062` binds the runner alone. A pass does the same, as the design says.

No rule is broken, and no demand is without a task.

## Seen, and asked for by no rule

- The help of `rollway drop` in `crates/rollway-command/src/command.rs` says "work of the plan that came back or never started". It does not name a unit that the plan holds as started and flume never confirmed.
- A pass prints nothing during the 60 seconds that it gives an agent at work.
- The design leaves out a bolt whose own launch hangs, and a proposal's yes that drops a started unit. The brief asks for neither.

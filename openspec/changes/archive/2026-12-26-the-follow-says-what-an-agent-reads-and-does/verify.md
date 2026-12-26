# Verify

The work at `150468cd` meets the change. Nothing is left for the apply stage.

## The repository's checks

`sluice exec bolt/your-yes-starts-the-work-and-the-screen-says-what-runs` ran once on `150468cd` and passed with exit 0: 19 tasks, of which 13 were replayed. sluice left out the three `rollway:dist-*` archives, which run only in `forge`.

These checks hold format, lint, types and specs. They run no test, as the repository's gate asks for none, and this stage ran none beside them. Where a test is named below, it was read against its scenario and not run here.

## OpenSpec

- `openspec instructions apply --change the-follow-says-what-an-agent-reads-and-does --json`: 13 of 13 tasks are done.
- `openspec validate the-follow-says-what-an-agent-reads-and-does --strict`: the change is valid.

## The requirements

Each was read in the code and in the tests that prove its scenarios. The tests are in `commands/follow.rs` unless another file is named.

### `unit-runs`

| Requirement | Where the work meets it | Tests |
|---|---|---|
| A follow says what each agent was given | `AtStage::begins`, `rules`, `find` | `an_agents_start_*` |
| A follow says each new commit of an agent once | `spans`, `AtStage::take`, `commits::new` | `an_agents_commits_*`; `commits.rs`: `the_commits_oldest_first`, `a_merge_of_the_base` |
| A follow says how many of a piece's tasks are done | `tasks` | `an_agents_tasks` |
| A follow says how each agent ended | `AtStage::done` | `an_agents_end_*` |
| In a terminal the last line says what an agent does now | `Screen`, `last_line`, `command::screen_over` | `the_last_line_*`; `command.rs`: `the_last_line_of_a_terminal` |
| A follow says once that flume is slow, and asks again | `Silence::wait`, `is_slow_pass`, `look`, `flume::is_slow` | `a_slow_flume_at_*`, `a_slow_flume_in_a_terminal` |
| A follow ends where flume stays silent | `Silence`, `silent` | `a_slow_flume_that_stays_silent` |
| A follow with --json gives the facts of an agent as fields | `Change`, `GivenOf`, `Tally` | `a_change_as_json`, `an_agent_as_json`, `a_slow_flume_as_json` |
| A pass that cannot read flume first does nothing (modified) | `follow`, on `Unmade::Unread` | `a_slow_flume_at_a_pass`, for the added scenario |

### `planning-asks`

| Requirement | Where the work meets it | Tests, in `commands/ask.rs` |
|---|---|---|
| An ask that waits says what its planning agent reads and does | `ask` gives the run its claims, `wait` uses `changed` | `a_run_that_proposes` |
| An ask that waits asks a slow flume again | `wait`, `silent` | `an_ask_of_a_slow_flume_that_answers_again`, `an_ask_of_a_slow_flume_that_stays_silent` |

## The design

The code follows the design's six decisions, and `changes` stays a function of plain values. The claims that the design names were read in Boom.

Two notes, neither of which holds the change back:

- `a-tool-finds-the-hosts-clone-of-a-repository-through-flume-clone` has no accepted version, only a proposed one, so it does not bind yet. The code does as it says.
- `a-figure-a-tool-cannot-measure-is-absent-with-its-reason` asks for the reason beside an absent figure. As the change's specs say, a follow leaves out a count or a time that it does not know, or gives null, and prints no reason.

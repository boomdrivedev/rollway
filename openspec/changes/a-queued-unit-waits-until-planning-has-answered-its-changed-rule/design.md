# Design

## Context

See proposal.md for why. `rules` below is `crates/rules/src`, and `src` is `crates/rollway-command/src`. What stands today:

- `rules/again.rs` holds the one condition by which a unit waits for planning: `Standing::amended`, filled by the host, holds the amendments of ended tries, and `Standing::waits_for_planning(unit)` is true for a queued unit that names a version which one of them replaced. `is_answered` refuses the start with `Rule::UnitWaitsForPlanning` and `ask_for` as `next`. `judge.rs` (`Act::StartUnit`) and `tries.rs` (`start`) call it. `turns()` asks the judge, and `due()` takes `turns()`, so both follow it.
- `rules/waiting.rs` holds `behind(rule, supersedes, cited)`, which says which versions that a unit names are behind a rule. Planning's find and `waiting()` use it.
- `src/commands/amendments.rs`: `known(host, standing)` gives the plan with `amended` to `plan`, `status`, `show`, `proposals`, `start`, `answer`, `approval`, `back` and `idle`. `waits_for_planning`, `goes_on` and `WAITS_FOR_PLANNING` give the words. `asked_in` gives an ask the rules that units wait for.
- `src/commands/run.rs`: a pass keeps `Plan { standing, runs, refused }`. `amended()` fills `standing.amended` after the first read and in each `read_again`. `launch` gathers what other programs give of a unit, then `start` reads the plan again, asks `passed_over`, and writes the start.
- `src/boom.rs` gives `asked` and `claim`, which tells a Boom that refused (`Unsaid::Refused`) from one that gave no answer (`Unsaid::NoAnswer`).
- Planning answers for a queued unit by a proposal. A keep changes the unit's versions alone (`src/planning/answers.rs`, `Version::Keep`).

`boom show <name> --json` gives, of a claim by its name: `accepted`, the version in force or null; `versions`, each with its `version`; and `superseded_by`, a list of `{ "claim", "version", "status", "meant" }`. A call answers from the computer in well under a tenth of a second.

## Goals / Non-Goals

**Goals:** one condition for every unit that waits to start, in one place of the rules; no start on a version that Boom did not confirm; no unit that waits for an answer which planning never gives.

**Non-Goals:**

- A started unit and one that came back stay as they are. The first gets an amendment, and the second waits for a member first.
- Planning answers through a proposal and a yes, as now.
- A bolt's place starts though each unit of it waits for planning. Only its units wait.
- The cloud's part and a milestone's targets are left out, as proposal.md says.

## Decisions

**1. The host gives the versions in force, one entry for each version that a queued unit names** (`only-an-accepted-version-binds-work@51a7940397b6`, `decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database@d2f974ff6e6f`). In `rules/again.rs`:

```rust
/// What is in force in the place of a version of a rule.
#[serde(deny_unknown_fields)]
pub struct Newest {
    pub claim: String,            // "<name>@<version>", as a unit names it
    #[serde(deserialize_with = "present")]
    pub in_force: Option<String>, // "<name>@<version>", or null where none is
}

pub struct Standing {
    // ...
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub newest: Option<Vec<Newest>>,
}
```

| `newest` | the unit names | the start |
|---|---|---|
| absent | anything | judged as before |
| `[{ "claim": "a@1", "in_force": "a@1" }]` | `a@1` | taken |
| `[{ "claim": "a@1", "in_force": "a@2" }]` | `a@1` | `unit-waits-for-planning` |
| `[{ "claim": "a@1", "in_force": "b@4" }]` | `a@1` | `unit-waits-for-planning`, and `next` names `b` |
| `[{ "claim": "a@1", "in_force": null }]` | `a@1` | taken: nothing took its place |
| `[]` | `a@1` | `rule-not-known` |

(The versions are shortened here. A real one has 12 hexadecimal digits.)

Absent and empty differ on purpose. The fold of a store's log gives none, since a start that was written is a fact, whatever Boom says today (`no-event-stops-a-stores-tables@f83c9deecc3f`, `rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order@ad3a4a950847`). No act writes the field, and `normalize` leaves it.

Not taken: the list of all accepted rules, as `waiting()` takes it. A rule that is absent from it can be one that is no longer in force or one that was not read, and the rules could not tell which.

**2. One function says what is behind, and one says that a unit waits** (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`). `Standing::replaced(unit) -> Vec<&Newest>` gives each entry of a version that the unit names and that is behind its `in_force`, by `waiting::behind(in_force, [name of claim], [claim])`. So what waits is what planning asks of. `waits_for_planning(unit)` is then: the unit is queued, and `unanswered` or `replaced` gives something. `ask_for` names the rules of both: of an amendment its `claim`, of an entry its `in_force`.

**3. What nothing told of is a refusal of its own, and the last** (`each-wait-names-whom-or-what-it-waits-on@0976537a1238`, `a-figure-a-tool-cannot-measure-is-absent-with-its-reason@dcc7ca47e4d6`). `Standing::not_known(unit) -> Vec<&str>` gives each version that a queued unit names and `newest` lacks, and nothing where `newest` is absent. The new `Rule::RuleNotKnown`, `rule-not-known`, refuses such a start after each other check, in both forms of the start. So a unit that waits for another says that, and only one that would start says that it waits for Boom. The refusal has no `next` of its own, and `helping` in `src/commands/mod.rs` gives `rollway status`, which holds Boom's words.

**4. The module takes the list as a fourth text of `due`.** `due_json(standing, places, amended, newest)` puts it in the place of the standing's own, as it does with `amended`. The parameter is optional, so a host of today still calls. The documentation of `due` in `rules/wasm.rs` says: with no list a unit starts on replaced words; `judge` and `judge_event` read the standing's `newest`; a host that folds a log leaves it out there; and the host gives a unit that is held back to `waiting` as `waits-for-planning`, with no `since` for one that was never tried. The documentation of `waiting` in `crates/brief/src/wasm.rs` says the last too. `waiting()` itself does not change.

**5. One reader asks Boom.** `src/boom.rs`:

```rust
/// What is in force in the place of each of `cited`, and why Boom did not say it of the others.
pub struct InForce { pub newest: Vec<Newest>, pub unread: BTreeMap<String, String> }
pub fn in_force(run: &dyn Run, cited: &BTreeSet<String>, drive: &str) -> InForce
```

- It calls `boom show <name> --json` once for each name of `cited`, with `drive_options`.
- `accepted` gives the version in force. Where it is null, the reader goes on to each claim of `superseded_by` whose `status` is `accepted` or `superseded`, and to its own `accepted`, meeting no name twice. Where that ends with none, `in_force` is null.
- An answer without the field `accepted` does not read. A version that `versions` does not hold is not known either, with words that name it.
- What does not read goes to `unread` by the version, with Boom's words, and into `newest` never. After the first `Unsaid::NoAnswer` it calls no more, and gives those words for each version that is left. So a Boom that hangs costs one time limit.
- With no `cited` it calls nothing.

Not taken: `boom query --repository`, one call for all. It does not say what superseded a claim.

**6. Each command that shows the plan reads it through `known`.** `amendments::known` gives `Known { standing, unread }`, whose standing has `amended` and `newest`. It reads Boom with the store shut. It asks for the versions that the queued units name, and those of each unit that a waiting proposal adds or changes at its last change, so that a command which says what a yes starts knows them too. `start.rs` gives `yes.after` both lists.

`amendments::waits_for_planning` keeps its words for a unit that waits for planning. Beside it, `waits_for_boom(known, unit)` gives `WAITS_FOR_BOOM`, `waits for Boom: it does not say whether a rule of it changed`, with `; <Boom's words>`, for a unit whose start only `rule-not-known` refuses. `status`, `show`, `retry` and a pass give the whole, and `rollway plan` the first part. `rules_unread` stands beside `waits_for_planning` in the same three JSON objects.

On a drive with the cloud the commands read Boom's copy on the computer in the same way.

**7. A pass asks Boom first, and again before each start** (`a-unit-starts-in-the-plan-before-its-launch-is-asked-for@13a247e456e4`).

```mermaid
sequenceDiagram
    participant R as Pass
    participant S as Rollway's store
    participant B as Boom
    participant F as Flume
    R->>S: read the plan, shut the store
    R->>B: the version in force of each rule of the queued units
    Note over R: what is due, by the rules
    loop each unit that is due
        R->>F: what the launch needs
        R->>B: the unit's rules again
        R->>S: read the plan again, judge, write the start
        R->>F: launch
    end
```

- `Plan` keeps `newest`, `unread` and whether Boom gave no answer, as it keeps `refused`. The first read is after `plan.amended()`. `amended()` puts both lists into the standing at each read of the plan.
- `read_again` then asks Boom for each version that a queued unit names and that neither list has, so a unit that a yes queued during the pass is known. The store is shut before the call.
- In `launch`, after `gathers` and before `start`, Boom is asked anew for the unit's own versions, and the answer takes the place of what the pass had. An accept between that call and the write reaches the unit as an amendment, as each later one does.
- After one call with no answer, the pass asks for no more versions in force.
- `wait_for_planning` lists the units that wait for Boom too, and `passed_over` gives either reason. The launches of units that are started already ask Boom for no version.
- A follow makes its next pass after `AGAIN` also where a unit waits for Boom, by the same line that does so for an amendment that waits. Where nothing runs, `over` names the unit and ends with exit 1.

The comment in `pass` that a slow read of Boom holds back no launch is true of the amendments alone, and says so.

`news-from-outside-wakes-a-tool-and-decides-nothing@7655cc680ce2` asks that a fact from outside be an event before a decision rests on it. The accept is one: a signed event of the drive's own Boom store. Rollway reads the fact there, not news of it, right before it acts, and writes no second copy. `boom` stays the owner of which version is in force.

**8. Planning asks of each queued unit on a replaced version.** Today a rule that another unit names at the due version is covered, and the find asks of no queued unit on the older one. That unit would now wait for good.

- In `find` of `src/commands/planning.rs`, `again` holds each queued unit and each one that came back, so each has its own question. While a proposal waits, `found.json` gives it as one that stays, as it does for a unit tried again.
- The standing of the run gets `newest` from the brief's own rules and what they supersede, through `behind` of `src/planning/find.rs`. The find judges no start, so it needs no entry for the other versions. It reads the accepted versions from the brief alone (`a-planning-launch-reads-the-drive-only-through-its-brief@ddf8c56736be`).
- `walk::awaited` gives the names of `replaced` too, both of `claim` and of `in_force`. So an ask plans the rule whatever its intents (`an-intents-state-steers-what-planning-plans@c48eb3f0f9f7`).
- `may_supersede` asks, in a repository that was `asked` for, also of a rule with no intent in progress. `awaited` needs the answer, so `find` first takes the plans, then what the rules supersede, and then the plans again with `newest`.
- `asked_in` and `taken.rs` fill `newest` for the queued units of the repository by decision 5. `taken.rs` then gives each such unit as `UnitIs::WaitsForPlanning`. What Boom does not give goes to the words that these commands have for what did not read.

**9. The tests' stand-ins for Boom answer for the rules.** Most tests of a pass have a unit with `support::CLAIM` and a host with no Boom, so nothing would start in them. `support.rs` gets one helper that answers `boom show <name> --json` for given versions as in force, and each stand-in uses it (`a-test-reads-no-file-of-its-hosts-home@ca9854ac7889`). A test whose point is a host with no Boom gives its units no rule, or expects the wait.

## Risks / Trade-offs

- [Boom away stops each start of a unit with a rule] → It is what the unit's brief asks for: the line says so with Boom's words, and a follow with other work asks again each minute.
- [This computer's copy of Boom is behind the plan's versions] → The unit waits until the copy has caught up. Where the copy lacks the version, the line says that Boom does not give it.
- [The rule in force does not bind the unit's repository] → `rollway ask` refuses it and says so. A member drops the unit, or approves a plan that changes it.
- [A member drops the proposal that answered for a unit] → The unit waits on, and its line gives the ask. On a drive with the cloud one more run starts by itself, and after that a member asks.
- [More calls to Boom in each command that shows the plan] → One for each rule's name, from the computer's own store.

## Migration Plan

None. No event changes, and a standing with no `newest` reads and writes as it did.

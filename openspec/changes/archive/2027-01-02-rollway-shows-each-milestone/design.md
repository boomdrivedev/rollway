# Design

## Context

Checked at 5ea0a352c. `proposal.md` says why, and the files under `specs/` say what.

What is there:

- `crates/rules/src/milestones.rs`: `Milestone`, `Target`, `MilestoneState`, and `Standing::milestone_standings(&met)`, which takes the ids of the targets that its caller found met and gives `left` for each milestone. Nothing works out which targets are met.
- The store's tables `milestones`, with `reached_at`, and `milestone_ends`, with the `at` of each ended target in words (`crates/rollway-command/src/store/tables.rs`). The reads of the store give neither.
- `Host::timber`, a `Box<dyn timber::Ask>`, the one port to timber on the computer (`crates/rollway-command/src/timber.rs`). It asks for the ledger and for the key that signs.
- timber's process takes one more question on the same socket since protocol 15, `versions` (timber's spec `versions-question`, read at timber's 9227822754). It gives each channel's version, and for each version its tag and the installations that run it.
- `commits::holds` asks git whether a commit holds landings, and `Clones` gives the computer's clone of a repository through flume.

- `v1.WorkAttemptAmended` is no act of the plan, so a unit's `claims` in the plan stay as they were. A keep is such an amendment too, with the words that the unit had. `rollway_rules::rests_on(claims, amendments, refused)` says what an attempt rests on by its amendments, and `commands/amendments.rs` judges each from flume's, Boom's and the ledger's records: `attempts` reads them, and `Look::given` gives a `Judged` for each that the place did not take. Anything that writes the store can write an amendment.
- A unit reads as `UnitState::Dropped` only by a member's signed act: a removal, or the yes to a proposal that drops it. A merged unit whose bolt was dropped keeps its state, and `never_lands` of `judge.rs` holds both cases.
- `Standing::reasons_that_stand` gives each reason why a repository needs no work.

timber has no question whether a place holds a landing, and its answer to `versions` says nothing of what a version pins.

## Goals / Non-Goals

**Goals:** one function of the rules decides each target's state, and the two commands read it. No target reads as met, or as not met, where no record says so.

**Non-Goals:** making, changing or reaching a milestone; the page and the WebAssembly module; asking timber on a drive with the cloud; a reader of what a version pins; the ask for work of a target that has none; the move of a target to its claim's new version. The units that hold what is left out are `a-person-makes-and-orders-milestones`, `a-reached-milestone-is-written-once`, `timber-answers-what-runs-where` of timber, `rollway-asks-timber-what-runs-where`, `a-target-with-no-work-asks-for-it-once` and `a-target-moves-to-its-claims-new-version`.

## Decisions

### 1. The rules decide the state, in a new module `targets`

`crates/rules/src/targets.rs`, exported from `lib.rs`:

```rust
/// What the caller found of a place.
pub enum Runs { Holds { version: String }, NotKnown { why: String } }

pub enum TargetState { Met, Left, NoWork, NotKnown }   // kebab-case in JSON

/// Why a target is in its state. The command puts it in words.
pub enum Why<'a> {
    Reached,
    Ended,
    WaitsForWord { by: &'a str },
    Proposal,
    Landed { landed: usize, of: usize },
    /// An amendment would have a unit count, and nobody can judge it.
    NotJudged,
    NoWork { other_versions: usize },
    Planning { repositories: Vec<&'a str> },
    Holds { version: String },
    NotKnown { why: String },
}

/// What amendments say of units, each by the unit's id, as the caller judged them.
#[derive(Clone, Debug, Default)]
pub struct Amended {
    /// The versions that amendments which stand put the unit on.
    pub gives: BTreeMap<String, BTreeSet<String>>,
    /// The versions that amendments would put it on which nobody can judge, and why.
    pub not_judged: BTreeMap<String, (BTreeSet<String>, String)>,
}

impl Standing {
    /// The units that count for a claim, and what else the plan says of it.
    pub fn work_of(&self, claim: &str, amended: &Amended) -> Work<'_>;
}
```

`target_step` takes the same `&Amended` after its target. `Work` holds:

- `units`, those that count;
- `dropped`, each unit that names the claim at any version, or that `gives` has on the target's, and whose work was dropped by itself or with its bolt (`never_lands` of `judge.rs`, made `pub(crate)`);
- `not_judged`, each other unit that `Amended::not_judged` has on the target's version and that does not count, with why;
- `other_versions`, how many of the rest name the claim at another version;
- `no_work`, the reasons for the claim at the target's version, one for each repository, the last that stands;
- whether a waiting proposal holds a unit for the claim, and the repositories for which planning has answered.

A unit is in one of the first four at most. The first rule that fits decides:

| # | Where | State | Why |
|---|---|---|---|
| 1 | the milestone was reached | met | `Reached` |
| 2 | a target in words, ended or not | met or left | `Ended` or `WaitsForWord` |
| 3 | a waiting proposal holds a unit for the claim, at any version | left | `Proposal` |
| 4 | a unit that counts has not landed (`Plan::has_landed`) | left | `Landed` |
| 5 | `not_judged` holds a unit | not known | `NotJudged` |
| 6 | no unit counts | no work | `NoWork` |
| 7 | a repository has no answer of planning | not known | `Planning` |
| 8 | Boom or the place is not known | not known | `NotKnown` |
| 9 | the place holds the work | met | `Holds` |

Rules 1 to 6 need the standing and the amendments alone. So the function that decides comes in two steps: the first gives a state or "ask", and the second takes what the caller found. The command asks Boom, flume, git and timber only for a target that reached rule 7.

A unit counts where its claims in the plan, or `gives`, hold the target's own `<name>@<version>`, and its work was not dropped. Claims are compared by name with `intent_name` of `plan.rs`, or `claim_name` of `changes.rs`, never by a new split.

Not taken: a wider `milestone_standings`. The page's module gives its answer, and its JSON would change. The command calls it with the ids that the new function found met, so `left` has one owner.

### 2. When planning has answered

A repository has its answer for the claim at the target's version where a unit that counts stands in it, or where a reason of `Standing::reasons_that_stand` has that repository and that `<name>@<version>`. The repositories that owe one are those of the plan's units without an answer, where a unit names another version of the claim, or where Boom gives the claim as one that stands there (`boom::rules_for`, asked once for each repository in one command, in the words of the drive). Where Boom gives no answer, the state is not known with Boom's words.

So a claim of the whole system reads as not known until planning has said something of each repository of the plan. That is what `a-milestones-state-is-worked-out-and-only-its-reaching-is-stored@ae97321c65a9` asks in its point 3.

A planning run at work shows in no record of Rollway's store until it proposes. Until then the repository that it plans has no answer, so the target is not met by it.

### 3. Where the work runs: timber's `versions`, and git for the landing

`timber::Ask` gets a second method, so that `Question` stays `Copy` and the command's fallback stays away from it:

```rust
/// What timber's process knows of the versions of `repository` in `drive`.
/// It is asked on its socket alone, since no command prints this answer.
fn versions(&self, drive: &str, repository: &str) -> Answer;
```

- It writes `{"question":"versions","drive":"<drive>","repository":{"owner":"<owner>","name":"<name>"}}` through `on_socket`, with 10 seconds for the whole answer. timber can read indexes for up to 20 seconds the first time, and a list is not worth that wait. An answer that comes later reads as none.
- **This answer has no member `version`**, unlike those to the other two questions. `form` refuses such a document, so this answer needs its own reading: an `error` with its `kind` and `message`, or `answer` `"ok"` with its `value`. Keep the check of the version for the other questions.
- `HandedOver` answers that the ledger handed over says nothing of versions. `OnHost` starts no program for it, also where it has one to run.
- A channel's version is in `value.repositories[0].channels[]`, the entry with the target's `component` and `channel`, as `head`, in the same one answer form: `value.version` and `value.index`. Its tag is that of the entry of `versions[]` with the same `component` and `index`. An installation's is the entry of `versions[]` of the component whose `runs` is `ok` and lists the `installation`. Any field that Rollway does not read is passed over.

A small pure function of `commands/milestones.rs` takes the answer's value and the target, and gives the version and its tag, or why not. Then `commits::holds(run, clone, "refs/tags/<tag>", landings)` decides:

| git says | What the rules are given |
|---|---|
| it holds each | `Holds { version }` |
| it lacks one | not known: "`0.3.0` is on client/stable, its own commit lacks this work, and timber does not say what it pins" |
| no answer | not known: "this computer's clone does not hold the tag `v0.3.0`" |

The landing of a unit in a bolt is the `revision` of the bolt's close (`Reading::merged`), and of a unit with no bolt its own (`Reading::merged_units`), the last of each. A unit of another repository than the target's reaches the place only through a pin, so it reads as not known with the repository's name, and git is not asked.

**Where this departs.** `timber-answers-what-runs-where-and-rollways-rules-take-the-answer@81accb293a2e` has timber answer whether a place holds a landing. timber has no such question yet. Its own words settle the two cases that Rollway takes: "A landing in the version itself answers yes, whatever the record says of pins", and for any other landing a version whose pins were not read answers "not known". Rollway answers no case beyond those two, and never "no". The reading is in one function, so timber's own answer takes its place there and nowhere else, by the units `timber-answers-what-runs-where` and `rollway-asks-timber-what-runs-where`. This is one change's choice and no rule for other work, so no claim is proposed.

Not taken:

- Each such target reads as not known until timber has the question. Then no open target could ever read as met.
- `timber status --json`, run in a clone. It needs a checkout and takes the drive from the variables, and the brief asks for the port that exists.
- "Not met" where the commit lacks the work. timber alone can say it, since a version can hold the work through a pin.

### 4. The store gives two times

`Reading::milestone_times()` reads `SELECT milestone, reached_at FROM milestones` and `SELECT milestone, target, at FROM milestone_ends`, as `tables::approvals` reads its table. It changes no table and no materializer. An ended target has its member in `by`, and only that member can have ended it.

### 5. One function gives both commands their milestones

`commands/milestones.rs` has `milestones(host)` for the command and `next(host, ...)` for the status. Both call one function that takes the standing, the bolts and units that merged and the times, and which of the milestones to look at: each one, or the first open one alone. So the status asks about one milestone at most. Everything that it asks is kept for the command's length: timber once for each repository, Boom once for each repository, and the clones in one `Clones`.

`Host::store.syncing()` is some on a drive with the cloud. Then timber, flume and git are asked nothing.

An act on the milestones is known by its event's name, compared with the `NAME` of `v1::MilestonesChanged`, `v1::MilestoneTargetEnded` and `v1::MilestoneReached`, as `passed::ON_PROPOSALS` does it. The list is `passed::ON_MILESTONES`, and a test holds it to the schema's names (decision 9). `passed::on` says `nothing named` of such an act, and says `the milestones` from now on.

### 6. The text

The page is made of `weir-terminal`'s `Heading`, `Item`, `Words` and `Command` alone. A member is shown by the id that the store holds, as the plan and a unit's read show an approver: the store holds no name or alias of a member, and a drive with no cloud has none. This departs from `a-member-is-named-by-id-in-records-and-by-alias-to-people@c078bd263153` as those reads do.

The mockup, plain at 80 columns. The builder writes the snapshots from it and from the look, and the words of each line are these:

```
 Your milestones                                              2 open, 1 reached

 sign-in-by-code                                                     1 of 4 met
 A person signs in with a code
   done           a-person-signs-in-with-a-code                             met
     On client/stable, where 0.3.0 holds its 2 units.
   next           the-api-gives-one-code-per-sign-in                       left
     On api/production. 1 of 2 units landed.
   next           the-api-sends-codes                           no work planned
     On api/production. A member dropped the-code-mail.
   next           The sender's address is confirmed                        left
     Ends by the word of member-7f3a.

 codes-by-message                                                    0 of 1 met
 A person gets the code as a message
   next           the-client-shows-the-code                           not known
     On client/stable. Its 1 unit landed, and timber's process on this computer
     gave no answer on its socket.

 the-plan-is-kept                                         reached on 2026-12-24
 The plan is kept
   done           rollway-keeps-the-plan                                    met
     On rollway/stable.
```

- The heading's counts leave out a number of 0. A milestone's note is `N of M met`, and of a reached one `reached on <date>`, the day in the computer's offset (`Host::now`), in UTC where it has none.
- A place is `<component>/<place>`, and ` of <owner>/<name>` after it where another target on the page has the same two words in another repository.
- `left` by a proposal: `A proposal waits for its answer.` No work, with others: `1 unit is for another version of it.` Planning: `Planning has not said whether <repository> needs work for it.` The cloud: `Its N units landed, and the cloud knows where they run.` No head of the channel: `Its N units landed, and timber on this computer knows of no version there.` A unit of another repository: `<repository> holds work of it, and timber does not say what a version pins.` An ended target in words: `member-7f3a ended it on 2026-12-20.`
- An open milestone with nothing left has, after its sentence, `Each target is met. Nobody has written it as reached yet.`
- Each word of Boom, timber or git goes through `timber::plain`, so it controls no terminal. A name, a sentence and a target's words come from the store, which refused a secret when it took them.
- After the words of a target of a claim, in any state, comes a sentence for what does not count, where there is some: `A member dropped the-code-mail.`, with `a, b and c` for more, and `Whether sign-in-mail counts is not known: the cloud judges its amendment.`, one for each such unit, whose reason goes through `part`. For `NotJudged` those sentences are the whole reason, and the page gives them once.
- No work, with reasons: `acme/globe needs no work for it: It has no page.`, one sentence for each repository in their order, before the units on another version. With neither, the JSON's `why` is `No unit names it`, or `No unit is left for it` where one was dropped, and the page gives neither of the two.
- A drive with none: `No milestone yet. Make one: rollway milestone make <file>`, the command by `next_command`, from one constant that the next unit uses too.

The status's line is `milestone  sign-in-by-code: 3 of 4 targets left`, with `, 1 of them not known` after it where one is, or `milestone  <name>: each target is met, and nobody has written it as reached yet`. It stands after what is queued and before the amendments.

### 7. The JSON

```json
{"milestones": [{
   "milestone": "…", "name": "sign-in-by-code", "says": "…", "state": "open",
   "left": 3, "not_known": 0, "reached_at": null,
   "targets": [{
     "target": {"type": "channel", "id": "…", "claim": "…@…", "repository": "…", "component": "client", "channel": "stable"},
     "state": "met", "met": true, "why": "0.3.0 holds its 2 units",
     "units": [{"unit": "…", "repository": "…", "name": "…", "state": "merged", "landed": true}],
     "dropped": [{"unit": "…", "repository": "…", "name": "the-code-mail"}],
     "not_judged": [{"unit": "…", "repository": "…", "name": "…", "why": "the cloud judges its amendment"}],
     "ended_at": null}]}],
 "passed_over": []}
```

`state` of a target is `met`, `left`, `no-work` or `not-known`. `units`, `dropped` and `not_judged` are empty for a target in words. `units` lists for a claim the units that count, as found at this read.

### 8. Which amendments count

The rules get one function beside `rests_on` in `crates/rules/src/amendments.rs`, which is made of it and adds no rule of its own:

```rust
/// Each version that `amendments` put on an attempt whose unit names `claims`,
/// also one that a later amendment replaced, without those of `claims`.
pub fn put_on(claims: &[String], amendments: &[UnitAmendment], refused: &BTreeSet<String>)
    -> BTreeSet<String>;   // `rests_on` of each beginning of the list
```

So a unit counts at its plan's version, and at each that an amendment gave it. A target can lag behind a claim's newest version, and the unit's work is for that target too.

`commands/amendments.rs` gets the one function that fills `Amended`, for the claims `wanted`, those of the targets that are looked at:

1. It reads the amendments, the standing, the last starts and the attempts in one reading of the store, and shuts it.
2. It keeps the attempts, by unit and launch, of which an amendment names a `wanted` claim as its newer version, where the unit does not name it in the plan. An attempt is kept whole, since what an amendment follows is before it. With none, it gives an empty `Amended` and asks nothing.
3. On a drive with the cloud, the broker judges the amendments and Rollway holds no answer of it. So each kept unit is in `not_judged`, with what `put_on` gives with nothing refused, and the words `the cloud judges its amendment`. Nothing is asked.
4. On a drive with no cloud, `attempts` and `Look::given` judge, by the state of the unit:

| Unit | Which attempt | Judged | What counts |
|---|---|---|---|
| started | the present one | `AsItEnded` | `put_on` with each amendment that reads as `Refused` left out. One that waits counts, as `rests_on` says |
| merged | the one that merged | `AsItEnded` | the same. The judge refuses each that the place did not take, as `landed`. Where one waits, its place did not read: the unit is in `not_judged` with those words |
| queued again or came back | its ended tries | `AsItWorked` | the newer version of each pair of `Standing::unanswered`, where `amended_tries` leaves out each that `cannot_stand` |
| queued and never started, or dropped | none | no | nothing |

The present attempt, and the one that merged, is that of the launch which the unit's start names, and else `launch_id` of the try after its ended ones. `started` in `planning/started.rs` works that out now, for a started unit alone. It moves into one function there that both call.

Where a keep or a change did not reach the place before the work landed, the judge refused it, so planning's answer has no work behind it, and the target does not count the unit.

`milestones` and `next` call this function before `found`, for the targets that each looks at, and give its answer in `Given`. In `rollway status` the `Clones` and the `Bolts` of the look at the amendments are made before the milestone and given to both, so flume's records are read once.

Not taken:

- The amended versions written into the plan's units, as `started::resting` does it for a planning run. It takes the plan's version away, and a target on that version would read as having no work.
- Each amendment of the store counted as written. Anything that writes the store could then have a target read as met.

### 9. Two tests hold what the command reads

**The names of the acts.** `a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071` has a test hold each selection of events by name to the definition's list of names. `each_example_reads_as_the_rules_read_it` in `crates/rollway-command/src/lib.rs` is that test: it walks `events::NAMES`, reads each example as the rules do, and holds each place that selects by name to the names that read as its acts. `passed::ON_MILESTONES` is held there to the names that read as `Act::ChangeMilestones`, `Act::EndTarget` or `Act::ReachMilestone`. So a new version of one of the three events fails that test until the list has it. The list is `pub`, as `ON_PROPOSALS` is, so that the test reaches it.

**timber's answer.** `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d` asks for one table, one case for each kind of refusal and of answer, and each answer as a snapshot. `version_at` has two kinds of answer and four of refusal, each told by its words:

| Snapshot | The case | The answer |
|---|---|---|
| `the-version-of-a-channel` | `stable` has a head | `0.3.0 at the tag v0.3.0` |
| `the-version-of-an-installation` | `production` runs a version | `0.3.0 at the tag v0.3.0` |
| `no-version-at-the-place` | `channels` is empty | `refused: timber on this computer knows of no version there` |
| `an-error-for-what-runs` | `runs` of a version is an `error` | `refused: the registry gave no answer` |
| `a-head-of-no-known-form` | the head is `{}` | `refused: timber on this computer does not say which version is there` |
| `a-version-with-no-tag` | the `tag` of the channel's version is null | `refused: timber on this computer gives no tag of 0.3.0` |

A repository that timber does not know, an installation that nothing runs, a head that is an `error` and a head that no version has each give one of these refusals again by another field, which the rule forbids as a case. The snapshots are one file for each case, as those of `each_case_answers_as_its_snapshot` in `src/sign.rs` are.

## Risks / Trade-offs

- [A computer whose timber holds no record of a publish, as where GitHub's jobs publish on a drive with no cloud, answers not known for each landed target] → The line says what timber said. It is the honest answer until timber holds the record, and the plan's own part, what has landed, still shows.
- [The form of timber's answer is taken from its spec and its own test at 9227822754, and no answer of a real timber is in `tests/timber/answers.json`] → The reader passes over what it does not know, and a field that is missing reads as not known. The example `timber-answers` asks the question too from this change on, so the next run of it writes a real one.
- [No test runs on this computer, so a snapshot by hand can be wrong by a space] → The tests run on another computer before the merge into main, and their words come back to this work.
- [`rollway milestone make` does not exist until the next unit] → Both are in one bolt, and main takes the bolt whole.
- [On a drive with the cloud an amended unit that landed keeps its target at not known] → The line names the unit and says who judges it. Its place is not asked for there either.
- [A dropped unit that was amended to a claim of another name, which superseded its own, is not named] → `gives` has nothing of a dropped unit, since its tries are judged no more. Its plan names the older claim, and the target of that one names it.
- [A first answer of timber's that takes more than 10 seconds reads as none] → timber keeps the indexes that it read, so a later run is fast.

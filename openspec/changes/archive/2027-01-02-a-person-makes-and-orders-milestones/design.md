# Design

## Context

Checked at 4154de8d3. `proposal.md` says why, and `specs/milestone-changes/spec.md` says what. To read a rule on this computer, put `BOOM_DRIVE=32eaa027-ca86-8bc8-aaa8-f77481c0a7c1` before `boom show <name>@<version>`.

What is there:

- The acts, and the judge of them: `MilestoneChange`, `NewMilestone`, `Target` and `Target::asks_as` in `crates/rules/src/milestones.rs`, `ChangeMilestones` and `EndTarget` in `act.rs`. The judge refuses a second milestone of one **id**. It says nothing of two with one **name**.
- `signed::made(standing, act, own, maker)` fills `milestones_hash` from the standing that it is given. `counted` refuses the end of a target by another member than `by`.
- `commands/signing.rs`: `signer` finds the key and checks that it is a member's, and `signed` checks the whole event as the commit does, then tells the key's holder, has the key sign and checks the signature. `commands/approval.rs` is the shortest command that uses both.
- `Session::of` in `commands/start.rs` tells an agent's session by `FLUME_PLACE_ID` and `FLUME_PLACE`.
- `boom show <name> --json` gives `accepted`, the accepted version or null. Boom refuses the start of a version, such as `@1f0c`.
- `timber status --json --component <component> --drive <drive>`, run in a clone, gives the places that the landed policy declares, an empty channel too. A repository that declares none answers `ok` with empty lists.

## Goals / Non-Goals

**Goals:** one path from what a person asks to one signed act, for the file and for the arguments. What the key signs is what the page shows.

**Non-Goals:** the page, a proposal's line for a milestone, an agent's proposal of a change, the order of the work that starts, the ask for work of a new target, and writing that a milestone was reached. No published form changes: no event, schema, hash or answer of the WebAssembly module.

## Decisions

### 1. The file

```toml
[[milestones]]
name    = "sign-in-by-code"
says    = "A person signs in with a code"
first   = true                       # or after = "<milestone>"; else after the one before it, the file's first one last
targets = [
  { claim = "a-person-signs-in-with-a-code@1f0c", on = "client/stable" },
  { claim = "the-api-gives-one-code-per-sign-in@77ab", on = "api/production", repository = "acme/api" },
  { claim = "the-mail-is-sent@5d0c", repository = "acme/mail", component = "mail", channel = "stable" },
  { words = "The sender's address is confirmed", by = "me" },
]

[[changes]]
milestone = "codes-by-message"       # one that stands, by its name or its id
name      = "codes-by-mail"          # each of these five can be left out
says      = "A person gets the code by mail"
targets   = [{ claim = "a-code-comes-by-mail@0a1b", on = "client/stable" }]   # the whole list from now on
after     = "sign-in-by-code"        # or first = true

[[changes]]
milestone = "titles-on-each-screen"
drop      = true                     # alone
```

- `[[milestones]]` is the form that `a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once@800fce569cd8` draws. `[[changes]]` holds the other changes, since that rule has a member sign several changes with one touch.
- The act holds the milestones first and then the changes, each in the file's order.
- `after` names a milestone of the file first, and else one that stands. `milestone` names only one that stands. `after` beside `first`, `first = false` and `drop` beside another key are refused.
- `describe --targets <file>` reads a file whose one key is `targets`.
- A file of a milestone is no record: nothing keeps it, and no repository has to hold it.

Not taken: a list of targets to add and to take off. A person would have to name a target by an id that no page shows. Not taken: `drop` and `move` only as commands, since each would then take a touch of its own.

### 2. The reader, `crates/rollway-command/src/milestone_file.rs`

`pub fn read(file: &str, text: &str) -> Result<Asked, Unread>` and `read_targets` for the file of `--targets`. They open nothing. `Unread` is words, or a `secret::Found`. It walks the `toml::Table` itself, so that a refusal names the file, the table with its number (`[[milestones]] 2`) and the key, and the closest known key at an edit distance of 2 or less, by a small function here. A text that is no TOML is refused with `error.message()` alone, which repeats nothing of the file, as `settings::read` does.

Each text is refused where `timber::plain(text) != text`, where it is empty, or where it has space at an end or twice in a row. The page wraps at spaces, so such a text could not be shown to the letter. Secrets are looked for in the whole document as JSON, by `secret::first_in_json`, before any other refusal can repeat a value. The texts of `--name`, `--says` and `<words>` go through the same checks and through `no_secret`. What the store's schema alone limits, such as the form of a name, is refused by `signing::signed` before the key is told anything.

### 3. The rules decide what is asked, in a new module `changing`

`crates/rules/src/changing.rs`, a `pub mod`:

```rust
pub struct Asked { pub makes: Vec<Make>, pub changes: Vec<Change> }
pub struct Make { pub name: String, pub says: String, pub targets: Vec<AskedTarget>, pub place: Option<Place> }
pub struct Change { pub milestone: String, pub what: What }
pub enum What { Drop, Set { name: Option<String>, says: Option<String>, targets: Option<Vec<AskedTarget>>, place: Option<Place> } }
pub enum Place { First, After(String) }
pub enum AskedTarget { Work { claim: String, on: On }, Words { words: String, by: By } }
pub enum On { Named { component: String, place: String, repository: Option<String> }, Whole(Spot) }
pub enum By { Signer, Member(String) }
/// A channel or an installation of a component of a repository.
pub struct Spot { pub repository: String, pub component: String, pub at: At }
pub enum At { Channel(String), Installation(String) }

/// What the command found: each claim as the file has it with its accepted version whole,
/// each `On::Named` with its spot, and the member who signs.
pub struct Facts { pub claims: BTreeMap<String, String>, pub spots: BTreeMap<On, Spot>, pub signer: String }

/// Each refusal that the standing alone decides, before anything is asked.
pub fn may_ask(standing: &Standing, asked: &Asked) -> Result<(), Refusal>;
/// Why `claim`, as the file has it, is not `accepted`, or the claim at that version whole.
pub fn accepted(claim: &str, accepted: Option<&str>) -> Result<String, String>;
/// The one spot of `found` that `on` names, or why there is none.
pub fn spot(on: &On, found: &[Spot]) -> Result<Spot, NoSpot>;
/// The changes of the act, in its order; empty where nothing changes.
pub fn changes(standing: &Standing, asked: &Asked, facts: &Facts,
    ids: &mut dyn FnMut() -> Result<String, String>) -> Result<Vec<MilestoneChange>, String>;
/// The target that the end of one in words names, or why none or several.
pub fn to_end<'a>(milestone: &'a Milestone, words: Option<&str>) -> Result<&'a Target, String>;
```

`may_ask` refuses, in this order, and each `Refusal` gives `rollway milestones` in `next`:

| Refused | Rule |
|---|---|
| a reference to no milestone that stands, and for `after` to none of the file either | `MilestoneUnknown` |
| a name that several that stand have, with the id of each | `MilestoneUnknown` |
| two `[[changes]]` of one milestone, two targets of one list that ask the same (`asks_as` on what the file says) | `NamedTwice` |
| a milestone after itself | `LineAfterItself` |
| `targets` for a reached milestone | `MilestoneReached` |
| an empty list of targets | `MilestoneWithNoTarget` |
| a name that the act gives, where another one that is not dropped has it once the act is done | `NameTaken` |

The store's judge stays the one that decides what stands. `may_ask` holds only what a person asks for here, and the name alone is new.

**Why the name is no rule of the judge.** Each copy of a store judges the events that it holds, and the cloud's copy runs another build. A judge that refuses a name would leave two copies with two orders. Proposals can also make milestones, and the judge takes their names as they are. So the command refuses a taken name, and names with two holders are still told apart by id.

`changes` gives, for one `[[changes]]`, in this order: a `describe` where the name or the sentence differs, with both; a `remove-target` for each target that the list lacks; an `add-target` for each new one; a `move` where its place differs. A target stays where the list has one that `asks_as` it at the same version of the claim. Another version takes the old one off and adds a new one. A list in another order changes nothing. A make with no place stands after the one before it in the file, and the file's first one after the last milestone that is not dropped.

### 4. What Boom says

`boom::accepted(run, name, drive) -> Result<Option<String>, String>` in `boom.rs` reads `accepted` of `boom show <name> --json`, through `answered` and the type `Standing` that stand there. Each name is asked once in a command. A claim that stays in a described milestone is not asked about. No answer refuses the command with Boom's words: nothing says that the claim is accepted.

A refusal says which version is accepted: `a-person-signs-in-with-a-code@0000 is not accepted: 1f0c2b3a4d5e is`.

### 5. Where `client/stable` is

The event needs a repository, a component, and whether the place is a channel or an installation. The rule's drawing gives two words. timber knows the rest, so Rollway asks it and reads no policy file.

1. The repositories to look in: `repository` where the target has it. Else each that Boom registers for the drive (`boom::registered`, with a new method `repositories` that gives the `<owner>/<name>` of each remote).
2. Each one's clone, by `Clones::folder` of `commands/run.rs`.
3. A third method of `timber::Ask`, with **no default body**, so that each wrapper has to pass it on:

```rust
/// The channels and the installations that `component` has by the landed policy of the
/// repository whose clone is `folder`.
fn declared(&self, drive: &str, folder: &Path, component: &str) -> Answer;
```

`OnHost` runs `timber status --json --component <component> --drive <drive>` in that folder within `TRY_FOR`, and reads the answer by `read_versions`, renamed for both, since this document names no version of its form either. With no program to run, as in the resident, it answers `Unread`. `HandedOver` answers `Unread`, and `Heard` of `ledger.rs` passes it on. `Script` keeps an answer for each folder and what it was asked. The three made-up ones in tests (`Meanwhile`, `Growing`, `heads::Timber`) answer `Unread`.

A pure function of the command reads the value: `channels.value.channels[].channel` with `component` and `name`, and `installations.value.installations[]` with `component` and `installation`. Where either part is an `error`, that repository gave no answer, with timber's words.

One spot found is taken, also where another repository gave no answer: the page shows it whole before the touch. None, or several, refuses the command. It names each found place, each repository that gave no answer with why, and the whole form `repository`, `component`, `channel` or `installation`, which asks timber nothing. Each pair of component and repository is asked once. Where more than one repository is looked in, one line says so at once by `host.warn`, as 20 repositories take about 15 seconds.

Not taken: the question `versions`, which gives no channel that nothing moved yet. Not taken: reading `.config/timber.toml` in the clone, which is timber's file to interpret.

### 6. One path to the signature

`crates/rollway-command/src/commands/milestone.rs`, one library call for each command, over two steps that a test can call apart:

1. An agent's session is refused, before the file is read.
2. The file or the arguments are read into `Asked`.
3. The store is read by `reading` and shut, and `may_ask` judges.
4. Boom and timber are asked (decisions 4 and 5). Here the first step, `prepared`, ends. It gives the first standing, `Asked`, the claims and the spots.
5. `signing::signer(host, key, "the change of the milestones")`, then `ledger::member` gives who signs.
6. `changing::changes` gives the act's list. An empty one is refused: `Nothing changes: the milestones stand as this asks.`
7. The store is read again by `reading_to_sign` for its `Head`, and shut. `made` gets the **first** standing, so the act names the milestones as they were first read, and the maker of the new head. `signing::signed` judges the act at the new head, and so refuses with `MilestonesChangedSince` before the key is told anything.
8. The page is told, the key signs, and `host.store.write` writes the event.

Steps 7 and 8 can each meet `MilestonesChangedSince`. The command gives both in its own words: `The milestones changed while this ran, so nothing of it is written. Run it again.`, with `rollway milestones`, and keeps the rule in the JSON.

`end` takes steps 1, 3, 5, 7 and 8 with `v1.MilestoneTargetEnded`, its `words` from `--says` or empty. After step 3 it judges the act on a copy of the standing, as `approve` does, so a target that ended or that names a claim is refused before any key is asked. That the signer is the named member is checked by `counted`, in step 7.

Nothing starts by these acts, so no command looks for a run: each gives an `Outcome`, and none a `Written`.

### 7. What the member reads before the touch

`told(changes, standing, member)` draws the page from the `changes` of the signed arguments, read back as `Vec<MilestoneChange>`, never from the file. It walks the changes in their order and applies each to a copy of the names, so that each id shows as the name that it has at that point.

```text
 This changes your milestones.

 Makes sign-in-by-code, first in the order
 A person signs in with a code
   a-person-signs-in-with-a-code@1f0c2b3a4d5e
     Runs on the channel stable of client, in acme/client.
   the-api-gives-one-code-per-sign-in@77ab01c2d3e4
     Runs on the installation production of api, in acme/api.
   The sender's address is confirmed
     Ends by the word of mbr-ada.

 Moves codes-by-message to after sign-in-by-code

 Drops titles-on-each-screen

 mbr-ada signs this with the key SHA256:3q2+7w.
   waits          Touch your key to sign it.
```

Other lines: `Names codes-by-message codes-by-mail from now on`, `Says of codes-by-mail from now on` with the sentence under it, `Adds to codes-by-mail` and `Takes off codes-by-mail`, each with its target as above. A `describe` that changes one of the two shows both, since the act holds both. `end` says `This ends a target of sign-in-by-code, by the word of mbr-ada`, the whole sentence, and what `--says` adds.

The act's other fields, its time, its hashes and the ids that Rollway gave, are in no line, as in an approval. The last line is `signing::asks_touch`, so the wait for a key reads as it does in each command.

### 8. What stands after it

```text
 Signed at 9:00 AM UTC.

 Your milestones                                              2 open, 1 reached
   sign-in-by-code                                                    3 targets
   codes-by-message                                                    1 target
   the-plan-is-kept                                                     reached
 See what is left: rollway milestones
```

It is read from the store after the write, in the order of `rollway milestones`: the open ones and then the reached ones. It says no state of a target, since that would ask Boom and timber again. `end` gives `Ended, signed at 9:00 AM UTC: <sentence>` before the same list. JSON: the event's arguments, `key`, `touch` as `signing::put_touch` has it, `milestones` with `milestone`, `name`, `state` and `targets`, a count, and `next`. An act that waits for the cloud answers by `waits_for_cloud` with `rollway milestones`.

### 9. An agent's session

`Session::of(None, FLUME_PLACE_ID, FLUME_PLACE)` is read in `command.rs`. The refusal is `A person changes the milestones, with their own key, and this is an agent's session. Ask a person to run: rollway milestone make next.toml`, with the command as it was typed and the drive where it was named. `next` stays empty, so that no program runs it.

### 10. Claims

These are choices of one change, which guide no other work, so no claim is proposed. It departs from one rule, `a-member-is-named-by-id-in-records-and-by-alias-to-people@c078bd263153`: a member shows by id, since no copy on a computer holds an alias.

### 11. The tables of wrong input

`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d` asks for one table for each input, one case for each kind of refusal, and a snapshot for each answer. No expected message stands in a test's code. Two inputs are new here.

**The file.** `crates/rollway-command/tests/milestones/*.json`, read by `tests/rollway/milestones.rs`. A kind of refusal is one `Err` of `src/milestone_file.rs`, and not each key that it can name. `milestones` and `changes` go through one branch, so one case holds both. `targets` has a branch and words of its own, so it has a case of its own.

**timber's answer about a policy.** `OnHost::declared` reads the command's end and the outer document, and `declared_in` the two lists in it. They are two halves of the reading of one input, so one table goes through both: `declared_answers_as_its_snapshot` in `commands/milestone/tests.rs`, in the form of `each_case_answers_as_its_snapshot` of `sign.rs`, with a named snapshot for each case. For that:

- `OnHost::at` becomes `pub(crate)`, and the kit's `Scripted` is what it runs, which finds no program where nothing is scripted.
- The `match` on timber's `Answer` in `declared` of `commands/milestone.rs` becomes a function beside `declared_in`, which the command and the table both call:

```rust
/// The places that `answer` gives of `component` in `repository`, or why timber
/// does not say.
fn places(answer: timber::Answer, repository: &str, component: &str) -> Result<Vec<Spot>, String>;
```

What the command says and does stays as it is. The tests in `timber.rs` keep what is no reading of an answer: the arguments and the folder of the call, and that the resident's `OnHost` and `HandedOver` give `Unread`.

## Risks / Trade-offs

- [A place written whole can be misspelled, and its target then never reads as met] → The page shows it before the touch, and `rollway milestones` says that timber knows no version there.
- [A member's id in `by` can be misspelled, as the ledger on a computer names members only by their keys] → The page shows it, `me` needs no id, and a change can take the target off.
- [A search through each repository takes seconds] → A line says so at once, and `repository` ends the search.
- [Two milestones can still get one name from a proposal or from another tool] → A name with two holders is refused with both ids, and an id always names one.
- [No test runs on this computer] → Each is run on another one before the merge into main. The snapshots are written by hand until then.

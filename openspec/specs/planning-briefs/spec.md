# planning-briefs Specification

## Purpose
The composition of a planning run's brief from what is due: one crate that a host runs natively and that the cloud runs as a WebAssembly module, so that one ask gives one brief wherever it is made.

## Requirements

### Requirement: The composition takes what is due and gives the brief as JSON text

The composition SHALL take what is due as JSON text: the `drive`, the `kinds` that a unit may name, the due `repositories` and the due `intents`, each in the brief's own form. It SHALL give the brief as JSON text with the run's `place` null, holding each repository, reason, claim and intent that it was given, in the order given.

#### Scenario: An ask of one repository

- **WHEN** what is due is one repository with no owner, the reason `asked` with no link, and two claims that name no intent, each with `held` false
- **THEN** the composition gives a brief of that repository, reason and claims, with `place` null

#### Scenario: Each brief that is composed reads

- **WHEN** any due repositories, reasons, claims and intents in the brief's forms compose
- **THEN** the reader of a brief reads the text, and gives each repository, reason, claim and intent that was given, each once

### Requirement: A due intent gives its next elaboration's subject

Each due intent SHALL give its `subject`, what its next elaboration is about, beside its `intent`, its `state` and its `kind`. One that is not one line of 1 to 80 characters SHALL be refused in words that name its field.

#### Scenario: A subject of another form

- **WHEN** a brief gives a due intent an empty subject, one of 81 characters, or one of two lines
- **THEN** each is refused with words that name the intent's `subject` and its form

### Requirement: What is due is refused in words that name its field

The composition SHALL refuse what is due where it is not JSON, holds a field that it does not take, lacks one, gives a field in another form than the brief's, or gives no repository and no intent. The words SHALL name the field as the caller gave it, at its place in the caller's lists.

#### Scenario: Each kind of refusal of what is due

- **WHEN** each case of the composition's table of cases is composed
- **THEN** each answer, the brief or the refusal's words, equals its snapshot

#### Scenario: A place given

- **WHEN** what is due gives a `place`
- **THEN** it is refused with words that name `place`

#### Scenario: A claim of another form in a repeated repository

- **WHEN** what is due gives one repository at `repositories[0]` and again at `repositories[1]`, whose first claim has no version
- **THEN** it is refused with words that name `repositories[1].claims[0].claim`

#### Scenario: A field of another type

- **WHEN** the first claim of `repositories[1]` gives `held` as the string `no`
- **THEN** it is refused with words that name `repositories[1].claims[0].held`

#### Scenario: A nested field that is missing

- **WHEN** the first claim of `repositories[1]` gives no `held`
- **THEN** it is refused with words that name `repositories[1].claims[0].held`

#### Scenario: A nested field that is not taken

- **WHEN** the first claim of `repositories[1]` gives a field `x`
- **THEN** it is refused with words that name `repositories[1].claims[0].x`

#### Scenario: An object given as a list of its values

- **WHEN** what is due gives the first claim of `repositories[1]` as a list of its fields' values
- **THEN** it is refused with words that name `repositories[1].claims[0]`

### Requirement: One repository due for several reasons is one entry

Where what is due gives one repository more than once, the brief SHALL hold it once, at its first place, with the reasons and the claims of each entry. A reason given twice with one link SHALL stand once. Entries of one repository that give different owners SHALL be refused with words that name the repository.

#### Scenario: A repository due for two reasons

- **WHEN** what is due gives one repository twice, with the reasons `asked` and `signal`, one owner and a claim of its own in each
- **THEN** the brief holds the repository once, with both reasons and both claims

#### Scenario: A repository with two owners

- **WHEN** what is due gives one repository twice, once with a member as its owner and once with null
- **THEN** it is refused with words that name the repository

### Requirement: One claim due for several reasons is one entry

Where what is due gives one claim more than once in a repository, the brief SHALL hold it there once, with `held` true where any entry gives true.

#### Scenario: A claim that is asked for and that held before

- **WHEN** one repository gives one claim at one version twice, once with `held` false and once with `held` true
- **THEN** the brief holds the claim once in that repository, with `held` true

#### Scenario: One claim in two repositories

- **WHEN** two repositories each give one claim at one version, the first with `held` true and the second with `held` false
- **THEN** the brief holds the claim in each repository, with that repository's own `held`

### Requirement: A brief of every due rule says to which entry of Boom it was read

A due repository MAY give a `boom_point`, the number of the newest entry of Boom's store that its claims were read after. A caller SHALL give it only where the claims are every due rule of the repository and `waiting` gives no accepted rule that binds the repository as later, and none for rules that were chosen. The brief SHALL hold it as given, and SHALL hold no such field where none is given. Where one repository is given more than once, the point that one entry gives SHALL stand.

#### Scenario: Every due rule and an ask of one

- **WHEN** what is due gives one repository twice, once with every due rule and the point 4725, and once with one asked rule and no point
- **THEN** the brief holds the repository once, with the point 4725

#### Scenario: A rule that is later

- **WHEN** a repository has one due rule, and another accepted rule that binds it is later
- **THEN** the caller gives the due rule alone and no `boom_point`

### Requirement: A brief gives one point of Boom

A `boom_point` that is no whole number from 0 to 9007199254740991 SHALL be refused with words that name its field. Two points in one brief, or in what is due, SHALL be refused with words that name both, since they mean that the caller read two states of Boom.

#### Scenario: Two points

- **WHEN** two entries of what is due give the points 4725 and 4726
- **THEN** it is refused with words that name both points and both places

### Requirement: A claim or an intent that is given two ways is refused

The composition SHALL refuse one claim given anywhere in what is due at two versions, or at one version with two statements or two lists of intents, and one intent given twice among the due intents. The words SHALL name the claim or the intent, and both of its places.

#### Scenario: Two versions of one claim

- **WHEN** two repositories give one claim at two versions
- **THEN** it is refused with words that name both versions and both places

#### Scenario: One version with two statements

- **WHEN** one claim is given twice at one version with two statements
- **THEN** it is refused with words that name the claim and both places

#### Scenario: An intent due twice

- **WHEN** the due intents give one intent twice
- **THEN** it is refused with words that name the intent and both places

### Requirement: A brief fits a launch's parameters

The composition SHALL refuse a brief whose text is longer than 16,384 code points, the most that a launch's parameters hold, with words that give the brief's length and the bound.

#### Scenario: A brief at the bound and one past it

- **WHEN** what is due composes to a text of 16,384 code points, letters of more than one byte among them, and then to a text of 16,385
- **THEN** the first gives the brief, and the second is refused with words that give 16,385 and 16,384

### Requirement: The WebAssembly module composes and reads a brief as JSON text

The crate SHALL build as a WebAssembly module for a JavaScript host. Its `compose` SHALL take what is due as JSON text and give the brief's text, for the caller to give as a launch's parameters as it is. Its `read` SHALL take a brief's text and give the brief that it reads as JSON text. Each SHALL throw an `Error` whose message is the refusal's words.

#### Scenario: Each case in both builds

- **WHEN** the module that the script builds for size takes, in bun, each case of the composition's table through `compose` and each case of the brief's table through `read`
- **THEN** each answer equals what the case's snapshot of the machine's build holds, a refusal thrown as an `Error` with its words

#### Scenario: A brief past the bound in the module

- **WHEN** a JavaScript host gives `compose` what is due with one statement of 16,384 letters
- **THEN** it throws an `Error` whose words give the bound

### Requirement: One function says which rules wait for a plan

One function SHALL say, from what its caller read, where each accepted rule stands in each repository of the drive that it binds, and what a planning run is started for now. While a run goes on, nothing SHALL be started. The brief's module SHALL give the function as `waiting`, in JSON text, and SHALL take nothing of the signed acts for it.

#### Scenario: A rule of the whole system

- **WHEN** a rule binds the whole system over three repositories, and a unit of one names it
- **THEN** a run is started for the rule in the other two

#### Scenario: A run that goes on

- **WHEN** a rule waits, and a planning run of another repository goes on
- **THEN** the function says that a run goes on, and starts nothing

#### Scenario: Both builds

- **WHEN** the machine's build and the module take each case of the function's table
- **THEN** each gives the answer that the case holds

### Requirement: A unit or a run takes a rule at its version

A rule SHALL be taken where a unit of the plan or of a waiting proposal names its version in the repository, or where a run that wrote a plan or found nothing to build had it there, whoever started the run, unless a started unit is behind it. A run that failed or was dropped SHALL take nothing, and its rule SHALL be told apart, since only a member starts the next.

#### Scenario: A rule found done by a run that another started

- **WHEN** a planning run that a cloud started, and another that a computer started, each found that a rule needs no work
- **THEN** neither rule waits, and a newer version of each does

#### Scenario: A run that failed

- **WHEN** the one run that had a rule failed
- **THEN** the rule is given as failed, and nothing is started for it

### Requirement: A run that wrote a plan takes only a rule that a unit names

A rule that a run had which wrote a plan, and that no unit of the plan or of a proposal names, SHALL be given as `no-work`, and never as planned. A caller SHALL give a run without the rules that it is known to have left for later.

#### Scenario: A rule in no unit of its run's plan

- **WHEN** a run that wrote a plan had a rule, and no unit names the rule
- **THEN** the rule is given as `no-work`, and where a unit that was dropped names it, as planned

### Requirement: A rule that lost its unit by an approved plan waits again

A caller SHALL give the state `dropped-by-plan` for a unit that an approved proposal dropped from the plan. A rule that such a unit names, and that no unit still in the plan or in a waiting proposal names, SHALL wait again, whatever run or entry of Boom took it before, unless a later run found that it needs no work (`a-member-shapes-a-waiting-proposal-before-answering-it`). A caller SHALL give a run that wrote a plan and found that a rule needs no work once for each.

#### Scenario: The other rule of a cancelled unit

- **WHEN** a run planned a rule on a unit, and an approved proposal cancels the unit for the new version of another rule that it names
- **THEN** the first rule waits, and a run is started for it

#### Scenario: A later run that found no work

- **WHEN** a run after that found that the rule needs no work
- **THEN** the rule is given as `no-work`

### Requirement: A rule that no run can plan now is later

A rule that no unit, no run and no `v1.RepositoriesPlanned` took SHALL be given as `later` in a repository where no run can plan it there now. Nothing SHALL be started for it, and `until` beside it SHALL say what it waits for. A caller that gives no state of an intent and of a unit SHALL get no rule as later.

#### Scenario: One rule found done and one later

- **WHEN** a run found that one rule of a repository needs no work, and another rule of it is later
- **THEN** nothing is started for either, and once the second waits a run is started for it alone

### Requirement: A rule is later until an intent of it is in progress

A rule that came from intents of which none is in progress, and that did not hold in the repository before, SHALL be later until `an-intent-is-in-progress` (`an-intents-state-steers-what-planning-plans`). A rule from no intent SHALL never be later for that. A rule with an intent in progress SHALL wait also where it was not judged, and whether or not an elaboration made it.

#### Scenario: No intent in progress

- **WHEN** each intent that a rule came from is done, canceled or only proposed
- **THEN** the rule is later until an intent is in progress, and nothing is started for it

#### Scenario: An intent in progress again

- **WHEN** an intent of a rule that was later is in progress
- **THEN** a run is started for the rule, also after another run in between marked another repository

#### Scenario: A rule that held before

- **WHEN** the intents of a rule are all done, and the rule held in one of the two repositories that it binds
- **THEN** a run is started for it in that one, and it is later in the other

#### Scenario: A rule that a person wrote and signed at a terminal

- **WHEN** a rule names an intent in progress, no elaboration made it, and it was not judged in the repository
- **THEN** a run is started for it

### Requirement: A caller says whether each rule was judged

A caller SHALL be able to give, for each rule and repository, whether the rule was judged there: `does-not-hold`, `holds` or `not-judged`. It SHALL then give the states of the rule's intents too. A rule judged not to hold SHALL stand as any other, and one judged to hold that nothing took SHALL be given as `no-work`. Where the caller does not say it, the rule SHALL be read as one that does not hold.

#### Scenario: A rule that was judged not to hold

- **WHEN** a rule names no intent and was judged not to hold in the repository
- **THEN** a run is started for it

#### Scenario: A rule that was judged to hold

- **WHEN** a rule was judged to hold in the repository, and no unit and no run took it
- **THEN** it is given as `no-work`, and nothing is started for it

#### Scenario: A caller that gives no judgment

- **WHEN** a rule names no intent, and the caller does not say whether it was judged
- **THEN** a run is started for it

### Requirement: A rule from no intent that was not judged waits for a member's ask

A rule from no intent that was not judged in a repository, and that is not known to have held there before, SHALL be later there until `a-member-asks`, also where it lost its unit by an approved plan. Nothing SHALL be started for it, and a member's ask plans it. Where a unit or a proposal keeps an ask from planning it, `until` SHALL say that first.

#### Scenario: A rule that nobody judged

- **WHEN** a rule names no intent and was not judged in the repository
- **THEN** it is later until a member asks, and nothing is started for it

#### Scenario: The ask of it

- **WHEN** a member asks for that rule, and the run of the ask goes on
- **THEN** the rule is given as `planning`, and as `failed` once that run failed

### Requirement: A rule older than the drive's broker waits for a member's ask

A caller SHALL be able to give, for each rule, `older_than_broker`: whether its yes is older than the drive's broker (`a-drives-broker-starts-by-itself-only-work-whose-yes-is-newer-than-the-broker`). Such a rule that nothing took SHALL be later until `a-member-asks`, also where an intent of it is in progress or it held before. Nothing SHALL be started by itself for it, and the run of a member's ask plans it.

#### Scenario: An old rule and a new one of one elaboration

- **WHEN** two rules of an elaboration are accepted, each with an intent in progress, and the yes of one is older than the broker
- **THEN** a run is started for the newer one alone, and the older one is later until a member asks

#### Scenario: The ask of an old rule

- **WHEN** a member asks for a rule older than the broker, and the run of the ask goes on
- **THEN** the rule is given as `planning`, and as `failed` once that run failed

#### Scenario: A caller that gives no age

- **WHEN** a caller does not give `older_than_broker`, as the command line, whose run is a member's own ask
- **THEN** the rule is read as one that is newer than the broker

### Requirement: What else keeps an old rule back is said first

Where an intent, a unit or a proposal keeps a run from planning a rule older than the drive's broker, `until` SHALL say that first. No rule that waits for its answer SHALL hold it back, since no answer starts anything for it.

#### Scenario: An old rule beside one that waits for its answer

- **WHEN** a rule is older than the broker, and a related rule waits for its answer
- **THEN** the rule is later until a member asks

#### Scenario: An old rule whose intent is done

- **WHEN** a rule is older than the broker, its intent is done, and it did not hold before
- **THEN** the rule is later until an intent of it is in progress

### Requirement: A send back older than the drive's broker starts no run by itself

A caller SHALL be able to give `older_than_broker` for each unit that is `sent-back`: whether the send back of its part is older than the broker. A rule that only such send backs name SHALL be later until `a-member-asks`, whatever the age of its yes. Where a newer send back names the rule too, that one starts its run, and the rule SHALL be later until `a-waiting-proposal-has-ended`.

#### Scenario: An old send back

- **WHEN** a part that names a rule was sent back before the drive got its broker, and no other unit names the rule
- **THEN** the rule is later until a member asks, and nothing is started for it

#### Scenario: A new send back of an old rule

- **WHEN** a part that names a rule older than the broker is sent back after the drive got its broker
- **THEN** the rule is later until that proposal has ended, and the run that the send back starts is not kept back

### Requirement: A rule waits for more answers a minute at most

A rule that waits SHALL be held back while a related rule waits for a member's answer, and until one minute after the last answer among them at the latest (`planning-waits-for-more-answers-a-minute-at-most`). The rule's own accept is such an answer, and so are a send back and a drop. Where no related rule waits for an answer, nothing SHALL hold the rule back.

#### Scenario: The first of three rules

- **WHEN** a member signed the first of three rules of a repository a second ago, and the other two wait for their answers
- **THEN** the first rule is held back by the other two until a minute after its accept, and nothing is started

#### Scenario: A rule that lies unanswered

- **WHEN** a rule was accepted an hour ago, and another rule of its repository lies unanswered
- **THEN** a run is started for the accepted rule

#### Scenario: No related rule that waits

- **WHEN** a rule was accepted a second ago, and no other rule of its repository or its elaboration waits for an answer
- **THEN** a run is started for the rule

#### Scenario: Three rules signed forty seconds apart

- **WHEN** a member signs three rules of a repository forty seconds apart, and a fourth still waits for its answer
- **THEN** one start holds the three, 140 seconds after the first accept

### Requirement: A related rule shares a repository or an elaboration

A related rule SHALL be one that covers a repository in which the rule waits, or that came of the same elaboration. A rule of the whole system SHALL count as one that covers every repository.

#### Scenario: A rule of the whole system that waits for its answer

- **WHEN** a rule of one repository was accepted a second ago, and a rule of the whole system waits for its answer
- **THEN** the accepted rule is held back

#### Scenario: A rule of the same elaboration in another repository

- **WHEN** a rule was accepted a second ago, and another rule of its elaboration, which covers another repository alone, waits for its answer
- **THEN** the accepted rule is held back

### Requirement: The function says until when a rule is held back

Where every rule that waits is held back and no run goes on, `start` SHALL be empty and `starts_at` SHALL give the first time at which one of them no longer is, so that a caller sets one timer. Each such rule SHALL then give `held`, with `by`, each related rule that waits for its answer, once and by its version, and `ends_at`, the end of its own minute (`each-wait-names-whom-or-what-it-waits-on`). In every other case neither SHALL be given.

#### Scenario: Two minutes that end apart

- **WHEN** the minutes of two rules of two repositories end at two times
- **THEN** `starts_at` is the earlier of the two, and each rule gives its own `ends_at`

#### Scenario: A minute that ends while a run goes on

- **WHEN** a planning run goes on, and the minute of a rule that waits is over
- **THEN** nothing is started, and neither `starts_at` nor `held` is given

### Requirement: A run that starts takes every rule that waits

Where one rule that waits is not held back, `start` SHALL hold every rule that waits, also one whose own minute is not over. A run that a part sent back or a member's ask starts SHALL wait for no minute: a rule that is held back is given as `waits`, and never as `later`, so that such a run takes it too.

#### Scenario: A rule held back beside one that starts

- **WHEN** a rule of one repository has a related rule that waits for its answer, and a rule of another repository has none
- **THEN** one start holds both rules

#### Scenario: A part sent back

- **WHEN** a sent-back part names a rule, and another rule of the repository is held back
- **THEN** the first is later until the proposal has ended, the second is given as `waits`, and the run that the send back starts is not kept back

### Requirement: A caller gives what waits for an answer and the answers

A caller SHALL be able to give `unanswered`, each version of a rule that waits for a member's answer; `answered`, each accept, send back and drop with the `at` of the signed answer; and `elaborations`, each elaboration that a rule came from with every rule that it proposed. The first two SHALL give what each rule binds. A version that was sent back, withdrawn or replaced waits for nobody, and a caller SHALL not give it as unanswered.

#### Scenario: A version that was withdrawn

- **WHEN** a rule was accepted a second ago, and the only other version of its elaboration was withdrawn
- **THEN** the caller gives nothing as unanswered, and a run is started for the rule

### Requirement: A caller gives the present time

A caller SHALL be able to give `asked_at`, the present time by its clock, and the function SHALL read no clock. Each time SHALL be RFC 3339 (`a-recorded-time-is-rfc-3339-in-a-field-named-at`). An answer ahead of `asked_at` SHALL count as one of `asked_at`. Where a caller gives no `asked_at`, or no answer among the related rules, nothing SHALL be held back.

#### Scenario: An answer ahead of the clock

- **WHEN** a rule's accept is five minutes ahead of the caller's clock, and a related rule waits for its answer
- **THEN** the rule is held back until one minute after the caller's present time

#### Scenario: A caller that gives no time

- **WHEN** a caller gives an accepted rule and a related one that waits for its answer, and no `asked_at`
- **THEN** a run is started for the accepted rule

### Requirement: What else keeps a rule back is said before the minute

Where an intent, a unit, a proposal or a missing ask keeps a run from planning a rule, the rule SHALL be later for that, and SHALL give no `held`. A rule whose run failed SHALL be given as failed.

#### Scenario: A started unit on another version

- **WHEN** a started unit rests on an older version of a rule, and a related rule waits for its answer
- **THEN** the rule waits and gives `held`, as any other rule that waits

#### Scenario: A unit that came back on another version

- **WHEN** a unit that came back names an older version of a rule, and a related rule waits for its answer
- **THEN** the rule is later until that unit has ended

### Requirement: A rule is later until a unit that came back has ended

A rule of which a unit of the repository names another version SHALL be later until `a-started-unit-has-ended`, where the unit came back and waits for a member's answer, and no unit that has started or waits for planning is behind the rule, whatever run or other unit took the rule. Where no intent of the rule is in progress either, `until` SHALL say that first. A queued unit SHALL leave the rule waiting where no proposal waits in the repository.

#### Scenario: A started unit on another version

- **WHEN** a started unit and one that came back are both on an older version of a rule
- **THEN** a run is started for the rule, and once the started unit is amended, the rule is later until the other has ended

#### Scenario: A unit that came back on another version

- **WHEN** a unit that came back names an older version of a rule
- **THEN** the rule is later until that unit has ended, and a run is started for it once the unit is merged or dropped

#### Scenario: A queued unit on another version

- **WHEN** a queued unit names an older version of a rule, and no proposal waits in the repository
- **THEN** a run is started for the rule

### Requirement: A rule is later until the proposal in its way has ended

Where a proposal waits in the repository, a rule that no started unit is behind SHALL be later until `a-waiting-proposal-has-ended` where a queued unit of the plan, or a unit that the proposal adds or changes, names another version of it. The proposal waits until it is approved, dropped or sent back whole. A rule that no such unit names SHALL wait. A caller that gives no repository of which a proposal waits SHALL get no rule as later for this.

#### Scenario: A queued unit on another version while a proposal waits

- **WHEN** a queued unit names an older version of a rule, and a proposal waits in its repository
- **THEN** the rule is later until that proposal has ended, and nothing is started for it

#### Scenario: A new rule while a proposal waits

- **WHEN** no unit names a rule at any version, and a proposal waits in its repository
- **THEN** a run is started for the rule

### Requirement: A rule that a part sent back names is later

A rule that a unit names which a waiting proposal adds or changes in a part whose send back stands SHALL be later until `a-waiting-proposal-has-ended`, unless another unit names it too, or each such send back is older than the drive's broker. That SHALL keep no run from starting that the send back itself starts.

#### Scenario: A part sent back that changes a unit

- **WHEN** a waiting proposal changes a queued unit to a rule's version, and that part is sent back
- **THEN** the rule is later until that proposal has ended

### Requirement: What a run leaves and what waits for later are one list

For each state of a unit on an older version of a due rule, and of the repository's proposal, the find SHALL leave the rule exactly where the function gives it as later once each started unit is answered for, and for the same reason. The exception is a rule that is later since a sent-back part touches its unit: the send back's run asks of the unit. The same SHALL hold for each state of the rule's intents. A member's ask plans a rule that is later until a member asks.

#### Scenario: Each state of a unit and of a proposal

- **WHEN** a unit on an older version is queued, started, came back, merged or dropped, with no proposal, one that waits, or one with a part sent back
- **THEN** the find and the function give one outcome

### Requirement: A repository that a run planned whole takes each rule accepted before

The function SHALL take, for each repository of each `v1.RepositoriesPlanned`, the entry of Boom's store that it gives, and for each rule the entry that accepted its version. A rule accepted at or before an entry to which its repository was planned SHALL be given as planned there, also where a run of it failed, unless a started unit is behind it. A rule accepted after it, and one whose entry the caller does not give, SHALL stand as the units and the runs leave it.

#### Scenario: A rule accepted at the entry and one after it

- **WHEN** a repository is planned to the entry 4725, and a rule of it was accepted in the entry 4725 and another in 4726
- **THEN** the first is planned, and a run is started for the second

#### Scenario: Another repository of a rule

- **WHEN** a rule binds two repositories, and one of them is planned to an entry after its accept
- **THEN** a run is started for the rule in the other alone

### Requirement: One script builds each of Rollway's modules for size

`crates/rules/build-wasm.sh` SHALL take the name of the crate that it builds and the folder that it writes, and SHALL be the one recipe of the module of Rollway's rules and of the brief's module. The brief's module SHALL hold no custom section.

#### Scenario: No custom section in the brief's module

- **WHEN** `brief:test` builds the module with `crates/rules/build-wasm.sh` and bun reads its bytes
- **THEN** the module holds no custom section

#### Scenario: The rules' module by the same script

- **WHEN** `rules:test` builds the rules' module with the script, naming `rollway-rules`
- **THEN** the module answers each case of the rules' tables as its snapshot holds

### Requirement: The flake gives the brief's module

The flake SHALL give `rollway-brief-wasm` for `aarch64-darwin`, `aarch64-linux` and `x86_64-linux`: the module and its bindings for a JavaScript host, `rollway_brief_bg.wasm` and `rollway_brief.js`, built by `crates/rules/build-wasm.sh` with the wasm-bindgen and the wasm-opt that `rollway-rules-wasm` builds with. It SHALL give no version, and as its `revision` the one that its system's `rollway` gives.

#### Scenario: Every system's brief module

- **WHEN** `nix:typecheck` evaluates the flake against no store
- **THEN** each of the three systems gives `rollway-brief-wasm` as a derivation that evaluates

#### Scenario: The brief module's build and revision

- **WHEN** `nix:test` evaluates the flake with a source whose `rev` is a commit
- **THEN** each system's `rollway-brief-wasm` gives that commit as its `revision`, and builds by running `crates/rules/build-wasm.sh` on `rollway-brief`, with the wasm-bindgen that `Cargo.lock` locks and the binaryen that `devenv.nix` asserts

### Requirement: A rule waits while a started unit is behind it

A started unit is behind a rule where it rests on another version of it, or on a claim that the rule supersedes. Such a rule SHALL wait in the unit's repository, also where another unit names it, a proposal waits, or the repository was planned to a later entry. A caller SHALL give the rules of a started unit as its amendments that were not refused leave them.

#### Scenario: A started unit on another version

- **WHEN** a started unit rests on an older version of a rule, with or without a proposal that waits in its repository
- **THEN** a run is started for the rule

#### Scenario: Another unit names the rule

- **WHEN** a queued unit names a rule's version, and a started unit rests on an older one
- **THEN** a run is started for the rule

#### Scenario: A unit that was amended

- **WHEN** a started unit's plan names an older version, and the caller gives it on the rule's version, as its amendment leaves it
- **THEN** the rule is planned, and nothing is started for it

### Requirement: A rule waits while a unit that waits for planning is behind it

A caller SHALL give a queued unit that waits for planning before it starts again as `waits-for-planning`, with the rules that the plan names. A rule that such a unit names at another version SHALL wait as one that a started unit is behind, also where a run took the rule before, but where no started unit is behind it, it SHALL be later until `a-waiting-proposal-has-ended` while a proposal waits in the repository.

#### Scenario: A unit that waits for planning

- **WHEN** a run wrote a plan with a rule, and a unit that is tried again waits for planning on an older version of it
- **THEN** a run is started for the rule, and while a proposal waits in the repository none is

### Requirement: A rule that supersedes another gives its name

A caller SHALL be able to give `supersedes` for a rule, the name of each claim that it took the place of. A unit that names such a claim, at any version, SHALL count as one on another version of the rule.

#### Scenario: A claim of another name

- **WHEN** a started unit rests on a claim, and an accepted rule of another name gives that claim in `supersedes`
- **THEN** a run is started for the rule

### Requirement: What needs a member still does with a started unit behind

A rule that a started unit is behind SHALL be given as planning while a run has it, as failed where the last run that had it failed or was dropped, and as later where no intent of it is in progress, where a part sent back names it, or where it needs a member's ask.

#### Scenario: A failed run

- **WHEN** a run that had a rule failed, and a started unit rests on an older version of it
- **THEN** the rule is given as failed, and nothing is started for it

#### Scenario: No intent in progress

- **WHEN** a started unit rests on an older version of a rule whose one intent is done
- **THEN** the rule is later until an intent is in progress

### Requirement: Two runs at most answer for a started unit by themselves

A rule that two or more runs took, and that a started unit is still behind, SHALL be later until `a-member-asks`. After one such run it SHALL wait again, so that planning answers once more for a refused amendment.

#### Scenario: One refused amendment

- **WHEN** one run wrote a plan with a rule, and a started unit is still behind the rule since its amendment was refused
- **THEN** a run is started for the rule

#### Scenario: Two refused amendments

- **WHEN** two runs wrote a plan with a rule, and a started unit is still behind it
- **THEN** the rule is later until a member asks, and nothing is started for it

### Requirement: The runs are counted since the newest unit that is behind

A caller SHALL be able to give `since` for a unit, when it started or, where it waits for planning, when it was tried again, and `began_at` for a run, both in RFC 3339. Of the runs that took a rule, those that began before the newest `since` of the units that planning answers for SHALL NOT count to the two. A run with no `began_at` SHALL count, and where none of those units gives `since` each run SHALL count.

#### Scenario: A third unit on the older version

- **WHEN** two runs took a rule, and a unit started on an older version of it since they began
- **THEN** a run is started for the rule

#### Scenario: A unit from before the runs

- **WHEN** two runs took a rule, and the units on an older version of it all started before them
- **THEN** the rule is later until a member asks

#### Scenario: A unit that came back beside one that was amended

- **WHEN** a started unit was amended to a rule's version, and another unit that names an older one came back
- **THEN** the rule is later until that unit has ended, and is not given as planned

### Requirement: A brief names the amendments that were refused

What is due and a brief SHALL be able to give `refused_amendments`, the id of each amendment that was refused, 32 lowercase hexadecimal digits each. The composition SHALL give them as it was given them. A brief with none SHALL read as one that names none, and an id of another form SHALL be refused in words that name the field.

#### Scenario: Two refused amendments

- **WHEN** what is due gives two ids in `refused_amendments`
- **THEN** the composed brief gives both, and its reader reads both

#### Scenario: An id of another form

- **WHEN** a brief gives an id of 31 digits
- **THEN** it is refused, and the words name `refused_amendments`

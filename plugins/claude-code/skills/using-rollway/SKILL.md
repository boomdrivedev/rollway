---
name: using-rollway
description: Read a drive's plan and its proposals with Rollway, propose bolts and units from a draft that names each by its name, set a bolt's promotion policy with your place, and ask for the work that a member asks for, and know which acts are a member's. Use before any `rollway` command, when a session reads a drive's plan or the proposals that need approval, when it proposes bolts or units, when a member asks for work in a repository, or when it sets a bolt's policy.
---

# Using Rollway

Rollway is the Boomdrive family's planning tool. It keeps each drive's
plan, and the proposals that change the plan. An agent reads the plan
and proposes. A member answers each proposal. This skill tells you how
to do your part, and which part is the member's.

## What Rollway keeps

A drive's plan is each repository's line of open bolts, with their
units, and the repository's units with no bolt. A bolt is a branch of
work with a goal. A unit is one change by one agent, in a bolt or in none.
A proposal changes the plan: it adds bolts and units, and it waits on a
member until the member answers it.

Each drive has its own store on the host. Each command takes its drive
from `--drive`, else from the variable `ROLLWAY_DRIVE`, each by the
drive's id or its name. Where neither names one, it takes the drive that
keeps the repository of the folder that it runs in, else the computer's
default drive.

The computer's `host.toml` files list its drives. Rollway refuses a drive
that none of them lists before it opens a store, and the refusal gives the
file to write and its lines. Give the person that file and those lines as
they stand, and write no `host.toml` yourself. The file says which drives
the computer keeps, and that is the person's choice.

Claims: `rollway-is-the-familys-planning-tool-and-keeps-the-plan-alone`,
`each-tool-keeps-its-own-store-for-each-drive`,
`rollway-takes-the-named-drive-else-its-repositorys-else-the-default`.

## How to read

| To read | Run |
|---|---|
| The plan whole: each repository's line of open bolts, each with its owner, its policy, its approved head, where its merge stands and its units, its units with no bolt, and the bolts that merged last | `rollway --json plan` |
| The plan at a glance, as a member reads it: how many units are done, at work and to come, what waits for the member with the command that answers each, and each unit by its title with where it stands, or who holds it, since when, until when and why | `rollway plan` |
| The done units, each with where it landed | `rollway plan --done` |
| The proposals that need approval, each with its parts, each with its owner and its state | `rollway proposals` |
| Every proposal, each answered one with its answer | `rollway proposals --all` |
| The sheet of one proposal: what it asks of a member, the intents that it is for, the bolts that wait by their names and how many are work already, its units by number, and how the member approves it, sends it back or drops it | `rollway show <id or prefix>` |
| Every word of it, with versions, ids, owners, changes, and each part with its answer | `rollway show <id or prefix> --full` |
| One unit whole: what its agent asks or why its merge came back, with the command that answers it, or the hold on it with its whole reason, its outcome, the intents that it is for with the command that reads each whole, its claims, its bolt with its goal, policy, approval and owner, the units beside it, what merged before it and what waits for it | `rollway show <name, id, title or the start of a title>` |

Add `--json` to any command for one JSON object that a program reads.
Read the plan with `--json`. Its text is for a member at a glance, so it
leaves out the names, the ids, the owners and the claims that you need.
The JSON of `rollway plan` and `rollway show` gives a repository's units
with no bolt as `no_bolt`.
Add `--drive <drive>` to read a drive that is not your session's.

Read the plan only through these commands. Never read the store's
files, and never read the forge in a loop to see how work stands.

Claims: `agents-read-work-through-the-tools`.

## How to propose

Write a draft, then give it to `rollway propose`. A draft is a JSON
object that names each bolt, unit and wait by its name. It never names
an id. Rollway gives each new bolt and unit its id. It finds each open
bolt and each wait in the plan by its name.

The draft's fields:

- `reasons`: a list, which you can leave out. Each reason is
  `{"why": <words>, "link": <words or null>}`. Give `link` always,
  `null` where there is none.
- `bolts`: the new bolts. Each is
  `{"repository": <owner/name>, "name": <name>, "goal": <words>}`.
  A `goal` may open with a title as `words` may, below. The sheet, the plan
  and the history of main name the bolt by that title, else by the whole goal.
- `units`: the new units, in a bolt or in none. Each is `{"repository",
  "bolt", "name", "kind", "words", "points"}`, with `claims` and
  `waits` too where they hold.
  - `bolt` is the name of a bolt of the draft in the same repository,
    else of one that the plan that waits for it makes, else of an open
    bolt of the plan there. `null` puts the unit in no bolt. Give `bolt`
    always.
  - `kind` is the unit's kind, such as `change` or `chore`. Rollway
    refuses a kind that flume says lands nothing in the repository. Where
    flume does not say, the unit is proposed, and `kinds_not_read` in the
    JSON names the kind and why.
  - `words` may open with a title: a line of 72 characters at most, then
    an empty line. The sheet that a member reads shows that title, else
    the unit's name, and the first two lines of the words after it. Of a
    unit whose words the proposal changes it shows the new words so and says
    that they are new, and `--full` shows both. Where the unit's
    agent needs to know something that nobody has said, open the words
    with a line `Missing: <one sentence>` for each such thing. The sheet
    shows it under the unit's title, always whole, and the unit's first stage asks
    for it before it plans or writes.
  - `points` is one of 1, 2, 3, 5, 8, 13, 21, 34, 55 and 89.
  - `claims` is a list of the claims, as `<name>@<version>`, that the
    unit makes hold.
  - `waits` is a list of the names of the units that this unit waits
    for: a unit of the draft in the same repository, else one that the
    plan that waits for it adds, else a queued or started unit of the plan
    there. The draft's name comes first. Each is
    in this unit's own bolt: outside it, a unit waits only for work that
    has landed. So put this unit into that open bolt, or propose it once
    that bolt has landed. A unit with no bolt can also wait for
    another of its repository with none that has not merged.
- `take_out`: a list, which you can leave out, of the units to take out
  of a plan that waits. Each is `{"repository", "name"}`.

Each name is in kebab case, such as `signed-answers`. The name of a new
bolt has five words at most, since each list and its branch show it whole:
Rollway refuses a longer one, and the goal says the rest. No two bolts and
no two units of one repository in a draft have one name. A new name
must not be the name of an open bolt, or of a queued or started unit,
of its repository.

An example draft across two repositories. It adds a new bolt with two
units to `boomdrivedev/rollway`, the second waiting for the first, and
a unit with no bolt to `boomdrivedev/flume`:

```json
{
  "reasons": [{"why": "asked", "link": "the move of the drive from crew"}],
  "bolts": [
    {
      "repository": "boomdrivedev/rollway",
      "name": "a-drive-plans-in-rollway",
      "goal": "Plan a drive in Rollway\n\nA drive plans with Rollway's commands."
    }
  ],
  "units": [
    {
      "repository": "boomdrivedev/rollway",
      "bolt": "a-drive-plans-in-rollway",
      "name": "rollways-commands",
      "kind": "change",
      "words": "An agent proposes, and a member answers.",
      "points": 5,
      "claims": ["a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom@f90647c2bdc1"]
    },
    {
      "repository": "boomdrivedev/rollway",
      "bolt": "a-drive-plans-in-rollway",
      "name": "signed-answers",
      "kind": "change",
      "words": "A member's key signs the answer.",
      "points": 3,
      "waits": ["rollways-commands"]
    },
    {
      "repository": "boomdrivedev/flume",
      "bolt": null,
      "name": "move-to-the-next-parser",
      "kind": "chore",
      "words": "",
      "points": 1
    }
  ]
}
```

Give the draft from a file, or on standard input:

```sh
rollway propose draft.json
rollway propose < draft.json
rollway propose --place <place id> draft.json
```

`--place` names the place that proposes, by its id of 32 lowercase
hexadecimal digits. Rollway answers each proposal that it made or joined,
with its id and its sheet.

A repository is in at most one plan that needs approval. A draft for a
repository of a plan that waits joins that plan: the sheet marks
its units as added, and the member's yes is for all of it. A draft can
name repositories of several plans, and what no plan covers makes a new one.
A name finds a unit or a bolt of the plan that waits by its name now, else by
the name that you gave it.

- To give a unit that you put in other words, claims, points or waits, give
  it again whole, under its name. It keeps its id, and the units that wait
  for it still do. A unit given as it stands changes nothing, so you can
  propose the same draft again.
- To take out a unit that you put in, name it in `take_out`. Such a draft
  still gives `bolts` and `units`, as empty lists where it adds nothing.
- You are the same proposer where `--place` gives the same place, or none
  both times. So give the same one each time. A unit of another proposer
  refuses the draft.
- What a member changed, renamed, moved or dropped stays as they left it. The
  rest of the draft is taken, and `left` names each such unit with `--json`,
  as the text does without it. Never propose it again under another name.
- A plan that waits keeps its own reasons and its bolts' goals. A draft's
  `reasons` count only for a new plan.
- A draft can't take out the last unit of a plan that waits. Give that unit
  other words, or tell the member that they can turn the plan down with the
  `rollway drop` that the refusal names. Never run it yourself.

Claims:
`an-agent-proposes-to-rollway-from-a-draft-that-names-bolts-and-units-by-name`,
`a-proposal-covers-one-or-more-repositories-and-each-bolt-belongs-to-one`,
`an-open-bolt-and-a-unit-in-work-have-their-own-name-in-their-repository`,
`a-units-points-are-a-fibonacci-number-from-1-to-89`,
`a-repository-is-in-at-most-one-waiting-proposal`.

## How to ask for work

`rollway ask` launches a planning run for one repository. The run plans
the work that makes the named claims hold there, and proposes it. Run it
only when a member asks for the work. Never ask for work of your own:
propose it from a draft.

```sh
rollway ask --no-wait <owner/name> <claim>...
```

Without `--no-wait` and `--json`, the command stays until the run's
proposal stands and prints its sheet, which can take minutes. The sheet
says why each unit goes where it goes, each rule with nothing to build,
what the member decides, and what Boom doesn't say yet. Where no rule needs
work there is no proposal: the command says `Nothing to build:` and why, for
each rule. Tell the member that. Only an ask that waits says it: `rollway
show` and `rollway plan` don't, and after `--no-wait` the reason stands in
`.rollway-planning/planned.json` of the run's place, as `nothing_to_build`.

One session on the larger model plans all new work of the run together,
over the whole plan: a unit goes into a bolt that waits, one in progress
or a new one. Where only the rule of a planned unit changed, a small
model says what becomes of the unit.

That session asks the member what only they can say, once and all at one
time, before it writes the plan. The run waits for the answers, which then
stand in the outcomes of the units. What the member leaves open the sheet
gives as missing.

- `<claim>` is the name of a decision or an invariant that Boom accepts
  for the repository, or its version, `<name>@<version>`. Name one or
  more. `boom query --repository <name>` gives them.
- `--folder <dir>` names the folder of the repository. Without it, the
  run's place is made in the host's clone that flume knows.
- `--kind <kind>` names a kind that a unit may name. Give it again for
  each kind. Without it, the kinds are those that flume says can run in
  the repository and land. Where flume would refuse one, the ask gives
  flume's words and launches nothing.
- `--recipient <recipient>` names who flume wakes for the run's ends.
  Without it, flume finds one, and else the launch names `rollway`.
- `--priority <number>` says how early flume gives the run an agent, the
  higher number first. Without it, the launch carries none.

Rollway answers with each claim at its version and the run's place. It
also says which of the claims are planned already, which an earlier run
found to need no work, and which another run plans now; `--json` gives
them as `already`. Tell the member all of it. The plan does not change until a member answers the
proposal that the run makes.

The run plans for the intents that the claims name in Boom, and the
proposal keeps them by version. Where every claim's intents are done or
canceled, or only proposed, Rollway launches nothing and says why.

Rollway refuses an ask that names a version that Boom does not accept, a
claim that does not stand for the repository, or a repository that Boom
does not register, and it gives the words of `boom` or `flume` where one
of them refuses.

Claims:
`a-member-asks-for-work-by-naming-a-repository-and-the-claims-to-make-hold`,
`rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run`,
`a-planning-launch-reads-the-drive-only-through-its-brief`.

## How to set a bolt's policy

A bolt's promotion policy is `auto` or `manual`. sluice lands an `auto`
bolt once its required checks pass. It lands a `manual` bolt only at a
head that a member's signed approval names. A bolt that no one set
takes its branch's policy.

Set a bolt's policy with your place:

```sh
rollway bolt policy <bolt> manual --place <place id>
```

- `<bolt>` is the bolt's id, or the name of an open bolt. Where open
  bolts of two repositories have that name, add
  `--repository <owner/name>`.
- `--place` names your place, by its id of 32 lowercase hexadecimal
  digits. Always give it. Without it, Rollway reads a member from the
  key that timber names on the computer, and you are not that member.
- `manual` only adds a wait for a member's approval. No key signs it.
  Where the bolt's merge is asked for on a drive with no cloud, it also
  takes the ask back. The answer says whether that came in time, and its
  JSON gives `merge` with `taken_back`.
- A manual bolt keeps its policy. Rollway refuses any policy for it
  under the rule `bolt-manual`. Rollway refuses `auto` for an auto
  bolt under `policy-unchanged`, and a policy for a closed bolt under
  `bolt-not-open`.

`rollway --json plan` gives each open bolt's `policy`: `auto`, `manual`, or
null, under which the bolt takes its branch's policy.

Claims:
`a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed`,
`who-signed-is-read-from-the-key`,
`an-open-bolt-and-a-unit-in-work-have-their-own-name-in-their-repository`.

## What a refusal says

Rollway's rules judge each act against the plan and its proposals as
they stand. They take the act whole, or they refuse it. A refused
command writes nothing and exits 1.

Without `--json`, the refusal is on standard error: the rule, its
words, and each change that it offers, in order. With `--json`, each
error is one object, `error`, on standard output:

```json
{"error": {"kind": "refused", "message": "...", "next": ["rollway plan"], "rule": "wait-across-bolts", "offer": [{"act": "move", "unit": "...", "bolt": "..."}]}}
```

Read `kind` first. Then read `message`, which says why, and run the
commands in `next`, which show what the error is about. `next` is empty
where no command helps.

- `refused`: Rollway's rules do not take the act. This kind alone has
  `rule` and `offer`, the changes that the rules offer. Change your draft
  by them, and propose again.
- `invalid_input`: something that you gave does not read, or is not of
  its form, such as a draft or a place's id. Correct it, and run the
  command again.
- `not_found`: nothing has the name or the id that you gave. Look it up
  with the command in `next`.
- `ambiguous`: several have the name that you gave, or you named none of
  several. Say which one: more of the id, `--repository` or `--part`.
- `conflict`: the answers of a planning run clash. `clashes` holds each
  clash, and the command exits 3.
- `failed`: anything else, such as a store, a key or another program.
  Read `message`.

Take a `kind` that is not in this list as an error, and read its
`message`. A command line that Rollway does not understand prints its
usage as text and exits 2, with `--json` too.

Claims: `rollways-rules-judge-each-act-against-the-plan-as-it-stands`,
`every-tool-prints-an-error-in-one-json-form`.

A line that begins `Not judged:` means that Rollway cannot read whose key
signed an act, so the act neither counts nor is passed over. The plan is shown as
the member gave it, and each write is refused with why and what to do.
Do that, or tell the person. Never propose the work again.

## The acts that are a member's

`rollway approve`, `rollway send-back` and `rollway drop` answer one
part of a waiting proposal. A proposal has one part for each owner of
the intents that its work comes from. A bolt becomes work as soon as each
part that it is in has a yes for it, and the rest of the proposal waits on.
`rollway approve --only <bolt>`, given once for each bolt, approves those bolts
alone, by the names that the sheet gives, and `rollway send-back` and
`rollway drop` take no `--only`. It is a member's act as every yes is. It is
refused where a named bolt waits for one that it leaves out. A unit with no
bolt goes with a yes to the whole part. Each command takes the proposal by its id or a prefix
of it, or with none the one that waits, `--part <member>` for the part of that owner, or `--part none`
for the part of no owner, where the proposal has several parts,
`--notes` for the answer's notes, and `--key` for the member's key
file, else the key that timber names signs. The member's own key signs
each answer: a security key with a touch, and a plain SSH key, which a
computer's own ledger takes, with none. So a command that needs no touch
is a member's act all the same, and never yours.
`rollway proposals` gives each proposal's parts, and `rollway show
--full` gives each part with its answer. With `--full` each command
prints the full sheet before the key signs: each claim by its version, the
ids and the changes.

`rollway approve --bolt <bolt>` approves one head of a bolt whose
policy is not `auto`. `--artifact <commit>` names the head by its full
commit id. Without it, the head is the commit where the bolt's
branch stands now, as flume gives it. The approval lets that commit through, and no
other. The member's own key signs it, and Rollway reads the member
from that key.

`rollway start <kind> <owner/name> "<words>"` starts one unit
from words, in the open bolt that `--bolt` names or in no bolt. A start is
a person's act: their key signs it once, and the unit starts at once. In an agent's session, one with a place, the same command
only proposes the unit, and as a draft does it joins the plan that waits for
the repository, where one waits. It asks no key and starts nothing, and it answers
the proposal's id, its sheet and, in `next`, the `rollway approve` that a
person runs. You can run it there to propose one unit, with
`--place <place id>` where you know your place's id. Never take the place
out of your session's variables to make it start. Tell the member what
waits.

An agent never runs `rollway approve`, `rollway send-back` or
`rollway drop`. When a proposal waits, tell the
member its id, its parts' owners, and that `rollway show <id>` gives
its sheet. Where several bolts wait, `bolts_waiting` of its JSON names them,
and the member can approve some of them with `--only`. When a
manual bolt needs approval, tell the member the bolt's name and
its head, and that `rollway show <unit>` of a unit of the bolt gives the head
that is approved.

Claims:
`a-members-answer-in-rollway-is-signed-on-the-host-with-their-own-key`,
`a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom`,
`a-proposal-takes-a-yes-for-each-owners-part`,
`a-bolts-landing-policy-is-auto-or-manual-and-its-approval-is-signed`,
`every-approval-is-signed-with-its-approvers-passkey`,
`an-approval-lets-through-only-the-artifact-it-names`.

## How the plan's units run

On a drive with no cloud, `rollway run` runs the plan's units through
flume. One call is one pass:

1. It reads the launches and ends that flume's store holds since the last
   pass, and records the end of each unit's launch, and of each bolt's that
   ended with nothing merged.
2. It closes in the plan each bolt that has merged.
3. It starts each new bolt: it writes the start into the plan, with the id
   of the launch, and then asks flume for the bolt's place by that id. The
   place makes the bolt's branch. Where a bolt has started and flume does
   not hold its launch, the pass asks again by the same id.
4. It asks flume again for the launch of each started unit that flume
   does not hold, by the same id.
5. It starts each unit whose turn has come: it writes the start into the
   plan, with the id of the launch, and then asks flume for that launch by
   the id. A unit's turn comes once each unit that it waits for has merged
   into its own bolt or has landed, while its bolt has a branch.
   What was approved first starts first, over all repositories.
   Nothing starts from an approval that does not verify: the pass names
   the unit or the bolt, with why and what to do.
6. It asks for the merge of each bolt whose units have ended, and reads
   flume's store again.

So a unit can read as started while flume has no launch of it yet, but
only where flume did not run or gave no answer. The answer names it as
not started, with why, and each later pass asks for the same launch
again. The same holds of a bolt. A unit or a bolt whose launch flume
refuses comes back. A place that a person launched by hand under a bolt's
name is not the bolt's: flume then refuses the bolt's own launch, and the
bolt comes back with flume's words, which name that place. A place that
somebody launched by hand under a unit's name is not the unit's.

A bolt's unit starts from the bolt's branch, `bolt/<name>`, and a unit
with no bolt from its repository's default branch.
`--recipient <recipient>` names who flume wakes for the ends of the
places. Without it, flume finds one, and else the launch names
`rollway`. `--priority <number>` says how early flume gives each place an
agent, the higher number first. The number is the person's to name: without
it a launch carries none. A run that is at work already does not take it.
`rollway plan --json` gives the one that each unit was launched with.

An approval, a retry and a drop write their event and start no run. The
computer's resident, `rollway host`, hears of the event at once and starts the
drive's run, which goes on until nothing of the plan is left to run and
each bolt is on its repository's branch. Two commands take an ask to main:
`rollway ask` and `rollway approve`. A run at work takes up a later approval by
itself. So never start `rollway run --follow` to have work done: it only shows it.

In a terminal the approval stays open as a window: it prints each change of
a unit under the unit's title until the run ends. Ctrl-C ends the window alone, and the
work goes on. With `--json`, or with no terminal, the approval returns once
a run has read the approval, or after 30 seconds: `starts` counts the units that
start now, `from_before` names those of them that were approved earlier, and
`next` names the command that shows the work or starts it. `not_begun` is there
for one of two reasons:

- `no rollway host runs`: nothing started, `starts` is 0 and `next` is
  `rollway host`. The approval stands. Tell the member the command, and start
  none yourself.
- `no run has said yet that it read the approval`: `starts` is null, since the
  work can have started all the same. Look with `rollway plan`.

`rollway run --follow` shows the drive's run, and makes no pass. Read it with `--json`, which
gives each change as one object on a line. Its text is for a member, so in a
terminal with color it leaves out the stages and the names. It says what needs
a person with the command that answers it. It says of a place on hold who
holds it, since when, until when and why, and its `command` is then `null`:
tell the member nothing to answer, and start nothing on that place yourself.
Ctrl-C ends the watching alone. Where nothing runs and work is left, it says why,
gives the command that helps, and exits 1. `--recipient` and `--priority` change
nothing there, and it says so. While a run is at work, `rollway run` makes no
pass either and answers `at_work: true`.

With no resident, `rollway proposals` and `rollway approve` say first where
approved work is left and nothing runs it, and since when, with `rollway host` as
what to do, and `rollway plan` says it first of what waits for the member. The JSON of the plan, the status and the proposals gives
`run`: whether a run is `at_work`, since when none is (`since_at`), how
many units are `with_turn` and `started`, how many bolts are to merge
(`merges`), `next`, and `resident`. Where `resident` is null and `next` is
`rollway host`, tell the member that nothing runs the work and that this command
starts it. Start none yourself.

`rollway host` is the computer's resident. The computer's service starts it, as
`rollway host --managed`, and where no service does, commands start it by
themselves. A command of a newer version also replaces an older one by itself. Start
none yourself, and end none. Where a line on standard error says to update the
service, or to look at it, or that the service starts `rollway host` and none answers
now, tell the member, and start none yourself, though the line gives the command.
`No rollway host runs` on a read asks nothing of you: the next command that changes
something starts one. The resident starts the run of each
drive with no cloud that has work due, at once at an answer or at the end of a unit,
and within a minute otherwise. It holds each drive's store, and your commands read
and write through it by themselves: there is
nothing to name or to start. The refusal `another process holds rollway_<drive>`
means that a process other than a resident that answers kept the store for the
whole wait, such as another command. The command then wrote nothing, so run it
again, and end no process for it. Where the refusal says first that nobody knows
yet whether the store took your event, look with `rollway show` before you repeat
it. Where it stays so, tell the member.
Where it runs, `resident` is an object, `next` is empty and no command says that
nothing runs. Start no run then, and no `rollway host` yourself: the work goes on
by itself, and `rollway run --follow` is for a member who wants to see it. Where the drive's run ends
soon each time, `resident` says since when (`since_at`), why (`why`) and when the
next try is (`next_at`), which is null where a `host.toml` that `why` names has to
read first. Mend that cause where it is yours to mend, or tell the member.

The run belongs to the drive, so a question of one of its agents goes to no
window. `rollway plan` says that an agent asks, `rollway show <unit>` gives the
question whole with the command that answers it, and `rollway --json plan`
gives both as a unit's `asks`. A unit that somebody holds on purpose reads
`held`, with who placed the hold, since when, until when and why, and is
`hold` in the JSON of a unit and of a follow's record, null where nobody holds
it. It asks nothing of the member, so its `asks` is empty: bring them no
question of it. `rollway show <unit>` gives the whole reason and names the
command that lets the hold go. That starts the work, so leave it to who placed
the hold. A question that names a role reads `asks <role>` and does not wait
for the member. A record with `known_since_at` is what a run last found, as
flume is slow now: read how the place stands before you answer it.

A unit whose place landed, or had nothing left to do, is merged. One
whose place was dropped or whose launch was refused came back: its bolt
and what waits for it wait until someone answers. `rollway status` gives
each first, with its words and two commands. `rollway retry <unit>`, with
`--words "<what to do otherwise>"`, tries it again, and you may run it with
your place. `rollway drop --unit <unit>` is the member's alone, as their
key signs it. On a drive with no cloud it also takes a started unit out of
the plan whose launch flume never confirmed: the one drop takes the launch
back too, and a place that flume makes for it later is dropped by the next
run. A unit whose place flume holds needs `flume drop <place>` first: that
ends the place, and the unit then comes back. A bolt whose own launch was refused, or whose place was
dropped, came back too: its units wait on with it, and its two answers,
`rollway retry --bolt <bolt>` and `rollway drop --bolt <bolt>`, are the
member's alone. A bolt whose merge failed stands there in the same way, and
its answer is the member's.

The answer names each unit started, merged and back. It names each
unit that did not start for another reason, with why, and the next pass
asks for it again where it has started in the plan or is still due. It names each record that Rollway could not record, with
why. Read those words before you run it again: no unit of a bolt starts
until flume has made the bolt's place. A bolt whose kind no lock records
comes back: a person first runs
`flume kinds lock --host rollway/plan@9 rollway/bolt@1`, and a member's
`rollway retry --bolt <bolt>` then starts it. No pass starts it before that. A
unit whose own kind no lock records comes back, with the command that locks
the kind in its words. No pass starts it by itself after that: once a person
has locked the kind, `rollway retry <unit>` starts it again.

Where a claim changes while a unit's agent works, planning writes an
amendment for that attempt, and no member's yes is asked for it. It gives the
unit's words and what to change, or says that the work stays as it is. The
answer of `rollway ask` names each such unit in `planned.amended`, and in
`planned.left` each that changed while the run went on, whose rules wait for
another run. Planning never splits, cancels or moves a unit that has started:
where one needs that, the planning run asks the member, who ends the unit's
place in Flume first. Where an amendment is refused for `follows`, `claims` or
`made_by`, the claim waits again. Where it is refused for `landed` or `ended`, the
claim does not wait for it. A unit that came back after a try with an amendment
and is tried again then `waits for planning`, whether or not its place took the
amendment: it starts by itself once an approved plan rests on the rule as it
stands. Do not try it again. Its line in `rollway plan` gives the `rollway ask` that has
planning answer, also where no intent of the rule is in progress. On a
drive with the cloud one more run answers for the unit by itself, and after that
a member asks. On a drive with no cloud a member's next ask answers for it: its
brief names each refused amendment in `refused_amendments`. Where the store does
not read, the ask names none and says why, in JSON as `refused_unread`.

Each queued unit `waits for planning` in the same way once another version took the
place of one that it names, also where it never started and where another rule
superseded its own: `waits_for_planning` is true in the JSON of `rollway plan`,
`status` and `show`. Nobody tries such a unit again. Its line gives the
`rollway ask`, which a member gives, and it starts by itself once an approved plan
rests on the rule as it stands. No unit with a rule starts while Boom on this
computer does not say which version is in force: its line says that it
`waits for Boom`, and `rules_unread` beside `waits_for_planning` holds Boom's words, else null.
See to it that `boom show <rule>` answers. The next pass then starts the unit.

A pass judges each after its launches and hands a
good one to flume, which gives it to the agent. The JSON of `rollway run` and
of `rollway status` lists each that the place had not taken as `amendments`,
with its `amendment_id`, `launch`, `answer`, `reason` and `words`:

- `handed_over`: flume keeps it. The words say where the work is in the merge
  queue already, and can land without it.
- `waits`: the words name what it waits for: the unit's place, which is not
  there before flume took the launch that the unit's start names, the accept of a
  claim, an earlier amendment, or what did not read. The next pass judges it
  again, and the resident's run makes one within about a minute.
- `refused`: it never goes to the agent, for one reason of five. `landed` and
  `ended`: the work is over. `follows`: it does not follow the last amendment
  that the place took. `claims`: a claim of it is not in force by a member's
  accept, or replaces no version that the unit rests on. `made_by`: no planning
  run of the drive made it.
- `not_kept`: flume found a fault in the amendment itself, which `reason`
  names, and the amendments after it go on.
- `due`, in the status alone: the next pass asks flume to keep it. One that
  flume does not keep stays `due` there, since the status asks flume to keep
  nothing.

A drive with no cloud keeps no record of a refusal. Each pass and
`rollway status` judge the amendment again and give the same answer while no
record changed, also after flume removed the place. On a drive with the cloud
the broker answers, and the status gives `amendments` as null. The broker
judges none of the earlier ones again when a drive joins an account.

Rollway refuses `rollway run` on a drive with the cloud, where the
cloud's broker runs the units. A planning run never runs it.

Claims: `rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci`,
`each-drive-has-one-broker-that-hands-its-work-to-its-machines`,
`a-changed-claim-reaches-work-in-flight-as-an-amendment`,
`a-unit-starts-in-the-plan-before-its-launch-is-asked-for`,
`a-launch-belongs-to-the-unit-whose-start-names-its-id`,
`flume-never-names-a-bolt`, `a-reader-keeps-its-own-position`,
`a-planning-launch-reads-the-drive-only-through-its-brief`.

## What a kind runs

`rollway planning find <brief>` and `rollway planning change <brief>`
are the command stages of the flume kind `rollway/plan@9`, as `walk` and
`propose` are of the versions before it. Each takes its drive
from its brief. A planning run's launch runs them. An agent never runs
them by hand.

Claims: `a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets`,
`a-planning-run-takes-booms-part-of-its-brief-from-its-launch`.

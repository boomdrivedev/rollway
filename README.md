# Rollway

Rollway is the Boomdrive family's planning tool. It turns the claims
that a member accepts in Boom into bolts and units, and keeps the plan
alone, in its own store for each drive: a planning run puts each
proposed change to the plan to the members, in one part for each owner
of the intents that its work comes from, a member approves each part, or
some of its bolts with `--only`, sends it back or drops it, and Rollway
records each approval, signed by the member's key, linking each unit to the
claims that it makes hold. A bolt becomes work as soon as each part that it
is in has a yes for it, while the rest of the proposal waits. It
runs on each host as a command line, and in the cloud as its store's
copy and the page's rules, with one library of rules for both, and
never in a repository's CI. Boom's narrative
`rollway-the-familys-planning-tool` explains the design, with the
claims that it includes, and the code follows those claims.

## What Rollway does

`rollway` asks for work that a member names, reads a drive's plan and its
proposals, takes an agent's proposal, and records each member's signed
answer. With `--json` a command answers with one JSON object. Each command
takes the first drive that one of these gives:

1. `--drive`, by the drive's id or its name.
2. The variable `ROLLWAY_DRIVE`, by either too.
3. The repository of the folder that the command runs in, by git's remote
   `origin`: the drive that keeps it.
4. The computer's default drive.

| Command | What it does |
|---|---|
| `rollway ask <owner/name> <claim>...` | A member's ask for work in one repository: it launches a planning run through flume for the claims to make hold there, and waits for its proposal; `--no-wait` answers at once |
| `rollway start <kind> <owner/name> "<words>"` | One unit of any kind that flume knows, from a person's words: their key signs it once, it starts at once, and the command follows it; `--bolt <bolt>` puts it in an open bolt |
| `rollway plan` | Each repository's line of open bolts, each with its owner, its policy, its approved head and its units, and the repository's units with no bolt, with what a unit's agent asks and the command that answers it; what has waited for over ten minutes, the longest first, with since when and for what, and each started unit as at work, as waiting for a free seat or the merge queue, or as not known; it says first of what waits for you where nothing runs the plan's work |
| `rollway propose [<draft>]` | An agent's proposal, from a draft in a file or on standard input that names each bolt, unit and wait by its name. A draft for a repository whose plan needs approval joins the plan that waits, rewords or takes out units of its own there, and leaves what you changed |
| `rollway proposals [--all]` | The proposals that need approval, or every proposal, each answered one with its answer, and each proposal's parts, each with its owner and its state |
| `rollway show [<proposal>]` | The sheet of one proposal, by its id or a prefix of it, else of the one that waits: the question that it asks you with the points and why, the intents that the work serves, the bolts that wait, each by its name with its units, what it waits for and its owners, and how many are work already, then each repository's bolts by their goals and their units by number, each with what is missing, two lines of its words, what else the proposal changes of it, its rules by name and the units that it comes after, what goes to main by itself, what agents added, changed or took out since the plan was made, with several owners each part and its answer, and last how to approve it, send it back or drop it. `--full` gives every word, those of before a change too, each claim's version and statement, the ids and names, each bolt's owner, the changes, and each answer with its key, whose signature it checks |
| `rollway show <unit>` | What one unit of the plan is part of, the unit by its id, its name or a prefix of its id: its outcome, its claims, its bolt with its goal, the units beside it with their state and what each started one waits for, what merged before it and what waits for it, what it waits for itself and since when, and of a started one what its agent asks |
| `rollway approve [<proposal>]`, `send-back [<proposal>]`, `drop [<proposal>]` | A member's answer to one part of a waiting proposal, the one that waits where none is named, the part named with `--part <member>`, or `--part none` for the part of no owner, where the proposal has several, signed on the host by their own key. The command prints the sheet before the key signs, and with `--full` every word of it; its end says what the touch of the key gives, and that Ctrl-C changes nothing. `rollway approve --only <bolt>`, given once for each bolt, approves those bolts alone, each by its name on the sheet: they become work at once where each owner's part that they are in has a yes, and the other bolts wait. It is a member's act as every yes is, with one signature for each part that it answers. On a drive with no cloud, `rollway host` starts the work that an answer makes at once |
| `rollway status` | What needs a person first: each unit and each bolt that came back, a bolt whose place was dropped among them, with how it ended and the two commands that answer it, and each bolt whose merge failed; then what has waited for over ten minutes, the longest first, as `waited`, with since when and for what; then each started unit as `runs`, `waits` or `not known`, and what is queued in the order in which it starts, what you approved first before the rest; then the next open milestone, with how many of its targets are left; then each amendment that no place took, with its answer |
| `rollway milestones` | The drive's milestones, the open ones in their order and then the reached ones with the day, each with its sentence and its targets: `met`, `left`, `no work planned` or `not known`, with why. A target names each unit of its claim that a member dropped. "Not known" means that no record on this computer says whether the place of the target holds its work, that planning has not said whether another repository needs work for it, or that nobody on this computer can judge an amendment that would have a unit count, and never that the target is not met |
| `rollway milestone make <file>`, `describe <milestone>`, `move <milestone>`, `drop <milestone>`, `end <milestone> [<words>]` | A person's changes of the drive's milestones, each command signed once by their own key: `make` takes a file that makes and changes several at once, `describe` takes `--name`, `--says` and `--targets <file>`, `move` takes `--after <milestone>` or `--first`, and `end` ends a target in words that names them. The command says in plain words what it changes before the key signs, and then gives the milestones in their order. An agent's session signs none |
| `rollway retry <unit>`, `retry --bolt <bolt>` | Tries a unit again that came back, by a member, or by an agent with `--place`, or a bolt that came back, by a member alone; `--words` says something for the next try |
| `rollway drop --unit <unit>`, `drop --bolt <bolt>` | Takes work that is queued or came back out of the plan, with each unit that goes with it and each bolt that this leaves empty, signed by a member's own key, and the answer names them. A bolt whose merge is asked for has the ask taken back first, and the answer says whether that came in time; a drop that is refused after that says what became of the ask. On a drive with no cloud it also takes out a started unit whose launch flume never confirmed: the same drop takes the launch back, and the next run has flume drop a place that comes later. A started unit whose place flume holds needs `flume drop` first, which ends the place, and the unit then comes back |
| `rollway approve --bolt <bolt>` | A member's approval of one head of a bolt, signed by their own key: the commit of `--artifact`, else the commit where the bolt's branch stands now, as flume gives it; on a drive with no cloud, `rollway host` then starts the bolt's merge at once |
| `rollway bolt policy <bolt> auto\|manual` | A bolt's promotion policy, set by a member, or by an agent with `--place`; `manual` takes back an ask for the bolt's merge that stands, on a drive with no cloud |
| `rollway run [--recipient <recipient>] [--priority <number>]` | One pass over a drive with no cloud, by hand: it records the end of each unit's launch from flume's store, writes the start of each unit whose turn has come and whose approval verifies into the plan, and then asks flume for the unit's launch by the id that the start names. A unit whose launch flume does not hold yet stays started, and each later pass asks for the same launch again; one whose launch flume refuses comes back, also where flume is too old for the launch or no lock records the kind. The launch of a unit names each of its claims to flume, which gives their text to the stages that ask for it |
| `rollway run --follow` | Shows the work of a drive with no cloud until nothing of the plan is left to run, with what changes of each unit: in a terminal with color under the unit's title, with the time of day, else each change begins with one word of what happened and wraps at the width; `--json` gives one on each line. It shows the lines of the run that `rollway host` started, makes no pass and starts nothing, and Ctrl-C ends the watching alone. Where nothing runs, it says why and ends, and gives `rollway host` where that starts the work |
| `rollway host` | The computer's resident, which the computer's service starts with `--managed`, and on a computer with no such service the first command that changes something: it holds the store of each drive of the computer and serves it to the commands on `host.sock`. It looks at each drive with no cloud at once at an answer and at the end of a unit, and each minute still, and starts the run of each that has something due and no run: nothing else starts a run that goes on by itself. It takes no `--drive`, and a signal ends it with the runs that it started |
| `rollway planning find <brief>`, `change <brief>` | The two command stages of a planning run, the flume kind `rollway/plan@9`, each on the brief that its launch gives: the first sorts what is due and writes it whole with the whole plan and the kinds that `flume` can run there, the second checks what the run's models wrote, proposes it, and writes an amendment for each unit that has started and that a changed rule left behind. `walk` and `propose` are those of the versions before it |

**The file of milestones.** `rollway milestone make next.toml` reads a file
that you write:

```toml
[[milestones]]
name    = "sign-in-by-code"
says    = "A person signs in with a code"
first   = true
targets = [
  { claim = "a-person-signs-in-with-a-code@1f0c", on = "client/stable" },
  { claim = "the-api-gives-one-code-per-sign-in@77ab", on = "api/production", repository = "acme/api" },
  { claim = "the-mail-is-sent@5d0c", repository = "acme/mail", component = "mail", channel = "stable" },
  { words = "The sender's address is confirmed", by = "me" },
]

[[changes]]
milestone = "codes-by-message"
name      = "codes-by-mail"
says      = "A person gets the code by mail"
targets   = [{ claim = "a-code-comes-by-mail@0a1b", on = "client/stable" }]
after     = "sign-in-by-code"

[[changes]]
milestone = "titles-on-each-screen"
drop      = true
```

Each `[[milestones]]` makes one, and each `[[changes]]` changes one that
stands, of which it gives only what is new; its `targets` are the whole list
from now on. A `claim` is at its accepted version, whole or its first 4 digits
or more. `on` is a component and its channel or installation, which Rollway
looks for with timber in each repository that Boom registers, or in the
`repository` that the target names. A target with `repository`, `component`
and `channel` or `installation` in place of `on` is taken as it is written.
`by` is the member who ends a target in words, and `me` is you. `first` puts
the milestone first in the order, and `after` puts it after another one, of
the file or of the drive. With neither, the file's first one comes last in the
order and each other one after the one before it. The file of
`describe --targets` holds `targets` alone.

**The rules.** `rollway-rules` judges each act against the plan, its
proposals, each intent's next elaboration and each bolt's owner as they
stand. It takes
the act whole, or it refuses it, and the command writes nothing and
exits 1 with an error of kind `refused`, whose `message` says why, whose
`rule` names the rule, and whose `offer` holds the changes that the rules
offer ([Errors and exit codes](#errors-and-exit-codes)).
The command line runs it for the machine, and it builds for
`wasm32-unknown-unknown`, for the page and the cloud to run: a module
built for size by `crates/rules/build-wasm.sh`, whose `judge` takes and
gives JSON text, and which bun holds to the machine's answers. Beside
`judge`, it gives `proposed`, every proposal of a standing with its
repositories and its state as its changes leave the plan, and
`part_standings`, where each part of each
proposal stands, and `since_made`, what came into each waiting proposal
since it was made, each as JSON text, for a materializer that folds each
event, `owners`, the member whose signed approval put the intent of each
proposal and of each of its parts in progress, and `due`, what is due of a plan: a bolt's place, a unit, or a
bolt's merge, and `unit_brief`, the text that a unit's launch carries:
the unit's words, its claims and its bolt's name, then the path by which
its agent learns the rest from Rollway, Boom and the code.

**The brief.** `rollway-brief` composes the brief of each planning run
from what is due, as JSON text of at most 16,384 characters, the most
that a launch's parameters hold, and reads it for the run. The command
line runs it for the machine, and it builds for `wasm32-unknown-unknown`,
for the cloud to run: a module built for size by the same
`crates/rules/build-wasm.sh`, whose `compose` and `read` take and give
JSON text, and which bun holds to the machine's answers.

**An ask.** `rollway ask` works on a drive with no cloud. It takes each
decision or invariant that it is given at the version that `boom`
accepts for the repository, composes the brief, and asks `flume` to
launch the kind `rollway/plan` in the host's clone of the repository, or
in the folder that `--folder` names. `--kind`, given once for each, names
the kinds that a unit may name, else they are each kind that `flume` says
can run in the repository and land. Where a kind can't, the ask gives
`flume`'s words and launches nothing. It runs the
`boom` and the `flume` on `PATH`. On the drive `local` it names no drive
to `boom`, which answers from the drive that it reads by default. It then waits, with a line for each
stage of the planning run, until the run's proposal stands, and prints
its sheet, with why each unit goes where it goes, each rule with nothing
to build, and what Boom doesn't say yet. Where no rule needs work, it says
`Nothing to build:` and why. `--no-wait` and `--json` answer with the place that flume made.
Each ask also says which of its claims are planned already, which an
earlier planning run on the host found to need no work, and which another
run plans now. It launches its run all the same, and makes no store where
the drive has none:

```console
$ rollway ask --no-wait boomdrivedev/trial-repo the-greeting-names-its-reader
asked for work in boomdrivedev/trial-repo, to make hold:
  the-greeting-names-its-reader@3a91c0d2e8f4
launched rollway/plan@9 at /home/ada/.local/share/flume/places/16cfdf387d4e/plan--ask-7c1e09b4, place 5e0b7a4c1d92f8365e0b7a4c1d92f836
```

flume launches the kind at the version that the repository's lock or the
host's records. Where neither does, the ask is refused and gives the
command that locks it and the kind of a bolt's place,
`flume kinds lock --host rollway/plan@9 rollway/bolt@1`.

**From an ask to main, by hand.** On a drive with no cloud, two commands
take an ask to main, with no id to copy:

```sh
rollway ask <owner/name> <claim>...
rollway approve
```

The approval is written into the plan, and `rollway host` starts the drive's
run at once. The answer says when it was signed and how many units start now:

```console
$ rollway approve
Approved, signed at 3:51 PM. 3 units start now.
```

In a terminal, `rollway approve` then stays open as a window on the run: it
prints the run's lines until the run ends, under each unit's title with the time
of day, and its last line counts how many agents work and how many ask you.
Ctrl-C or a closed window ends the window alone, and the work goes on. With
`--json`, or where standard output is no terminal, the command returns once a
run has read the approval, or after 30 seconds, and names
`rollway run --follow`, which opens a window again. Where no resident runs and
none can start, the answer says that nothing started and gives `Start it: rollway host`.
The approval stands, so nobody signs it again.

The run makes each new bolt's branch, by a place of the kind
`rollway/bolt`, starts each unit once its turn comes, asks for the bolt's
merge once its units have merged, and ends once the bolt is on main.
It writes the bolt's start into the plan first, and then asks flume for the
place by the id of the launch that the start names. Where flume does not hold
that launch, the next pass asks again by the same id. A place that a person
launched by hand under the bolt's name is not the bolt's. A bolt whose kind no
lock records comes back: once a person has locked the kind, a member's
`rollway retry --bolt` starts it.

Once the bolt is on main, `rollway plan` gives it as merged with its commit. A
bolt whose policy is `manual` waits for
`rollway approve --bolt`, after which the resident starts the run again. Where flume opens no
terminal, the ask and the run's lines give the command that starts each
agent. With `--json`, `rollway run --follow` prints one object on a line for
each change. Each object has every member, null where the change has no such
fact. A later version can add a member, so ignore one that you don't know.

On a computer that does other work too, `--priority <number>` says how early
flume gives the plan's places an agent, the higher number first: `rollway run`
gives it to each launch of a unit and of a bolt, and `rollway ask` to its
planning run. Without it a launch carries none. A run that is at work already
goes on with what it was started with, and the run that the resident starts
carries none. `rollway run --follow` only shows the work, so a priority or a
recipient changes nothing there, and it says so. `rollway plan --json` gives each unit's as `priority`.

The run belongs to the drive, and to no window. A question of one of its
agents goes to no pane: `rollway plan` gives it, with the command that
answers it.

A question that an agent asks a role reads `asks <role>`, and does not count
among what waits for you.

**What waits, and for what.** The JSON of the plan and of the status gives each unit
and each bolt that has waited for over ten minutes as `long_waits`, the longest first:

```json
{
  "long_waits": [
    {
      "work": "bolt",
      "id": "0000000000000000000000000000000b",
      "repository": "example/kit",
      "name": "a-chain",
      "title": "A chain holds in a storm",
      "since_at": "2027-01-02T15:51:00Z",
      "waits_on": {
        "kind": "person",
        "for": "approval",
        "command": "rollway approve --bolt a-chain",
        "made_by": {
          "source": "member",
          "member": "member-7f3a",
          "set_at": "2027-01-02T14:10:00Z"
        }
      }
    }
  ]
}
```

The `kind` of `waits_on` is `person` or `agent`, with `for` as `answer`, `move` or
`approval`; `work`, other units or a bolt by name; `merge-queue`; `room`, a free seat
for its agent, with its place in flume's line; `planning`; `boom`; `join`, the
drive's join to a cloud; or `run`, a run that takes it up. `made_by` says what made work
wait for an approval: the act that set its bolt to `manual`, by a member or by an
agent, or the policy of the branch that it lands on. Each queued or started unit has the
same as `wait`, however short, and `rollway show <unit>` gives it too. Where nobody gives
since when, `since_at` is null and `since_unread` says why. Where flume does not say how
a started unit stands, the unit reads `not known`, and `not_known` gives flume's words.
On a drive with the cloud these hold what Rollway's store knows alone.

A drive has one run at a time. A run at work takes up a later approval at once,
as the resident tells it of each. `rollway run --follow` only watches it, and
`rollway run` says that a run is at work and makes no pass. A run that was
ended, by a restart of the computer for example, loses nothing. The run's lock and
its lines are in `runs/rollway_<drive>/` in Rollway's state folder.

**The resident.** `rollway host` goes on with the plan after a restart: it
starts the run of each drive that has something due, and that run goes on from
where the last one was. Its lines begin with one such as
`Nothing ran on this drive since 3:51 PM. Rollway went on with 2 units by itself.`
The resident holds the store of each drive and serves it on `host.sock` in
Rollway's state folder: a command reads and writes through it, and opens the store
by itself where no resident runs. It looks at a drive at once at an answer and at
the end of a unit, and each minute still. It alone starts the run of a yes, a
retry or a drop: the command writes its event, and the resident hears of it at
once.

While the resident runs, no command says that nothing runs. One whose work did
not start, or whose run was ended, says that Rollway starts it or goes on with it
by itself, and gives `rollway run --follow` after `See it:`. Where the drive's
run ends soon each time, the resident waits longer before each try, up to 10
minutes, and `rollway plan` says below its counts since when, why, and when the next try is.
Where a `host.toml` does not read, the resident starts nothing, and the plan says
which file and why. The JSON of the plan, the status and the proposals gives this
as `resident` in `run`: null where no resident runs.

With no resident, `rollway plan`, `rollway proposals` and `rollway approve` each
say first that a run was ended, the plan first of what waits for you, with a line
such as `Nothing runs on this drive since 3:51 PM, and 2 units wait for it`
and the command `rollway host`, which goes on from there. `rollway run --follow`
says the same, starts nothing and exits 1.

Nobody has to start the resident. On a computer whose service keeps it, the
service does, and no command starts another beside it. On one with no such service,
the first command that can change something starts it, by launchd or systemd and for
that start alone, so nothing starts it at your next sign-in. `rollway proposals`,
`rollway show`, `rollway plan`, `rollway status`, `rollway milestones` and
`rollway run --follow` only read, and start none. An answer that brings work looks for the resident once more
after it is written, and starts one where the last one ended while your key waited.
Two commands at once start one. Such a resident ends once nobody asked it and nothing
happened for 10 minutes, no run is at work and nothing waits that it alone would
see, and the next command that changes something starts one. Its lines are in
`host.log` in Rollway's state folder. One that a service keeps does not end for being
idle, and its service keeps its lines.

Where no resident answers, those five say so on standard error before their answer,
and read the store by themselves. On a computer with no such service the line is
`No rollway host runs. The next command that changes something starts one.`
On one whose service keeps the resident, it says that the service starts
`rollway host` and that none answers now, and gives `rollway host` to start it by
hand. A version older than the newest that ran as the resident says that none runs
and why it starts none. With `--json` no line is said: there it is `resident` in
`run`, which is null.

An update of Rollway takes over at your next command: a command of the newer version
has the older resident end, and goes on through the next one, which the service
starts, or the command where no service does. The plan's runs go on from where they
were. Where the service still starts the older version, each command says so, and to
update the service. An older command uses a newer resident as it is.

The computer's service gives the resident these:

- The command `rollway host --managed`, started at sign-in, and again whenever it
  ends. Without `--managed`, commands take it that no service keeps the resident.
- The `PATH` of Flume's service, on which a run finds `flume`, `boom`, `sluice`,
  `timber` and `git`.
- 20 seconds to stop. It ends within 12.

**An amendment.** Where a claim changes while a unit's agent works, planning
writes an amendment for that attempt: the claim's new version, the version that
it replaces, the unit's words, and what to change. No amendment waits for a
yes. The ask or the run says each unit that was amended, with its new words, or
that its work stays as it is. A split or a cancel of such a unit comes to you as
a question of the planning run, since only you end running work: end its place in
Flume first. Where an amendment is refused for `follows`, `claims` or `made_by`,
the claim waits again. Where the work was over first, `landed` or `ended`, that
amendment is done with, and the claim does not wait for it: a unit that came back
and is tried again waits for planning, and starts by itself once an approved plan
rests on the rule as it stands. Its line gives the `rollway ask` for that plan, which
plans the rule also where no intent of it is in progress. On a drive with
the cloud, one more run answers for the unit, and after that only your ask starts
one. On a drive with no cloud, your next ask does, and names the refused
amendments to its run.

**A queued unit whose rule was replaced.** Each queued unit waits for planning in
the same way once another version took the place of one that it names, also where
it never started and where another rule superseded its own. Its line gives the same
`rollway ask`, and it starts by itself once an approved plan rests on the rule as
it stands. Where a person took its rule out of force with nothing in its place, the
line says that, and gives the `rollway drop` of the unit. Rollway asks Boom on this computer which version is in force before it
starts a unit. While Boom does not answer, no unit with a rule starts: its line
says that it `waits for Boom`, with Boom's words, and a later pass asks again.

On a drive with no cloud, each pass of
`rollway run` judges it, after its launches, and hands a good one to flume,
which gives it to the agent. The answer lists each as `amendments`, with
`answer`, `reason` and `words`:

| `answer` | Meaning |
|---|---|
| `handed_over` | flume keeps it for the agent. Work that is in the merge queue already can land without it, and the words say so |
| `waits` | Something is not there yet, and the words name it: the unit's place, which is not there before flume took the launch that the unit's start names, the accept of a claim, an earlier amendment, or what did not read. The next pass judges it again, and the resident's run makes one within about a minute |
| `refused` | It never goes to the agent. `reason` is `landed` or `ended` where the work is over, `follows` where it does not follow the last amendment that the place took, `claims` where a claim is not in force by a member's accept or replaces no version that the unit rests on, and `made_by` where no planning run of the drive made it |
| `not_kept` | flume found a fault in the amendment itself: `secret_in_words`, `secret_in_change`, `path_in_words`, `path_in_change`, `no_agent`, `follows` or `other`. It stops none after it |

`rollway status` gives the same list and hands nothing over, so one that the
next pass hands over is `due` there, and so is one that flume would not keep.
Rollway writes no record of a refusal. Each pass and `rollway status` judge the
amendment again from the same records and give the same answer, also after flume
removed the unit's place. On a drive with the cloud the broker answers, and
`amendments` is null in the status. When a drive joins an account, the broker
judges none of the amendments that came before.

**A start.** `rollway start` brings one unit from words to its
landing with one command, on a drive with no cloud:

```sh
rollway start flume/chore <owner/name> "Fix the typo in the README"
```

It says in one line what the key is to sign, and of a unit with no bolt that it
goes to main by itself once its checks pass, and one signature of
the member's key is the whole approval. The plan then holds the unit as it
holds every other, as a proposal of one unit with its signed approval, and
the resident starts the drive's run at once, as after `rollway approve`.
The command then shows that run as `rollway run --follow` does, and Ctrl-C
ends the watching alone. The kind goes to
flume as it was typed, and where flume refuses it the command gives
flume's words and exits 1, and the unit comes back, to be tried again or
dropped. `--bolt` names an
open bolt of the repository, by its name or its id; without it, the unit
starts from the repository's default branch. On a drive with the cloud the
command ends once the approval is written, and the cloud starts the unit. In a
session with a place, an agent's, which `--place`, `FLUME_PLACE_ID` or
`FLUME_PLACE` gives, the command asks no key and starts nothing: it
proposes the unit, which joins the plan that waits for the repository where
one does, and prints the sheet and the `rollway approve` with
which a person answers it. With `--json` it prints one object on a line for
each answer and each change.

**The store.** Each drive's plan is the store `rollway_<drive>`, in
Rollway's data folder, `$XDG_DATA_HOME/rollway`, else
`~/.local/share/rollway`, or its state folder, `$XDG_STATE_HOME/rollway`,
else `~/.local/state/rollway`, whichever holds it: a new store that syncs
is made in the state folder, and any other in the data folder. It is
opened through weir-resident with the events of its schema in
`boomdrivedev/schemas`, at the commit that `devenv.yaml` pins. Rollway
reads one form of each event. Where a store holds an event in another
form, each command is refused and says what to do: move the store's
folder to another place and start over with an empty plan, or, where the
cloud keeps the drive, make a new drive.

A computer's drives are those that its `host.toml` files list: its own, and
one for each account in flume's accounts. Its own is
`$XDG_CONFIG_HOME/flume/host.toml`, else `~/.config/flume/host.toml`. It
names the default drive, and lists each drive that no account holds, with
the repositories that the drive keeps:

```toml
format = "weir-host-drives/1"
default_drive = "work"

[[drives]]
id = "work"
repositories = ["example/crew"]
```

A drive that no file lists is refused before a store is opened, `local`
among them. The refusal names the file to write, and the lines that go in
it.

A store syncs with its object in the cloud while an account's `host.toml`
in flume's accounts names the drive and lists `rollway` among the
drive's `stores`, and stays on the host otherwise. The drive `local`
takes the same rule. A command opens the store only to read it or to write it, and
never while a key waits for its touch. On a drive with the cloud, each
command first waits, up to 10 seconds, until the host's copy holds what
the cloud holds. Where it does not by then, the command goes on from the
copy as last read: its first line says so, with since when, and its JSON
has `as_last_read`. A command that only reads, `rollway plan`, `show`,
`proposals`, `status` or `rollway milestones`, answers from that copy at once
where no connection to the cloud can be made, and waits 2 seconds for each answer of a cloud
that it reaches. Any other command says after 2 seconds that it waits. A planning run's commands are refused there instead,
since the run acts on what it reads. On a computer that keeps no key for
the cloud, no command waits for it: the first line, or the refusal, says so
at once, and how to attach the computer again.

**The member's key.** A command that needs the member's key takes the
file that `--key` names, else asks timber, which keeps the name of the
person's key for every tool: `timber init --key <file>` names it once, and
`--askpass <program>` beside it the program that gives its passphrase,
which `ssh-keygen` runs when that key signs. A security key asks for its
touch all the same, in a line of Rollway's own.
Rollway has no settings. Where `$XDG_CONFIG_HOME/rollway/config.toml`,
else `~/.config/rollway/config.toml`, still names a key, such a command
is refused, and says to name the key to timber and remove it from the
file.

**The ledger.** The drive's ledger says whose key signed. A drive that an
account names has the account's, whose copy Rollway reads, and takes a
security key alone. Any other drive has this computer's own, which
`timber init` makes. Rollway asks timber for its entries and checks each
one itself, and there the owner's plain SSH key counts too. Such a key
asks for no touch, so any program that runs as you can sign with it: the
command says so, and its JSON holds `touch` as false. Rollway keeps in
`ledgers/own/` of its data folder how far it last took that ledger, and
refuses another ledger, a shorter one and a changed one, and any ledger
once that record is gone. Where an account's `host.toml` does not read, a
drive that no other account names has no ledger until it does.

By this computer's own ledger, a signed act counts at once, and for good
once timber wrote the head of Rollway's store that covers it into the
ledger: a key that is revoked later takes away no act that counts for
good. After each write that holds an act that you signed, Rollway starts
a process of its own that gives timber the newest head, and no command
waits for it. Where timber did not take that head, the next write of any
sort gives it again. A write that holds nothing signed gives a head only
where the ledger holds none of the store yet, or where the last one is
more than a day old, so the ledger, which is never shortened, grows by
what you sign and by one head a day at most of the rest. So a change of
events that nobody signed, since the last head, leaves no trace in the
ledger. `rollway show` and `rollway status` say where an act that you
signed is not for good yet, and why where timber did not take the last
head, and with `--json` `not_for_good` holds `why`. Where the reason is
that this computer has no key of its own yet, they say so in one line,
with `timber init --key <file>` below it, and timber's own words stand in
`why` and in the log of `rollway host`. A terminal says once, in front of a command, that timber did not
take the head of what you signed; `rollway status` says it in its own
first lines instead. A store that was begun anew or put back from an
earlier backup is another one to the ledger, and no new act in it counts
for good until the store that the ledger knows is back from a later
backup.

On a drive with the cloud, a command that signs with a key that the
account's ledger holds for no member is refused before the touch, with
the address of the drive's page, where the member answers.

## Errors and exit codes

With `--json`, a command that gives no answer prints one object, `error`,
on standard output, and nothing on standard error. Every tool of the
family prints this form
(`every-tool-prints-an-error-in-one-json-form`):

```json
{
  "error": {
    "kind": "refused",
    "message": "unit 01 (sign-in) waits for unit 02 (keys) of bolt 0b (accounts), which has not landed: put unit 01 (sign-in) into that bolt, or plan it once that bolt has landed",
    "next": ["rollway plan"],
    "rule": "wait-across-bolts",
    "offer": [{"act": "move", "unit": "02", "bolt": "0a"}]
  }
}
```

`kind` names the error for a program, `message` gives the reason for a
person, and `next` lists the commands that help, each a whole command
line. Each of Rollway's names its drive with `--drive`, unless the folder's
repository or the computer's default gave the drive, which the next command
takes too. `next` is empty where none helps.
Without `--json`, the reason is text on standard error.

| `kind` | What it means |
|---|---|
| `refused` | Rollway's rules do not take the act on the plan as it stands |
| `invalid_input` | something that the command was given does not read, or is not of its form, such as a draft, a brief or an id, or holds what looks like a key or a password |
| `not_found` | nothing has the name or the id that the command was given |
| `ambiguous` | more than one thing has the name that the command was given, or a choice between several is missing |
| `conflict` | the answers of a planning run contradict each other or the plan, and the run committed each clash |
| `failed` | any other error: a store, a key, a file or another program did not do what the command needed |

`rule` and `offer` come with `refused` alone, and `offer` is an empty list
where the rules offer nothing. `clashes`, `written` and `committed` come
with `conflict` alone: each clash, what the run wrote before it, and the
file that it committed. `secret` comes with words that look like a key or a
password, which Rollway refuses before a key signs them or the store keeps
them: the `field`, the `line`, `from` and `to`, the letters that hold it, and
the name of its `form`, with no part of the value. A later version can add a kind or a member, so a
reader takes a `kind` that it does not know as an error of no known kind,
and passes over a member that it does not know.

| Exit code | What it means |
|---|---|
| 0 | an answer |
| 1 | an error of any kind but `conflict` |
| 2 | the command line does not read: why and the usage, as text on standard error, with `--json` too |
| 3 | an error of kind `conflict` |

## Installing

A version of Rollway is the name that git-cliff gives a landing of main
in timber's publish, and timber tags the commit that main landed. No
file of the tree carries a version: the manifests name none, and
`cliff.toml` is only the template of the notes. `rollway --version`
names the version that an installer wrote in `rollway.version` beside the
program, where one did, then the tree of files the program was built from
and the build that made it. `git log --all --format='%H %T'` lists the
commits that hold a tree.

A landing makes a version of Rollway where it changes what Rollway's
flake builds, or the plugins that a host takes at the tag, as
`.config/timber.toml` declares to timber; a landing of the specs, the
store's schema, the docs or the shell's tools alone makes none.

At each push to `main`, the workflow `timber` runs timber's publish
and then its follow by the one step of timber's own action,
`boomdrivedev/timber-action@v1`, signed as `main`, the signer that
`.config/timber.toml` lists. `timber init actions` writes it from that
policy. Beside it, `sluice.yml` and `sluice-pr.yml` are sluice's pool,
which `sluice init actions --force` writes from `.config/sluice.toml`.

From the first version after v0.6.0 on, each version's GitHub release
holds the program as three archives, each
`rollway` alone: `rollway-x86_64-linux.tar.gz`,
`rollway-aarch64-linux.tar.gz` and `rollway-aarch64-darwin.tar.gz`, for a
Mac with Apple silicon. A Linux one is static, and the Mac's links the
system's libraries alone, so each runs with nothing else installed. The
checks of a merge build them on GitHub's machines, and the publish takes
those files. A release follows the channel `beta`.

The release holds Rollway's two WebAssembly modules too, each built for
size with its bindings for a JavaScript host:

- `rollway-rules-wasm.tar.gz`, the rules: `rollway_rules_bg.wasm`,
  `rollway_rules.js` and the types of each, `rollway_rules_bg.wasm.d.ts`
  and `rollway_rules.d.ts`.
- `rollway-brief-wasm.tar.gz`, the composition and the reading of a
  planning run's brief, with the function that says which accepted rules
  wait for a plan: the same four files, named `rollway_brief`.

Before a member's key signs, the rules' `made_act` refuses an act whose own
fields hold what looks like a key or a password, and its `Error` has the
same `secret`, so that a page can mark the letters:

```js
try {
  return JSON.parse(rules.made_act(standing, act, own, maker));
} catch (error) {
  if (!error.secret) throw error;
  const { field, from, to } = error.secret; // "/notes", 14, 54
  mark(field, from, to);
  say(error.message);
}
```

`secret_in` gives that place for any other JSON text that somebody is about
to send, or undefined. What a store holds already is never refused for it.

The page and the cloud take each from a version, by the file's hash. The
checks of a merge build each module once, on one of GitHub's machines,
hold it to the machine's answers in bun, and pack the module that passed.
To build one by hand:

```sh
sluice exec main -- moon run rules:dist-wasm   # or brief:dist-wasm
```

It is in `crates/rules/dist/`, and the brief's in `crates/brief/dist/`.

A Mac builds the two Linux archives too, so you can try a version before
GitHub builds it. No version carries an archive that you build:

```sh
sluice exec main -- moon run rollway:dist-aarch64-linux   # or rollway:dist-x86_64-linux
```

The archive is in `crates/rollway/dist/`.

A machine with Nix installs a version from the flake at its tag:

```sh
nix profile install github:boomdrivedev/rollway/v<x.y.z>
rollway --version   # rollway tree <id>, built by <rustc> for <target>
```

The flake gives `rollway-claude-plugin` beside `rollway`, from one
revision: Rollway's Claude Code plugin, whose skill
`rollway:using-rollway` teaches an agent to read a drive's plan, to
propose, and to leave each answer to a member. The Boomdrive set takes
both from Rollway's flake at a release tag, and carries both to each
host.

## Working here

```sh
sluice exec main                                      # main's checks, the tests among them
sluice exec main -- moon run <project>:test           # one project's tests
```

A merge into a bolt checks format, lint, types and specs, and a merge into
main runs the tests too, so a bolt reaches main only once they passed. The
gate requires `check-static`, the program's three archives and the two
modules', of a bolt as of main, and `check-unit` and `check-subcutaneous`,
the tests, of main alone, as the preset that `.config/policy.toml` extends
asks. In a merge into a bolt the modules' tasks alone run cases of a test,
so run the tests of what you touched before it. `root:openspec`, in
`check-static`, runs plugin-openspec's program `check-openspec` over the
specs and each open change. `root:licenses`, in `check-static`, reads the
license of each crate that the workspace's build resolves with cargo-deny
against `deny.toml`, and fails a crate with none or with one off the list.

## License

Rollway is licensed under either of

- the Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE)), or
- the MIT license ([LICENSE-MIT](LICENSE-MIT)),

at your option. Copyright (c) 2026 MadSwan LLC.

A contribution comes in under the same two licenses, with a Developer
Certificate of Origin sign-off on each of its commits
([CONTRIBUTING.md](CONTRIBUTING.md)).

# Design

## Context

`propose.rs` makes a proposal from a draft and `answer.rs` signs a yes. `follow.rs` makes passes until nothing of the plan is left to run. A store's write takes several events, judges each in order, and checks a signed act against what the acts before it leave.

Claims relied on: `every-change-comes-from-an-approved-plan` (a proposal of one unit is a proposal), `a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key`, `a-proposals-yes-is-signed-in-rollway-and-rollway-links-to-boom`, `a-tool-holds-no-store-or-connection-while-it-waits-on-a-person`, `a-rule-two-tools-apply-has-one-owner`, `a-kind-declares-the-one-input-it-takes` and `a-chore-may-stand-with-no-bolt`. The design departs from none and proposes none.

## Goals / Non-Goals

**Goals:** one command, one touch, one write; the same events, checks and launch as every other piece.

**Non-Goals:**

- A kind does not say yet what input it takes, so Rollway cannot say before the launch that a kind wants more than words; that comes in Weir and Flume.
- The descriptions of Rollway's events keep the word chore here: they are published in `boomdrivedev/schemas` first, as a piece of its own.
- The prompts of `rollway/plan@1` and `@2` keep it too: a host's lock holds each version by its content's hash, so a changed word would refuse the launch.

## Decisions

**1. A start is a draft of one unit, and its yes.** `commands/start.rs` builds the JSON of a draft with one unit and gives it to `draft::proposal`, so ids, bolts and the schema's checks stay in one place. `--bolt` goes through `bolt_named` with the repository, and the draft takes the bolt's name. The reason is `asked` with no link, there are no claims and no waits, and the points are 1, the least of the scale, since nobody estimated it. Not taken: `v1.UnitAdded`, which takes a bolt alone and would be a second way to a yes.

**2. The proposal and the yes are one write, after the touch.** Read the store and shut it; judge the proposal, its parts and the yes on a copy of the standing; have the key sign; write the three events together. The yes is made by `signed::made` over the copy that holds the proposal, with `read_up_to` from the log as it was read, which the write's check takes. Written before the touch, a proposal that nobody signs would wait and hold the repository. `propose.rs` gives the making of the two events, and `answer.rs` the making and signing of the args of a part's yes, each as a function that both commands call. `signer.tell` gets one line, with control characters taken out as a sheet's are.

**3. The name.** Lowercase ASCII letters and digits of the words, joined by hyphens, cut at a word's end to 40 characters, then a hyphen and 8 digits of a fresh id, as an ask's name has. Words with no such letter give `piece-<id>`. Flume keeps places and branches of ended work, so a name with no id could be taken.

**4. It follows by itself.** After the write the command says the piece's name and calls `follow::follow`, which is one line and spares the second command. Not taken: one pass and a line that names `rollway run --follow`. `main` prints a start's `--json` one value to a line, as it does a follow's. A drive that syncs has a broker, so there the command stops after the write.

**5. Whose session it is.** `rollway propose` knows its place by `--place`, and a planning run by `FLUME_PLACE_ID`. An agent's session of Flume's holds `FLUME_PLACE`, a folder, and no id, so any of the three makes the start a proposal, and only an id is recorded. `command.rs` reads the variables and gives them to the command, so a unit test sets none.

**6. The kinds of an ask.** `flume` has no command that lists the kinds it knows on a computer, so the planning agent cannot choose among them yet. `KINDS` in `ask.rs` stays as the default of `rollway ask` alone, whose brief must name a kind, and nothing else reads it. `rollway ask` does not change.

**7. The word chore.** The heading is `no bolt`, the JSON field `no_bolt`, a move out of a bolt is `moved from: no bolt`, and prose says a piece with no bolt. The word stays where it is Flume's kind, a commit's type, or a test case of that kind. Names in the Rust change with the words, such as `Placement::Chore`. Three scenarios of the specs keep their titles, since OpenSpec's archive takes no rename of one.

## Risks / Trade-offs

- [A waiting proposal of the repository refuses a start, by the rule `repository-waits`] → it is refused before the touch, and names the proposal.
- [A mistyped kind is known only after the yes, and the piece stays queued] → the command exits 1 with Flume's words. No command drops a queued piece today, and each later pass asks for it again.
- [The first pass runs whatever else is due, and the follow ends with the whole plan] → each line names its piece, and Ctrl-C stops the following alone.
- [Another `rollway run --follow` launches the piece first] → Flume refuses the second launch of one name, and the pass reads the first from Flume's store.

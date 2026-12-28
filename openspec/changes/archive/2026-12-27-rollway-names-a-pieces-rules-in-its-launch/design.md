# Design

## Context

- `launch_of` in `commands/run.rs` composes the one launch of a unit, from the plan as it stands. `flume::launched` in `flume.rs` turns a `Launch` into the arguments of `flume launch`, and `flume::launch` asks a second time, with a recipient, by a copy of the same `Launch`.
- A unit's `claims` are records of Boom, each `<name>@<version>` with a name in kebab case and 12 hexadecimal digits. The store's schema holds them to that form.
- On flume's `bolt/flume-next`, `flume launch` takes `--rule <name>@<version>`, once for each rule, up to 100. It keeps them in the order given, and hands them to the source of each stage whose `context` asks for the rules of the work. It refuses a rule of another form and two rules of one name.
- The flume on a host today can be older, and then refuses the option on standard error, with no JSON.

The claims that this rests on, and what the work does to keep each:

- `a-plan-and-a-brief-name-each-rule-that-their-work-must-keep@0276964a54f4`: the launch names each rule by its name and version, and the brief goes on naming it.
- `a-units-launch-carries-only-its-unit@b74df167a1c4`: the launch names the unit's own claims, and no claim of its bolt, of another unit or of the drive.
- `a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name@37d465534f9c`: the launch gives the references of the work. Which stage gets their text is its kind's word, so Rollway decides nothing by the kind.
- `a-capability-is-built-once-in-the-context-responsible-for-it@978c1dd5fda6`: flume and Boom put the text there. Rollway reads no rule's text for the launch, and copies none.
- `a-unit-ends-with-its-launch-and-comes-back-where-nothing-merged@f3cef3380786`: a launch that flume refuses for its rules ends as any refused launch does.
- `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@938866387e18`: there is one form of the launch, and none for an older flume.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`: a comment on the new field says its point, or names a claim by its name.

## Goals / Non-Goals

**Goals:** each launch of a unit names every claim that the unit holds, and nothing else changes in it.

**Non-Goals:**

- The launch of a bolt. Its place has no agent, and units join the bolt after its launch, so no launch of it could name their claims.
- The launch of a planning run, by `rollway ask`. Its stages plan what to build, and its brief carries the claims that are due.
- A start on a drive with the cloud. There the cloud offers the unit to a host and Rollway launches nothing. flume's change says that the offer's schema has no field for rules yet, so that part is the cloud's.
- Which rules bind a unit. Planning says that when it gives the unit its claims.

## Decisions

1. **The rules are the unit's claims, all of them.** `Launch` gains `rules: Vec<String>`, which `launch_of` fills from `unit.claims`. Rollway does not sort them by their kind in Boom, such as an invariant or a term: the stage's own `context` says which kinds it wants, and flume hands the names to Boom. Not taken: to ask Boom for each claim's kind first, which gives the choice two owners and makes the launch wait on Boom.
2. **Each once, in the unit's order.** `launch_of` leaves out a claim that is already in the list, by the whole `<name>@<version>`, since flume refuses a rule given twice. Two versions of one name both go, and flume refuses them in its words: Rollway cannot tell which of them the plan meant.
3. **In the arguments, `--rule` and its value are two words,** once for each rule, after `--base` and before `--brief`. A claim's name never begins with a hyphen, so it reads as no option. The second ask with a recipient copies the `Launch`, and so names the same rules.
4. **The brief does not change.** Not every stage asks for the text of the rules, and the brief's path also leads to each claim's reasons and intent. So `unit_brief`, its snapshots and the WebAssembly module stay as they are.
5. **No second ask without the rules.** An older flume prints its refusal as text and no JSON, which Rollway already reads as no refusal of the unit: the unit stays queued, and the answer gives flume's words. Not taken: to ask again with no `--rule`, which starts an agent without its rules and says so nowhere.

## Risks / Trade-offs

- [A host gets this Rollway before a flume that takes `--rule`] → no unit with a claim starts there until flume is updated. Each stays queued, the answer of `rollway run` gives flume's words, and a pass after the update starts it. So flume's version goes to a host first, or with this one.
- [A unit holds more than 100 claims, or one name at two versions] → flume refuses the launch, and the unit comes back with flume's words, for a member to answer.
- [Many rules make a long prompt] → planning gives a unit only the claims that it makes hold.

## Context

See proposal.md for the motivation. `rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run@85f44d8e9adb` fixes what the crate holds, what it takes and gives, its bound and who runs it. This design settles the shapes that the decision leaves open. `a-planning-launch-reads-the-drive-only-through-its-brief@ce11bd56bf31` is why the brief carries no plan, and why the run reads the plan and each claim's body for itself.

What stands today, and shapes the approach:

- `crates/rollway/src/planning/brief.rs` reads a brief, and `tests/briefs` holds its 22 cases with their snapshots. It checks the drive through `weir_resident::store::DriveId`, which is `weir-drive-id`'s type given on. `weir-drive-id` holds no runtime and builds for `wasm32-unknown-unknown` at the workspace's revision of weir, d9d6029e, with serde and serde_json beside it.
- `crates/rules/build-wasm.sh` is the recipe of the rules' module, run by `rules:test` and by the flake's `rollway-rules-wasm`.
- `boom query --repository <name>` gives each claim that stands for a repository, at its accepted version, with its statement. For a name that Boom does not register it exits 0 with the whole system's claims, so an ask cannot tell from it that the repository is unknown. `boom repo show` gives each registered name with its remote, `github.com/<owner>/<name>`.
- `flume launch` reads `--params-file` once, whole. `flume clone <owner/name>` gives the folder of the host's clone, or a null folder where the host's flume knows none, which is so on a host whose flume names no root of clones.

## Goals / Non-Goals

**Goals:**

- One function composes, reached with one form of input from the command line and from the cloud.
- The reader's behaviour and its 22 cases stay as they are.
- boomdrive-cloud can build on the module with no knowledge of Rollway's code: two exports, JSON text in, JSON text out.

**Non-Goals:**

- Boom's verdict of a claim in a repository, and a position in Boom's log. An ask names what is due.
- The stages of `rollway/plan`. The ask launches the version that the host's locks give. `a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets@d65d32e41037`, which took the place of the ladder's claim, changes the kind and not its brief.
- An ask for several repositories. `a-member-asks-for-work-by-naming-a-repository-and-the-claims-to-make-hold` names one. The composition takes any number, for the other reasons that make repositories due.
- The rule of which drive a command takes. `rollway ask` takes its drive as each command does now.

## Decisions

### 1. The crate `rollway-brief`, in `crates/brief`

`src/lib.rs` gives `read`, `compose`, `Brief` and its parts. `src/read.rs` is today's `brief.rs`, moved with `git mv`. `src/compose.rs` is the composition, and `src/wasm.rs` the module's exports, for `wasm32` alone. It depends on serde, serde_json and `weir-drive-id`, and for `wasm32` on wasm-bindgen at the rules' pinned release, which moves to the workspace's dependencies so that one line names it. The crate keeps a private check of an id's form, 32 lowercase hexadecimal digits, beside its checks of the brief's other forms, since `draft::is_id` stays with the command line.

`crates/rollway` names `rollway_brief` where it named `planning::brief`, and keeps no module of that name. The files that this change touches and that cite `a-planning-run-is-one-kind-whose-stages-climb-the-ladder` cite `a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets` in its place.

### 2. `compose` takes JSON text, for both callers

`compose(due: &str) -> Result<String, String>`. What it takes is the brief's form with no `place`, so there is one form to learn:

```json
{
  "drive": "local",
  "kinds": ["change", "chore"],
  "repositories": [
    {
      "repository": "boomdrivedev/trial-repo",
      "owner": null,
      "reasons": [{ "why": "asked", "link": null }],
      "claims": [
        {
          "claim": "the-greeting-names-its-reader@3a91c0d2e8f4",
          "statement": "The greeting names its reader.",
          "held": false,
          "intents": []
        }
      ]
    }
  ],
  "intents": []
}
```

It gives compact JSON text of the same fields in the brief's order, with `"place": null` after `drive`. The caller gives that text as the launch's parameters as it is.

- Not taken: Rust types for the native caller beside JSON for the module. The two would then reach the composition by two paths, and the cases would hold one of them.
- Not taken: a caller that gives reasons and claims in lists of their own. The caller knows which repository each belongs to, and the brief's form says so already.

### 3. The forms are checked before anything is joined

The reader's checks of one repository, one claim and one due intent become functions that `read` and `compose` both call. `compose` runs them on each entry as the caller gave it, so a refusal names the caller's field, `repositories[1].claims[0].claim`, and not a place in a joined list that the caller never saw. Then it joins. `read` keeps its refusal of a repository named twice, and `compose` joins one in its place.

A field of another type, one that is missing, one given twice and one that is not taken are refused as the text is read, before those checks. `compose` reads the text through `serde_path_to_error`, which gives the place in the caller's lists that serde_json's words lack: ``what is due does not read at repositories[1].claims[0].held: missing field `held` at line 1 column 584``. `read` keeps serde_json's words alone, as its snapshots hold them. The path that `serde_path_to_error` gives for a field that is missing or given twice stops at the object that holds it, so `compose` takes that field's name from serde's words, and the cases pin those words.

An object given as a list of its fields' values is refused before serde reads the text, since a derived `Deserialize` of a struct takes such a list. Each list that what is due takes is a field of an object, so `compose` refuses a list that is the whole text or an entry of another list, at its place: `what is due does not read at repositories[1].claims[0]: it gives a list where none is taken`. That rule names no field, and `read` does not run it.

- Not taken: a walk of the JSON by a table of the forms before serde reads it. The forms would stand twice.

The joining rules are in the spec. Two are this design's own:

- **Entries that disagree are refused.** Two owners for one repository, or two statements or two lists of intents for one version of a claim, mean that the caller read two states. A choice between them would be made by order, which `no-rule-gives-one-owners-work-to-another-by-the-order-of-its-intents` rules out for owners.
- **Two versions of one claim are refused across the whole brief,** not only within a repository, since Boom accepts one version of a claim at a time in a drive.

### 4. The bound is on code points

`BOUND` is 16,384, the `maxLength` of `parameters` in version 7 of flume's `LaunchOffered`, and JSON Schema counts code points. `compose` counts `chars()` of the text that it gives. `read` keeps no bound: flume launched what it reads.

### 5. The module: `compose` and `read`

Both take a string and give a string, or throw an `Error` whose message is the refusal's words, as the rules' module does (`rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun@b8f4430da74a`). `compose` gives the brief's text itself, with no envelope around it: the text is what the bound counts and what the launch carries. `read` gives the brief as JSON text, so bun can hold the module to the 22 cases, and a page can check a brief before it draws one.

```js
import init, { compose } from "rollway_brief.js";
const parameters = compose(JSON.stringify(due)); // the launch's parameters
```

The flake's `rollway-brief-wasm` holds `rollway_brief_bg.wasm` and `rollway_brief.js`, as `rollway-rules-wasm` holds the rules'. The cloud takes the flake's package at its pin (`a-tools-webassembly-module-has-one-recipe-built-for-size@ea2aa3ebd4f6`).

### 6. One build script, with the crate's name

`crates/rules/build-wasm.sh <crate> <folder>` takes the crate's name and derives the module's file from it. It stays where it is, since the decision, the specs and the flake name it there. `nix/packages/rollway-rules-wasm.nix` becomes `rollway-wasm.nix`, which takes the crate's name and a description, and the flake calls it twice. The package `rollway-rules-wasm` keeps its name and its files.

The bun helpers that read a snapshot, list custom sections and hold an answer to a snapshot move from `cases.test.mjs` to `crates/rules/tests/wasm/held.mjs`, which both modules' tests import. The word before a refusal in a snapshot is a parameter: `error: ` in the rules' snapshots and `refused: ` in the brief's, which stay as they are.

- Not taken: a second script or a second package file for the brief. Two recipes drift apart.

### 7. `rollway ask`

```console
$ rollway ask boomdrivedev/trial-repo the-greeting-names-its-reader
asked for work in boomdrivedev/trial-repo, to make hold:
  the-greeting-names-its-reader@3a91c0d2e8f4
launched rollway/plan@2 at /home/ada/.local/share/flume/places/16cfdf387d4e/plan--ask-7c1e09b4
```

`commands/ask.rs` holds the command. It does these in order, and stops at the first refusal:

1. It takes the drive as each command does, and checks the repository's form.
2. `boom repo show --drive <drive> --json` gives the name that Boom registers with a remote ending in `/<owner>/<name>`, a `.git` at its end passed over.
3. `boom query --repository <name> --drive <drive> --json` gives the claims. The ask takes each named one whose kind is `decision` or `invariant`, as the drive page lists them.
4. `rollway_brief::compose` gives the brief.
5. `--folder`, else `flume clone <owner/name> --json`, gives the folder.
6. `flume launch --json --kind rollway/plan --name ask-<8 digits> --repository <folder> --drive <drive> --params-file <file> --brief <words>` launches it.

The choices in it:

- **The kind has no version in the launch.** flume takes the version that the repository's lock records, else the host's lock, else the newest held, so a host moves to a new version of the kind by its lock.
- **The name** is `ask-` and the first 8 digits of an id that Rollway gives, so one ask can be made twice.
- **The kinds that a unit may name** are `change` and `chore`, which flume holds on every host, or those that `--kind` gives. No tool keeps a list of a drive's kinds on a host.
- **No owner and no intent.** A drive with no cloud names no member for new bolts, so the brief gives null and each new bolt is everyone's. `boom query` gives no intent of a claim, and the walk plans a claim that names no intent. So the state of an intent never leaves an asked claim unplanned.
- **The parameters' file** is a temporary file that goes once flume has read it, so tempfile becomes a dependency of the command line.
- **What the answer reads** of flume's JSON is `launched.place` with its `place`, `store_id` and `identity`. Where flume exits 0 with an answer that does not read, the refusal says that flume launched the run, and gives what flume printed.

**Running boom and flume.** Each program runs through weir-resident's child call, by its seam `Run`: `Direct` on Rollway's state folder in `main`, and the kit's `Scripted` in the unit tests (`each-process-a-tool-starts-goes-through-weir-residents-child-call`, which binds five tools of the family and not yet Rollway; Rollway follows the family's one design). The state folder is made where it does not stand, for the child's record. Each read has the family's limit, `weir_bounded::TRY_FOR`. The launch has none: a launch that is killed partway can leave a place that the member never hears of. The programs are `boom` and `flume` on `PATH`, with no setting to name others.

- Not taken: reading Boom's store through its crate. Boom's judge would run in Rollway's process, and `boom` is the owner's answer.
- Not taken: `boom show <claim>` for each claim. It does not say whether the claim binds the repository.
- Not taken: an ask that opens Rollway's store to look for a waiting proposal. The run's walk does that against the store as it then stands.

### 8. The run's place comes from flume

The composed brief names no place. `a-command-stage-is-given-its-places-id@e547d92f713f` gives the run its place's id in `FLUME_PLACE_ID`, and no code of Rollway's reads it, so a proposal of a run that an ask launched would name no run. `Planning` takes the variable's value from `main`, and `briefed` puts it in the brief's place where that is null. So `planning-runs`' other requirements, which speak of the brief's place, hold with no change.

## Risks / Trade-offs

- [A host's flume locks no version of `rollway/plan`] → flume refuses the launch naming the lock, and the ask gives flume's words.
- [A host's flume names no root of clones, so `flume clone` gives no folder] → the refusal names `--folder`.
- [The host's Boom keeps the claims under another drive than Rollway's] → the ask gives each tool one drive, and refuses a claim that Boom does not give there. `--drive` names the drive for all three.
- [Boom or flume changes the JSON that the ask reads] → the ask reads only the fields that it needs, passes over the others, and refuses naming the program where one is missing.
- [An agent asks for work that no member asked for] → the skill says that an agent runs `rollway ask` only when a member asks for the work. The plan still changes only on a member's signed yes.
- [The snapshots' headers name the old test's path] → the move rewrites the two header lines of each, and nothing below them.

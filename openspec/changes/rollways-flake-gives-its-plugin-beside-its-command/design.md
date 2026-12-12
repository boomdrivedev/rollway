# Design

## Context

See proposal.md for why. Today:

- `flake.nix` gives `rollway` and `default` for three systems. It reads
  no version. It binds `revision = self.rev or self.dirtyRev or
  "unknown"` once and hands it to `rollway`, which carries it as
  `passthru.revision` and hands its build `ROLLWAY_REVISION`. Its
  opening comment says that it gives "no plugin, no module and no
  WebAssembly".
- `plugins/boomdrive` is Rollway's Boomdrive plugin: a cargo crate and
  the moon project `plugin`, which holds the package of the kind
  `rollway/plan` that flume reads. Rollway has no Claude Code plugin.
- `nix/tests/lib.nix` lists the packages that `nix:typecheck` evaluates,
  `rollway` and `default`. It gives `outputs`, the flake's outputs with
  a `self` that is the tree by its path, with no `rev`, and `outputsAt`,
  the same with a `self` that also carries the attributes it is given,
  such as `rev` or `dirtyRev`. `nix/tests/packages.nix` holds that no
  package names a version, `rollway`'s revision of a commit, of a tree
  with changes and of a tree that git does not hold, and the three
  systems.
- `devenv.nix` gives no Claude Code. Biome lays out the JSON that
  `biome.json` and `treefmt.nix` include, and treefmt excludes `*.md`.

The family's form, which this change takes:

- boom: `plugins/claude-code` and its moon project `claude-code`;
  `plugins/claude.sh`, the pinned Claude Code with a scratch home;
  `nix/packages/claude-plugin.nix`, the folder copied whole
  (boomdrivedev/boom main `aeab020f`). boom's change
  `booms-flake-gives-boom-and-its-plugin-at-one-revision` gives the
  plugin `name` with no `version`, and boom's `revision` as its
  `passthru.revision` (boom `61a172c2`, landed at `48c111ca`).
- flume: `plugins/validate.sh`, the strict validation of a copy whose
  manifest names a version (boomdrivedev/flume `450ee442`).

The claims that bind this change:

- `plugins-come-from-the-tools-flake@78305fd0bae0`
- `a-boom-version-is-a-tag-on-the-commit-main-landed-and-its-flake-gives-boom-and-its-plugin-at-one-revision@23a03a87a903`,
  the family's form of a flake that gives a tool and its plugin
- `no-file-of-a-tree-carries-a-version@05cb6ae7f0ac`
- `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`
- `booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills@3405c214c3da`,
  the model of a plugin whose skill teaches its tool
- `an-agent-proposes-to-rollway-from-a-draft-that-names-bolts-and-units-by-name@5f5503deb45a`
- `a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key@89192d8a37a0`
- `rollway-takes-its-drive-from-drive-rollway-drive-or-local@678c1f0422ee`
- `agents-read-work-through-the-tools@9eae7b9d5b05`
- `the-set-installs-its-plugins-into-claude-code-only-by-claude-codes-own-commands@3606a9370223`,
  the set's marketplace, which carries the plugin
- `each-part-is-a-moon-project@561ca40fb85c`,
  `one-task-per-check@1c550fb50c1d`,
  `tools-at-their-pinned-versions@274efe1244ff`,
  `each-tracked-file-has-a-formatter@7bd720a7a6c1`,
  `no-task-reads-markdown@a25dda6425d7` and
  `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`
- `no-credential-in-the-repository@a349a974ad13` and
  `each-tool-is-licensed-mit-or-apache-2-0@8a2fd4e35b19`

`plugins-come-from-the-tools-flake` says "at the version of that tool".
This change gives the plugin at `rollway`'s revision. A version's tag
names one commit, so the plugin at Rollway's revision is the plugin at
Rollway's version, as boom's change reads the same claim.

The decision that this design makes is proposed to Boom as
`rollways-plugin-teaches-an-agent-to-use-rollway-with-one-skill`.

## Goals / Non-Goals

**Goals:**

- One flake gives `rollway` and its Claude Code plugin, from one
  revision, for the set to carry both.
- An agent in any session where the plugin is on learns to read, to
  propose and to leave each answer to a member, from one skill.
- The plugin passes the pinned Claude Code's strict validation in each
  gate, with a manifest that names no version.

**Non-Goals:**

- The flake's `rollway` with no `version` and its `passthru.revision`.
  The bolt's sibling change `rollway-is-versioned-by-timbers-publish`
  gives them. This change leaves `rollway`'s call and its cases as that
  change leaves them.
- A check that the manifest names no version. No gate task checks a
  pattern (`a-pattern-lives-in-code-that-agents-call`).
- The set's marketplace entry for Rollway's plugin. Its manifest names
  no version, so the set lists it as it lists worktrunk's, at the set's
  version of Rollway.

## Decisions

### 1. The plugin is `plugins/claude-code`, named `rollway`

The plugin's folder is `plugins/claude-code`, its moon project
`claude-code`, and its manifest names the plugin `rollway`, as boom's
and timber's are. The manifest gives `description`, `author`
(`agentplot`, as each plugin of the family names), `homepage` and
`repository` (`https://github.com/boomdrivedev/rollway`), and
`license` `MIT OR Apache-2.0`. It names no `version`.

- Not taken: `plugins/claude`, flume's name. Two tools of the family
  name the folder `claude-code`, and both are Rust tools with a cargo
  workspace, as Rollway is.
- Not taken: the plugin inside `plugins/boomdrive`. That folder is a
  cargo crate that flume reads as a source of kinds. The flake would
  copy a crate's sources into Claude Code's plugin.

### 2. One skill, `using-rollway`

`skills/using-rollway/SKILL.md`. Its frontmatter `name` is
`using-rollway`. Its `description` says what it teaches and when to
load it: before any `rollway` command, when a session reads a drive's
plan or its proposals, or when it proposes bolts, units or chores.
Agents load it as `rollway:using-rollway`.

Its sections, in Plain, each naming the claims it rests on:

1. **What Rollway keeps.** A drive's plan: each repository's line of
   open bolts with their units, and its chores; and the proposals that
   change the plan. Each drive has its own store on the host. A command
   takes its drive from `--drive`, else `ROLLWAY_DRIVE`, else `local`.
2. **How to read.** `rollway plan`, `rollway proposals`,
   `rollway proposals --all` and `rollway show <id or prefix>`, each
   with `--json` for a program. An agent reads the plan through these
   commands, and never reads the store's files.
3. **How to propose.** A draft is JSON that names each bolt, unit, wait
   and chore by its name, never an id, in the fields that
   `crates/rollway/src/draft.rs` reads; an example draft across two
   repositories. `rollway propose [--place <id>] [<draft>]` reads the
   draft from the file, else from standard input. A repository is in at
   most one waiting proposal, and new work for it joins that proposal.
4. **What a refusal says.** Exit 1 writes nothing, and names the rule,
   its words and the changes it offers, as `{"refused": {"rule",
   "words", "offer"}}` with `--json`. The agent changes its draft and
   proposes again.
5. **The acts that are a member's.** `rollway approve`,
   `rollway send-back` and `rollway drop`, with `--notes` and `--key`,
   are a member's answers, signed by the member's security key with a
   touch. An agent never runs them. It tells the member the proposal's
   id and `rollway show <id>`.
6. **What a kind runs.** `rollway planning walk` and
   `rollway planning propose` are the stages of the kind
   `rollway/plan`. An agent never runs them by hand.

Each command, flag and field in the skill is one that
`crates/rollway/src/main.rs` and `draft.rs` give.

- Not taken: three skills, as Boom's plugin has. Boom's acts of an
  agent are many kinds of claim and a narrative. Rollway's are one
  draft and four reads.
- Not taken: the rules in each brief or kind's prompt. A brief loses
  rules, as `booms-plugin-teaches-an-agent-to-use-boom-and-flumes-kinds-load-its-skills`
  records.

### 3. The flake gives `rollway-claude-plugin` at `rollway`'s revision

`flake.nix` hands `rollway`, which carries the flake's revision, to
`rollway-claude-plugin`:

```nix
rollway-claude-plugin = pkgs.callPackage ./nix/packages/claude-plugin.nix {
  inherit rollway;
  src = ./plugins/claude-code;
};
```

`nix/packages/claude-plugin.nix`, boom's as boom's change leaves it at
`48c111ca`, copies the folder whole into `$out`, and gives
`name = "rollway-claude-plugin"`, no `version`,
`passthru.revision = rollway.revision` and `meta.license` MIT and
Apache-2.0. The flake's opening comment says that it gives the plugin
beside `rollway`, from one revision.

- Not taken: `inherit (rollway) version`, boom's earlier form. A
  version in the plugin's package would be the tree's `0.0.0`, which no
  release names (`no-file-of-a-tree-carries-a-version`).
- Not taken: the flake's `revision` handed to the plugin beside
  `rollway`. It gives the same revision, but the plugin would read it
  from the flake and not from the package it rides beside, and boom's
  plugin takes boom's.

### 4. Claude Code validates the plugin strictly

- `devenv.nix` pins Claude Code as boom's `devenv.nix` pins it at
  `aeab020f`: version `2.1.327`, its four checksums, the binary
  wrapped with `DISABLE_AUTOUPDATER=1` and
  `DISABLE_INSTALLATION_CHECKS=1`, on the shell's packages.
- `plugins/claude.sh`, boom's: Claude Code with a scratch `HOME` under
  `SLUICE_TMP`, else `TMPDIR`, each `CLAUDE*` and `ANTHROPIC_*`
  variable unset, and `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`. Its
  scratch folder is named `rollway-claude`.
- `plugins/validate.sh`, flume's at `450ee442`: it copies the plugin
  into a scratch folder, writes `"version": "0.1.0"` into the copy's
  manifest where it names none, and runs `claude.sh plugin validate
  --strict` on the copy. Its scratch folder is named `rollway-validate`.
- `claude-code:typecheck` runs `bash ../validate.sh .`, tagged
  `check-fast` and `check-static`, so each gate validates the plugin.

- Not taken: `validate` without `--strict`. A new warning would pass
  unseen.
- Not taken: `"version": "0.0.0"` in the tree's manifest.
  `no-file-of-a-tree-carries-a-version` names a plugin's `plugin.json`.

### 5. The plugin's other checks

- `format` and `lint`: `biome format .` and `biome lint .` from the
  project, by the settings `/biome.json` holds. `biome.json` includes
  `plugins/claude-code/**`, and `treefmt.nix`'s Biome includes
  `plugins/claude-code/.claude-plugin/*.json`, so treefmt and the
  project lay out the manifest alike. Both tagged `check-fast` and
  `check-static`.
- `test`: `bash tests/skills.sh`, boom's form. It lists the skill's
  file at its path and reads none of its words. Each case that fails
  prints `claude-code: skills: <what>`. Tagged `check-fast`.
- Each task's inputs name its files, `/devenv.nix`, `/devenv.lock` and
  `/.prototools`. The plugin has one test file, so no `test-files`
  task stands beside `test`.

### 6. The flake's cases

- `nix/tests/lib.nix` lists `rollway-claude-plugin` among the packages
  each system gives, so `nix:typecheck` evaluates it.
- `nix/tests/packages.nix` adds two cases, with the bolt's `rev`,
  `dirtyRev` and `outputsAt`:
  - "The plugin is the tree's": each system's plugin takes its `src`
    from the tree's `plugins/claude-code`. The bolt's case "No package
    names a version" holds it to no `version`.
  - "The plugin is at rollway's revision": with `outputsAt { inherit
    rev; }`, with `outputsAt { inherit dirtyRev; }`, and with
    `outputs`, a tree that git does not hold, each system's plugin
    gives that revision, or `unknown`, as `revision`. The bolt's case
    "The package carries the flake's revision" holds `rollway`'s
    `revision` and `ROLLWAY_REVISION` to the same.

### 7. The words in place

- `README.md`'s Installing section says that the flake gives
  `rollway-claude-plugin` beside `rollway`, from one revision, and that
  the Boomdrive set carries both.
- `CLAUDE.md` lists each project of `.moon/workspace.yml`: `rollway`,
  `rules`, `plugin` (`plugins/boomdrive`), `claude-code`
  (`plugins/claude-code`), `nix` and `root`. Its table of checks names
  the plugin's Biome and its strict validation under `check-static`,
  and its test under `check-fast`.

## Risks / Trade-offs

- [The bolt's sibling change edits `flake.nix` and `nix/tests/*.nix`
  too] → This change takes the bolt in with that change, and adds a
  package and two cases, with no line of `rollway`'s call and no case
  of `rollway`'s.
- [The skill's words drift from the command line] → No task reads them
  (`no-task-reads-markdown`). The skill names each claim it rests on,
  and a change of a command changes the skill in the same branch.
- [Claude Code at `2.1.327` drifts from the hosts' release] → The pin
  is boom's, the release the hosts run, and it moves as boom's moves.
- [The gate's shell fetches Claude Code's binary] → It is a fixed
  output by its checksum, fetched once into the store, and the gate
  runs it with no network.

## Migration Plan

No state moves. A host takes the plugin once the Boomdrive set pins a
tag of Rollway past this change and lists the plugin in its
marketplace. The rollback is a revert of the change.

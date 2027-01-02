# Rollway

Rollway is the Boomdrive family's planning tool. It turns the claims
that a member accepts in Boom into bolts and units, and keeps the plan
alone, in its own store for each drive. It runs on each host as a
command line and as a resident, `rollway host`, which holds each drive's
store and serves it to the commands, and goes on with the plan of each
drive that has no cloud, and which a command starts where no service of the
computer does, and in the cloud as its store's copy and the
page's rules, and never in a repository's CI. The workspace holds four crates:
`rollway`, the program alone, which names the tree it was built from
(`crates/rollway`); `rollway-command`, the library that holds the command
line and its tests (`crates/rollway-command`); `rollway-rules`, the one
library of rules that the command line runs and that the page and the
cloud run built for the browser (`crates/rules`); and `rollway-brief`,
the one library that composes and reads a planning run's brief, which the
command line and the cloud run (`crates/brief`). The last two build for
the machine and for `wasm32-unknown-unknown`. A commit compiles the crate
`rollway` alone, so nothing else goes in it
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

## The design

Rollway's design is in Boom. Its narrative is
`rollway-the-familys-planning-tool`: `boom show
rollway-the-familys-planning-tool` gives it with each claim that it
includes, and `boom page rollway-the-familys-planning-tool` serves it
for a person to read. Start from
`rollway-runs-on-hosts-and-in-the-cloud-and-never-in-ci` and
`rollway-is-the-familys-planning-tool-and-keeps-the-plan-alone`. Where
this repository and Boom disagree, Boom wins. Rollway's own work comes
through Flume.

## Structure

The drawing of the structure, in C4, is `structure/rollway.c4`, over the shared part that the shell lays in `.structure/`.
A box or an arrow changes in the commit that changes its code, and `root:lint-structure` checks the drawing.

## The family

**The family.** This tool works with the others of the Boomdrive
family: sluice (the merge queue), flume (places and their agents),
Boomdrive (the runner), timber, weir and boom. Each tool's claims are
in Boom, `boom query --repository <tool>`. Before designing or fixing a
behavior here, look at how the related tools do the same thing, in
their code and their claims: readiness, configuration, credentials,
retries, what a place is. Where two tools do one thing, reconcile them
into one design with one owner the others call or cite, and say so in
the design. Never fix one tool alone when the cause is that the tools
differ.

**Specs.** A change, new behaviour designed as one, alters
`openspec/specs/` through an OpenSpec change: a proposal, a delta spec,
and tasks, validated with `sluice exec main -- check-openspec`
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`)
and archived with `openspec archive`, so the spec reconciles. A fix or a chore that
changes what a spec states edits that spec's text in the same commit as
the fix. It writes no OpenSpec change: no proposal, no design, no tasks
and no archive. `root:openspec` validates the spec it edits, as it
validates every spec. The person, 2026-12-18: "It just seems ridiculous
to write an OpenSpec change for what amounts to one tiny config version
fix".

## Rules and decisions

Rollway's rules and decisions are claims in Boom, and nowhere else.
This repository keeps no decision records and no rule pages. Before you
change a file, read the claims that bind it:
`boom query --path rollway:<file>`. `boom query --repository rollway`
gives every claim that stands for Rollway, and `boom search <words>`
finds a claim by its words. Only an accepted version binds work.

A design or a commit that relies on a claim names it. One that departs
from a claim names it and says why.
Load Boom's `proposing-claims` skill before you propose a claim
(`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).
A change to a rule or a decision is a new version of the claim that
covers it, which amends the version that it replaces. The claim stays
proposed until a person accepts it in Boom.

## Builds are the scarce thing

An edit runs only the checks of its own part. That is a goal of this
repository, as much as a passing gate.

- Moon reuses a result when no input of the task changed, and every
  worktree of a clone shares those results. So a task names as inputs
  only the files that it reads, and a slow test or lint that names
  nearly every crate is a fault to mend, not a fact to live with. Here
  the lint and the test of `command` and of `rollway` name the `src/` of
  each crate that they compile, and none of its tests.
- Before you add a crate, a dependency between crates, or an input: ask
  which slow checks each later edit will then run. Put logic where few
  others depend on it.
- See what an edit costs: `sluice exec main -- moon run <project>:<task>
  --summary`. A check of more than 30 seconds that ran though your edit
  can't change its answer goes into your report, with its input that is
  too wide.
- Run a build in the background and go on working.

When to run tests:

- Not after each edit. Finish a piece that can work, then test it once.
- Before you commit the piece: `sluice exec main -- moon run :test :lint
  --affected`. It runs only what your uncommitted edits touch. After a
  commit it finds nothing, so then add `--base origin/main`.
- After a failure, run the failed test alone until it passes.
- Then submit. A merge into a bolt runs no tests, so run those of what you
  touched yourself. The merge into main runs them all.
- Don't write tests to hold a shape that may still change.
- Start tests through Moon, not `cargo test`: a run past Moon reuses
  nothing and saves nothing. One test while you debug is the exception.

## Checks

Every tool runs through the shell, one command at a time:
`devenv shell -- <command>`, and every build, check and test through
sluice, `sluice exec main -- <command>`, which runs it in devenv's
environment
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`). moon
runs the checks, tagged by layer (`.moon/workspace.yml`).
`.config/policy.toml` extends the preset `boomdrive/prototype`, and the
gates ask what it asks
(`a-preset-is-a-policy-that-a-repository-extends`).
`.config/sluice.toml` requires `#check-static` of every branch, for the
projects a candidate affects, `#check-unit` and `#check-subcutaneous` of
main alone, and of every branch the program's
three archives, `rollway:dist-x86_64-linux`,
`rollway:dist-aarch64-linux` and `rollway:dist-aarch64-darwin`, each on
GitHub's runner of its own system, and the two WebAssembly modules',
`rules:dist-wasm` and `brief:dist-wasm`, both on GitHub's `linux-x64`
runner, since a module is the same for every system. A gate builds none on a
host. By hand, a Mac builds the program's two Linux ones too, to try a version
before GitHub builds it:
`sluice exec main -- moon run rollway:dist-aarch64-linux`. A merge into a bolt
builds the same five as a merge into main
(`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`), and waits
about six minutes for them.
A merge into a bolt asks for the static checks alone, and runs no crate's
tests, so a unit merges fast. There the modules' two tasks alone run cases of a
test, bun's over the module that each then packs. A merge into main runs
`#check-unit` and `#check-subcutaneous` too, on the hosts, so a bolt reaches
main only once those tests passed. An agent runs the tests of what it
touched, through `sluice exec`, before its unit merges into its bolt. No slow tier is
in any gate: the user, 2026-12-03, "we do not want the slow tests running
anywhere".

| tag | what | who requires it |
|---|---|---|
| `check-static` | each project's format, lint and typecheck: each crate's rustfmt and its clippy, which is its type check too, the rules' and the brief's for the machine and for `wasm32-unknown-unknown`; the Claude Code plugin's Biome format and lint, and its strict validation by the pinned Claude Code; the flake's statix and its evaluation, each git crate's hash held to its tree; the root's treefmt, whose actionlint reads the workflows, its `lint-structure` over the drawing in `structure/`, cargo-deny's read of each crate's license, and git-cliff's check of each commit's message since the last `v*` tag; the root's `openspec`, plugin-openspec's program `check-openspec`, pinned in `devenv.yaml`, over the specs and each open change, validated as it would archive; `nix:test`, an evaluation that holds timber's policy for Rollway, its signers, the workflows, and that no workflow, script or root task makes a version; and `claude-code:test`, which finds the plugin's skill at its path | main and `bolt/*` |
| `check-unit` | the tests of logic alone, in `command:test`, `rules:test`, `brief:test` and `plugin:test` | main |
| `check-subcutaneous` | the product's own parts together over stand-ins: `command:test`, whose commands run in process; `rules:test` and `brief:test`, whose built modules answer their cases in bun; and `rollway:dist-cases`, the archives' script over its table of cases | main |
| `check-contract` | `command:test`, some of whose tests run the real git and `ssh-keygen` | no gate by name |
| `check-e2e` | the built program from outside: `rollway:test`, and `tests/end_to_end` in `command:test` | no gate by name |
| `check-fast` | the older tag, on each task of `check-unit` and `check-subcutaneous` and on no other, kept since `nix:test` holds main to it | main |
| `check-openspec` | the root's `openspec` alone | no gate by name |

`command:test` is one suite of four layers, so main runs its contract and
end-to-end tests too.

Run the gate's layers through sluice, so the agents on this host take
turns under its bound: `sluice exec main -- moon run <project>:<task>`
for one task. `sluice exec main` alone runs each check that main requires,
its tests among them, which an agent that writes code leaves to
the merge queue (`a-check-runs-at-the-gates-that-require-it`). The
projects are those `.moon/workspace.yml` lists: `rollway`
(`crates/rollway`), `command` (`crates/rollway-command`), which `rollway`
depends on, `rules` (`crates/rules`) and `brief` (`crates/brief`), which
`command` depends on, `plugin`
(`plugins/boomdrive`, Rollway's Boomdrive plugin, the package of the kind
`rollway/plan`), `claude-code`
(`plugins/claude-code`, Rollway's Claude Code plugin), `nix` (the
flake) and `root`. A quick, narrow call, `cargo check`
or one unit test, runs through sluice too, as `sluice exec main --
cargo check`. `sluice exec main -- moon run :#check-static` runs the
static layer,
`sluice exec main -- moon run :#check-unit :#check-subcutaneous` the tests
that main alone requires, and
`sluice exec main -- check-openspec` the check of the specs
(`every-build-and-test-of-an-agent-counts-in-its-hosts-room`).

## Commits

Stage by pathspec and commit the paths you wrote: `git add <paths>`, then
`git commit -m "<subject>" -- <paths>`. Never `-a`, never `add .`.
Conventional Commits subjects, scope the part of the tree touched; the
gate's `root:commits` refuses any other.

## License

Rollway is licensed MIT OR Apache-2.0, of which each user takes one,
`LICENSE-MIT` and `LICENSE-APACHE`, and its copyright line names MadSwan
LLC; a contribution comes in under the same licenses with a Developer
Certificate of Origin sign-off on each commit, as `CONTRIBUTING.md`
says (`each-tool-is-licensed-mit-or-apache-2-0`,
`each-tools-copyright-line-names-madswan-llc`,
`a-contribution-comes-in-with-a-dco-sign-off`). `root:licenses` reads
the license of each crate the workspace's build resolves with cargo-deny
against `deny.toml`, and fails a crate with none or with one off its
list (`a-tools-dependencies-leave-its-license-free`). It reads every
target's crates, so a host's Cargo cache that lacks one fails it in the
gate's sandbox, which reaches no network: run it once by hand through
sluice, `sluice exec main -- moon run root:licenses`, which fetches
them (`every-build-and-test-of-an-agent-counts-in-its-hosts-room`).

## Releases

Each landing on main that changes Rollway is a version that git-cliff
names in timber's publish, and timber tags the commit that main landed
(`a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it`).
No file of the tree carries a version, and `cliff.toml` is the template
of the notes (`no-file-of-a-tree-carries-a-version`).
`.config/timber.toml` declares Rollway to timber as one component,
`rollway`, of the program's three archives,
`rollway-x86_64-linux.tar.gz`, `rollway-aarch64-linux.tar.gz` and
`rollway-aarch64-darwin.tar.gz`, and the two modules',
`rollway-rules-wasm.tar.gz` and `rollway-brief-wasm.tar.gz`, with the paths
that version it, what the archives and the flake build from and the plugins a
host takes at the tag, the prefix `v` and its bump
(`a-version-belongs-to-a-declared-component`).
`rollway:dist-<system>` builds each of the program's by
`crates/rollway/dist.sh`, with the zig and the cargo-zigbuild that
`.prototools` lists
(`the-linux-archives-build-with-zig-from-the-trees-pins`), and fails where
the program names no tree, a Linux one is not static or a Mac's links
outside the system; `rollway:dist-cases` holds that script to its answers.
`rules:dist-wasm` and `brief:dist-wasm` build the modules' by
`crates/rules/dist-wasm.sh`, which packs the module that passed its cases
(`a-tools-webassembly-module-has-one-recipe-built-for-size`), with the bun
and the wasm-bindgen that `.prototools` lists and the binaryen that
`crates/rules/wasm-opt/bun.lock` locks. The inputs of
`rollway:dist-<system>` are the component's paths, the flake's among them, so
no version carries an archive of the program that another merge built
(`a-bolts-merge-builds-the-same-files-as-a-merge-into-main`): a path
added to one list is added to the other. The modules' tasks name only what a
module is built from and tested with, each under a path of the component. The
publish takes
each archive from the pool's cache entry on `forge`'s verdict and builds
none, and the GitHub release that holds the five follows `beta`; stable
moves only by a person's promotion.
`.github/workflows/` holds `timber.yml`, timber's one workflow
(`every-merge-and-each-deploy-runs-one-timber-workflow`), and `sluice.yml`
and `sluice-pr.yml`, sluice's pool: a gate's run of an archive on GitHub's
runner, whose checks job pushes the archive's cache entry to timber's store
by timber-action's push step, then its signature, and a pull request's head
run. `sluice init actions --force` writes the two from
`.config/sluice.toml`, whose `[pools.forge]` names the action's version,
and keeps the push step. `timber init
actions` writes `timber.yml` from the policy, and its lines by hand
are the `registry` that timber-action's current major requires and the
credential `rollway-releases`, the job's own token. It
publishes each landing and follows it by the one step of timber's own
action, `boomdrivedev/timber-action@v1`, and holds no step of its own;
the policy lists it as the signer `main`
(`timber-signs-in-a-ci-job-by-its-workflow-identity`). The hosts run
`#check-static` and, for main, `#check-unit` and `#check-subcutaneous`, and
GitHub's machines run the five archives' tasks alone. The flake at a
version's tag gives `rollway` built from the commit that the tag names,
and the Boomdrive set takes it from there. No tag is made or pushed by
hand. A change that moves a git pin in `Cargo.lock` moves its hash in
`nix/packages/git-crates.nix` in the same commit, or `nix:typecheck`
fails.

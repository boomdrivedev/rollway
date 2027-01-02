# nix:test: timber's policy for Rollway, .config/timber.toml, read as
# TOML, holds what the spec versioning says of Rollway's component, its
# paths and its bump: one component, rollway, of five archives, the
# program's three, each built by its task crates/rollway/dist.sh runs in, and
# the two WebAssembly modules', each built by its task
# crates/rules/dist-wasm.sh runs in, with the prefix v, whose paths hold each file that a version of Rollway is made
# from and no file that no host takes, and the bump that cliff.toml's
# [bump] gave (`a-version-belongs-to-a-declared-component`), and its
# signer main, the workflow timber on main, and its signer forge, the
# workflow sluice on main, which the tree holds, with the acceptance of a
# version on main's provenance and on forge's verdict of each archive, and
# its GitHub release, which holds the five
# (`timber-signs-in-a-ci-job-by-its-workflow-identity`). sluice's gate,
# .config/sluice.toml, builds each output that the policy names, on GitHub's
# machines, in each merge into main and into a bolt, and runs the fast tests on
# the hosts in each merge into main. Three functions,
# `findings`, `signing` and `gating`, give a line for each break, each naming its
# table or its key and, for a path, the file; the cases run them on the
# tree's policy and on copies that each case breaks. timber reads the policy only
# at a landed revision (`the-policy-is-read-from-a-landed-revision`); this
# case reads the worktree's file and is no publish. It reads no Markdown:
# a name such as SKILL.md is a string that it matches, never a file that
# it opens (`no-task-reads-markdown`). boom's nix/tests/policy.nix as
# boom's change boom-declares-what-timber-releases leaves it, for
# Rollway's policy.
t:
let
  inherit (t) lib;

  policy = builtins.fromTOML (builtins.readFile ../../.config/timber.toml);
  gate = builtins.fromTOML (builtins.readFile ../../.config/sluice.toml);

  # The files that a version of Rollway is made from: what Rollway's flake
  # builds rollway and its Claude Code plugin from, with the Boomdrive
  # plugin's crate and its kind.
  madeFrom = [
    "flake.nix"
    "flake.lock"
    "nix/packages/rollway.nix"
    "nix/packages/claude-plugin.nix"
    "nix/packages/git-crates.nix"
    "Cargo.toml"
    "Cargo.lock"
    ".prototools"
    "crates/rollway/src/main.rs"
    "crates/rollway/build.rs"
    "crates/rollway-command/src/command.rs"
    "crates/rules/src/events/v1.rs"
    "crates/rules/src/lib.rs"
    "plugins/boomdrive/Cargo.toml"
    "plugins/boomdrive/kinds/plan@1/kind.toml"
    "plugins/claude-code/.claude-plugin/plugin.json"
    "plugins/claude-code/skills/using-rollway/SKILL.md"
    "rust-toolchain.toml"
  ];

  # The WebAssembly modules' archives, each built by its crate's task.
  modules = [
    {
      file = "rollway-rules-wasm.tar.gz";
      task = "rules:dist-wasm";
    }
    {
      file = "rollway-brief-wasm.tar.gz";
      task = "brief:dist-wasm";
    }
  ];
  # The archives of a version: the program's, each built by the task
  # `rollway:dist-<system>`, and the modules'.
  archives =
    map (system: {
      file = "rollway-${system}.tar.gz";
      task = "rollway:dist-${system}";
    }) t.systems
    ++ modules;
  files = map (archive: archive.file) archives;
  tasks = map (archive: archive.task) archives;
  sorted = lib.sort lib.lessThan;

  # The files that no host takes: the pages, the specs, the notes'
  # template, the policy itself, the other files of .config, the shell's tools and the checks' configuration.
  noHost = [
    "README.md"
    "CLAUDE.md"
    "AGENTS.md"
    "openspec/config.yaml"
    "cliff.toml"
    ".config/timber.toml"
    ".config/sluice.toml"
    "devenv.nix"
    "moon.yml"
    "treefmt.nix"
    "deny.toml"
  ];

  # A path as timber matches it: a glob whose `*` matches `/` too, so `*`
  # and `**` read as `.*`, `?` as `.`, and each other character as
  # itself.
  regexOf =
    glob:
    lib.concatMapStrings (
      c:
      if c == "*" then
        ".*"
      else if c == "?" then
        "."
      else
        lib.escapeRegex c
    ) (lib.stringToCharacters (lib.replaceStrings [ "**" ] [ "*" ] glob));
  # The paths of `paths` that `file` lies under.
  under = paths: file: builtins.filter (path: builtins.match (regexOf path) file != null) paths;

  # Whether `line` names `word`, standing on its own: a word's letters,
  # digits, `_` and `-` never run on into it.
  names =
    word: line:
    builtins.match ".*(^|[^A-Za-z0-9_-])${lib.escapeRegex word}([^A-Za-z0-9_-]|$).*" line != null;

  # A line for each break of the versioning requirements `timber's policy
  # declares Rollway as one component of five archives`, `The component's
  # paths are what a host takes of Rollway at its tag` and `timber's
  # policy gives Rollway's bump` in `policy`.
  findings =
    policy:
    let
      components = policy.component or [ ];
      rollways = builtins.filter (component: (component.name or null) == "rollway") components;
      # The component that the policy declares for Rollway: the one named
      # rollway, else its one component under another name.
      rollway =
        if rollways != [ ] then
          builtins.head rollways
        else if builtins.length components == 1 then
          builtins.head components
        else
          null;
      name = toString (rollway.name or "with no name");
      paths = rollway.paths or [ ];
      version = policy.version or { };
      json = builtins.toJSON;
    in
    # The one component, rollway.
    t.expect (
      builtins.length components == 1
    ) "[[component]] is declared ${toString (builtins.length components)} times, not once, as rollway"
    ++ lib.concatMap (
      component:
      let
        other = toString (component.name or "with no name");
      in
      t.expect (
        (component.name or null) == "rollway"
      ) "[[component]] ${other}: name is ${json (component.name or null)}, not \"rollway\""
    ) components
    ++ lib.optionals (rollway != null) (
      t.expect (
        sorted (rollway.outputs or [ ]) == sorted files
      ) "[[component]] ${name}: outputs is ${json (rollway.outputs or null)}, not ${json files}"
      ++
        t.expect ((rollway.projections or { }) == lib.genAttrs files (_: "file"))
          "[[component]] ${name}: projections is ${
            json (rollway.projections or null)
          }, not a file for each archive"
      ++ t.expect (
        (rollway.prefix or null) == "v"
      ) "[[component]] ${name}: prefix is ${json (rollway.prefix or null)}, not \"v\""
      # Its paths: each file that a version is made from under one, and
      # no file that no host takes.
      ++ lib.concatMap (
        file:
        t.expect (
          under paths file != [ ]
        ) "[[component]] ${name}: paths hold no path for ${file}, which a version of Rollway is made from"
      ) madeFrom
      ++ lib.concatMap (
        file:
        t.expect (
          under paths file == [ ]
        ) "[[component]] ${name}: paths hold ${file} under ${json (under paths file)}, which no host takes"
      ) noHost
    )
    # Each archive is built by its own task.
    ++ t.expect (
      (policy.build.outputs or { })
      == lib.listToAttrs (map (a: lib.nameValuePair a.file { inherit (a) task; }) archives)
    ) "[build.outputs] is ${json (policy.build.outputs or null)}, not each archive by its own task"
    # The version's GitHub release holds the archives.
    ++ (
      let
        release = policy.installations.rollway.github or { };
        assets = release.target.github_release.assets or [ ];
      in
      t.expect (
        (release.channel or null) == "beta"
      ) "[installations.rollway.github] channel is ${json (release.channel or null)}, not \"beta\""
      ++ t.expect (
        sorted assets == sorted files
      ) "[installations.rollway.github] assets is ${json assets}, not ${json files}"
    )
    # Its bump, the one cliff.toml's [bump] gave.
    ++
      t.expect ((version.features_always_bump_minor or null) == true)
        "[version] features_always_bump_minor is ${
          json (version.features_always_bump_minor or null)
        }, not true: a feature does not bump the minor version"
    ++
      t.expect ((version.breaking_always_bump_major or null) == false)
        "[version] breaking_always_bump_major is ${
          json (version.breaking_always_bump_major or null)
        }, not false: a breaking change makes Rollway 1.0.0";

  # The names of the files of .github/workflows that the tree holds.
  workflowsDir = ../../.github/workflows;
  treeWorkflows =
    if builtins.pathExists workflowsDir then
      builtins.attrNames (builtins.readDir workflowsDir)
    else
      [ ];

  # The signer forge's listing: the workflow sluice on main.
  forges = "https://github.com/boomdrivedev/rollway/.github/workflows/sluice.yml@refs/heads/main";
  # The signer main's listing: the workflow timber on main.
  listing = "https://github.com/boomdrivedev/rollway/.github/workflows/timber.yml@refs/heads/main";

  # A line for each break of the versioning requirement "timber's policy
  # lists the workflow timber as its signer main" and of "timber's policy
  # takes each archive on the pool's verdict" in `policy`, where the
  # tree holds the workflows named `workflows`
  # (`timber-signs-in-a-ci-job-by-its-workflow-identity`).
  signing =
    policy: workflows:
    let
      main = policy.signers.main or null;
      listed = main.workflow or null;
      kinds = main.kinds or [ ];
      json = builtins.toJSON;
      # The file of .github/workflows that the listing names.
      file =
        if builtins.isString listed then
          builtins.match "https://github\\.com/[^/]+/[^/]+/\\.github/workflows/([^@/]+)@.*" listed
        else
          null;
    in
    t.expect (main != null) "[signers.main] is not declared: no signer lists the workflow timber"
    ++ lib.optionals (main != null) (
      t.expect (listed == listing) "[signers.main] workflow is ${json listed}, not ${json listing}"
      ++
        lib.concatMap
          (
            kind:
            t.expect (lib.elem kind kinds) "[signers.main] kinds are ${json kinds}, which leave out ${kind}"
          )
          [
            "provenance"
            "promotion"
          ]
      ++ lib.optionals (file != null) (
        t.expect (lib.elem (builtins.head file) workflows) "[signers.main] lists .github/workflows/${builtins.head file}, which the tree does not hold"
      )
    )
    ++
      t.expect
        (lib.any (
          require: (require.kind or null) == "provenance" && lib.elem "main" (require.signers or [ ])
        ) (policy.acceptance.require or [ ]))
        "[acceptance] requires no provenance signed by main: ${json (policy.acceptance or null)}"
    ++ (
      let
        forge = policy.signers.forge or { };
      in
      t.expect (
        (forge.workflow or null) == forges
      ) "[signers.forge] workflow is ${json (forge.workflow or null)}, not ${json forges}"
      ++ t.expect (lib.elem "sluice.yml" workflows) "[signers.forge] lists .github/workflows/sluice.yml, which the tree does not hold"
      ++ t.expect (
        (forge.kinds or [ ]) == [ "verdict" ]
      ) "[signers.forge] kinds are ${json (forge.kinds or null)}, not verdict alone"
      ++ t.expect (
        sorted (forge.checks or [ ]) == sorted tasks
      ) "[signers.forge] checks are ${json (forge.checks or null)}, not ${json tasks}"
    )
    ++ lib.concatMap (
      task:
      t.expect (lib.any (
        require:
        (require.kind or null) == "verdict"
        && (require.check or null) == task
        && (require.signers or [ ]) == [ "forge" ]
      ) (policy.acceptance.require or [ ])) "[acceptance] requires no verdict of ${task} signed by forge"
    ) tasks;

  # A line for each break, in `gate`, sluice's, of the module-archives
  # requirement "The merge gate builds the modules on GitHub's machine", for the
  # outputs that `policy`, timber's, names
  # (`a-github-hosted-job-gets-nix-only-from-a-setup-its-policy-names`), and of
  # the versioning requirement "Main requires the fast tests", which asks
  # nothing of a bolt.
  gating =
    gate: policy:
    let
      json = builtins.toJSON;
      built = lib.mapAttrsToList (_: output: output.task) (policy.build.outputs or { });
      setup = gate.pools.forge.setup or null;
      fast = gate.place."#check-fast" or null;
    in
    lib.concatMap
      (
        branch:
        let
          table = gate.branches.${branch} or { };
          named = "branches.${if branch == "main" then branch else json branch}";
        in
        # Off since 30 December 2026, until GitHub's jobs run the newer Sluice.
        # Then it comes back here, all together with the builds of
        # .config/sluice.toml.
        # lib.concatMap (
        #   task: t.expect (lib.elem task (table.require or [ ])) "[${named}] requires no ${task}"
        # ) built
        # ++
        lib.concatMap (
          { task, ... }:
          let
            systems = table.systems_for.${task} or null;
          in
          t.expect (
            systems == [ "linux-x64" ]
          ) "[${named}.systems_for] runs ${task} on ${json systems}, not linux-x64 alone"
        ) modules
      )
      [
        "main"
        "bolt/*"
      ]
    ++
      lib.concatMap
        (
          task:
          let
            place = gate.place.${task} or null;
          in
          t.expect (place == [ "forge" ]) "[place] puts ${task} on ${json place}, not forge alone"
        )
        # Off: no Mac builds at GitHub, and packages go to registry.timber.dev.
        (lib.filter (task: !lib.hasSuffix "-darwin" task) built)
    ++ t.expect (lib.elem "#check-fast" (
      gate.branches.main.require or [ ]
    )) "[branches.main] requires no #check-fast"
    ++ t.expect (fast == [ "hosts" ]) "[place] puts #check-fast on ${json fast}, not hosts alone"
    ++ t.expect (setup == "proto") "[pools.forge] setup is ${json setup}, not \"proto\"";

  # A copy of the tree's gate with `changed` laid over it.
  copyGate = changed: lib.recursiveUpdate gate changed;

  # A copy of the tree's policy with `changed` laid over its component
  # rollway.
  copyRollway =
    changed:
    policy
    // {
      component = map (
        component:
        if (component.name or null) == "rollway" then lib.recursiveUpdate component changed else component
      ) policy.component;
    };
  # A copy of the tree's policy with `changed` laid over it.
  copy = changed: lib.recursiveUpdate policy changed;
  # The tree's component rollway.
  treeRollway = lib.findFirst (component: (component.name or null) == "rollway") { } (
    policy.component or [ ]
  );
  # A copy of the tree's policy whose component rollway has the paths
  # `paths`.
  withPaths = paths: copyRollway { inherit paths; };

  # The lines of `found` that name each word of `words`.
  naming = words: found: builtins.filter (line: lib.all (word: names word line) words) found;
  # A failure, where no line of `found` names each word of `words`.
  named =
    words: found: what:
    t.expect (
      naming words found != [ ]
    ) "no finding names ${lib.concatStringsSep " and " words} ${what}";
  # A failure for each file of `files` that no line of `found` names with
  # [[component]] and paths.
  namedFiles =
    files: found: what:
    lib.concatMap (file: named [ "[[component]]" "paths" file ] found what) files;
in
{
  "The policy has no finding" = findings policy ++ signing policy treeWorkflows;

  "No component" = named [ "[[component]]" "rollway" ] (findings (
    removeAttrs policy [ "component" ]
  )) "where the policy declares no [[component]]";

  "A second component" = named [ "[[component]]" "rules" "name" ] (findings (copy {
    component = policy.component ++ [
      {
        name = "rules";
        outputs = [ ];
        paths = [ "crates/rules/**" ];
        prefix = "rules-v";
      }
    ];
  })) "where the policy declares a second [[component]], rules";

  "A component named cli" = named [ "[[component]]" "cli" "name" ] (findings (copyRollway {
    name = "cli";
  })) "where the component is named cli";

  "A component with another output" = named [ "[[component]]" "rollway" "outputs" ] (findings
    (copyRollway {
      outputs = [ "rollway.tar.gz" ];
    })
  ) "where the component's outputs are rollway.tar.gz";

  "A policy that leaves out a module" = named [ "[[component]]" "rollway" "outputs" ] (findings
    (copyRollway {
      outputs = lib.remove "rollway-brief-wasm.tar.gz" files;
    })
  ) "where the component's outputs leave out rollway-brief-wasm.tar.gz";

  "An archive that is no file" = named [ "[[component]]" "rollway" "projections" ] (findings
    (copyRollway {
      projections."rollway-x86_64-linux.tar.gz" = "image";
    })
  ) "where the projection of rollway-x86_64-linux.tar.gz is image";

  "A component with another prefix" = named [ "[[component]]" "rollway" "prefix" ] (findings
    (copyRollway {
      prefix = "rollway-v";
    })
  ) "where the component's prefix is rollway-v";

  "An archive built by another task" = named [ "[build.outputs]" ] (findings (copy {
    build.outputs."rollway-x86_64-linux.tar.gz".task = "rollway:dist";
  })) "where rollway:dist builds rollway-x86_64-linux.tar.gz";

  "A release that leaves out an archive" = named [ "[installations.rollway.github]" "assets" ] (
    findings
      (copy {
        installations.rollway.github.target.github_release.assets = lib.tail files;
      })
  ) "where the GitHub release's assets leave out an archive";

  "A release on another channel" = named [ "[installations.rollway.github]" "channel" ] (findings
    (copy {
      installations.rollway.github.channel = "stable";
    })
  ) "where the GitHub release follows stable";

  "Paths with no crates" =
    namedFiles
      [
        "crates/rollway/src/main.rs"
        "crates/rollway/build.rs"
        "crates/rollway-command/src/command.rs"
        "crates/rules/src/events/v1.rs"
        "crates/rules/src/lib.rs"
      ]
      (findings (withPaths (lib.remove "crates/**" treeRollway.paths)))
      "where the paths leave out crates/**";

  "Paths with no nix" = namedFiles [
    "nix/packages/rollway.nix"
    "nix/packages/claude-plugin.nix"
    "nix/packages/git-crates.nix"
  ] (findings (withPaths (lib.remove "nix/**" treeRollway.paths))) "where the paths leave out nix/**";

  "Paths with no plugins" =
    namedFiles
      [
        "plugins/boomdrive/Cargo.toml"
        "plugins/boomdrive/kinds/plan@1/kind.toml"
        "plugins/claude-code/.claude-plugin/plugin.json"
        "plugins/claude-code/skills/using-rollway/SKILL.md"
      ]
      (findings (withPaths (lib.remove "plugins/**" treeRollway.paths)))
      "where the paths leave out plugins/**";

  "Paths with every file" = namedFiles noHost (findings (
    withPaths (treeRollway.paths ++ [ "**" ])
  )) "where the paths hold **";

  "No bump" =
    named [ "[version]" "features_always_bump_minor" ] (findings (
      removeAttrs policy [ "version" ]
    )) "where the policy declares no [version]"
    ++ named [ "[version]" "breaking_always_bump_major" ] (findings (
      removeAttrs policy [ "version" ]
    )) "where the policy declares no [version]";

  "A breaking change that makes 1.0.0" = named [ "[version]" "breaking_always_bump_major" ] (findings
    (copy {
      version.breaking_always_bump_major = true;
    })
  ) "where breaking_always_bump_major is true";

  "A feature that bumps the patch" = named [ "[version]" "features_always_bump_minor" ] (findings
    (copy {
      version.features_always_bump_minor = false;
    })
  ) "where features_always_bump_minor is false";

  "No signer" = named [ "[signers.main]" ] (signing (removeAttrs policy [
    "signers"
  ]) treeWorkflows) "where the policy declares no [signers.main]";

  "A signer that lists ci.yml" = named [ "[signers.main]" "workflow" ] (signing (copy {
    signers.main.workflow = lib.replaceStrings [ "timber.yml" ] [ "ci.yml" ] listing;
  }) treeWorkflows) "where [signers.main] lists ci.yml";

  "A signer on the branch release" = named [ "[signers.main]" "workflow" ] (signing (copy {
    signers.main.workflow = lib.replaceStrings [ "refs/heads/main" ] [ "refs/heads/release" ] listing;
  }) treeWorkflows) "where [signers.main] lists the workflow on refs/heads/release";

  "A signer that makes no move" = named [ "[signers.main]" "kinds" "promotion" ] (signing (copy {
    signers.main.kinds = [ "provenance" ];
  }) treeWorkflows) "where [signers.main] kinds leave out promotion";

  "No acceptance" = named [ "[acceptance]" ] (signing (removeAttrs policy [
    "acceptance"
  ]) treeWorkflows) "where the policy declares no [acceptance]";

  "No signer forge" = named [ "[signers.forge]" "workflow" ] (signing (
    policy
    // {
      signers = removeAttrs policy.signers [ "forge" ];
    }
  ) treeWorkflows) "where the policy declares no [signers.forge]";

  "A signer forge that leaves out an archive" = named [ "[signers.forge]" "checks" ] (signing (copy {
    signers.forge.checks = lib.tail tasks;
  }) treeWorkflows) "where [signers.forge] checks leave out an archive's task";

  "An acceptance with no verdict of an archive" = lib.concatMap (
    task:
    named [ "[acceptance]" task ] (signing (copy {
      acceptance.require = builtins.filter (
        require: (require.check or null) != task
      ) policy.acceptance.require;
    }) treeWorkflows) "where [acceptance] asks no verdict of ${task}"
  ) tasks;

  "No workflow sluice" = named [ "[signers.forge]" ".github/workflows/sluice.yml" ] (signing policy (
    lib.remove "sluice.yml" treeWorkflows
  )) "where the tree holds no .github/workflows/sluice.yml";

  "No workflow at the signer's listing" =
    named [ "[signers.main]" ".github/workflows/timber.yml" ]
      (signing policy (lib.remove "timber.yml" treeWorkflows))
      "where the tree holds no .github/workflows/timber.yml";

  "The gate has no finding" = gating gate policy;

  # Off since 30 December 2026, with the builds above, and back with them.
  # "A bolt that requires no archive of the rules" =
  #   named [ "[branches.\"bolt/*\"]" "rules:dist-wasm" ]
  #     (gating (copyGate {
  #       branches."bolt/*".require = lib.remove "rules:dist-wasm" gate.branches."bolt/*".require;
  #     }) policy)
  #     "where bolt/* requires no rules:dist-wasm";

  "The brief's archive on a host" = named [ "[place]" "brief:dist-wasm" ] (gating (copyGate {
    place."brief:dist-wasm" = [ "hosts" ];
  }) policy) "where [place] puts brief:dist-wasm on hosts";

  "A main that gives the rules' archive no system" =
    named [ "[branches.main.systems_for]" "rules:dist-wasm" ]
      (gating (
        gate
        // {
          branches = gate.branches // {
            main = gate.branches.main // {
              systems_for = removeAttrs gate.branches.main.systems_for [ "rules:dist-wasm" ];
            };
          };
        }
      ) policy)
      "where main gives rules:dist-wasm no system";

  "A main that requires no fast tests" = named [ "[branches.main]" "#check-fast" ] (gating (copyGate {
    branches.main.require = lib.remove "#check-fast" gate.branches.main.require;
  }) policy) "where main requires no #check-fast";

  "The fast tests on the pool" = named [ "[place]" "#check-fast" ] (gating (copyGate {
    place."#check-fast" = [ "forge" ];
  }) policy) "where [place] puts #check-fast on forge";

  "A pool that sets up devenv" = named [ "[pools.forge]" "setup" ] (gating (copyGate {
    pools.forge.setup = "devenv";
  }) policy) "where the pool's setup is devenv";
}

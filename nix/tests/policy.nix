# nix:test: timber's policy for Rollway, .config/timber.toml, read as
# TOML, holds what the spec versioning says of Rollway's component, its
# paths and its bump: one component, rollway, of no output, with the
# prefix v, whose paths hold each file that a version of Rollway is made
# from and no file that no host takes, and the bump that cliff.toml's
# [bump] gave (`a-version-belongs-to-a-declared-component`), and its
# signer main, the workflow timber on main, which the tree holds, with
# the acceptance of a version on main's provenance
# (`timber-signs-in-a-ci-job-by-its-workflow-identity`). Two functions,
# `findings` and `signing`, give a line for each break, each naming its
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
  ];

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
    "rust-toolchain.toml"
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
  # declares Rollway as one component of no output`, `The component's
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
      t.expect ((rollway.outputs or null) == [ ])
        "[[component]] ${name}: outputs is ${json (rollway.outputs or null)}, not []: Rollway packs no output"
      ++ t.expect (
        !(rollway ? projections)
      ) "[[component]] ${name}: projections is ${json rollway.projections}, where Rollway packs no output"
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
    # No task builds an output.
    ++
      t.expect (!(policy.build or { } ? outputs))
        "[build.outputs] is declared, ${json policy.build.outputs}, where Rollway packs no output for a task to build"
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

  # The signer main's listing: the workflow timber on main.
  listing = "https://github.com/boomdrivedev/rollway/.github/workflows/timber.yml@refs/heads/main";

  # A line for each break of the versioning requirement "timber's policy
  # lists the workflow timber as its signer main" in `policy`, where the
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
        "[acceptance] requires no provenance signed by main: ${json (policy.acceptance or null)}";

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

  "A component with an output" = named [ "[[component]]" "rollway" "outputs" ] (findings
    (copyRollway {
      outputs = [ "rollway.tar.gz" ];
    })
  ) "where the component's outputs are rollway.tar.gz";

  "A component with another prefix" = named [ "[[component]]" "rollway" "prefix" ] (findings
    (copyRollway {
      prefix = "rollway-v";
    })
  ) "where the component's prefix is rollway-v";

  "A task that builds an output" = named [ "[build.outputs]" ] (findings (copy {
    build.outputs."rollway.tar.gz".task = "rollway:dist";
  })) "where the policy declares [build.outputs]";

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

  "No workflow at the signer's listing" =
    named [ "[signers.main]" ".github/workflows/timber.yml" ]
      (signing policy (lib.remove "timber.yml" treeWorkflows))
      "where the tree holds no .github/workflows/timber.yml";
}

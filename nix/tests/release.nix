# nix:test: the tree makes no version and no tag by a command of its own,
# and the workflow release publishes each landing on main by the one step
# of timber's own action, given the registry and the drive, in a job of its
# own (`mains-ci-job-runs-timber-follow-after-its-publish`,
# `timber-action-publishes-and-follows-a-push-of-the-default-branch`,
# `a-versions-tag-names-the-commit-that-main-landed`). It reads each file
# of .github/workflows, each .sh file of the tree outside its hidden
# folders and target/, and the root's moon.yml, and release.yml line by
# line, as yamlfmt lays it out. One function, `findings`, gives a line for
# each break, naming the file; the cases run it on the tree and on copies
# that each case breaks. GitHub runs the workflow; this case holds what it
# says. flume's nix/tests/release.nix on its bolt
# flume-publishes-through-timbers-action, for Rollway's workflow and its
# scripts and tasks.
t:
let
  inherit (t) lib;
  inherit (lib.lists) findFirstIndex;

  workflowsDir = ../../.github/workflows;

  # Each .sh file under `dir`, by its path from the root, with its text,
  # outside the hidden folders, target/ and result/. Each path is joined
  # to `dir` as a path and never put in a string, so nothing is copied to
  # the store.
  scriptsUnder =
    dir: prefix:
    lib.concatMapAttrs (
      name: type:
      let
        path = "${prefix}${name}";
      in
      if type == "directory" then
        if lib.hasPrefix "." name || path == "target" || path == "result" then
          { }
        else
          scriptsUnder (dir + "/${name}") "${path}/"
      else if type == "regular" && lib.hasSuffix ".sh" name then
        { ${path} = builtins.readFile (dir + "/${name}"); }
      else
        { }
    ) (builtins.readDir dir);

  # The tree: its workflows by name, its scripts by path, and the root's
  # moon.yml, each with its text.
  tree = {
    workflows =
      if builtins.pathExists workflowsDir then
        lib.mapAttrs (name: _: builtins.readFile (workflowsDir + "/${name}")) (
          builtins.readDir workflowsDir
        )
      else
        { };
    scripts = scriptsUnder ../.. "";
    moon = builtins.readFile ../../moon.yml;
  };

  # The lines after the line `head`, up to the next at its own indent or
  # less, less the empty ones and the comments.
  blockAfter =
    indent: head: from:
    let
      at = findFirstIndex (l: l == "${indent}${head}") null from;
      after = lib.drop (at + 1) from;
      end = findFirstIndex (
        l: l != "" && builtins.match "${indent} .*" l == null
      ) (builtins.length after) after;
    in
    if at == null then
      [ ]
    else
      builtins.filter (l: l != "" && builtins.match " *#.*" l == null) (lib.take end after);

  # What a line runs or names that makes a version, a tag or a release.
  releasing = [
    {
      pattern = ".*git[- ]cliff.*";
      what = "runs git-cliff";
    }
    {
      pattern = ".*git tag.*";
      what = "runs git tag";
    }
    {
      pattern = ".*refs/tags/.*";
      what = "pushes a refs/tags/ ref";
    }
    {
      pattern = ".*gh release.*";
      what = "runs gh release";
    }
    {
      pattern = ".*set-version.*";
      what = "names set-version";
    }
  ];

  # A line for each line of `text`, other than a comment, that makes a
  # version, a tag or a release, naming `file`, the line's number and
  # what it does.
  tagging =
    file: text:
    lib.concatLists (
      lib.imap1 (
        n: line:
        lib.optionals (builtins.match " *#.*" line == null) (
          map (r: "${file}: line ${toString n} ${r.what}: ${lib.trim line}") (
            builtins.filter (r: builtins.match r.pattern line != null) releasing
          )
        )
      ) (lib.splitString "\n" text)
    );

  # A line for each break of release.yml, whose text is `text`.
  release =
    text:
    let
      file = ".github/workflows/release.yml";
      lines = lib.splitString "\n" text;
      on = blockAfter "" "on:" lines;
      permissions = blockAfter "" "permissions:" lines;
      jobs = blockAfter "" "jobs:" lines;
      publish = blockAfter "  " "publish:" jobs;
      granted = blockAfter "    " "permissions:" publish;
      concurrency = blockAfter "    " "concurrency:" publish;
      steps = blockAfter "    " "steps:" publish;
      # The names of the workflow's jobs, each at two spaces under `jobs:`.
      names = map (l: lib.removeSuffix ":" (lib.removePrefix "  " l)) (
        builtins.filter (l: builtins.match "  [a-z-]+:" l != null) jobs
      );
      json = builtins.toJSON;
    in
    t.expect (
      on == [
        "  push:"
        "    branches: [main]"
      ]
    ) "${file}: `on` is ${json on}, not a push to main alone"
    ++ t.expect (
      permissions == [ "  contents: read" ]
    ) "${file}: `permissions` is ${json permissions}, not contents: read alone"
    ++ t.expect (names == [ "publish" ]) "${file}: `jobs` are ${json names}, not publish alone"
    ++
      t.expect
        (
          granted == [
            "      contents: write"
            "      id-token: write"
            "      packages: write"
          ]
        )
        "${file}: `jobs.publish.permissions` is ${json granted}, not contents, id-token and packages: write"
    ++
      t.expect
        (
          concurrency == [
            "      group: timber-publish"
            "      cancel-in-progress: false"
          ]
        )
        "${file}: `jobs.publish.concurrency` is ${json concurrency}, not the group timber-publish with none cancelled"
    ++
      t.expect
        (
          steps == [
            "      - uses: boomdrivedev/timber-action@v1"
            "        with:"
            "          registry: \${{ vars.TIMBER_REGISTRY }}"
            "          drive: \${{ vars.TIMBER_DRIVE }}"
          ]
        )
        "${file}: `jobs.publish.steps` are ${json steps}, not timber-action@v1 alone given the registry and the drive"
    ++ lib.concatLists (
      lib.imap1 (
        n: line:
        t.expect (
          builtins.match "[^#]*run:.*" line == null
        ) "${file}: line ${toString n} runs a command of its own: ${lib.trim line}"
      ) lines
    );

  # A line for each break of the spec versioning's requirements "The tree
  # makes no version and no tag" and "The workflow release publishes each
  # landing through timber's action" in `tree`.
  findings =
    tree:
    let
      workflows = builtins.attrNames tree.workflows;
      tasks = blockAfter "" "tasks:" (lib.splitString "\n" tree.moon);
    in
    t.expect (lib.elem "release.yml" workflows) ".github/workflows/release.yml: the tree holds no workflow release"
    ++ lib.concatMap (
      name:
      t.expect (
        name == "release.yml"
      ) ".github/workflows/${name}: a workflow beside release.yml, the one workflow of the tree"
    ) workflows
    ++ lib.concatLists (lib.mapAttrsToList (name: tagging ".github/workflows/${name}") tree.workflows)
    ++ lib.concatLists (lib.mapAttrsToList tagging tree.scripts)
    ++
      lib.concatMap
        (task: t.expect (!lib.elem "  ${task}:" tasks) "moon.yml: the root project has a task ${task}")
        [
          "versions"
          "release"
        ]
    ++ lib.optionals (tree.workflows ? "release.yml") (release tree.workflows."release.yml");

  treeRelease = tree.workflows."release.yml" or "";

  # A copy of the tree whose release.yml has `from` replaced by `to`.
  replacing =
    from: to:
    tree
    // {
      workflows = tree.workflows // {
        "release.yml" = lib.replaceStrings [ from ] [ to ] treeRelease;
      };
    };
  # A copy of the tree whose release.yml ends with `lines`.
  appending =
    lines:
    tree
    // {
      workflows = tree.workflows // {
        "release.yml" = treeRelease + lines;
      };
    };

  # A failure, where no line of `found` holds each of `words`, or where
  # `copy` breaks nothing of the tree.
  named =
    words: copy: what:
    t.expect (copy != tree) "the case plants nothing ${what}"
    ++ t.expect (lib.any (line: lib.all (word: lib.hasInfix word line) words) (
      findings copy
    )) "no finding names ${lib.concatStringsSep " and " words} ${what}";
in
{
  "The workflows, the scripts and the tasks have no finding" = findings tree;

  "A second workflow" = named [ ".github/workflows/ci.yml" "beside release.yml" ] (
    tree
    // {
      workflows = tree.workflows // {
        "ci.yml" = "name: ci\n";
      };
    }
  ) "where .github/workflows holds ci.yml";

  "A workflow that tags" = named [
    "release.yml"
    "runs git tag"
  ] (appending "      - run: git tag \"$TAG\"\n") "where release.yml runs git tag";

  "A workflow that pushes a tag" =
    named [ "release.yml" "pushes a refs/tags/ ref" ]
      (appending "      - run: git push origin refs/tags/v1.0.0\n")
      "where release.yml pushes refs/tags/v1.0.0";

  "A workflow that makes a GitHub release" = named [
    "release.yml"
    "runs gh release"
  ] (appending "      - run: gh release create \"$TAG\"\n") "where release.yml runs gh release";

  "A workflow that runs git-cliff" = named [
    "release.yml"
    "runs git-cliff"
  ] (appending "      - run: git-cliff --bump\n") "where release.yml runs git-cliff";

  "A workflow that sets a version" = named [
    "release.yml"
    "names set-version"
  ] (appending "      - run: sh set-version.sh\n") "where release.yml runs set-version.sh";

  "A script that tags" = named [ "release.sh" "runs git tag" ] (
    tree
    // {
      scripts = tree.scripts // {
        "release.sh" = "#!/bin/sh\ngit tag \"$TAG\"\n";
      };
    }
  ) "where a script release.sh runs git tag";

  "A task release" = named [ "moon.yml" "task release" ] (
    tree
    // {
      moon = tree.moon + "  release:\n    command: 'sh release.sh'\n";
    }
  ) "where the root's moon.yml has a task release";

  "A workflow on a pull request too" =
    named [ "release.yml" "`on`" ]
      (replacing "    branches: [main]\n" "    branches: [main]\n  pull_request:\n")
      "where release.yml runs on pull_request too";

  "A workflow that may write" =
    named [ "release.yml" "`permissions`" ]
      (replacing "\npermissions:\n  contents: read\n" "\npermissions:\n  contents: write\n")
      "where release.yml's own permissions are contents: write";

  "A second job" =
    named [ "release.yml" "`jobs`" ]
      (appending "  build:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v5\n")
      "where release.yml has a job build";

  "A job with no identity token" = named [
    "release.yml"
    "`jobs.publish.permissions`"
  ] (replacing "      id-token: write\n" "") "where the job publish is not granted id-token: write";

  "A publish that cancels" =
    named [ "release.yml" "`jobs.publish.concurrency`" ]
      (replacing "cancel-in-progress: false" "cancel-in-progress: true")
      "where the job publish's runs cancel each other";

  "Another ref of the action" =
    named [ "release.yml" "`jobs.publish.steps`" ] (replacing "timber-action@v1" "timber-action@main")
      "where the step uses boomdrivedev/timber-action@main";

  "A step of its own" =
    let
      copy = appending "      - run: timber publish \"$GITHUB_SHA\"\n";
      what = "where the job publish has a step run: timber publish";
    in
    named [ "release.yml" "runs a command of its own" ] copy what
    ++ named [ "release.yml" "`jobs.publish.steps`" ] copy what;
}

# nix:test: the tree makes no version and no tag by a command of its own;
# .github/workflows holds sluice.yml and sluice-pr.yml, the workflows of
# sluice's pool, and timber.yml, timber's one workflow, and no other file
# (`sluice-runs-in-a-workflow-by-its-own-action@e0bc9dd12448`,
# `every-merge-and-each-deploy-runs-one-timber-workflow@9bd399a55c1e`);
# and timber.yml publishes each landing on main by the one step of
# timber's own action, given the registry, the drive and the credentials,
# in its one job
# (`a-tool-runs-in-a-workflow-only-as-one-step-of-its-own-action@f003ba29d660`,
# `a-versions-tag-names-the-commit-that-main-landed`). It reads each file
# of .github/workflows, each .sh file of the tree outside its hidden
# folders and target/, and the root's moon.yml, and timber.yml line by
# line, as yamlfmt lays it out. `timber init actions` writes timber.yml,
# and sluice's own setup writes the pool's two, so it reads no more of
# those two than their names and that they make no version. One
# function, `findings`, gives a line for each break, naming the file; the
# cases run it on the tree and on copies that each case breaks. GitHub
# runs the workflows; this case holds what they say. flume's
# nix/tests/release.nix on its bolt flume-publishes-through-timbers-action,
# for Rollway's workflows and its scripts and tasks.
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

  # The workflows that .github/workflows holds, and no other.
  expected = [
    "sluice-pr.yml"
    "sluice.yml"
    "timber.yml"
  ];

  # Whether `line` starts timber.yml's one step: timber's action, named by
  # its major version, or by the full hash of its fix build's commit where
  # that version is stuck, and by no other ref
  # (`a-tools-workflows-run-its-release-or-a-stuck-releases-fix-build@d0b19605ecdb`).
  # timber check owns this rule
  # (`each-family-rule-of-a-release-is-a-refusal-of-the-tool-that-owns-it@adeff1638602`):
  # this is a copy, which goes once timber check refuses the other refs.
  uses =
    line: builtins.match "      - uses: boomdrivedev/timber-action@(v1|[0-9a-f]{40})" line != null;

  # The lines of the step after its first: the registry, the drive and
  # the credentials it is given.
  given = [
    "        with:"
    "          registry: \${{ vars.TIMBER_REGISTRY }}"
    "          drive: \${{ vars.TIMBER_DRIVE }}"
    "          credentials: \${{ secrets.TIMBER_CREDENTIALS }}"
  ];

  # A line for each break of timber.yml, whose text is `text`.
  timber =
    text:
    let
      file = ".github/workflows/timber.yml";
      lines = lib.splitString "\n" text;
      on = blockAfter "" "on:" lines;
      jobs = blockAfter "" "jobs:" lines;
      job = blockAfter "  " "timber:" jobs;
      granted = blockAfter "    " "permissions:" job;
      concurrency = blockAfter "    " "concurrency:" job;
      steps = blockAfter "    " "steps:" job;
      # The names of the workflow's jobs, each at two spaces under `jobs:`.
      names = map (l: lib.removeSuffix ":" (lib.removePrefix "  " l)) (
        builtins.filter (l: builtins.match "  [a-z-]+:" l != null) jobs
      );
      json = builtins.toJSON;
    in
    t.expect (
      lib.elem "  push:" on && lib.elem "    branches: [main]" on
    ) "${file}: `on` is ${json on}, with no push of main"
    ++ t.expect (
      !lib.any (l: builtins.match " *pull_request(_target)?:.*" l != null) on
    ) "${file}: `on` is ${json on}, which runs on a pull request"
    ++ t.expect (lib.elem "permissions: {}" lines) "${file}: `permissions` is not {}"
    ++ t.expect (names == [ "timber" ]) "${file}: `jobs` are ${json names}, not timber alone"
    ++
      t.expect
        (
          granted == [
            "      contents: write"
            "      deployments: write"
            "      id-token: write"
            "      packages: write"
          ]
        )
        "${file}: `jobs.timber.permissions` is ${json granted}, not contents, deployments, id-token and packages: write"
    ++ t.expect (lib.elem "      cancel-in-progress: false" concurrency) "${file}: `jobs.timber.concurrency` is ${json concurrency}, where none of its runs is cancelled"
    ++
      t.expect (steps != [ ] && uses (lib.head steps) && lib.tail steps == given)
        "${file}: `jobs.timber.steps` are ${json steps}, not timber-action alone, at v1 or a commit's full hash, given the registry, the drive and the credentials"
    ++ lib.concatLists (
      lib.imap1 (
        n: line:
        t.expect (
          builtins.match "[^#]*run:.*" line == null
        ) "${file}: line ${toString n} runs a command of its own: ${lib.trim line}"
      ) lines
    );

  # A line for each break of the spec versioning's requirements "The tree
  # makes no version and no tag", "The workflow timber publishes each
  # landing through timber's action" and "The workflow timber names
  # timber's action at its major version or its fix build" in `tree`.
  findings =
    tree:
    let
      workflows = builtins.attrNames tree.workflows;
      tasks = blockAfter "" "tasks:" (lib.splitString "\n" tree.moon);
    in
    lib.concatMap (
      name:
      t.expect (lib.elem name workflows) ".github/workflows/${name}: the tree holds no workflow ${name}, one of sluice.yml, sluice-pr.yml and timber.yml"
    ) expected
    ++ lib.concatMap (
      name:
      t.expect (lib.elem name expected) ".github/workflows/${name}: a workflow beside sluice.yml, sluice-pr.yml and timber.yml, the three workflows of the tree"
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
    ++ lib.optionals (tree.workflows ? "timber.yml") (timber tree.workflows."timber.yml");

  treeTimber = tree.workflows."timber.yml" or "";

  # A copy of the tree whose workflows are `workflows`.
  holding = workflows: tree // { inherit workflows; };
  # A copy of the tree whose timber.yml has `from` replaced by `to`.
  replacing =
    from: to:
    holding (
      tree.workflows
      // {
        "timber.yml" = lib.replaceStrings [ from ] [ to ] treeTimber;
      }
    );
  # A copy of the tree whose timber.yml's step names timber's action at
  # `ref`, whatever ref the tree's names.
  at =
    ref:
    holding (
      tree.workflows
      // {
        "timber.yml" = lib.concatMapStringsSep "\n" (
          line:
          if lib.hasPrefix "      - uses: boomdrivedev/timber-action@" line then
            "      - uses: boomdrivedev/timber-action@${ref}"
          else
            line
        ) (lib.splitString "\n" treeTimber);
      }
    );
  # A copy of the tree whose timber.yml ends with `lines`.
  appending =
    lines:
    holding (
      tree.workflows
      // {
        "timber.yml" = treeTimber + lines;
      }
    );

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

  "A fourth workflow" = named [ ".github/workflows/ci.yml" "beside sluice.yml" ] (holding (
    tree.workflows
    // {
      "ci.yml" = "name: ci\n";
    }
  )) "where .github/workflows holds ci.yml";

  "No pool workflows" =
    let
      copy = holding { "timber.yml" = treeTimber; };
      what = "where .github/workflows holds timber.yml alone";
    in
    named [ ".github/workflows/sluice.yml" "holds no workflow" ] copy what
    ++ named [ ".github/workflows/sluice-pr.yml" "holds no workflow" ] copy what;

  "No workflow of timber's" = named [ ".github/workflows/timber.yml" "holds no workflow" ] (holding (
    removeAttrs tree.workflows [ "timber.yml" ]
  )) "where .github/workflows holds no timber.yml";

  "A workflow that tags" = named [
    "timber.yml"
    "runs git tag"
  ] (appending "      - run: git tag \"$TAG\"\n") "where timber.yml runs git tag";

  "A workflow that pushes a tag" =
    named [ "timber.yml" "pushes a refs/tags/ ref" ]
      (appending "      - run: git push origin refs/tags/v1.0.0\n")
      "where timber.yml pushes refs/tags/v1.0.0";

  "A workflow that makes a GitHub release" = named [
    "timber.yml"
    "runs gh release"
  ] (appending "      - run: gh release create \"$TAG\"\n") "where timber.yml runs gh release";

  "A workflow that runs git-cliff" = named [
    "timber.yml"
    "runs git-cliff"
  ] (appending "      - run: git-cliff --bump\n") "where timber.yml runs git-cliff";

  "A workflow that sets a version" = named [
    "timber.yml"
    "names set-version"
  ] (appending "      - run: sh set-version.sh\n") "where timber.yml runs set-version.sh";

  "A pool workflow that tags" = named [ "sluice.yml" "runs git tag" ] (holding (
    tree.workflows
    // {
      "sluice.yml" = (tree.workflows."sluice.yml" or "") + "      - run: git tag \"$TAG\"\n";
    }
  )) "where sluice.yml runs git tag";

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
    named [ "timber.yml" "`on`" ] (replacing "\n  push:\n" "\n  pull_request:\n  push:\n")
      "where timber.yml runs on pull_request too";

  "A workflow that may write" =
    named [ "timber.yml" "`permissions`" ]
      (replacing "\npermissions: {}\n" "\npermissions:\n  contents: write\n")
      "where timber.yml's own permissions are contents: write";

  "A second job" =
    named [ "timber.yml" "`jobs`" ]
      (appending "  build:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v5\n")
      "where timber.yml has a job build";

  "A job with no identity token" = named [
    "timber.yml"
    "`jobs.timber.permissions`"
  ] (replacing "      id-token: write\n" "") "where the job timber is not granted id-token: write";

  "A publish that cancels" =
    named [ "timber.yml" "`jobs.timber.concurrency`" ]
      (replacing "cancel-in-progress: false" "cancel-in-progress: true")
      "where the job timber's runs cancel each other";

  "The action at its major version" = findings (at "v1");

  "The action at a commit's full hash" =
    let
      hash = "0123456789abcdef0123456789abcdef01234567";
      copy = at hash;
    in
    t.expect (lib.hasInfix "timber-action@${hash}\n"
      copy.workflows."timber.yml"
    ) "the case plants no full hash"
    ++ findings copy;

  "Another ref of the action" =
    lib.concatMap
      (
        ref:
        named [
          "timber.yml"
          "`jobs.timber.steps`"
        ] (at ref) "where the step uses boomdrivedev/timber-action@${ref}"
      )
      [
        "v1.0.2"
        "main"
        "80a7b3a"
      ];

  "A step with no credentials" =
    named [ "timber.yml" "`jobs.timber.steps`" ]
      (replacing "          credentials: \${{ secrets.TIMBER_CREDENTIALS }}\n" "")
      "where the step is given no credentials";

  "A step of its own" =
    let
      copy = appending "      - run: timber publish \"$GITHUB_SHA\"\n";
      what = "where the job timber has a step run: timber publish";
    in
    named [ "timber.yml" "runs a command of its own" ] copy what
    ++ named [ "timber.yml" "`jobs.timber.steps`" ] copy what;
}

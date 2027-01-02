{ pkgs, ... }:
let
  # treefmt's rustfmt: rustup's proxy, which runs the toolchain
  # rust-toolchain.toml names, the version .prototools pins, and installs
  # its rustfmt where a host's toolchain lacks it, so treefmt and the
  # crates' format tasks run one rustfmt (each-tracked-file-has-a-formatter;
  # tools-at-their-pinned-versions).
  rustfmt = pkgs.writeShellApplication {
    name = "rustfmt";
    runtimeInputs = [ pkgs.rustup ];
    text = ''exec rustfmt "$@"'';
  };
in
{
  # A tracked file no formatter claims and no exclude names fails the check
  # (each-tracked-file-has-a-formatter): a new file type is decided in the
  # change that adds it.
  settings.on-unmatched = "fatal";

  # What no formatter owns, each with its reason
  # (each-tracked-file-has-a-formatter).
  settings.excludes = [
    # Markdown: the README, CLAUDE.md, AGENTS.md, OpenSpec's skills and its
    # specs are kept by their writers, and no task reads one for its words
    # or its form (no-task-reads-markdown).
    "*.md"
    # A design's page, laid out by hand by its writer, as Markdown is: Biome
    # here lays out JSON and JavaScript, and no formatter here lays out HTML.
    "design/research/**/*.html"
    # Written by cargo and devenv in their own layouts.
    "*.lock"
    # Rollway's two licenses, each license's text as its steward gives it,
    # with MadSwan LLC's copyright line in LICENSE-MIT
    # (each-tool-is-licensed-mit-or-apache-2-0;
    # each-tools-copyright-line-names-madswan-llc).
    "LICENSE-MIT"
    "LICENSE-APACHE"
    # Lists in gitignore syntax.
    ".gitignore"
    # Empty markers that keep OpenSpec's empty directories in the tree.
    "**/.gitkeep"
    # insta's snapshots of the brief's tables of cases, of the rules' and of
    # the command line's tables of cases and its signature's, as insta writes
    # them.
    "crates/brief/tests/brief/snapshots/*.snap"
    "crates/rules/tests/rules/snapshots/*.snap"
    "crates/rollway-command/tests/rollway/snapshots/*.snap"
    "crates/rollway-command/src/snapshots/*.snap"
    "crates/rollway-command/src/commands/snapshots/*.snap"
    "crates/rollway-command/src/resident/snapshots/*.snap"
    "crates/rollway-command/src/store/snapshots/*.snap"
    "crates/rollway-command/src/commands/milestone/snapshots/*.snap"
    "crates/rollway-command/src/commands/milestones/snapshots/*.snap"
    "crates/rollway-command/src/commands/plan/glance/snapshots/*.snap"
    # bun's snapshots of the answers of the scripts that build and pack the
    # WebAssembly modules, as bun writes them.
    "crates/rules/tests/wasm/__snapshots__/recipe.test.mjs.snap"
    # The store's events as weir's generator prints them into the rules from
    # the published schemas that devenv.yaml pins, which command:test holds byte
    # for byte to what weir writes
    # (each-stores-events-have-one-schema-and-one-generator).
    "crates/rules/src/events/**"
    # The answers of rollway:dist-cases, which it compares byte for byte with
    # what crates/rollway/dist.sh answers over each case.
    "crates/rollway/dist-cases/*/said.txt"
    # The drawing of the structure: root:lint-structure checks its format with
    # LikeC4's own formatter.
    "structure/*.c4"
    # Build outputs and caches.
    "crates/brief/dist/**"
    "crates/rollway/dist/**"
    "crates/rules/dist/**"
    "target/**"
    ".devenv/**"
    ".moon/cache/**"
  ];

  programs.rustfmt.enable = true;
  programs.rustfmt.edition = "2021";
  programs.rustfmt.package = rustfmt;

  programs.deadnix.enable = true;
  programs.nixfmt.enable = true;
  settings.formatter.deadnix.pipeline = "nix";
  settings.formatter.deadnix.priority = 1;
  settings.formatter.nixfmt.pipeline = "nix";
  settings.formatter.nixfmt.priority = 2;

  # shellcheck lints the shell scripts, then shfmt lays them out.
  programs.shellcheck.enable = true;
  programs.shfmt.enable = true;
  programs.shfmt.indent_size = 2;
  settings.formatter.shellcheck.pipeline = "shell";
  settings.formatter.shellcheck.priority = 1;
  settings.formatter.shfmt.pipeline = "shell";
  settings.formatter.shfmt.priority = 2;

  # Biome lays out biome.json, the brief's tables of cases and the test of
  # its WebAssembly module, the rules' tables of cases, of the judge, of
  # what is due, of a unit's brief, of the readings and of what came in since
  # a proposal was made, and the test of their WebAssembly module, the
  # package.json that pins the modules' binaryen, the command line's tables
  # of cases of a planning run's answers, of a draft, of the file of milestones
  # and of the settings, the answers that Boom wrote, its log of an older Rollway, the examples of what an
  # agent of a planning run writes, and the Claude Code plugin's manifest,
  # by the settings biome.json holds, the ones brief:format, brief:lint,
  # rules:format, rules:lint, command:format,
  # claude-code:format and claude-code:lint check by, so the two never
  # differ. Biome is the
  # package devenv.nix puts in the shell.
  settings.formatter.biome = {
    command = "${pkgs.biome}/bin/biome";
    options = [
      "format"
      "--write"
      "--no-errors-on-unmatched"
    ];
    includes = [
      "biome.json"
      "crates/brief/tests/briefs/*.json"
      "crates/brief/tests/composed/*.json"
      "crates/brief/tests/wasm/*.mjs"
      "crates/rules/tests/amendments/*.json"
      "crates/rules/tests/briefs/*.json"
      "crates/rules/tests/cases/*.json"
      "crates/rules/tests/due/*.json"
      "crates/rules/tests/milestones/*.json"
      "crates/rules/tests/readings/*.json"
      "crates/rules/tests/rests_on/*.json"
      "crates/rules/tests/since/*.json"
      "crates/rules/tests/waiting/*.json"
      "crates/rules/tests/signed/*.json"
      "crates/rules/tests/starts/*.json"
      "crates/rules/tests/wasm/*.mjs"
      "crates/rules/wasm-opt/package.json"
      "crates/rollway-command/tests/answers/*.json"
      "crates/rollway-command/tests/boom/*.json"
      "crates/rollway-command/tests/drafts/*.json"
      "crates/rollway-command/tests/drives/*.json"
      "crates/rollway-command/tests/milestones/*.json"
      "crates/rollway-command/tests/older/*.json"
      "crates/rollway-command/tests/settings/*.json"
      "crates/rollway-command/tests/timber/*.json"
      "plugins/boomdrive/tests/examples/*.json"
      "plugins/claude-code/.claude-plugin/*.json"
      # The settings of the drawing of the structure.
      "structure/*.json"
    ];
  };

  # .prototools is TOML under a name with no extension.
  programs.taplo.enable = true;
  settings.formatter.taplo.includes = [ ".prototools" ];
  programs.yamlfmt.enable = true;
  programs.yamlfmt.settings.formatter = {
    type = "basic";
    retain_line_breaks_single = true;
  };
  # The pool's two workflows, kept as `sluice init actions` writes them:
  # yamlfmt moves the two comments that open and close the room for the
  # repository's own steps to another indentation, and sluice then reads the
  # workflow as one it does not write. actionlint still reads them.
  settings.formatter.yamlfmt.excludes = [
    ".github/workflows/sluice.yml"
    ".github/workflows/sluice-pr.yml"
  ];
  # actionlint reads the keys and the expressions of each workflow of
  # .github/workflows, which yamlfmt only lays out: a key, a permission or
  # an expression that GitHub cannot read fails the format.
  programs.actionlint.enable = true;
}

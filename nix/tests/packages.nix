# nix:test: what the flake gives (rollway-is-released-as-millpond-is):
# each system's rollway at the tree's version, Cargo.toml's
# [workspace.package] and nothing else
# (a-build-takes-its-version-from-its-tree), its default the same
# package; its Claude Code plugin, the tree's plugins/claude-code with no
# version, at the revision that rollway's build is handed
# (plugins-come-from-the-tools-flake; no-file-of-a-tree-carries-a-version;
# a-build-names-its-revision-and-takes-nothing-from-outside-its-tree); and
# packages for the three systems alone. boom's nix/tests/packages.nix at
# boomdrivedev/boom 1cff1b1d and 61a172c2, for Rollway's package and its
# plugin.
t:
let
  inherit (t) lib outputs systems;
  workspace = (builtins.fromTOML (builtins.readFile ../../Cargo.toml)).workspace.package;

  # A flake evaluated as a commit, and as a tree with changes: the `self`
  # it is given, what that is, and the revision its build and its plugin
  # carry.
  commit = "0123456789abcdef0123456789abcdef01234567";
  revisions = [
    {
      self.rev = commit;
      as = "at the commit ${commit}";
      is = commit;
    }
    {
      self.dirtyRev = "${commit}-dirty";
      as = "of a tree with changes, ${commit}-dirty";
      is = "${commit}-dirty";
    }
  ];

  # Each system the flake gives, with its packages.
  given = lib.filter (system: outputs.packages ? ${system}) systems;
  package = system: name: outputs.packages.${system}.${name} or { };
in
{
  "The package's version is the tree's" = lib.concatMap (
    system:
    let
      version = (package system "rollway").version or "none";
    in
    t.expect (version == workspace.version)
      "packages.${system}.rollway names ${version}, not Cargo.toml's workspace version ${workspace.version}"
  ) given;

  "The default is rollway" = lib.concatMap (
    system:
    let
      default = (package system "default").name or "none";
      rollway = (package system "rollway").name or "none";
    in
    t.expect (default == rollway) "packages.${system}.default is ${default}, not ${rollway}"
  ) given;

  "The plugin is the tree's" = lib.concatMap (
    system:
    let
      plugin = package system "rollway-claude-plugin";
      src = plugin.src or null;
    in
    t.expect (src == ../../plugins/claude-code)
      "packages.${system}.rollway-claude-plugin's source is ${toString src}, not the tree's plugins/claude-code"
    ++ t.expect (
      !plugin ? version
    ) "packages.${system}.rollway-claude-plugin names the version ${plugin.version or ""}"
  ) given;

  "The plugin is at rollway's revision" = lib.concatMap (
    revision:
    let
      at = t.outputsAt revision.self;
    in
    lib.concatMap (
      system:
      let
        plugin = (at.packages.${system}.rollway-claude-plugin or { }).revision or "none";
        handed = (at.packages.${system}.rollway or { }).ROLLWAY_REVISION or "none";
      in
      t.expect (plugin == revision.is)
        "packages.${system}.rollway-claude-plugin of a flake ${revision.as} carries the revision ${plugin}, not ${revision.is}"
      ++
        t.expect (handed == revision.is)
          "packages.${system}.rollway of a flake ${revision.as} hands its build ROLLWAY_REVISION ${handed}, not ${revision.is}"
    ) (lib.filter (system: at.packages ? ${system}) systems)
  ) revisions;

  "Three systems" = t.expect (
    builtins.attrNames outputs.packages == lib.sort lib.lessThan systems
  ) "packages gives ${toString (builtins.attrNames outputs.packages)}, not ${toString systems}";
}

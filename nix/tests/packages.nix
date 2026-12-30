# nix:test: what the flake gives (rollway-is-released-as-millpond-is):
# each system's rollway, carrying the flake's revision, the commit, the
# dirty revision of a tree with changes or `unknown`, and handing its build
# the tree id of the flake's source and nothing of that revision
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree); no
# package of any system naming a version, since the flake reads none and a
# consumer takes a version as the tag it pins
# (no-file-of-a-tree-carries-a-version); its default the same package; its
# Claude Code plugin, the tree's plugins/claude-code, at the revision that
# rollway carries (plugins-come-from-the-tools-flake); and packages for the
# three systems alone. boom's nix/tests/packages.nix as boom's change
# booms-flake-gives-boom-and-its-plugin-at-one-revision leaves it, for
# Rollway's package and its plugin.
t:
let
  inherit (t) lib outputs systems;

  # Each system the flake gives, with its packages.
  given = lib.filter (system: outputs.packages ? ${system}) systems;
  package = system: name: outputs.packages.${system}.${name} or { };

  # A commit, and the dirty revision of a tree with changes beside it.
  rev = "0123456789abcdef0123456789abcdef01234567";
  dirtyRev = "fedcba9876543210fedcba9876543210fedcba98-dirty";

  # Each system's rollway of `given` gives `revision` as its `revision`.
  carries =
    at: revision:
    lib.concatMap (
      system:
      let
        carried = (at.packages.${system}.rollway or { }).revision or "none";
      in
      t.expect (
        carried == revision
      ) "packages.${system}.rollway gives ${carried} as its revision, not ${revision}"
    ) given;

  # Each system's package `name` of `given`, which rides beside rollway,
  # gives `revision` as its `revision`, the revision that its rollway
  # carries.
  atRollways =
    name: at: revision:
    lib.concatMap (
      system:
      let
        carried = (at.packages.${system}.${name} or { }).revision or "none";
      in
      t.expect (
        carried == revision
      ) "packages.${system}.${name} gives ${carried} as its revision, not ${revision}"
    ) given;
in
{
  "No package names a version" = lib.concatLists (
    lib.mapAttrsToList (
      system: packages:
      lib.concatLists (
        lib.mapAttrsToList (
          name: package:
          t.expect (!package ? version) "packages.${system}.${name} names version ${toString package.version}"
        ) packages
      )
    ) outputs.packages
  );

  "The package carries the flake's revision" =
    carries (t.outputsAt { inherit rev; }) rev ++ carries (t.outputsAt { inherit dirtyRev; }) dirtyRev;

  "A tree that git does not hold" = carries outputs "unknown";

  "The build takes nothing of the revision" = lib.concatMap (
    system:
    let
      built = attrs: (t.outputsAt attrs).packages.${system}.rollway.drvPath or "none";
    in
    t.expect (
      built { inherit rev; } == built { inherit dirtyRev; }
    ) "packages.${system}.rollway is another build at another revision of one tree"
  ) given;

  "The build is handed its tree" = lib.concatMap (
    system:
    let
      preBuild = (package system "rollway").preBuild or "none";
    in
    t.expect (lib.hasInfix "/source-tree.sh\" ${t.self})\n" preBuild) "packages.${system}.rollway's preBuild is ${builtins.toJSON preBuild}, which takes no tree id of the flake's source"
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
      src = (package system "rollway-claude-plugin").src or null;
    in
    t.expect (src == ../../plugins/claude-code)
      "packages.${system}.rollway-claude-plugin's source is ${toString src}, not the tree's plugins/claude-code"
  ) given;

  "The plugin is at rollway's revision" =
    atRollways "rollway-claude-plugin" (t.outputsAt { inherit rev; }) rev
    ++ atRollways "rollway-claude-plugin" (t.outputsAt { inherit dirtyRev; }) dirtyRev
    ++ atRollways "rollway-claude-plugin" outputs "unknown";

  "Three systems" = t.expect (
    builtins.attrNames outputs.packages == lib.sort lib.lessThan systems
  ) "packages gives ${toString (builtins.attrNames outputs.packages)}, not ${toString systems}";
}

# nix:test: what the flake gives (rollway-is-released-as-millpond-is):
# each system's rollway at the tree's version, Cargo.toml's
# [workspace.package] and nothing else
# (a-build-takes-its-version-from-its-tree), its default the same
# package, and packages for the three systems alone. boom's
# nix/tests/packages.nix at boomdrivedev/boom 1cff1b1d, for Rollway's one
# package.
t:
let
  inherit (t) lib outputs systems;
  workspace = (builtins.fromTOML (builtins.readFile ../../Cargo.toml)).workspace.package;

  # Each system the flake gives, with its packages.
  given = lib.filter (system: outputs.packages ? ${system}) systems;
  package = system: name: outputs.packages.${system}.${name} or { };

  # A commit, and the dirty revision of a tree with changes beside it.
  rev = "0123456789abcdef0123456789abcdef01234567";
  dirtyRev = "fedcba9876543210fedcba9876543210fedcba98-dirty";

  # Each system's rollway of `given` gives `revision` as its `revision`
  # and as its build's ROLLWAY_REVISION.
  carries =
    at: revision:
    lib.concatMap (
      system:
      let
        rollway = at.packages.${system}.rollway or { };
        carried = rollway.revision or "none";
        handed = rollway.ROLLWAY_REVISION or "none";
      in
      t.expect (
        carried == revision
      ) "packages.${system}.rollway gives ${carried} as its revision, not ${revision}"
      ++ t.expect (
        handed == revision
      ) "packages.${system}.rollway hands its build ${handed} as ROLLWAY_REVISION, not ${revision}"
    ) given;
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

  "The package carries the flake's revision" =
    carries (t.outputsAt { inherit rev; }) rev ++ carries (t.outputsAt { inherit dirtyRev; }) dirtyRev;

  "A tree that git does not hold" = carries outputs "unknown";

  "The default is rollway" = lib.concatMap (
    system:
    let
      default = (package system "default").name or "none";
      rollway = (package system "rollway").name or "none";
    in
    t.expect (default == rollway) "packages.${system}.default is ${default}, not ${rollway}"
  ) given;

  "Three systems" = t.expect (
    builtins.attrNames outputs.packages == lib.sort lib.lessThan systems
  ) "packages gives ${toString (builtins.attrNames outputs.packages)}, not ${toString systems}";
}

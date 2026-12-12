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

  "Three systems" = t.expect (
    builtins.attrNames outputs.packages == lib.sort lib.lessThan systems
  ) "packages gives ${toString (builtins.attrNames outputs.packages)}, not ${toString systems}";
}

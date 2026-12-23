# nix:typecheck: everything the flake gives evaluates, each system's
# rollway, its plugin, and its rules and the planning brief's composition
# as the WebAssembly modules rollway-rules-wasm and rollway-brief-wasm, to a
# derivation
# (rollway-is-released-as-millpond-is; plugins-come-from-the-tools-flake;
# rollways-flake-gives-its-rules-as-webassembly-built-for-size); and each
# git crate the packages fetch is fetched at the revision Cargo.lock names
# by its tree's hash, by sluice's check
# (a-tools-flake-takes-each-git-dependency-from-its-lock). boom's
# nix/tests/typecheck.nix at boomdrivedev/boom 1cff1b1d, for Rollway's
# package, its plugin and its WebAssembly rules, and no module of a host's
# configuration.
t:
let
  inherit (t) lib outputs systems;

  # A system's package: a derivation whose path evaluates.
  evaluates =
    system: name:
    let
      package = outputs.packages.${system}.${name} or null;
      drvPath = builtins.tryEval (builtins.seq package.drvPath true);
    in
    if !lib.isDerivation package then
      [ "packages.${system}.${name} is not a derivation" ]
    else
      t.expect drvPath.success "packages.${system}.${name} does not evaluate to a derivation";
in
{
  "Every system's packages" =
    t.expect (
      builtins.attrNames outputs.packages == lib.sort lib.lessThan systems
    ) "packages gives ${toString (builtins.attrNames outputs.packages)}, not ${toString systems}"
    ++ lib.concatMap (
      system:
      if outputs.packages ? ${system} then
        lib.concatMap (evaluates system) t.packages
      else
        [ "packages gives no ${system}" ]
    ) systems;

  # Each git package of Cargo.lock has the hash nix/packages/git-crates.nix
  # holds for it, taken at the revision Cargo.lock names, and the hash is
  # its tree's there: a package whose hash is not builds nowhere, and this
  # evaluation fetches nothing that would show it otherwise.
  "Each git crate's hash is its tree's" =
    t.checkGitCrates "nix/packages/git-crates.nix" t.cargoLock t.gitCrates
      t.trees;
}

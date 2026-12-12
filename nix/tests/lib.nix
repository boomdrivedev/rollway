# What every case reads: flake.nix imported as an attribute set, and its
# outputs called with the lock's inputs and `self` as this tree, as
# flake-compat calls them (rollway-is-released-as-millpond-is); and
# Cargo.lock's git crates, the trees of their sources where the devenv
# shell fetched them, and sluice's check of their hashes against those
# trees (a-tools-flake-takes-each-git-dependency-from-its-lock). boom's
# nix/tests/lib.nix at boomdrivedev/boom 1cff1b1d, for Rollway's flake,
# which gives no module, so it builds no system.
{
  paths,
  trees,
  gitCratesCheck,
}:
let
  inherit ((import ../inputs.nix { inherit paths; })) inputs;
  flake = import ../../flake.nix;
  outputs = flake.outputs (inputs // { inherit self; });
  # The tree by its path, never copied: the checks write nothing.
  self = outputs // {
    outPath = toString ../..;
    inherit inputs outputs;
    _type = "flake";
  };
in
{
  inherit
    flake
    inputs
    outputs
    self
    ;
  inherit (inputs.nixpkgs) lib;

  # Cargo.lock, the git crates the package fetches by their hashes, and
  # the trees of the git sources by source, as the devenv shell fetched
  # them.
  cargoLock = builtins.fromTOML (builtins.readFile ../../Cargo.lock);
  gitCrates = import ../packages/git-crates.nix;
  inherit trees;
  # sluice's check, called with this nixpkgs' lib: the file of hashes'
  # name, the lock, the crates and the trees to the list of what fails.
  checkGitCrates = import gitCratesCheck { inherit (inputs.nixpkgs) lib; };

  # The systems the flake gives: nixpkgs refuses x86_64-darwin since
  # 26.11.
  systems = [
    "aarch64-darwin"
    "aarch64-linux"
    "x86_64-linux"
  ];

  # The packages each system gives.
  packages = [
    "rollway"
    "default"
    "rollway-claude-plugin"
  ];

  # A failure where `holds` is false, as a list of what fails.
  expect = holds: what: if holds then [ ] else [ what ];
}

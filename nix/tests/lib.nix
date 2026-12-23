# What every case reads: flake.nix imported as an attribute set, and its
# outputs called with the lock's inputs and `self` as this tree, as
# flake-compat calls them (rollway-is-released-as-millpond-is): `outputs`
# with a `self` that carries neither `rev` nor `dirtyRev`, as a tree that
# git does not hold, and `outputsAt` with a `self` that also carries the
# attributes it is given, as a commit's `rev` or a tree with changes'
# `dirtyRev`, which rollway's build and its plugin carry
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree);
# and Cargo.lock's git crates, the trees of their sources where the devenv
# shell fetched them, and sluice's check of their hashes against those
# trees (a-tools-flake-takes-each-git-dependency-from-its-lock). boom's
# nix/tests/lib.nix as boom's change
# booms-flake-gives-boom-and-its-plugin-at-one-revision leaves it, for
# Rollway's flake, which gives no module of a host's configuration, so it
# builds no system.
{
  paths,
  trees,
  gitCratesCheck,
}:
let
  inherit ((import ../inputs.nix { inherit paths; })) inputs;
  flake = import ../../flake.nix;
  # The flake's outputs, and the `self` they are called with: the tree by
  # its path, never copied, since the checks write nothing, carrying
  # `attrs` too.
  at =
    attrs:
    let
      outputs = flake.outputs (inputs // { inherit self; });
      self =
        outputs
        // {
          outPath = toString ../..;
          inherit inputs outputs;
          _type = "flake";
        }
        // attrs;
    in
    {
      inherit outputs self;
    };
  inherit (at { }) outputs self;
in
{
  inherit
    flake
    inputs
    outputs
    self
    ;
  inherit (inputs.nixpkgs) lib;

  # The flake's outputs where `self` also carries `attrs`, such as
  # `{ rev = ...; }` or `{ dirtyRev = ...; }`.
  outputsAt = attrs: (at attrs).outputs;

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

  # The packages each system gives: rollway, its plugin, and its rules and
  # the planning brief's composition as WebAssembly.
  packages = [
    "rollway"
    "default"
    "rollway-claude-plugin"
    "rollway-rules-wasm"
    "rollway-brief-wasm"
  ];

  # A failure where `holds` is false, as a list of what fails.
  expect = holds: what: if holds then [ ] else [ what ];
}

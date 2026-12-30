# rollway as a nix package, for `nix profile install github:boomdrivedev/rollway/v<x.y.z>`,
# and Rollway's Claude Code plugin, rollway-claude-plugin, from the same
# tree at the same revision, for Boomdrive's set and a host's
# configuration to take from one tag (rollway-is-released-as-millpond-is;
# plugins-come-from-the-tools-flake). The development shell is devenv's
# (devenv.nix); everything else of the flake's is under nix/, the moon
# project `nix`. Rust is the version .prototools names, so the package is
# built by the compiler the checks ran with. The archives on a version's
# GitHub release, which .config/timber.toml declares, are cargo's, to run on
# a host with no Nix, and not this package, which links against the store. A
# host with Nix takes rollway from this flake at the version's tag. The flake
# reads no version, since no file of the tree carries one
# (no-file-of-a-tree-carries-a-version), and no package it gives names one. The package carries the flake's revision, the commit it
# is evaluated at, as `revision`, and its build takes nothing from outside
# its tree: the binary names the tree id of the flake's source with the
# build that made it, so two commits of the same files give one package
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree). A
# consumer takes a version as the tag it pins: `nix build
# github:boomdrivedev/rollway/v<x.y.z>` builds the commit that tag names,
# and its `revision` is that commit. Each git crate of Cargo.lock is
# fetched at the revision the lock names, by the hash
# nix/packages/git-crates.nix holds, and nothing is fetched while Nix
# evaluates (a-tools-flake-takes-each-git-dependency-from-its-lock). The
# plugin is the tree's plugins/claude-code copied whole, carrying the
# revision that rollway carries. Rollway's modules for a JavaScript host are
# files of the version, and no package of this flake
# (nix-users-take-each-tool-from-the-boomdrive-flake). boom's flake.nix as
# boom's change booms-flake-gives-boom-and-its-plugin-at-one-revision leaves
# it, for Rollway's package and its plugin: no module of a host's
# configuration.
{
  description = "rollway: the Boomdrive family's planning tool";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      ...
    }:
    let
      # The systems the family releases for: nixpkgs refuses x86_64-darwin
      # since 26.11.
      systems = [
        "aarch64-darwin"
        "aarch64-linux"
        "x86_64-linux"
      ];
      # The commit the flake is evaluated at, its dirty revision for a tree
      # with changes, or `unknown` for a tree that git does not hold: one
      # revision for every package the flake gives.
      revision = self.rev or self.dirtyRev or "unknown";
      forAll =
        f:
        nixpkgs.lib.genAttrs systems (
          system:
          f (
            import nixpkgs {
              inherit system;
              overlays = [ rust-overlay.overlays.default ];
            }
          )
        );
      rustVersion = (builtins.fromTOML (builtins.readFile ./.prototools)).rust;
    in
    {
      packages = forAll (
        pkgs:
        let
          rollway = pkgs.callPackage ./nix/packages/rollway.nix {
            inherit revision;
            rust = pkgs.rust-bin.stable.${rustVersion}.minimal;
            src = self;
            lockFile = ./Cargo.lock;
          };
        in
        {
          inherit rollway;
          default = rollway;
          rollway-claude-plugin = pkgs.callPackage ./nix/packages/claude-plugin.nix {
            inherit rollway;
            src = ./plugins/claude-code;
          };
        }
      );
    };
}

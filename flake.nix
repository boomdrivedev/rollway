# rollway as a nix package, for `nix profile install github:boomdrivedev/rollway/v<x.y.z>`
# and for Boomdrive's set and a host's configuration to take from one tag
# (rollway-is-released-as-millpond-is). The development shell is devenv's
# (devenv.nix); everything else of the flake's is under nix/, the moon
# project `nix`. Rust is the version .prototools names, so the package is
# built by the compiler the checks ran with. The release's binaries are
# cargo's, built by the release workflow to run on a host with no Nix, and
# not this package, which links against the store. The version is the
# tree's, Cargo.toml's workspace version: 0.0.0 on main, and the release's
# in the release commit its tag names (set-version.sh). A build is given
# nothing: `nix build github:boomdrivedev/rollway/v<x.y.z>` is that
# release's version (a-build-takes-its-version-from-its-tree). The binary
# names the revision it was built from, which this gives it from the
# flake's own source, since a nix build has no `.git`, and the build that
# made it. Each git crate of Cargo.lock is fetched at the revision the lock
# names, by the hash nix/packages/git-crates.nix holds, and nothing is
# fetched while Nix evaluates
# (a-tools-flake-takes-each-git-dependency-from-its-lock). boom's flake.nix
# at boomdrivedev/boom 1cff1b1d, for Rollway's one package: no plugin, no
# module and no WebAssembly.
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
      inherit ((builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package) version;
    in
    {
      packages = forAll (
        pkgs:
        let
          rollway = pkgs.callPackage ./nix/packages/rollway.nix {
            inherit version revision;
            rust = pkgs.rust-bin.stable.${rustVersion}.minimal;
            src = self;
            lockFile = ./Cargo.lock;
          };
        in
        {
          inherit rollway;
          default = rollway;
        }
      );
    };
}

# rollway's binary, built by cargo from the flake's own tree with the Rust
# .prototools pins (rollway-is-released-as-millpond-is). It carries the
# flake's revision as `revision` and no version: the flake reads none
# (no-file-of-a-tree-carries-a-version), and a consumer takes a version as
# the tag it pins. Its build takes nothing from outside its tree, that
# revision neither: it is given the tree id of the flake's source, as
# ROLLWAY_TREE, since a nix build has no `.git` for its build script to read
# (crates/rollway/build.rs;
# a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
# boom's nix/packages/boom.nix as boom's change
# booms-flake-gives-boom-and-its-plugin-at-one-revision leaves it, for
# rollway, which links no AWS-LC.
{
  lib,
  stdenv,
  gitMinimal,
  makeRustPlatform,
  rust,
  src,
  lockFile,
  revision,
}:
let
  platform = makeRustPlatform {
    cargo = rust;
    rustc = rust;
  };
in
platform.buildRustPackage {
  # A name and no version: mkDerivation asks for a version beside a pname.
  name = "rollway";
  inherit src;
  # The flake's revision, given to a consumer as `revision` and to no build.
  passthru = {
    inherit revision;
  };
  # Each git package of Cargo.lock at the revision the lock names, by the
  # hash git-crates.nix holds beside that revision
  # (a-tools-flake-takes-each-git-dependency-from-its-lock).
  cargoLock = {
    inherit lockFile;
    outputHashes = lib.mapAttrs (_: crate: crate.hash) (import ./git-crates.nix);
  };
  # bindgen's libclang and C headers, on Linux alone: LiveStore's crates
  # turn on rusqlite's `session` feature, which turns on libsqlite3-sys's
  # `buildtime_bindgen`, so bindgen runs at each build, and in the sandbox
  # on Linux it finds no libclang without the hook.
  #
  # git gives the tree id that the build is handed.
  nativeBuildInputs = [
    gitMinimal
  ]
  ++ lib.optionals stdenv.hostPlatform.isLinux [ platform.bindgenHook ];
  # SQLite built from its crate's own source, as a cargo build in the
  # devenv shell builds it: libsqlite3-sys's bundled SQLite, which
  # rusqlite's `bundled` feature asks for. nixpkgs' cargoSetupHook sets the
  # variable to 1 before configure, to take a system SQLite that this
  # package does not give, so it is set to 0 after it.
  postConfigure = ''
    export LIBSQLITE3_SYS_USE_PKG_CONFIG=0
  '';
  # The sandbox has no checkout to ask for the tree, so weir's script gives
  # the id that git gives the files of the flake's source, which are the
  # commit's.
  preBuild = ''
    ROLLWAY_TREE=$(sh "$cargoDeps/weir-git-tree-0.0.0/source-tree.sh" ${src})
    export ROLLWAY_TREE
  '';
  cargoBuildFlags = [
    "-p"
    "rollway"
  ];
  # The tests run in the devenv shell, through moon.
  doCheck = false;
  meta = {
    description = "The Boomdrive family's planning tool";
    homepage = "https://github.com/boomdrivedev/rollway";
    license = with lib.licenses; [
      asl20
      mit
    ];
    mainProgram = "rollway";
  };
}

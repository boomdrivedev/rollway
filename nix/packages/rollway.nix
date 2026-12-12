# rollway's binary, built by cargo from the flake's own tree with the Rust
# .prototools pins (rollway-is-released-as-millpond-is). Its version is
# the one the flake reads from Cargo.toml's [workspace.package] and
# nothing else, so a build of a release's tag is the release's version and
# a build of main is 0.0.0 (a-build-takes-its-version-from-its-tree;
# main-names-version-0-0-0). The binary names `revision`, the flake's own
# source's, since a nix build has no `.git` for its build script to read
# (crates/rollway/build.rs). boom's nix/packages/boom.nix at
# boomdrivedev/boom 1cff1b1d, for rollway, which links no AWS-LC.
{
  lib,
  stdenv,
  makeRustPlatform,
  rust,
  src,
  lockFile,
  version,
  revision,
}:
let
  platform = makeRustPlatform {
    cargo = rust;
    rustc = rust;
  };
in
platform.buildRustPackage {
  pname = "rollway";
  inherit version src;
  # The flake's revision, given to a consumer as `revision` and to the
  # build as ROLLWAY_REVISION, which crates/rollway/build.rs reads.
  env.ROLLWAY_REVISION = revision;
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
  nativeBuildInputs = lib.optionals stdenv.hostPlatform.isLinux [ platform.bindgenHook ];
  # SQLite built from its crate's own source, as a cargo build in the
  # devenv shell builds it: libsqlite3-sys's bundled SQLite, which
  # rusqlite's `bundled` feature asks for. nixpkgs' cargoSetupHook sets the
  # variable to 1 before configure, to take a system SQLite that this
  # package does not give, so it is set to 0 after it.
  postConfigure = ''
    export LIBSQLITE3_SYS_USE_PKG_CONFIG=0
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
    license = lib.licenses.mit;
    mainProgram = "rollway";
  };
}

# One crate of Rollway's as a WebAssembly module and its bindings for a
# JavaScript host: the crate that `crate` names, `rollway-rules` or
# `rollway-brief`, built for size by cargo from the flake's own tree with
# the Rust .prototools pins and run through wasm-opt, by the modules' one
# recipe, crates/rules/build-wasm.sh, which each module's test builds it
# with too, so the module that the cloud runs is the one that rules:test
# or brief:test holds to its tables of cases
# (a-tools-webassembly-module-has-one-recipe-built-for-size;
# rollways-flake-gives-its-rules-as-webassembly-built-for-size;
# rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run;
# rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun).
# It carries the rollway package's revision and no version
# (no-file-of-a-tree-carries-a-version;
# a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
# boom's nix/packages/boom-judge-wasm.nix at boomdrivedev/boom 82fa703d,
# for a crate by its name
# (booms-flake-gives-booms-webassembly-judge-as-a-package;
# booms-webassembly-judge-is-built-for-size).
{
  lib,
  stdenv,
  makeRustPlatform,
  jq,
  wasm-bindgen-cli_0_2_127,
  binaryen,
  rust,
  src,
  lockFile,
  revision,
  # The crate that it builds, and what the module is.
  crate,
  description,
}:
let
  platform = makeRustPlatform {
    cargo = rust;
    rustc = rust;
  };
in
stdenv.mkDerivation {
  # A name and no version: mkDerivation asks for a version beside a pname.
  name = "${crate}-wasm";
  inherit src;
  # Cargo.lock's crates, each git package at the revision the lock names by
  # the hash git-crates.nix holds beside it, vendored so that cargo builds
  # offline (a-tools-flake-takes-each-git-dependency-from-its-lock). cargo
  # resolves the whole workspace, so the whole lock is vendored, and it
  # builds the one crate alone.
  cargoDeps = platform.importCargoLock {
    inherit lockFile;
    outputHashes = lib.mapAttrs (_: crate: crate.hash) (import ./git-crates.nix);
  };
  nativeBuildInputs = [
    rust
    platform.cargoSetupHook
    # Reads the target directory from cargo (crates/rules/build-wasm.sh).
    jq
    # The wasm-bindgen CLI at the release that the workspace pins the crate
    # wasm-bindgen to, `=0.2.127`, which nix:test holds to Cargo.lock
    # (tools-at-their-pinned-versions).
    wasm-bindgen-cli_0_2_127
    # wasm-opt, which builds the module for size: binaryen of the flake's
    # nixpkgs, which devenv.nix takes too and asserts the release of, so
    # the modules' tests run the same wasm-opt, and which nix:test holds to that
    # release (tools-at-their-pinned-versions).
    binaryen
  ];
  buildPhase = ''
    runHook preBuild
    sh crates/rules/build-wasm.sh ${crate} module
    runHook postBuild
  '';
  installPhase = ''
    runHook preInstall
    cp -R module "$out"
    runHook postInstall
  '';
  # The tests run in the devenv shell, through moon.
  doCheck = false;
  passthru = {
    # The wasm-bindgen CLI that it builds with, whose version nix:test reads.
    wasmBindgen = wasm-bindgen-cli_0_2_127;
    # The binaryen that it builds with, whose version nix:test reads.
    wasmOpt = binaryen;
    # The rollway package's revision.
    inherit revision;
  };
  meta = {
    inherit description;
    homepage = "https://github.com/boomdrivedev/rollway";
    license = [
      lib.licenses.mit
      lib.licenses.asl20
    ];
  };
}

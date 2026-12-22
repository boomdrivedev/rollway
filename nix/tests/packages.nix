# nix:test: what the flake gives (rollway-is-released-as-millpond-is):
# each system's rollway, carrying the flake's revision, the commit, the
# dirty revision of a tree with changes or `unknown`, and handing its build
# that revision
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree); no
# package of any system naming a version, since the flake reads none and a
# consumer takes a version as the tag it pins
# (no-file-of-a-tree-carries-a-version); its default the same package; its
# Claude Code plugin, the tree's plugins/claude-code, at the revision that
# rollway carries (plugins-come-from-the-tools-flake); its rules as
# WebAssembly, rollway-rules-wasm, at the revision that rollway carries,
# built by the script that rules:test builds the module with, with the
# wasm-bindgen CLI at the version Cargo.lock locks and the wasm-opt of the
# binaryen release devenv.nix asserts
# (rollways-flake-gives-its-rules-as-webassembly-built-for-size;
# tools-at-their-pinned-versions); and packages for the three systems
# alone. boom's nix/tests/packages.nix as boom's change
# booms-flake-gives-boom-and-its-plugin-at-one-revision leaves it, for
# Rollway's package and its plugin, with boom's cases of boom-judge-wasm
# at boomdrivedev/boom 82fa703d for Rollway's WebAssembly rules: "The
# WebAssembly rules are at rollway's revision", "The WebAssembly rules are
# built by the crate's script", "The WebAssembly rules' wasm-bindgen is
# Cargo.lock's" and "The WebAssembly rules' wasm-opt is the shell's".
t:
let
  inherit (t) lib outputs systems;

  # The version Cargo.lock locks for the crate wasm-bindgen.
  wasmBindgen =
    (lib.findFirst (locked: locked.name == "wasm-bindgen") {
      version = "none";
    } t.cargoLock.package).version;
  # The binaryen release devenv.nix asserts of the flake's nixpkgs, which
  # the shell's wasm-opt is.
  binaryen =
    let
      asserted = lib.findFirst (match: match != null) [ "none" ] (
        map (builtins.match " *assert flakePkgs\\.binaryen\\.version == \"(.*)\";") (
          lib.splitString "\n" (builtins.readFile ../../devenv.nix)
        )
      );
    in
    builtins.head asserted;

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

  # Each system's package `name` of `given`, which rides beside rollway,
  # gives `revision` as its `revision`, the revision that its rollway
  # carries.
  atRollways =
    name: at: revision:
    lib.concatMap (
      system:
      let
        carried = (at.packages.${system}.${name} or { }).revision or "none";
      in
      t.expect (
        carried == revision
      ) "packages.${system}.${name} gives ${carried} as its revision, not ${revision}"
    ) given;
in
{
  "No package names a version" = lib.concatLists (
    lib.mapAttrsToList (
      system: packages:
      lib.concatLists (
        lib.mapAttrsToList (
          name: package:
          t.expect (!package ? version) "packages.${system}.${name} names version ${toString package.version}"
        ) packages
      )
    ) outputs.packages
  );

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

  "The plugin is the tree's" = lib.concatMap (
    system:
    let
      src = (package system "rollway-claude-plugin").src or null;
    in
    t.expect (src == ../../plugins/claude-code)
      "packages.${system}.rollway-claude-plugin's source is ${toString src}, not the tree's plugins/claude-code"
  ) given;

  "The plugin is at rollway's revision" =
    atRollways "rollway-claude-plugin" (t.outputsAt { inherit rev; }) rev
    ++ atRollways "rollway-claude-plugin" (t.outputsAt { inherit dirtyRev; }) dirtyRev
    ++ atRollways "rollway-claude-plugin" outputs "unknown";

  "The WebAssembly rules are at rollway's revision" =
    atRollways "rollway-rules-wasm" (t.outputsAt { inherit rev; }) rev
    ++ atRollways "rollway-rules-wasm" (t.outputsAt { inherit dirtyRev; }) dirtyRev
    ++ atRollways "rollway-rules-wasm" outputs "unknown";

  "The WebAssembly rules are built by the crate's script" = lib.concatMap (
    system:
    let
      buildPhase = (package system "rollway-rules-wasm").buildPhase or "none";
    in
    t.expect (lib.hasInfix "crates/rules/build-wasm.sh" buildPhase) "packages.${system}.rollway-rules-wasm's buildPhase runs ${builtins.toJSON buildPhase}, not crates/rules/build-wasm.sh"
  ) given;

  "The WebAssembly rules' wasm-bindgen is Cargo.lock's" = lib.concatMap (
    system:
    let
      cli = (package system "rollway-rules-wasm").wasmBindgen.version or "none";
    in
    t.expect (cli == wasmBindgen)
      "packages.${system}.rollway-rules-wasm builds with wasm-bindgen ${cli}, not Cargo.lock's ${wasmBindgen}"
  ) given;

  "The WebAssembly rules' wasm-opt is the shell's" = lib.concatMap (
    system:
    let
      wasmOpt = (package system "rollway-rules-wasm").wasmOpt.version or "none";
    in
    t.expect (wasmOpt == binaryen)
      "packages.${system}.rollway-rules-wasm builds with binaryen ${wasmOpt}, not devenv.nix's ${binaryen}"
  ) given;

  "Three systems" = t.expect (
    builtins.attrNames outputs.packages == lib.sort lib.lessThan systems
  ) "packages gives ${toString (builtins.attrNames outputs.packages)}, not ${toString systems}";
}

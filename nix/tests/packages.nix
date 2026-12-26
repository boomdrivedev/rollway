# nix:test: what the flake gives (rollway-is-released-as-millpond-is):
# each system's rollway, carrying the flake's revision, the commit, the
# dirty revision of a tree with changes or `unknown`, and handing its build
# the tree id of the flake's source and nothing of that revision
# (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree); no
# package of any system naming a version, since the flake reads none and a
# consumer takes a version as the tag it pins
# (no-file-of-a-tree-carries-a-version); its default the same package; its
# Claude Code plugin, the tree's plugins/claude-code, at the revision that
# rollway carries (plugins-come-from-the-tools-flake); its two
# WebAssembly modules, rollway-rules-wasm and rollway-brief-wasm, at the
# revision that rollway carries, each built on its own crate by the script
# that rules:test and brief:test build the modules with, with the
# wasm-bindgen CLI at the version Cargo.lock locks and the wasm-opt of the
# binaryen release devenv.nix asserts
# (rollways-flake-gives-its-rules-as-webassembly-built-for-size;
# a-tools-webassembly-module-has-one-recipe-built-for-size;
# tools-at-their-pinned-versions); and packages for the three systems
# alone. boom's nix/tests/packages.nix as boom's change
# booms-flake-gives-boom-and-its-plugin-at-one-revision leaves it, for
# Rollway's package and its plugin, with boom's cases of boom-judge-wasm
# at boomdrivedev/boom 82fa703d for each of Rollway's WebAssembly modules:
# its revision, its script, its wasm-bindgen and its wasm-opt.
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

  # Each system's rollway of `given` gives `revision` as its `revision`.
  carries =
    at: revision:
    lib.concatMap (
      system:
      let
        carried = (at.packages.${system}.rollway or { }).revision or "none";
      in
      t.expect (
        carried == revision
      ) "packages.${system}.rollway gives ${carried} as its revision, not ${revision}"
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

  # The crates that the flake gives as WebAssembly modules, and the name of
  # each one's package.
  crates = [
    "rollway-rules"
    "rollway-brief"
  ];
  module = crate: "${crate}-wasm";
  modules = map module crates;

  # What `check` gives for each system of `given` and each module: it takes
  # the system, the module's crate and its package's name.
  eachModule =
    check:
    lib.concatMap (system: lib.concatMap (crate: check system crate (module crate)) crates) given;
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

  "The build takes nothing of the revision" = lib.concatMap (
    system:
    let
      built = attrs: (t.outputsAt attrs).packages.${system}.rollway.drvPath or "none";
    in
    t.expect (
      built { inherit rev; } == built { inherit dirtyRev; }
    ) "packages.${system}.rollway is another build at another revision of one tree"
  ) given;

  "The build is handed its tree" = lib.concatMap (
    system:
    let
      preBuild = (package system "rollway").preBuild or "none";
    in
    t.expect (lib.hasInfix "/source-tree.sh\" ${t.self})\n" preBuild) "packages.${system}.rollway's preBuild is ${builtins.toJSON preBuild}, which takes no tree id of the flake's source"
  ) given;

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

  "Each WebAssembly module is at rollway's revision" = lib.concatMap (
    name:
    atRollways name (t.outputsAt { inherit rev; }) rev
    ++ atRollways name (t.outputsAt { inherit dirtyRev; }) dirtyRev
    ++ atRollways name outputs "unknown"
  ) modules;

  "Each WebAssembly module is built by the one script on its own crate" = eachModule (
    system: crate: name:
    let
      buildPhase = (package system name).buildPhase or "none";
    in
    t.expect (lib.hasInfix "crates/rules/build-wasm.sh ${crate} " buildPhase) "packages.${system}.${name}'s buildPhase runs ${builtins.toJSON buildPhase}, not crates/rules/build-wasm.sh on ${crate}"
  );

  "Each WebAssembly module's wasm-bindgen is Cargo.lock's" = eachModule (
    system: _: name:
    let
      cli = (package system name).wasmBindgen.version or "none";
    in
    t.expect (
      cli == wasmBindgen
    ) "packages.${system}.${name} builds with wasm-bindgen ${cli}, not Cargo.lock's ${wasmBindgen}"
  );

  "Each WebAssembly module's wasm-opt is the shell's" = eachModule (
    system: _: name:
    let
      wasmOpt = (package system name).wasmOpt.version or "none";
    in
    t.expect (
      wasmOpt == binaryen
    ) "packages.${system}.${name} builds with binaryen ${wasmOpt}, not devenv.nix's ${binaryen}"
  );

  "Three systems" = t.expect (
    builtins.attrNames outputs.packages == lib.sort lib.lessThan systems
  ) "packages gives ${toString (builtins.attrNames outputs.packages)}, not ${toString systems}";
}

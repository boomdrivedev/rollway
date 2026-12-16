{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

let
  # proto from its own release build: nixpkgs trails it by minor versions or
  # more. Linux takes the static musl build, so no loader needs patching.
  proto =
    let
      version = "0.63.1";
      system = pkgs.stdenv.hostPlatform.system;
      target =
        {
          aarch64-darwin = "aarch64-apple-darwin";
          x86_64-darwin = "x86_64-apple-darwin";
          aarch64-linux = "aarch64-unknown-linux-musl";
          x86_64-linux = "x86_64-unknown-linux-musl";
        }
        .${system} or (throw "proto ${version}: no release build for ${system}");
      hashes = {
        aarch64-apple-darwin = "8bfde4c862381eeb6e82d0858bb6215732cbd1e384e4eae45da8fa08095e0ffd";
        x86_64-apple-darwin = "aaaff78c7125de1b765f00177f35da75ee16fb1363e07632ace27213ff5d893b";
        aarch64-unknown-linux-musl = "111f5b6a38d3979ebafbc095c8d91ef69c99d1f018addb3582179d4ab91b3441";
        x86_64-unknown-linux-musl = "8596b98ccd833d1203e71931ba25e866d3239f9d3859c922a035a7b830f29d17";
      };
    in
    pkgs.stdenvNoCC.mkDerivation {
      pname = "proto";
      inherit version;
      src = pkgs.fetchurl {
        url = "https://github.com/moonrepo/proto/releases/download/v${version}/proto_cli-${target}.tar.xz";
        sha256 = hashes.${target};
      };
      sourceRoot = "proto_cli-${target}";
      installPhase = ''
        runHook preInstall
        install -Dm755 -t $out/bin proto proto-shim
        runHook postInstall
      '';
    };

  # The application toolchain .prototools pins (moon and Rust), on PATH.
  # proto's home is this repository's, in the git common dir so every
  # worktree shares it, and only this repository's pins are read.
  protoHome = ''
    PROTO_HOME="$(${lib.getExe pkgs.git} rev-parse --path-format=absolute --git-common-dir)/proto"
    export PROTO_HOME
  '';
  activate = ''
    ${protoHome}
    eval "$(${proto}/bin/proto activate bash --export --no-bin --config-mode upwards 2>/dev/null)"
  '';

  # OpenSpec, which root:specs and root:changes validate with: the release
  # the family's kits pin, built as nixpkgs builds its older one. Bump the
  # version, then each hash from the mismatch the build reports.
  openspecVersion = "1.14.3";
  openspec = pkgs.openspec.overrideAttrs (
    finalAttrs: _: {
      version = openspecVersion;
      src = pkgs.fetchFromGitHub {
        owner = "Fission-AI";
        repo = "OpenSpec";
        tag = "v${finalAttrs.version}";
        hash = "sha256-tdTX0nkDe/aNZgLckh6/B6BtoSb40w0Y5qzg+d1LjHU=";
      };
      pnpmDeps = pkgs.fetchPnpmDeps {
        inherit (finalAttrs) pname version src;
        pnpm = pkgs.pnpm_10;
        fetcherVersion = 3;
        hash = "sha256-fKm4sBdTDeQfIiE0k301jtRbiuJrBE7YIEBu8RZxuXI=";
      };
    }
  );

  # Claude Code, run by the plugin's check (claude-code:typecheck) through
  # plugins/validate.sh and plugins/claude.sh: the release the hosts run,
  # so the plugin is checked against the engine its users run, every host
  # against one engine, and never the user's own `claude`, which may be a
  # wrapper adding options of its own (tools-at-their-pinned-versions).
  # boom's devenv.nix at boomdrivedev/boom aeab020f pins it so, at this
  # release; it moves as boom's moves. Bump the version and the four
  # checksums from the release's manifest.zst.json.
  claudeVersion = "2.1.327";
  claudeAssets = {
    aarch64-darwin = {
      platform = "darwin-arm64";
      sha256 = "bba95782cd2be6baa993d93fe35719eb7a168ce8cfb12b9967e84f2f31341abb";
    };
    x86_64-darwin = {
      platform = "darwin-x64";
      sha256 = "61e0618f147caa94eebfc4b3a5011c95f8ed355fc387fc7597ca58958d942567";
    };
    aarch64-linux = {
      platform = "linux-arm64";
      sha256 = "2f2201df61973fc0637e5e50c0c81c75884bec3ca7eed856e3242ab4cfb22e17";
    };
    x86_64-linux = {
      platform = "linux-x64";
      sha256 = "a7ba3640f5c656d697b743c20bcfa4470e8b4e88aa352be82dafe3041d5f8961";
    };
  };
  claudeAsset = claudeAssets.${pkgs.stdenv.hostPlatform.system};
  claude = pkgs.stdenvNoCC.mkDerivation {
    pname = "claude-code";
    version = claudeVersion;
    src = pkgs.fetchurl {
      url = "https://downloads.claude.ai/claude-code-releases/${claudeVersion}/${claudeAsset.platform}/claude.zst";
      inherit (claudeAsset) sha256;
    };
    dontUnpack = true;
    # The binary carries its program after the runtime; stripping drops it.
    dontStrip = true;
    nativeBuildInputs = [
      pkgs.zstd
      pkgs.makeBinaryWrapper
    ]
    ++ lib.optionals pkgs.stdenv.hostPlatform.isElf [ pkgs.autoPatchelfHook ];
    installPhase = ''
      mkdir -p $out/bin
      unzstd -q $src -o $out/bin/.claude
      chmod 755 $out/bin/.claude
      makeWrapper $out/bin/.claude $out/bin/claude \
        --set DISABLE_AUTOUPDATER 1 \
        --set DISABLE_INSTALLATION_CHECKS 1
    '';
  };

  # The flake's checks' tools (nix/moon.yml): the nix that nix:typecheck
  # and nix:test evaluate with, and the statix that nix:lint runs, as
  # boom's are pinned (boomdrivedev/boom 1cff1b1d). nixpkgs' builds, pinned
  # by devenv.lock and asserted to be these versions, so every host that
  # runs the gate runs the same (tools-at-their-pinned-versions).
  # treefmt.nix's nixfmt and deadnix are from the same nixpkgs. The nix is
  # reached by its path, ROLLWAY_FLAKE_NIX, and is not on PATH, where the
  # host's own nix, which devenv runs on, stays.
  flakeNix =
    assert pkgs.nix.version == "2.34.8";
    pkgs.nix;
  statix =
    assert pkgs.statix.version == "0.5.8-unstable-2026-07-17";
    pkgs.statix;

  # cargo-deny, which root:licenses runs over the license of each crate
  # that the workspace's build resolves, by deny.toml
  # (a-tools-dependencies-leave-its-license-free;
  # the-gates-use-cargo-deny-ast-grep-and-gitleaks): nixpkgs' build, pinned
  # by devenv.lock and asserted to be this version, boom's
  # (tools-at-their-pinned-versions).
  cargoDeny =
    assert pkgs.cargo-deny.version == "0.20.2";
    pkgs.cargo-deny;

  # wasm-opt, which builds Rollway's rules as a WebAssembly module for size
  # (crates/rules/build-wasm.sh;
  # rollways-flake-gives-its-rules-as-webassembly-built-for-size): binaryen
  # of the flake's nixpkgs, as flake.lock locks it, the build the flake's
  # rollway-rules-wasm runs, so rules:test and the flake's package run one
  # wasm-opt. nixpkgs names no binaryen by its release, and this shell's
  # nixpkgs gives another. Asserted to be this release, which nix:test
  # reads (tools-at-their-pinned-versions). boom's binaryen in its
  # devenv.nix at boomdrivedev/boom 82fa703d.
  flakePkgs =
    (import ./nix/inputs.nix { }).inputs.nixpkgs.legacyPackages.${pkgs.stdenv.hostPlatform.system};
  binaryen =
    assert flakePkgs.binaryen.version == "133";
    flakePkgs.binaryen;
in
{
  # The system tools are this file's, pinned by devenv.lock; moon and Rust
  # are .prototools', installed by the rollway:proto:install task on
  # entering the shell and activated by enterShell. OpenSpec is the release
  # pinned above, never the host's (tools-at-their-pinned-versions).
  packages = [
    pkgs.git
    proto
    openspec
    # Biome lays out and lints the rules' table of cases and the test of
    # their WebAssembly module, by the settings biome.json holds: treefmt
    # runs it, and rules:format checks by it.
    pkgs.biome
    # The rules built as WebAssembly and held to the table of cases
    # (crates/rules/test-wasm.sh): bun runs the module's test, jq reads the
    # target directory from cargo, and the wasm-bindgen CLI writes the
    # module's bindings. The CLI is the release of the crate wasm-bindgen
    # that crates/rules/Cargo.toml pins with `=0.2.127`.
    pkgs.bun
    pkgs.jq
    pkgs.wasm-bindgen-cli_0_2_127
    # wasm-opt, which builds that module for size, the flake's binaryen.
    binaryen
    # bindgen's libclang and C headers from nixpkgs, on each system: the
    # hook sets LIBCLANG_PATH and BINDGEN_EXTRA_CLANG_ARGS. LiveStore's
    # crates, which the drive's store takes at the revision weir's
    # workspace names, turn on rusqlite's `session` feature, which turns on
    # libsqlite3-sys's `buildtime_bindgen`, so bindgen builds SQLite's
    # bindings at each build of libsqlite3-sys. Without the hook, bindgen
    # finds the host's libclang, which the tree does not pin
    # (tools-at-their-pinned-versions).
    pkgs.rustPlatform.bindgenHook
    # The flake's lint (nix/moon.yml).
    statix
    # The plugin's check: Claude Code validates the plugin
    # (claude-code:typecheck), and jq, above, writes a version into the
    # copy it validates (plugins/validate.sh).
    claude
    # The license of each crate that the workspace's build resolves
    # (root:licenses; deny.toml).
    cargoDeny
  ];

  # The flake's checks (nix/check.sh): the pinned nix by its path, and the
  # flake's inputs as flake.lock locks them (nix/inputs.nix), fetched by
  # this shell outside the gate's sandbox and given to nix:typecheck and
  # nix:test by their store paths, which they read with no network and no
  # nix daemon, so every host evaluates the flake against the inputs the
  # lock pins (tools-at-their-pinned-versions).
  env.ROLLWAY_FLAKE_NIX = "${flakeNix}/bin/nix";
  env.ROLLWAY_FLAKE_INPUTS = builtins.toJSON (import ./nix/inputs.nix { }).paths;
  # And each git source of Cargo.lock at the revision it names, by its
  # tree's store path, fetched by sluice's nix/git-trees.nix at the release
  # devenv.yaml's input `sluice` names, with sluice's check of the git
  # crates' hashes against those trees, which nix:typecheck calls on
  # nix/packages/git-crates.nix
  # (a-tools-flake-takes-each-git-dependency-from-its-lock). A release
  # that changes either one's arguments fails nix:typecheck in the change
  # that moves it.
  env.ROLLWAY_GIT_TREES = builtins.toJSON (
    import "${inputs.sluice}/nix/git-trees.nix" {
      lock = builtins.fromTOML (builtins.readFile ./Cargo.lock);
    }
  );
  env.ROLLWAY_GIT_CRATES_CHECK = "${inputs.sluice}/nix/tests/git-crates.nix";

  # moon's task archives (.moon/cache/outputs) are a link into the git common
  # dir, so every worktree shares them. The rest of .moon/cache records the
  # checkout's absolute paths and stays its own.
  enterShell = ''
    if _moon_root="$(git rev-parse --show-toplevel 2>/dev/null)" &&
      _moon_common="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)"; then
      _moon_cache="$_moon_root/.moon/cache"
      [ -L "$_moon_cache" ] && rm -f "$_moon_cache"
      mkdir -p "$_moon_common/moon-outputs" "$_moon_cache"
      if [ ! -L "$_moon_cache/outputs" ]; then
        rm -rf "$_moon_cache/outputs"
        ln -s "$_moon_common/moon-outputs" "$_moon_cache/outputs"
      fi
      # moon puts $MOON_HOME/bin on every task's PATH too: this repository's,
      # beside proto's, so no moon of the user's runs in a task.
      MOON_HOME="$_moon_common/moon-home"
      export MOON_HOME
    fi
    unset _moon_root _moon_common _moon_cache
    # A sluice run is handed its share of the host's cores (SLUICE_JOBS):
    # cargo builds and runs tests with that many, so the runs the host's
    # bound lets go at once share its cores rather than each taking them
    # all. A session's own shell, with no SLUICE_JOBS, keeps every core.
    if [ -n "''${SLUICE_JOBS:-}" ]; then
      CARGO_BUILD_JOBS="$SLUICE_JOBS"
      RUST_TEST_THREADS="$SLUICE_JOBS"
      export CARGO_BUILD_JOBS RUST_TEST_THREADS
    fi
    # Only activates: sluice sources this inside its executor, where
    # nothing may be installed.
    ${activate}
  '';

  # The versions .prototools lists, installed on entering the shell, before
  # enterShell activates them and before devenv's own treefmt run formats
  # with the pinned rustfmt. Rust is rustup's first, with the components
  # and the target rust-toolchain.toml names: proto's own install of it
  # leaves them out. A task, not part of enterShell: the script
  # `devenv print-dev-env` prints holds enterShell and none of the tasks, so
  # a check run sourcing it never installs.
  tasks."rollway:proto:install" = {
    exec = ''
      cd "$(${lib.getExe pkgs.git} rev-parse --show-toplevel)"
      ${pkgs.rustup}/bin/rustup toolchain install
      ${protoHome}
      ${proto}/bin/proto install --config-mode upwards
    '';
    before = [
      "devenv:enterShell"
      "devenv:treefmt:run"
    ];
  };

  treefmt.enable = true;
  treefmt.config = {
    imports = [ ./treefmt.nix ];
    # The tree is found from where treefmt runs, by this file, rather than
    # devenv's evaluated root written into the wrapper.
    projectRootFile = "devenv.nix";
  };

  # The floor under every commit, installed into the common hooks directory
  # on `devenv shell`: convco refuses a message that is not a conventional
  # commit (.versionrc), and treefmt formats what the commit stages.
  git-hooks.hooks = {
    convco = {
      enable = true;
      settings.configPath = ".versionrc";
    };
    treefmt.enable = true;
  };

  # devenv 2.4 installs the hook with an absolute config path into the hooks
  # directory every worktree shares; a plain `prek install` writes no path,
  # and prek reads the config at the top of the worktree the commit is in.
  # Remove this once devenv installs without the absolute path
  # (cachix/devenv#3270).
  tasks."devenv:git-hooks:install".exec = lib.mkForce ''
    set -euo pipefail
    hooks="$(${lib.getExe pkgs.git} rev-parse --path-format=absolute --git-path hooks)"
    for type in pre-commit commit-msg; do
      if ! grep -q 'File generated by prek' "$hooks/$type" 2>/dev/null || grep -q -- '--config=' "$hooks/$type"; then
        ${lib.getExe config.git-hooks.package} install --force -t "$type"
      fi
    done
  '';
}

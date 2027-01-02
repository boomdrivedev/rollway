{
  pkgs,
  lib,
  inputs,
  ...
}:

let
  # nixpkgs trails proto by minor versions or more, so this takes its release
  # build: the static musl one on Linux, which needs no patched loader.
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

  # In the git common dir, so every worktree shares one proto home.
  protoHome = ''
    PROTO_HOME="$(${lib.getExe pkgs.git} rev-parse --path-format=absolute --git-common-dir)/proto"
    export PROTO_HOME
  '';
  # Beside bun, proto puts the folder of the person's own bun programs before the
  # other tools, where a `moon` of theirs would run in place of the listed one. So
  # the first entry of that folder, proto's, goes.
  activate = ''
    ${protoHome}
    eval "$(${proto}/bin/proto activate bash --export --no-bin --config-mode upwards 2>/dev/null)"
    _bun_own=":''${BUN_INSTALL:-$HOME/.bun}/bin:"
    PATH="''${PATH/"$_bun_own"/:}"
    unset _bun_own
  '';

  # nixpkgs trails OpenSpec. To bump: the version, then each hash from the
  # mismatch the build reports.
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

  # Never the user's own `claude`, which may be a wrapper that adds options. To
  # bump: the version, and the four checksums from the release's
  # manifest.zst.json.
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

  # nixpkgs' builds are asserted to be the versions named here, so a lock that
  # moves one fails to evaluate. This nix is reached by ROLLWAY_FLAKE_NIX and is
  # not on PATH, where the host's own, which devenv runs on, stays.
  flakeNix =
    assert pkgs.nix.version == "2.34.8";
    pkgs.nix;
  statix =
    assert pkgs.statix.version == "0.5.8-unstable-2026-07-17";
    pkgs.statix;

  cargoDeny =
    assert pkgs.cargo-deny.version == "0.20.2";
    pkgs.cargo-deny;
  gitCliff =
    assert pkgs.git-cliff.version == "2.14.1";
    pkgs.git-cliff;

  # npm's package of binaryen, whose wasm-opt shrinks the WebAssembly modules, at
  # the release and the integrity of its line in bun.lock. It is fetched here,
  # outside the gate's sandbox, so a check needs no network for it.
  binaryen =
    let
      lock = ./crates/rules/wasm-opt/bun.lock;
      locked = lib.findFirst (match: match != null) null (
        map (builtins.match " *\"binaryen\": \\[\"binaryen@([0-9.]+)\", .*, \"(sha512-[A-Za-z0-9+/]+=*)\"],?") (
          lib.splitString "\n" (builtins.readFile lock)
        )
      );
      version = builtins.elemAt locked 0;
      src = pkgs.fetchurl {
        url = "https://registry.npmjs.org/binaryen/-/binaryen-${version}.tgz";
        hash = builtins.elemAt locked 1;
      };
    in
    if locked == null then
      throw "devenv.nix reads no release and integrity of binaryen in crates/rules/wasm-opt/bun.lock"
    else
      pkgs.runCommand "binaryen-npm-${version}" { } ''
        mkdir "$out"
        tar -xzf ${src} -C "$out" --strip-components=1
      '';
in
{
  # check-structure, likec4 and the viewer that `devenv up structure` starts.
  imports = [ "${inputs.boomdrive}/nix/devenv/structure.nix" ];

  packages = [
    pkgs.git
    proto
    openspec
    inputs.plugin-openspec.packages.${pkgs.stdenv.hostPlatform.system}.check-openspec
    pkgs.biome
    pkgs.jq
    # rollway:dist-cases reads its cases with it.
    pkgs.taplo
    # LiveStore's crates run bindgen at each build, which would otherwise find the
    # host's libclang.
    pkgs.rustPlatform.bindgenHook
    statix
    claude
    cargoDeny
    gitCliff
  ];

  # The flake's inputs and git trees are fetched here, outside the gate's
  # sandbox, so nix/check.sh evaluates with no network and no nix daemon.
  env.ROLLWAY_FLAKE_NIX = "${flakeNix}/bin/nix";
  env.ROLLWAY_FLAKE_INPUTS = builtins.toJSON (import ./nix/inputs.nix { }).paths;
  env.ROLLWAY_GIT_TREES = builtins.toJSON (
    import "${inputs.sluice}/nix/git-trees.nix" {
      lock = builtins.fromTOML (builtins.readFile ./Cargo.lock);
    }
  );
  env.ROLLWAY_GIT_CRATES_CHECK = "${inputs.sluice}/nix/tests/git-crates.nix";

  # crates/rules/build-wasm.sh runs its wasm-opt with bun.
  env.ROLLWAY_BINARYEN = "${binaryen}";

  # weir's generator writes crates/rules/src/events/ from its stores/rollway/.
  env.ROLLWAY_PUBLISHED_SCHEMAS = "${inputs.schemas}";

  # moon's maker has a new name, titon, and its plugins come from there. proto
  # asks at the old address for its own, so a fresh computer needs both lines.
  # Each goes once the pinned release of its tool asks titon by itself.
  env.MOON_BUILTIN_REGISTRY_NAMESPACE = "titon";
  env.PROTO_BUILTIN_REGISTRY_NAMESPACE = "titon";

  # moon's task archives are shared by every worktree; the rest of .moon/cache
  # records the checkout's absolute paths and stays its own.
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
      # moon puts $MOON_HOME/bin on every task's PATH: this repository's, so no
      # moon of the user's runs in a task.
      MOON_HOME="$_moon_common/moon-home"
      export MOON_HOME
    fi
    unset _moon_root _moon_common _moon_cache
    # sluice hands each run its share of the host's cores.
    if [ -n "''${SLUICE_JOBS:-}" ]; then
      CARGO_BUILD_JOBS="$SLUICE_JOBS"
      RUST_TEST_THREADS="$SLUICE_JOBS"
      export CARGO_BUILD_JOBS RUST_TEST_THREADS
    fi
    ${activate}
  '';

  # A task, not enterShell, so a check run that sources enterShell installs
  # nothing. rustup goes first: proto's own install of Rust leaves out the
  # components and the target that rust-toolchain.toml names.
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
    projectRootFile = "devenv.nix";
  };
}

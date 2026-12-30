# The nix project's cases, which nix/check.sh evaluates against no store
# (rollway-is-released-as-millpond-is): `typecheck` and `test`, one for
# each task, read the flake's inputs from ROLLWAY_FLAKE_INPUTS, the devenv
# shell's JSON of their store paths, the trees of Cargo.lock's git sources
# from ROLLWAY_GIT_TREES, its JSON of theirs, and sluice's check of the git
# crates from ROLLWAY_GIT_CRATES_CHECK. Each case is a list of what fails,
# empty where it holds, so one failing case never stops the rest. The
# test's cases read timber's policy for Rollway, .config/timber.toml, too
# (a-version-belongs-to-a-declared-component), sluice's gate,
# .config/sluice.toml, the workflows, the scripts and the root's tasks, which
# make no version and no tag, the folder of workflows, which holds sluice's pool and timber's one workflow, and the
# workflow timber, which publishes each landing through timber's action
# (every-merge-and-each-deploy-runs-one-timber-workflow). A check's result
# is one line for each failure, `nix: <case>: <what>`.
# boom's nix/tests/default.nix at boomdrivedev/boom 1cff1b1d, for
# Rollway's cases.
let
  t = import ./lib.nix {
    paths = builtins.fromJSON (builtins.getEnv "ROLLWAY_FLAKE_INPUTS");
    trees = builtins.fromJSON (builtins.getEnv "ROLLWAY_GIT_TREES");
    gitCratesCheck = builtins.getEnv "ROLLWAY_GIT_CRATES_CHECK";
  };
  inherit (t.lib)
    concatLists
    concatMap
    concatStringsSep
    mapAttrsToList
    ;

  # Each file's cases kept apart, so two files' cases of one name both
  # run.
  lines =
    files:
    concatStringsSep "\n" (
      concatMap (
        file: concatLists (mapAttrsToList (case: map (what: "nix: ${case}: ${what}")) (import file t))
      ) files
    );
in
{
  typecheck = lines [ ./typecheck.nix ];
  test = lines [
    ./packages.nix
    ./policy.nix
    ./release.nix
  ];
}

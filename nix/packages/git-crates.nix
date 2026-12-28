# Rollway's git crates: each git package of Cargo.lock, by
# `<name>-<version>`, to the revision its hash was taken at and the hash of
# fetchgit's tree there, which the package rollway fetches it by. The flake
# takes each one from the revision Cargo.lock names, and a revision moves
# with its hash, in one commit
# (a-tools-flake-takes-each-git-dependency-from-its-lock). nix:typecheck
# fails where a git package has no entry, an entry is of no git package,
# an entry's revision is not Cargo.lock's, or its hash is not the hash of
# the tree the devenv shell fetched at that revision, by sluice's check
# (ROLLWAY_GIT_CRATES_CHECK), and the failure says how to take the hash:
# `nix hash path <tree>`. boom's nix/packages/git-crates.nix at
# boomdrivedev/boom 1cff1b1d, for Rollway's crates.
{
  "livestore-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-core-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-macros-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-schema-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-sqlite-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-sync-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "livestore-sync-cf-0.0.0" = {
    rev = "edeedc8a6522c08229500c429f71e0ccf4d11b4f";
    hash = "sha256-Wc3Qlge5Yx/Gx4YAJ5aljWiz8Ev0nU+rL1SI5InPzBI=";
  };
  "weir-attach-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-bounded-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-branch-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-cadence-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-capture-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-decide-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-delivery-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-drive-id-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-duration-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-engine-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-git-tree-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-instance-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-kinds-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-ledger-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-policy-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-resident-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-schema-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-sign-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-tree-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
  "weir-words-0.0.0" = {
    rev = "5226c97544767b8b0721e897b73c488e954e4d45";
    hash = "sha256-rauB6z1GEThMsRnmMzDXx8NJwoH+PBVBK6nmczyqUfE=";
  };
}

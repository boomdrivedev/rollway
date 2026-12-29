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
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-core-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-macros-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-schema-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-sqlite-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-sync-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "livestore-sync-cf-0.0.0" = {
    rev = "e25663e62255c4c09cedadc5088c56ec6d2f4d22";
    hash = "sha256-ASvvXLm8M6sKa8rZTNXBKxItwmqvem8c35LcPfsLBNI=";
  };
  "weir-attach-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-bounded-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-branch-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-cadence-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-capture-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-decide-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-delivery-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-drive-id-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-duration-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-engine-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-git-tree-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-instance-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-kinds-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-ledger-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-policy-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-resident-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-schema-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-sign-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-terminal-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-tree-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
  "weir-words-0.0.0" = {
    rev = "0b7ebf94dbe857847322b3e70c6c20575d9bc6c3";
    hash = "sha256-ZhnhXSucxnU6L1DQoOMiBrwWtnQ90PfZY8oThYVvFXU=";
  };
}

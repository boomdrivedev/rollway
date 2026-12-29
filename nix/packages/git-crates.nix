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
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-bounded-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-branch-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-cadence-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-capture-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-decide-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-delivery-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-drive-id-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-duration-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-engine-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-git-tree-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-instance-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-kinds-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-ledger-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-policy-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-resident-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-schema-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-sign-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-tree-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
  "weir-words-0.0.0" = {
    rev = "ebe8d96924b8b355744f1d59284281f068bcb417";
    hash = "sha256-VklpkM28Zap3sQXotiBKoHJIFuz2ucWF9jlnzS0hFbU=";
  };
}

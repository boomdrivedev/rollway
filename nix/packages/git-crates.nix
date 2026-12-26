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
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-core-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-macros-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-schema-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-sqlite-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-sync-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "livestore-sync-cf-0.0.0" = {
    rev = "fc59ceea48433714d97ba23bd27273d40aac11a2";
    hash = "sha256-xty8D/x79vKqFaaip14B9lIQFM25SILwKBTH+XaM90k=";
  };
  "weir-attach-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-bounded-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-branch-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-cadence-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-capture-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-drive-id-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-engine-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-git-tree-0.0.0" = {
    rev = "3e816606e72db6dd920aa1841c9747ddd1d063c6";
    hash = "sha256-isFVGn9IqaifNq7NZK0VevFJ7D+KD0fVfad4ywTi6Oc=";
  };
  "weir-instance-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-kinds-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-policy-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-resident-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-schema-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-sign-0.0.0" = {
    rev = "d9d6029e01f858e326396da167ea8517b31f0780";
    hash = "sha256-lD6OcRLrqcoSSeFq+cg3h/TFBjoGx/T6wSWpLh1uGmA=";
  };
  "weir-tree-0.0.0" = {
    rev = "3e816606e72db6dd920aa1841c9747ddd1d063c6";
    hash = "sha256-isFVGn9IqaifNq7NZK0VevFJ7D+KD0fVfad4ywTi6Oc=";
  };
}

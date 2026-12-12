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
    rev = "8bbaccff2b3c6ca5a5a0a570ebd45794c8fc8e86";
    hash = "sha256-Pd+Z/hhWhr8/ADHo+wIsIP++wP5jkL15KaT6f5ExUbg=";
  };
  "weir-bounded-0.0.0" = {
    rev = "8bbaccff2b3c6ca5a5a0a570ebd45794c8fc8e86";
    hash = "sha256-Pd+Z/hhWhr8/ADHo+wIsIP++wP5jkL15KaT6f5ExUbg=";
  };
  "weir-cadence-0.0.0" = {
    rev = "8bbaccff2b3c6ca5a5a0a570ebd45794c8fc8e86";
    hash = "sha256-Pd+Z/hhWhr8/ADHo+wIsIP++wP5jkL15KaT6f5ExUbg=";
  };
  "weir-capture-0.0.0" = {
    rev = "8bbaccff2b3c6ca5a5a0a570ebd45794c8fc8e86";
    hash = "sha256-Pd+Z/hhWhr8/ADHo+wIsIP++wP5jkL15KaT6f5ExUbg=";
  };
  "weir-engine-0.0.0" = {
    rev = "8bbaccff2b3c6ca5a5a0a570ebd45794c8fc8e86";
    hash = "sha256-Pd+Z/hhWhr8/ADHo+wIsIP++wP5jkL15KaT6f5ExUbg=";
  };
  "weir-instance-0.0.0" = {
    rev = "8bbaccff2b3c6ca5a5a0a570ebd45794c8fc8e86";
    hash = "sha256-Pd+Z/hhWhr8/ADHo+wIsIP++wP5jkL15KaT6f5ExUbg=";
  };
  "weir-kinds-0.0.0" = {
    rev = "8bbaccff2b3c6ca5a5a0a570ebd45794c8fc8e86";
    hash = "sha256-Pd+Z/hhWhr8/ADHo+wIsIP++wP5jkL15KaT6f5ExUbg=";
  };
  "weir-policy-0.0.0" = {
    rev = "8bbaccff2b3c6ca5a5a0a570ebd45794c8fc8e86";
    hash = "sha256-Pd+Z/hhWhr8/ADHo+wIsIP++wP5jkL15KaT6f5ExUbg=";
  };
  "weir-resident-0.0.0" = {
    rev = "8bbaccff2b3c6ca5a5a0a570ebd45794c8fc8e86";
    hash = "sha256-Pd+Z/hhWhr8/ADHo+wIsIP++wP5jkL15KaT6f5ExUbg=";
  };
  "weir-schema-0.0.0" = {
    rev = "8bbaccff2b3c6ca5a5a0a570ebd45794c8fc8e86";
    hash = "sha256-Pd+Z/hhWhr8/ADHo+wIsIP++wP5jkL15KaT6f5ExUbg=";
  };
}

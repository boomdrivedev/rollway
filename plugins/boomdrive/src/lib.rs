//! Rollway's Boomdrive plugin: the packages of its kinds, which flume reads
//! from the plugin's kinds folder by the source `rollway`. It holds each
//! version of the kind `rollway/plan`, `kinds/plan@1` and `kinds/plan@2`: a
//! planning run whose stages climb the ladder from code to a small model to
//! a larger model
//! (code-finds-a-cheap-model-answers-and-a-larger-model-takes-what-clashes).
//! And it holds `rollway/bolt`, `kinds/bolt@1`: the base place of a bolt of
//! the plan (a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended).

use std::path::{Path, PathBuf};

/// The plugin's kinds folder, which holds a package for each kind's
/// version, `<kind>@<version>`.
pub fn kinds() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("kinds")
}

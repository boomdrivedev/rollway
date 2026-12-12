//! Rollway's Boomdrive plugin: the packages of its kinds, which flume reads
//! from the plugin's kinds folder by the source `rollway`. It holds one,
//! `kinds/plan@1`, the kind `rollway/plan@1`: a planning run whose stages
//! climb the ladder from code to a small model to a larger model
//! (a-planning-run-is-one-kind-whose-stages-climb-the-ladder).

use std::path::{Path, PathBuf};

/// The plugin's kinds folder, which holds a package for each kind's
/// version, `<kind>@<version>`.
pub fn kinds() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("kinds")
}

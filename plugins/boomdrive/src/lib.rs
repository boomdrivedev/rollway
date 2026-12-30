//! Rollway's Boomdrive plugin: the packages of its kinds, which flume reads
//! from the plugin's kinds folder by the source `rollway`. It holds each
//! version of the kind `rollway/plan`, `kinds/plan@1` to `kinds/plan@10`.
//! The number 6 is not used here. The kind is a planning run whose stages
//! climb the ladder from code to a small model to a larger model, and which from version 3 plans new work
//! in one session of the larger model, which from version 4 asks a person its
//! open questions once, before it writes the plan. Version 4 is for the
//! Rollway that runs version 3, and versions 5, 7 and 8 for this tree's. Version 7
//! asks too what a rule leaves open under `Still open:`, and version 8 asks
//! nothing that the elaboration's kept answers say. Version 9 answers for a unit
//! that has started, and version 10 opens each unit and each goal with a title
//! and lists what each of its agents starts with
//! (code-finds-a-cheap-model-answers-and-a-larger-model-takes-what-clashes;
//! a-planning-run-plans-new-work-by-reasoning-and-changed-work-by-cheap-packets).
//! And it holds `rollway/bolt`, `kinds/bolt@1`: the base place of a bolt of
//! the plan (a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended).

use std::path::{Path, PathBuf};

/// The plugin's kinds folder, which holds a package for each kind's
/// version, `<kind>@<version>`.
pub fn kinds() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("kinds")
}

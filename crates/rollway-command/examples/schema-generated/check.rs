//! The one decision of whether Rollway's generated events are fresh: they
//! are what weir's generator writes now from `stores/rollway/` of the
//! published schemas that the devenv shell pins, the folder that
//! `ROLLWAY_PUBLISHED_SCHEMAS` names
//! (each-stores-events-have-one-schema-and-one-generator,
//! a-tool-builds-each-schema-only-from-its-pinned-set). The task
//! `command:schema-generated` makes it through
//! `examples/schema-generated.rs`, and the crate's unit test through this
//! file.

use std::path::{Path, PathBuf};

use weir_schema::{check, Form, Outputs};

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The folder that weir writes Rollway's events into: the rules'
/// `src/events/`, which the command line takes from them.
pub fn generated() -> PathBuf {
    crate_dir().join("../rules/src/events")
}

/// The variable that names the folder of the published schemas that the
/// devenv shell pins, read only in the Nix store.
pub const PUBLISHED: &str = "ROLLWAY_PUBLISHED_SCHEMAS";

/// The store's schema, `stores/rollway/` of the pinned published copy, with
/// `marks.json` beside its versions. It is refused, naming the variable,
/// where `ROLLWAY_PUBLISHED_SCHEMAS` is unset or empty, as it is outside
/// the devenv shell.
pub fn schema() -> Result<PathBuf, String> {
    match std::env::var_os(PUBLISHED) {
        Some(folder) if !folder.is_empty() => Ok(PathBuf::from(folder).join("stores/rollway")),
        _ => Err(format!(
            "{PUBLISHED} is unset: it names the published schemas that the devenv shell pins, so run this in `devenv shell`"
        )),
    }
}

/// Each file of the folder `rust` that differs from what weir writes from
/// `schema`, is missing, or names no version, by its path, with how. weir
/// writes the Rust in memory and compares, so the check writes nothing and
/// needs no network, no `weir` binary and no Node. It is an error where
/// weir cannot read or refuses the schema.
pub fn differences(schema: &Path, rust: &Path) -> Result<Vec<String>, String> {
    let outputs = Outputs {
        form: Form::Store,
        rust: Some(rust),
        typescript: None,
    };
    check(schema, &outputs)
        .map(|found| found.iter().map(ToString::to_string).collect())
        .map_err(|failure| format!("weir could not check the schema: {failure}"))
}

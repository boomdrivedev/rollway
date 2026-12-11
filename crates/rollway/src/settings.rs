//! Rollway's own settings on a host, in
//! `$XDG_CONFIG_HOME/rollway/config.toml`, under `$HOME/.config` where
//! `XDG_CONFIG_HOME` is unset, in the form of Boom's
//! (rollway-keeps-the-members-key-in-its-own-settings;
//! boom-keeps-the-persons-key-in-its-own-settings). Its one table, `key`,
//! names the member's security key, `path`, and the program that gives the
//! key's passphrase, `askpass`, which `ssh-keygen` runs as `SSH_ASKPASS`.
//! Each path is absolute, or starts with `~/`, read as `HOME`; Rollway
//! reads no `$VAR` in it. No command writes the file, and Rollway never
//! reads the passphrase.
//!
//! ```toml
//! key = { path = "~/.ssh/id_ecdsa_sk", askpass = "~/.local/bin/rollway-askpass" }
//! ```

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::commands::Vars;
use crate::sign::Key;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    key: Option<KeyTable>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KeyTable {
    path: String,
    askpass: Option<String>,
}

/// The settings file of `vars`: `$XDG_CONFIG_HOME/rollway/config.toml`,
/// else `$HOME/.config/rollway/config.toml`; none where both are unset.
pub fn path(vars: &Vars) -> Option<PathBuf> {
    let config = vars
        .xdg_config_home
        .clone()
        .or_else(|| vars.home.as_ref().map(|home| home.join(".config")))?;
    Some(config.join("rollway").join("config.toml"))
}

/// The member's key that the settings of `vars` name, with its passphrase
/// program where they name one; none where there is no file or the file
/// has no `key`.
pub fn key(vars: &Vars) -> Result<Option<Key>, String> {
    let Some(file) = path(vars) else {
        return Ok(None);
    };
    let text = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "Rollway's settings {} are not read: {error}",
                file.display()
            ))
        }
    };
    read(&file, Some(&text), vars)
}

/// The key that the settings `file`, whose text is `text`, or none where
/// there is no file, name under `vars`. Refused naming the file and the
/// setting where the text is not TOML, holds a table or a field that the
/// settings do not hold, or gives a path that is neither absolute nor
/// starts with `~/`.
pub fn read(file: &Path, text: Option<&str>, vars: &Vars) -> Result<Option<Key>, String> {
    let Some(text) = text else {
        return Ok(None);
    };
    let read: File = toml::from_str(text).map_err(|error| {
        format!(
            "Rollway's settings {} are not read: {}",
            file.display(),
            error.message()
        )
    })?;
    let Some(table) = read.key else {
        return Ok(None);
    };
    Ok(Some(Key {
        path: read_path(&table.path, "path", file, vars)?,
        askpass: table
            .askpass
            .as_deref()
            .map(|askpass| read_path(askpass, "askpass", file, vars))
            .transpose()?,
    }))
}

/// A path of the file as Rollway reads it: absolute, or `~/` read as
/// `HOME`. Refused otherwise, naming the file and the setting.
fn read_path(written: &str, setting: &str, file: &Path, vars: &Vars) -> Result<PathBuf, String> {
    let refused = |why: &str| format!("{}: key.{setting} {why}: {written:?}", file.display());
    if let Some(rest) = written.strip_prefix("~/") {
        let home = vars
            .home
            .as_ref()
            .ok_or_else(|| refused("starts with ~/, and HOME is unset"))?;
        return Ok(home.join(rest));
    }
    let path = PathBuf::from(written);
    if !path.is_absolute() {
        return Err(refused("is no path that is absolute or starts with ~/"));
    }
    Ok(path)
}

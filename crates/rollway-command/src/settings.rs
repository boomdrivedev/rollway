//! The settings file that Rollway once had on a host,
//! `$XDG_CONFIG_HOME/rollway/config.toml`, under `$HOME/.config` where
//! `XDG_CONFIG_HOME` is unset. Rollway has no setting: timber names the key
//! that signs (rollway-signs-with-the-key-that-timber-names). A file that
//! still holds one is refused, naming the file, the setting and what takes
//! its place, wherever Rollway would else sign with another key than the one
//! that the file names
//! (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).

use std::path::{Path, PathBuf};

use crate::commands::Vars;

/// The settings file of `vars`: `$XDG_CONFIG_HOME/rollway/config.toml`,
/// else `$HOME/.config/rollway/config.toml`; none where both are unset.
pub fn path(vars: &Vars) -> Option<PathBuf> {
    let config = vars
        .xdg_config_home
        .clone()
        .or_else(|| vars.home.as_ref().map(|home| home.join(".config")))?;
    Some(config.join("rollway").join("config.toml"))
}

/// That the settings file of `vars` holds no setting, or why it is refused.
pub fn none(vars: &Vars) -> Result<(), String> {
    let Some(file) = path(vars) else {
        return Ok(());
    };
    match std::fs::read_to_string(&file) {
        Ok(text) => read(&file, &text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!(
            "Rollway's settings {} are not read: {error}",
            file.display()
        )),
    }
}

/// That `text`, of the settings `file`, holds no setting. A `key` is refused
/// with the command that names the same key to timber, and any other setting
/// by its name.
pub fn read(file: &Path, text: &str) -> Result<(), String> {
    let file = file.display();
    let settings: toml::Table = text.parse().map_err(|error: toml::de::Error| {
        format!(
            "Rollway's settings {file} are not read: {}",
            error.message()
        )
    })?;
    if let Some(key) = settings.get("key") {
        let path = key.get("path").and_then(toml::Value::as_str);
        let askpass = key.get("askpass").map_or("", |_| {
            ". `ssh-keygen` asks for the key's passphrase itself, or through SSH_ASKPASS where that is set"
        });
        return Err(format!(
            "{file} holds the setting `key`, and Rollway takes no key from its settings: timber names the key that signs. Name it with `timber init --key {}`, then remove `key` from the file{askpass}",
            path.unwrap_or("<file>")
        ));
    }
    match settings.keys().next() {
        Some(name) => Err(format!(
            "{file} holds the setting `{name}`, and Rollway has no settings: remove it"
        )),
        None => Ok(()),
    }
}

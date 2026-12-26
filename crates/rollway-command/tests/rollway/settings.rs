//! The settings' table of cases: each case of `tests/settings/` is `HOME`,
//! `XDG_CONFIG_HOME` and the text of Rollway's settings file, or none
//! where there is no file, `{ "home", "xdg_config_home", "text" }`, and its
//! snapshot under `snapshots/` holds the key that the settings name, with
//! its passphrase program, or that they name none, or the refusal's words
//! (wrong-input-is-one-table-of-cases-for-each-input). No case reads a
//! file: the case gives the file's text.

use std::path::PathBuf;

use rollway_command::commands::Vars;
use rollway_command::settings;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    home: Option<PathBuf>,
    xdg_config_home: Option<PathBuf>,
    text: Option<String>,
}

/// What a case gives: the file that the settings are read from, then the
/// key and its passphrase program, `no key`, or `refused` and why.
fn answer(case: Case) -> String {
    let vars = Vars {
        home: case.home,
        xdg_config_home: case.xdg_config_home,
    };
    let Some(file) = settings::path(&vars) else {
        return "no settings file: neither XDG_CONFIG_HOME nor HOME is set".to_owned();
    };
    let read = match settings::read(&file, case.text.as_deref(), &vars) {
        Ok(None) => "no key".to_owned(),
        Ok(Some(key)) => format!(
            "key: {}\naskpass: {}",
            key.path.display(),
            key.askpass.map_or_else(
                || "none".to_owned(),
                |askpass| askpass.display().to_string()
            )
        ),
        Err(words) => format!("refused: {words}"),
    };
    format!("file: {}\n{read}", file.display())
}

#[test]
fn each_case_answers_as_its_snapshot() {
    insta::glob!("../settings", "*.json", |path| {
        let case: Case = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        insta::assert_snapshot!(answer(case));
    });
}

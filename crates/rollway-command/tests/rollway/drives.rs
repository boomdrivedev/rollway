//! The drives' table of cases: each case of `tests/drives/` is the text of
//! the computer's own `host.toml`, or none where there is no file, the text
//! of each account's by the account's id, what `--drive` and
//! `ROLLWAY_DRIVE` give, and the repository of the folder,
//! `{ "own", "accounts", "named", "variable", "repository" }`. Its snapshot
//! under `snapshots/` holds the drive and which of the four gave it, or the
//! refusal's kind and words
//! (wrong-input-is-one-table-of-cases-for-each-input). Each case writes its
//! files in a scratch folder, whose path the snapshot gives as `<folder>`.

use std::collections::BTreeMap;
use std::path::Path;

use rollway_command::commands::Refused;
use rollway_command::drive::{take, to_write, Taken};
use serde::Deserialize;
use tempfile::TempDir;
use weir_attach::{read_host_drives, DriveAsk};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    own: Option<String>,
    accounts: BTreeMap<String, String>,
    named: Option<String>,
    variable: Option<String>,
    repository: Option<String>,
}

impl Case {
    fn read(path: &Path) -> Case {
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    /// The case's files in a scratch folder.
    fn written(&self) -> TempDir {
        let folder = TempDir::new().unwrap();
        if let Some(own) = &self.own {
            std::fs::write(folder.path().join("host.toml"), own).unwrap();
        }
        for (account, text) in &self.accounts {
            let account = folder.path().join("accounts").join(account);
            std::fs::create_dir_all(&account).unwrap();
            std::fs::write(account.join("host.toml"), text).unwrap();
        }
        folder
    }

    /// The drive that the case takes from the files of `folder`.
    fn takes(&self, folder: &Path) -> Result<Taken, Refused> {
        let (named, variable) = (self.named.as_deref(), self.variable.as_deref());
        take(folder, named, variable, || Ok(self.repository.clone()))
    }
}

/// What a case gives: the drive and what gave it, or the refusal's kind and
/// its words.
fn answer(taken: Result<Taken, Refused>) -> String {
    let (kind, words) = match taken {
        Ok(Taken { drive, from }) => return format!("{} from {from:?}", drive.as_str()),
        Err(Refused::InvalidInput(words)) => ("invalid_input", words),
        Err(Refused::Words(words)) => ("failed", words),
        Err(Refused::NotFound { words, next }) if next.is_empty() => ("not_found", words),
        Err(Refused::Ambiguous { words, next }) if next.is_empty() => ("ambiguous", words),
        Err(other) => panic!("a drive is refused so: {other:?}"),
    };
    format!("{kind}: {words}")
}

#[test]
fn each_case_answers_as_its_snapshot() {
    insta::glob!("../drives", "*.json", |path| {
        let case = Case::read(path);
        let folder = case.written();
        let answer = answer(case.takes(folder.path()));
        let answer = answer.replace(folder.path().to_str().unwrap(), "<folder>");
        insta::assert_snapshot!(answer);
    });
}

/// Each refusal that gives lines gives them whole with their file, and once
/// they are written there as it says, the same command takes a drive.
#[test]
fn the_lines_to_write_give_a_drive() {
    let mut run = 0;
    insta::glob!("../drives", "*.json", |path| {
        let case = Case::read(path);
        let folder = case.written();
        let drives = read_host_drives(folder.path()).unwrap();
        let taken = drives.take_drive(&DriveAsk {
            named: case.named.as_deref(),
            variable: case.variable.as_deref(),
            repository: case.repository.as_deref(),
        });
        let refusal = case.takes(folder.path());
        let Some(lines) = to_write(&drives, &taken) else {
            // Its words give no lines either.
            assert!(!answer(refusal).contains("host.toml:\n\n"));
            return;
        };
        run += 1;
        let refusal = answer(refusal);
        assert!(refusal.ends_with(lines.lines().trim_end()), "{refusal}");
        assert!(refusal.contains(lines.file.to_str().unwrap()), "{refusal}");

        assert_eq!(lines.is_there, lines.file.exists());
        let own = std::fs::read_to_string(&lines.file).unwrap_or_default();
        let own = format!("{}{own}\n{}", lines.top, lines.end);
        std::fs::write(&lines.file, &own).unwrap();
        let again = case.takes(folder.path());
        assert!(again.is_ok(), "{}: {again:?}\n{own}", path.display());
    });
    assert!(run > 1, "{run} cases ran");
}

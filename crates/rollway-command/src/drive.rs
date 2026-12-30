//! The drive that a command reaches: `--drive`, else `ROLLWAY_DRIVE`, else
//! `local`, as boom, timber, millpond and headwater take theirs
//! (rollway-takes-its-drive-from-drive-rollway-drive-or-local;
//! boom-takes-its-drive-from-drive-boom-drive-or-local).

use std::path::{Path, PathBuf};

pub use weir_attach::DriveFrom;
use weir_attach::{read_host_drives, DriveAsk, DriveError, HostDrives, TakenDrive, OWN_FORMAT};
use weir_resident::store::DriveId;

use crate::commands::Refused;

/// The drive that a command reaches where it names none. Rollway names it,
/// as weir names no drive: its store takes its backend by the rule of
/// every drive's (a-drive-is-the-same-with-or-without-the-cloud).
pub const LOCAL: &str = "local";

/// The variable that names a command's drive where `--drive` does not.
pub const ROLLWAY_DRIVE: &str = "ROLLWAY_DRIVE";

/// The drive `local`.
pub fn local() -> DriveId {
    DriveId::new(LOCAL).expect("local is a drive")
}

/// The drive that a command names: `named`, its `--drive`, else
/// `variable`, `ROLLWAY_DRIVE`, else `local`, each empty one passed over.
/// A drive that is not letters, digits, `-` and `_` is refused naming it,
/// before any store is made: a `DriveStore` takes the `DriveId` that this
/// gives.
pub fn drive(named: Option<&str>, variable: Option<&str>) -> Result<DriveId, String> {
    let drive = named
        .filter(|drive| !drive.is_empty())
        .or(variable.filter(|drive| !drive.is_empty()))
        .unwrap_or(LOCAL);
    DriveId::new(drive).map_err(|error| error.to_string())
}

/// The drive that a command takes, and which of the four gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    pub drive: DriveId,
    pub from: DriveFrom,
}

/// Takes a command's drive from the drives that the `host.toml` files of
/// `folder`, flume's configuration folder, list: the one that `named`, its
/// `--drive`, names, else `variable`, `ROLLWAY_DRIVE`, each by its id or its
/// name, else the one that keeps `repository`, which is asked only where
/// neither names a drive, else the computer's default. Weir takes it
/// (every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml), and
/// one that no file lists is refused
/// (rollway-takes-the-named-drive-else-its-repositorys-else-the-default).
pub fn take(
    folder: &Path,
    named: Option<&str>,
    variable: Option<&str>,
    repository: impl FnOnce() -> Result<Option<String>, Refused>,
) -> Result<Taken, Refused> {
    let given = |value: Option<&str>| value.is_some_and(|value| !value.is_empty());
    let repository = if given(named) || given(variable) {
        None
    } else {
        repository()?
    };
    let drives = read_host_drives(folder).map_err(|error| Refused::Words(error.to_string()))?;
    let taken = drives.take_drive(&DriveAsk {
        named,
        variable,
        repository: repository.as_deref(),
    });
    match taken {
        Ok(TakenDrive {
            id,
            from,
            kept: Some(_),
        }) => {
            let drive =
                DriveId::new(&id).map_err(|error| Refused::InvalidInput(error.to_string()))?;
            Ok(Taken { drive, from })
        }
        taken => Err(refused(&drives, &taken)),
    }
}

/// Why `taken`, which gives no listed drive of `drives`, is refused.
fn refused(drives: &HostDrives, taken: &Result<TakenDrive, DriveError>) -> Refused {
    let listed = listed(drives);
    let lines = to_write(drives, taken).map_or_else(String::new, |lines| lines.words());
    let error = match taken {
        Ok(TakenDrive { id, from, .. }) => {
            let which = match from {
                DriveFrom::Variable => format!(", which {ROLLWAY_DRIVE} names,"),
                _ => String::new(),
            };
            let words = format!(
                "the drive `{id}`{which} is listed by no host.toml of this computer{}. To list it, {lines}",
                listed.map_or_else(String::new, |listed| format!(": they list {listed}")),
            );
            let next = Vec::new();
            return Refused::NotFound { words, next };
        }
        Err(error) => error,
    };
    // Weir's words name no variable.
    let words = match error {
        DriveError::OneNameTwoDrives { from, .. }
        | DriveError::NotADrive { from, .. }
        | DriveError::Unread { from, .. }
            if *from == DriveFrom::Variable =>
        {
            format!("{ROLLWAY_DRIVE}: {error}")
        }
        _ => error.to_string(),
    };
    let and_listed = listed.as_ref().map_or_else(String::new, |listed| {
        format!(". This computer lists {listed}")
    });
    match error {
        DriveError::NotADrive { .. } => Refused::InvalidInput(format!("{words}{and_listed}")),
        DriveError::OneNameTwoDrives { .. } | DriveError::TwoDrivesKeep { .. } => {
            Refused::Ambiguous {
                words,
                next: Vec::new(),
            }
        }
        DriveError::NoDefault {
            own, repository, ..
        } => {
            let Some(listed) = listed else {
                return Refused::Words(format!(
                    "no drive was named, and no host.toml of this computer lists one. To list one, {lines}"
                ));
            };
            let kept = repository.as_ref().map_or_else(String::new, |repository| {
                format!(" no drive keeps `{repository}`,")
            });
            let any = if drives.drives.len() > 1 {
                ", where any of them can stand as `default_drive`"
            } else {
                ""
            };
            Refused::Words(format!(
                "no drive was named,{kept} and {} gives no default. This computer lists {listed}{any}. To give a default, {lines}",
                own.display()
            ))
        }
        DriveError::DefaultNotKept { .. } => {
            Refused::Words(format!("{words}{and_listed}. To list it, {lines}"))
        }
        DriveError::Unread { .. } => Refused::Words(words),
    }
}

/// Each drive of `drives`, by its name with its id or by its id alone, or
/// none where no file lists one.
fn listed(drives: &HostDrives) -> Option<String> {
    let each = drives.drives.iter().map(|drive| match &drive.name {
        Some(name) => format!("`{name} ({})`", drive.id),
        None => format!("`{}`", drive.id),
    });
    let each: Vec<String> = each.collect();
    let (last, before) = each.split_last()?;
    Some(if before.is_empty() {
        last.clone()
    } else {
        format!("{} and {last}", before.join(", "))
    })
}

/// What a person writes in the computer's own `host.toml` so that the same
/// command takes a drive. TOML takes a top-level key only above the first
/// table, so its lines stand in two parts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToWrite {
    /// The computer's own `host.toml`.
    pub file: PathBuf,
    /// Whether the file is there, so that the lines go into it.
    pub is_there: bool,
    /// The lines that go above the file's first table, or none.
    pub top: String,
    /// The table that goes at the file's end, or none.
    pub end: String,
}

impl ToWrite {
    /// The lines whole, as a refusal gives them.
    pub fn lines(&self) -> String {
        let parts = [self.top.as_str(), self.end.as_str()];
        let parts: Vec<&str> = parts.into_iter().filter(|part| !part.is_empty()).collect();
        parts.join("\n")
    }

    /// Where the lines go, and the lines.
    fn words(&self) -> String {
        let file = self.file.display();
        let place = match (self.is_there, self.top.is_empty(), self.end.is_empty()) {
            (false, ..) => format!("write {file}"),
            (true, false, true) => format!("add this to {file}, above its first table"),
            (true, true, _) => format!("add this at the end of {file}"),
            (true, false, false) => format!(
                "add this to {file}, `default_drive` above its first table and `[[drives]]` at its end"
            ),
        };
        format!("{place}:\n\n{}", self.lines().trim_end())
    }
}

/// What to write where `taken`, taken from `drives`, gives no drive for want
/// of a listed one or of a default, or none for any other end.
pub fn to_write(drives: &HostDrives, taken: &Result<TakenDrive, DriveError>) -> Option<ToWrite> {
    let mut default = None;
    let mut lists = None;
    let mut keeps = None;
    match taken {
        Ok(TakenDrive { id, kept: None, .. }) => {
            lists = Some(id.as_str());
            if drives.drives.is_empty() && drives.default_drive.is_none() {
                default = lists;
            }
        }
        Err(DriveError::NoDefault { repository, .. }) => match drives.drives.first() {
            Some(first) => default = Some(first.id.as_str()),
            // Where a plan that a person has already lies
            // (a-drive-keeps-the-id-it-was-made-with-for-life).
            None => {
                (default, lists) = (Some(LOCAL), Some(LOCAL));
                keeps = repository
                    .as_deref()
                    .filter(|repository| rollway_brief::is_repository(repository));
            }
        },
        Err(DriveError::DefaultNotKept { id, .. }) => lists = Some(id.as_str()),
        _ => return None,
    }
    let mut top = String::new();
    if !drives.own_read {
        top.push_str(&format!("format = \"{OWN_FORMAT}\"\n"));
    }
    if let Some(default) = default {
        top.push_str(&format!("default_drive = \"{default}\"\n"));
    }
    let mut end = String::new();
    if let Some(id) = lists {
        end.push_str(&format!("[[drives]]\nid = \"{id}\"\n"));
    }
    if let Some(repository) = keeps {
        end.push_str(&format!("repositories = [\"{repository}\"]\n"));
    }
    Some(ToWrite {
        file: drives.own.clone(),
        is_there: drives.own_read,
        top,
        end,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No `--drive`, with `ROLLWAY_DRIVE` set to `d1`, reaches `d1`; an
    /// empty `--drive` with `ROLLWAY_DRIVE` unset reaches `local`; and
    /// `--drive` is taken before the variable.
    #[test]
    fn the_drive_from_the_variable() {
        assert_eq!(drive(None, Some("d1")).unwrap().as_str(), "d1");
        assert_eq!(drive(Some(""), None).unwrap().as_str(), LOCAL);
        assert_eq!(drive(Some(""), Some("")).unwrap().as_str(), LOCAL);
        assert_eq!(drive(None, None).unwrap().as_str(), LOCAL);
        assert_eq!(drive(Some("d2"), Some("d1")).unwrap().as_str(), "d2");
    }

    /// `--drive a/b` is refused naming `a/b`, with no `DriveId`, so no
    /// `DriveStore` is made and no store is opened.
    #[test]
    fn a_drive_of_no_drives_form() {
        let why = drive(Some("a/b"), Some("d1")).unwrap_err();
        assert!(why.contains("`a/b`"), "{why}");
        assert!(why.contains("is not a drive's id"), "{why}");
    }
}

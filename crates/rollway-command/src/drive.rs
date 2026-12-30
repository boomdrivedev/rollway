//! The drive that a command reaches: `--drive`, else `ROLLWAY_DRIVE`, else
//! `local`, as boom, timber, millpond and headwater take theirs
//! (rollway-takes-its-drive-from-drive-rollway-drive-or-local;
//! boom-takes-its-drive-from-drive-boom-drive-or-local).

use std::path::{Path, PathBuf};
use std::process::Command;

pub use weir_attach::DriveFrom;
use weir_attach::{read_host_drives, DriveAsk, DriveError, HostDrives, TakenDrive, OWN_FORMAT};
use weir_bounded::{Halt, TRY_FOR};
use weir_resident::children::{Call, Run};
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

/// The repository of the current folder, `<owner>/<name>`, as the address of
/// git's remote `origin` there names it, or none for a folder of no git
/// repository or with no `origin`. Any other end of git is refused: the
/// default drive in its place would take acts meant for the repository's.
pub fn repository(run: &dyn Run) -> Result<Option<String>, Refused> {
    let mut command = Command::new("git");
    command
        .args(["remote", "get-url", "origin"])
        // The words that are read here are git's own, in no translation.
        .env("LC_ALL", "C");
    let unread = |why: &str| {
        Refused::Words(format!(
            "`git remote get-url origin` does not give this folder's repository: {why}. Name the drive with --drive"
        ))
    };
    let call = Call::new("git remote get-url", command, TRY_FOR);
    let ended = run
        .output(call, &Halt::default())
        .map_err(|error| unread(&format!("git does not run: {error}")))?;
    if ended.stopped.is_some() {
        return Err(unread("git did not answer in time"));
    }
    let words = String::from_utf8_lossy(&ended.stderr);
    match ended.status.and_then(|status| status.code()) {
        Some(0) => Ok(repository_of(String::from_utf8_lossy(&ended.stdout).trim())),
        Some(2) => Ok(None),
        Some(128) if words.contains("not a git repository") => Ok(None),
        _ => Err(unread(match words.trim() {
            "" => "git gave no reason",
            words => words,
        })),
    }
}

/// The repository that `address` names, `<owner>/<name>`: the last two parts
/// of its path, without `.git`, or none where it has no two. A URL's path
/// follows its host, and an scp-like address's its `:`. headwater reads one
/// so too.
fn repository_of(address: &str) -> Option<String> {
    let path = match address.split_once("://") {
        Some((_, rest)) => rest.split_once('/').map_or("", |(_, path)| path),
        None => match address.split_once(':') {
            Some((host, path)) if !host.contains('/') => path,
            _ => address,
        },
    };
    let path = path.trim_end_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    match parts.as_slice() {
        [.., owner, name] => Some(format!("{owner}/{name}")),
        _ => None,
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
    use std::io;
    use std::os::unix::process::ExitStatusExt as _;
    use std::process::ExitStatus;

    use weir_bounded::{Ended, Stopped};

    use super::*;

    /// A git that ends as it is given: with an exit, its output and its
    /// errors, past its limit, or without a start.
    #[derive(Clone, Copy)]
    enum Git {
        Ends(i32, &'static str, &'static str),
        Late,
        Missing,
    }

    impl Run for Git {
        fn output(&self, call: Call, _: &Halt) -> io::Result<Ended> {
            let command = call.command();
            assert_eq!(command.get_program(), "git");
            let arguments: Vec<_> = command.get_args().collect();
            assert_eq!(arguments, ["remote", "get-url", "origin"]);
            let c = command
                .get_envs()
                .any(|(name, value)| name == "LC_ALL" && value.is_some_and(|value| value == "C"));
            assert!(c, "git's words are in the language of the host");
            assert_eq!(call.limit(), TRY_FOR);
            let (status, stopped, stdout, stderr) = match *self {
                Git::Ends(exit, stdout, stderr) => (exit << 8, None, stdout, stderr),
                Git::Late => (15, Some(Stopped::AtLimit), "", ""),
                Git::Missing => return Err(io::ErrorKind::NotFound.into()),
            };
            Ok(Ended {
                status: Some(ExitStatus::from_raw(status)),
                stopped,
                stdout: stdout.into(),
                stderr: stderr.into(),
                stdout_cut: false,
                stderr_cut: false,
            })
        }
    }

    /// The last two parts of an address in each form, in its own letters,
    /// and none of an address of one part.
    #[test]
    fn an_address_in_each_form() {
        for (address, expected) in [
            ("git@github.com:Example/Crew.git\n", Some("Example/Crew")),
            ("https://github.com/example/crew\n", Some("example/crew")),
            (
                "ssh://git@github.com/example/crew.git\n",
                Some("example/crew"),
            ),
            (
                "https://github.com/example/crew.git/\n",
                Some("example/crew"),
            ),
            ("git@example.com:crew.git\n", None),
        ] {
            let read = repository(&Git::Ends(0, address, ""));
            assert_eq!(read, Ok(expected.map(str::to_owned)), "{address}");
        }
    }

    /// A folder with no `origin` and one of no git repository are of none.
    #[test]
    fn a_folder_of_no_repository() {
        for git in [
            Git::Ends(2, "", "error: No such remote 'origin'\n"),
            Git::Ends(
                128,
                "",
                "fatal: not a git repository (or any of the parent directories): .git\n",
            ),
        ] {
            assert_eq!(repository(&git), Ok(None));
        }
    }

    /// A git that fails in another way, that does not start and that does
    /// not end in time: each is refused with why and `--drive`.
    #[test]
    fn a_git_that_fails() {
        let owned = "fatal: detected dubious ownership in repository at '/crew'\n";
        for (git, why) in [
            (Git::Ends(128, "", owned), owned.trim()),
            (Git::Missing, "git does not run"),
            (Git::Late, "git did not answer in time"),
        ] {
            match repository(&git) {
                Err(Refused::Words(words)) => {
                    assert!(words.contains(why), "{words}");
                    assert!(words.contains("--drive"), "{words}");
                }
                other => panic!("{why}: {other:?}"),
            }
        }
    }

    /// A command that names a drive, by either, asks for no repository, and
    /// one that names none is refused as the ask for it is.
    #[test]
    fn a_named_drive_asks_for_no_repository() {
        let folder = tempfile::TempDir::new().unwrap();
        let own = format!("format = \"{OWN_FORMAT}\"\n[[drives]]\nid = \"d1\"\n");
        std::fs::write(folder.path().join("host.toml"), own).unwrap();
        for (named, variable, from) in [
            (Some("d1"), None, DriveFrom::Named),
            (Some(""), Some("d1"), DriveFrom::Variable),
        ] {
            let taken = take(folder.path(), named, variable, || panic!("git is asked"));
            let drive = DriveId::new("d1").unwrap();
            assert_eq!(taken, Ok(Taken { drive, from }));
        }
        let refused = take(folder.path(), None, None, || repository(&Git::Late));
        assert!(matches!(refused, Err(Refused::Words(_))), "{refused:?}");
    }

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

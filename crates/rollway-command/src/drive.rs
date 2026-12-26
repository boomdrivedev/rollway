//! The drive that a command reaches: `--drive`, else `ROLLWAY_DRIVE`, else
//! `local`, as boom, timber, millpond and headwater take theirs
//! (rollway-takes-its-drive-from-drive-rollway-drive-or-local;
//! boom-takes-its-drive-from-drive-boom-drive-or-local).

use weir_resident::store::DriveId;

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

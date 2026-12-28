//! What Rollway asks of sluice, the merge queue: that it takes a bolt's
//! submission out of the queue, once a unit joined the bolt after the ask
//! for its merge. flume takes back an ask that it holds by a number
//! ([`crate::flume::merge`]). Rollway asks the queue itself only for one that
//! flume holds by none: of a flume that knows no `flume merge`, of a place
//! launched with no id, or by a person's own `flume retry`. It then reads
//! from flume's store that the submission is out.

use std::path::Path;
use std::process::Command;

use weir_bounded::TRY_FOR;
use weir_resident::children::{Call, Run};

use crate::flume;

/// The program.
pub const SLUICE: &str = "sluice";

/// Asks sluice to withdraw the submission `id` to `branch`, or to the one
/// branch that holds the number, of the repository in `folder`. sluice takes
/// it of one that is withdrawn already too, and refuses one that has landed.
pub fn withdraw(
    run: &dyn Run,
    folder: &Path,
    id: &str,
    branch: Option<&str>,
) -> Result<(), String> {
    let mut command = Command::new(SLUICE);
    command
        .args(["withdraw", id, "--as", "planner", "--json"])
        .current_dir(folder);
    if let Some(branch) = branch {
        command.args(["--branch", branch]);
    }
    flume::asked(run, Call::new("sluice withdraw", command, TRY_FOR)).map(|_| ())
}

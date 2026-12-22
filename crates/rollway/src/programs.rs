//! The programs of the host that a command runs, each through
//! weir-resident's one child call on Rollway's state folder, so that each
//! runs in a process group of its own, with its record in the folder's
//! `children/`
//! (each-process-a-tool-starts-goes-through-weir-residents-child-call).

use std::io;
use std::path::PathBuf;

use weir_resident::children::{Call, Direct, Ended, Run};

/// The child call of a command of Rollway, which has no resident.
pub struct Programs {
    /// Rollway's state folder, or none where it is unknown.
    state: Option<PathBuf>,
}

impl Programs {
    /// The child call whose records lie in the state folder `state`.
    pub fn new(state: Option<PathBuf>) -> Programs {
        Programs { state }
    }
}

impl Run for Programs {
    /// Runs `call` to its end. The state folder is made here, where it does
    /// not stand, so a command that runs no program makes no folder.
    fn output(&self, call: Call) -> io::Result<Ended> {
        let state = self.state.as_deref().ok_or_else(|| {
            io::Error::other(
                "Rollway's state folder is unknown: neither XDG_STATE_HOME nor HOME names a folder",
            )
        })?;
        std::fs::create_dir_all(state)?;
        Direct::new(state)?.output(call)
    }
}

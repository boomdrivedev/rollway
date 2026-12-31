//! The programs of the host that a command runs, each through
//! weir-resident's one child call on Rollway's state folder, so that each
//! runs in a process group of its own, with its record in the folder's
//! `children/`
//! (each-process-a-tool-starts-goes-through-weir-residents-child-call), and
//! the reason that such a program's JSON gives where it refuses.

use std::io;
use std::path::PathBuf;

use serde_json::Value;
use weir_bounded::Halt;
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
    /// Runs `call` to its end, its limit or its caller's `halt`. The state
    /// folder is made here, where it does not stand, so a command that runs
    /// no program makes no folder.
    fn output(&self, call: Call, halt: &Halt) -> io::Result<Ended> {
        let state = self.state.as_deref().ok_or_else(|| {
            io::Error::other(
                "Rollway's state folder is unknown: neither XDG_STATE_HOME nor HOME names a folder",
            )
        })?;
        std::fs::create_dir_all(state)?;
        Direct::new(state)?.output(call, halt)
    }
}

/// `run`, each call of which ends at `halt` too, for a caller whose own words give
/// their calls a halt that nothing sets. So the stop of the resident ends a wait on
/// another tool (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
pub struct HaltedBy<R> {
    pub run: R,
    pub halt: Halt,
}

impl<R: Run> Run for HaltedBy<R> {
    fn output(&self, call: Call, _: &Halt) -> io::Result<Ended> {
        self.run.output(call, &self.halt)
    }
}

/// Where the JSON of a program that gives no answer holds its reason: the
/// family's one form first
/// (every-tool-prints-an-error-in-one-json-form), then the forms that boom
/// and flume print until each has taken it.
const REASONS: [&str; 4] = [
    "/error/message",
    "/refused/reason",
    "/not_run/reason",
    "/refused/refusal/reason",
];

/// The reason in `answer`, the JSON that a program printed where it gave no
/// answer, or none where it holds none. Its other members change nothing.
pub fn reason(answer: &Value) -> Option<&str> {
    REASONS
        .iter()
        .find_map(|field| answer.pointer(field)?.as_str())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// The reason of the one form, whatever else its error holds, and of
    /// each older form, the one form first; none where there is no reason.
    #[test]
    fn a_reason_in_each_form() {
        for (answer, expected) in [
            (
                json!({"error": {"kind": "refused", "message": "why", "next": []}}),
                Some("why"),
            ),
            (json!({"refused": {"reason": "why"}}), Some("why")),
            (json!({"not_run": {"reason": "why"}}), Some("why")),
            (
                json!({"refused": {"refusal": {"reason": "why"}}}),
                Some("why"),
            ),
            (
                json!({"error": {"kind": "eclipsed", "message": "why", "next": [], "moon": 3}}),
                Some("why"),
            ),
            (
                json!({"error": {"message": "the new"}, "refused": {"reason": "the old"}}),
                Some("the new"),
            ),
            (json!({"error": {"kind": "failed", "next": []}}), None),
            (json!({"clone": {"folder": null}}), None),
            (Value::Null, None),
        ] {
            assert_eq!(reason(&answer), expected, "{answer}");
        }
    }
}

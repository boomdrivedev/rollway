//! The judge's JSON form, one function of two texts, the standing and the
//! act, which gives the verdict as text or words that say why a text
//! cannot be read. Both builds call it: the machine's through the table of
//! cases, and the WebAssembly module's through its export.

use std::fmt;

use serde::Deserialize;
use serde_json::error::Category;

use crate::act::{Act, Unreadable};
use crate::judge::verdict;
use crate::plan::Standing;

/// An event as the log holds it: its name, such as `v1.UnitAdded`, and its
/// arguments.
#[derive(Deserialize)]
struct Event {
    name: String,
    args: serde_json::Value,
}

/// Judges the act whose text is `act`, an event as the log holds it,
/// against the standing whose text is `standing`. It gives the verdict's
/// text, `{ "taken": <standing> }` or `{ "refused": { "rule", "words",
/// "offer" } }`, or the words that say why a text cannot be read.
pub fn judge_json(standing: &str, act: &str) -> Result<String, String> {
    let standing: Standing =
        serde_json::from_str(standing).map_err(|error| unread("the standing", &error))?;
    let event: Event = serde_json::from_str(act).map_err(|error| unread("the act", &error))?;
    let act =
        Act::from_event(&event.name, event.args).map_err(|unreadable| unreadable.to_string())?;
    // The verdict holds only strings, numbers, lists and maps keyed by
    // strings, which serde_json always writes.
    Ok(serde_json::to_string_pretty(&verdict(&standing, &act))
        .expect("a verdict is always written as JSON"))
}

/// Why the text of `what` cannot be read.
fn unread(what: &str, error: &serde_json::Error) -> String {
    match error.classify() {
        Category::Data => format!("{what} cannot be read: {error}"),
        Category::Io | Category::Syntax | Category::Eof => format!("{what} is not JSON: {error}"),
    }
}

impl fmt::Display for Unreadable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unreadable::NoAct(name) => {
                write!(f, "the event {name} is no act on the plan or a proposal")
            }
            Unreadable::Args(name, error) => write!(f, "the event {name} cannot be read: {error}"),
        }
    }
}

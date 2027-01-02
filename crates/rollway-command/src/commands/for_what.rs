//! What work waits for, in words, as each command that shows the plan says it
//! (each-wait-names-whom-or-what-it-waits-on).

use rollway_rules::long_waits::{InLine, MadeBy, Since, Waits, WaitsOn};

use super::idle::when;
use super::Now;

/// Each word of flume's for the room that an agent's seat takes, of whichever of its bounds
/// is full.
const SEATS: [&str; 5] = ["host", "stream", "kept-free", "pool", "turn"];

/// The room `room`, flume's own word, with the place in `line` where flume gives it. A word
/// that Rollway does not know can be of room that is no seat.
fn room(room: Option<&str>, line: Option<InLine>) -> String {
    let is_seat = room.is_none_or(|room| SEATS.contains(&room));
    let what = if is_seat { "a free seat" } else { "room" };
    line.map_or_else(
        || what.to_owned(),
        |line| format!("{what}, {} of {} in line", line.place, line.of),
    )
}

/// `since` and the time, or none where nobody gives it.
pub(super) fn since(since: &Since, now: Now) -> Option<String> {
    match since {
        Since::At(at) => Some(format!("since {}", when(*at, now.at, now.offset))),
        Since::Unread(_) => None,
    }
}

/// What made work wait for an approval.
fn made(by: &MadeBy, now: Now) -> String {
    let set = |who: &str, at| format!("{who} set it to wait at {}", when(at, now.at, now.offset));
    match by {
        MadeBy::Member { member, set_at } => set(member, *set_at),
        MadeBy::Agent { set_at, .. } => set("an agent", *set_at),
        MadeBy::Branch { branch, .. } => format!("by the policy of {branch}"),
    }
}

/// That work needs the approval for which `wait` stands, made to wait `by`, and since when.
pub(super) fn needs_approval(wait: &Waits, by: &MadeBy, now: Now) -> String {
    let (made, since) = (made(by, now), since(&wait.since, now));
    match by {
        MadeBy::Branch { .. } => {
            let since = since.map(|since| format!(", {since}"));
            format!("needs approval {made}{}", since.unwrap_or_default())
        }
        MadeBy::Member { .. } | MadeBy::Agent { .. } => {
            let since = since.map(|since| format!(" {since}"));
            format!("needs approval{}: {made}", since.unwrap_or_default())
        }
    }
}

/// What a tool holds work back for on `on`, as `waits for a free seat`, or none where it
/// waits for anything else.
pub(super) fn in_a_tool(on: &WaitsOn) -> Option<String> {
    Some(match on {
        WaitsOn::Room {
            room: word, line, ..
        } => format!("waits for {}", room(word.as_deref(), *line)),
        WaitsOn::MergeQueue => "waits for the merge queue".to_owned(),
        _ => return None,
    })
}

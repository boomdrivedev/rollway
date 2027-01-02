//! What work waits for, in words, as each command that shows the plan says it
//! (each-wait-names-whom-or-what-it-waits-on).

use rollway_rules::act::WorkType;
use rollway_rules::long_waits::{For, InLine, MadeBy, Named, Since, Waits, WaitsOn};
use rollway_rules::records::branch;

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

/// What stands on `on`, as it reads after `for`: `your answer`, or `a free seat, 2 of 3 in
/// line`. Each work that it waits for goes by what `named` gives of it.
pub(super) fn for_what(on: &WaitsOn, now: Now, named: &dyn Fn(&Named) -> String) -> String {
    match on {
        WaitsOn::Person { act, made_by, .. } => match (act, made_by) {
            (For::Answer, _) => "your answer".to_owned(),
            (For::Move, _) => "your move".to_owned(),
            (For::Approval, None) => "approval".to_owned(),
            (For::Approval, Some(by @ MadeBy::Branch { .. })) => {
                format!("approval, {}", made(by, now))
            }
            (For::Approval, Some(by)) => format!("approval: {}", made(by, now)),
        },
        WaitsOn::Agent { role, act } => {
            let act = match act {
                For::Answer => "an answer",
                For::Move => "a move",
                For::Approval => "approval",
            };
            format!("{act} from {role}")
        }
        WaitsOn::Work { work } => {
            let Some((first, others)) = work.split_first() else {
                return "other work".to_owned();
            };
            let runs = first.runs.as_ref().map(|runs| format!(" to run {runs}"));
            let first = format!("{}{}", named(first), runs.unwrap_or_default());
            match others.len() {
                0 => first,
                more => format!("{first} and {more} more"),
            }
        }
        WaitsOn::MergeQueue => "the merge queue".to_owned(),
        WaitsOn::Room {
            room: word, line, ..
        } => room(word.as_deref(), *line),
        WaitsOn::Hold { by: Some(by) } => format!("the end of a hold by {by}"),
        WaitsOn::Hold { by: None } => "the end of a hold".to_owned(),
        WaitsOn::Planning => "planning".to_owned(),
        WaitsOn::Boom => "Boom".to_owned(),
        WaitsOn::Join => "the drive's join to a cloud".to_owned(),
        WaitsOn::Run => "a run".to_owned(),
    }
}

/// The name of other work that work waits for: of a bolt its branch.
pub(super) fn by_name(named: &Named) -> String {
    match named.work {
        WorkType::Unit => named.name.clone(),
        WorkType::Bolt => branch(&named.name),
    }
}

/// `for` and what stands on `on`, each work by its name, with the command that answers it
/// where it waits for the person.
pub(super) fn with_command(on: &WaitsOn, now: Now) -> String {
    let what = for_what(on, now, &by_name);
    match on {
        WaitsOn::Person {
            command: Some(command),
            ..
        } => format!("for {what}: {command}"),
        _ => format!("for {what}"),
    }
}

/// Since when `wait` is, where that is known, and for what, as [`with_command`] gives it.
pub(super) fn waits_for(wait: &Waits, now: Now) -> String {
    let what = with_command(&wait.on, now);
    match since(&wait.since, now) {
        Some(since) => format!("{since}, {what}"),
        None => what,
    }
}

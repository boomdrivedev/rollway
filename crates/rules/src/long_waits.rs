//! What work that does not run waits for, since when, and which of these waits are
//! long (each-wait-names-whom-or-what-it-waits-on). The host gathers each wait from
//! its store and from the tools that own it, and this module calls nothing
//! (decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database).

use time::{Duration, OffsetDateTime};

use crate::act::WorkType;

/// A wait is long once it has lasted for more than this.
pub const LONG: Duration = Duration::minutes(10);

/// What a unit or a bolt waits for, and since when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waits {
    pub on: WaitsOn,
    pub since: Since,
}

/// When a wait began.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Since {
    At(OffsetDateTime),
    /// Nobody gives it, for this reason.
    Unread(String),
}

/// Whom or what work waits for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WaitsOn {
    /// The person, with the command that answers it where there is one, and for an
    /// approval what made the work wait for it.
    Person {
        act: For,
        command: Option<String>,
        made_by: Option<MadeBy>,
    },
    /// An agent, by its role.
    Agent { role: String, act: For },
    /// Other work, each by its name.
    Work { work: Vec<Named> },
    /// The merge queue, which holds it and does not test it yet.
    MergeQueue,
    /// Room for its agent: why there is none, in the word of the tool that holds the
    /// line, its place in that line, and when there is room again. Each is none where
    /// the tool does not give it.
    Room {
        room: Option<String>,
        line: Option<InLine>,
        until: Option<OffsetDateTime>,
    },
    /// The end of a hold, with who holds it where that is known.
    Hold { by: Option<String> },
    /// A plan that rests on a rule as it stands.
    Planning,
    /// Boom's word on whether a rule changed.
    Boom,
    /// The drive's join to a cloud.
    Join,
    /// A run that takes it up.
    Run,
}

/// What a person or an agent is to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum For {
    Answer,
    Move,
    Approval,
}

/// A place in a line, the first being 1, and how many stand in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InLine {
    pub place: usize,
    pub of: usize,
}

/// What made a bolt or a unit wait for an approval.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MadeBy {
    /// A member set it to wait.
    Member {
        member: String,
        set_at: OffsetDateTime,
    },
    /// An agent at work in a place set it to wait.
    Agent {
        place: String,
        set_at: OffsetDateTime,
    },
    /// The policy of the branch that it lands on, which asks these to approve.
    Branch {
        branch: String,
        approvers: Vec<String>,
    },
}

/// Work that other work waits for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    pub work: WorkType,
    pub id: String,
    pub name: String,
    /// Where the work must run, in words, or none where it need only merge.
    pub runs: Option<String>,
}

/// Those of `waits` that began more than [`LONG`] before `now`, the longest first, and
/// two that began at one moment in the order given. One whose beginning is not known
/// is not among them.
pub fn long<T>(waits: Vec<(T, Waits)>, now: OffsetDateTime) -> Vec<(T, Waits)> {
    let began = |waits: &Waits| match waits.since {
        Since::At(at) => Some(at),
        Since::Unread(_) => None,
    };
    let mut long: Vec<(T, Waits)> = waits
        .into_iter()
        .filter(|(_, waits)| began(waits).is_some_and(|at| now - at > LONG))
        .collect();
    long.sort_by_key(|(_, waits)| began(waits));
    long
}

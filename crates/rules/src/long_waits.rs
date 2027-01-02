//! What work that does not run waits for, since when, and which of these waits are
//! long (each-wait-names-whom-or-what-it-waits-on). The host gathers each wait from
//! its store and from the tools that own it, and this module calls nothing
//! (decision-logic-is-in-a-crate-with-no-runtime-network-git-or-database).

use serde::Serialize;
use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::{Duration, OffsetDateTime, UtcOffset};

use crate::act::WorkType;
use crate::plan::{NewWork, Standing, Unit, UnitState};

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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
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

impl WaitsOn {
    /// The wait as JSON, by its `kind`, with the fields of that kind.
    fn json(&self) -> Value {
        match self {
            WaitsOn::Person {
                act,
                command,
                made_by,
            } => {
                let mut person = json!({"kind": "person", "for": act, "command": command});
                if let Some(made_by) = made_by {
                    person["made_by"] = made_by.json();
                }
                person
            }
            WaitsOn::Agent { role, act } => json!({"kind": "agent", "role": role, "for": act}),
            WaitsOn::Work { work } => {
                let work: Vec<Value> = work.iter().map(Named::json).collect();
                json!({"kind": "work", "work": work})
            }
            WaitsOn::MergeQueue => json!({"kind": "merge-queue"}),
            WaitsOn::Room { room, line, until } => {
                let mut of_room = json!({
                    "kind": "room",
                    "room": room,
                    "place_in_line": line.map(|line| line.place),
                    "in_line": line.map(|line| line.of),
                });
                if let Some(until) = until {
                    of_room["until_at"] = in_utc(*until);
                }
                of_room
            }
            WaitsOn::Hold { by } => json!({"kind": "hold", "by": by}),
            WaitsOn::Planning => json!({"kind": "planning"}),
            WaitsOn::Boom => json!({"kind": "boom"}),
            WaitsOn::Join => json!({"kind": "join"}),
            WaitsOn::Run => json!({"kind": "run"}),
        }
    }
}

impl MadeBy {
    fn json(&self) -> Value {
        match self {
            MadeBy::Member { member, set_at } => {
                json!({"source": "member", "member": member, "set_at": in_utc(*set_at)})
            }
            MadeBy::Agent { place, set_at } => {
                json!({"source": "agent", "place": place, "set_at": in_utc(*set_at)})
            }
            MadeBy::Branch { branch, approvers } => {
                json!({"source": "branch", "branch": branch, "approvers": approvers})
            }
        }
    }
}

impl Named {
    fn json(&self) -> Value {
        let mut named = json!({"work": self.work, "id": self.id, "name": self.name});
        if let Some(runs) = &self.runs {
            named["runs"] = json!(runs);
        }
        named
    }
}

impl Waits {
    /// The wait as JSON: what it `waits_on`, and `since_at`, null with the reason as
    /// `since_unread` where nobody gives it
    /// (a-figure-a-tool-cannot-measure-is-absent-with-its-reason).
    pub fn json(&self) -> Value {
        let mut waits = json!({"waits_on": self.on.json(), "since_at": null});
        match &self.since {
            Since::At(at) => waits["since_at"] = in_utc(*at),
            Since::Unread(why) => waits["since_unread"] = json!(why),
        }
        waits
    }
}

/// `at` in RFC 3339 and UTC (a-recorded-time-is-rfc-3339-in-a-field-named-at).
fn in_utc(at: OffsetDateTime) -> Value {
    let at = at.to_offset(UtcOffset::UTC);
    at.format(&Rfc3339).map_or(Value::Null, Value::String)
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

/// What the queued `unit` of `standing` waits for, the first that holds: its bolt that
/// came back, the units whose work it needs, planning, Boom, the drive's join to a
/// cloud, or else a run. One whose bolt landed or was dropped without it starts by no
/// run, so it waits for the person's move. None of a unit that is not queued.
pub fn queued(standing: &Standing, unit: &Unit) -> Option<WaitsOn> {
    if unit.state != UnitState::Queued {
        return None;
    }
    let plan = &standing.plan;
    let bolt = unit.bolt.as_deref().and_then(|id| plan.bolt(id));
    if bolt.is_some_and(|bolt| !bolt.is_open()) {
        return Some(WaitsOn::Person {
            act: For::Move,
            command: None,
            made_by: None,
        });
    }
    if let Some(bolt) = bolt.filter(|bolt| bolt.came_back) {
        return Some(WaitsOn::Work {
            work: vec![Named {
                work: WorkType::Bolt,
                id: bolt.bolt.clone(),
                name: bolt.name.clone(),
                runs: None,
            }],
        });
    }
    let work = needs(standing, unit);
    Some(if !work.is_empty() {
        WaitsOn::Work { work }
    } else if standing.waits_for_planning(unit) {
        WaitsOn::Planning
    } else if !standing.not_known(unit).is_empty() {
        WaitsOn::Boom
    } else if standing.new_work != NewWork::Starts {
        WaitsOn::Join
    } else {
        WaitsOn::Run
    })
}

/// Each unit whose work the queued `unit` of `standing` needs and does not have yet, in
/// the order in which the unit names them.
pub fn needs(standing: &Standing, unit: &Unit) -> Vec<Named> {
    let plan = &standing.plan;
    let waits = unit.waits.iter().filter(|wait| {
        let waited = plan.unit(wait.unit());
        !wait.is_merged() || waited.is_none_or(|waited| !plan.base_holds(unit, waited))
    });
    let named = waits.map(|wait| {
        let id = wait.unit();
        Named {
            work: WorkType::Unit,
            id: id.to_owned(),
            name: plan
                .unit(id)
                .map_or_else(|| id.to_owned(), |unit| unit.name.clone()),
            runs: wait.place_words(),
        }
    });
    named.collect()
}

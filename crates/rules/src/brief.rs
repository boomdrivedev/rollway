//! The brief of a unit's launch, one text that the command line on a drive
//! with no cloud and the cloud both give the unit's agent. It holds little
//! of the unit, and the path by which the agent learns the rest from
//! Rollway, Boom and the code. It reads the plan and calls nothing.

use crate::missing::missing;
use crate::plan::{Standing, Unit};

/// The drive that each tool of the family reaches where none is named.
const LOCAL: &str = "local";

/// The brief of the launch of `unit` on `drive`, in Markdown: what its words
/// say is missing, which its first stage asks for, its words, its claims by version and its bolt's name, each left out where empty, then
/// the path to the rest. It holds nothing of another unit
/// (a-units-launch-carries-only-its-unit).
pub fn unit_brief(standing: &Standing, unit: &Unit, drive: &str) -> String {
    let claims: Vec<String> = unit
        .claims
        .iter()
        .map(|claim| format!("- {claim}"))
        .collect();
    let bolt = unit.bolt.as_deref().and_then(|id| standing.plan.bolt(id));
    let (lacks, words) = missing(&unit.words);
    let parts = [
        (!lacks.is_empty()).then(|| ask(&lacks)),
        (!words.is_empty()).then(|| words.to_owned()),
        (!claims.is_empty()).then(|| format!("Claims:\n\n{}", claims.join("\n"))),
        bolt.map(|bolt| format!("Bolt: {}", bolt.name)),
        Some(path(&unit.id, drive)),
    ];
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    parts.join("\n\n")
}

/// What the brief of a unit that lacks `lacks` says of it. Each stage of the
/// unit reads the same brief, so it names the stage that asks.
fn ask(lacks: &[&str]) -> String {
    let lacks: Vec<String> = lacks.iter().map(|each| format!("- {each}")).collect();
    format!(
        "Missing, and nobody has said it yet:\n\n{}\n\n\
         The first stage of this work stops short here and asks for it, before it plans or writes: the propose stage of a change, or the one stage of a fix or a chore. Never guess it. A stage that has the answer goes on by it.",
        lacks.join("\n")
    )
}

/// The path to what the brief of the unit `unit` leaves out, the same lines
/// for each unit and each kind. Each command names `drive`, so that it runs
/// as it stands and reads no other drive. `boom`'s name none where Rollway's
/// is [`LOCAL`]: Boom then reads its host's default, which can have another
/// name. The unit goes by its id, which names it alone in the drive.
fn path(unit: &str, drive: &str) -> String {
    let boom = if drive == LOCAL {
        String::new()
    } else {
        format!(" --drive {drive}")
    };
    format!(
        "Your plan says no more about your work than this. Learn the rest before you write.\n\
         \n\
         1. `rollway show {unit} --drive {drive}`: your outcome, your bolt and its goal, the units beside you, what merged before you, and the milestone.\n\
         2. `boom show <name>@<version>{boom}` for each claim above, whole: its reasons, the claims that it rests on, its intent and its narrative.\n\
         3. `boom query{boom}`: every claim that binds this repository. Read whole each one that your work touches.\n\
         4. The code.\n\
         \n\
         Then say in a few lines what your work is for and what binds it, and begin. Where a claim doesn't say what you need to know, stop short and name what is missing."
    )
}

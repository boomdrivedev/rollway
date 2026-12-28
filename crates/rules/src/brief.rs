//! The brief of a unit's launch, one text that the command line on a drive
//! with no cloud and the cloud both give the unit's agent. It reads the plan
//! and calls nothing.

use crate::plan::{Standing, Unit};
use crate::tries::Try;

/// The brief of the launch of `unit`, in Markdown: its words, its claims,
/// the names of the units that it waited for, its bolt's name and goal, and
/// what is known of each try of it before, each left out where empty. It holds nothing else of another unit
/// (a-units-launch-carries-only-its-unit).
pub fn unit_brief(standing: &Standing, unit: &Unit) -> String {
    let plan = &standing.plan;
    let listed = |heading: &str, items: Vec<&str>| {
        let items: Vec<String> = items.iter().map(|item| format!("- {item}")).collect();
        (!items.is_empty()).then(|| format!("## {heading}\n\n{}", items.join("\n")))
    };
    let claims = unit.claims.iter().map(String::as_str).collect();
    let waited = unit
        .waits
        .iter()
        .map(|id| plan.unit(id).map_or(id.as_str(), |unit| &unit.name));
    let bolt = unit.bolt.as_deref().and_then(|id| plan.bolt(id));
    let tried: Vec<String> = standing.tries(&unit.id).iter().map(tried).collect();
    let parts = [
        (!unit.words.is_empty()).then(|| unit.words.clone()),
        listed("Claims", claims),
        listed("Merged before this unit", waited.collect()),
        bolt.map(|bolt| format!("## Bolt\n\n{}: {}", bolt.name, bolt.goal)),
        listed("Tried before", tried.iter().map(String::as_str).collect()),
    ];
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    parts.join("\n\n")
}

/// How one try ended, with the words that its end and its retry gave.
fn tried(each: &Try) -> String {
    let said = each.said();
    match &each.asked {
        Some(asked) => format!("{said}\n  For the next try: {asked}"),
        None => said,
    }
}

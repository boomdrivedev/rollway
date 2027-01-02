//! What a member reads once an act on the milestones is written: when it was
//! signed, and the milestones as the store then holds them. It says of no target
//! whether it is met, which the command that it names works out
//! (a-milestones-state-is-worked-out-and-only-its-reaching-is-stored).

use rollway_rules::{Milestone, MilestoneState, Standing};
use serde_json::{json, Value};
use weir_terminal::{Heading, Page, Weight, Words};

use super::{Signed, SHOWS};
use crate::commands::milestones::heading;
use crate::commands::{next_command, waits_for_cloud, Answer, Host};
use crate::pages;
use crate::store::drive_store::Reached;
use crate::timber::plain;

/// The answer to the act `signed`, which `line` says. Where it waits for the
/// cloud, `waits` names it, and no milestone is listed: the cloud can still pass
/// it over.
pub(super) async fn answered(host: &Host, signed: Signed, waits: &str, line: &str) -> Answer {
    let Signed { mut args, reached } = signed;
    let next = next_command(host, SHOWS);
    if reached == Reached::Waits {
        return waits_for_cloud(waits, next, args);
    }
    let mut page = Page::new();
    page.push(Words::new(Weight::Plain, line));
    page.blank();
    // The act stands whatever this read gives, so no failure of it refuses the
    // command.
    match host.store.reading(|reading| reading.standing()).await {
        Ok(standing) => {
            let listed = listed(&standing);
            list(&mut page, &listed);
            args["milestones"] = listed.iter().map(|held| json_of(held)).collect();
        }
        Err(why) => {
            let why = format!("The milestones are not read now: {}", plain(&why));
            page.push(Words::new(Weight::Plain, why));
            args["milestones"] = Value::Null;
        }
    }
    args["next"] = json!([next]);
    page.push(pages::command("See what is left: ", &next));
    Answer::new(page, args)
}

/// The open milestones in the drive's order, and then the reached ones.
fn listed(standing: &Standing) -> Vec<&Milestone> {
    let of = |state: MilestoneState| {
        let held = standing.milestones.iter();
        held.filter(move |held| held.state == state)
    };
    of(MilestoneState::Open)
        .chain(of(MilestoneState::Reached))
        .collect()
}

/// Adds `milestones` to `page`, each with how many targets it has.
fn list(page: &mut Page, milestones: &[&Milestone]) {
    let open = milestones.iter().filter(|held| held.is_open()).count();
    page.push(heading(open, milestones.len() - open));
    for held in milestones {
        let note = match (held.state, held.targets.len()) {
            (MilestoneState::Reached, _) => "reached".to_owned(),
            (_, 1) => "1 target".to_owned(),
            (_, more) => format!("{more} targets"),
        };
        page.push(Heading::new(&held.name).note(note));
    }
}

fn json_of(held: &Milestone) -> Value {
    json!({
        "milestone": held.milestone,
        "name": held.name,
        "state": held.state,
        "targets": held.targets.len(),
    })
}

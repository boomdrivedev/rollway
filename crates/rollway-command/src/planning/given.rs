//! The text that the sessions of a planning run are given, `given.md`: the
//! drive's constitution and its context map, the rest of the drive, the
//! whole plan of each due repository, and each due rule whole, the most
//! stable first, so that one run's text starts as another's
//! (a-sessions-context-comes-in-layers-from-the-drive-to-the-piece-of-work;
//! design-and-planning-read-the-whole-context-map).

use rollway_brief::Brief;
use rollway_rules::{Change, Standing};

use super::find::{same_rule, Found, Is, Read};
use super::open::{MembersChange, OpenPlan, UnitStands};
use super::walk::record_name;

/// What Boom gives of the drive and of the due rules.
#[derive(Clone, Debug, Default)]
pub struct Drive {
    /// The constitution's claims, each by its version, in order.
    pub constitution: Vec<String>,
    /// The contexts and the relationships between them, in order.
    pub map: Vec<String>,
    /// Each due rule with the narratives that go with it.
    pub narratives: Vec<(String, Vec<String>)>,
    /// Each version read.
    pub read: Read,
}

/// What `given.md` is written from.
pub struct Giving<'a> {
    pub brief: &'a Brief,
    pub standing: &'a Standing,
    pub plans: &'a [OpenPlan],
    pub found: &'a Found,
    pub drive: &'a Drive,
    pub members: &'a [MembersChange],
    /// Each bolt whose branch was not read, by its repository and name.
    pub unread: &'a [(String, String)],
}

/// The text.
pub fn text(giving: &Giving<'_>) -> String {
    let mut text = String::from("# What this run is given\n");
    of_the_drive(&mut text, giving.drive);
    rest(&mut text, giving);
    for plan in giving.plans {
        whole_plan(&mut text, giving, plan);
    }
    due(&mut text, giving);
    text
}

/// A claim whole, under a heading of `level`.
fn whole(text: &mut String, read: &Read, cited: &str, level: &str) {
    text.push_str(&format!("\n{level} {cited}\n"));
    let Some(whole) = read.get(cited) else {
        return;
    };
    text.push_str(&format!("\n{}\n", whole.statement.trim()));
    if let Some(body) = whole.body.as_deref().map(str::trim) {
        if !body.is_empty() {
            // A heading of the claim's own text stays under the claim's.
            text.push_str(&format!("\n{}\n", under(body, level.len())));
        }
    }
    for path in &whole.paths {
        text.push_str(&format!("- owns {path}\n"));
    }
}

/// `body` with each of its headings `level` deeper, but in a fence.
fn under(body: &str, level: usize) -> String {
    let mut fenced = false;
    let lines = body.lines().map(|line| {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        if !fenced && line.starts_with('#') {
            format!("{}{line}", "#".repeat(level))
        } else {
            line.to_owned()
        }
    });
    lines.collect::<Vec<_>>().join("\n")
}

fn of_the_drive(text: &mut String, drive: &Drive) {
    text.push_str("\n## The drive's constitution\n");
    if drive.constitution.is_empty() {
        text.push_str("\nBoom holds no constitution for this drive.\n");
    }
    for cited in &drive.constitution {
        whole(text, &drive.read, cited, "###");
    }
    text.push_str("\n## The drive's context map\n");
    if drive.map.is_empty() {
        text.push_str(
            "\nBoom holds no context for this drive: until someone draws one, each repository is one context.\n",
        );
    }
    for cited in &drive.map {
        whole(text, &drive.read, cited, "###");
    }
}

/// Each open bolt of each other repository, in a line.
fn rest(text: &mut String, giving: &Giving<'_>) {
    text.push_str("\n## The rest of the drive\n\n");
    let due: Vec<&str> = giving.plans.iter().map(|p| p.repository.as_str()).collect();
    let mut others: Vec<&str> = giving
        .standing
        .plan
        .lines
        .keys()
        .map(String::as_str)
        .chain(
            giving
                .standing
                .proposals
                .iter()
                .filter(|proposal| proposal.waits())
                .flat_map(|proposal| proposal.repositories.iter().map(String::as_str)),
        )
        .filter(|repository| !due.contains(repository))
        .collect();
    others.sort_unstable();
    others.dedup();
    let mut any = false;
    for repository in others {
        for bolt in OpenPlan::of(giving.standing, repository, &[]).bolts {
            any = true;
            text.push_str(&format!(
                "- {repository}, bolt {}: {} ({})\n",
                bolt.name,
                bolt.goal.trim(),
                bolt.stands.words()
            ));
        }
    }
    if !any {
        text.push_str("No other repository of the drive has an open bolt.\n");
    }
}

fn whole_plan(text: &mut String, giving: &Giving<'_>, plan: &OpenPlan) {
    let repository = &plan.repository;
    text.push_str(&format!("\n## The plan of {repository}\n"));
    if plan.bolts.is_empty() && plan.units.is_empty() {
        text.push_str("\nIt holds no open bolt and no piece.\n");
    }
    for bolt in &plan.bolts {
        text.push_str(&format!("\n### Bolt {}\n\n", bolt.name));
        text.push_str(&format!("- goal: {}\n", bolt.goal.trim()));
        text.push_str(&format!("- state: {}\n", bolt.stands.words()));
        let owner = bolt.owner.as_deref().unwrap_or("nobody");
        text.push_str(&format!("- owner: {owner}\n"));
        let mut changed = giving.found.changed.iter();
        let changed =
            changed.find(|each| each.repository == *repository && each.bolt == bolt.name);
        let is_unread = giving
            .unread
            .iter()
            .any(|(of, name)| of == repository && *name == bolt.name);
        match changed {
            Some(changed) if changed.paths.is_empty() => {
                text.push_str("- its branch has changed nothing so far\n");
            }
            Some(changed) => text.push_str(&format!(
                "- its branch has changed so far: {}\n",
                changed.paths.join(", ")
            )),
            None if is_unread => text.push_str(&format!(
                "- its branch bolt/{} is not in this tree's clone, so what it changed is not known\n",
                bolt.name
            )),
            None => {}
        }
        let mut marked = giving.found.marked.iter();
        let marked = marked.find(|each| each.repository == *repository && each.bolt == bolt.name);
        if let Some(marked) = marked {
            text.push_str(&format!(
                "- marked, so it needs an answer: {}\n",
                marked.why.join("; ")
            ));
        }
        pieces(text, plan, Some(&bolt.id));
    }
    if plan.units.iter().any(|held| held.unit.bolt.is_none()) {
        text.push_str("\n### Pieces in no bolt\n");
        pieces(text, plan, None);
    }
    waiting(text, giving, plan);
}

/// Each piece of the bolt `bolt`, or each in none.
fn pieces(text: &mut String, plan: &OpenPlan, bolt: Option<&str>) {
    let of_bolt = |held: &&super::open::OpenUnit| held.unit.bolt.as_deref() == bolt;
    for held in plan.units.iter().filter(of_bolt) {
        let unit = &held.unit;
        text.push_str(&format!("\n#### Piece {}\n\n", unit.name));
        text.push_str(&format!("{}\n\n", unit.words.trim()));
        text.push_str(&format!("- state: {}\n", held.stands.words()));
        text.push_str(&format!("- kind: {}, points: {}\n", unit.kind, unit.points));
        text.push_str(&format!("- rules: {}\n", listed(&unit.claims)));
        let waits: Vec<String> = unit.waits.iter().map(|id| plan.unit_name(id)).collect();
        text.push_str(&format!("- waits for: {}\n", listed(&waits)));
    }
}

fn listed(items: &[String]) -> String {
    if items.is_empty() {
        "none".to_owned()
    } else {
        items.join(", ")
    }
}

/// The waiting proposal of `plan`: what the person sent back, and each
/// change that a member made to it.
fn waiting(text: &mut String, giving: &Giving<'_>, plan: &OpenPlan) {
    let Some(proposal) = &plan.proposal else {
        return;
    };
    text.push_str(&format!(
        "\n### The proposal that waits for a yes, {proposal}\n\n"
    ));
    let adds = plan
        .units
        .iter()
        .filter(|held| held.stands == UnitStands::WaitsForAYes)
        .map(|held| held.unit.name.clone())
        .collect::<Vec<_>>();
    text.push_str(&format!("- it adds: {}\n", listed(&adds)));
    for part in &plan.back {
        let units: Vec<String> = part.units.iter().map(|unit| unit.name.clone()).collect();
        text.push_str(&format!(
            "- sent back by {}: {}. The notes: {}\n",
            part.owner.as_deref().unwrap_or("a member"),
            listed(&units),
            if part.notes.trim().is_empty() {
                "none"
            } else {
                part.notes.trim()
            }
        ));
    }
    for made in giving.members.iter().filter(|made| made.proposal == *proposal) {
        let words = change_words(giving.standing, plan, made);
        text.push_str(&format!("- a member changed it, and it stays so: {words}\n"));
    }
}

/// The name of the unit `id`, as the plan, the proposal as it was made or
/// a change of it gives it.
pub fn unit_name(standing: &Standing, plan: &OpenPlan, proposal: &str, id: &str) -> String {
    let held = plan.units.iter().find(|held| held.unit.id == id);
    let in_plan = || standing.plan.unit(id).map(|unit| unit.name.clone());
    let in_proposal = || {
        let proposal = standing.proposal(proposal)?;
        let made = proposal.units.iter().find(|unit| unit.id == id);
        let added = || {
            proposal.changes.iter().find_map(|each| match &each.change {
                Change::Add { unit } if unit.id == id => Some(unit.name.clone()),
                _ => None,
            })
        };
        made.map(|unit| unit.name.clone()).or_else(added)
    };
    held.map(|held| held.unit.name.clone())
        .or_else(in_proposal)
        .or_else(in_plan)
        .unwrap_or_else(|| id.to_owned())
}

fn change_words(standing: &Standing, plan: &OpenPlan, made: &MembersChange) -> String {
    let unit = |id: &str| unit_name(standing, plan, &made.proposal, id);
    match &made.change {
        Change::Move { unit: id, bolt } => match bolt {
            Some(bolt) => format!("moved {} to {}", unit(id), plan.bolt_name(bolt)),
            None => format!("moved {} out of any bolt", unit(id)),
        },
        Change::NewBolt { name, .. } => format!("made the bolt {name}"),
        Change::RenameUnit { name, .. } => format!("named a piece {name}"),
        Change::RenameBolt { name, .. } => format!("named a bolt {name}"),
        Change::Kind { unit: id, kind } => format!("gave {} the kind {kind}", unit(id)),
        Change::Points { unit: id, points } => format!("gave {} {points} points", unit(id)),
        Change::Waits { unit: id, waits } => {
            let waits: Vec<String> = waits.iter().map(|id| unit(id)).collect();
            format!("made {} wait for {}", unit(id), listed(&waits))
        }
        Change::Drop { unit: id } => format!("dropped {}", unit(id)),
        Change::Add { unit } => format!("added {}", unit.name),
    }
}

fn due(text: &mut String, giving: &Giving<'_>) {
    let read = &giving.drive.read;
    let kinds = giving.brief.kinds.join(", ");
    text.push_str(&format!(
        "\n## What is due\n\nThe kinds that a piece may have: {kinds}.\n"
    ));
    let mut said: Vec<&str> = Vec::new();
    for due in &giving.found.due {
        let is = match due.is {
            Is::New => "new: no piece makes it hold",
            Is::Changed => "changed: a piece was planned on another version",
        };
        text.push_str(&format!("\n### In {}: {}\n\n{is}.\n", due.repository, due.rule));
        for on in &due.on {
            let bolt = on.bolt.as_deref().map_or_else(
                || "in no bolt".to_owned(),
                |bolt| format!("of the bolt {bolt}"),
            );
            let started = if on.started { ", has started and" } else { "" };
            text.push_str(&format!(
                "\nThe piece {} {bolt}{started} names {}. The lines that differ:\n\n```diff\n",
                on.piece, on.names
            ));
            let of = |cited: &str| {
                read.get(cited).map_or_else(String::new, |whole| {
                    let body = whole.body.as_deref().unwrap_or_default();
                    format!("{}\n\n{}", whole.statement.trim(), body.trim())
                })
            };
            for line in differing(&of(&on.names), &of(&due.rule)) {
                text.push_str(&format!("{line}\n"));
            }
            text.push_str("```\n");
        }
        if said.contains(&due.rule.as_str()) {
            text.push_str("\nIts text is above, under the other repository.\n");
            continue;
        }
        said.push(&due.rule);
        whole(text, read, &due.rule, "####");
        let mut narratives = giving.drive.narratives.iter();
        let narratives = narratives.find(|(rule, _)| same_rule(rule, &due.rule));
        for cited in narratives.map_or(&[][..], |(_, cited)| cited) {
            if said.contains(&cited.as_str()) {
                text.push_str(&format!(
                    "\nThe narrative {} goes with it too, and is above.\n",
                    record_name(cited)
                ));
                continue;
            }
            said.push(cited);
            text.push_str("\nA narrative that goes with it:\n");
            whole(text, read, cited, "####");
        }
    }
}

/// The lines that `new` takes out of `old` and those that it adds, `- ` and
/// `+ ` before each, in their order.
pub fn differing(old: &str, new: &str) -> Vec<String> {
    let (old, new): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    // How many lines the longest common run from each pair on holds.
    let mut common = vec![vec![0usize; new.len() + 1]; old.len() + 1];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            common[i][j] = if old[i] == new[j] {
                common[i + 1][j + 1] + 1
            } else {
                common[i + 1][j].max(common[i][j + 1])
            };
        }
    }
    let (mut i, mut j, mut lines) = (0, 0, Vec::new());
    while i < old.len() || j < new.len() {
        if i < old.len() && j < new.len() && old[i] == new[j] {
            (i, j) = (i + 1, j + 1);
        } else if j == new.len() || i < old.len() && common[i + 1][j] >= common[i][j + 1] {
            lines.push(format!("- {}", old[i]));
            i += 1;
        } else {
            lines.push(format!("+ {}", new[j]));
            j += 1;
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lines_that_differ() {
        let differ = differing("a\nb\nc", "a\nx\nc\nd");
        assert_eq!(differ, ["- b", "+ x", "+ d"]);
        assert!(differing("a\nb", "a\nb").is_empty());
    }

    #[test]
    fn a_claims_own_headings_go_under_it() {
        let body = "## One\n```sh\n# no heading\n```\n# Two";
        assert_eq!(
            under(body, 3),
            "##### One\n```sh\n# no heading\n```\n#### Two"
        );
    }
}

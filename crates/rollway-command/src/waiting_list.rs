//! The list of the bolts of a proposal that wait, by the names by which a yes takes one
//! alone, in the look of the sheet.

use rollway_rules::{BoltOwner, Proposal, WaitingBolt, WaitingBolts};
use weir_terminal::{Heading, Look, Page, Weight};

use crate::pages;
use crate::sheet::{listing, short};

/// How far in a row stands under the heading of its repository.
const ROW: usize = 2;

/// How far in a note stands that its row has no room for.
const UNDER: usize = 4;

/// What parts the columns of a row.
const GAP: &str = "   ";

/// A row: what waits, how many units of it, and what else there is to say of it.
struct Row {
    name: String,
    units: String,
    notes: Vec<String>,
}

/// Adds to `page` the list of what `waiting` holds of `proposal`: for each repository how many bolts
/// wait, and a row for each and for the units with no bolt. Nothing of a repository of
/// which nothing waits.
pub(crate) fn add(page: &mut Page, waiting: &WaitingBolts, proposal: &Proposal, look: &Look) {
    for repository in &proposal.repositories {
        let bolts = waiting.bolts.iter();
        let bolts = bolts.filter(|bolt| bolt.repository == *repository);
        let mut rows: Vec<Row> = bolts.map(row).collect();
        let named = short(repository, &proposal.repositories);
        let says = match rows.len() {
            0 => format!("{named}: no bolt waits"),
            1 => format!("{named}: 1 bolt waits"),
            count => format!("{named}: {count} bolts wait"),
        };
        rows.extend(waiting.no_bolt.get(repository).map(|count| no_bolt(*count)));
        if rows.is_empty() {
            continue;
        }
        page.blank();
        page.push(Heading::new(says));
        let widest = |of: fn(&Row) -> &str| {
            let widths = rows.iter().map(|row| of(row).chars().count());
            widths.max().unwrap_or_default()
        };
        let widths = (widest(|row| &row.name), widest(|row| &row.units));
        for row in &rows {
            put(page, row, widths, look);
        }
    }
}

/// Adds `row` to `page`, in columns of `widths`: its notes beside it where they fit into
/// the line, and else each on a line under it, so that no id or name is cut.
fn put(page: &mut Page, row: &Row, widths: (usize, usize), look: &Look) {
    let (name, units) = widths;
    let start = match units {
        // Units with no bolt alone have no column of units.
        0 => format!("{:name$}", row.name),
        _ => format!("{:name$}{GAP}{:units$}", row.name, row.units),
    };
    let whole = format!("{start}{GAP}{}", row.notes.join(GAP));
    let fits = |text: &str| {
        let mut line = Page::new();
        pages::add(&mut line, Weight::Plain, ROW, text);
        line.render(look).lines().count() == 1
    };
    if fits(whole.trim_end()) {
        pages::add(page, Weight::Plain, ROW, whole.trim_end());
        return;
    }
    pages::add(page, Weight::Plain, ROW, start.trim_end());
    for note in &row.notes {
        pages::add(page, Weight::Plain, UNDER, note);
    }
}

/// The row of `bolt`.
fn row(bolt: &WaitingBolt) -> Row {
    let units = match &bolt.owners[..] {
        [_, _, ..] if bolt.takes_only() => {
            let each = bolt.owners.iter().map(|own| own.units.len().to_string());
            each.collect::<Vec<String>>().join(" + ")
        }
        _ => units(bolt.units.len()),
    };
    let mut notes = Vec::new();
    if !bolt.after.is_empty() {
        notes.push(format!("after {}", listing(&bolt.after)));
    }
    notes.extend(whose(&bolt.owners));
    if !bolt.takes_only() {
        notes.push("it only loses units: a yes to the whole takes it".to_owned());
    }
    Row {
        name: bolt.name.clone(),
        units,
        notes,
    }
}

/// The row of the `count` units of a repository that have no bolt.
fn no_bolt(count: usize) -> Row {
    let it = if count == 1 { "it" } else { "them" };
    Row {
        name: format!("{} with no bolt", units(count)),
        units: String::new(),
        notes: vec![format!("a yes to the whole takes {it}")],
    }
}

fn units(count: usize) -> String {
    match count {
        1 => "1 unit".to_owned(),
        _ => format!("{count} units"),
    }
}

/// Whose the parts `owners` of a bolt are, and once one has a yes, who gave it and whose
/// it still waits for. Nothing of a bolt in the part of no owner alone that waits.
fn whose(owners: &[BoltOwner]) -> Option<String> {
    let (approved, waiting): (Vec<&BoltOwner>, Vec<&BoltOwner>) =
        owners.iter().partition(|own| own.approved);
    if let ([BoltOwner { owner: None, .. }], []) = (owners, &approved[..]) {
        return None;
    }
    let named = |owners: &[&BoltOwner], of: &str| {
        let owners = owners.iter().map(|own| match &own.owner {
            Some(member) => format!("{member}{of}"),
            None => format!("no owner{of}"),
        });
        listing(&owners.collect::<Vec<String>>())
    };
    Some(match (&approved[..], &waiting[..]) {
        ([], all) => named(all, "'s"),
        (all, []) => format!("approved for {}", named(all, "")),
        (approved, waiting) => format!(
            "approved for {}, waits for the yes of {}",
            named(approved, ""),
            named(waiting, "")
        ),
    })
}

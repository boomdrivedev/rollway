//! The pieces of work that a planning run's first session cuts from all
//! that is due, `work.json`, and their check. The session names no bolt:
//! the next one decides what the plan should be
//! (a-claim-becomes-any-number-of-units-and-a-unit-makes-any-number-of-claims-hold;
//! a-planning-run-gives-each-due-claim-work-or-says-why-it-needs-none).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::find::{Found, Is};
use super::open::OpenPlan;

/// How many characters a piece's words have at most
/// (a-unit-in-the-plan-is-a-short-outcome-and-holds-no-brief).
pub const WORDS: usize = 400;

/// What `work.json` holds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkFile {
    pub pieces: Vec<Cut>,
    #[serde(default)]
    pub made: Vec<MadeBy>,
    #[serde(default)]
    pub none: Vec<NoWork>,
    #[serde(default)]
    pub missing: Vec<Missing>,
}

/// A piece of work, in no bolt yet.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cut {
    pub repository: String,
    pub piece: String,
    pub outcome: String,
    /// Each due rule that it helps to hold.
    pub rules: Vec<String>,
    /// The paths that it will change, as far as can be told.
    pub paths: Vec<String>,
    /// Each piece that it needs first, of this file or of the plan.
    #[serde(default)]
    pub needs: Vec<String>,
}

/// A due rule that an open piece makes hold already.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MadeBy {
    pub repository: String,
    pub rule: String,
    /// The piece of the plan.
    pub by: String,
    pub why: String,
}

/// A due rule that needs no work.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoWork {
    pub repository: String,
    pub rule: String,
    pub why: String,
}

/// What a due rule lacks that a builder needs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Missing {
    pub rule: String,
    pub missing: String,
}

/// What code refuses of a session's file, which `refused.json` holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refusals {
    /// The file that was refused.
    pub file: String,
    pub refusals: Vec<String>,
}

/// Why the words `words` of the piece `piece` are refused, or none.
pub fn words_refused(piece: &str, words: &str) -> Option<String> {
    let length = words.chars().count();
    if words.trim().is_empty() {
        Some(format!("the piece {piece} has no outcome"))
    } else if length > WORDS {
        Some(format!(
            "the outcome of {piece} has {length} characters, and a piece takes {WORDS} at most: say what is so once it is done, and leave the rest in Boom"
        ))
    } else {
        None
    }
}

/// Whether `name` is in kebab case.
pub fn is_name(name: &str) -> bool {
    let is_word = |word: &str| {
        let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
        !word.is_empty() && word.chars().all(plain)
    };
    name.split('-').all(is_word)
}

/// Why `reason` is no reason in one line, or none; `of` names what it is
/// the reason of.
pub fn reason_refused(of: &str, reason: &str) -> Option<String> {
    if reason.trim().is_empty() {
        Some(format!("{of} has no reason: give one line in `why`"))
    } else if reason.trim().contains('\n') {
        Some(format!("the reason of {of} is more than one line"))
    } else {
        None
    }
}

/// Reads `text`, the work's file, and checks it against `found` and
/// `plans`: the file, or each refusal.
pub fn checked(text: &str, found: &Found, plans: &[OpenPlan]) -> Result<WorkFile, Vec<String>> {
    let work: WorkFile = serde_json::from_str(text)
        .map_err(|error| vec![format!("the file does not read: {error}")])?;
    let mut refused = Vec::new();
    let is_due = |repository: &str, rule: &str| {
        let mut due = found.due.iter();
        due.any(|due| due.repository == repository && due.rule == rule)
    };
    let not_due = |repository: &str, rule: &str| {
        format!("{rule} is not due in {repository}: name a due rule by its version, as given.md gives it")
    };

    let mut names: BTreeSet<(&str, &str)> = BTreeSet::new();
    for cut in &work.pieces {
        let name = cut.piece.as_str();
        let Some(plan) = plans.iter().find(|plan| plan.repository == cut.repository) else {
            refused.push(format!(
                "the piece {name} is of {}, where nothing is due",
                cut.repository
            ));
            continue;
        };
        if !is_name(name) {
            refused.push(format!("the piece {name:?} is not named in kebab case"));
        }
        if !names.insert((&cut.repository, name)) {
            refused.push(format!("two pieces of {} are named {name}", cut.repository));
        }
        if plan.unit_named(name).is_some_and(|held| held.covers()) {
            refused.push(format!(
                "the plan of {} has a piece {name} already: name yours another, or say that it makes the rule hold in `made`",
                cut.repository
            ));
        }
        refused.extend(words_refused(name, &cut.outcome));
        if cut.rules.is_empty() {
            refused.push(format!("the piece {name} names no rule"));
        }
        for rule in &cut.rules {
            if !is_due(&cut.repository, rule) {
                refused.push(format!("the piece {name}: {}", not_due(&cut.repository, rule)));
            }
        }
        for need in &cut.needs {
            let mut pieces = work.pieces.iter();
            let is_cut = need != name
                && pieces.any(|each| each.repository == cut.repository && each.piece == *need);
            if !is_cut && plan.unit_named(need).is_none() {
                refused.push(format!(
                    "the piece {name} needs {need}, which is no other piece of the file and no piece of the plan of {}",
                    cut.repository
                ));
            }
        }
    }
    for made in &work.made {
        if !is_due(&made.repository, &made.rule) {
            refused.push(not_due(&made.repository, &made.rule));
        }
        let plan = plans.iter().find(|plan| plan.repository == made.repository);
        let by = plan.and_then(|plan| plan.unit_named(&made.by));
        if !by.is_some_and(|held| held.covers()) {
            refused.push(format!(
                "{} is made by {}, which is no open piece of {}",
                made.rule, made.by, made.repository
            ));
        }
        refused.extend(reason_refused(&made.rule, &made.why));
    }
    for none in &work.none {
        if !is_due(&none.repository, &none.rule) {
            refused.push(not_due(&none.repository, &none.rule));
        }
        refused.extend(reason_refused(&none.rule, &none.why));
    }
    refused.extend(missing_refused(&work.missing, found));

    for due in found.due.iter().filter(|due| due.is == Is::New) {
        let of = |repository: &str, rule: &str| repository == due.repository && rule == due.rule;
        let cut = |cut: &Cut| cut.repository == due.repository && cut.rules.contains(&due.rule);
        let has_piece = work.pieces.iter().any(cut);
        let made = work.made.iter().any(|one| of(&one.repository, &one.rule));
        let none = work.none.iter().any(|one| of(&one.repository, &one.rule));
        if !has_piece && !made && !none {
            refused.push(format!(
                "{} is due in {}, and the file gives it no piece, no open piece that makes it hold and no reason",
                due.rule, due.repository
            ));
        }
        if usize::from(has_piece) + usize::from(made) + usize::from(none) > 1 {
            refused.push(format!(
                "{} has more than one answer in {}: a piece, an open piece that makes it hold, or a reason",
                due.rule, due.repository
            ));
        }
    }
    if refused.is_empty() {
        Ok(work)
    } else {
        Err(refused)
    }
}

/// Each refusal of `missing`: what a rule lacks names a due rule and says
/// something.
pub fn missing_refused(missing: &[Missing], found: &Found) -> Vec<String> {
    let mut refused = Vec::new();
    for one in missing {
        if !found.due.iter().any(|due| due.rule == one.rule) {
            refused.push(format!(
                "`missing` names {}, which is no due rule by its version",
                one.rule
            ));
        }
        if one.missing.trim().is_empty() {
            refused.push(format!("`missing` does not say what {} lacks", one.rule));
        }
    }
    refused
}

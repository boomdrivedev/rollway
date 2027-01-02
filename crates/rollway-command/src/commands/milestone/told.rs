//! What a member reads before their key signs an act on the milestones: each
//! change of the act in its order, drawn from the arguments that the key signs
//! and never from the file or the words that the command was given
//! (what-a-member-signed-is-handed-on-whole). Each text of the changes stands in
//! it to the letter. The ids that Rollway gave are in no line: a milestone shows
//! by the name that it has at that point of the act.

use std::collections::BTreeMap;

use rollway_rules::milestones::MilestoneChange;
use rollway_rules::{Standing, Target};
use serde_json::Value;
use weir_terminal::{Page, Weight, Words};

use super::at_of;
use crate::sign::{self, PublicKey};

/// How far a target stands in, and what is said of it below.
const TARGET: usize = 2;
const UNDER: usize = 4;

/// Who signs, and with which key.
pub(super) struct By {
    pub(super) member: String,
    /// The key's fingerprint.
    pub(super) key: String,
}

impl By {
    pub(super) fn of(member: &str, key: &PublicKey) -> By {
        By {
            member: member.to_owned(),
            key: sign::fingerprint(key),
        }
    }

    /// The line that says who signs.
    fn signs(&self, page: &mut Page) {
        page.blank();
        let signs = format!("{} signs this with the key {}.", self.member, self.key);
        page.push(Words::new(Weight::Plain, signs));
    }
}

/// The milestones at one point of the act: each by its id, with its name and its
/// targets.
struct Milestones(BTreeMap<String, (String, Vec<Target>)>);

impl Milestones {
    fn of(standing: &Standing) -> Milestones {
        let held = standing.milestones.iter();
        let held = held.map(|held| {
            let named = (held.name.clone(), held.targets.clone());
            (held.milestone.clone(), named)
        });
        Milestones(held.collect())
    }

    /// The name of the milestone `id`.
    fn name(&self, id: &str) -> String {
        let held = self.0.get(id);
        held.map_or_else(|| id.to_owned(), |(name, _)| name.clone())
    }

    fn target(&self, milestone: &str, target: &str) -> Option<&Target> {
        let (_, targets) = self.0.get(milestone)?;
        targets.iter().find(|held| held.id() == target)
    }
}

/// The page before the signature of `changes`, which change the milestones of
/// `standing`.
pub(super) fn changes(standing: &Standing, changes: &[MilestoneChange], by: &By) -> Page {
    let mut page = Page::new();
    page.push(Words::new(Weight::Plain, "This changes your milestones."));
    let mut held = Milestones::of(standing);
    for change in changes {
        page.blank();
        one(&mut page, &mut held, change);
    }
    by.signs(&mut page);
    page
}

/// Adds `change` to `page`, and makes it in `held`.
fn one(page: &mut Page, held: &mut Milestones, change: &MilestoneChange) {
    let mut title = |words: String| page.push(Words::new(Weight::Bold, words));
    match change {
        MilestoneChange::Make { milestone, after } => {
            let name = &milestone.name;
            title(match after {
                Some(after) => format!("Makes {name}, after {}", held.name(after)),
                None => format!("Makes {name}, first in the order"),
            });
            page.push(Words::new(Weight::Plain, &milestone.says));
            for each in &milestone.targets {
                target(page, each);
            }
            let named = (name.clone(), milestone.targets.clone());
            held.0.insert(milestone.milestone.clone(), named);
        }
        MilestoneChange::Describe {
            milestone,
            name,
            says,
        } => {
            let before = held.name(milestone);
            if before != *name {
                title(format!("Names {before} {name} from now on"));
            }
            title(format!("Says of {name} from now on"));
            page.push(Words::new(Weight::Plain, says));
            if let Some((held, _)) = held.0.get_mut(milestone) {
                held.clone_from(name);
            }
        }
        MilestoneChange::AddTarget {
            milestone,
            target: added,
        } => {
            title(format!("Adds to {}", held.name(milestone)));
            target(page, added);
            if let Some((_, targets)) = held.0.get_mut(milestone) {
                targets.push(added.clone());
            }
        }
        MilestoneChange::RemoveTarget {
            milestone,
            target: removed,
        } => {
            title(format!("Takes off {}", held.name(milestone)));
            if let Some(removed) = held.target(milestone, removed) {
                target(page, removed);
            }
            if let Some((_, targets)) = held.0.get_mut(milestone) {
                targets.retain(|each| each.id() != removed);
            }
        }
        MilestoneChange::Move { milestone, after } => {
            let name = held.name(milestone);
            title(match after {
                Some(after) => format!("Moves {name} to after {}", held.name(after)),
                None => format!("Moves {name} to first in the order"),
            });
        }
        MilestoneChange::Drop { milestone } => title(format!("Drops {}", held.name(milestone))),
    }
}

/// Adds `target` to `page`: its claim with where its work must run, or its
/// sentence with who ends it.
fn target(page: &mut Page, target: &Target) {
    let (asks, ends) = match target {
        Target::Words { words, by, .. } => {
            (words.as_str(), format!("Ends by the word of {by}."))
        }
        target => (
            target.claim().unwrap_or_default(),
            format!("Runs on {}.", at_of(target).unwrap_or_default()),
        ),
    };
    page.push(Words::new(Weight::Plain, asks).inset(TARGET));
    page.push(Words::new(Weight::Plain, ends).inset(UNDER));
}

/// The page before the signature of `args`, which end a target in words of a
/// milestone of `standing`.
pub(super) fn end(standing: &Standing, args: &Value, by: &By) -> Page {
    let field = |name: &str| args[name].as_str().unwrap_or_default();
    let held = Milestones::of(standing);
    let milestone = field("milestone");
    let mut page = Page::new();
    if let Some(Target::Words {
        words, by: named, ..
    }) = held.target(milestone, field("target"))
    {
        let ends = format!(
            "This ends a target of {}, by the word of {named}",
            held.name(milestone)
        );
        page.push(Words::new(Weight::Bold, ends));
        page.push(Words::new(Weight::Plain, words));
    }
    if !field("words").is_empty() {
        page.blank();
        page.push(Words::new(Weight::Plain, format!("{} adds:", by.member)));
        page.push(Words::new(Weight::Plain, field("words")));
    }
    by.signs(&mut page);
    page
}

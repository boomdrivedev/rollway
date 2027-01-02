//! What a member reads before their key signs an act on the milestones: each
//! change of the act in its order, drawn from the arguments that the key signs
//! and never from the file or the words that the command was given
//! (what-a-member-signed-is-handed-on-whole). Each text of the changes stands in
//! it to the letter. The ids that Rollway gave are in no line: a milestone shows
//! by the name that it has at that point of the act.

use rollway_rules::milestones::MilestoneChange;
use rollway_rules::{Standing, Target};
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

/// The page before the signature of `changes`, which change the milestones of
/// `standing`: each target that they give, with where its work must run.
pub(super) fn changes(_: &Standing, changes: &[MilestoneChange], by: &By) -> Page {
    let mut page = Page::new();
    page.push(Words::new(Weight::Plain, "This changes your milestones."));
    for change in changes {
        match change {
            MilestoneChange::Make { milestone, .. } => {
                milestone.targets.iter().for_each(|each| target(&mut page, each));
            }
            MilestoneChange::AddTarget { target: added, .. } => target(&mut page, added),
            _ => {}
        }
    }
    by.signs(&mut page);
    page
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

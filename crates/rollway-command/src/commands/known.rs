//! What the drive's last run found of each place, by the lines of its file:
//! what a place then waited for, or who held it. While flume is slow, the
//! plan and a unit's read show that, with since when it is known, rather than
//! that the place is at work (each-wait-names-whom-or-what-it-waits-on).

use std::collections::{BTreeMap, BTreeSet};

use super::follow::{Change, What};
use crate::background::{Folder, Line, Reader};

/// The last wait or hold of each place that a run said, by the repository and
/// the name of its unit, its bolt's branch or its fix.
#[derive(Debug, Default)]
pub(super) struct Known {
    waits: BTreeMap<(String, String), Change>,
    /// Those whose merge the merge queue sent back last.
    sent_back: BTreeSet<(String, String)>,
}

impl Known {
    /// What the file in `folder` holds.
    pub(super) fn read(folder: &Folder) -> Known {
        Known::of(Reader::of(folder).new_lines())
    }

    /// A record that the work went on, and an agent that works at it, end the
    /// wait before them. A new commit, more tasks done and a read that failed
    /// do not. A merge that came back is over once the place is tested again
    /// or ends, whoever works on it until then.
    fn of(lines: Vec<Line>) -> Known {
        let mut known = BTreeMap::new();
        let mut sent_back = BTreeSet::new();
        for line in lines {
            match line {
                Line::Record(change, _) => {
                    let name = (change.repository.clone(), change.unit.clone());
                    match change.change {
                        What::SentBack => {
                            sent_back.insert(name.clone());
                        }
                        What::Started
                        | What::MergeRequested
                        | What::MergeCanceled
                        | What::UnderTest
                        | What::Landed
                        | What::Dropped
                        | What::CameBack => {
                            sent_back.remove(&name);
                        }
                        _ => {}
                    }
                    match change.change {
                        What::Waits | What::Held => {
                            known.insert(name, *change);
                        }
                        What::Started
                        | What::Stage
                        | What::Done
                        | What::MergeRequested
                        | What::MergeCanceled
                        | What::UnderTest
                        | What::Landed
                        | What::Dropped
                        | What::CameBack => {
                            known.remove(&name);
                        }
                        _ => {}
                    }
                }
                Line::Now(now) => {
                    known.retain(|(_, unit), _| now.doing.iter().all(|each| each.unit != *unit));
                }
                _ => {}
            }
        }
        Known {
            waits: known,
            sent_back,
        }
    }

    /// That of `unit` of `repository`. `reads` is the command that shows how
    /// it stands now: it takes the place of the command that answered it, as
    /// another question can stand there since.
    pub(super) fn last(
        &self,
        repository: &str,
        unit: &str,
        reads: Option<String>,
    ) -> Option<Change> {
        let last = self.waits.get(&(repository.to_owned(), unit.to_owned()))?;
        Some(as_known(last, reads))
    }

    /// Whether the merge queue sent the merge of `unit` of `repository` back,
    /// as far as a run found.
    pub(super) fn is_sent_back(&self, repository: &str, unit: &str) -> bool {
        self.sent_back
            .contains(&(repository.to_owned(), unit.to_owned()))
    }

    /// Those of the fixes of the bolt with the goal `goal`, whose records
    /// have the goal as their title.
    pub(super) fn of_fixes(&self, repository: &str, goal: &str) -> Vec<Change> {
        let is_of_it = |change: &&Change| {
            change.repository == repository
                && change.unit.starts_with("fix/")
                && change.shown.title == goal
        };
        let fixes = self.waits.values().filter(is_of_it);
        fixes.map(|change| as_known(change, None)).collect()
    }
}

fn as_known(last: &Change, reads: Option<String>) -> Change {
    let mut known = Change {
        command: reads.filter(|_| last.change == What::Waits),
        drop_command: None,
        known_since_at: last.shown.at.clone(),
        ..last.clone()
    };
    if let Some(hold) = &mut known.hold {
        hold.let_go.clear();
    }
    known
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;
    use crate::commands::record::{Doing, Now};

    const AT: &str = "2026-12-26T21:41:50Z";

    fn record(unit: &str, change: What) -> Line {
        let mut change = Change::of("example/bakery", unit, change).with_words("Which color?");
        change.command = Some("flume retry".into());
        change.shown.at = Some(AT.into());
        change.shown.title = "The rye is baked".into();
        Line::Record(Box::new(change), Value::Null)
    }

    /// A wait is the last known of its place until the work goes on, and
    /// says since when it is known, with no command that answers it.
    #[test]
    fn the_last_wait_of_a_place() {
        let works = |unit: &str| {
            let doing = Doing {
                unit: unit.into(),
                stage: "code".into(),
                began: None,
                waits: None,
            };
            Line::Now(Now {
                doing: vec![doing],
                ..Now::default()
            })
        };
        let waits = || record("rye", What::Waits);
        for (after, is_known) in [
            (vec![], true),
            (vec![record("rye", What::Wrote)], true),
            (vec![record("rye", What::NotRead)], true),
            (vec![record("oat", What::Stage), works("oat")], true),
            (vec![record("rye", What::Stage)], false),
            (vec![record("rye", What::Landed)], false),
            (vec![works("rye")], false),
            (vec![works("rye"), waits()], true),
        ] {
            let lines = [waits()].into_iter().chain(after);
            let known = Known::of(lines.collect());
            let last = known.last("example/bakery", "rye", Some("flume status".into()));
            assert_eq!(last.is_some(), is_known);
            if let Some(last) = last {
                assert_eq!(last.words.as_deref(), Some("Which color?"));
                assert_eq!(last.command.as_deref(), Some("flume status"));
                assert_eq!(last.known_since_at.as_deref(), Some(AT));
            }
            assert_eq!(known.last("example/orchard", "rye", None), None);
        }
    }

    /// A merge that came back stays so while an agent works on it, until the
    /// place is tested again or ends.
    #[test]
    fn a_merge_that_came_back() {
        for (after, is_back) in [
            (vec![], true),
            (vec![What::Stage, What::Waits], true),
            (vec![What::UnderTest], false),
            (vec![What::UnderTest, What::Waits], false),
            (vec![What::Landed], false),
        ] {
            let after = after.into_iter().map(|change| record("rye", change));
            let lines = [record("rye", What::SentBack)].into_iter().chain(after);
            let known = Known::of(lines.collect());
            assert_eq!(known.is_sent_back("example/bakery", "rye"), is_back);
            assert!(!known.is_sent_back("example/orchard", "rye"));
        }
    }

    /// A bolt's fixes are found by the goal of the bolt.
    #[test]
    fn the_last_wait_of_a_fix() {
        let lines = vec![
            record("fix/the-bolt-1", What::Waits),
            record("rye", What::Waits),
        ];
        let known = Known::of(lines);
        let of = |goal: &str| known.of_fixes("example/bakery", goal);
        let fixes = of("The rye is baked");
        let units: Vec<&str> = fixes.iter().map(|each| &*each.unit).collect();
        assert_eq!(units, ["fix/the-bolt-1"]);
        assert!(of("Another goal").is_empty());
    }
}

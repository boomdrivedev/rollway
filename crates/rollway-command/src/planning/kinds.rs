//! The kinds of work that can run in a repository, by what flume says of
//! each there. `rollway ask` and `rollway planning find` both take them from
//! here, so that no plan holds a unit that its repository can't build
//! (nothing-starts-on-a-kind-no-host-holds). Where flume gives no answer,
//! its words are the refusal (a-gate-check-fails-what-it-cannot-read).

use std::path::Path;

use serde::{Deserialize, Serialize};
use weir_resident::children::Run;

use crate::flume;

/// The file of a repository that says how flume runs its kinds.
const BINDING: &str = ".config/flume.toml";

/// The kinds that a unit of one repository may name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Runs {
    pub repository: String,
    /// Each that flume would run there and land.
    pub kinds: Vec<String>,
    /// Each other one.
    pub left_out: Vec<LeftOut>,
}

/// A kind that can't run in a repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeftOut {
    pub kind: String,
    /// Flume's reason, after the kind's version, or that flume holds none.
    pub why: String,
    /// Whether flume holds the kind for the repository.
    #[serde(skip)]
    pub is_held: bool,
}

impl LeftOut {
    /// The kind and why it is left out, in one line.
    pub fn words(&self) -> String {
        let why: Vec<&str> = self.why.split_whitespace().collect();
        format!("the kind {} is left out: {}", self.kind, why.join(" "))
    }
}

impl Runs {
    /// The kinds of `named` that flume can run in `folder`, the clone of
    /// `repository`, and land; where `named` is empty, each that it can but
    /// Rollway's own and a bolt's, which no unit names.
    pub fn of(
        run: &dyn Run,
        folder: &Path,
        repository: &str,
        named: &[String],
    ) -> Result<Runs, String> {
        let held = flume::kinds(run, folder)?;
        let of_the_repository = |name: &str| {
            let named = format!("repo/{name}");
            held.iter().any(|kind| kind.name == named)
        };
        let held = held.iter().filter_map(|kind| {
            let (source, name) = kind.name.split_once('/')?;
            match source {
                // A repository can declare a bolt's kind of its own.
                _ if name == "bolt" => None,
                "rollway" => None,
                // flume reads a bare name as the repository's kind, else its own.
                "flume" if of_the_repository(name) => None,
                "flume" | "repo" => Some((name, kind)),
                _ => Some((kind.name.as_str(), kind)),
            }
        });
        let held: Vec<(&str, &flume::Kind)> = held.collect();
        let every: Vec<String>;
        let named = if named.is_empty() {
            every = held.iter().map(|(name, _)| (*name).to_owned()).collect();
            &every
        } else {
            named
        };
        let mut runs = Runs {
            repository: repository.to_owned(),
            kinds: Vec::new(),
            left_out: Vec::new(),
        };
        for kind in named {
            let mut all = held.iter();
            let found = all.find(|(name, held)| name == kind || held.name == *kind);
            let (why, is_held) = match found {
                Some((_, held)) => match &held.refused {
                    None => {
                        runs.kinds.push(kind.clone());
                        continue;
                    }
                    Some(why) => (format!("{}@{}: {why}", held.name, held.version), true),
                },
                None => {
                    let names: Vec<&str> = held.iter().map(|(name, _)| *name).collect();
                    let names = if names.is_empty() {
                        "none".to_owned()
                    } else {
                        names.join(", ")
                    };
                    (
                        format!("flume holds no kind {kind:?} for {repository}: it holds {names}"),
                        false,
                    )
                }
            };
            runs.left_out.push(LeftOut {
                kind: kind.clone(),
                why,
                is_held,
            });
        }
        Ok(runs)
    }

    /// That no work could run in the repository, with why of each kind that
    /// is left out and the file to change.
    pub fn no_work(&self) -> String {
        let lines = self.left_out.iter().map(|one| format!("  {}\n", one.why));
        format!(
            "no work could run in {}:\n{}{BINDING} of that repository says how flume runs its kinds",
            self.repository,
            lines.collect::<String>()
        )
    }
}

/// Why a unit can't have `kind`, where it is one of `left_out`.
pub fn why_left_out(left_out: &[LeftOut], kind: &str) -> Option<String> {
    let one = left_out.iter().find(|one| one.kind == kind)?;
    Some(one.words())
}

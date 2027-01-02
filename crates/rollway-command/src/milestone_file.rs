//! The file that `rollway milestone make` reads, and the one of
//! `describe --targets`: TOML that a person writes, read whole or refused
//! with the file, the table and the key
//! (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
//! Nothing here opens a file, and no refusal repeats a secret
//! (no-tool-repeats-a-secret-or-a-private-name).

use rollway_rules::changing::{Asked, AskedTarget, At, By, Change, Make, On, Place, Spot, What};
use rollway_rules::plan::intent_name;
use rollway_rules::secret::{self, Found};
use toml::{Table, Value};

use crate::timber::plain;

const OF_FILE: &[&str] = &["milestones", "changes"];
const OF_MILESTONE: &[&str] = &["name", "says", "targets", "first", "after"];
const OF_CHANGE: &[&str] = &[
    "milestone",
    "name",
    "says",
    "targets",
    "first",
    "after",
    "drop",
];
const OF_TARGET: &[&str] = &[
    "claim",
    "on",
    "repository",
    "component",
    "channel",
    "installation",
    "words",
    "by",
];

/// How many digits of a claim's version a file gives at the least.
const DIGITS: usize = 4;

/// Why a file is refused.
#[derive(Debug)]
pub enum Unread {
    /// In words, which name the file, the table and the key.
    Words(String),
    /// Where it holds what looks like a secret.
    Secret(Found),
}

/// What `text`, of the file `file`, asks: its milestones to make and its
/// changes.
pub fn read(file: &str, text: &str) -> Result<Asked, Unread> {
    let whole = table(file, text)?;
    asked(&whole).map_err(|why| Unread::Words(format!("{file}: {why}")))
}

/// The list of targets that `text`, of the file `file`, holds under its one key
/// `targets`.
pub fn read_targets(file: &str, text: &str) -> Result<Vec<AskedTarget>, Unread> {
    let whole = table(file, text)?;
    let whole = Entry {
        at: "the file".to_owned(),
        table: &whole,
    };
    let targets = whole.knows(&["targets"]).and_then(|()| {
        let targets = whole.targets()?;
        targets.ok_or_else(|| whole.lacks("targets"))
    });
    targets.map_err(|why| Unread::Words(format!("{file}: {why}")))
}

/// Why `text`, which a person gives for `field`, cannot be shown to the letter,
/// or nothing where it can: the page before a signature holds it as it is, and
/// wraps at each space.
pub fn shows(field: &str, text: &str) -> Result<(), String> {
    let why = if text.trim().is_empty() {
        "is empty"
    } else if plain(text) != text {
        "holds an end of a line, a tab or a character that controls a terminal"
    } else if text.trim() != text {
        "has space at an end"
    } else if text.contains("  ") {
        "has space twice in a row"
    } else {
        return Ok(());
    };
    Err(format!("{field} {why}"))
}

/// `text` as TOML, once no text of it holds a secret: each later refusal can
/// repeat a value.
fn table(file: &str, text: &str) -> Result<Table, Unread> {
    let table: Table = text.parse().map_err(|error: toml::de::Error| {
        let why = plain(error.message());
        Unread::Words(format!("{file} is no TOML: {why}"))
    })?;
    let json = serde_json::to_value(&table)
        .map_err(|error| Unread::Words(format!("{file} is not read: {error}")))?;
    match secret::first_in(&json) {
        Some(found) => Err(Unread::Secret(found)),
        None => Ok(table),
    }
}

fn asked(whole: &Table) -> Result<Asked, String> {
    let whole = Entry {
        at: "the file".to_owned(),
        table: whole,
    };
    whole.knows(OF_FILE)?;
    let (mut makes, mut changes) = (Vec::new(), Vec::new());
    for entry in whole.entries("milestones")? {
        makes.push(make(&entry)?);
    }
    for entry in whole.entries("changes")? {
        changes.push(change(&entry)?);
    }
    if makes.is_empty() && changes.is_empty() {
        return Err(
            "the file is empty: write one [[milestones]] or one [[changes]] or more".to_owned(),
        );
    }
    Ok(Asked { makes, changes })
}

fn make(entry: &Entry) -> Result<Make, String> {
    entry.knows(OF_MILESTONE)?;
    let needs = |key: &str| entry.text(key)?.ok_or_else(|| entry.lacks(key));
    Ok(Make {
        name: needs("name")?,
        says: needs("says")?,
        targets: entry.targets()?.ok_or_else(|| entry.lacks("targets"))?,
        place: entry.place()?,
    })
}

fn change(entry: &Entry) -> Result<Change, String> {
    entry.knows(OF_CHANGE)?;
    let milestone = entry
        .text("milestone")?
        .ok_or_else(|| entry.lacks("milestone"))?;
    let other = entry
        .table
        .keys()
        .find(|key| !["milestone", "drop"].contains(&key.as_str()));
    let what = match (entry.is_true("drop")?, other) {
        (true, None) => What::Drop,
        (true, Some(other)) => return Err(entry.excludes("drop", other)),
        (false, None) => {
            return Err(format!(
                "{} changes nothing: give `name`, `says`, `targets`, `first`, `after` or `drop`",
                entry.at
            ));
        }
        (false, Some(_)) => What::Set {
            name: entry.text("name")?,
            says: entry.text("says")?,
            targets: entry.targets()?,
            place: entry.place()?,
        },
    };
    Ok(Change { milestone, what })
}

fn target(entry: &Entry) -> Result<AskedTarget, String> {
    entry.knows(OF_TARGET)?;
    let (claim, words) = (entry.text("claim")?, entry.text("words")?);
    match (claim, words) {
        (Some(_), Some(_)) => Err(entry.excludes("claim", "words")),
        (None, None) => Err(format!("{} has neither `claim` nor `words`", entry.at)),
        (None, Some(words)) => {
            let mut keys = entry.table.keys();
            if let Some(other) = keys.find(|key| !["words", "by"].contains(&key.as_str())) {
                return Err(entry.excludes("words", other));
            }
            let by = entry.text("by")?.ok_or_else(|| entry.lacks("by"))?;
            let by = match by.as_str() {
                "me" => By::Signer,
                _ => By::Member(by),
            };
            Ok(AskedTarget::Words { words, by })
        }
        (Some(claim), None) => {
            if entry.has("by") {
                return Err(entry.excludes("claim", "by"));
            }
            if !has_version(&claim) {
                return Err(format!(
                    "`claim` of {} is {claim}, and not <name>@<version> with {DIGITS} digits of the version or more",
                    entry.at
                ));
            }
            let on = on(entry)?;
            Ok(AskedTarget::Work { claim, on })
        }
    }
}

/// Whether `claim` is a name with its version, whole or the start of it.
fn has_version(claim: &str) -> bool {
    let name = intent_name(claim);
    let version = claim
        .strip_prefix(name)
        .and_then(|rest| rest.strip_prefix('@'));
    !name.is_empty()
        && version.is_some_and(|version| {
            let is_digit = |c: char| matches!(c, '0'..='9' | 'a'..='f');
            version.len() >= DIGITS && version.chars().all(is_digit)
        })
}

/// Where the work of the target `entry` must run.
fn on(entry: &Entry) -> Result<On, String> {
    let repository = entry.text("repository")?;
    if let Some(on) = entry.text("on")? {
        let whole = ["component", "channel", "installation"];
        if let Some(other) = whole.into_iter().find(|key| entry.has(key)) {
            return Err(entry.excludes("on", other));
        }
        return match on.split_once('/') {
            Some((component, place)) if !component.is_empty() && !place.is_empty() => {
                Ok(On::Named {
                    component: component.to_owned(),
                    place: place.to_owned(),
                    repository,
                })
            }
            _ => Err(format!(
                "`on` of {} is {on}, and not <component>/<channel or installation>",
                entry.at
            )),
        };
    }
    let at = match (entry.text("channel")?, entry.text("installation")?) {
        (Some(_), Some(_)) => return Err(entry.excludes("channel", "installation")),
        (Some(channel), None) => At::Channel(channel),
        (None, Some(installation)) => At::Installation(installation),
        (None, None) => {
            return Err(format!(
                "{} says nowhere that its work must run: give `on`, or `repository`, `component` and one of `channel` and `installation`",
                entry.at
            ));
        }
    };
    Ok(On::Whole(Spot {
        repository: repository.ok_or_else(|| entry.lacks("repository"))?,
        component: entry
            .text("component")?
            .ok_or_else(|| entry.lacks("component"))?,
        at,
    }))
}

/// One table of the file, with how a refusal names it.
struct Entry<'a> {
    at: String,
    table: &'a Table,
}

impl<'a> Entry<'a> {
    /// That it holds no key but those of `known`.
    fn knows(&self, known: &[&str]) -> Result<(), String> {
        let mut keys = self.table.keys();
        let Some(key) = keys.find(|key| !known.contains(&key.as_str())) else {
            return Ok(());
        };
        let close = closest(key, known).map_or_else(
            || {
                let known: Vec<String> = known.iter().map(|key| format!("`{key}`")).collect();
                format!("it takes {}", known.join(", "))
            },
            |close| format!("did you mean `{close}`?"),
        );
        Err(format!(
            "{} has the key `{}`, which Rollway does not know: {close}",
            self.at,
            plain(key)
        ))
    }

    fn has(&self, key: &str) -> bool {
        self.table.contains_key(key)
    }

    fn lacks(&self, key: &str) -> String {
        format!("{} lacks the key `{key}`", self.at)
    }

    fn excludes(&self, key: &str, other: &str) -> String {
        format!("{} has both `{key}` and `{other}`: give one", self.at)
    }

    fn is_no(&self, key: &str, form: &str) -> String {
        format!("`{key}` of {} is no {form}", self.at)
    }

    /// The text under `key`, which a page can show to the letter.
    fn text(&self, key: &str) -> Result<Option<String>, String> {
        let Some(value) = self.table.get(key) else {
            return Ok(None);
        };
        let text = value.as_str().ok_or_else(|| self.is_no(key, "text"))?;
        shows(&format!("`{key}` of {}", self.at), text)?;
        Ok(Some(text.to_owned()))
    }

    /// Whether `key` stands, which is written as `true` or left out.
    fn is_true(&self, key: &str) -> Result<bool, String> {
        match self.table.get(key) {
            None => Ok(false),
            Some(Value::Boolean(true)) => Ok(true),
            Some(_) => Err(format!(
                "`{key}` of {} is not `true`: write `{key} = true`, or leave it out",
                self.at
            )),
        }
    }

    fn place(&self) -> Result<Option<Place>, String> {
        match (self.is_true("first")?, self.text("after")?) {
            (true, Some(_)) => Err(self.excludes("first", "after")),
            (true, None) => Ok(Some(Place::First)),
            (false, after) => Ok(after.map(Place::After)),
        }
    }

    /// Each table of the list under `key`, none where it has no such key.
    fn entries(&self, key: &str) -> Result<Vec<Entry<'a>>, String> {
        let Some(list) = self.table.get(key) else {
            return Ok(Vec::new());
        };
        let no_list = || self.is_no(key, &format!("list of tables: write [[{key}]]"));
        let list = list.as_array().ok_or_else(no_list)?;
        let entries = (1..).zip(list).map(|(number, value)| {
            let table = value.as_table().ok_or_else(no_list)?;
            Ok(Entry {
                at: format!("[[{key}]] {number}"),
                table,
            })
        });
        entries.collect()
    }

    fn targets(&self) -> Result<Option<Vec<AskedTarget>>, String> {
        let Some(list) = self.table.get("targets") else {
            return Ok(None);
        };
        let list = list
            .as_array()
            .ok_or_else(|| self.is_no("targets", "list"))?;
        let mut targets = Vec::new();
        for (number, value) in (1..).zip(list) {
            let at = format!("target {number} of {}", self.at);
            let Some(table) = value.as_table() else {
                return Err(format!(
                    "{at} is no table: write {{ claim = \"<name>@<version>\", on = \"<component>/<place>\" }}"
                ));
            };
            targets.push(target(&Entry { at, table })?);
        }
        Ok(Some(targets))
    }
}

/// The key of `known` that `key` most likely means: the closest one, where at
/// most two letters differ and not all of them.
fn closest<'k>(key: &str, known: &[&'k str]) -> Option<&'k str> {
    let near = known.iter().filter_map(|known| {
        let far = distance(key, known);
        (far <= 2 && far < known.len()).then_some((far, *known))
    });
    near.min_by_key(|(far, _)| *far).map(|(_, known)| known)
}

/// How many letters put in, taken out or replaced make `one` into `other`.
fn distance(one: &str, other: &str) -> usize {
    let other: Vec<char> = other.chars().collect();
    let mut row: Vec<usize> = (0..=other.len()).collect();
    for (above, c) in one.chars().enumerate() {
        let mut corner = above;
        row[0] = above + 1;
        for (at, d) in other.iter().enumerate() {
            let replaced = corner + usize::from(c != *d);
            corner = row[at + 1];
            row[at + 1] = replaced.min(corner + 1).min(row[at] + 1);
        }
    }
    row[other.len()]
}

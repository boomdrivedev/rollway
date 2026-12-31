//! The log of `rollway host`: one line for each cause of a failure as long as the
//! cause stands, so a drive that fails each minute for one cause has one line of it,
//! and no secret (no-tool-repeats-a-secret-or-a-private-name).

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::sync::{Mutex, PoisonError};

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_words::Held;

use super::NAME;
use crate::commands::moment;
use crate::store::drive_store::Clock;

/// How many characters of what another program says are kept.
const LONGEST: usize = 300;

/// What stands in the place of a reason that holds a secret.
pub(super) const HOLDS_A_SECRET: &str = "its reason holds a secret";

pub struct Log {
    out: Mutex<Box<dyn Write + Send>>,
    clock: Clock,
    /// The causes that stand, by what failed.
    standing: Mutex<BTreeMap<String, BTreeSet<String>>>,
}

impl Log {
    /// The log that writes to `out`, by the time of `clock`.
    pub fn new(out: Box<dyn Write + Send>, clock: Clock) -> Log {
        Log {
            out: Mutex::new(out),
            clock,
            standing: Mutex::default(),
        }
    }

    /// Writes one line, dated as weir dates a resident's own lines.
    pub fn line(&self, words: &str) {
        let at = (self.clock)();
        let at = moment(at.replace_nanosecond(0).unwrap_or(at));
        let mut out = self.out.lock().unwrap_or_else(PoisonError::into_inner);
        // A log that takes no line leaves nowhere to say so.
        let _ = writeln!(out, "{at} {NAME}: {}", one_line(words)).and_then(|()| out.flush());
    }

    /// Takes `failures` as all that fails now of `what`: writes a line of each whose
    /// cause does not stand already, and forgets each earlier cause that is not among
    /// them.
    pub fn fails(&self, what: &str, failures: &[String]) {
        let now: BTreeSet<String> = failures.iter().map(|words| cause(words)).collect();
        let before = {
            let mut standing = self.standing.lock().unwrap_or_else(PoisonError::into_inner);
            if now.is_empty() {
                standing.remove(what)
            } else {
                standing.insert(what.to_owned(), now)
            }
        };
        let mut said = before.unwrap_or_default();
        for words in failures {
            if said.insert(cause(words)) {
                self.line(&format!("{what}: {}", told(words)));
            }
        }
    }
}

fn one_line(words: &str) -> String {
    let words: Vec<&str> = words.split_whitespace().collect();
    words.join(" ")
}

/// `words`, which another program or a file gave, as the resident repeats them: on
/// one line, the first [`LONGEST`] characters, and none of them where they hold a
/// secret.
pub fn told(words: &str) -> String {
    let words = one_line(words);
    // Before it is cut, since half a secret can read as none.
    if weir_words::holds(&words, Held::Secret) {
        return HOLDS_A_SECRET.to_owned();
    }
    match words.char_indices().nth(LONGEST) {
        None => words,
        Some(_) => words.chars().take(LONGEST - 1).chain(['…']).collect(),
    }
}

/// The cause that a failure's `words` name, without the parts that differ at each
/// try: a time, and the name of a temporary folder.
fn cause(words: &str) -> String {
    let word = |word: &str| {
        let time = word.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        if OffsetDateTime::parse(time, &Rfc3339).is_ok() {
            return "<time>".to_owned();
        }
        let parts = word.split('/').map(|part| match part {
            part if part.starts_with(".tmp") => "<temporary>",
            part => part,
        });
        let parts: Vec<&str> = parts.collect();
        parts.join("/")
    };
    let words: Vec<String> = words.split_whitespace().map(word).collect();
    words.join(" ")
}

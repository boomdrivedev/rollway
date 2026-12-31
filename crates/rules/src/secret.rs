//! The one look for a secret in what somebody writes, which each way in calls
//! before a key signs it or a store keeps it: the command line's words, a
//! draft, and the module's `made_act` and `secret_in`, for the page and the
//! cloud.
//!
//! The forms are weir's, and Rollway has no pattern of its own
//! (a-capability-is-built-once-in-the-context-responsible-for-it). What this
//! adds is the place, in the shape that Boom's module gives: the field, the
//! line, the letters and the form's name. Nothing here gives any part of what
//! it found (no-tool-repeats-a-secret-or-a-private-name).
//!
//! No reading of a store calls it, so what a store holds already reads as it
//! did.

use std::ops::Range;

use serde_json::{json, Value};
use weir_words::{
    clean, first_secret, first_secret_in_written, Known, SecretForm, INSTEAD_OF_A_MIXED_RUN,
};

/// What a person is told, on every page and by every command.
pub const WORDS: &str =
    "This looks like a key or a password, so it isn't kept. Take it out and send again.";

/// The forms that a known opening tells, which no identifier has.
const KNOWN: [SecretForm; 2] = [SecretForm::PrivateKey, SecretForm::Token];

/// The fields that hold an identifier or a name out of a repository, in which
/// a long mixed run is no secret. Each that the store says is one is among
/// them, which a test of the command line holds. A text below one, in an object
/// such as a unit of `units`, goes by its own field.
const IDENTIFIERS: &[&str] = &[
    "after",
    "approver",
    "artifact",
    "based_on",
    "bolt",
    "bolts",
    "branch",
    "by",
    "claim",
    "claims",
    "dependents",
    "drive",
    "elaboration",
    "entry",
    "head",
    "host",
    "id",
    "intent",
    "intents",
    "launch",
    "member",
    "milestone",
    "name",
    "owner",
    "part_hash",
    "place",
    "proposal",
    "proposal_hash",
    "repositories",
    "repository",
    "revision",
    "signals",
    "signers_last_act",
    "target",
    "unit",
    "units",
    "work_hash",
];

/// The field of an act's signature, whose base64 is no secret and can look
/// like one.
const SIGNATURE: &str = "signature";

/// Where a value holds a secret, and the secret's form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The JSON Pointer of the text that holds it. A key of an object that
    /// holds one is named by the object alone, for its own place repeats it.
    pub field: String,
    /// The line of the text on which it opens, counted from 1.
    pub line: usize,
    /// Where the words that hold it begin in the text, and where they end, in
    /// UTF-16 code units from 0, the end not among them, as a JavaScript
    /// string counts its letters.
    pub letters: Range<usize>,
    pub form: SecretForm,
}

impl Found {
    /// The place as a refusal's `secret` gives it.
    pub fn json(&self) -> Value {
        json!({
            "field": self.field,
            "line": self.line,
            "from": self.letters.start,
            "to": self.letters.end,
            "form": self.form.to_string(),
        })
    }

    /// [`WORDS`] with the place, for whoever has no page that marks it.
    pub fn words(&self) -> String {
        let instead = match self.form {
            SecretForm::MixedRun => format!("; {INSTEAD_OF_A_MIXED_RUN}"),
            SecretForm::PrivateKey | SecretForm::Token => String::new(),
        };
        format!(
            "{WORDS} It is in `{}`, on line {}: {}{instead}",
            self.field, self.line, self.form
        )
    }
}

/// The first text of `value` that holds a secret.
pub fn first_in(value: &Value) -> Option<Found> {
    in_place(value, &mut String::new(), false)
}

/// The first text of the JSON text `text` that holds a secret, and none where
/// it is no JSON, whose refusal repeats nothing of it.
pub fn first_in_json(text: &str) -> Option<Found> {
    first_in(&serde_json::from_str(text).ok()?)
}

/// Where `words`, which a command calls `field`, hold a secret.
pub fn first_in_words(field: &str, words: &str) -> Option<Found> {
    found(field, words, false)
}

/// The place of the first secret of the JSON text `text`, such as an act's
/// own fields or an event, as the JSON text of `{ "field", "line", "from",
/// "to", "form" }`, or none where it holds none; or the words that say why
/// the text cannot be read, which repeat nothing of it.
pub fn secret_in_json(text: &str) -> Result<Option<String>, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|error| format!("the text cannot be read: {error}"))?;
    Ok(first_in(&value).map(|found| found.json().to_string()))
}

/// Where `words`, which stand at `place`, hold a secret; a mixed run is none
/// where `runs` says that they pass.
fn found(place: &str, words: &str, runs: bool) -> Option<Found> {
    let look = |words: &str| {
        if runs {
            first_secret(words, &KNOWN)
        } else {
            first_secret_in_written(words)
        }
    };
    let (line, form) = look(words)?;
    let held = span(words, (line, form), look);
    let units = |to: usize| words[..to].encode_utf16().count();
    Some(Found {
        field: place.to_owned(),
        line,
        letters: units(held.start)..units(held.end),
        form,
    })
}

/// The first text of `value`, which stands at `place`, that holds a secret.
fn in_place(value: &Value, place: &mut String, runs: bool) -> Option<Found> {
    match value {
        Value::String(words) => found(place, words, runs),
        Value::Array(values) => values.iter().enumerate().find_map(|(number, value)| {
            under(place, &number.to_string(), |place| {
                in_place(value, place, runs)
            })
        }),
        Value::Object(values) => values.iter().find_map(|(key, value)| {
            if key == SIGNATURE {
                return None;
            }
            found(place, key, false).or_else(|| {
                let runs = IDENTIFIERS.contains(&key.as_str());
                under(place, key, |place| in_place(value, place, runs))
            })
        }),
        Value::Null | Value::Bool(_) | Value::Number(_) => None,
    }
}

/// What `then` gives at the place `step` under `place`, which it leaves as it
/// was.
fn under<T>(place: &mut String, step: &str, then: impl FnOnce(&mut String) -> T) -> T {
    let above = place.len();
    place.push('/');
    place.push_str(&step.replace('~', "~0").replace('/', "~1"));
    let given = then(place);
    place.truncate(above);
    given
}

/// The bytes of `words` that hold `found`, what `look` finds in them: the
/// whole words, parted by white space, so that no part of the secret stands
/// outside. weir gives a secret's line and not its end, and none of its forms
/// but a private key goes past the white space behind it, so the first words
/// up to which `look` finds it end with it.
fn span(
    words: &str,
    found: (usize, SecretForm),
    look: impl Fn(&str) -> Option<(usize, SecretForm)>,
) -> Range<usize> {
    let mut parts: Vec<Range<usize>> = Vec::new();
    for part in words.split_whitespace() {
        let from = part.as_ptr() as usize - words.as_ptr() as usize;
        parts.push(from..from + part.len());
    }
    let last = parts.partition_point(|part| look(&words[..part.end]) != Some(found));
    let Some(opened) = parts.get(last).map(|part| part.end) else {
        return 0..words.len();
    };
    let first = parts[..=last].partition_point(|part| {
        look(&words[part.start..opened]).is_some_and(|(_, form)| form == found.1)
    });
    let from = parts[first.saturating_sub(1)].start;
    if found.1 != SecretForm::PrivateKey {
        return from..opened;
    }
    // A private key's block goes on while it takes in what stands behind it.
    let goes_on = |part: &Range<usize>| {
        let more = format!("{} x", &words[from..part.end]);
        !clean(&more, &Known::default()).words.ends_with(" x")
    };
    let rest = &parts[last..];
    let closed = rest.partition_point(goes_on);
    from..rest.get(closed).map_or(words.len(), |part| part.end)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `length` letters of a made-up value, small, capital and digit in turn,
    /// so that no file of the tree holds a secret's form.
    fn made_up(length: usize) -> String {
        let letter = |at: usize| match at % 3 {
            0 => char::from(b'a' + (at % 26) as u8),
            1 => char::from(b'A' + (at % 26) as u8),
            _ => char::from(b'0' + (at % 10) as u8),
        };
        (0..length).map(letter).collect()
    }

    fn token() -> String {
        format!("ghp_{}", made_up(36))
    }

    fn private_key() -> String {
        let line = |word: &str| format!("-----{word} PRIVATE {}-----", "KEY");
        format!("{}\nbm90IGEga2V5\nbm9uZQ==\n{}", line("BEGIN"), line("END"))
    }

    /// The letters that a place names are the whole secret and no more, and no
    /// words of a refusal hold a part of it.
    #[test]
    fn each_form_is_marked_whole() {
        let cases = [
            (token(), SecretForm::Token),
            (format!("Bearer {}", "abc123/".repeat(4)), SecretForm::Token),
            (made_up(40), SecretForm::MixedRun),
            (private_key(), SecretForm::PrivateKey),
        ];
        for (secret, form) in cases {
            for (before, after) in [
                ("", ""),
                ("Für 🛒:\n\n", " and so on.\nThe end."),
                ("a  ", "\n"),
            ] {
                let words = format!("{before}{secret}{after}");
                let found = first_in(&json!({ "notes": words })).unwrap();
                let units: Vec<u16> = words.encode_utf16().collect();
                let held = String::from_utf16(&units[found.letters.clone()]).unwrap();
                let line = 1 + before.matches('\n').count();
                assert_eq!((found.field.as_str(), found.line), ("/notes", line));
                assert_eq!((held, found.form), (secret.clone(), form));
                let said = format!("{} {}", found.words(), found.json());
                assert!(said.starts_with(WORDS), "{said}");
                for part in secret.as_bytes().windows(8) {
                    let part = std::str::from_utf8(part).unwrap();
                    assert!(!said.contains(part), "{form:?}");
                }
            }
        }
    }

    #[test]
    fn the_place_names_no_key_that_holds_one() {
        let at = |value: Value| first_in(&value).map(|found| found.field);
        let nested = at(json!({"a/b": ["", token()]}));
        assert_eq!(nested.as_deref(), Some("/a~1b/1"));
        assert_eq!(at(json!({"a": {token(): 1}})).as_deref(), Some("/a"));
    }

    /// An identifier can be a long run, and never a token; a signature is
    /// neither; and a path, a commit and a branch's name are no secret.
    #[test]
    fn what_is_no_secret() {
        for field in IDENTIFIERS {
            assert_eq!(first_in(&json!({ *field: [made_up(40)] })), None);
            assert!(first_in(&json!({ *field: token() })).is_some());
        }
        assert_eq!(first_in(&json!({ "signature": made_up(80) })), None);
        for words in [
            "Read /home/ada/plans/ first.",
            "Since 4e1f0a29c0de4e1f0a29c0de4e1f0a29c0de4e1f it fails.",
            "On fix/the-page-that-a-member-opens-first-20261119T101000Z",
        ] {
            assert_eq!(first_in(&json!({ "notes": words })), None, "{words}");
        }
    }

    #[test]
    fn a_text_that_does_not_read_is_not_repeated() {
        let why = secret_in_json(&format!("{{\"notes\": {}", token())).unwrap_err();
        assert!(!why.contains(&token()), "{why}");
    }
}

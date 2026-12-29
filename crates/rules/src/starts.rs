//! What a member's yes starts, as `starts` of their signed answer names it:
//! one digest, in the yes to an intent's next elaboration and in each accept
//! of an intent, so that the signature covers the elaboration that starts
//! (every-answer-to-a-decision-is-a-signed-claim). Whoever launches it makes
//! the digest again of what they would launch, and starts nothing where the
//! two differ.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::signed::{canonical, sha256};

/// The elaboration that a yes starts, as the card shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Started {
    pub subject: String,
    /// Each intent that it covers, `<name>@<version>`, in the order of the
    /// elaboration's own event. Nobody sorts them: another order is another
    /// digest.
    pub intents: Vec<String>,
    /// The kind with its source and its version, such as
    /// `boomdrive/research@4`.
    pub kind: String,
    /// The repository, `<owner>/<name>`.
    pub repository: String,
    /// What the card asked and what the member answered, or none where it
    /// asked nothing.
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    pub answered: Option<Answered>,
    /// What the member wrote to the agent with their yes, as they wrote it, or
    /// empty where they wrote nothing: the `notes` of a yes to an elaboration.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

/// The questions of a card and their answers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answered {
    /// The digest of the set of questions.
    pub questions: String,
    /// The answers, in the published form of a question's answers.
    pub answers: Value,
}

/// A member's accept of an intent, `<name>@<version>`, that counts, with the
/// digest that it carries, or none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Accepted {
    pub intent: String,
    pub starts: Option<String>,
}

impl Started {
    /// The text that is hashed: the RFC 8785 JSON of the subject, the intents,
    /// the kind, the repository, the questions and the answers where the card
    /// had questions, and the note where the member wrote one, and no other
    /// key.
    pub fn text(&self) -> String {
        String::from_utf8(canonical(&json!(self))).expect("a JSON text is UTF-8")
    }

    /// What `starts` holds: the SHA-256 of [`Started::text`] in UTF-8, in 64
    /// lowercase hexadecimal digits.
    pub fn digest(&self) -> String {
        sha256(self.text().as_bytes())
    }

    /// The intents that no accept of `accepts` holds with this digest, in the
    /// elaboration's order. One yes to several new intents is one accept of
    /// each, all with the same digest, and the elaboration starts once none
    /// is missing.
    pub fn waits_for(&self, accepts: &[Accepted]) -> Vec<&str> {
        let digest = self.digest();
        let stands = |intent: &&String| {
            accepts.iter().any(|accept| {
                accept.intent == **intent && accept.starts.as_deref() == Some(&*digest)
            })
        };
        let intents = self.intents.iter().filter(|intent| !stands(intent));
        intents.map(String::as_str).collect()
    }
}

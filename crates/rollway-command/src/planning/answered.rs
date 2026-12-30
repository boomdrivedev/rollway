//! What a person answered a question of a planning run, and what became of the
//! answer: a rule that the run's agent proposed in Boom, or why it needs none.
//! The agent's file gives each, code checks it, and the run says it. A new
//! proposal keeps it among its reasons, from which each later run is given it
//! (each-answer-given-to-a-unit-becomes-a-claim-or-a-line-that-says-why-not).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use weir_resident::children::Run;

use crate::boom;

/// What the link of a proposal's reason begins with that keeps an answer.
pub const ANSWERED: &str = "Answered: ";

/// The most characters that each text of an answer has, so that a reason
/// holds all of them.
const LONGEST: usize = 300;

/// A person's answer to one question of the run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Answered {
    pub repository: String,
    pub question: String,
    pub answer: String,
    /// The rule proposed from it, or that says it already, by its version, or none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    /// Why no other work needs it as a rule, where none is proposed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

impl Answered {
    /// The answer and what became of it, in one line.
    pub fn says(&self) -> String {
        let became = match (&self.rule, &self.why) {
            (Some(rule), _) => format!("The rule for it: {rule}."),
            (None, why) => format!("No rule: {}", why.as_deref().unwrap_or_default().trim()),
        };
        let answer = self.answer.trim();
        let stop = if answer.ends_with(['.', '!', '?']) {
            ""
        } else {
            "."
        };
        format!("{} {answer}{stop} {became}", self.question.trim())
    }

    /// The same as the link of a proposal's reason.
    pub fn link(&self) -> String {
        format!("{ANSWERED}{}", self.says())
    }
}

/// Each thing that is wrong with `answered`, of a run of `repositories`: an
/// entry has a question, an answer, and either a rule that Boom holds or why it
/// needs none.
pub fn refusals(
    answered: &[Answered],
    repositories: &[&str],
    run: &dyn Run,
    drive: &str,
) -> Vec<String> {
    let mut refused = Vec::new();
    let mut seen = BTreeSet::new();
    for one in answered {
        let question = one.question.trim();
        let of = format!("`answered` of {question:?}");
        if !repositories.contains(&one.repository.as_str()) {
            refused.push(format!(
                "{of} names {}, in which nothing is due",
                one.repository
            ));
        }
        if !seen.insert((&one.repository, question)) {
            refused.push(format!("{of} is there twice"));
        }
        let texts = [
            ("question", Some(&one.question)),
            ("answer", Some(&one.answer)),
            ("why", one.why.as_ref()),
        ];
        for (field, text) in texts {
            let Some(text) = text.map(|text| text.trim()) else {
                continue;
            };
            let count = text.chars().count();
            if text.is_empty() {
                refused.push(format!("{of} has an empty `{field}`"));
            } else if text.contains('\n') {
                refused.push(format!("{of} has a `{field}` of more than one line"));
            } else if count > LONGEST {
                refused.push(format!(
                    "{of} has a `{field}` of {count} characters, and {LONGEST} are the most"
                ));
            }
        }
        match (&one.rule, &one.why) {
            (Some(_), Some(_)) => refused.push(format!(
                "{of} has a `rule` and a `why`: give the rule that you proposed, or why it needs none"
            )),
            (None, None) => refused.push(format!(
                "{of} ends as nothing: propose a rule in Boom and give it in `rule`, or say in `why` why no other work needs it"
            )),
            (Some(rule), None) => {
                let is_versioned = rule
                    .split_once('@')
                    .is_some_and(|(name, version)| !name.is_empty() && !version.is_empty());
                if !is_versioned {
                    refused.push(format!(
                        "{of} names the rule {rule:?}, which is no `<name>@<version>`"
                    ));
                } else if let Err(why) = boom::whole(run, rule, drive) {
                    refused.push(format!(
                        "{of} names the rule {rule}, which Boom does not give: {why}"
                    ));
                }
            }
            (None, Some(_)) => {}
        }
    }
    refused
}

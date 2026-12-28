//! What the work of the plan is for: the intents that a unit serves, which
//! it reaches through the claims that it names, as Boom holds each claim
//! (everything-done-for-an-intent-names-it-by-version). Rollway keeps an
//! intent's name and version in a proposal's parts and never its words
//! (planning-objects-are-fixed-in-code), so each command that shows an
//! intent's words reads them from Boom, and names the intents that the parts
//! hold where Boom does not answer.

use std::collections::BTreeMap;

use rollway_rules::owners::ClaimIntents;
use rollway_rules::{Proposal, Serves, Standing};
use serde_json::{json, Value};
use weir_resident::children::Run;

use crate::boom::{self, Unsaid};

/// An intent that work serves, by its version, with what Boom says of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Served {
    pub intent: String,
    /// Its words at that version, or none where Boom gave none.
    pub words: Option<String>,
    /// Its state now, in words, or none where Boom gave none.
    pub state: Option<String>,
}

impl Served {
    /// The intent `intent` by its version alone.
    fn named(intent: &str) -> Served {
        Served {
            intent: intent.to_owned(),
            words: None,
            state: None,
        }
    }

    /// Its version and its state, in words.
    pub fn cited(&self) -> String {
        match &self.state {
            Some(state) => format!("{}, {state}", self.intent),
            None => self.intent.clone(),
        }
    }

    pub fn json(&self) -> Value {
        json!({"intent": self.intent, "words": self.words, "state": self.state})
    }
}

/// The intents that a unit serves.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Purpose {
    pub intents: Vec<Served>,
    /// Whether they are those of its part of a proposal, since Boom did not
    /// give those of its claims. One of them can then be another unit's.
    pub of_its_part: bool,
}

impl Purpose {
    /// What the brief of the unit's launch takes: none where Boom did not
    /// give the intents of its claims.
    pub fn for_a_brief(&self) -> Option<Vec<Serves>> {
        let intents = self.intents.iter().map(|each| Serves {
            intent: each.intent.clone(),
            words: each.words.clone(),
        });
        (!self.of_its_part).then(|| intents.collect())
    }
}

/// The intents that Boom gave for each claim that it was asked for, by the
/// claim's version.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Intents {
    of: BTreeMap<String, Vec<Served>>,
    /// Whether Boom does not run or answer, so that it is asked no more and
    /// one that hangs costs one try.
    silent: bool,
}

impl Intents {
    /// Asks Boom for each of `claims`, on Rollway's drive `drive`, that it
    /// was not asked for yet.
    pub fn ask(&mut self, run: &dyn Run, claims: &[String], drive: &str) {
        for claim in claims {
            if self.silent || self.of.contains_key(claim) {
                continue;
            }
            match boom::claim(run, claim, drive) {
                Ok(said) => self.gave(claim, &said),
                Err(Unsaid::Refused(_)) => {}
                Err(Unsaid::NoAnswer(_)) => self.silent = true,
            }
        }
    }

    /// Keeps the intents of `said`, what Boom gave for `claim`.
    pub fn gave(&mut self, claim: &str, said: &boom::Said) {
        if let Some(intents) = &said.intents {
            let served = intents.iter().map(|each| Served {
                intent: each.cited(),
                words: each.subject.clone(),
                state: each.state.as_deref().map(boom::state_words),
            });
            self.of.insert(claim.to_owned(), served.collect());
        }
    }

    /// The intents of each claim that Boom gave them for.
    pub fn of_claims(&self) -> Vec<ClaimIntents> {
        let of = self.of.iter().map(|(claim, served)| ClaimIntents {
            claim: claim.clone(),
            intents: served.iter().map(|each| each.intent.clone()).collect(),
        });
        of.collect()
    }

    /// The intents of the unit `unit` of the plan, which names `claims`: those
    /// of its claims, where Boom gave them for each, else those of its part of
    /// an approved proposal of `standing`.
    pub fn of_unit(&self, standing: &Standing, unit: &str, claims: &[String]) -> Purpose {
        self.purpose_of(claims, || standing.intents_beside(unit))
    }

    /// The intents of the unit `unit` of `proposal`, as its sheet shows them:
    /// those of its claims `claims`, where Boom gave them for each, else those
    /// that the proposal's own parts name for it.
    pub fn of_proposed(&self, proposal: &Proposal, unit: &str, claims: &[String]) -> Purpose {
        self.purpose_of(claims, || proposal.intents_named(unit))
    }

    /// The intents of `claims`, where Boom gave them for each, else those that
    /// `parts` names.
    fn purpose_of<'a>(&self, claims: &[String], parts: impl FnOnce() -> Vec<&'a str>) -> Purpose {
        let given: Option<Vec<&Vec<Served>>> =
            claims.iter().map(|claim| self.of.get(claim)).collect();
        if let Some(given) = given {
            let mut intents: Vec<Served> = Vec::new();
            for each in given.into_iter().flatten() {
                if !intents.iter().any(|held| held.intent == each.intent) {
                    intents.push(each.clone());
                }
            }
            return Purpose {
                intents,
                of_its_part: false,
            };
        }
        let intents = parts().into_iter().map(|intent| {
            let mut known = self.of.values().flatten();
            let known = known.find(|each| each.intent == intent).cloned();
            known.unwrap_or_else(|| Served::named(intent))
        });
        Purpose {
            intents: intents.collect(),
            of_its_part: true,
        }
    }
}

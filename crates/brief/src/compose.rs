//! The composition of a planning run's brief from what is due: each entry
//! checked as its caller gave it, then joined, so that one repository, one
//! reason and one claim due for several reasons is one entry of the brief
//! (rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run).
//!
//! Entries that disagree are refused, never settled by their order: they
//! mean that the caller read two states.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

use crate::read::{
    are_amendments, are_kinds, are_of_one_point, due_intents, is_drive, is_due, repository, unread,
    Brief, Claim, DueIntent, GivenDueIntent, GivenRepository, Repository,
};

/// The most code points that a launch's parameters hold: the `maxLength`
/// of `parameters` in version 7 of flume's `LaunchOffered`.
pub const BOUND: usize = 16_384;

/// What is due, as its text gives it: the brief's form with no place.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Due {
    drive: String,
    kinds: Vec<String>,
    repositories: Vec<GivenRepository>,
    intents: Vec<GivenDueIntent>,
    #[serde(default)]
    refused_amendments: Vec<String>,
}

/// The brief's compact JSON text, its place null, of what is due, whose
/// JSON text is `due`: the brief's form with no place, in which a
/// repository, a reason or a claim may stand several times. Refused in
/// words that name the field at its place in the lists of `due`, or the
/// brief's length where it is past [`BOUND`].
pub fn compose(due: &str) -> Result<String, String> {
    let due = given(due)?;
    is_due(&due.repositories, &due.intents)?;
    is_drive(&due.drive)?;
    are_kinds(&due.kinds)?;
    let repositories = due
        .repositories
        .into_iter()
        .enumerate()
        .map(|(at, given)| repository(at, given))
        .collect::<Result<Vec<_>, _>>()?;
    let intents = due_intents(due.intents)?;
    are_amendments(&due.refused_amendments)?;
    are_of_one_point("what is due", &repositories)?;
    are_one_version_each(&repositories)?;
    are_due_once(&intents)?;
    let brief = Brief {
        drive: due.drive,
        place: None,
        kinds: due.kinds,
        repositories: joined(repositories)?,
        intents,
        refused_amendments: due.refused_amendments,
    };
    let text = serde_json::to_string(&brief)
        .map_err(|error| format!("the brief is not written as JSON: {error}"))?;
    let length = text.chars().count();
    if length > BOUND {
        return Err(format!(
            "the brief holds {length} characters, and a launch's parameters hold at most {BOUND}: ask for less in one launch"
        ));
    }
    Ok(text)
}

/// What is due as `text` gives it. A field of another type, one that is
/// missing, one given twice and one that is not taken are each refused at
/// their place in the lists of `text`, and so is an object given as a list
/// of its values, which serde takes for a struct.
fn given(text: &str) -> Result<Due, String> {
    // A text that is not JSON is refused below, in the words of its error.
    if let Some(place) = serde_json::from_str(text)
        .ok()
        .and_then(|value| misplaced_list(&value, ""))
    {
        let at = if place.is_empty() {
            place
        } else {
            format!(" at {place}")
        };
        return Err(format!(
            "what is due does not read{at}: it gives a list where none is taken"
        ));
    }
    let mut json = serde_json::Deserializer::from_str(text);
    let due = serde_path_to_error::deserialize(&mut json)
        .map_err(|error| unread("what is due", &place(&error), error.inner()))?;
    json.end()
        .map_err(|error| unread("what is due", "", &error))?;
    Ok(due)
}

/// The place of a list in `value`, which stands at `place`, where what is
/// due takes none: the whole text, or an entry of another list. Each list
/// that it takes is a field of an object.
fn misplaced_list(value: &Value, place: &str) -> Option<String> {
    match value {
        Value::Array(_) => Some(place.to_owned()),
        Value::Object(fields) => fields.iter().find_map(|(name, field)| {
            let place = if place.is_empty() {
                name.clone()
            } else {
                format!("{place}.{name}")
            };
            match field {
                Value::Array(entries) => entries
                    .iter()
                    .enumerate()
                    .find_map(|(at, entry)| misplaced_list(entry, &format!("{place}[{at}]"))),
                other => misplaced_list(other, &place),
            }
        }),
        _ => None,
    }
}

/// The place of the field that `error` refuses, as
/// `repositories[1].claims[0].held`, or nothing where the whole text is
/// refused. The path of a field that is missing or given twice stops at
/// the object that holds it, so its name comes from the words of serde.
fn place(error: &serde_path_to_error::Error<serde_json::Error>) -> String {
    let path = error.path();
    let object = if path.iter().len() == 0 {
        String::new()
    } else {
        path.to_string()
    };
    let words = error.inner().to_string();
    let field = ["missing field `", "duplicate field `"]
        .iter()
        .find_map(|start| words.strip_prefix(start)?.split_once('`'))
        .map(|(field, _)| field);
    match field {
        Some(field) if object.is_empty() => field.to_owned(),
        Some(field) => format!("{object}.{field}"),
        None => object,
    }
}

/// The name of `record`, a record of Boom's by its version.
fn name(record: &str) -> &str {
    record.split_once('@').map_or(record, |(name, _)| name)
}

/// That `repositories` give each claim at one version, with one statement
/// and one list of intents, wherever it stands: Boom accepts one version of
/// a claim at a time in a drive.
fn are_one_version_each(repositories: &[Repository]) -> Result<(), String> {
    let mut given: BTreeMap<&str, (String, &Claim)> = BTreeMap::new();
    for (at, repository) in repositories.iter().enumerate() {
        for (nth, claim) in repository.claims.iter().enumerate() {
            let place = format!("repositories[{at}].claims[{nth}]");
            let Some((first, earlier)) = given.get(name(&claim.claim)) else {
                given.insert(name(&claim.claim), (place, claim));
                continue;
            };
            if earlier.claim != claim.claim {
                return Err(format!(
                    "what is due gives one claim at two versions, {} at {first} and {} at {place}",
                    earlier.claim, claim.claim
                ));
            }
            for (differs, what) in [
                (earlier.statement != claim.statement, "statements"),
                (earlier.intents != claim.intents, "lists of intents"),
            ] {
                if differs {
                    return Err(format!(
                        "what is due gives the claim {} two {what}, at {first} and {place}",
                        claim.claim
                    ));
                }
            }
        }
    }
    Ok(())
}

/// That `intents` give each intent once, whatever its version.
fn are_due_once(intents: &[DueIntent]) -> Result<(), String> {
    let mut given: BTreeMap<&str, (usize, &str)> = BTreeMap::new();
    for (at, due) in intents.iter().enumerate() {
        if let Some((first, earlier)) = given.insert(name(&due.intent), (at, &due.intent)) {
            return Err(format!(
                "what is due gives one intent twice, {earlier} at intents[{first}] and {} at intents[{at}]",
                due.intent
            ));
        }
    }
    Ok(())
}

/// `repositories`, each one once, at its first place, with the reasons and
/// the claims of each of its entries, and with the `boom_point` that one of
/// them gives: what holds every due rule still does beside another entry.
/// Refused where two entries of one repository give two owners.
fn joined(repositories: Vec<Repository>) -> Result<Vec<Repository>, String> {
    let mut joined: Vec<(usize, Repository)> = Vec::new();
    for (at, given) in repositories.into_iter().enumerate() {
        let named = joined
            .iter()
            .position(|(_, held)| held.repository == given.repository);
        let into = match named {
            Some(named) => {
                let (first, held) = &joined[named];
                if held.owner != given.owner {
                    return Err(format!(
                        "what is due gives the repository {} two owners, {} at repositories[{first}] and {} at repositories[{at}]",
                        given.repository,
                        owner(held),
                        owner(&given)
                    ));
                }
                named
            }
            None => {
                joined.push((
                    at,
                    Repository {
                        repository: given.repository,
                        owner: given.owner,
                        reasons: Vec::new(),
                        claims: Vec::new(),
                        boom_point: None,
                    },
                ));
                joined.len() - 1
            }
        };
        let held = &mut joined[into].1;
        held.boom_point = held.boom_point.or(given.boom_point);
        for reason in given.reasons {
            if !held.reasons.contains(&reason) {
                held.reasons.push(reason);
            }
        }
        for claim in given.claims {
            match held.claims.iter_mut().find(|one| one.claim == claim.claim) {
                Some(one) => one.held |= claim.held,
                None => held.claims.push(claim),
            }
        }
    }
    Ok(joined.into_iter().map(|(_, one)| one).collect())
}

/// The owner of `repository` in words: the member's id, or none.
fn owner(repository: &Repository) -> &str {
    repository.owner.as_deref().unwrap_or("none")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// One ask of one claim whose words are `statement`, as what is due.
    fn due(statement: &str) -> String {
        json!({
            "drive": "local",
            "kinds": ["change", "chore"],
            "repositories": [{
                "repository": "boomdrivedev/trial-repo",
                "owner": null,
                "reasons": [{"why": "asked", "link": null}],
                "claims": [{
                    "claim": "the-greeting-names-its-reader@3a91c0d2e8f4",
                    "statement": statement,
                    "held": false,
                    "intents": [],
                }],
            }],
            "intents": [],
        })
        .to_string()
    }

    /// A brief of 16,384 code points, whose statement is letters of two and
    /// of four bytes, is taken, and of 16,385 is refused with both numbers:
    /// the bound counts code points, never bytes.
    #[test]
    fn a_brief_at_the_bound_and_one_past_it() {
        let around = compose(&due("")).unwrap().chars().count();
        let statement: String = "é𝒷".chars().cycle().take(BOUND - around).collect();
        let text = compose(&due(&statement)).unwrap();
        assert_eq!(text.chars().count(), 16_384);
        assert!(text.len() > 16_384);

        let words = compose(&due(&(statement + "é"))).unwrap_err();
        assert!(words.contains("16385"), "{words}");
        assert!(words.contains("16384"), "{words}");
    }
}

//! The WebAssembly module's exports, for a JavaScript host through
//! wasm-bindgen: the composition of a planning run's brief and its
//! reading, and which accepted rules wait for a plan, the code that the
//! machine runs, in JSON text
//! (rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run).

use wasm_bindgen::prelude::*;

/// Composes the brief of what is due, whose JSON text is `due`, the brief's
/// form with no `place`, and gives the brief's JSON text, which the host
/// gives as a launch's parameters as it is. Throws an `Error` whose words
/// name the field that is refused, or the brief's length and the bound.
#[wasm_bindgen]
pub fn compose(due: &str) -> Result<String, JsError> {
    crate::compose(due).map_err(|words| JsError::new(&words))
}

/// Reads the brief whose JSON text is `brief`, a launch's parameters, as a
/// planning run reads it, and gives the JSON text of the brief. Throws an
/// `Error` whose words name the field that does not read.
#[wasm_bindgen]
pub fn read(brief: &str) -> Result<String, JsError> {
    let brief = crate::read(brief).map_err(|words| JsError::new(&words))?;
    Ok(serde_json::to_string(&brief)?)
}

/// Says which accepted rules of a drive wait for a plan now, from the JSON
/// text `given` of what the host read: `{ "rules": [{ "rule", "binds" }],
/// "repositories", "units": [{ "repository", "rules" }], "runs": [{
/// "repository", "rules", "came_to" }] }`. A rule is `<name>@<version>`, and
/// `binds` is `"whole-system"` or `{ "repositories": [<owner/name>] }`.
/// `units` are those of the plan and of each waiting proposal, and `runs`
/// each planning run of the drive in the order in which they started,
/// whoever started them, with `came_to` as `goes-on`, `wrote-plan`,
/// `found-nothing`, `failed` or `dropped`.
///
/// A rule can give `accepted_in`, the number of the entry of Boom's store
/// that accepted it, `intents`, the state of each intent that it came from as
/// `proposed`, `in-progress`, `done` or `canceled`, and `held_in`, the
/// repositories in which it held before. It can give `judged` as
/// `[{ "repository", "is" }]`, with `is` as `does-not-hold`, `holds` or
/// `not-judged`: a rule that gives no `intents` and was not judged in a
/// repository starts nothing there. A host that gives `judged` gives each
/// rule's `intents` too. A repository that `judged` does not name is read as
/// one in which the rule does not hold. An entry of `units` can give the
/// `state` of its one unit, as `queued`, `started`, `came-back`, `merged`,
/// `dropped`, or `sent-back` for one that a proposal adds or changes in a part
/// whose send back stands. `proposal_waits_in` can give each repository of
/// which a proposal waits, and `planned` gives `{ "repository", "boom_point" }` of each
/// `v3.RepositoriesPlanned`. `elaborations` can give `{ "rules": [{ "rule",
/// "is" }] }` of each elaboration that a rule came from: every rule that it
/// proposed, with `is` as `proposed` for one that still waits for its answer,
/// `accepted`, `rejected`, `withdrawn` or `superseded`. A host that gives none
/// of them has no rule `later`.
///
/// A drive's broker gives `older_than_broker` as `true` for each rule whose yes
/// is older than itself, and for each `sent-back` entry of `units` whose send
/// back is. Such a rule starts nothing by itself, whatever its intents, and is
/// `later` until `a-member-asks`. So is a rule that only such send backs name.
/// A host that does not give it is read as one that says `false`.
///
/// It gives the JSON text of `{ "goes_on", "start": [{ "rule", "repository"
/// }], "rules": [{ "rule", "repository", "is" }] }`: `start` is what a
/// planning run is started for now, empty while one goes on, and `is` is
/// `waits`, `planning`, `planned`, `no-work`, `failed`, after which only a
/// member starts the next, or `later`, with `until` beside it as
/// `an-intent-is-in-progress`, `a-started-unit-has-ended`,
/// `a-waiting-proposal-has-ended` or `a-member-asks`, or as
/// `{ "the-rest-of-its-elaboration-is-answered": [<rule>] }`, with each rule of
/// the same elaboration that still waits for its answer. A send back starts its
/// run also while its rules are `later`, unless it is older than the broker.
/// The host gives a brief the `boom_point` of a repository only where no rule
/// is `later` there. Throws an `Error` whose words say why where the text
/// cannot be read.
#[wasm_bindgen]
pub fn waiting(given: &str) -> Result<String, JsError> {
    crate::waiting::waiting_json(given).map_err(|words| JsError::new(&words))
}

//! The WebAssembly module's exports, for a JavaScript host through
//! wasm-bindgen: the composition of a planning run's brief and its
//! reading, and which accepted rules wait for a plan, the code that the
//! machine runs, in JSON text
//! (rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run).

use wasm_bindgen::prelude::*;

/// Composes the brief of what is due, whose JSON text is `due`, the brief's
/// form with no `place`, and gives the brief's JSON text, which the host
/// gives as a launch's parameters as it is. `refused_amendments` can give the
/// id of each amendment that was refused for `follows`,
/// `claims` or `made_by`, so that the run answers for its unit again. Throws
/// an `Error` whose words name the field that is refused, or the brief's length
/// and the bound.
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
/// `units` are those of the plan and of each waiting proposal. A started unit
/// gives in `rules` the versions that its present attempt rests on: the
/// `claims` that the `rests_on` of the rules' module gives from its claims in
/// the plan, its amendments and those of them that were refused. `runs` are
/// each planning run of the drive in the order in which they started,
/// whoever started them, with `came_to` as `goes-on`, `wrote-plan`,
/// `found-nothing`, `failed` or `dropped`.
///
/// A rule can give `accepted_in`, the number of the entry of Boom's store
/// that accepted it, `supersedes`, the name of each claim that it took the
/// place of, `intents`, the state of each intent that it came from as
/// `proposed`, `in-progress`, `done` or `canceled`, and `held_in`, the
/// repositories in which it held before. It can give `judged` as
/// `[{ "repository", "is" }]`, with `is` as `does-not-hold`, `holds` or
/// `not-judged`: a rule that gives no `intents` and was not judged in a
/// repository starts nothing there. A host that gives `judged` gives each
/// rule's `intents` too. A repository that `judged` does not name is read as
/// one in which the rule does not hold. An entry of `units` can give the
/// `state` of its one unit, as `queued`, `waits-for-planning` for a
/// queued one that the rules' `due` holds back until planning has answered for it,
/// `started`, `came-back`, `merged`,
/// `dropped`, or `sent-back` for one that a proposal adds or changes in a part
/// whose send back stands. `proposal_waits_in` can give each repository of
/// which a proposal waits, and `planned` gives `{ "repository", "boom_point" }` of each
/// `v1.RepositoriesPlanned`. A host that gives none of them
/// has no rule `later`.
///
/// A unit `waits-for-planning` after a try that had an amendment, by the `amended`
/// of `due`, or while it names a version of a rule that another took the place of,
/// by its `newest`, tried before or not. In `rules` it gives the versions that the
/// plan names.
///
/// Three fields hold a rule back while more answers can come. `asked_at` is the
/// present time by the host's clock, in RFC 3339. `unanswered` gives
/// `{ "rule", "binds" }` of each version that waits for a member's answer now,
/// and none that was sent back, withdrawn or replaced. `answered` gives
/// `{ "rule", "binds", "at" }` of each accept, send back and drop of the last
/// minute at least, the rule's own accept among them, with the `at` of the
/// signed answer in RFC 3339. One ahead of `asked_at` counts as `asked_at`, so a
/// host that keeps when an answer reached it gives the earlier of the two.
/// `elaborations` can give `{ "rules": [{ "rule" }] }` of each elaboration that
/// a rule came from, with every rule that it proposed: those are related
/// whatever they cover. A host that does not give `asked_at` has no rule held
/// back.
///
/// A drive's broker gives `older_than_broker` as `true` for each rule whose yes
/// is older than itself, and for each `sent-back` entry of `units` whose send
/// back is. Such a rule starts nothing by itself, whatever its intents, and is
/// `later` until `a-member-asks`. So is a rule that only such send backs name.
/// A host that does not give it is read as one that says `false`.
///
/// A rule `waits` while a started unit rests on another version of it, or on a
/// claim of `supersedes`, whatever unit names the rule and whatever proposal
/// waits. So it does while a unit that `waits-for-planning` does, unless a
/// proposal waits there. Once two runs took it, it is `later` until
/// `a-member-asks`. An entry of `units` can give `since`, when its started unit
/// started or its unit that `waits-for-planning` was tried again, and none for one
/// that was never tried, and an entry of
/// `runs` can give `began_at`, both in RFC 3339: of those runs, only the ones that
/// began since the newest such unit did are then counted. While a unit that
/// `came-back` rests on another version, and no such unit does, the rule is
/// `later` until `a-started-unit-has-ended`, whatever took it.
///
/// It gives the JSON text of `{ "goes_on", "start": [{ "rule", "repository"
/// }], "starts_at", "rules": [{ "rule", "repository", "is", "held" }] }`:
/// `start` is what a planning run is started for now, empty while one goes on or
/// while every rule that `waits` is held back. `starts_at` is there only in that
/// last case: the time, in RFC 3339 in UTC, at which the host asks again where
/// nothing came before it. `held` is there only then too, on each rule that
/// `waits`: `{ "by": [<rule>], "ends_at" }`, the related rules that wait for
/// their answer and the end of the rule's own minute. `is` is
/// `waits`, `planning`, `planned`, `no-work`, `failed`, after which only a
/// member starts the next, or `later`, with `until` beside it as
/// `an-intent-is-in-progress`, `a-started-unit-has-ended`,
/// `a-waiting-proposal-has-ended` or `a-member-asks`. A send back starts its
/// run also while its rules are `later`, unless it is older than the broker.
/// That run and one that a member asks for start at once, and take each rule that
/// `waits`, also one that is `held`.
/// The host gives a brief the `boom_point` of a repository only where no rule
/// is `later` there. Throws an `Error` whose words say why where the text
/// cannot be read.
#[wasm_bindgen]
pub fn waiting(given: &str) -> Result<String, JsError> {
    crate::waiting::waiting_json(given).map_err(|words| JsError::new(&words))
}

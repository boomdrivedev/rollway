//! The WebAssembly module's exports, for a JavaScript host through
//! wasm-bindgen: the judge's JSON form, which gives the verdict, and the
//! JSON form of the two readings beside it, which give each proposal with
//! its repositories and its state as its changes leave the plan, and where
//! each of its parts stands, the code that the machine runs, in JSON text
//! (rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun).

use wasm_bindgen::prelude::*;

use crate::secret;
use crate::Unmade;

/// Judges the act whose JSON text is `act`, an event as the log holds it,
/// against the standing whose JSON text is `standing`, the plan and its
/// proposals, and gives the verdict's JSON text. Beside its `taken`, a removal
/// that left nothing of other bolts has `closed_bolts`, a list of `{ "bolt",
/// "repository", "name" }`, each bolt that closed with it, for a page to name,
/// and any other verdict has none. It knows no drive, so it takes
/// the start of an elaboration by the accept of an intent as that of the
/// intent's first. It reads no signature, so a
/// page asks it what an act would do, and `judge_event` judges the events of
/// a store. It keeps no event's number, so whoever folds a store's events
/// calls `judge_at`: over a standing that `judge` left, no answer to an
/// elaboration names what the store holds. Throws an `Error` whose
/// words say why where a text cannot be read.
#[wasm_bindgen]
pub fn judge(standing: &str, act: &str) -> Result<String, JsError> {
    crate::judge_json(standing, act).map_err(|words| JsError::new(&words))
}

/// Judges the act whose JSON text is `act`, the event numbered `number` in its
/// store's order, as `judge` does, and gives the same verdict's JSON text.
/// Whoever folds a store's events calls it for each. The standing that it
/// leaves holds the number where a later act is held to it: in `last_event` of
/// the elaboration that the event is about, in `waits_set` of the unit whose
/// waits it sets, and in `must_read` of a proposal; and in `entered_event` of
/// each bolt and unit that it puts in the plan, by which `due` orders them. It
/// reads no signature, and `judge_event` keeps the number too. Throws an `Error` whose words say why
/// where a text cannot be read, and where `number` is no whole number from 1 to
/// 9007199254740991.
#[wasm_bindgen]
pub fn judge_at(standing: &str, act: &str, number: f64) -> Result<String, JsError> {
    crate::judge_at_json(standing, act, number).map_err(|words| JsError::new(&words))
}

/// Judges the event of a store whose JSON text is `event`, with its
/// signature, against the standing that the events before it leave: a yes, a
/// unit added and each other act of a member is taken only where the
/// signature verifies with a key that the drive's ledger holds for a member,
/// over what the store holds. `place` is the JSON text of `{ "drive",
/// "number", "head", "last_acts" }`: the event's number, the head of the
/// store's tree at the number that its `read_up_to` names, or null where the
/// store holds no such event before it, and each member's last act by their
/// id. `ledger` is the JSON text of `{ "keys": [{ "member", "key",
/// "registered", "revoked" }], "heads": [{ "entry", "size" }], "incomplete"
/// }`: each key that the ledger ever held for a member, a revoked one too,
/// the heads of this store that it holds, and null, or why there can be more
/// keys than these.
///
/// The caller proves what it gives, and the answer is no better than that:
///
/// - `head` comes from the caller's own tree over the store's log, and never
///   from the event, which the check compares with it.
/// - `heads` are only those that the store's own object wrote, each of which
///   the caller held to its own tree at that size. One that a host names
///   itself in is left out.
/// - `keys` hold every key up to a head of the ledger that the caller
///   checked. Where they do not, as past an entry that the caller cannot
///   read, `incomplete` says why, and `heads` are those before that entry. A
///   key then counts only for the acts that the largest of them holds, and
///   nothing judges a later act by it, nor one by a key that is not listed.
///
/// It gives the JSON text of `{
/// "verdict", "key", "member", "last_act" }`, whose `last_act`, where it is
/// not null, the caller keeps as the member's last act. The cloud calls it
/// for each event that it folds and for each that it is asked to store
/// (a-carried-act-counts-only-by-its-makers-own-signature).
///
/// An act that nothing can judge is refused under `act-not-judged`, and is
/// neither a yes nor none: a caller that meets one takes no act that turns on
/// it until its ledger is complete, and never reads it as `act-not-counted`,
/// an act that is wrong.
///
/// An event that does not read, or that is no act, is refused under
/// `unreadable`: the caller passes it over and goes on. Throws an `Error`
/// whose words say why only where `standing`, `place` or `ledger`, the
/// caller's own texts, cannot be read.
#[wasm_bindgen]
pub fn judge_event(
    standing: &str,
    event: &str,
    place: &str,
    ledger: &str,
) -> Result<String, JsError> {
    crate::judge_event_json(standing, event, place, ledger).map_err(|words| JsError::new(&words))
}

/// Judges the amendments of one attempt of a unit, and gives the JSON text of
/// a list with one answer for each, in the store's order: `{ "amendment_id",
/// "answer", "reason", "words" }`, whose `answer` is `hand_over`, `wait` or
/// `refuse`. `reason` is null, or why it is refused, by the word of the
/// published answer: `landed`, `ended`, `follows`, `claims` or `made_by`.
/// `words` say what it waits for or why it is refused, and are null for one
/// that is handed over. An amendment whose id the attempt took gets no answer.
///
/// `given` is the JSON text of `{ "attempt": { "stands", "claims", "taken" },
/// "amendments": [{ "host", "amendment" }], "planning_runs": [{ "place",
/// "host" }], "versions": [{ "claim", "status", "base", "supersedes" }],
/// "accepts" }`. `stands` is `no_place`, `open`, `landed` or `ended`, `taken`
/// each amendment that the place holds, whole, and `accepts` the entries of
/// Boom's log that accept a claim, each `{ "counted", "signed", "signature"
/// }`. `ledger` is that of the drive, as [`judge_event`] takes it.
///
/// An amendment proves nothing of itself, so the answer is as good as what the
/// caller proves of the rest:
///
/// - each record comes from the drive's own stores, and none from an
///   amendment;
/// - `planning_runs` are those that the caller itself gave to a host, each
///   with that host;
/// - `versions` are as Boom's own judge gives them, on to each version that
///   they replaced, where `supersedes` is a list of each version of another claim
///   that the version took the place of, empty where there is none;
/// - an amendment that was answered before is left out, whether the caller
///   answered it or the drive did before it joined an account.
///
/// The caller hands over in the order of the answers, and stops at the first
/// that its host does not keep, since the answers after it count on it. Where
/// the host answers `not_kept`, which is final for that id, the caller asks
/// again for the rest, without that amendment and with those that were kept in
/// `taken`.
///
/// Throws an `Error` whose words name the text that cannot be read
/// (a-changed-claim-reaches-work-in-flight-as-an-amendment).
#[wasm_bindgen]
pub fn amendments(given: &str, ledger: &str) -> Result<String, JsError> {
    crate::amendments_json(given, ledger).map_err(|words| JsError::new(&words))
}

/// Says what one attempt of a unit rests on, from the JSON text `given` of
/// `{ "claims", "amendments", "refused" }`: the unit's claims in the plan, each
/// `<name>@<version>`; each amendment of the attempt, whole, in the store's
/// order; and the ids of those that were refused. It gives the JSON text of
/// `{ "claims", "last" }`: the versions that the attempt rests on, and the id
/// of the last amendment that counts, or null. The next amendment of the
/// attempt follows that one.
///
/// The caller gives in `refused` each amendment that was refused for
/// `follows`, `claims` or `made_by`, by [`amendments`] or by an earlier answer
/// of the drive. One that waits is not refused, and counts, since planning has
/// answered for the unit. One that a host answered `not_kept` is no refusal
/// either: its text has a fault, which planning does not answer again by
/// itself. An attempt is one launch, so an amendment of another launch of the
/// unit is left out.
///
/// A host gives these versions as the rules of a started unit to the
/// `waiting` of the brief's module, and the refused ids of the drive as the
/// `refused_amendments` of what is due.
///
/// Throws an `Error` whose words name the text that cannot be read
/// (a-changed-claim-reaches-work-in-flight-as-an-amendment;
/// a-rule-two-tools-apply-has-one-owner).
#[wasm_bindgen]
pub fn rests_on(given: &str) -> Result<String, JsError> {
    crate::rests_on_json(given).map_err(|words| JsError::new(&words))
}

/// Reads each proposal of the standing whose JSON text is `standing` at
/// its last change, as its changes leave the plan, and gives the JSON text
/// of a list of one entry for each, `{ "proposal", "repositories",
/// "state", "changes", "bolts", "units", "bolt_changes", "unit_changes",
/// "no_work", "milestones", "left_out" }`: the repositories that it covers and where it stands, `waiting`,
/// `approved`, `sent-back` or `dropped`, as the rules left them, and what it
/// changes of the plan, before its answer and after, which whoever shows it
/// only draws (a-bolt-plans-change-is-computed-by-code):
///
/// - each of `unit_changes`, one for each of `units`, is `{ "id", "is",
///   "was", "from", "why" }`: `new`, `changed` or `dropped`; the whole unit as
///   the plan held it before; `{ "bolt", "name" }` of where it came from, if
///   it moved; and `{ "claim", "by" }`, the rule for which it was dropped and
///   the one that replaced that;
/// - each of `bolt_changes`, one for each bolt that the proposal touches, is
///   `{ "bolt", "repository", "name", "goal", "is", "was", "more_points",
///   "stays", "moves" }`: `new`, `changed` or `named`; its `{ "name", "goal" }`
///   before; the points that the proposal adds to it, never 0; `{ "id",
///   "name", "words", "points" }` of each unit in work that stays as it is,
///   null where that is not known; and `{ "bolt", "name", "units" }` of each
///   bolt that units of it move to, with their ids. A moved unit stands, with
///   its points, in the bolt that it moves to alone.
///
/// Each of these is null where there is none. `no_work` holds each reason that
/// a claim needs no work, `milestones` what the proposal offers the drive's
/// milestones, and `left_out` each place that its yes leaves out, as the
/// milestone was reached or dropped since. `replaced`, which a host can
/// leave out, is the JSON text of what Boom says of replaced rules, a list of
/// `{ "claim", "by" }`, each `<name>@<version>`. Without it `why` knows only
/// the newer versions that the proposal itself names. A materializer calls it once for each event that it folds
/// (rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order).
/// Throws an `Error` whose words say why where a text cannot be read.
#[wasm_bindgen]
pub fn proposed(standing: &str, replaced: Option<String>) -> Result<String, JsError> {
    crate::proposed_json(standing, replaced.as_deref()).map_err(|words| JsError::new(&words))
}

/// Reads where each part of each proposal of the standing whose JSON text
/// is `standing` stands at the proposal's last change, and gives the JSON
/// text of a list of one entry for each proposal, `{ "proposal",
/// "changes", "parts" }`. A materializer calls it once for each event that
/// it folds
/// (rollways-tables-take-each-event-as-its-rules-judge-it-in-the-stores-order).
/// Throws an `Error` whose words say why where the text cannot be read.
#[wasm_bindgen]
pub fn part_standings(standing: &str) -> Result<String, JsError> {
    crate::part_standings_json(standing).map_err(|words| JsError::new(&words))
}

/// Reads the milestones of the standing whose JSON text is `standing` that are
/// not dropped, in the drive's order. `met` is the JSON text of a list of the
/// ids of the targets whose claim's work runs on their channel or their
/// installation, as the host found: the rules hold no reading of where work
/// runs. It gives the JSON text of a list, each `{ "milestone", "name",
/// "says", "state", "left", "targets" }`: `state` is `open` or `reached`,
/// `left` how many targets are not met, and each target `{ "target", "met" }`.
/// An open one with none left is to be written as reached
/// (a-milestone-lists-claims-and-where-each-must-run-and-is-reached-once).
/// Throws an `Error` whose words say why where a text cannot be read.
#[wasm_bindgen]
pub fn milestones(standing: &str, met: &str) -> Result<String, JsError> {
    crate::milestones_json(standing, met).map_err(|words| JsError::new(&words))
}

/// Reads what agents' changes brought into each proposal of the standing whose
/// JSON text is `standing` since it was made, for whoever shows the proposal
/// (a-repository-is-in-at-most-one-waiting-proposal). The standing does not
/// hold who made a change, so `signed` gives it: the JSON text of a list of
/// `{ "proposal", "signed" }`, the numbers of the proposal's changes that
/// carry a member's signature, from the events that the caller folds.
///
/// It gives the JSON text of a list of one entry for each proposal, in the
/// standing's order, `{ "proposal", "changes", "marks", "taken_out",
/// "emptied_bolts" }`: `marks` is an object of `added` or `changed` by the
/// unit's id, `taken_out` holds each unit taken out, whole, as it was before
/// it went, and `emptied_bolts` the id of each new bolt that they left empty.
/// The three are empty for a proposal that has its answer.
///
/// A materializer calls it once for each event that it folds and writes what
/// it gives as rows, and no page calls it as it reads
/// (a-stores-materializers-write-what-a-view-reads). Throws an `Error` whose
/// words say why where a text cannot be read, or where a waiting proposal has
/// changes and `signed` does not name it, with the proposal's id.
#[wasm_bindgen]
pub fn since_made(standing: &str, signed: &str) -> Result<String, JsError> {
    crate::since_made_json(standing, signed).map_err(|words| JsError::new(&words))
}

/// Reads whom each proposal of the standing whose JSON text is `standing`
/// counts for at its last change: the member whose key signed the yes that
/// put its intent in progress
/// (work-takes-the-owner-of-the-intent-it-comes-from).
///
/// - `log` is the JSON text of a list of the entries of Boom's log, in its
///   order, each `{ "counted", "signed", "signature" }`. A host can leave out
///   each entry whose act is on no intent;
/// - `claims` is that of a list of `{ "claim", "intents" }`, the intents that
///   each claim names in Boom, each `<name>@<version>`, which is read for a
///   part that names no intent;
/// - `ledger` is that of the drive's ledger, as `judge_event` takes it.
///
/// It gives the JSON text of a list of one entry for each proposal,
/// `{ "proposal", "changes", "owner", "parts" }`, each part `{ "part",
/// "owner", "intents" }`: `part` names the part as an answer does, and each of
/// `intents` is `{ "intent", "owner" }`. An `owner` that is null counts for
/// each member, and none says who can answer
/// (an-item-has-one-owner-or-none). Throws an `Error` whose words say why
/// where a text cannot be read.
#[wasm_bindgen]
pub fn owners(standing: &str, log: &str, claims: &str, ledger: &str) -> Result<String, JsError> {
    crate::owners_json(standing, log, claims, ledger).map_err(|words| JsError::new(&words))
}

/// Gives what is due of the plan of the standing whose JSON text is
/// `standing`, where `places` is the JSON text of a list of what is known of
/// its bolts' places, each `{ "bolt", "stage", "head_commit" }`: `stage` is
/// `branch-created`, `merge-requested`, `merge-failed`, `merged` or
/// `dropped`, and a bolt with no place is in no entry: one that a member tries
/// again has none until its next launch makes one. Of a bolt that came back,
/// `came_back` in the standing, nothing is due. It gives the JSON text
/// of a list, each `{ "start_bolt": <id> }`, `{ "start_unit": <id> }`,
/// `{ "request_merge": <id> }` or
/// `{ "cancel_merge": <id> }`, in the order in which each is done
/// (a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended).
///
/// `amended` is the JSON text of a list of the amendments that ended tries had,
/// each `{ "launch", "amendment" }` with the event's whole `amendment`, whether or
/// not a place took it. A unit that is tried again after such a try is not due
/// until planning has answered for it: until its plan names no version that the
/// amendment replaced. The caller leaves out each that it refused for `follows`,
/// `claims` or `made_by`, and gives each other for as long as the unit is in work.
/// It gives the unit to `waiting` as `waits-for-planning` meanwhile. The same list
/// as `amended` in a standing has `judge` and `judge_event` refuse the unit's start
/// under `unit-waits-for-planning`, and stands here where this one is left out.
/// With neither, the unit starts on words that its branch can be past.
///
/// `newest`, which a host can leave out, is the JSON text of a list of which
/// version is in force in the place of each that a queued unit names, each
/// `{ "claim", "in_force" }`: `claim` is `<name>@<version>` as the unit names it,
/// and `in_force` the accepted version of the same rule, or of one that superseded
/// it, or null where none is. A unit is not due, tried before or not, while it
/// names a version that another took the place of, and is once its plan names the
/// version in force. A null alone holds nothing back. With `"deprecated": true`
/// beside it, a person took the rule out of force with nothing in its place, and
/// the unit is not due: only its drop takes it further. Nor is a unit due that names a
/// version of which the list says nothing, so an empty list holds back each unit
/// with a rule. With no list a unit starts on replaced words.
///
/// The same list as `newest` in a standing has `judge` and `judge_event` refuse the
/// start, under `unit-waits-for-planning`, or under `rule-not-known` for a version
/// that it lacks, and stands here where this one is left out. A host that folds a
/// store's log leaves it out of the standing there: a start that was written stays
/// taken, whatever version came into force since. The host gives a unit that is held
/// back for a replaced version to `waiting` as `waits-for-planning`, with no `since`
/// for one that was never tried.
///
/// Throws an `Error` whose words name the text that cannot be read
/// (a-changed-claim-reaches-work-in-flight-as-an-amendment).
#[wasm_bindgen]
pub fn due(
    standing: &str,
    places: &str,
    amended: Option<String>,
    newest: Option<String>,
) -> Result<String, JsError> {
    crate::due_json(standing, places, amended.as_deref(), newest.as_deref())
        .map_err(|words| JsError::new(&words))
}

/// Gives the brief of the launch on `drive`, by its id, of the unit whose id
/// is `unit`, of the plan of the standing whose JSON text is `standing`: the
/// Markdown that the launch carries, with the unit's words, what people wrote
/// on its plan where `judge_event` left the standing, its claims, its bolt's
/// name and the path to the rest
/// (a-units-launch-carries-only-its-unit). `serves`, which a host can leave
/// out, is the JSON text of the intents of the unit's claims as Boom holds
/// them, a list of `{ "intent", "words" }`. Without it the brief names the
/// intents of the unit's part of its proposal, by their versions. Throws an
/// `Error` whose words say why where the standing or the intents cannot be
/// read, or the standing holds no such unit.
#[wasm_bindgen]
pub fn unit_brief(
    standing: &str,
    unit: &str,
    drive: &str,
    serves: Option<String>,
) -> Result<String, JsError> {
    crate::unit_brief_json(standing, unit, drive, serves.as_deref())
        .map_err(|words| JsError::new(&words))
}

/// Makes the signed act `act`, such as `ProposalPartAnswered`, over
/// the standing whose JSON text is `standing`, from the JSON text `own` of
/// its own fields and the JSON text `maker` of `{ "drive", "read_up_to",
/// "signers_last_act" }`. It gives the JSON text of `{ "args", "signed" }`:
/// the event's arguments with a null `signature`, and the text whose UTF-8
/// bytes the member's key signs. Throws an `Error` whose words say why where
/// there is none. Where a text of `own` holds what looks like a key or a
/// password, that `Error` alone has `secret`, the place and no part of the
/// value: `field`, the JSON Pointer in `own`, `line`, counted from 1, `from`
/// and `to`, between which the field's text holds it as `slice` counts, and
/// `form`, the form's name. Its message is then what a page shows a person.
#[wasm_bindgen]
pub fn made_act(standing: &str, act: &str, own: &str, maker: &str) -> Result<String, JsValue> {
    crate::made_act_json(standing, act, own, maker).map_err(|unmade| match unmade {
        Unmade::Words(words) => JsError::new(&words).into(),
        Unmade::Secret(found) => {
            let error = JsValue::from(JsError::new(secret::WORDS));
            if let Ok(place) = js_sys::JSON::parse(&found.json().to_string()) {
                // An `Error` just made takes a property.
                let _ = js_sys::Reflect::set(&error, &JsValue::from_str("secret"), &place);
            }
            error
        }
    })
}

/// Looks for what looks like a key or a password in `text`, the JSON text of
/// whatever somebody is about to send: the words of a field, an event, or
/// what `starts` takes. It gives the JSON text of its place, as the `secret`
/// of `made_act`'s `Error` is, or undefined where there is none. The cloud
/// asks it of an event that it is asked to store and does not hold yet, and
/// never of one that it folds: `judge_event` looks for none, so what a store
/// holds already stays. Throws an `Error` whose words say why where the text
/// cannot be read.
#[wasm_bindgen]
pub fn secret_in(text: &str) -> Result<Option<String>, JsError> {
    secret::secret_in_json(text).map_err(|words| JsError::new(&words))
}

/// Checks the signed act whose JSON text is `act`, an event as the log holds
/// it, against the standing that the events before it leave and the JSON
/// text `log` of `{ "drive", "before", "head", "signers_last_act" }`. It
/// gives the JSON text of `{ "signed", "hash" }`: the text whose UTF-8 bytes
/// the signature is over, which the caller checks, and the hash by which the
/// member's next act names it. Throws an `Error` whose words say what does
/// not hold.
#[wasm_bindgen]
pub fn check_act(standing: &str, act: &str, log: &str) -> Result<String, JsError> {
    crate::check_act_json(standing, act, log).map_err(|words| JsError::new(&words))
}

/// Gives the id of the first elaboration on `drive` of the intent `intent`,
/// by its name, with its version or without, so that one proposed twice is one.
#[wasm_bindgen]
pub fn first_elaboration(drive: &str, intent: &str) -> String {
    crate::elaborations::first_elaboration(drive, intent)
}

/// Gives the id of the launch of the elaboration `elaboration` of `drive` that
/// rests on `cause`, the JSON text of the `cause` of its `v1.ElaborationStarted`,
/// so that one act gives one launch on every computer. Throws an `Error` whose
/// words say why where the text cannot be read.
#[wasm_bindgen]
pub fn elaboration_launch(drive: &str, elaboration: &str, cause: &str) -> Result<String, JsError> {
    crate::elaboration_launch_json(drive, elaboration, cause).map_err(|words| JsError::new(&words))
}

/// Gives what the yes to an elaboration starts, as `starts` of the signed
/// answer names it, and what the start still waits for. `started` is the JSON
/// text of `{ "subject", "intents", "kind", "repository" }`, with `questions`
/// and `answers` where the card had questions, and `accepts` that of a list of
/// the accepts of intents that count, each `{ "intent", "starts" }`, `starts`
/// null where one carries none. It gives the JSON text of `{ "text",
/// "digest", "waits_for" }`: the text that is hashed, its digest, and each
/// intent of the elaboration that no accept holds with this digest. The
/// elaboration starts once that list is empty. Throws an `Error` whose words
/// say why where a text cannot be read.
#[wasm_bindgen]
pub fn starts(started: &str, accepts: &str) -> Result<String, JsError> {
    crate::starts_json(started, accepts).map_err(|words| JsError::new(&words))
}

//! What Rollway asks of Boom's command `boom` to draw a sheet: the
//! statement and the intents of a claim at the version that a proposal
//! names; and to give a planning run what it reads: a claim whole at a
//! version, an intent whole, and the claims that stand for a repository. An ask reads those in
//! [`crate::commands::ask`].

use std::collections::BTreeSet;
use std::process::Command;

use rollway_rules::amendments::Version;
use rollway_rules::owners::BoomEntry;
use rollway_rules::waiting::Judged;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;
use weir_bounded::{Halt, TRY_FOR};
use weir_resident::children::{Call, Run};

use crate::drive::LOCAL;
use crate::programs;

/// Why Boom gave no statement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unsaid {
    /// It answered, and gives none for this claim.
    Refused(String),
    /// It did not run or did not answer in time, so it answers for no other.
    NoAnswer(String),
}

/// How Boom's store on this computer says that a claim was judged in a
/// repository: its log holds no judgment and no command of `boom` gives one, so
/// none was judged.
pub const JUDGED: Judged = Judged::NotJudged;

/// The options that name Rollway's drive `drive` to `boom`: none for
/// [`LOCAL`], so that Boom answers from the drive that it reads by default
/// on the host, which can have another name.
pub fn drive_options(drive: &str) -> Vec<&str> {
    if drive == LOCAL {
        Vec::new()
    } else {
        vec!["--drive", drive]
    }
}

/// The command that gives the intent `intent`, `<name>@<version>`, whole for
/// Rollway's drive `drive`: Boom takes an intent by its name and gives each of
/// its versions.
pub fn intent_command(intent: &str, drive: &str) -> String {
    let name = intent.split('@').next().unwrap_or(intent);
    let command = [&["boom", "intent", "show", name][..], &drive_options(drive)].concat();
    command.join(" ")
}

/// The state `state` of an intent, as Boom's JSON names it, in words.
pub fn state_words(state: &str) -> String {
    state.replace('_', " ")
}

/// An intent that a version of a claim names, at the version that it names,
/// with the intent's words there and its state now.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct NamedIntent {
    pub intent: String,
    pub version: String,
    pub subject: Option<String>,
    pub state: Option<String>,
}

impl NamedIntent {
    /// The intent by its version, as a record cites it.
    pub fn cited(&self) -> String {
        format!("{}@{}", self.intent, self.version)
    }
}

/// What a sheet gives of a version of a claim.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Said {
    pub statement: String,
    /// The intents that it names, or none where Boom's answer does not say.
    #[serde(default)]
    pub intents: Option<Vec<NamedIntent>>,
    /// The version of another claim that it replaces, or none.
    #[serde(default)]
    pub supersedes: Option<Superseded>,
}

/// A version of a claim that a version of another claim replaces.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Superseded {
    pub claim: String,
    pub version: String,
}

/// What Boom holds for Rollway's drive `drive` of the claim `claim`,
/// `<name>@<version>`: its statement and the intents that it names.
pub fn claim(run: &dyn Run, claim: &str, drive: &str) -> Result<Said, Unsaid> {
    let mut command = Command::new("boom");
    command
        .args(["show", claim])
        .args(drive_options(drive))
        .arg("--json");
    let ended = run
        .output(Call::new("boom show", command, TRY_FOR), &Halt::default())
        .map_err(|error| Unsaid::NoAnswer(format!("boom does not run: {error}")))?;
    if ended.stopped.is_some() {
        let words = format!("`boom show {claim}` did not answer in time");
        return Err(Unsaid::NoAnswer(words));
    }
    let answer: Value = serde_json::from_slice(&ended.stdout).unwrap_or_default();
    if let Ok(said) = Said::deserialize(&answer) {
        return Ok(said);
    }
    let why = programs::reason(&answer).map_or_else(
        || String::from_utf8_lossy(&ended.stderr).trim().to_owned(),
        str::to_owned,
    );
    Err(Unsaid::Refused(format!("`boom show {claim}`: {why}")))
}

/// What `boom repo show` gives, of which Rollway reads each repository's
/// name and remote.
#[derive(Debug, Deserialize)]
pub struct Registered {
    repositories: Vec<RegisteredRepository>,
}

#[derive(Debug, Deserialize)]
struct RegisteredRepository {
    name: String,
    remote: Option<String>,
}

impl Registered {
    /// Each name by which Boom registers `repository`: those whose remote
    /// ends in `/<owner>/<name>`.
    pub fn names_of(self, repository: &str) -> Vec<String> {
        self.repositories
            .into_iter()
            .filter(|one| {
                let remote = one.remote.as_deref();
                remote.is_some_and(|remote| is_remote_of(remote, repository))
            })
            .map(|one| one.name)
            .collect()
    }
}

/// Whether `remote` is a remote of `repository`, `<owner>/<name>`.
pub fn is_remote_of(remote: &str, repository: &str) -> bool {
    let remote = remote.strip_suffix(".git").unwrap_or(remote);
    let before = remote.strip_suffix(repository);
    before.is_some_and(|before| before.ends_with(['/', ':']))
}

/// A claim that stands for a repository, by its accepted version.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Stands {
    pub name: String,
    pub kind: String,
    pub version: String,
}

/// One version of a claim, whole. Whatever else Boom gives, or leaves out,
/// changes nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Whole {
    pub statement: String,
    #[serde(default)]
    pub body: Option<String>,
    /// The claims that it rests on.
    #[serde(default)]
    source: Vec<Cited>,
    /// What caused this version.
    #[serde(default)]
    cause: Vec<Cited>,
    /// For a narrative, the claims that it includes.
    #[serde(default)]
    includes: Vec<Cited>,
    #[serde(default)]
    pub contexts: Vec<Value>,
    /// For a context, the globs that it owns, `<repository>:<pattern>`.
    #[serde(default)]
    pub paths: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct Cited {
    claim: String,
}

impl Whole {
    /// Whether it rests on the claim named `name`.
    pub fn rests_on(&self, name: &str) -> bool {
        self.source.iter().any(|cited| cited.claim == name)
    }

    /// Whether it is a narrative that includes the claim named `name`.
    pub fn includes(&self, name: &str) -> bool {
        self.includes.iter().any(|cited| cited.claim == name)
    }

    /// Whether it names the claim named `name`: as a source, as a cause, or
    /// in code marks in its text.
    pub fn names(&self, name: &str) -> bool {
        let quoted = [format!("`{name}`"), format!("`{name}@")];
        let body = self.body.as_deref().unwrap_or_default();
        self.rests_on(name)
            || self.cause.iter().any(|cited| cited.claim == name)
            || quoted.iter().any(|quoted| body.contains(quoted))
    }

    /// The names of the contexts that it binds.
    pub fn context_names(&self) -> Vec<&str> {
        let given = self.contexts.iter().filter_map(|context| {
            let of = ["context", "claim", "name"];
            let named = of.iter().find_map(|field| context[field].as_str());
            context.as_str().or(named)
        });
        given
            .map(|given| given.split_once('@').map_or(given, |(name, _)| name))
            .collect()
    }
}

/// One intent whole, as `boom intent show` gives it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Intent {
    pub state: String,
    /// Its newest accepted version, or none.
    #[serde(default)]
    pub words: Option<Newest>,
    pub versions: Vec<IntentVersion>,
    /// The claims that name a version of it.
    #[serde(default)]
    claims: Vec<NamesIt>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Newest {
    pub version: String,
}

/// One version of an intent: its words, and the text under them.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct IntentVersion {
    pub version: String,
    pub subject: String,
    #[serde(default)]
    pub body: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct NamesIt {
    claim: String,
    version: String,
    status: String,
}

impl Intent {
    /// Its version `version`, or none.
    pub fn version(&self, version: &str) -> Option<&IntentVersion> {
        self.versions.iter().find(|held| held.version == version)
    }

    /// Each claim accepted under it, by its version.
    pub fn accepted(&self) -> Vec<String> {
        let accepted = self.claims.iter().filter(|each| each.status == "accepted");
        accepted
            .map(|each| format!("{}@{}", each.claim, each.version))
            .collect()
    }
}

/// What `boom` answers to `arguments` for Rollway's drive `drive`, as JSON,
/// or why it gives none, in words that name the call.
fn asked<T: DeserializeOwned>(run: &dyn Run, arguments: &[&str], drive: &str) -> Result<T, String> {
    let called = format!("boom {}", arguments.join(" "));
    let mut command = Command::new("boom");
    command
        .args(arguments)
        .args(drive_options(drive))
        .arg("--json");
    let ended = run
        .output(Call::new(&called, command, TRY_FOR), &Halt::default())
        .map_err(|error| format!("boom does not run: {error}"))?;
    if ended.stopped.is_some() {
        return Err(format!("`{called}` did not answer in time"));
    }
    if !ended.status.is_some_and(|status| status.success()) {
        let answer: Value = serde_json::from_slice(&ended.stdout).unwrap_or_default();
        let printed = String::from_utf8_lossy(&ended.stderr);
        let why = programs::reason(&answer).unwrap_or(printed.trim());
        return Err(format!("`{called}`: {why}"));
    }
    serde_json::from_slice(&ended.stdout)
        .map_err(|error| format!("the answer of `{called}` does not read: {error}"))
}

/// The version `claim`, `<name>@<version>`, whole.
pub fn whole(run: &dyn Run, claim: &str, drive: &str) -> Result<Whole, String> {
    asked(run, &["show", claim], drive)
}

/// The number of the entry of Boom's store that accepted the version `claim`,
/// `<name>@<version>`, which is an accepted one, or none where Boom gives none.
pub fn accepted_in(run: &dyn Run, claim: &str, drive: &str) -> Result<Option<u64>, String> {
    #[derive(Deserialize)]
    struct Answer {
        decided_in: Option<u64>,
    }
    let answer: Answer = asked(run, &["show", claim], drive)?;
    Ok(answer.decided_in)
}

/// The intent `intent`, `<name>@<version>`, whole, with each of its versions,
/// that one among them.
pub fn intent(run: &dyn Run, intent: &str, drive: &str) -> Result<Intent, String> {
    let (name, version) = intent.split_once('@').unwrap_or((intent, ""));
    let whole: Intent = asked(run, &["intent", "show", name], drive)?;
    if whole.version(version).is_none() {
        return Err(format!(
            "`boom intent show {name}` gives no version {version}"
        ));
    }
    Ok(whole)
}

/// Each entry of Boom's log that is an act on an intent, in the log's order.
pub fn intent_entries(run: &dyn Run, drive: &str) -> Result<Vec<BoomEntry>, String> {
    logged(run, drive, |act| act.starts_with("intent_"))
}

/// Each entry of Boom's log whose act `is_it` takes by its name, in the log's
/// order.
fn logged(
    run: &dyn Run,
    drive: &str,
    is_it: impl Fn(&str) -> bool,
) -> Result<Vec<BoomEntry>, String> {
    #[derive(Deserialize)]
    struct Answer {
        entries: Vec<Logged>,
    }
    #[derive(Deserialize)]
    struct Logged {
        #[serde(default)]
        act: Value,
        #[serde(flatten)]
        entry: BoomEntry,
    }
    let answer: Answer = asked(run, &["log"], drive)?;
    let is_it = |logged: &Logged| is_it(logged.act.as_str().unwrap_or_default());
    let entries = answer.entries.into_iter().filter(is_it);
    Ok(entries.map(|logged| logged.entry).collect())
}

/// Each entry of Boom's log that accepts a claim, in the log's order.
pub fn accepts(run: &dyn Run, drive: &str) -> Result<Vec<BoomEntry>, String> {
    logged(run, drive, |act| act == "accepted")
}

/// The version `newer` of a claim, `<name>@<version>`, with each other version
/// that Boom gives of its claim, and of each claim that it superseded on the
/// way to the version `older`. What a version supersedes is asked only where
/// its claim is not that of `older`, since a line of one claim goes by `base`
/// alone. A version that Boom does not give is left out.
pub fn versions(
    run: &dyn Run,
    newer: &str,
    older: &str,
    drive: &str,
) -> Result<Vec<Version>, String> {
    #[derive(Deserialize)]
    struct Answer {
        versions: Vec<Held>,
    }
    #[derive(Deserialize)]
    struct Held {
        version: String,
        status: String,
        base: Option<String>,
    }
    #[derive(Deserialize)]
    struct Whole {
        supersedes: Option<Superseded>,
    }
    fn name_of(cited: &str) -> &str {
        cited.split_once('@').map_or(cited, |(name, _)| name)
    }
    let mut found: Vec<Version> = Vec::new();
    let mut claims = BTreeSet::new();
    let mut met = BTreeSet::from([older.to_owned()]);
    let mut next = vec![newer.to_owned()];
    while let Some(cited) = next.pop() {
        if !met.insert(cited.clone()) {
            continue;
        }
        let name = name_of(&cited);
        if claims.insert(name.to_owned()) {
            let answer: Answer = asked(run, &["show", name], drive)?;
            let cites = |version: &str| format!("{name}@{version}");
            found.extend(answer.versions.into_iter().map(|held| Version {
                claim: cites(&held.version),
                status: held.status,
                base: held.base.as_deref().map(cites),
                supersedes: None,
            }));
        }
        let Some(held) = found.iter_mut().find(|held| held.claim == cited) else {
            continue;
        };
        if name != name_of(older) && held.base.as_deref() != Some(older) {
            let whole: Whole = asked(run, &["show", &cited], drive)?;
            let superseded = whole.supersedes;
            held.supersedes = superseded.map(|one| format!("{}@{}", one.claim, one.version));
        }
        if held.supersedes.as_deref() == Some(older) {
            break;
        }
        next.extend(
            [held.base.clone(), held.supersedes.clone()]
                .into_iter()
                .flatten(),
        );
    }
    Ok(found)
}

/// Each claim of another name that the version `rule`, `<name>@<version>`, or
/// one before it in its line superseded, at the version that it took the place
/// of, the newest first.
pub fn superseded(run: &dyn Run, rule: &str, drive: &str) -> Result<Vec<String>, String> {
    #[derive(Deserialize)]
    struct Answer {
        versions: Vec<Held>,
    }
    #[derive(Deserialize)]
    struct Held {
        version: String,
        base: Option<String>,
    }
    #[derive(Deserialize)]
    struct Whole {
        supersedes: Option<Superseded>,
    }
    let (name, newest) = rule.split_once('@').unwrap_or((rule, ""));
    let answer: Answer = asked(run, &["show", name], drive)?;
    let mut found: Vec<String> = Vec::new();
    let mut met = BTreeSet::new();
    let mut next = Some(newest.to_owned());
    while let Some(version) = next.take().filter(|version| met.insert(version.clone())) {
        let cited = format!("{name}@{version}");
        let whole: Whole = asked(run, &["show", &cited], drive)?;
        let of_another = whole.supersedes.filter(|one| one.claim != name);
        found.extend(of_another.map(|one| format!("{}@{}", one.claim, one.version)));
        let mut versions = answer.versions.iter();
        let held = versions.find(|held| held.version == version);
        next = held.and_then(|held| held.base.clone());
    }
    Ok(found)
}

/// Where a version came from: of what Boom gives, an elaboration,
/// `<repository>/<name>`, and none for a file.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Origin {
    #[serde(default)]
    repository: Option<String>,
    #[serde(default)]
    elaboration: Option<String>,
}

impl Origin {
    pub fn elaboration(&self) -> Option<String> {
        let (repository, name) = (self.repository.as_ref()?, self.elaboration.as_ref()?);
        Some(format!("{repository}/{name}"))
    }
}

/// The repositories that Boom registers.
pub fn registered(run: &dyn Run, drive: &str) -> Result<Registered, String> {
    asked(run, &["repo", "show"], drive)
}

/// Each claim that stands for the repository that Boom registers as `name`.
pub fn standing(run: &dyn Run, name: &str, drive: &str) -> Result<Vec<Stands>, String> {
    #[derive(Deserialize)]
    struct Answer {
        claims: Vec<Stands>,
    }
    let answer: Answer = asked(run, &["query", "--repository", name], drive)?;
    Ok(answer.claims)
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use weir_resident::kit::{Answer, Scripted};

    use super::*;

    /// A Boom that gives `versions` of the claim `name`, each with its status
    /// and its base.
    fn gives(boom: &Scripted, name: &str, versions: &[(&str, &str, Option<&str>)]) {
        let versions = versions.iter().map(|(version, status, base)| {
            json!({"version": version, "status": status, "base": base, "kind": "rule"})
        });
        let answer = json!({"format": "boom-show/3", "claim": name,
            "versions": versions.collect::<Vec<_>>(), "superseded_by": []});
        let said = Answer::code(0).stdout(answer.to_string());
        boom.script("boom", &["show", name, "--json"], said);
    }

    /// A Boom whose version `cited` supersedes `superseded`, a claim and its
    /// version.
    fn supersedes(boom: &Scripted, cited: &str, superseded: Option<(&str, &str)>) {
        let superseded = superseded.map(|(claim, version)| {
            json!({"claim": claim, "version": version, "statement": "The words before.",
                "accepted": null, "reason": "They say the same."})
        });
        let answer = json!({"format": "boom-show/3", "supersedes": superseded});
        let said = Answer::code(0).stdout(answer.to_string());
        boom.script("boom", &["show", cited, "--json"], said);
    }

    fn version(claim: &str, status: &str, base: Option<&str>, supersedes: Option<&str>) -> Version {
        Version {
            claim: claim.to_owned(),
            status: status.to_owned(),
            base: base.map(str::to_owned),
            supersedes: supersedes.map(str::to_owned),
        }
    }

    /// The versions behind a claim: those of the claim itself with one call,
    /// where the version before is of the same claim, and else on to the
    /// claim that a version superseded, by the line's own versions alone.
    #[test]
    fn the_versions_from_one_claim_to_another() {
        let boom = Scripted::default();
        let new = [
            ("333333333333", "accepted", Some("222222222222")),
            ("222222222222", "superseded", None),
        ];
        gives(&boom, "new", &new);
        let old = [
            ("bbbbbbbbbbbb", "superseded", Some("aaaaaaaaaaaa")),
            ("aaaaaaaaaaaa", "superseded", None),
        ];
        gives(&boom, "old", &old);
        supersedes(&boom, "new@333333333333", None);
        supersedes(&boom, "new@222222222222", Some(("old", "bbbbbbbbbbbb")));
        let calls = || {
            let calls = boom.calls().into_iter();
            calls
                .map(|call| call.arguments[1].clone())
                .collect::<Vec<_>>()
        };

        let found = versions(&boom, "new@333333333333", "new@222222222222", LOCAL).unwrap();
        let newest = |supersedes| {
            let base = Some("new@222222222222");
            version("new@333333333333", "accepted", base, supersedes)
        };
        let second = |supersedes| version("new@222222222222", "superseded", None, supersedes);
        assert_eq!(found, [newest(None), second(None)]);
        assert_eq!(calls(), ["new"]);

        let found = versions(&boom, "new@333333333333", "old@aaaaaaaaaaaa", LOCAL).unwrap();
        let expected = [
            newest(None),
            second(Some("old@bbbbbbbbbbbb")),
            version(
                "old@bbbbbbbbbbbb",
                "superseded",
                Some("old@aaaaaaaaaaaa"),
                None,
            ),
            version("old@aaaaaaaaaaaa", "superseded", None, None),
        ];
        assert_eq!(found, expected);
        let line = ["new", "new@333333333333", "new@222222222222", "old"];
        assert_eq!(calls()[1..], line);

        let refused = json!({"format": "boom-refused/1",
            "refused": {"reason": "no claim has the name `none`"}});
        let said = Answer::code(1).stdout(refused.to_string());
        boom.script("boom", &["show", "none", "--json"], said);
        let why = versions(&boom, "none@111111111111", "old@aaaaaaaaaaaa", LOCAL).unwrap_err();
        assert!(why.contains("no claim has the name"), "{why}");
    }

    /// The claims of other names that a rule's versions superseded: each at its
    /// version, back along the rule's own line, with no version beside the line
    /// asked; and Boom's words where one of the line does not read.
    #[test]
    fn the_claims_that_a_rule_supersedes() {
        let boom = Scripted::default();
        let versions = [
            ("333333333333", "accepted", Some("222222222222")),
            ("999999999999", "rejected", Some("222222222222")),
            ("222222222222", "superseded", Some("111111111111")),
            ("111111111111", "superseded", None),
        ];
        gives(&boom, "new", &versions);
        supersedes(&boom, "new@333333333333", Some(("old", "bbbbbbbbbbbb")));
        supersedes(&boom, "new@222222222222", None);
        supersedes(&boom, "new@111111111111", Some(("older", "aaaaaaaaaaaa")));
        let found = superseded(&boom, "new@333333333333", LOCAL).unwrap();
        assert_eq!(found, ["old@bbbbbbbbbbbb", "older@aaaaaaaaaaaa"]);
        let found = superseded(&boom, "new@222222222222", LOCAL).unwrap();
        assert_eq!(found, ["older@aaaaaaaaaaaa"]);

        gives(&boom, "alone", &[("111111111111", "accepted", None)]);
        supersedes(&boom, "alone@111111111111", None);
        let found = superseded(&boom, "alone@111111111111", LOCAL).unwrap();
        assert_eq!(found, Vec::<String>::new());

        let refused = json!({"format": "boom-refused/1",
            "refused": {"reason": "the store does not open"}});
        let said = || Answer::code(1).stdout(refused.to_string());
        gives(&boom, "torn", &[("111111111111", "accepted", None)]);
        boom.script("boom", &["show", "torn@111111111111", "--json"], said());
        boom.script("boom", &["show", "none", "--json"], said());
        for rule in ["torn@111111111111", "none@111111111111"] {
            let why = superseded(&boom, rule, LOCAL).unwrap_err();
            assert!(why.contains("the store does not open"), "{why}");
        }
    }

    /// The entries of the log that accept a claim, in the log's order, and none
    /// of another act.
    #[test]
    fn the_accepts_of_the_log() {
        let entry = |number: i64, act: &str| {
            json!({"number": number, "act": act, "actor": {"person": "ada"},
                "counted": true, "signed": format!("the act {number}"), "signature": null})
        };
        let entries = [
            entry(1, "proposed"),
            entry(2, "accepted"),
            entry(3, "intent_accepted"),
            entry(4, "accepted"),
        ];
        let answer = json!({"format": "boom-log/2", "head": 4, "entries": entries});
        let boom = Scripted::default();
        let said = Answer::code(0).stdout(answer.to_string());
        boom.script("boom", &["log", "--json"], said);
        let accepts = accepts(&boom, LOCAL).unwrap();
        let signed: Vec<_> = accepts.iter().map(|entry| entry.signed.as_str()).collect();
        assert_eq!(signed, ["the act 2", "the act 4"]);
    }
}

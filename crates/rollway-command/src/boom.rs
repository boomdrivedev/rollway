//! What Rollway asks of Boom's command `boom` to draw a sheet: the
//! statement and the intents of a claim at the version that a proposal
//! names; and to give a planning run what it reads: a claim whole at a
//! version, an intent whole, and the claims that stand for a repository. An ask reads those in
//! [`crate::commands::ask`].

use std::collections::BTreeSet;
use std::process::Command;

use rollway_rules::owners::BoomEntry;
use rollway_rules::waiting::{Elaboration, Judged, OfElaboration, VersionIs};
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
    let on_an_intent = |logged: &Logged| {
        let act = logged.act.as_str().unwrap_or_default();
        act.starts_with("intent_")
    };
    let entries = answer.entries.into_iter().filter(on_an_intent);
    Ok(entries.map(|logged| logged.entry).collect())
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

/// Each of `elaborations`, `<repository>/<name>`, with those of the accepted
/// rules `accepted` that it proposed and each rule of it that waits for a
/// person's answer. A rule that was answered otherwise is left out, since
/// nothing waits for it. Boom gives what waits with no origin, so the origins
/// come from its log, which is read only where a rule waits.
pub fn elaborations(
    run: &dyn Run,
    elaborations: &[String],
    accepted: &[String],
    drive: &str,
) -> Result<Vec<Elaboration>, String> {
    #[derive(Deserialize)]
    struct Waiting {
        batches: Vec<Batch>,
        #[serde(default)]
        left_out: Vec<Batch>,
    }
    #[derive(Deserialize)]
    struct Batch {
        #[serde(default)]
        versions: Vec<Version>,
    }
    #[derive(Deserialize)]
    struct Version {
        claim: String,
        version: String,
        kind: String,
        status: String,
    }
    #[derive(Deserialize)]
    struct Log {
        entries: Vec<Logged>,
    }
    #[derive(Deserialize)]
    struct Logged {
        act: String,
        #[serde(default)]
        target: Option<String>,
        #[serde(default)]
        signed: Option<String>,
    }
    let waiting: Waiting = asked(run, &["accept", "--waiting"], drive)?;
    // Boom leaves a batch out of its one sign where it refuses it, and its
    // versions wait all the same.
    let versions = waiting.batches.into_iter().chain(waiting.left_out);
    let waiting: BTreeSet<String> = versions
        .flat_map(|batch| batch.versions)
        .filter(|one| one.status == "proposed")
        .filter(|one| matches!(one.kind.as_str(), "decision" | "invariant"))
        .map(|one| format!("{}@{}", one.claim, one.version))
        .collect();
    if waiting.is_empty() {
        return Ok(Vec::new());
    }
    let log: Log = asked(run, &["log"], drive)?;
    let mut found = vec![Elaboration { rules: Vec::new() }; elaborations.len()];
    for entry in log.entries.iter().filter(|entry| entry.act == "proposed") {
        let (Some(rule), Some(signed)) = (&entry.target, &entry.signed) else {
            continue;
        };
        let is = if waiting.contains(rule) {
            VersionIs::Proposed
        } else if accepted.contains(rule) {
            VersionIs::Accepted
        } else {
            continue;
        };
        let signed: Value = serde_json::from_str(signed).map_err(|error| {
            format!("the entry of `boom log` for {rule} does not read: {error}")
        })?;
        let origins = signed["claim"]["origin"].as_array();
        for origin in origins.into_iter().flatten() {
            let of = &origin["elaboration"];
            let (Some(repository), Some(name)) = (of["repository"].as_str(), of["name"].as_str())
            else {
                continue;
            };
            let named = format!("{repository}/{name}");
            if let Some(at) = elaborations.iter().position(|one| *one == named) {
                let rule = rule.clone();
                found[at].rules.push(OfElaboration { rule, is });
            }
        }
    }
    Ok(found)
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

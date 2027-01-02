//! What Rollway asks of Boom's command `boom` to draw a sheet: the
//! statement and the intents of a claim at the version that a proposal
//! names; and to give a planning run what it reads: a claim whole at a
//! version, an intent whole, and the claims that stand for a repository. An ask reads those in
//! [`crate::commands::ask`].

use std::collections::{BTreeMap, BTreeSet, VecDeque};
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

impl Unsaid {
    /// Boom's words, or why it gave none.
    pub fn words(self) -> String {
        match self {
            Unsaid::Refused(words) | Unsaid::NoAnswer(words) => words,
        }
    }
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
    /// Each version of another claim that it replaces.
    #[serde(default)]
    pub supersedes: Vec<Superseded>,
}

/// A version of a claim that a version of another claim replaces.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Superseded {
    pub claim: String,
    pub version: String,
}

impl Superseded {
    /// The version, as a record cites it.
    fn cited(&self) -> String {
        format!("{}@{}", self.claim, self.version)
    }
}

/// What the answer to `boom show <name>@<version>` gives of the claims that the
/// version replaces: a list, empty where it replaces none.
#[derive(Deserialize)]
struct Supersedes {
    supersedes: Vec<Superseded>,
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

    /// Each repository that it names by a remote, `<owner>/<name>`, once.
    pub fn repositories(&self) -> BTreeSet<String> {
        let remotes = self.repositories.iter();
        let remotes = remotes.filter_map(|one| one.remote.as_deref());
        remotes.filter_map(repository_of).collect()
    }
}

/// The repository, `<owner>/<name>`, whose remote is `remote`: an address with
/// a scheme or without, or the short form of `git@<host>:`.
fn repository_of(remote: &str) -> Option<String> {
    let remote = remote.trim_end_matches('/');
    let remote = remote.strip_suffix(".git").unwrap_or(remote);
    let (before, name) = remote.rsplit_once('/')?;
    let (_, owner) = before.rsplit_once(['/', ':'])?;
    (!owner.is_empty() && !name.is_empty()).then(|| format!("{owner}/{name}"))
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
    /// Who wrote it, or none where Boom's answer does not say.
    #[serde(default)]
    pub proposer: Option<Proposer>,
}

/// Who proposed a version: a person by their name, or an agent by its
/// provenance. Each is none where Boom names a proposer of another sort.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Proposer {
    #[serde(default)]
    pub person: Option<String>,
    #[serde(default)]
    pub agent: Option<ByAgent>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ByAgent {
    pub provenance: String,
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
    answered(run, arguments, drive).map_err(Unsaid::words)
}

/// The same, where the caller tells a Boom that answered from one that did not.
fn answered<T: DeserializeOwned>(
    run: &dyn Run,
    arguments: &[&str],
    drive: &str,
) -> Result<T, Unsaid> {
    let called = format!("boom {}", arguments.join(" "));
    let mut command = Command::new("boom");
    command
        .args(arguments)
        .args(drive_options(drive))
        .arg("--json");
    let ended = run
        .output(Call::new(&called, command, TRY_FOR), &Halt::default())
        .map_err(|error| Unsaid::NoAnswer(format!("boom does not run: {error}")))?;
    if ended.stopped.is_some() {
        let words = format!("`{called}` did not answer in time");
        return Err(Unsaid::NoAnswer(words));
    }
    if !ended.status.is_some_and(|status| status.success()) {
        let answer: Value = serde_json::from_slice(&ended.stdout).unwrap_or_default();
        let printed = String::from_utf8_lossy(&ended.stderr);
        let why = programs::reason(&answer).unwrap_or(printed.trim());
        return Err(Unsaid::Refused(format!("`{called}`: {why}")));
    }
    serde_json::from_slice(&ended.stdout).map_err(|error| {
        Unsaid::Refused(format!("the answer of `{called}` does not read: {error}"))
    })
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
            let answer: Answer = match answered(run, &["show", name], drive) {
                Err(Unsaid::Refused(why)) if says_not_held(&why, name) => continue,
                answer => answer.map_err(Unsaid::words)?,
            };
            let cites = |version: &str| format!("{name}@{version}");
            found.extend(answer.versions.into_iter().map(|held| Version {
                claim: cites(&held.version),
                status: held.status,
                base: held.base.as_deref().map(cites),
                supersedes: Vec::new(),
            }));
        }
        let Some(held) = found.iter_mut().find(|held| held.claim == cited) else {
            continue;
        };
        if name != name_of(older) && held.base.as_deref() != Some(older) {
            let whole: Supersedes = asked(run, &["show", &cited], drive)?;
            held.supersedes = whole.supersedes.iter().map(Superseded::cited).collect();
        }
        let before = held.base.iter().chain(&held.supersedes);
        // The last is asked first, so a claim of the name that is looked for is.
        let (of_it, others): (Vec<&String>, Vec<&String>) =
            before.partition(|one| name_of(one) == name_of(older));
        if of_it.iter().any(|one| *one == older) {
            break;
        }
        next.extend(others.into_iter().chain(of_it).cloned());
    }
    Ok(found)
}

/// Whether `why`, the words of a call that Boom refused, are that it holds no claim
/// `name`. Any other refusal, such as that the drive has no store, says nothing of the
/// claim.
fn says_not_held(why: &str, name: &str) -> bool {
    why.ends_with(&format!(": no claim has the name {name}"))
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
    let (name, newest) = rule.split_once('@').unwrap_or((rule, ""));
    let answer: Answer = asked(run, &["show", name], drive)?;
    let mut found: Vec<String> = Vec::new();
    let mut met = BTreeSet::new();
    let mut next = Some(newest.to_owned());
    while let Some(version) = next.take().filter(|version| met.insert(version.clone())) {
        let cited = format!("{name}@{version}");
        let whole: Supersedes = asked(run, &["show", &cited], drive)?;
        let of_another = whole.supersedes.iter().filter(|one| one.claim != name);
        found.extend(of_another.map(Superseded::cited));
        let mut versions = answer.versions.iter();
        let held = versions.find(|held| held.version == version);
        next = held.and_then(|held| held.base.clone());
    }
    Ok(found)
}

/// Which version is in force in the place of each version that somebody asked for,
/// as Boom says it (only-an-accepted-version-binds-work).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InForce {
    /// An entry for each version of which Boom said it.
    pub newest: Vec<rollway_rules::Newest>,
    /// Why Boom did not say it of each other version, by that version.
    pub unread: BTreeMap<String, String>,
    /// The words of a call that Boom did not answer, after which nobody needs to ask
    /// again.
    pub silent: Option<String>,
}

/// What Boom says of a claim by its name, of what is in force.
#[derive(Clone, Debug, Deserialize)]
struct Standing {
    /// Its accepted version, or null: an answer that lacks the field does not read.
    #[serde(deserialize_with = "Option::deserialize")]
    accepted: Option<String>,
    versions: Vec<HeldVersion>,
    superseded_by: Vec<Superseding>,
}

#[derive(Clone, Debug, Deserialize)]
struct HeldVersion {
    version: String,
    status: String,
}

/// A version of another claim that supersedes one of this claim.
#[derive(Clone, Debug, Deserialize)]
struct Superseding {
    claim: String,
    status: String,
}

/// What is in force in the place of each version of `cited`, each
/// `<name>@<version>`, for Rollway's drive `drive`: the accepted version of its
/// claim, or, where that has none, of the claim that superseded it, on through
/// each that was superseded in turn. Where nothing is in force, it says whether a
/// person took one of those claims out of force with nothing in its place. It calls
/// Boom once for each name, and no more after a call that Boom did not answer.
pub fn in_force(run: &dyn Run, cited: &BTreeSet<String>, drive: &str) -> InForce {
    let mut asking = Asking {
        run,
        drive,
        said: BTreeMap::new(),
        silent: None,
    };
    let mut found = InForce::default();
    for claim in cited {
        match asking.in_the_place_of(claim) {
            Ok(newest) => found.newest.push(newest),
            Err(why) => {
                found.unread.insert(claim.clone(), why);
            }
        }
    }
    found.silent = asking.silent;
    found
}

/// Boom, as [`in_force`] asks it, with what it said of each claim by its name.
struct Asking<'a> {
    run: &'a dyn Run,
    drive: &'a str,
    said: BTreeMap<String, Result<Standing, String>>,
    /// The words of the first call that Boom did not answer.
    silent: Option<String>,
}

impl Asking<'_> {
    fn standing(&mut self, name: &str) -> Result<Standing, String> {
        if let Some(said) = self.said.get(name) {
            return said.clone();
        }
        if let Some(why) = &self.silent {
            return Err(why.clone());
        }
        let said = answered(self.run, &["show", name], self.drive).map_err(|unsaid| {
            if let Unsaid::NoAnswer(why) = &unsaid {
                self.silent = Some(why.clone());
            }
            unsaid.words()
        });
        self.said.insert(name.to_owned(), said.clone());
        said
    }

    /// The version in force in the place of `claim`, or none where nothing is.
    fn in_the_place_of(&mut self, claim: &str) -> Result<rollway_rules::Newest, String> {
        let (name, version) = claim.split_once('@').unwrap_or((claim, ""));
        let own = self.standing(name)?;
        if !own.versions.iter().any(|held| held.version == version) {
            return Err(format!("`boom show {name}` gives no version {version}"));
        }
        let mut newest = rollway_rules::Newest {
            claim: claim.to_owned(),
            in_force: None,
            deprecated: false,
        };
        let mut met = BTreeSet::from([name.to_owned()]);
        let mut next = VecDeque::from([(name.to_owned(), own)]);
        while let Some((name, standing)) = next.pop_front() {
            if let Some(accepted) = standing.accepted {
                newest.in_force = Some(format!("{name}@{accepted}"));
                newest.deprecated = false;
                return Ok(newest);
            }
            let mut versions = standing.versions.iter();
            newest.deprecated |= versions.any(|held| held.status == "deprecated");
            for by in standing.superseded_by {
                // A version that nobody accepted took the place of nothing.
                let was_accepted = ["accepted", "superseded", "deprecated"];
                let took_its_place = was_accepted.contains(&by.status.as_str());
                if took_its_place && met.insert(by.claim.clone()) {
                    let standing = self.standing(&by.claim)?;
                    next.push_back((by.claim, standing));
                }
            }
        }
        Ok(newest)
    }
}

/// The accepted version of the claim `name`, or none where it has none; or
/// Boom's words, where it does not say so, as of a claim that it does not hold.
pub fn accepted(run: &dyn Run, name: &str, drive: &str) -> Result<Option<String>, String> {
    let standing: Standing =
        answered(run, &["show", name], drive).map_err(|unsaid| unsaid.words())?;
    Ok(standing.accepted)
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

/// Whether an ask can name a claim of the kind `kind`.
pub fn is_asked_for(kind: &str) -> bool {
    matches!(kind, "decision" | "invariant")
}

/// The names of the rules that stand for `repository`, `<owner>/<name>`, and that an ask
/// there can name, or why Boom does not give them.
pub fn rules_for(run: &dyn Run, repository: &str, drive: &str) -> Result<BTreeSet<String>, String> {
    let names = registered(run, drive)?.names_of(repository);
    let [name] = &names[..] else {
        return Err(format!(
            "boom registers {repository} by {} names",
            names.len()
        ));
    };
    let claims = standing(run, name, drive)?.into_iter();
    let rules = claims.filter(|claim| is_asked_for(&claim.kind));
    Ok(rules.map(|claim| claim.name).collect())
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use serde_json::json;
    use weir_resident::children::{Ended, Stopped};
    use weir_resident::kit::{Answer, Scripted};

    use super::*;

    /// A Boom that gives `versions` of the claim `name`, each with its status
    /// and its base.
    fn gives(boom: &Scripted, name: &str, versions: &[(&str, &str, Option<&str>)]) {
        let versions = versions.iter().map(|(version, status, base)| {
            json!({"version": version, "status": status, "base": base, "kind": "rule"})
        });
        let answer = json!({"format": "boom-show/4", "claim": name,
            "versions": versions.collect::<Vec<_>>(), "superseded_by": []});
        let said = Answer::code(0).stdout(answer.to_string());
        boom.script("boom", &["show", name, "--json"], said);
    }

    /// A Boom whose version `cited` supersedes each of `superseded`, a claim and
    /// its version.
    fn supersedes(boom: &Scripted, cited: &str, superseded: &[(&str, &str)]) {
        let superseded = superseded.iter().map(|(claim, version)| {
            json!({"claim": claim, "version": version, "statement": "The words before.",
                "accepted": null, "reason": "They say the same."})
        });
        let superseded: Vec<Value> = superseded.collect();
        let answer = json!({"format": "boom-show/4", "supersedes": superseded});
        let said = Answer::code(0).stdout(answer.to_string());
        boom.script("boom", &["show", cited, "--json"], said);
    }

    fn version(claim: &str, status: &str, base: Option<&str>, supersedes: &[&str]) -> Version {
        Version {
            claim: claim.to_owned(),
            status: status.to_owned(),
            base: base.map(str::to_owned),
            supersedes: supersedes.iter().map(|&one| one.to_owned()).collect(),
        }
    }

    /// The versions behind a claim: those of the claim itself with one call,
    /// where the version before is of the same claim, and else on to the
    /// claim that a version superseded, by the line's own versions alone, with no
    /// call for a claim that it superseded beside that one.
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
        supersedes(&boom, "new@333333333333", &[]);
        let three = [
            ("beside", "cccccccccccc"),
            ("old", "bbbbbbbbbbbb"),
            ("beside-too", "dddddddddddd"),
        ];
        supersedes(&boom, "new@222222222222", &three);
        let calls = || {
            let calls = boom.calls().into_iter();
            calls
                .map(|call| call.arguments[1].clone())
                .collect::<Vec<_>>()
        };

        let found = versions(&boom, "new@333333333333", "new@222222222222", LOCAL).unwrap();
        let newest = |supersedes: &[&str]| {
            let base = Some("new@222222222222");
            version("new@333333333333", "accepted", base, supersedes)
        };
        let second =
            |supersedes: &[&str]| version("new@222222222222", "superseded", None, supersedes);
        assert_eq!(found, [newest(&[]), second(&[])]);
        assert_eq!(calls(), ["new"]);

        let found = versions(&boom, "new@333333333333", "old@aaaaaaaaaaaa", LOCAL).unwrap();
        let expected = [
            newest(&[]),
            second(&[
                "beside@cccccccccccc",
                "old@bbbbbbbbbbbb",
                "beside-too@dddddddddddd",
            ]),
            version(
                "old@bbbbbbbbbbbb",
                "superseded",
                Some("old@aaaaaaaaaaaa"),
                &[],
            ),
            version("old@aaaaaaaaaaaa", "superseded", None, &[]),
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
        supersedes(&boom, "new@333333333333", &[("old", "bbbbbbbbbbbb")]);
        supersedes(&boom, "new@222222222222", &[]);
        supersedes(&boom, "new@111111111111", &[("older", "aaaaaaaaaaaa")]);
        let found = superseded(&boom, "new@333333333333", LOCAL).unwrap();
        assert_eq!(found, ["old@bbbbbbbbbbbb", "older@aaaaaaaaaaaa"]);
        let found = superseded(&boom, "new@222222222222", LOCAL).unwrap();
        assert_eq!(found, ["older@aaaaaaaaaaaa"]);

        gives(&boom, "alone", &[("111111111111", "accepted", None)]);
        supersedes(&boom, "alone@111111111111", &[]);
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

    /// What Boom itself wrote, at its commit a056aa1571, of a rule that took the place
    /// of six others, of one that took the place of none, and of one that is out of
    /// force with nothing in its place.
    #[test]
    fn what_boom_wrote_of_rules_that_changed() {
        const NEWER: &str = "refund-within-payment@c9765a811386";
        const FIRST: &str = "refund-within-payment@bf5d29205af2";
        const ONE_OF_SIX: &str = "refunds-are-positive@8d1441846a69";
        const TAKEN_OUT: &str = "amounts-as-floats@de5b5557615d";
        let boom = Scripted::default();
        for (asked, wrote) in [
            (NEWER, include_str!("../tests/boom/replaces-six.json")),
            (FIRST, include_str!("../tests/boom/replaces-none.json")),
            (TAKEN_OUT, include_str!("../tests/boom/taken-out.json")),
            (
                "refund-within-payment",
                include_str!("../tests/boom/replaces-six-by-name.json"),
            ),
            (
                "refunds-are-positive",
                include_str!("../tests/boom/one-of-the-six-by-name.json"),
            ),
            (
                "amounts-as-floats",
                include_str!("../tests/boom/taken-out-by-name.json"),
            ),
        ] {
            let said = Answer::code(0).stdout(wrote.to_owned());
            boom.script("boom", &["show", asked, "--json"], said);
        }
        let six = [
            "refunds-name-a-payment@1d757344462f",
            ONE_OF_SIX,
            "refunds-are-checked-by-hand@57f793194b2a",
            "refunds-stop-at-the-total@11e9d832bd57",
            "payments-settle-in-a-day@9f1e19ba2f73",
            "refunds-follow-payments@23cf314f7f05",
        ];
        assert_eq!(superseded(&boom, NEWER, LOCAL).unwrap(), six);
        assert_eq!(superseded(&boom, FIRST, LOCAL).unwrap(), [""; 0]);
        for (cited, count) in [(NEWER, 6), (FIRST, 0), (TAKEN_OUT, 0)] {
            let said = claim(&boom, cited, LOCAL).unwrap();
            assert_eq!(said.supersedes.len(), count, "{cited}");
        }
        for older in six {
            let found = versions(&boom, NEWER, older, LOCAL).unwrap();
            let newer = found.iter().find(|held| held.claim == NEWER).unwrap();
            assert_eq!(newer.supersedes, six, "{older}");
        }

        let cited = [NEWER, FIRST, ONE_OF_SIX, TAKEN_OUT].map(str::to_owned);
        let found = in_force(&boom, &BTreeSet::from(cited), LOCAL);
        assert_eq!(found.unread, BTreeMap::new());
        let newest = |claim: &str, in_force: Option<&str>| rollway_rules::Newest {
            claim: claim.to_owned(),
            in_force: in_force.map(str::to_owned),
            deprecated: in_force.is_none(),
        };
        let expected = [
            newest(TAKEN_OUT, None),
            newest(FIRST, Some(NEWER)),
            newest(NEWER, Some(NEWER)),
            newest(ONE_OF_SIX, Some(NEWER)),
        ];
        assert_eq!(found.newest, expected);
        assert_eq!(accepted(&boom, "amounts-as-floats", LOCAL), Ok(None));
    }

    /// A rule whose place another took that a person then took out of force reads as
    /// taken out, and one that came back since is in force.
    #[test]
    fn a_rule_that_was_taken_out_after_it_took_a_place() {
        const ONE: &str = "111111111111";
        for (accepted, in_force_now) in [(None, None), (Some(ONE), Some("newer@111111111111"))] {
            let boom = Scripted::default();
            shows(&boom, "older", None, &[ONE], &[("newer", "deprecated")]);
            let newer = json!({"accepted": accepted, "superseded_by": [], "versions": [
                {"version": ONE, "status": accepted.map_or("proposed", |_| "accepted")},
                {"version": "999999999999", "status": "deprecated"},
            ]});
            let said = Answer::code(0).stdout(newer.to_string());
            boom.script("boom", &["show", "newer", "--json"], said);
            let older = "older@111111111111".to_owned();
            let found = in_force(&boom, &BTreeSet::from([older]), LOCAL);
            assert_eq!(found.newest[0].in_force.as_deref(), in_force_now);
            assert_eq!(found.newest[0].deprecated, in_force_now.is_none());
        }
    }

    /// The answer to `boom show <name>`: the version in force of the claim, its
    /// versions, and each version that supersedes one of them, with its status.
    fn shows(
        boom: &Scripted,
        name: &str,
        accepted: Option<&str>,
        versions: &[&str],
        superseded_by: &[(&str, &str)],
    ) {
        let versions = versions.iter().map(|&version| {
            let is_accepted = accepted == Some(version);
            let status = if is_accepted {
                "accepted"
            } else {
                "superseded"
            };
            json!({"version": version, "status": status})
        });
        let by = superseded_by.iter().map(|(claim, status)| {
            json!({"claim": claim, "version": "999999999999", "status": status,
                "meant": "111111111111"})
        });
        let answer = json!({"format": "boom-show/4", "claim": name, "accepted": accepted,
            "versions": versions.collect::<Vec<_>>(), "superseded_by": by.collect::<Vec<_>>()});
        let said = Answer::code(0).stdout(answer.to_string());
        boom.script("boom", &["show", name, "--json"], said);
    }

    /// A Boom that counts its calls, and does not run or does not answer in time.
    struct Silent {
        is_late: bool,
        calls: AtomicUsize,
    }

    impl Run for Silent {
        fn output(&self, _: Call, _: &Halt) -> std::io::Result<Ended> {
            self.calls.fetch_add(1, Ordering::Relaxed);
            if self.is_late {
                Ok(Ended {
                    status: None,
                    stopped: Some(Stopped::AtLimit),
                    stdout: Vec::new(),
                    stderr: Vec::new(),
                    stdout_cut: false,
                    stderr_cut: false,
                })
            } else {
                Err(std::io::ErrorKind::NotFound.into())
            }
        }
    }

    /// Which version is in force in the place of each: one for each way in which a
    /// claim can stand in Boom, with one call for each name; Boom's words where it
    /// does not say it; and one call in all to a Boom that gives no answer.
    #[test]
    fn the_versions_in_force() {
        const ONE: &str = "111111111111";
        const TWO: &str = "222222222222";
        let boom = Scripted::default();
        shows(&boom, "stands", Some(TWO), &[TWO, ONE], &[]);
        let accepted = "accepted";
        shows(&boom, "older", None, &[ONE], &[("newer", "superseded")]);
        shows(&boom, "newer", Some(TWO), &[TWO, "999999999999"], &[]);
        shows(&boom, "first", None, &[ONE], &[("second", accepted)]);
        shows(
            &boom,
            "second",
            None,
            &[ONE],
            &[("first", accepted), ("third", accepted)],
        );
        shows(&boom, "third", Some(ONE), &[ONE], &[]);
        shows(
            &boom,
            "only-proposed-against",
            None,
            &[ONE],
            &[("newer", "proposed")],
        );
        shows(&boom, "withdrawn", None, &[ONE], &[]);
        shows(&boom, "of-another-store", Some(ONE), &[ONE], &[]);
        let refused = json!({"format": "boom-refused/1",
            "refused": {"reason": "no claim has the name `none`"}});
        let said = Answer::code(2).stdout(refused.to_string());
        boom.script("boom", &["show", "none", "--json"], said);
        let lacks = json!({"format": "boom-show/4", "versions": [{"version": ONE, "status": "accepted"}],
            "superseded_by": []});
        let said = Answer::code(0).stdout(lacks.to_string());
        boom.script("boom", &["show", "lacks", "--json"], said);

        let cited = |claims: &[&str]| -> BTreeSet<String> {
            claims.iter().map(|&claim| claim.to_owned()).collect()
        };
        for (claim, expected) in [
            ("stands@222222222222", Some("stands@222222222222")),
            ("stands@111111111111", Some("stands@222222222222")),
            ("older@111111111111", Some("newer@222222222222")),
            ("first@111111111111", Some("third@111111111111")),
            ("only-proposed-against@111111111111", None),
            ("withdrawn@111111111111", None),
        ] {
            let found = in_force(&boom, &cited(&[claim]), LOCAL);
            let expected = rollway_rules::Newest {
                claim: claim.to_owned(),
                in_force: expected.map(str::to_owned),
                deprecated: false,
            };
            assert_eq!(found.newest, [expected]);
            assert_eq!(found.unread, BTreeMap::new(), "{claim}");
        }

        for (claim, why) in [
            (
                "of-another-store@222222222222",
                "gives no version 222222222222",
            ),
            ("none@111111111111", "no claim has the name `none`"),
            ("lacks@111111111111", "missing field `accepted`"),
        ] {
            let found = in_force(&boom, &cited(&[claim, "stands@222222222222"]), LOCAL);
            assert_eq!(found.newest.len(), 1, "{claim}");
            assert_eq!(found.newest[0].claim, "stands@222222222222");
            assert!(found.unread[claim].contains(why), "{:?}", found.unread);
            assert!(found.silent.is_none(), "Boom answered of {claim}");
        }

        let before = boom.calls().len();
        let both = cited(&["stands@111111111111", "stands@222222222222"]);
        assert_eq!(in_force(&boom, &both, LOCAL).newest.len(), 2);
        assert_eq!(boom.calls().len(), before + 1, "one call for each name");
        assert_eq!(in_force(&boom, &cited(&[]), LOCAL), InForce::default());
        assert_eq!(boom.calls().len(), before + 1, "nothing is cited");

        let named = json!({"accepted": ONE, "versions": [{"version": ONE, "status": "accepted"}], "superseded_by": []});
        let said = Answer::code(0).stdout(named.to_string());
        let arguments = ["show", "stands", "--drive", "acme", "--json"];
        boom.script("boom", &arguments, said);
        let found = in_force(&boom, &cited(&["stands@111111111111"]), "acme");
        let in_force_there = found.newest[0].in_force.as_deref();
        assert_eq!(in_force_there, Some("stands@111111111111"));

        let three = cited(&["a@111111111111", "b@111111111111", "c@111111111111"]);
        for (is_late, words) in [
            (false, "boom does not run"),
            (true, "did not answer in time"),
        ] {
            let calls = AtomicUsize::new(0);
            let silent = Silent { is_late, calls };
            let found = in_force(&silent, &three, LOCAL);
            assert_eq!(silent.calls.load(Ordering::Relaxed), 1);
            assert!(found.silent.is_some());
            assert_eq!(found.newest, []);
            assert!(found.unread.keys().eq(&three));
            assert!(found.unread.values().all(|why| why.contains(words)));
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

    /// The accepted version of a claim that a milestone's target names, none
    /// where nobody accepted one, and Boom's words where it does not hold the
    /// claim or does not answer: silence never reads as a claim with none.
    #[test]
    fn milestones_take_the_accepted_version() {
        let boom = Scripted::default();
        let version = "1f0c2b3a4d5e";
        shows(
            &boom,
            "held",
            Some(version),
            &["77ab01c2d3e4", version],
            &[],
        );
        shows(&boom, "proposed", None, &[version], &[]);
        let why = json!({"format": "boom-error/1", "error": {
            "kind": "failed", "message": "no claim has the name gone", "next": []}});
        let said = Answer::code(1).stdout(why.to_string());
        boom.script("boom", &["show", "gone", "--json"], said);

        assert_eq!(
            accepted(&boom, "held", "local"),
            Ok(Some(version.to_owned()))
        );
        assert_eq!(accepted(&boom, "proposed", "local"), Ok(None));
        let why = accepted(&boom, "gone", "local").unwrap_err();
        assert!(why.contains("`boom show gone`"), "{why}");
        for is_late in [false, true] {
            let silent = Silent {
                is_late,
                calls: AtomicUsize::new(0),
            };
            assert!(accepted(&silent, "held", "local").is_err());
            assert_eq!(silent.calls.load(Ordering::Relaxed), 1);
        }
    }

    /// The repository of each remote, however its address is written, and
    /// nothing for a repository with no remote.
    #[test]
    fn milestones_find_each_repository_by_its_remote() {
        let registered: Registered = serde_json::from_value(json!({"repositories": [
            {"name": "client", "remote": "https://github.com/acme/client.git"},
            {"name": "client-again", "remote": "https://github.com/acme/client"},
            {"name": "api", "remote": "git@github.com:acme/api.git"},
            {"name": "mail", "remote": "github.com/acme/mail"},
            {"name": "at-home", "remote": null},
        ]}))
        .unwrap();
        let found: Vec<String> = registered.repositories().into_iter().collect();
        assert_eq!(found, ["acme/api", "acme/client", "acme/mail"]);
    }
}

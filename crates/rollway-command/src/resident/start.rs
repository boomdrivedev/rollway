//! How a command starts `rollway host`: launchd or systemd runs it, outside the window
//! or the agent that woke it, for that start alone
//! (a-resident-that-the-service-manager-runs-belongs-to-the-host). Where it refuses,
//! nothing else is tried. A resident whose folders are not those of the user's own home,
//! as in a test, belongs to what made them, and one on a system with neither to nobody:
//! the command starts those itself, in a session of their own.
//!
//! One start is made at a time, and only while no resident holds the lock, so that no
//! resident that runs is told to go for another.

use std::ffi::{OsStr, OsString};
use std::fs::{DirBuilder, File, OpenOptions, TryLockError};
use std::io;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use nix::unistd::{Uid, User};
use tokio::time::{timeout_at, Instant};
use weir_bounded::Halt;
use weir_resident::children::{Call, Ended, Run};

use super::lock;
use super::log::told;
use crate::background;
use crate::programs::Programs;
use crate::store::through::Connection;
use crate::store::{led, open};

/// The name of launchd's job. No other tool's job has it, so a start may have launchd
/// forget it.
const LABEL: &str = "dev.boomdrive.rollway.host-by-command";

/// The name of systemd's unit.
const UNIT: &str = "rollway-host-by-command";

const LAUNCHCTL: &str = "/bin/launchctl";
const SYSTEMD_RUN: &str = "systemd-run";

/// What stands where systemd runs the system.
const SYSTEMD_RUNS: &str = "/run/systemd/system";

/// How long a call of a service manager's command may take.
const CALLS_FOR: Duration = Duration::from_secs(10);

/// How long a service manager gives the resident to stop: more than its own bound.
const STOPS_WITHIN: u32 = 20;

/// How long a start has until the resident answers.
pub const COMES_UP_WITHIN: Duration = Duration::from_secs(5);

/// How often a wait for a resident looks.
pub const LOOKS_EVERY: Duration = Duration::from_millis(100);

/// The resident's log, and the one before it.
const LOG: &str = "host.log";
const LOG_BEFORE: &str = "host.log.1";

/// How long the log may be at a start, in bytes.
const LOG_LIMIT: u64 = 1024 * 1024;

/// The programs that the resident and its runs start.
const PROGRAMS: [&str; 5] = ["flume", "boom", "sluice", "timber", "git"];

/// The path of the log of a resident that a command starts, in Rollway's state folder
/// `state`.
pub fn log(state: &Path) -> PathBuf {
    state.join(LOG)
}

/// Why no resident was started.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// What refused it, as a person knows it.
    pub by: &'static str,
    /// Its words, which hold no secret.
    pub why: String,
}

/// Starts a resident, and does not wait until it answers.
pub trait Starts: Send + Sync {
    fn start(&self) -> Result<(), Refused>;
}

/// What runs a resident that a command starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Launchd,
    Systemd,
    /// The command itself.
    Command,
}

impl By {
    fn name(self) -> &'static str {
        match self {
            By::Launchd => "launchd",
            By::Systemd => "systemd",
            By::Command => "this command",
        }
    }
}

/// The user that a command runs as, by the system's list of users and never by `HOME`,
/// which a run can set.
#[derive(Clone, Debug)]
pub struct Person {
    pub id: u32,
    pub name: String,
    pub home: PathBuf,
}

impl Person {
    fn of_process() -> Option<Person> {
        let user = User::from_uid(Uid::effective()).ok()??;
        Some(Person {
            id: user.uid.as_raw(),
            name: user.name,
            home: user.dir,
        })
    }
}

/// The folders of Rollway and of Flume by the variables `var`.
fn homes(var: impl Fn(&str) -> Option<PathBuf>) -> [Option<PathBuf>; 3] {
    let home = var("HOME");
    [
        open::data_folder(var("XDG_DATA_HOME").as_deref(), home.as_deref()),
        open::state_folder(var("XDG_STATE_HOME").as_deref(), home.as_deref()),
        open::host_folder(var("XDG_CONFIG_HOME").as_deref(), home.as_deref()),
    ]
}

/// What runs the resident of the folders that the variables `var` give, for `person` on
/// a system whose service manager is `manager`.
fn chosen(
    var: impl Fn(&str) -> Option<PathBuf>,
    person: Option<&Person>,
    manager: Option<By>,
) -> By {
    let own = |person: &Person| homes(|name| (name == "HOME").then(|| person.home.clone()));
    match (person, manager) {
        (Some(person), Some(manager)) if own(person) == homes(var) => manager,
        _ => By::Command,
    }
}

/// The service manager of this system, or none.
fn manager() -> Option<By> {
    if cfg!(target_os = "macos") {
        return Some(By::Launchd);
    }
    Path::new(SYSTEMD_RUNS).is_dir().then_some(By::Systemd)
}

/// The usual folders of programs: that of `program`, those of `person` and the system's.
fn usual(program: &Path, person: Option<&Person>) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = program
        .parent()
        .map(Path::to_path_buf)
        .into_iter()
        .collect();
    if let Some(person) = person {
        let own = [".local/bin", ".nix-profile/bin", ".cargo/bin"];
        folders.extend(own.map(|folder| person.home.join(folder)));
        let profiles = Path::new("/etc/profiles/per-user");
        folders.push(profiles.join(&person.name).join("bin"));
    }
    let system = [
        "/run/current-system/sw/bin",
        "/nix/var/nix/profiles/default/bin",
        "/opt/homebrew/bin",
        "/usr/local/bin",
        "/usr/bin",
        "/bin",
        "/usr/sbin",
        "/sbin",
    ];
    folders.extend(system.map(PathBuf::from));
    folders
}

/// Whether `folder` holds the program `name`.
fn holds(folder: &Path, name: &str) -> bool {
    let file = std::fs::metadata(folder.join(name));
    file.is_ok_and(|file| file.is_file() && file.permissions().mode() & 0o111 != 0)
}

/// The resident's `PATH`: each of `usual` that stands, and for each of [`PROGRAMS`] that
/// none of them holds the folder in which `own`, the command's `PATH`, finds it.
fn made_path(usual: &[PathBuf], own: Option<&OsStr>) -> OsString {
    let mut folders: Vec<PathBuf> = Vec::new();
    let takes = |folders: &mut Vec<PathBuf>, folder: PathBuf| {
        // Such a one has no place in the list.
        let is_one = !folder.as_os_str().to_string_lossy().contains(':');
        if is_one && !folders.contains(&folder) {
            folders.push(folder);
        }
    };
    for folder in usual.iter().filter(|folder| folder.is_dir()) {
        takes(&mut folders, folder.clone());
    }
    for name in PROGRAMS {
        if folders.iter().any(|folder| holds(folder, name)) {
            continue;
        }
        let found = own.and_then(|own| std::env::split_paths(own).find(|each| holds(each, name)));
        if let Some(folder) = found.and_then(|folder| folder.canonicalize().ok()) {
            takes(&mut folders, folder);
        }
    }
    std::env::join_paths(folders).unwrap_or_default()
}

/// `text` as an XML text holds it.
fn escaped(text: &str) -> String {
    let mut out = String::new();
    for each in text.chars() {
        match each {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            each => out.push(each),
        }
    }
    out
}

/// launchd's job that runs `program host` once, with the variable `PATH` alone, and
/// whose lines go to `log`.
fn plist(program: &str, path: &str, log: &str) -> String {
    let [program, path, log] = [program, path, log].map(escaped);
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>Label</key>
	<string>{LABEL}</string>
	<key>ProgramArguments</key>
	<array>
		<string>{program}</string>
		<string>host</string>
	</array>
	<key>RunAtLoad</key>
	<true/>
	<key>EnvironmentVariables</key>
	<dict>
		<key>PATH</key>
		<string>{path}</string>
	</dict>
	<key>ExitTimeOut</key>
	<integer>{STOPS_WITHIN}</integer>
	<key>StandardOutPath</key>
	<string>{log}</string>
	<key>StandardErrorPath</key>
	<string>{log}</string>
</dict>
</plist>
"#
    )
}

/// What a command starts a resident with.
pub struct Starter {
    by: By,
    /// This program, which the resident runs.
    program: PathBuf,
    /// Rollway's state folder.
    state: PathBuf,
    /// The id of the user.
    user: u32,
    /// The resident's `PATH` where a service manager runs it.
    path: OsString,
    /// The child call of the service manager's command.
    runs: Arc<dyn Run>,
}

impl Starter {
    /// The starter of this process for the resident `program` in Rollway's state folder
    /// `state`.
    pub fn of_process(program: PathBuf, state: PathBuf) -> Starter {
        let person = Person::of_process();
        let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
        let by = chosen(var, person.as_ref(), manager());
        let usual = usual(&program, person.as_ref());
        Starter {
            by,
            path: made_path(&usual, std::env::var_os("PATH").as_deref()),
            user: person.map_or_else(|| Uid::effective().as_raw(), |person| person.id),
            runs: Arc::new(Programs::new(Some(state.clone()))),
            program,
            state,
        }
    }

    fn refused(&self, why: &str) -> Refused {
        let why = told(why);
        Refused {
            by: self.by.name(),
            why: why.trim_end_matches('.').to_owned(),
        }
    }

    /// `text`, which a service manager is given, where it is UTF-8.
    fn text<'a>(&self, text: &'a OsStr) -> Result<&'a str, Refused> {
        text.to_str()
            .ok_or_else(|| self.refused(&format!("{} is not UTF-8", text.to_string_lossy())))
    }

    /// Runs `program` with `arguments` to its end.
    fn calls(&self, program: &str, arguments: &[&str]) -> Result<(), Refused> {
        let mut command = Command::new(program);
        command.args(arguments);
        let what = Path::new(program).file_name().unwrap_or_default();
        let call = Call::new(&what.to_string_lossy(), command, CALLS_FOR);
        match self.runs.output(call, &Halt::default()) {
            Ok(ended) => why_not(&ended).map_or(Ok(()), |why| Err(self.refused(&why))),
            Err(error) => Err(self.refused(&format!("{program} did not run: {error}"))),
        }
    }

    fn by_launchd(&self) -> Result<(), Refused> {
        let file = self.state.join("host.plist");
        let log = log(&self.state);
        let program = self.text(self.program.as_os_str())?;
        let text = plist(program, self.text(&self.path)?, self.text(log.as_os_str())?);
        std::fs::write(&file, text)
            .map_err(|error| self.refused(&format!("{}: {error}", file.display())))?;
        let file = self.text(file.as_os_str())?;
        let in_domain = |domain: String| {
            // launchd keeps a job whose process has ended, and takes no other of its
            // name meanwhile. Mostly there is none to forget.
            let _ = self.calls(LAUNCHCTL, &["bootout", &format!("{domain}/{LABEL}")]);
            self.calls(LAUNCHCTL, &["bootstrap", &domain, file])
        };
        // With no window of the user's, as over ssh, there is only the second.
        in_domain(format!("gui/{}", self.user))
            .or_else(|_| in_domain(format!("user/{}", self.user)))
    }

    fn by_systemd(&self) -> Result<(), Refused> {
        let log = log(&self.state);
        let log = self.text(log.as_os_str())?;
        self.calls(
            SYSTEMD_RUN,
            &[
                "--user",
                "--collect",
                "--quiet",
                &format!("--unit={UNIT}"),
                &format!("--setenv=PATH={}", self.text(&self.path)?),
                &format!("--property=TimeoutStopSec={STOPS_WITHIN}"),
                &format!("--property=StandardOutput=append:{log}"),
                &format!("--property=StandardError=append:{log}"),
                self.text(self.program.as_os_str())?,
                "host",
            ],
        )
    }

    /// Makes the state folder where it is not there, and keeps a log that is too long
    /// beside the new one.
    fn makes_room(&self) -> io::Result<()> {
        let mut folder = DirBuilder::new();
        folder.recursive(true).mode(0o700).create(&self.state)?;
        let log = log(&self.state);
        if std::fs::metadata(&log).is_ok_and(|log| log.len() > LOG_LIMIT) {
            std::fs::rename(&log, self.state.join(LOG_BEFORE))?;
        }
        Ok(())
    }
}

impl Starts for Starter {
    fn start(&self) -> Result<(), Refused> {
        self.makes_room()
            .map_err(|error| self.refused(&format!("{}: {error}", self.state.display())))?;
        match self.by {
            By::Launchd => self.by_launchd(),
            By::Systemd => self.by_systemd(),
            By::Command => background::begin_host(&self.program, &self.state, &log(&self.state))
                .map_err(|error| self.refused(&error.to_string())),
        }
    }
}

/// The starter of this process, which looks at the computer only once it starts one.
pub struct OfProcess {
    /// This program, which the resident runs.
    pub program: PathBuf,
    /// Rollway's state folder.
    pub state: PathBuf,
}

impl Starts for OfProcess {
    fn start(&self) -> Result<(), Refused> {
        Starter::of_process(self.program.clone(), self.state.clone()).start()
    }
}

/// Why the call that `ended` so did not do its work, or none where it did: the end of
/// its errors.
fn why_not(ended: &Ended) -> Option<String> {
    if ended.stopped.is_some() {
        let seconds = CALLS_FOR.as_secs();
        return Some(format!("it gave no answer in {seconds} seconds"));
    }
    if ended.status.is_some_and(|status| status.success()) {
        return None;
    }
    let errors = String::from_utf8_lossy(&ended.stderr);
    let lines: Vec<&str> = errors.lines().map(str::trim).collect();
    let lines: Vec<&str> = lines.into_iter().filter(|line| !line.is_empty()).collect();
    if lines.is_empty() {
        let code = ended.status.and_then(|status| status.code());
        let code = code.map_or_else(|| "no code".to_owned(), |code| format!("exit {code}"));
        return Some(format!("it ended with {code} and no words"));
    }
    Some(lines[lines.len().saturating_sub(3)..].join(" "))
}

/// What came of a start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Came {
    /// A resident answers: one that this start made where it is `started`.
    Up {
        started: bool,
    },
    Refused(Refused),
    /// None answered in time.
    Silent,
}

/// The lock of the one start at a time, held until it is dropped.
struct Starting(File);

impl Drop for Starting {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

impl Starting {
    /// Takes the lock in the state folder `state`, which it makes, or gives none where
    /// another start holds it until `end`.
    async fn takes(state: &Path, end: Instant) -> io::Result<Option<Starting>> {
        let mut folder = DirBuilder::new();
        folder.recursive(true).mode(0o700).create(state)?;
        let mut options = OpenOptions::new();
        let options = options.write(true).create(true).truncate(false);
        let file = options.mode(0o600).open(state.join("host.start.lock"))?;
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Some(Starting(file))),
                Err(TryLockError::WouldBlock) if Instant::now() < end => {
                    tokio::time::sleep(LOOKS_EVERY).await;
                }
                Err(TryLockError::WouldBlock) => return Ok(None),
                Err(TryLockError::Error(error)) => return Err(error),
            }
        }
    }
}

/// Whether a resident answers on `socket` before `end`.
async fn answers(socket: &Path, end: Instant) -> bool {
    let connects = timeout_at(end, Connection::to(socket)).await;
    matches!(connects, Ok(Ok(Some(_))))
}

/// Has a resident run in the state folder `state`, and returns once one answers or
/// `within` passed. It starts one by `starts` where none answers and none holds the
/// lock: another start, or the end of the last one, can be at work.
pub async fn comes_up(state: &Path, starts: Arc<dyn Starts>, within: Duration) -> Came {
    let end = Instant::now() + within;
    let refused = |error: io::Error| {
        Came::Refused(Refused {
            by: By::Command.name(),
            why: told(&format!("{}: {error}", state.display())),
        })
    };
    let _starting = match Starting::takes(state, end).await {
        Ok(Some(starting)) => starting,
        Ok(None) => return Came::Silent,
        Err(error) => return refused(error),
    };
    let socket = led::socket(state);
    let mut started = false;
    loop {
        if answers(&socket, end).await {
            return Came::Up { started };
        }
        if !started && !lock::is_running(state) {
            let starts = starts.clone();
            // A call of a service manager's command can wait.
            match tokio::task::spawn_blocking(move || starts.start()).await {
                Ok(Ok(())) => started = true,
                Ok(Err(why)) => return Came::Refused(why),
                Err(error) => return refused(io::Error::other(error)),
            }
        } else if Instant::now() >= end {
            return Came::Silent;
        } else {
            tokio::time::sleep(LOOKS_EVERY).await;
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Mutex;

    use rollway_rules::reach::Keeper;
    use weir_resident::kit::{self, Answer, Scripted, Setup};

    use super::super::lock::tests::held_by;
    use super::super::log::HOLDS_A_SECRET;
    use super::super::stand_in::{Does, StandIn};
    use super::*;
    use crate::store::through::clock::stands_while_connected;

    const PLACE: &str = "/state/a & b/<c>";

    fn person(home: &str) -> Person {
        Person {
            id: 501,
            name: "ada".to_owned(),
            home: PathBuf::from(home),
        }
    }

    /// The starter `by` in the state folder `state`, whose calls `runs` answers.
    fn starter(by: By, state: &Path, runs: &Scripted) -> Starter {
        Starter {
            by,
            program: PathBuf::from("/tools/a & b/<c>/rollway"),
            state: state.to_path_buf(),
            user: 501,
            path: OsString::from("/tools/a & b/<c>:/usr/bin"),
            runs: Arc::new(runs.clone()),
        }
    }

    /// Each call that `runs` heard, a line for each word, with `state` by a fixed name.
    fn heard(runs: &Scripted, state: &Path) -> String {
        let calls = runs.calls().into_iter().map(|call| {
            let words: Vec<String> = [vec![call.program], call.arguments].concat();
            words.join("\n  ")
        });
        let calls: Vec<String> = calls.collect();
        calls.join("\n").replace(state.to_str().unwrap(), "<state>")
    }

    fn plist_file(state: &Path) -> String {
        state.join("host.plist").to_str().unwrap().to_owned()
    }

    /// The user's own folders, however they are named, are the service manager's, and
    /// any other one is the command's.
    #[test]
    fn what_starts_it() {
        let ada = person("/home/ada");
        let vars = |given: &[(&str, &str)]| {
            let given: Vec<(String, PathBuf)> = given
                .iter()
                .map(|(name, folder)| ((*name).to_owned(), PathBuf::from(folder)))
                .collect();
            move |name: &str| {
                let found = given.iter().find(|(given, _)| given == name);
                found.map(|(_, folder)| folder.clone())
            }
        };
        let own = ("HOME", "/home/ada");
        let elsewhere = [
            vec![("HOME", "/tmp/scratch")],
            vec![],
            vec![own, ("XDG_DATA_HOME", "/tmp/data")],
            vec![own, ("XDG_STATE_HOME", "/tmp/state")],
            vec![own, ("XDG_CONFIG_HOME", "/tmp/config")],
        ];
        let usual = [
            vec![own],
            vec![own, ("XDG_STATE_HOME", "/home/ada/.local/state")],
        ];
        for manager in [Some(By::Launchd), Some(By::Systemd), None] {
            for given in &usual {
                let by = chosen(vars(given), Some(&ada), manager);
                assert_eq!(by, manager.unwrap_or(By::Command), "{given:?}");
            }
            for given in &elsewhere {
                let by = chosen(vars(given), Some(&ada), manager);
                assert_eq!(by, By::Command, "{given:?}");
            }
            assert_eq!(chosen(vars(&usual[0]), None, manager), By::Command);
        }
    }

    /// `gui` that fails is followed by `user`, and a `bootout` that fails changes
    /// nothing.
    #[test]
    fn by_launchd() {
        let state = tempfile::tempdir().unwrap();
        let state = state.path();
        let runs = Scripted::default();
        let file = plist_file(state);
        let no_window = Answer::code(125).stderr("Bootstrap failed: 125: no such domain\n");
        runs.script(LAUNCHCTL, &["bootstrap", "gui/501", &file], no_window);
        runs.script(
            LAUNCHCTL,
            &["bootstrap", "user/501", &file],
            Answer::code(0),
        );
        assert_eq!(starter(By::Launchd, state, &runs).start(), Ok(()));
        insta::assert_snapshot!("the-calls-of-launchd", heard(&runs, state));
        let written = std::fs::read_to_string(&file).unwrap();
        assert!(written.contains("<string>/tools/a &amp; b/&lt;c&gt;/rollway</string>"));

        let runs = Scripted::default();
        runs.script(LAUNCHCTL, &["bootstrap", "gui/501", &file], Answer::code(0));
        assert_eq!(starter(By::Launchd, state, &runs).start(), Ok(()));
        assert_eq!(runs.calls().len(), 2, "it stops at the first that works");
    }

    #[test]
    fn the_job_of_launchd() {
        let log = format!("{PLACE}/host.log");
        let text = plist(
            "/tools/a & b/<c>/rollway",
            "/tools/a & b/<c>:/usr/bin",
            &log,
        );
        insta::assert_snapshot!("the-job-of-launchd", text);
    }

    /// The words that systemd is given for the starter's folders.
    fn of_systemd(state: &Path) -> Vec<String> {
        let log = state.join("host.log");
        let log = log.to_str().unwrap();
        [
            "--user",
            "--collect",
            "--quiet",
            "--unit=rollway-host-by-command",
            "--setenv=PATH=/tools/a & b/<c>:/usr/bin",
            "--property=TimeoutStopSec=20",
            &format!("--property=StandardOutput=append:{log}"),
            &format!("--property=StandardError=append:{log}"),
            "/tools/a & b/<c>/rollway",
            "host",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    fn scripts_systemd(runs: &Scripted, state: &Path, answer: Answer) {
        let words = of_systemd(state);
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        runs.script(SYSTEMD_RUN, &words, answer);
    }

    #[test]
    fn by_systemd() {
        let state = tempfile::tempdir().unwrap();
        let runs = Scripted::default();
        scripts_systemd(&runs, state.path(), Answer::code(0));
        let starter = starter(By::Systemd, state.path(), &runs);
        assert_eq!(starter.start(), Ok(()));
        insta::assert_snapshot!("the-call-of-systemd", heard(&runs, state.path()));
    }

    /// Nothing else is tried after a refusal, which gives the end of the errors, and
    /// none of them where they hold a secret.
    #[test]
    fn a_refusal() {
        let refusal = |stderr: &str| {
            let state = tempfile::tempdir().unwrap();
            let runs = Scripted::default();
            scripts_systemd(&runs, state.path(), Answer::code(1).stderr(stderr));
            let refused = starter(By::Systemd, state.path(), &runs).start();
            assert_eq!(runs.calls().len(), 1);
            refused.unwrap_err()
        };
        let refused = refusal("one\ntwo\n\nFailed to connect\n to the bus.\n");
        assert_eq!(refused.by, "systemd");
        assert_eq!(refused.why, "two Failed to connect to the bus");
        assert_eq!(refusal("").why, "it ended with exit 1 and no words");
        let secret = format!("the token ghp_{}", "a1B2".repeat(9));
        let why = refusal(&secret).why;
        assert_eq!(why, HOLDS_A_SECRET.trim_end_matches('.'));

        // The call itself does not run, as where launchd refuses both domains.
        let state = tempfile::tempdir().unwrap();
        let runs = Scripted::default();
        let refused = starter(By::Launchd, state.path(), &runs).start();
        assert_eq!(refused.unwrap_err().by, "launchd");
        assert_eq!(runs.calls().len(), 4);
    }

    /// A program in `folder` that can run.
    fn has(folder: &Path, name: &str) {
        std::fs::create_dir_all(folder).unwrap();
        let file = folder.join(name);
        std::fs::write(&file, "").unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// The folder of each program that only the command finds comes last, by its real
    /// path, and no other folder of the command's comes at all.
    #[test]
    fn the_path() {
        let scratch = tempfile::tempdir().unwrap();
        let scratch = scratch.path().canonicalize().unwrap();
        let folder = |name: &str| scratch.join(name);
        for name in ["boom", "sluice", "timber", "git"] {
            has(&folder("usual"), name);
        }
        has(&folder("tools"), "flume");
        has(&folder("other"), "git");
        std::os::unix::fs::symlink(folder("tools"), folder("link")).unwrap();
        let usual = [folder("usual"), folder("absent"), folder("usual")];
        let own = std::env::join_paths([folder("other"), folder("link")]).unwrap();
        let expected = std::env::join_paths([folder("usual"), folder("tools")]).unwrap();
        assert_eq!(made_path(&usual, Some(&own)), expected);
        assert_eq!(made_path(&usual, None), folder("usual").into_os_string());
    }

    #[test]
    fn the_usual_folders() {
        let usual = usual(Path::new("/tools/rollway"), Some(&person("/home/ada")));
        let usual: Vec<&str> = usual.iter().filter_map(|folder| folder.to_str()).collect();
        insta::assert_snapshot!("the-usual-folders", usual.join("\n"));
    }

    /// The resident that a command starts by itself has neither the variables of its
    /// window nor those of its place.
    #[test]
    fn no_variable_of_the_command() {
        let state = tempfile::tempdir().unwrap();
        let runs = Scripted::default();
        scripts_systemd(&runs, state.path(), Answer::code(0));
        starter(By::Systemd, state.path(), &runs).start().unwrap();
        let _ = starter(By::Launchd, state.path(), &runs).start();
        let written = std::fs::read_to_string(plist_file(state.path())).unwrap();
        let given = heard(&runs, state.path()) + &written;
        for name in ["FLUME_PLACE", "ROLLWAY_DRIVE"] {
            assert!(!given.contains(name), "{name}");
        }
    }

    #[test]
    fn a_log_that_is_too_long() {
        let state = tempfile::tempdir().unwrap();
        let runs = Scripted::default();
        scripts_systemd(&runs, state.path(), Answer::code(0));
        let starter = starter(By::Systemd, state.path(), &runs);
        let (log, before) = (log(state.path()), state.path().join(LOG_BEFORE));
        let long = usize::try_from(LOG_LIMIT).unwrap();
        std::fs::write(&log, vec![b'a'; long]).unwrap();
        starter.start().unwrap();
        assert!(log.exists() && !before.exists());
        std::fs::write(&log, vec![b'a'; long + 1]).unwrap();
        starter.start().unwrap();
        assert!(!log.exists() && before.exists());
    }

    /// A starter that a test makes up: it counts its starts, and does `then` at each.
    pub(crate) struct Made<F> {
        starts: Mutex<usize>,
        then: F,
    }

    impl<F> Made<F> {
        pub(crate) fn new(then: F) -> Arc<Made<F>> {
            let starts = Mutex::new(0);
            Arc::new(Made { starts, then })
        }

        pub(crate) fn starts(&self) -> usize {
            *self.starts.lock().unwrap()
        }
    }

    impl<F: Fn() -> Result<(), Refused> + Send + Sync> Starts for Made<F> {
        fn start(&self) -> Result<(), Refused> {
            *self.starts.lock().unwrap() += 1;
            (self.then)()
        }
    }

    /// Two starts at one moment, in both orders: the second finds the resident of the
    /// first, and the starter is called once.
    #[test]
    fn two_starts_at_once() {
        for order in [[0, 1], [1, 0]] {
            kit::run(Setup::default(), move |_kit| async move {
                stands_while_connected(true);
                let folder = tempfile::tempdir().unwrap();
                let state = folder.path().to_path_buf();
                let starts = Made::new({
                    let state = state.clone();
                    move || {
                        let state = state.clone();
                        tokio::spawn(async move {
                            tokio::time::sleep(Duration::from_secs(1)).await;
                            let of = ("0.9.0", 7);
                            StandIn::starts(&state, of, Keeper::Nobody, Does::Refuses, None);
                        });
                        Ok(())
                    }
                });
                let start = |after: u64| {
                    let (state, starts) = (state.clone(), starts.clone());
                    async move {
                        tokio::time::sleep(LOOKS_EVERY / 2 * u32::try_from(after).unwrap()).await;
                        comes_up(&state, starts, COMES_UP_WITHIN).await
                    }
                };
                let came = tokio::join!(start(order[0]), start(order[1]));
                let up = |after| Came::Up {
                    started: after == 0,
                };
                assert_eq!(came, (up(order[0]), up(order[1])));
                assert_eq!(starts.starts(), 1);
            });
        }
    }

    /// Beside a resident that holds the lock, one that answers or one that does not yet,
    /// nothing is started, and launchd is asked to forget nothing.
    #[test]
    fn a_start_beside_a_resident_that_runs() {
        for answers in [true, false] {
            kit::run(Setup::default(), move |_kit| async move {
                stands_while_connected(true);
                let folder = tempfile::tempdir().unwrap();
                let state = folder.path();
                let of = ("0.9.0", 7);
                let (mut _stands, mut _held) = (None, None);
                if answers {
                    let one = StandIn::starts(state, of, Keeper::Nobody, Does::Refuses, None);
                    _stands = Some(one);
                } else {
                    _held = Some(held_by(state, 7, Keeper::Nobody, None));
                }
                let runs = Scripted::default();
                let starts = Arc::new(starter(By::Launchd, state, &runs));
                let came = comes_up(state, starts, COMES_UP_WITHIN).await;
                let expected = match answers {
                    true => Came::Up { started: false },
                    false => Came::Silent,
                };
                assert_eq!(came, expected);
                assert_eq!(runs.calls(), []);
            });
        }
    }

    /// One that is started and never answers is waited for no longer than its time, and
    /// is not started again. A refusal is given at once.
    #[test]
    fn a_start_that_brings_none() {
        kit::run(Setup::default(), |_kit| async move {
            let folder = tempfile::tempdir().unwrap();
            let starts = Made::new(|| Ok(()));
            let begun = Instant::now();
            let came = comes_up(folder.path(), starts.clone(), COMES_UP_WITHIN).await;
            assert_eq!((came, starts.starts()), (Came::Silent, 1));
            assert!(begun.elapsed() >= COMES_UP_WITHIN);

            let refused = Refused {
                by: "launchd",
                why: "no".to_owned(),
            };
            let starts = Made::new({
                let refused = refused.clone();
                move || Err(refused.clone())
            });
            let came = comes_up(folder.path(), starts.clone(), COMES_UP_WITHIN).await;
            assert_eq!((came, starts.starts()), (Came::Refused(refused), 1));
        });
    }
}

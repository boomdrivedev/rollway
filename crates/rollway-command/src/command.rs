//! Rollway's command line, which the program `rollway` runs on each host
//! (rollway-is-the-familys-planning-tool-and-keeps-the-plan-alone). It
//! parses the command line and runs one command, on a runtime of its own,
//! with what it reads from this host. A command that waits prints to this
//! process's standard output, whose last line, in a terminal that shows text,
//! says what goes on now.
//!
//! In a terminal an approval goes on with the lines of the run that it
//! started. That run is this same program, `run --follow` with the hidden
//! `--for-yes`, in a session of its own ([`crate::background`]).

use std::cell::RefCell;
use std::ffi::OsStr;
use std::future::Future;
use std::io::{IsTerminal as _, Read as _, Write};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::Arc;

use crate::background;
use crate::commands::answer::Answering as Given;
use crate::commands::ask::{Asked, Asking};
use crate::commands::back::Named;
use crate::commands::follow::{Followed, Last, Screen};
use crate::commands::planning::{Planning, FLUME_PLACE_ID};
use crate::commands::start::{Session, Starting, FLUME_PLACE};
use crate::commands::watch::Written;
use crate::commands::{self, printed_on, Answer, Host, Outcome, Refused, Vars};
use crate::drive::{self, ROLLWAY_DRIVE};
use crate::ledger::Ledger;
use crate::programs::Programs;
use crate::sign::SshKeygen;
use crate::store::{open, DriveStore};
use crate::timber::OnHost;
use clap::{
    ArgGroup, Args, CommandFactory as _, FromArgMatches as _, Parser, Subcommand, ValueEnum,
};
use rollway_rules::Policy;
use time::UtcOffset;
use weir_resident::store::DriveId;

use crate::version::{self, Build};

/// Rollway, the family's planning tool: a drive's plan, and the proposals
/// that change it.
#[derive(Parser)]
#[command(name = "rollway", version)]
struct Cli {
    /// The drive, else ROLLWAY_DRIVE, else `local`
    #[arg(long, global = true)]
    drive: Option<String>,
    /// Answer as JSON
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Propose the bolts and units of a draft, from a file or
    /// standard input
    Propose {
        /// The place that proposes, by its id
        #[arg(long)]
        place: Option<String>,
        /// The draft's file, else standard input
        draft: Option<PathBuf>,
    },
    /// Ask for work in one repository: launch a planning run, through
    /// flume, for the claims to make hold there, and wait for its proposal
    Ask {
        /// The repository, as owner/name
        repository: String,
        /// Each decision or invariant that Boom accepts for the repository,
        /// by its name, or by its version, name@version
        #[arg(required = true)]
        claims: Vec<String>,
        /// The folder of the repository, else the host's clone of it that
        /// flume knows
        #[arg(long)]
        folder: Option<PathBuf>,
        /// A kind that a unit may name, given again for each, else each that
        /// flume can run in the repository and land
        #[arg(long = "kind")]
        kinds: Vec<String>,
        /// The recipient of the planning run's ends, a terminal's session or
        /// a role's address, else the one that flume finds, else rollway
        #[arg(long)]
        recipient: Option<String>,
        /// Answer once the planning run is launched, as --json does
        #[arg(long)]
        no_wait: bool,
    },
    /// Start one unit of any kind from words: your key signs
    /// it once, and the command follows it. In a session with
    /// a place, an agent's, it only proposes the unit
    Start {
        /// The kind, by the name that flume knows
        kind: String,
        /// The repository, as owner/name
        repository: String,
        /// What the unit does, in one argument
        words: String,
        /// The open bolt of the repository that the unit is in, by its name
        /// or its id, else no bolt
        #[arg(long)]
        bolt: Option<String>,
        /// Your private key file, else the key that timber names on this
        /// computer
        #[arg(long)]
        key: Option<PathBuf>,
        /// The place that proposes the unit, by its id
        #[arg(long)]
        place: Option<String>,
    },
    /// The proposals that wait
    Proposals {
        /// Every proposal, each answered one with its answer
        #[arg(long)]
        all: bool,
    },
    /// The sheet of one proposal, or what one unit is part of
    Show {
        /// The proposal, by its id or a prefix of it, or the unit, by its
        /// id, its name or a prefix of its id, else the proposal that waits
        #[arg(value_name = "PROPOSAL OR UNIT")]
        named: Option<String>,
        /// Every word of a proposal, with each version, id, owner, part and
        /// change. A unit's answer always gives them
        #[arg(long)]
        full: bool,
    },
    /// Each repository's line of open bolts, with their units, and its
    /// units with no bolt
    Plan,
    /// Approve one part of a waiting proposal, or with --bolt one head of a
    /// bolt, signed by your key
    Approve(Approving),
    /// Send one part of a waiting proposal back, signed by your key
    SendBack(Answering),
    /// Drop one part of a waiting proposal, or with --unit or --bolt work of
    /// the plan that came back or never started, signed by your key
    Drop(Dropping),
    /// What waits for you, each unit and bolt that came back with how it
    /// ended and the commands that answer it, then what runs and what is to start
    Status,
    /// Try a unit again that came back, with what is known of it, or with
    /// --bolt a bolt. In a session with a place, an agent's, the place asks,
    /// for a unit alone
    Retry {
        /// The unit, by its name or its id
        #[arg(required_unless_present = "bolt")]
        unit: Option<String>,
        /// The bolt instead, by its name or its id, whose launch was refused
        /// or whose place was dropped
        #[arg(long, conflicts_with = "unit")]
        bolt: Option<String>,
        /// Words for the next try, which a unit's brief then holds
        #[arg(long)]
        words: Option<String>,
        /// The repository of the unit or the bolt, as owner/name
        #[arg(long)]
        repository: Option<String>,
        /// The place that asks, by its id
        #[arg(long)]
        place: Option<String>,
    },
    /// Act on a bolt
    #[command(subcommand)]
    Bolt(OnBolt),
    /// One pass over a drive with no cloud: record each launch and end of
    /// the plan's units from flume's store, ask flume to run each unit whose
    /// turn has come, and record each start
    Run {
        /// The recipient of each place's ends, a terminal's session or a
        /// role's address, else the one that flume finds, else rollway
        #[arg(long)]
        recipient: Option<String>,
        /// Go on until nothing of the plan is left to run, make each bolt's
        /// branch and ask for its landing, and say each change of a unit,
        /// with --json as one object on a line
        #[arg(long)]
        follow: bool,
        /// The number of the yes that this run was started for, in the
        /// background
        #[arg(long, hide = true, requires = "follow")]
        for_yes: Option<i64>,
    },
    /// Give timber the head of the drive's store: a write starts it, in the
    /// background
    #[command(name = background::GIVE_HEAD, hide = true)]
    GiveHead,
    /// A planning run's steps, each on the brief that its launch gives,
    /// which names its drive
    #[command(subcommand)]
    Planning(Step),
}

/// The acts on a bolt.
#[derive(Subcommand)]
enum OnBolt {
    /// Set a bolt's promotion policy, as a member, or as an agent with its
    /// place
    Policy {
        /// The bolt, by its id or an open bolt's name
        bolt: String,
        /// The policy: auto lands it once its checks pass, manual also
        /// waits for an approval of its head
        policy: Promotion,
        /// The place that sets it, by its id, else the member whom the
        /// ledger holds the key that timber names for
        #[arg(long)]
        place: Option<String>,
        /// The repository of the open bolt that the name names, as
        /// owner/name
        #[arg(long)]
        repository: Option<String>,
    },
}

/// A bolt's promotion policy, as the command line names it.
#[derive(Clone, Copy, ValueEnum)]
enum Promotion {
    Auto,
    Manual,
}

impl From<Promotion> for Policy {
    fn from(promotion: Promotion) -> Policy {
        match promotion {
            Promotion::Auto => Policy::Auto,
            Promotion::Manual => Policy::Manual,
        }
    }
}

/// A planning run's command stages.
#[derive(Subcommand)]
enum Step {
    /// Walk the brief and the plan, and commit one question for each thing
    /// touched
    Walk {
        /// The brief's file: the launch's parameters
        brief: PathBuf,
    },
    /// Find what is due over the whole plan, write it for the run's models,
    /// and say by the exit which stage runs next
    Find {
        /// The brief's file: the launch's parameters
        brief: PathBuf,
    },
    /// Check the session's new work and the answers to the packets, and
    /// propose both
    Change {
        /// The brief's file: the launch's parameters
        brief: PathBuf,
    },
    /// Propose from the answers, or commit the answers that clash
    Propose {
        /// The brief's file: the launch's parameters
        brief: PathBuf,
    },
}

/// The arguments of an approval: of one part of a waiting proposal, or
/// with `--bolt` of one head of a bolt. `--part` and `--notes` go with a
/// proposal alone, and `--artifact` and `--repository` with `--bolt` alone.
#[derive(Args)]
#[command(group(ArgGroup::new("approved").args(["proposal", "bolt"])))]
struct Approving {
    /// The proposal, by its id or a prefix of it, else the one that waits
    proposal: Option<String>,
    /// The part, by its owner's member id, or `none` for the part of no
    /// owner; the proposal's one part where it has one
    #[arg(long, conflicts_with = "bolt")]
    part: Option<String>,
    /// The answer's notes
    #[arg(long, conflicts_with = "bolt")]
    notes: Option<String>,
    /// Print the full sheet, with every word, version and id, before the key
    /// signs
    #[arg(long, conflicts_with = "bolt")]
    full: bool,
    /// The bolt, by its id or an open bolt's name, one head of which the
    /// approval lets through
    #[arg(long)]
    bolt: Option<String>,
    /// The head that the approval lets through, by its full commit id,
    /// else the revision at which the bolt's newest merged unit landed
    #[arg(long, conflicts_with = "proposal", requires = "bolt")]
    artifact: Option<String>,
    /// The repository of the open bolt that the name names, as owner/name
    #[arg(long, conflicts_with = "proposal", requires = "bolt")]
    repository: Option<String>,
    /// Your private key file, else the key that timber names on this
    /// computer
    #[arg(long)]
    key: Option<PathBuf>,
}

/// The arguments of a member's answer of one part of a proposal.
#[derive(Args)]
struct Answering {
    /// The proposal, by its id or a prefix of it, else the one that waits
    proposal: Option<String>,
    /// The part, by its owner's member id, or `none` for the part of no
    /// owner; the proposal's one part where it has one
    #[arg(long)]
    part: Option<String>,
    /// The answer's notes
    #[arg(long)]
    notes: Option<String>,
    /// Print the full sheet, with every word, version and id, before the key
    /// signs
    #[arg(long)]
    full: bool,
    /// Your private key file, else the key that timber names on this
    /// computer
    #[arg(long)]
    key: Option<PathBuf>,
}

/// The arguments of a drop: of one part of a waiting proposal, or with
/// `--unit` or `--bolt` of work of the plan.
#[derive(Args)]
#[command(group(ArgGroup::new("work").args(["unit", "bolt"])))]
struct Dropping {
    #[command(flatten)]
    answering: Answering,
    /// The unit of the plan to drop, by its name or its id, with each queued
    /// unit that waits for it
    #[arg(long, conflicts_with_all = ["proposal", "part", "notes", "full"])]
    unit: Option<String>,
    /// The bolt to drop, by its id or an open bolt's name, with each unit of
    /// it that is queued or came back
    #[arg(long, conflicts_with_all = ["proposal", "part", "notes", "full"])]
    bolt: Option<String>,
    /// The repository of the unit or the bolt, as owner/name
    #[arg(long, requires = "work")]
    repository: Option<String>,
}

/// Runs the command line of this process's arguments for the program whose
/// build is `build`, prints its answer, and gives the code to exit with.
pub fn main(build: Build) -> ExitCode {
    started(build, None)
}

/// [`main`], whose stores count each member's act by `ledger` and not by
/// the drive's own: a test's program, which has no drive with a ledger.
pub fn main_by_ledger(build: Build, ledger: Arc<dyn Ledger>) -> ExitCode {
    started(build, Some(ledger))
}

fn started(build: Build, ledger: Option<Arc<dyn Ledger>>) -> ExitCode {
    // The system gives it only while the process has one thread.
    let offset = UtcOffset::current_local_offset().ok();
    let installed = std::env::current_exe()
        .ok()
        .and_then(|executable| version::installed(&executable));
    let cli = arguments(version::line(build, installed.as_ref()));
    let follows = matches!(
        cli.command,
        Command::Run { follow: true, .. } | Command::Start { .. }
    );
    let lines = cli.json && follows;
    let is_background = matches!(
        cli.command,
        Command::Run {
            for_yes: Some(_),
            ..
        } | Command::GiveHead
    );
    if is_background {
        background::leaves_the_terminal();
    }
    let outcome = run(
        build,
        ledger,
        offset,
        cli.drive.as_deref(),
        cli.json,
        cli.command,
    );
    let mut printed = printed_on(&outcome, cli.json, cli.drive.as_deref());
    if is_background {
        // A run's last words are in the drive's file, and a head that was not
        // taken is in the drive's folder of them.
        return ExitCode::from(printed.exit);
    }
    if lines {
        // Each value that a follow prints is one line, its last too.
        let value: Option<serde_json::Value> = serde_json::from_str(&printed.stdout).ok();
        printed.stdout = value.map_or(printed.stdout, |value| format!("{value}\n"));
    }
    let _ = std::io::stdout().write_all(printed.stdout.as_bytes());
    let _ = std::io::stderr().write_all(printed.stderr.as_bytes());
    ExitCode::from(printed.exit)
}

/// The arguments of this process, whose `--version` prints `line` after the
/// program's name. It ends the process where clap answers them itself.
fn arguments(line: String) -> Cli {
    let matches = Cli::command().version(line).get_matches();
    Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit())
}

/// Runs `command` on the store, opened with the build `build`, of the drive
/// that `drive`, else `ROLLWAY_DRIVE`, else `local` names, refused before any store is made
/// where the drive is of no drive's form. A planning run's step takes its
/// drive from its brief alone.
fn run(
    build: Build,
    ledger: Option<Arc<dyn Ledger>>,
    offset: Option<UtcOffset>,
    drive: Option<&str>,
    json: bool,
    command: Command,
) -> Outcome {
    let command = match command {
        Command::Planning(step) => return planning(build, step),
        command => command,
    };
    let variable = std::env::var(ROLLWAY_DRIVE).ok();
    let drive = drive::drive(drive, variable.as_deref()).map_err(Refused::InvalidInput)?;
    let command = match command {
        Command::Ask {
            repository,
            claims,
            folder,
            kinds,
            recipient,
            no_wait,
        } => {
            let asked = Asked {
                repository,
                claims,
                folder,
                kinds,
                recipient,
            };
            let runtime = runtime()?;
            let (mut answer, planning) = ask(drive.clone(), &asked)?;
            let mut host = host(build, ledger, offset, drive, json);
            return runtime.block_on(async {
                commands::taken::told(&host, &mut answer, &planning).await;
                if json || no_wait {
                    return commands::as_read(&host.store, Ok(answer));
                }
                say(&mut std::io::stdout(), &answer, false);
                let outcome = commands::ask::wait(&mut host, &mut screen(false), &planning).await;
                commands::as_read(&host.store, outcome)
            });
        }
        Command::GiveHead => return give_head(build, drive),
        command => command,
    };
    let runtime = runtime()?;
    let mut host = host(build, ledger, offset, drive, json);
    let outcome = runtime.block_on(dispatch(&mut host, json, command));
    // A look for the cloud's address can go on in a thread of its own long
    // after the store is shut, and the answer waits for none.
    runtime.shutdown_background();
    outcome
}

/// Gives timber the head of the store of `drive`, in the process that a write
/// started for it.
fn give_head(build: Build, drive: DriveId) -> Outcome {
    let store = DriveStore::of_host(drive, build.of_store());
    let timber = OnHost::beside(store.state());
    let given = runtime()?.block_on(crate::heads::give(&store, &timber, commands::now));
    given.map_err(Refused::Words)?;
    Ok(Answer {
        text: String::new(),
        json: serde_json::Value::Null,
    })
}

/// `store`, whose head this same program gives timber in a process of its own.
/// One that does not start leaves the head owed, and the next write starts
/// another.
fn giving(store: DriveStore) -> DriveStore {
    let (Ok(program), Ok(folder)) = (std::env::current_exe(), store.heads()) else {
        return store;
    };
    let drive = store.drive().clone();
    let gives = Arc::new(move || {
        let _ = background::give_head(&program, &drive, folder.path());
    });
    store.giving(gives, Arc::new(commands::now))
}

/// Tells the person at `host` once why the ledger lacks a head that covers
/// what they signed. A program that reads the answer finds it in the JSON.
async fn tell_not_taken(host: &Host) {
    if let Some(words) = crate::heads::untold(&host.store).await {
        (host.warn)(&words);
    }
}

/// Prints `answer` to `out` at once, as text or as one line of JSON.
fn say(out: &mut impl Write, answer: &Answer, json: bool) {
    let _ = if json {
        writeln!(out, "{}", answer.json)
    } else {
        out.write_all(crate::sheet::shown(&answer.text).as_bytes())
    };
    let _ = out.flush();
}

/// This process's terminal, whose Ctrl-C stops a command's waiting, and
/// whose last line says what goes on now where it shows text. A program that the command runs is in a process group of its own, so the
/// Ctrl-C ends none.
fn screen(json: bool) -> Screen {
    let out = std::io::stdout();
    let term = std::env::var_os("TERM");
    let has_last = has_last_line(json, out.is_terminal(), term.as_deref());
    screen_over(out, json, has_last, ctrl_c())
}

/// The screen on which an approval goes on with its work, or none where it
/// returns: it goes on where it prints text to a terminal.
fn window(json: bool) -> Option<Screen> {
    let is_window = !json && std::io::stdout().is_terminal();
    is_window.then(|| screen(false))
}

/// Ends once the process gets a Ctrl-C.
fn ctrl_c() -> Pin<Box<dyn Future<Output = ()>>> {
    Box::pin(async {
        // With no signal to hear, the wait goes on and Ctrl-C ends the
        // process.
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    })
}

/// Whether a command draws a last line: where it prints text to a terminal
/// that obeys more than plain text.
fn has_last_line(json: bool, is_terminal: bool, term: Option<&OsStr>) -> bool {
    !json && is_terminal && term != Some(OsStr::new("dumb"))
}

/// The screen that writes to `out`, with a last line where `has_last` holds.
fn screen_over(
    out: impl Write + 'static,
    json: bool,
    has_last: bool,
    stop: Pin<Box<dyn Future<Output = ()>>>,
) -> Screen {
    let out = Rc::new(RefCell::new(out));
    let last = has_last.then(|| last_line(Rc::clone(&out)));
    Screen {
        say: Box::new(move |answer| say(&mut *out.borrow_mut(), answer, json)),
        last,
        lines: None,
        stop,
    }
}

/// Draws a line on `out` in the place of the one that it drew last, with the
/// terminal's wrap off, so that a line longer than the terminal is cut and
/// stays one line; or takes that one away.
fn last_line(out: Rc<RefCell<impl Write + 'static>>) -> Last {
    let mut is_drawn = false;
    Box::new(move |line| {
        let mut out = out.borrow_mut();
        let _ = match line {
            Some(line) => write!(out, "\r\u{1b}[2K\u{1b}[?7l{line}\u{1b}[?7h"),
            None if is_drawn => write!(out, "\r\u{1b}[2K"),
            None => return,
        };
        let _ = out.flush();
        is_drawn = line.is_some();
    })
}

/// A runtime for one command.
fn runtime() -> Result<tokio::runtime::Runtime, Refused> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| Refused::Words(format!("no runtime for the command: {error}")))
}

/// Prints `words` to standard output as one line, in yellow in a terminal
/// that shows colors.
fn warn(words: &str) {
    let mut out = std::io::stdout();
    let var = |name: &str| std::env::var_os(name);
    let has_color = has_last_line(false, out.is_terminal(), var("TERM").as_deref())
        && var("NO_COLOR").is_none_or(|value| value.is_empty());
    let _ = out.write_all(warning(words, has_color).as_bytes());
    let _ = out.flush();
}

/// Prints `words`, what a command waits for, to standard error at once, in the
/// place of the last line where a terminal shows one.
fn tell_wait(words: &str) {
    let mut out = std::io::stderr();
    let term = std::env::var_os("TERM");
    let has_last = has_last_line(false, out.is_terminal(), term.as_deref());
    let clears = if has_last { "\r\u{1b}[2K" } else { "" };
    let _ = writeln!(out, "{clears}{words}");
}

/// The line of `words`, in yellow where `has_color` holds.
fn warning(words: &str, has_color: bool) -> String {
    let words = crate::sheet::shown(words);
    if has_color {
        format!("\u{1b}[33m{words}\u{1b}[0m\n")
    } else {
        format!("{words}\n")
    }
}

/// What a command reads of this host, with the store of `drive`, by `ledger`
/// where one is given. With
/// `json` it warns a person of nothing.
fn host(
    build: Build,
    ledger: Option<Arc<dyn Ledger>>,
    offset: Option<UtcOffset>,
    drive: DriveId,
    json: bool,
) -> Host {
    let program = std::env::current_exe();
    let store = DriveStore::of_host(drive.clone(), build.of_store());
    let store = match ledger {
        Some(ledger) => store.by_ledger(ledger),
        None => store,
    };
    let store = if json {
        store
    } else {
        store.telling(Arc::new(tell_wait))
    };
    let store = giving(store);
    let folder = store.run();
    let programs = Programs::new(store.state().map(Path::to_path_buf));
    let timber = OnHost::beside(store.state());
    Host {
        store,
        stdin: Box::new(|| {
            let mut text = String::new();
            std::io::stdin().read_to_string(&mut text).map(|_| text)
        }),
        vars: Vars::of_process(),
        clock: Box::new(commands::now),
        ids: Box::new(commands::new_id),
        keys: Box::new(SshKeygen::default()),
        timber: Box::new(timber),
        run: Box::new(programs),
        offset,
        begin: Box::new(move |yes| {
            let unknown = |error| format!("this program's own file is unknown: {error}");
            let program = program.as_ref().map_err(unknown)?;
            background::begin(program, &drive, folder.as_ref()?, yes)
        }),
        warn: Box::new(move |words| {
            if !json {
                warn(words);
            }
        }),
        width: commands::width(),
    }
}

/// Asks for the work that `asked` names on `drive`, through the `boom` and
/// the `flume` on `PATH`, each through the child call of [`Programs`]. It
/// opens no store.
fn ask(drive: DriveId, asked: &Asked) -> Result<(Answer, Followed), Refused> {
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let state = open::state_folder(var("XDG_STATE_HOME").as_deref(), var("HOME").as_deref());
    let mut asking = Asking {
        drive,
        run: Box::new(Programs::new(state)),
        ids: Box::new(commands::new_id),
    };
    commands::ask::ask(&mut asking, asked)
}

/// Runs a planning run's `step` in the current folder, the place's tree,
/// on the store of the drive that its brief names, with the place's id that
/// flume gives the run.
fn planning(build: Build, step: Step) -> Outcome {
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let state = open::state_folder(var("XDG_STATE_HOME").as_deref(), var("HOME").as_deref());
    let folder = std::env::current_dir()
        .map_err(|error| Refused::Words(format!("no current folder for the run: {error}")))?;
    let mut planning = Planning {
        folder,
        stores: Box::new(move |drive| {
            giving(DriveStore::of_host(drive, build.of_store())).from_source()
        }),
        clock: Box::new(commands::now),
        ids: Box::new(commands::new_id),
        git: PathBuf::from("git"),
        place: variable(FLUME_PLACE_ID),
        run: Box::new(Programs::new(state)),
    };
    runtime()?.block_on(async {
        match step {
            Step::Walk { brief } => commands::planning::walk(&mut planning, &brief).await,
            Step::Find { brief } => commands::planning::find(&mut planning, &brief).await,
            Step::Change { brief } => commands::planning::change(&mut planning, &brief).await,
            Step::Propose { brief } => commands::planning::propose(&mut planning, &brief).await,
        }
    })
}

/// The variable `name` of this process, or none where it is not set.
fn variable(name: &str) -> Option<String> {
    std::env::var_os(name).map(|value| value.to_string_lossy().into_owned())
}

/// Runs `command` with `host`, and says where it read the host's copy of the
/// plan as last read, which a command that only reads does at once where the
/// cloud does not answer.
async fn dispatch(host: &mut Host, json: bool, command: Command) -> Outcome {
    if only_reads(&command) {
        host.store = host.store.clone().at_once();
    }
    if !json && std::io::stdout().is_terminal() {
        tell_not_taken(host).await;
    }
    let outcome = dispatched(host, json, command).await;
    commands::as_read(&host.store, outcome)
}

/// Whether `command` only reads the drive's plan: it writes no act, asks for no
/// signature and starts no work.
fn only_reads(command: &Command) -> bool {
    matches!(
        command,
        Command::Proposals { .. } | Command::Show { .. } | Command::Plan | Command::Status
    )
}

/// Runs `command` with `host`.
async fn dispatched(host: &mut Host, json: bool, command: Command) -> Outcome {
    match command {
        Command::Propose { place, draft } => {
            commands::propose::propose(host, place.as_deref(), draft.as_deref()).await
        }
        Command::Start {
            kind,
            repository,
            words,
            bolt,
            key,
            place,
        } => {
            let session = Session::of(place, variable(FLUME_PLACE_ID), variable(FLUME_PLACE));
            let starting = Starting {
                kind,
                repository,
                words,
                bolt,
                key,
            };
            commands::start::start(host, &session, &starting, &mut screen(json)).await
        }
        Command::Proposals { all } => commands::proposals::proposals(host, all).await,
        Command::Show { named, full } => commands::show::show(host, named.as_deref(), full).await,
        Command::Plan => commands::plan::plan(host).await,
        Command::Approve(Approving {
            bolt: Some(bolt),
            artifact,
            repository,
            key,
            ..
        }) => {
            let approved = commands::approval::approve(
                host,
                &bolt,
                artifact.as_deref(),
                repository.as_deref(),
                key.as_deref(),
            );
            let approved = approved.await?;
            approved.goes_on(host, window(json).as_mut()).await
        }
        Command::Approve(Approving {
            proposal,
            part,
            notes,
            full,
            key,
            ..
        }) => {
            let answering = Answering {
                proposal,
                part,
                notes,
                full,
                key,
            };
            let approved = answer(host, Given::Approve, answering).await?;
            approved.goes_on(host, window(json).as_mut()).await
        }
        Command::SendBack(answering) => answer(host, Given::SendBack, answering)
            .await
            .map(Written::returned),
        Command::Drop(Dropping {
            answering,
            unit,
            bolt,
            repository,
        }) => {
            let work = unit.as_deref().map(Named::Unit);
            let work = work.or(bolt.as_deref().map(Named::Bolt));
            let dropped = match work {
                None => answer(host, Given::Drop, answering).await,
                Some(work) => {
                    let key = answering.key.as_deref();
                    commands::back::drop(host, work, repository.as_deref(), key).await
                }
            };
            dropped.map(Written::returned)
        }
        Command::Status => commands::status::status(host).await,
        Command::Retry {
            unit,
            bolt,
            words,
            repository,
            place,
        } => {
            let session = Session::of(place, variable(FLUME_PLACE_ID), variable(FLUME_PLACE));
            let (repository, words) = (repository.as_deref(), words.as_deref());
            let work = match (&bolt, &unit) {
                (Some(bolt), _) => Named::Bolt(bolt),
                (None, unit) => Named::Unit(unit.as_deref().unwrap_or_default()),
            };
            let asked = commands::back::retry(host, &session, work, repository, words);
            asked.await.map(Written::returned)
        }
        Command::Bolt(OnBolt::Policy {
            bolt,
            policy,
            place,
            repository,
        }) => {
            commands::policy::policy(
                host,
                &bolt,
                policy.into(),
                place.as_deref(),
                repository.as_deref(),
            )
            .await
        }
        Command::Ask { .. } => Err(Refused::Words("an ask opens no store".to_owned())),
        Command::Run {
            recipient,
            follow: false,
            ..
        } => commands::run::run(host, recipient.as_deref()).await,
        Command::Run {
            recipient,
            follow: true,
            for_yes: Some(yes),
        } => {
            let mut quiet = screen_over(std::io::sink(), false, false, ctrl_c());
            commands::follow::follow_for(host, recipient.as_deref(), yes, &mut quiet).await
        }
        Command::Run {
            recipient,
            follow: true,
            for_yes: None,
        } => commands::follow::follow(host, recipient.as_deref(), &mut screen(json)).await,
        Command::GiveHead => Err(Refused::Words(
            "a head is given by a process of its own".to_owned(),
        )),
        Command::Planning(_) => Err(Refused::Words(
            "a planning run's step takes its drive from its brief".to_owned(),
        )),
    }
}

/// Runs a member's answer `given` with its arguments `answering`.
async fn answer(host: &mut Host, given: Given, answering: Answering) -> Result<Written, Refused> {
    commands::answer::answer(
        host,
        given,
        answering.proposal.as_deref(),
        answering.part.as_deref(),
        answering.notes.as_deref(),
        answering.key.as_deref(),
        answering.full,
    )
    .await
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use serde_json::{json, Value};
    use weir_resident::kit::cloud::TOKEN;
    use weir_resident::kit::{self, Setup};

    use super::*;
    use crate::commands::support::{self, id, no_bolt, AT, PLACE};
    use crate::store::cloud::REACHED_IN;
    use crate::store::drive_store::{ASKS, PULL_FOR};
    use crate::store::open::tests::{attach, ROLLWAYS};

    /// The `v2.UnitStarted` of the unit `unit`, as the cloud's broker writes
    /// it.
    fn started(unit: &str, seq: i64) -> Value {
        json!({"unit": unit, "place": PLACE, "branch": "main", "at": AT, "seq": seq})
    }

    /// `rollway show <unit>`, or `rollway plan` where none is given, on the
    /// store of `host`, as the program runs it.
    async fn looked(host: &mut Host, unit: Option<&str>) -> Answer {
        let command = unit.map_or(Command::Plan, |unit| Command::Show {
            named: Some(unit.to_owned()),
            full: false,
        });
        dispatch(host, false, command).await.unwrap()
    }

    /// The host's copy holds two queued units, and the cloud's broker starts
    /// each after: `plan` shows the first as started at its first call, and
    /// `show` the second at its own; neither is as last read (drive-store, "A
    /// unit that the cloud started").
    #[test]
    fn a_read_begins_from_what_the_cloud_holds() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (store, cloud) = support::synced(&kit).await;
            host.store = store;
            let (first, second) = (id(0xc1), id(0xc2));
            let units = [no_bolt(&first, "tidy"), no_bolt(&second, "sweep")];
            support::approved(&host, id(0xa1), &[], &units).await;
            let before = looked(&mut host, None).await;
            assert!(!before.text.contains("started"), "{}", before.text);

            cloud.write("v2.UnitStarted", started(&first, 1));
            let plan = looked(&mut host, None).await;
            assert_eq!(plan.text.matches("started").count(), 1, "{}", plan.text);
            assert_eq!(plan.json.get("as_last_read"), None);

            cloud.write("v2.UnitStarted", started(&second, 2));
            let shown = looked(&mut host, Some(&second)).await;
            assert!(shown.text.contains("started"), "{}", shown.text);
            assert_eq!(shown.json.get("as_last_read"), None);
        });
    }

    /// A cloud that takes the connection and never answers a pull: each read
    /// ends within its bound, answers from the host's copy, and says so in
    /// its first line and its JSON, with since when; so does a refusal, and
    /// a command waits once (drive-store, "A read while the cloud does not
    /// answer").
    #[test]
    fn a_read_while_the_cloud_does_not_answer() {
        assert_eq!(PULL_FOR, Duration::from_secs(10));
        kit::run(Setup::default(), |kit| async move {
            let bound = Duration::from_secs(1);
            let mut host = support::host(&kit, "");
            let (store, cloud) = support::synced(&kit).await;
            host.store = store.clone();
            let unit = id(0xc1);
            support::approved(&host, id(0xa1), &[], &[no_bolt(&unit, "tidy")]).await;
            let since = std::fs::read_to_string(kit.state().join("read/rollway_local")).unwrap();
            cloud.hold_pulls_of(TOKEN);
            cloud.write("v2.UnitStarted", started(&unit, 1));

            host.store = store.pulling(bound);
            let begun = Instant::now();
            let plan = looked(&mut host, None).await;
            let took = begun.elapsed();
            assert!(took >= bound && took < bound * 5, "{took:?}");
            let line = format!(
                "As last read: this host's copy of the plan did not catch up with the cloud \
                 within 1 seconds. It last held all that the cloud holds at {}, ",
                since.trim()
            );
            let first = plan.text.lines().next().unwrap_or_default();
            assert!(first.starts_with(&line), "{first}");
            assert!(first.ends_with("s ago."), "{first}");
            assert!(plan.text.contains("tidy"), "{}", plan.text);
            let read = &plan.json["as_last_read"];
            assert_eq!(read["since"], since.trim());
            let why = read["why"].as_str().unwrap();
            assert!(why.contains("rollway_local has not caught up"), "{why}");

            let begun = Instant::now();
            let named = Some("nothing-of-it".to_owned());
            let command = Command::Show { named, full: false };
            match dispatch(&mut host, false, command).await {
                Err(Refused::NotFound { words, .. }) => {
                    assert!(words.contains(&line), "{words}");
                }
                other => panic!("the show answered {other:?}"),
            }
            assert!(begun.elapsed() < bound, "{:?}", begun.elapsed());
        });
    }

    /// A copy that never caught up on this host says that it did not.
    #[test]
    fn a_first_read_while_the_cloud_does_not_answer() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            support::with_a_silent_cloud(&kit, &mut host);
            let plan = looked(&mut host, None).await;
            let line = plan.text.lines().next().unwrap_or_default();
            assert!(line.contains("the cloud can't be reached now"), "{line}");
            assert!(line.ends_with("never read all that the cloud holds."));
            assert_eq!(plan.json["as_last_read"]["since"], Value::Null);
        });
    }

    /// With no way to the cloud, a command that only reads answers at once
    /// from the copy, and its first line gives how old it is (drive-store, "A
    /// read with no network").
    #[test]
    fn a_read_with_no_network() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (store, _cloud) = support::synced(&kit).await;
            host.store = store;
            let units = [no_bolt(&id(0xc1), "tidy")];
            support::approved(&host, id(0xa1), &[], &units).await;
            let accounts = kit.state().join("accounts");
            attach(&accounts, "a", &[("local", ROLLWAYS)]);

            let begun = Instant::now();
            let plan = looked(&mut host, None).await;
            assert!(begun.elapsed() < REACHED_IN, "{:?}", begun.elapsed());
            let first = plan.text.lines().next().unwrap_or_default();
            let line = "As last read: the cloud can't be reached now. It last held all";
            assert!(first.starts_with(line), "{first}");
            assert!(first.ends_with("s ago."), "{first}");
            assert!(plan.text.contains("tidy"), "{}", plan.text);
            let why = plan.json["as_last_read"]["why"].as_str().unwrap();
            assert!(why.starts_with("no connection to 127.0.0.1:9"), "{why}");
        });
    }

    /// A command that writes waits its whole bound for the cloud, and says so
    /// once while it waits (drive-store, "A command that writes says that it
    /// waits").
    #[test]
    fn a_command_that_writes_says_that_it_waits() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            support::with_a_silent_cloud(&kit, &mut host);
            let told = Arc::new(std::sync::Mutex::new(Vec::new()));
            let kept = Arc::clone(&told);
            let store = host.store.clone();
            let store = store.telling(Arc::new(move |words: &str| {
                kept.lock().unwrap().push(words.to_owned());
            }));
            let begun = tokio::time::Instant::now();
            for _ in 0..2 {
                store.reading(|reading| reading.count()).await.unwrap();
            }
            assert!(begun.elapsed() >= PULL_FOR, "{:?}", begun.elapsed());
            assert_eq!(*told.lock().unwrap(), [ASKS]);
        });
    }

    /// The commands that only read, and some that do not.
    #[test]
    fn the_commands_that_only_read() {
        for (args, reads) in [
            (&["plan"][..], true),
            (&["show"], true),
            (&["proposals"], true),
            (&["status"], true),
            (&["approve"], false),
            (&["drop"], false),
            (&["run"], false),
            (&["propose"], false),
        ] {
            let cli = Cli::try_parse_from(std::iter::once("rollway").chain(args.iter().copied()));
            let cli = cli.unwrap_or_else(|error| panic!("{error}"));
            assert_eq!(only_reads(&cli.command), reads, "{args:?}");
        }
    }

    /// A drive with no cloud waits for no pull, says nothing of one and keeps
    /// no moment (drive-store, "A read of a drive with no cloud").
    #[test]
    fn a_read_of_a_drive_with_no_cloud() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let begun = tokio::time::Instant::now();
            let plan = looked(&mut host, None).await;
            assert!(begun.elapsed() < PULL_FOR, "{:?}", begun.elapsed());
            assert_eq!(plan.json.get("as_last_read"), None);
            assert!(!kit.state().join("read").exists());
        });
    }

    /// Whether `args`, after `rollway`, parse as a command line.
    fn parses(args: &[&str]) -> bool {
        Cli::try_parse_from(std::iter::once("rollway").chain(args.iter().copied())).is_ok()
    }

    /// `approve` takes a proposal, with `--notes` and `--part`, or none, or
    /// `--bolt`, with `--artifact`; `send-back` and `drop` take `--part`;
    /// `bolt policy` takes `--place`. `approve` refuses a proposal and
    /// `--bolt` together, `--artifact` or `--repository` with no `--bolt`,
    /// and `--notes` or `--part` with `--bolt`, and `bolt policy` refuses
    /// `--key`.
    #[test]
    fn approve_takes_a_proposal_or_a_bolt() {
        let commit = "4e1f0a29c0de4e1f0a29c0de4e1f0a29c0de4e1f";
        let place = "0af7651916cd43dd8448eb211c80319c";
        for args in [
            &["approve", "0a1b", "--notes", "Yes."][..],
            &["approve", "0a1b", "--part", "mbr-ada", "--notes", "Yes."],
            &["approve", "0a1b", "--part", "none"],
            &["approve"],
            &["send-back"],
            &["drop"],
            &["show"],
            &["show", "0a1b", "--full"],
            &["approve", "--full"],
            &["run", "--follow", "--recipient", "a/role"],
            &["send-back", "0a1b", "--part", "mbr-ada", "--notes", "No."],
            &["drop", "0a1b", "--part", "none"],
            &[
                "drop",
                "--unit",
                "first",
                "--repository",
                "boomdrivedev/rollway",
            ],
            &[
                "drop",
                "--bolt",
                "the-bolt",
                "--key",
                "/h/.ssh/id_ed25519_sk",
            ],
            &[
                "retry",
                "first",
                "--words",
                "Read the log.",
                "--place",
                place,
            ],
            &[
                "retry",
                "--bolt",
                "the-bolt",
                "--words",
                "The policy is mended.",
            ],
            &["status"],
            &["approve", "--bolt", "the-bolt", "--artifact", commit],
            &["bolt", "policy", "the-bolt", "manual", "--place", place],
        ] {
            assert!(parses(args), "{args:?} does not parse");
        }
        for args in [
            &["approve", "0a1b", "--bolt", "the-bolt"][..],
            &["drop", "0a1b", "--unit", "first"],
            &["drop", "--unit", "first", "--bolt", "the-bolt"],
            &["retry"],
            &["retry", "first", "--bolt", "the-bolt"],
            &["drop", "--repository", "boomdrivedev/rollway"],
            &["approve", "--artifact", commit],
            &["approve", "0a1b", "--artifact", commit],
            &["approve", "--repository", "boomdrivedev/rollway"],
            &["approve", "0a1b", "--repository", "boomdrivedev/rollway"],
            &["approve", "--bolt", "the-bolt", "--notes", "Yes."],
            &["approve", "--bolt", "the-bolt", "--full"],
            &["approve", "--bolt", "the-bolt", "--part", "mbr-ada"],
            &[
                "bolt",
                "policy",
                "the-bolt",
                "manual",
                "--key",
                "/h/.ssh/id_ed25519_sk",
            ],
        ] {
            assert!(!parses(args), "{args:?} parses");
        }
    }

    /// `--for-yes` goes with `--follow` alone, and no help names it.
    #[test]
    fn a_run_for_yes_is_hidden() {
        assert!(parses(&["run", "--follow", "--for-yes", "9"]));
        assert!(!parses(&["run", "--for-yes", "9"]));
        assert!(!parses(&["run", "--follow", "--for-yes"]));
        let mut command = Cli::command();
        let run = command.find_subcommand_mut("run").unwrap();
        let help = run.render_long_help().to_string();
        assert!(
            help.contains("--follow") && !help.contains("for-yes"),
            "{help}"
        );
    }

    /// A warning in yellow and in plain text, each with nothing of its own
    /// words that a terminal obeys.
    #[test]
    fn a_warning_in_yellow() {
        let words = "Nothing\u{1b}[2K runs";
        assert_eq!(warning(words, true), "\u{1b}[33mNothing[2K runs\u{1b}[0m\n");
        assert_eq!(warning(words, false), "Nothing[2K runs\n");
    }

    /// The bytes of the last line in a terminal: a line, the next in its
    /// place, a record that takes its place, and a line that is gone once
    /// the screen is. `--json`, a pipe and a dumb terminal have none.
    #[test]
    fn the_last_line_of_a_terminal() {
        #[derive(Clone, Default)]
        struct Kept(Rc<RefCell<Vec<u8>>>);
        impl Write for Kept {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0.borrow_mut().write(bytes)
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        impl Kept {
            fn taken(&self) -> String {
                String::from_utf8(self.0.take()).unwrap()
            }
        }
        let record = Answer {
            text: "landed    tidy\n".into(),
            json: serde_json::json!({"unit": "tidy"}),
        };
        let kept = Kept::default();
        let stop = || Box::pin(std::future::pending());
        let mut screen = screen_over(kept.clone(), false, true, stop());
        let draw = |screen: &mut Screen, line: &str| {
            screen.last.as_mut().unwrap()(Some(line));
        };
        draw(&mut screen, "at work for 1s");
        let drawn = |line: &str| format!("\r\u{1b}[2K\u{1b}[?7l{line}\u{1b}[?7h");
        assert_eq!(kept.taken(), drawn("at work for 1s"));
        draw(&mut screen, "at work for 2s");
        assert_eq!(kept.taken(), drawn("at work for 2s"));
        screen.says(&record);
        assert_eq!(kept.taken(), "\r\u{1b}[2Klanded    tidy\n");
        screen.says(&record);
        assert_eq!(kept.taken(), "landed    tidy\n");
        draw(&mut screen, "at work");
        kept.taken();
        drop(screen);
        assert_eq!(kept.taken(), "\r\u{1b}[2K");

        let mut plain = screen_over(kept.clone(), true, false, stop());
        assert!(plain.last.is_none());
        plain.says(&record);
        drop(plain);
        assert_eq!(kept.taken(), "{\"unit\":\"tidy\"}\n");

        let xterm = Some(OsStr::new("xterm-256color"));
        assert!(has_last_line(false, true, xterm) && has_last_line(false, true, None));
        assert!(!has_last_line(true, true, xterm), "--json");
        assert!(!has_last_line(false, false, xterm), "no terminal");
        assert!(!has_last_line(false, true, Some(OsStr::new("dumb"))));
    }

    /// `ask` takes a repository, then one claim or more, a folder, and a
    /// kind each time that `--kind` is given; it refuses an ask with no
    /// claim, and one of nothing.
    #[test]
    fn ask_takes_a_repository_and_claims() {
        let repository = "boomdrivedev/trial-repo";
        for args in [
            &["ask", repository, "a-claim"][..],
            &["ask", repository, "a-claim@3a91c0d2e8f4", "another"],
            &["ask", repository, "a-claim", "--folder", "/clones/trial"],
            &[
                "ask",
                repository,
                "a-claim",
                "--no-wait",
                "--recipient",
                "me",
            ],
            &[
                "ask", repository, "a-claim", "--kind", "change", "--kind", "fix",
            ],
        ] {
            assert!(parses(args), "{args:?} does not parse");
        }
        for args in [
            &["ask", repository][..],
            &["ask", repository, "--kind", "change"],
            &["ask"],
        ] {
            assert!(!parses(args), "{args:?} parses");
        }
    }

    /// `start` takes a kind, a repository and the words in one argument,
    /// with a bolt, a key and a place; it refuses a start that leaves one
    /// of the three out, and words that are not in one argument.
    #[test]
    fn start_takes_a_kind_a_repository_and_words() {
        let place = "0af7651916cd43dd8448eb211c80319c";
        let given = ["start", "acme/polish", "boomdrivedev/rollway", "Fix it"];
        for more in [
            &[][..],
            &["--bolt", "the-bolt"],
            &["--key", "/h/.ssh/id_ed25519_sk"],
            &["--place", place, "--json", "--drive", "d1"],
        ] {
            let args = [&given[..], more].concat();
            assert!(parses(&args), "{args:?} does not parse");
        }
        for args in [&given[..1], &given[..2], &given[..3]] {
            assert!(!parses(args), "{args:?} parses");
        }
        assert!(!parses(&[&given[..], &["now"]].concat()));
    }
}

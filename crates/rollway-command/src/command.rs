//! Rollway's command line, which the program `rollway` runs on each host
//! (rollway-is-the-familys-planning-tool-and-keeps-the-plan-alone). It
//! parses the command line and runs one command, on a runtime of its own,
//! with what it reads from this host. Each text that a person reads is a page
//! of the family's look, printed through the one [`weir_terminal::Screen`] of
//! this process, and the last line of a command that waits is that screen's
//! live line. JSON goes to the standard output past it, since a page would
//! break it.
//!
//! In a terminal an approval goes on with the lines of the run that takes it
//! up. The resident starts that run, as its child: this same program, `run --follow`
//! with the hidden `--for-host` ([`crate::background`]). A command starts none.

use std::cell::RefCell;
use std::future::Future;
use std::io::{IsTerminal as _, Read as _, Write};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::Arc;

use crate::background;
use crate::commands::amendments;
use crate::commands::answer::{Answering as Given, ToAnswer};
use crate::commands::ask::{Asked, Asking};
use crate::commands::back::Named;
use crate::commands::follow::{Followed, Head, Last, Screen};
use crate::commands::milestone::{Described, Typed};
use crate::commands::planning::{Planning, FLUME_PLACE_ID};
use crate::commands::record::Scroll;
use crate::commands::start::{Session, Starting, FLUME_PLACE};
use crate::commands::watch::Written;
use crate::commands::{self, plain_look, printed_on, Answer, Host, Outcome, Refused, Stdout, Vars};
use crate::drive::{self, Taken, ROLLWAY_DRIVE};
use crate::ledger::Ledger;
use crate::new_work::{self, AskNewWork};
use crate::programs::Programs;
use crate::resident;
use crate::resident::start::OfProcess;
use crate::sign::SshKeygen;
use crate::store::drive_store::Tells;
use crate::store::reach::{Reaching, Way};
use crate::store::{open, DriveStore};
use crate::timber::OnHost;
use clap::{
    ArgGroup, Args, CommandFactory as _, FromArgMatches as _, Parser, Subcommand, ValueEnum,
};
use rollway_rules::changing::Place;
use rollway_rules::reach::Part;
use rollway_rules::Policy;
use time::UtcOffset;
use weir_resident::store::DriveId;
use weir_terminal::{Look, Page, Weight, Words};

use crate::version::{self, Build};

/// Rollway, the family's planning tool: a drive's plan, and the proposals
/// that change it.
#[derive(Parser)]
#[command(name = "rollway", version)]
struct Cli {
    /// The drive, by its id or its name, else ROLLWAY_DRIVE, else the one
    /// that keeps the repository of this folder, else the computer's default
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
        /// How early flume gives the planning run an agent, the higher
        /// number first, else as flume orders a launch that names none
        #[arg(long, allow_negative_numbers = true)]
        priority: Option<i64>,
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
    /// The sheet of one proposal, with how to approve it, send it back or
    /// drop it; or one unit whole: what it is part of, and what waits on you
    /// there with the command that answers it
    Show {
        /// The proposal, by its id or a prefix of it, or the unit, by its
        /// id, its name, a prefix of its id, its title or the start of its
        /// title, else the proposal that waits
        #[arg(value_name = "PROPOSAL OR UNIT")]
        named: Option<String>,
        /// Every word of a proposal, as it was and as it is now where it
        /// changes, with each version, id, owner, part and change. A unit's
        /// answer always gives them
        #[arg(long)]
        full: bool,
    },
    /// Your plan at a glance: how much is done, what waits on you with the
    /// command that answers it, and each repository's units by title. A
    /// program reads --json, which gives every bolt and unit whole
    Plan {
        /// The units that are done, and where each landed. It changes
        /// nothing with --json
        #[arg(long)]
        done: bool,
    },
    /// Approve one part of a waiting proposal, with --only some of its bolts,
    /// or with --bolt one head of a bolt, signed by your key. It prints the
    /// sheet first, and Ctrl-C before the touch of the key changes nothing
    Approve(Approving),
    /// Send one part of a waiting proposal back, signed by your key
    SendBack(Answering),
    /// Drop one part of a waiting proposal, or with --unit or --bolt work of
    /// the plan that came back or never started, signed by your key
    Drop(Dropping),
    /// What needs you, each unit and bolt that came back with how it
    /// ended and the commands that answer it, then what runs and what is to start
    Status,
    /// The drive's milestones: the open ones in their order, then the reached
    /// ones, each with its targets, which of them are met, and why the others
    /// are not or are not known
    Milestones,
    /// Make, change, order or drop the drive's milestones, or end a target in
    /// words, signed once by your key. An agent's session signs none
    #[command(subcommand)]
    Milestone(OnMilestone),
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
    /// One pass over a drive with no cloud: record the end of each unit's
    /// launch from flume's store, put the start of each unit whose turn has
    /// come into the plan, and ask flume to run it
    Run {
        /// The recipient of each place's ends, a terminal's session or a
        /// role's address, else the one that flume finds, else rollway. With
        /// --follow it changes nothing, since that launches nothing
        #[arg(long)]
        recipient: Option<String>,
        /// How early flume gives each place an agent, the higher number
        /// first, else as flume orders a launch that names none. With --follow
        /// it changes nothing, since that launches nothing
        #[arg(long, allow_negative_numbers = true)]
        priority: Option<i64>,
        /// Show the work and make no pass: each change of a unit under its
        /// title, as the run that `rollway host` started says it, until that run
        /// ends. Where none is at work, it waits for one that is due, or says why
        /// nothing runs. A program reads --json, which gives each change as one
        /// object on a line
        #[arg(long)]
        follow: bool,
        /// The run that `rollway host` starts as its child: where another run is
        /// at work it ends at once, and it prints nothing but why it is refused
        #[arg(long, hide = true, requires = "follow")]
        for_host: bool,
    },
    /// Keep running, and go on with the approved work of each drive of this
    /// computer that no cloud leads: it alone starts the run of a drive, at
    /// once after a yes, and once a minute where something is due and no run
    /// is at work. The computer's service starts
    /// it at your sign-in, and where no service does, the first command that
    /// changes something, whose resident ends again once it is idle. A newer
    /// command has an older one end, and a signal ends each
    Host {
        /// For a service that starts `rollway host` again each time it ends: this one
        /// then takes the place of one that a command started, does not end for having
        /// nothing to do, and no command starts another beside it
        #[arg(long)]
        managed: bool,
        /// The resident that a command starts by itself, in a session of its own
        #[arg(long, hide = true, conflicts_with = "managed")]
        apart: bool,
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

/// The acts on the milestones.
#[derive(Subcommand)]
enum OnMilestone {
    /// Make and change milestones as one file asks, all of it by one signature
    Make {
        /// The TOML file, with each [[milestones]] to make and each [[changes]]
        /// of one that stands
        file: PathBuf,
        /// Your private key file, else the key that timber names on this
        /// computer
        #[arg(long)]
        key: Option<PathBuf>,
    },
    /// Give a milestone another name, another sentence or other targets
    Describe(Describing),
    /// Put a milestone in another place of the drive's order
    Move(Moving),
    /// Drop a milestone
    Drop {
        /// The milestone, by its name or its id
        milestone: String,
        /// Your private key file, else the key that timber names on this
        /// computer
        #[arg(long)]
        key: Option<PathBuf>,
    },
    /// End a target in words that names you as the member who ends it
    End {
        /// The milestone, by its name or its id
        milestone: String,
        /// The target's sentence or the start of it, else the one that is open
        words: Option<String>,
        /// What you add to it
        #[arg(long)]
        says: Option<String>,
        /// Your private key file, else the key that timber names on this
        /// computer
        #[arg(long)]
        key: Option<PathBuf>,
    },
}

/// What a milestone is given from now on, one part of it or more.
#[derive(Args)]
#[command(group(ArgGroup::new("described").args(["name", "says", "targets"]).required(true).multiple(true)))]
struct Describing {
    /// The milestone, by its name or its id
    milestone: String,
    /// Its name from now on
    #[arg(long)]
    name: Option<String>,
    /// Its sentence from now on
    #[arg(long)]
    says: Option<String>,
    /// A TOML file with its whole list of targets from now on, under `targets`
    #[arg(long, value_name = "FILE")]
    targets: Option<PathBuf>,
    /// Your private key file, else the key that timber names on this
    /// computer
    #[arg(long)]
    key: Option<PathBuf>,
}

/// Where a milestone stands from now on.
#[derive(Args)]
#[command(group(ArgGroup::new("place").args(["after", "first"]).required(true)))]
struct Moving {
    /// The milestone, by its name or its id
    milestone: String,
    /// The milestone that it stands after, by its name or its id
    #[arg(long, value_name = "MILESTONE")]
    after: Option<String>,
    /// First in the order
    #[arg(long)]
    first: bool,
    /// Your private key file, else the key that timber names on this
    /// computer
    #[arg(long)]
    key: Option<PathBuf>,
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
    /// Approve this bolt alone, by its name as the sheet gives it, and leave
    /// the rest waiting. Give it once for each bolt. A bolt becomes work once
    /// each part that it is in has a yes for it
    #[arg(long, value_name = "BOLT", conflicts_with = "bolt")]
    only: Vec<String>,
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
    /// else the commit at which the bolt's branch stands now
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
/// build is `build`, prints its answer, and gives the code to exit with. Its commands
/// start the resident, and have an older one end, where it `keeps_a_resident`.
pub fn main(build: Build, keeps_a_resident: bool) -> ExitCode {
    started(Program {
        build,
        ledger: None,
        keeps_a_resident,
    })
}

/// [`main`], whose stores count each member's act by `ledger` and not by
/// the drive's own: a test's program, which has no drive with a ledger.
pub fn main_by_ledger(build: Build, keeps_a_resident: bool, ledger: Arc<dyn Ledger>) -> ExitCode {
    started(Program {
        build,
        ledger: Some(ledger),
        keeps_a_resident,
    })
}

/// What the program hands its command line.
#[derive(Clone)]
struct Program {
    build: Build,
    /// The ledger of its stores, or none for each drive's own.
    ledger: Option<Arc<dyn Ledger>>,
    /// Whether its commands start the resident and have an older one end.
    keeps_a_resident: bool,
}

impl Program {
    /// `store`, whose first opening goes the way of a command of `part` to the resident,
    /// which tells the person by `tells`.
    fn reaching(&self, store: DriveStore, part: Part, tells: Option<Tells>) -> DriveStore {
        if !self.keeps_a_resident {
            return store;
        }
        let (Ok(program), Some(state)) = (std::env::current_exe(), store.state()) else {
            return store;
        };
        let state = state.to_path_buf();
        let version = version::installed(&program);
        let way = Way::of(Reaching {
            state: state.clone(),
            version: version.map_or_else(String::new, |version| version.to_string()),
            part,
            starts: Arc::new(OfProcess { program, state }),
            clock: Arc::new(commands::now),
            tells,
        });
        store.by_way(way)
    }
}

/// What `command` can do with a drive's plan.
fn part_of(command: &Command) -> Part {
    match command {
        Command::Run { for_host: true, .. } | Command::GiveHead | Command::Host { .. } => Part::Own,
        Command::Planning(step) => part_of_step(step),
        command if only_reads(command) => Part::Reads,
        _ => Part::Changes,
    }
}

/// The same of the step `step` of a planning run.
fn part_of_step(step: &Step) -> Part {
    match step {
        Step::Walk { .. } | Step::Find { .. } => Part::Reads,
        Step::Change { .. } | Step::Propose { .. } => Part::Changes,
    }
}

fn started(program: Program) -> ExitCode {
    // The system gives it only while the process has one thread.
    let offset = UtcOffset::current_local_offset().ok();
    let installed = std::env::current_exe()
        .ok()
        .and_then(|executable| version::installed(&executable));
    let cli = arguments(version::line(program.build, installed.as_ref()));
    let follows = matches!(
        cli.command,
        Command::Run { follow: true, .. } | Command::Start { .. }
    );
    let lines = cli.json && follows;
    let gives_head = matches!(cli.command, Command::GiveHead);
    if gives_head || matches!(cli.command, Command::Host { apart: true, .. }) {
        background::leaves_the_terminal();
    }
    let is_for_host = matches!(cli.command, Command::Run { for_host: true, .. });
    let terminal = terminal();
    let (named, outcome) = run(
        &program,
        offset,
        &terminal,
        cli.drive.as_deref(),
        cli.json || is_for_host,
        cli.command,
    );
    let printed = printed_on(&outcome, cli.json, named.as_ref());
    if gives_head {
        // A head that was not taken is in the drive's folder of them.
        return ExitCode::from(printed.exit);
    }
    if is_for_host {
        let _ = std::io::stderr().write_all(commands::refusal_line(&outcome).as_bytes());
        return ExitCode::from(printed.exit);
    }
    match printed.stdout {
        Stdout::Pages(pages) => show(&terminal, &pages),
        Stdout::Json(mut text) => {
            if lines {
                // Each value that a follow prints is one line, its last too.
                let value: Option<serde_json::Value> = serde_json::from_str(&text).ok();
                text = value.map_or(text, |value| format!("{value}\n"));
            }
            let _ = std::io::stdout().write_all(text.as_bytes());
        }
    }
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
/// that `drive`, else `ROLLWAY_DRIVE`, names, else of its folder's
/// repository, else the computer's default
/// (rollway-takes-the-named-drive-else-its-repositorys-else-the-default),
/// refused before any store is made where there is none. It gives the drive
/// beside the outcome where the command named it. A planning run's step takes
/// its drive from its brief alone, and the resident takes none, as it keeps each.
fn run(
    program: &Program,
    offset: Option<UtcOffset>,
    terminal: &Terminal,
    drive: Option<&str>,
    json: bool,
    command: Command,
) -> (Option<DriveId>, Outcome) {
    let command = match command {
        Command::Planning(step) => return (None, planning(program, step)),
        Command::Host { managed, .. } => {
            let ledger = program.ledger.clone();
            return (None, resident(program.build, ledger, drive, managed));
        }
        command => command,
    };
    match taken(drive) {
        Ok(taken) => {
            let named = taken.named().cloned();
            let outcome = run_on(program, offset, terminal, taken, json, command);
            (named, outcome)
        }
        Err(refused) => (None, Err(refused)),
    }
}

/// The drive that a command takes by this process's variables and folder,
/// where `drive` is what `--drive` gives.
fn taken(drive: Option<&str>) -> Result<Taken, Refused> {
    let variable = variable(ROLLWAY_DRIVE);
    drive::take(&host_folder()?, drive, variable.as_deref(), || {
        drive::repository(&programs())
    })
}

/// The folder of this computer's `host.toml` files.
fn host_folder() -> Result<PathBuf, Refused> {
    let vars = Vars::of_process();
    open::host_folder(vars.xdg_config_home.as_deref(), vars.home.as_deref()).ok_or_else(|| {
        Refused::Words(
            "the folder of this computer's host.toml is unknown: neither XDG_CONFIG_HOME nor HOME names a folder"
                .to_owned(),
        )
    })
}

/// The child call of this process where no drive's store gives it.
fn programs() -> Programs {
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let state = open::state_folder(var("XDG_STATE_HOME").as_deref(), var("HOME").as_deref());
    Programs::new(state)
}

/// Runs `command`, which is no step of a planning run, on the store of the
/// drive that it took, `taken`.
fn run_on(
    program: &Program,
    offset: Option<UtcOffset>,
    terminal: &Terminal,
    taken: Taken,
    json: bool,
    command: Command,
) -> Outcome {
    let part = part_of(&command);
    let command = match command {
        Command::Ask {
            repository,
            claims,
            folder,
            kinds,
            recipient,
            priority,
            no_wait,
        } => {
            let asked = Asked {
                repository,
                claims,
                folder,
                kinds,
                recipient,
                priority,
            };
            let runtime = runtime()?;
            let drive = taken.drive.clone();
            let mut host = host(program, part, offset, terminal, taken, json)?;
            let new_work = host.asks_new_work();
            let refused = |repository: &str| {
                let amended = amendments::asked_in(&host.store, &*host.run, repository);
                runtime.block_on(amended)
            };
            let (mut answer, planning) = ask(drive, &asked, new_work, refused)?;
            return runtime.block_on(async {
                commands::taken::told(&host, &mut answer, &planning).await;
                if json || no_wait {
                    return commands::as_read(&host.store, Ok(answer));
                }
                show(terminal, &answer.pages);
                let mut screen = screen(terminal, offset, false);
                let outcome = commands::ask::wait(&mut host, &mut screen, &planning).await;
                commands::as_read(&host.store, outcome)
            });
        }
        Command::GiveHead => return give_head(program.build, taken),
        command => command,
    };
    let runtime = runtime()?;
    let mut host = host(program, part, offset, terminal, taken, json)?;
    let outcome = runtime.block_on(dispatch(&mut host, terminal, json, command));
    // A look for the cloud's address can go on in a thread of its own long
    // after the store is shut, and the answer waits for none.
    runtime.shutdown_background();
    outcome
}

/// Gives timber the head of the store of the drive `taken`, in the process
/// that a write started for it.
fn give_head(build: Build, taken: Taken) -> Outcome {
    let store = DriveStore::of_host(taken, build.of_store());
    let timber = OnHost::beside(store.state());
    let given = runtime()?.block_on(crate::heads::give(&store, &timber, commands::now));
    given.map_err(Refused::Words)?;
    Ok(Answer::new(Page::new(), serde_json::Value::Null))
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
/// what they signed. A program that reads the answer finds it in the JSON. In
/// front of `rollway status`, `is_status`, it says nothing and counts as told,
/// since the status says it in its own first lines.
pub(crate) async fn tell_not_taken(host: &Host, is_status: bool) {
    let untold = crate::heads::untold(&host.store).await;
    let Some(line) = untold.filter(|_| !is_status) else {
        return;
    };
    let words = Words::new(Weight::Bold, crate::sheet::shown(&line.words));
    let mut page = crate::pages::one(words);
    if let Some(command) = line.command {
        page.push(crate::pages::command("", command));
    }
    (host.warn)(&page);
}

/// The one screen of this process, which prints each page and holds the live
/// line, as each part of a command reaches it.
type Terminal = Rc<RefCell<weir_terminal::Screen>>;

/// This process's screen, by its variables `NO_COLOR` and `TERM`.
fn terminal() -> Terminal {
    let var = |name: &str| std::env::var_os(name);
    let screen = weir_terminal::Screen::new(var("NO_COLOR"), var("TERM"));
    Rc::new(RefCell::new(screen))
}

/// Prints `pages` on `terminal`. A closed pipe is no fault of the command.
fn show(terminal: &Terminal, pages: &[Page]) {
    for page in pages {
        let _ = terminal.borrow_mut().print(page);
    }
}

/// Whether `look` has color: a page in it is not the plain one.
fn has_color(look: &Look) -> bool {
    let mut page = Page::new();
    page.push(Words::new(Weight::Bold, "words"));
    page.render(look) != page.render(&plain_look())
}

/// Where a command says its records as it goes, on `terminal` or with `json`
/// each as a line of JSON, and whose Ctrl-C stops the command's waiting. It has
/// the look's live line where it prints pages in color and the standard error,
/// on which that line stands, is a terminal too. A program that the command
/// runs is in a process group of its own, so the Ctrl-C ends none.
///
/// In a terminal with color each record is drawn under its unit's title, with
/// the time of day at `offset`; elsewhere it is one part, which begins with its
/// first word and which the look wraps at its width.
fn screen(terminal: &Terminal, offset: Option<UtcOffset>, json: bool) -> Screen {
    let is_colored = !json && has_color(&terminal.borrow().look());
    let has_last = is_colored && std::io::stderr().is_terminal();
    let (says, draws) = (Rc::clone(terminal), Rc::clone(terminal));
    let heads = Rc::clone(terminal);
    let head = is_colored
        .then(|| -> Head { Box::new(move |page| show(&heads, std::slice::from_ref(page))) });
    let mut scroll = is_colored.then(|| Scroll::at(offset));
    let last = has_last.then(|| -> Last {
        Box::new(move |line| {
            let mut terminal = draws.borrow_mut();
            match line {
                Some(line) => terminal.live(&line.line(), line.time),
                None => terminal.end_live(),
            }
        })
    });
    Screen {
        say: Box::new(move |answer| {
            if json {
                let mut out = std::io::stdout();
                let _ = writeln!(out, "{}", answer.json).and_then(|()| out.flush());
            } else if let (Some(scroll), Some(record)) = (&mut scroll, &answer.record) {
                show(&says, &[scroll.page(record)]);
            } else {
                show(&says, &answer.pages);
            }
        }),
        head,
        last,
        lines: None,
        news: None,
        stop: ctrl_c(),
    }
}

/// The screen on which an approval goes on with its work, or none where it
/// returns: it goes on where it prints text to a terminal.
fn window(terminal: &Terminal, offset: Option<UtcOffset>, json: bool) -> Option<Screen> {
    let is_window = !json && std::io::stdout().is_terminal();
    is_window.then(|| screen(terminal, offset, false))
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

/// The screen of the resident's run, which nobody sees.
fn unseen() -> Screen {
    Screen {
        say: Box::new(|_| ()),
        head: None,
        last: None,
        lines: None,
        news: None,
        stop: ctrl_c(),
    }
}

/// A runtime for one command.
fn runtime() -> Result<tokio::runtime::Runtime, Refused> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| Refused::Words(format!("no runtime for the command: {error}")))
}

/// Prints `words`, what a command waits for, to standard error at once, in the
/// place of the live line where a terminal shows one.
fn tell_wait(words: &str) {
    let mut out = std::io::stderr();
    let is_dumb = std::env::var_os("TERM").is_none_or(|term| term.is_empty() || term == "dumb");
    let has_live = out.is_terminal() && !is_dumb;
    let clears = if has_live { "\r\u{1b}[2K" } else { "" };
    let _ = writeln!(out, "{clears}{words}");
}

/// What a command reads of this host, with the store of the drive that it took,
/// `taken`, for a command of `part`. With `json` it warns a person of nothing.
fn host(
    of: &Program,
    part: Part,
    offset: Option<UtcOffset>,
    terminal: &Terminal,
    taken: Taken,
    json: bool,
) -> Result<Host, Refused> {
    let warns = Rc::clone(terminal);
    // A file that takes the standard error holds no code.
    let look = terminal.borrow().look();
    let tells = if std::io::stderr().is_terminal() {
        look
    } else {
        plain_look()
    };
    let store = DriveStore::of_host(taken, of.build.of_store());
    let told: Option<Tells> = (!json).then(|| Arc::new(tell_wait) as Tells);
    let store = of.reaching(store, part, told.clone());
    let store = match of.ledger.clone() {
        Some(ledger) => store.by_ledger(ledger),
        None => store,
    };
    let store = match told {
        Some(tells) => store.telling(tells),
        None => store,
    };
    let store = giving(store);
    let wakes = store.clone();
    let programs = Programs::new(store.state().map(Path::to_path_buf));
    let timber = OnHost::beside(store.state());
    Ok(Host {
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
        new_work: new_work::of_computer(host_folder()?),
        wakes: Box::new(move || {
            let store = wakes.clone();
            Box::pin(async move { store.wakes().await })
        }),
        priority: None,
        warn: Box::new(move |page| {
            if !json {
                show(&warns, std::slice::from_ref(page));
            }
        }),
        look,
        tells,
    })
}

/// Asks for the work that `asked` names on `drive`, through the `boom` and
/// the `flume` on `PATH`, each through the child call of [`Programs`], where
/// `refused` gives the amendments of a repository's units, and `new_work` says
/// whether new work may start.
fn ask(
    drive: DriveId,
    asked: &Asked,
    new_work: AskNewWork,
    refused: impl Fn(&str) -> Result<commands::ask::Amendments, String>,
) -> Result<(Answer, Followed), Refused> {
    let mut asking = Asking {
        drive,
        run: Box::new(programs()),
        ids: Box::new(commands::new_id),
        new_work,
        refused: Box::new(refused),
    };
    commands::ask::ask(&mut asking, asked)
}

/// Runs a planning run's `step` in the current folder, the place's tree,
/// on the store of the drive that its brief names, with the place's id that
/// flume gives the run.
fn planning(program: &Program, step: Step) -> Outcome {
    let part = part_of_step(&step);
    // The run's stores live in its host, and so does what they are made by.
    let program = program.clone();
    let folder = std::env::current_dir()
        .map_err(|error| Refused::Words(format!("no current folder for the run: {error}")))?;
    let mut planning = Planning {
        folder,
        stores: Box::new(move |drive| {
            let taken = drive::of_brief(&host_folder()?, &drive)?;
            let store = DriveStore::of_host(taken, program.build.of_store());
            let store = program.reaching(store, part, Some(Arc::new(tell_wait)));
            Ok(giving(store).from_source())
        }),
        clock: Box::new(commands::now),
        ids: Box::new(commands::new_id),
        git: PathBuf::from("git"),
        place: variable(FLUME_PLACE_ID),
        run: Box::new(programs()),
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

/// Runs the resident `rollway host` until a signal ends it. It takes no drive, so
/// `drive`, what `--drive` gives, is refused, and `ROLLWAY_DRIVE` is not read. A service
/// keeps one that is `managed`.
fn resident(
    build: Build,
    ledger: Option<Arc<dyn Ledger>>,
    drive: Option<&str>,
    managed: bool,
) -> Outcome {
    if drive.is_some() {
        return Err(Refused::InvalidInput(
            "`rollway host` keeps each drive of this computer, so it takes no --drive".to_owned(),
        ));
    }
    let vars = Vars::of_process();
    let state = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from);
    let state = open::state_folder(state.as_deref(), vars.home.as_deref()).ok_or_else(|| {
        Refused::Words(
            "Rollway's state folder is unknown: neither XDG_STATE_HOME nor HOME names a folder"
                .to_owned(),
        )
    })?;
    let program = std::env::current_exe()
        .map_err(|error| Refused::Words(format!("the program does not read: {error}")))?;
    let configuration = host_folder()?;
    let host = resident::Host {
        state,
        new_work: new_work::of_computer(configuration.clone()),
        configuration,
        stores: Arc::new(move |drive, halt| {
            let store = DriveStore::of_resident(drive.clone(), build.of_store(), halt);
            match &ledger {
                Some(ledger) => store.by_ledger(ledger.clone()),
                None => store,
            }
        }),
        version: version::installed(&program).map(|version| version.to_string()),
        managed,
        build,
        program,
        flume: Arc::new(|| {
            crate::flume::host_socket(|name| std::env::var_os(name).map(PathBuf::from))
        }),
    };
    host.runs().map_err(Refused::Words)?;
    Ok(Answer {
        pages: Vec::new(),
        json: serde_json::json!({"done": true}),
        record: None,
    })
}

/// The variable `name` of this process, or none where it is not set.
fn variable(name: &str) -> Option<String> {
    std::env::var_os(name).map(|value| value.to_string_lossy().into_owned())
}

/// Runs `command` with `host`, and says where it read the host's copy of the
/// plan as last read, which a command that only reads does at once where the
/// cloud does not answer.
async fn dispatch(host: &mut Host, terminal: &Terminal, json: bool, command: Command) -> Outcome {
    if only_reads(&command) {
        host.store = host.store.clone().at_once();
    }
    if !json && std::io::stdout().is_terminal() {
        tell_not_taken(host, matches!(command, Command::Status)).await;
    }
    let outcome = dispatched(host, terminal, json, command).await;
    commands::as_read(&host.store, outcome)
}

/// Whether `command` only reads the drive's plan: it writes no act, asks for no
/// signature and starts no work.
fn only_reads(command: &Command) -> bool {
    matches!(
        command,
        Command::Proposals { .. }
            | Command::Show { .. }
            | Command::Plan { .. }
            | Command::Status
            | Command::Milestones
            | Command::Run {
                follow: true,
                for_host: false,
                ..
            }
    )
}

/// Runs `command` with `host`.
async fn dispatched(host: &mut Host, terminal: &Terminal, json: bool, command: Command) -> Outcome {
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
            {
                let mut screen = screen(terminal, host.offset, json);
                commands::start::start(host, &session, &starting, &mut screen).await
            }
        }
        Command::Proposals { all } => commands::proposals::proposals(host, all).await,
        Command::Show { named, full } => commands::show::show(host, named.as_deref(), full).await,
        Command::Plan { done } => commands::plan::plan(host, done).await,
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
            approved
                .goes_on(host, window(terminal, host.offset, json).as_mut())
                .await
        }
        Command::Approve(Approving {
            proposal,
            part,
            only,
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
            let approved = answer(host, Given::Approve, &only, answering).await?;
            approved
                .goes_on(host, window(terminal, host.offset, json).as_mut())
                .await
        }
        Command::SendBack(answering) => answer(host, Given::SendBack, &[], answering)
            .await
            .map(|written| written.returned(host)),
        Command::Drop(Dropping {
            answering,
            unit,
            bolt,
            repository,
        }) => {
            let work = unit.as_deref().map(Named::Unit);
            let work = work.or(bolt.as_deref().map(Named::Bolt));
            let dropped = match work {
                None => answer(host, Given::Drop, &[], answering).await,
                Some(work) => {
                    let key = answering.key.as_deref();
                    commands::back::drop(host, work, repository.as_deref(), key).await
                }
            };
            dropped.map(|written| written.returned(host))
        }
        Command::Status => commands::status::status(host).await,
        Command::Milestones => commands::milestones::milestones(host).await,
        Command::Milestone(act) => milestone(host, act).await,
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
            asked.await.map(|written| written.returned(host))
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
            priority,
            follow: false,
            ..
        } => {
            host.priority = priority;
            commands::run::run(host, recipient.as_deref()).await
        }
        Command::Run {
            recipient,
            priority,
            follow: true,
            for_host: true,
        } => {
            host.priority = priority;
            commands::follow::follow_for_host(host, recipient.as_deref(), &mut unseen()).await
        }
        Command::Run {
            recipient,
            priority,
            follow: true,
            for_host: false,
        } => {
            host.priority = priority;
            let mut screen = screen(terminal, host.offset, json);
            commands::watch::follow(host, recipient.as_deref(), &mut screen).await
        }
        Command::GiveHead => Err(Refused::Words(
            "a head is given by a process of its own".to_owned(),
        )),
        Command::Planning(_) => Err(Refused::Words(
            "a planning run's step takes its drive from its brief".to_owned(),
        )),
        Command::Host { .. } => Err(Refused::Words(
            "the resident keeps each drive, and takes none".to_owned(),
        )),
    }
}

/// Runs `act` on the milestones, as this process's own arguments ask for it.
async fn milestone(host: &mut Host, act: OnMilestone) -> Outcome {
    let session = Session::of(None, variable(FLUME_PLACE_ID), variable(FLUME_PLACE));
    let typed = std::env::args_os().skip(1);
    let typed = Typed::of(session, typed.map(|one| one.to_string_lossy().into_owned()));
    match act {
        OnMilestone::Make { file, key } => {
            commands::milestone::make(host, &typed, &file, key.as_deref()).await
        }
        OnMilestone::Describe(Describing {
            milestone,
            name,
            says,
            targets,
            key,
        }) => {
            let described = Described {
                name: name.as_deref(),
                says: says.as_deref(),
                targets: targets.as_deref(),
            };
            commands::milestone::describe(host, &typed, &milestone, described, key.as_deref()).await
        }
        OnMilestone::Move(Moving {
            milestone,
            after,
            key,
            ..
        }) => {
            let place = after.map_or(Place::First, Place::After);
            commands::milestone::move_to(host, &typed, &milestone, place, key.as_deref()).await
        }
        OnMilestone::Drop { milestone, key } => {
            commands::milestone::drop_one(host, &typed, &milestone, key.as_deref()).await
        }
        OnMilestone::End {
            milestone,
            words,
            says,
            key,
        } => {
            let (words, says) = (words.as_deref(), says.as_deref());
            commands::milestone::end(host, &typed, &milestone, words, says, key.as_deref()).await
        }
    }
}

/// Runs a member's answer `given` with its arguments `answering`, an approval for the
/// bolts `only` alone where it names any.
async fn answer(
    host: &mut Host,
    given: Given,
    only: &[String],
    answering: Answering,
) -> Result<Written, Refused> {
    let asked = ToAnswer {
        answering: given,
        proposal: answering.proposal.as_deref(),
        part: answering.part.as_deref(),
        only,
        notes: answering.notes.as_deref(),
        key: answering.key.as_deref(),
        full: answering.full,
    };
    commands::answer::answer(host, &asked).await
}

/// Whether the command line takes the arguments of `line`.
#[cfg(test)]
pub(crate) fn takes(line: &str) -> bool {
    Cli::try_parse_from(line.split_whitespace()).is_ok()
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use serde_json::{json, Value};
    use weir_resident::kit::cloud::TOKEN;
    use weir_resident::kit::{self, Setup};

    use super::*;
    use crate::commands::support::flat;
    use crate::commands::support::{self, id, no_bolt, AT, PLACE};
    use crate::store::cloud::{REACHED_IN, USUALLY_IN};
    use crate::store::drive_store::{Reached, ASKS, PULL_FOR};
    use crate::store::open::tests::{attach, ROLLWAYS};

    /// The `v1.UnitStarted` of the unit `unit`, as the cloud's broker writes
    /// it.
    fn started(unit: &str, seq: i64) -> Value {
        json!({"unit": unit, "place": PLACE, "branch": "main", "at": AT, "seq": seq})
    }

    /// The part of each command, whose lists name each of `Command` and of `Step`: one
    /// that is added fails to build until it is here.
    #[test]
    fn each_command_has_its_part() {
        use Part::{Changes, Own, Reads};
        fn of(command: &Command) -> Part {
            match command {
                Command::Proposals { .. }
                | Command::Show { .. }
                | Command::Plan { .. }
                | Command::Status
                | Command::Milestones => Reads,
                Command::Propose { .. }
                | Command::Ask { .. }
                | Command::Start { .. }
                | Command::Approve(_)
                | Command::SendBack(_)
                | Command::Drop(_)
                | Command::Retry { .. }
                | Command::Milestone(
                    OnMilestone::Make { .. }
                    | OnMilestone::Describe(_)
                    | OnMilestone::Move(_)
                    | OnMilestone::Drop { .. }
                    | OnMilestone::End { .. },
                )
                | Command::Bolt(OnBolt::Policy { .. }) => Changes,
                Command::Run {
                    follow, for_host, ..
                } => match (follow, for_host) {
                    (_, true) => Own,
                    (true, false) => Reads,
                    (false, false) => Changes,
                },
                Command::Host { .. } | Command::GiveHead => Own,
                Command::Planning(step) => match step {
                    Step::Walk { .. } | Step::Find { .. } => Reads,
                    Step::Change { .. } | Step::Propose { .. } => Changes,
                },
            }
        }
        for (line, part) in [
            ("proposals", Reads),
            ("show a", Reads),
            ("plan", Reads),
            ("status", Reads),
            ("milestones", Reads),
            ("propose", Changes),
            ("ask weir a-claim", Changes),
            ("start fix weir words", Changes),
            ("approve", Changes),
            ("approve --bolt a", Changes),
            ("send-back", Changes),
            ("drop", Changes),
            ("retry a", Changes),
            ("milestone make next.toml", Changes),
            ("milestone describe a --name b", Changes),
            ("milestone move a --first", Changes),
            ("milestone drop a", Changes),
            ("milestone end a", Changes),
            ("bolt policy a manual", Changes),
            ("run", Changes),
            ("run --follow", Reads),
            ("run --follow --for-host", Own),
            ("host", Own),
            ("host --managed", Own),
            (background::GIVE_HEAD, Own),
            ("planning walk brief", Reads),
            ("planning find brief", Reads),
            ("planning change brief", Changes),
            ("planning propose brief", Changes),
        ] {
            let words = std::iter::once("rollway").chain(line.split(' '));
            let cli = Cli::try_parse_from(words).unwrap_or_else(|error| panic!("{line}: {error}"));
            assert_eq!(part_of(&cli.command), part, "{line}");
            assert_eq!(of(&cli.command), part, "{line}");
        }
    }

    /// `--managed` goes with `host` and with no other command.
    #[test]
    fn host_alone_is_managed() {
        let parses = |arguments: &[&str]| {
            let arguments = std::iter::once(&"rollway").chain(arguments);
            Cli::try_parse_from(arguments).ok().map(|cli| cli.command)
        };
        let managed = |arguments: &[&str]| match parses(arguments) {
            Some(Command::Host { managed, .. }) => Some(managed),
            _ => None,
        };
        assert_eq!(managed(&["host", "--managed"]), Some(true));
        assert_eq!(managed(&["host"]), Some(false));
        assert!(parses(&["--managed", "host"]).is_none());
        for command in ["plan", "status", "proposals", "show", "approve", "run"] {
            assert!(parses(&[command]).is_some(), "{command}");
            assert!(parses(&[command, "--managed"]).is_none(), "{command}");
        }
    }

    /// What `rollway host --help` says of the service names no product.
    #[test]
    fn host_names_no_product_in_its_help() {
        let mut cli = Cli::command();
        let host = cli.find_subcommand_mut("host").unwrap();
        let help = host.render_long_help().to_string();
        assert!(help.contains("--managed"), "{help}");
        for product in [
            "launchd",
            "launchctl",
            "systemd",
            "nix",
            "brew",
            "macos",
            "linux",
        ] {
            assert!(!help.to_lowercase().contains(product), "{product}: {help}");
        }
    }

    /// `rollway show <unit>`, or `rollway plan` where none is given, on the
    /// store of `host`, as the program runs it.
    async fn looked(host: &mut Host, unit: Option<&str>) -> Answer {
        let command = unit.map_or(Command::Plan { done: false }, |unit| Command::Show {
            named: Some(unit.to_owned()),
            full: false,
        });
        dispatch(host, &terminal(), false, command).await.unwrap()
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
            assert!(!before.text().contains("1 at work"), "{}", before.text());

            cloud.write("v1.UnitStarted", started(&first, 1));
            let plan = looked(&mut host, None).await;
            let first = "Your plan 1 at work, 1 to come";
            assert!(plan.text().starts_with(first), "{}", plan.text());
            assert_eq!(plan.json.get("as_last_read"), None);

            cloud.write("v1.UnitStarted", started(&second, 2));
            let shown = looked(&mut host, Some(&second)).await;
            assert!(shown.text().contains(&flat("started")), "{}", shown.text());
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
            cloud.write("v1.UnitStarted", started(&unit, 1));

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
            let text = plan.text();
            assert!(text.starts_with(&line), "{text}");
            assert!(text.contains("s ago. Your plan"), "{text}");
            assert!(text.contains("tidy"), "{text}");
            let read = &plan.json["as_last_read"];
            assert_eq!(read["since"], since.trim());
            let why = read["why"].as_str().unwrap();
            assert!(why.contains("rollway_local has not caught up"), "{why}");

            let begun = Instant::now();
            let named = Some("nothing-of-it".to_owned());
            let command = Command::Show { named, full: false };
            match dispatch(&mut host, &terminal(), false, command).await {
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
            let line = plan.text();
            assert!(line.contains("the cloud can't be reached now"), "{line}");
            assert!(line.contains("never read all that the cloud holds. Your plan"));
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
            let text = plan.text();
            let line = "As last read: the cloud can't be reached now. It last held all";
            assert!(text.starts_with(line), "{text}");
            assert!(text.contains("s ago. Your plan"), "{text}");
            assert!(text.contains("tidy"), "{text}");
            let why = plan.json["as_last_read"]["why"].as_str().unwrap();
            assert!(why.starts_with("no connection to 127.0.0.1:9"), "{why}");
        });
    }

    /// The milestones with no way to the cloud: the command answers at once from
    /// the copy and its first line gives how old that is (drive-store, "The
    /// milestones with no network").
    #[test]
    fn the_milestones_with_no_network() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let (store, _cloud) = support::synced(&kit).await;
            host.store = store;
            let standing = host.store.reading(|reading| reading.standing()).await;
            let made = json!({
                "milestones_hash": rollway_rules::signed::milestones_hash(&standing.unwrap()),
                "changes": [{"act": "make", "after": null, "milestone": {
                    "milestone": id(0xd1), "name": "the-plan-is-kept", "says": "The plan is kept",
                    "targets": [{
                        "type": "words", "id": id(1), "words": "It is kept", "by": "member-7f3a",
                    }],
                }}],
                "signature": support::SIGNATURE, "at": AT,
            });
            support::write(&host, "v1.MilestonesChanged", made).await;
            let accounts = kit.state().join("accounts");
            attach(&accounts, "a", &[("local", ROLLWAYS)]);

            let begun = Instant::now();
            let terminal = terminal();
            let listed = dispatch(&mut host, &terminal, false, Command::Milestones);
            let listed = listed.await.unwrap();
            assert!(begun.elapsed() < REACHED_IN, "{:?}", begun.elapsed());
            let text = listed.text();
            let line = "As last read: the cloud can't be reached now. It last held all";
            assert!(text.starts_with(line), "{text}");
            assert!(text.contains("s ago. Your milestones"), "{text}");
            assert!(text.contains("the-plan-is-kept"), "{text}");
            let why = listed.json["as_last_read"]["why"].as_str().unwrap();
            assert!(why.starts_with("no connection to 127.0.0.1:9"), "{why}");
        });
    }

    /// A computer that keeps no key for the cloud: a read and a write each say
    /// so with what to do and wait for nothing, whether the cloud answers or
    /// is out of reach, and a planning run's read is refused in the same words
    /// (drive-store, "A computer with no key").
    #[test]
    fn a_computer_with_no_key() {
        for is_in_reach in [true, false] {
            kit::run(Setup::default(), move |kit| async move {
                let mut host = support::host(&kit, "");
                let (store, cloud) = support::synced(&kit).await;
                host.store = store;
                let units = [no_bolt(&id(0xc1), "tidy")];
                support::approved(&host, id(0xa1), &[], &units).await;
                let origin = if is_in_reach {
                    cloud.origin.as_str()
                } else {
                    "http://127.0.0.1:9"
                };
                let words = format!(
                    "this computer has no key for the cloud, so it can't sign in there. Attach \
                     it again: take an attach code at {origin}/a/a/machines, and run the \
                     command that the page shows with it"
                );

                let begun = Instant::now();
                host.store = support::with_no_key(&kit, origin);
                let plan = looked(&mut host, None).await;
                let line = format!("As last read: {words}. It last held all");
                assert!(plan.text().starts_with(&line), "{}", plan.text());
                assert!(plan.text().contains("tidy"), "{}", plan.text());
                assert_eq!(plan.json["as_last_read"]["why"], words);

                let store = support::with_no_key(&kit, origin);
                let queued = started(&id(0xc1), 1);
                let event = crate::events::Event::read("v1.UnitStarted", queued).unwrap();
                assert_eq!(store.write(&event).await.unwrap(), Reached::Waits);

                let store = support::with_no_key(&kit, origin).from_source();
                let refused = store.reading(|reading| reading.count()).await;
                assert_eq!(refused.unwrap_err(), words);
                assert!(begun.elapsed() < USUALLY_IN, "{:?}", begun.elapsed());
            });
        }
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
            (&["milestones"], true),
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

    /// `milestone` takes one of its five acts, each with `--key`: `describe` one
    /// of its three parts or more, `move` one place and no more, and `end` the
    /// words or none.
    #[test]
    fn milestone_takes_its_arguments() {
        for args in [
            &["make", "next.toml"][..],
            &["make", "next.toml", "--key", "/h/.ssh/id_ed25519_sk"],
            &["describe", "a", "--name", "b"],
            &[
                "describe",
                "a",
                "--says",
                "It is read",
                "--targets",
                "t.toml",
            ],
            &["move", "a", "--first"],
            &["move", "a", "--after", "b", "--key", "k"],
            &["drop", "a", "--key", "k"],
            &["end", "a"],
            &[
                "end",
                "a",
                "The address",
                "--says",
                "I sent one",
                "--key",
                "k",
            ],
        ] {
            assert!(parses(&[&["milestone"], args].concat()), "{args:?}");
        }
        for args in [
            &[][..],
            &["make"],
            &["make", "next.toml", "more.toml"],
            &["describe", "a"],
            &["describe", "--name", "b"],
            &["move", "a"],
            &["move", "a", "--first", "--after", "b"],
            &["move", "--first"],
            &["drop"],
            &["drop", "a", "b"],
            &["end"],
            &["end", "a", "--words", "The address"],
        ] {
            assert!(!parses(&[&["milestone"], args].concat()), "{args:?}");
        }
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
            &["run", "--priority", "5"],
            &["run", "--follow", "--priority", "-3"],
            &["ask", "acme/atlas", "a-rule", "--priority", "5"],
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
            &["milestones"],
            &["milestones", "--json", "--drive", "local"],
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
            &["run", "--priority", "early"],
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

    /// No command starts a run of its own for a yes, and a resident of an earlier
    /// version starts this program by the line of its run.
    #[test]
    fn for_yes_is_gone() {
        assert!(!parses(&["run", "--follow", "--for-yes", "9"]));
        let line = ["run", "--follow", "--recipient", "local", "--for-host"];
        assert!(parses(&line));
    }

    /// `--for-host` goes with `--follow`, and no help names it.
    #[test]
    fn a_run_for_the_host_is_hidden() {
        assert!(parses(&["run", "--follow", "--for-host"]));
        assert!(parses(&[
            "--drive",
            "local",
            "run",
            "--follow",
            "--recipient",
            "local",
            "--for-host"
        ]));
        assert!(!parses(&["run", "--for-host"]));
        let mut command = Cli::command();
        let run = command.find_subcommand_mut("run").unwrap();
        let help = run.render_long_help().to_string();
        assert!(
            help.contains("--follow") && !help.contains("for-host"),
            "{help}"
        );
    }

    /// The help of the resident says what it does and what starts it, and no argument
    /// but the two of each command goes with it.
    #[test]
    fn host_is_a_command_that_the_computers_service_starts() {
        assert!(parses(&["host"]));
        assert!(parses(&["--json", "host"]));
        assert!(!parses(&["host", "local"]));
        let mut command = Cli::command();
        let whole = command.render_help().to_string();
        assert!(whole.contains("\n  host "), "{whole}");
        let host = command.find_subcommand_mut("host").unwrap();
        let help = flat(&host.render_long_help().to_string());
        for part in [
            "go on with the approved work of each drive of this computer",
            "The computer's service starts it",
        ] {
            assert!(help.contains(part), "{part}: {help}");
        }
    }

    /// A named drive is refused as input, before a folder is made or a lock taken.
    #[test]
    fn host_takes_no_drive() {
        let build = Build {
            tree: "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
            built_by: "rustc 0.0.0 for a-test",
        };
        let terminal = terminal();
        let drive = Some("local");
        let program = Program {
            build,
            ledger: None,
            keeps_a_resident: true,
        };
        let (named, outcome) = run(
            &program,
            None,
            &terminal,
            drive,
            false,
            Command::Host {
                managed: false,
                apart: false,
            },
        );
        assert!(named.is_none());
        let Err(Refused::InvalidInput(words)) = outcome else {
            panic!("{outcome:?}");
        };
        assert!(words.contains("--drive"), "{words}");
    }

    /// A plan whose bolt's goal is far longer than a line, printed with
    /// `--json`: one value that holds the goal whole, past every page.
    #[test]
    fn a_long_value_is_one_json_value() {
        kit::run(Setup::default(), |kit| async move {
            let mut host = support::host(&kit, "");
            let bolt = id(0xb1);
            let goal = "a goal of many words ".repeat(15).trim().to_owned();
            assert!(goal.len() > 300);
            let mut made = support::made_bolt(&bolt, "the-bolt");
            made["goal"] = json!(goal);
            let units = [support::unit(&id(0xc1), Some(&bolt), "first", &[])];
            support::approved(&host, id(0xa1), &[made], &units).await;
            let plan = Command::Plan { done: false };
            let outcome = dispatch(&mut host, &terminal(), true, plan).await;
            let Stdout::Json(text) = printed_on(&outcome, true, None).stdout else {
                panic!("the plan is no JSON");
            };
            let value: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(value["repositories"][0]["bolts"][0]["goal"], json!(goal));
        });
    }

    /// An error's words, with a code of the terminal among them: a page to
    /// standard error that holds no code, and nothing to standard output.
    #[test]
    fn an_error_holds_no_code() {
        let words = "no bolt \u{1b}[31mthe-bolt\u{1b}[0m";
        let printed = printed_on(&Err(Refused::Words(words.to_owned())), false, None);
        assert_eq!(printed.stderr, " rollway: refused: no bolt the-bolt\n");
        assert_eq!(printed.stdout(), "");
        assert_eq!(printed.exit, 1);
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

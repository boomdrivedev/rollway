//! The plan as a person reads it at a glance: how much is done, what waits
//! for them with the one command that answers each, then what has waited for
//! over ten minutes, and then each repository's units by title with where each
//! stands or what it waits for. [`Glance::of`] finds these facts, and calls nothing; [`Glance::page`] and [`Glance::done_page`] draw them.
//! No line holds an id, a commit, a stage or an event's name, but for the
//! start of an id or a commit in a command that cannot run without it. The
//! plan's JSON gives all of them.

use std::collections::{BTreeMap, BTreeSet};

use rollway_rules::act::WorkType;
use rollway_rules::long_waits::{MadeBy, Named, Waits as Wait, WaitsOn};
use rollway_rules::{turns, Bolt, Plan, Standing, Unit, UnitState};
use weir_terminal::{Command, Heading, Item, Page, State, Weight, Words};

use super::super::amendments::{goes_on, is_for_boom, WAITS_FOR_BOOM, WAITS_FOR_PLANNING};
use super::super::bolts::{goal_of, Stands};
use super::super::follow::{Change, SLOW_WORK};
use super::super::for_what::{for_what, in_a_tool, needs_approval, since};
use super::super::standing_now::{head, long, needs_a_yes, yes};
use super::super::unit::word_for;
use super::super::{Now, PLAN, STATUS};
use super::{left_in, line, units_of, with_no_bolt};
use crate::new_work;
use crate::pages;
use crate::passed;
use crate::sheet::{asked_of, first_two, short, start_of, title_of, with_no_empty_line};
use crate::store::drive_store::{MergedBolt, MergedUnit};
use crate::store::tables::PassedOver;

/// How many columns the words of what waits take before its command.
const LABEL: usize = 32;

/// How many columns stand before the reason of a hold, which is under its
/// unit's title.
const REASON: usize = 4;

/// What the facts are found from.
pub(super) struct Given<'a> {
    pub(super) standing: &'a Standing,
    /// Each bolt that merged, the newest last.
    pub(super) merged: &'a [MergedBolt],
    /// Each unit that merged, the newest last.
    pub(super) landed: &'a [MergedUnit],
    /// Where flume says that a started unit or an ended bolt stands, by its id.
    pub(super) stands: &'a BTreeMap<String, Stands>,
    /// What each unit and each bolt waits for, by its id.
    pub(super) waits: &'a BTreeMap<String, Wait>,
    /// The moment that the person reads.
    pub(super) now: Now,
    pub(super) over: &'a [PassedOver],
    /// Whether flume was slow, so that `stands` lacks what it did not say.
    pub(super) is_slow: bool,
    /// That nothing runs the approved work, where that is so.
    pub(super) idle: Option<String>,
    /// Why the resident starts no run now, as sentences, where that is so.
    pub(super) held_back: Option<String>,
    /// That the drive is joining a cloud, or that nobody knows it, where that is so.
    pub(super) joins: Option<String>,
    /// Whether the drive's work runs through the cloud.
    pub(super) is_cloud: bool,
    /// A command of Rollway's on the drive that the plan is of.
    pub(super) on_drive: &'a dyn Fn(&str) -> String,
}

/// The facts of the plan's page.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Glance {
    done: usize,
    /// The started units that neither wait nor are not known.
    at_work: usize,
    /// The started units that wait for something.
    waiting: usize,
    /// The started units of which nobody knows where they stand.
    not_known: usize,
    to_come: usize,
    came_back: usize,
    is_slow: bool,
    joins: Option<String>,
    held_back: Option<String>,
    /// What waits for the person: its words and the command that answers it.
    waits: Vec<(String, String)>,
    /// What has waited for over ten minutes, the longest first.
    long: Vec<LongWait>,
    repositories: Vec<Repository>,
    /// Each act passed over: what it was on, with the rule's words.
    over: Vec<String>,
    show: String,
    show_done: String,
    whole: String,
}

#[derive(Debug, PartialEq, Eq)]
struct Repository {
    /// Its name, with its owner only where another shares the name.
    name: String,
    lines: Vec<Line>,
    /// The title of each done unit, in the order in which they merged, and
    /// where it landed.
    done: Vec<(String, String)>,
}

/// A unit or a bolt that has waited for over ten minutes.
#[derive(Debug, PartialEq, Eq)]
struct LongWait {
    state: State,
    title: String,
    /// Since when, and for what.
    note: String,
}

/// A line of a unit, or of a bolt whose units have ended.
#[derive(Debug, PartialEq, Eq)]
struct Line {
    state: State,
    title: String,
    note: String,
    /// Why it is on hold, whole.
    reason: Option<String>,
    /// What lets it go on, in words, and the command of that.
    goes_on: Option<(String, String)>,
    need: Need,
}

/// What a line needs, in the order in which a repository's lines stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Need {
    Person,
    Nothing,
    /// The end of a hold, the answer of a role, a seat or the merge queue, or that flume
    /// says where it stands.
    Another,
    Turn,
    Later,
}

impl Line {
    fn new(state: State, title: &str, note: impl Into<String>) -> Line {
        let need = match state {
            State::Waits | State::Failed => Need::Person,
            State::AtWork | State::Done => Need::Nothing,
            State::Next => Need::Later,
        };
        Line {
            state,
            title: title.to_owned(),
            note: note.into(),
            reason: None,
            goes_on: None,
            need,
        }
    }

    /// The line, with since when it is known where flume did not say it now.
    fn known(mut self, stands: Option<&Stands>) -> Line {
        if let Some(known) = stands.and_then(|stands| stands.known.as_ref()) {
            self.note.push_str(&format!(", {known}"));
        }
        self
    }

    /// The line of one that has its turn.
    fn next(title: &str, note: &str) -> Line {
        Line {
            need: Need::Turn,
            ..Line::new(State::Next, title, note)
        }
    }

    /// The line of one on hold.
    fn held(title: &str, held: &Change) -> Line {
        let line = held.hold.as_ref().map(|hold| hold.line());
        Line {
            need: Need::Another,
            reason: held.words.clone(),
            ..Line::new(State::Next, title, line.unwrap_or_default())
        }
    }

    /// The line of one that started and waits, as `note` says, for what is not the person's.
    fn waits(title: &str, note: impl Into<String>) -> Line {
        Line {
            need: Need::Another,
            ..Line::new(State::Next, title, note)
        }
    }

    /// The line of one whose agent asks `role`.
    fn asks(title: &str, role: &str) -> Line {
        Line::waits(title, format!("asks {role}"))
    }
}

/// What waits for the person, in the order in which the page gives it.
#[derive(Default)]
struct Waits {
    yeses: Vec<(String, String)>,
    questions: Vec<(String, String)>,
    merges: Vec<(String, String)>,
    back: Vec<(String, String)>,
    left: Vec<(String, String)>,
}

/// `words` with its first letter as a sentence begins.
fn sentence(words: &str) -> String {
    let mut letters = words.chars();
    let first = letters.next().map(|first| first.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}

/// The title of `unit`.
pub(in crate::commands) fn title(unit: &Unit) -> String {
    title_of(&unit.words, &unit.name)
}

/// What is said of a unit or a bolt of which nobody knows where it stands.
pub(in crate::commands) const NOT_KNOWN: &str = "not known";

/// What a queued unit of `plan` comes after: the title of the first unit
/// that it waits for and that has not merged, or whose work must run
/// somewhere, and how many more there are.
fn after(plan: &Plan, unit: &Unit) -> Option<String> {
    let mut waits = unit.waits.iter().filter_map(|wait| {
        let other = plan.unit(wait.unit())?;
        (!wait.is_merged() || other.state != UnitState::Merged).then_some(other)
    });
    let first = title(waits.next()?);
    Some(match waits.count() {
        0 => format!("after {first}"),
        more => format!("after {first} and {more} more"),
    })
}

impl Given<'_> {
    fn plan(&self) -> &Plan {
        &self.standing.plan
    }

    /// `rollway show` of `unit`, by a word that names it alone.
    fn show(&self, unit: &Unit) -> String {
        let word = word_for(self.standing, self.over, unit);
        (self.on_drive)(&format!("rollway show {word}"))
    }

    /// `rollway status`, which gives what came back with the commands that
    /// answer it.
    fn status(&self) -> String {
        (self.on_drive)(STATUS)
    }

    /// The line, by `title`, of the started unit or the ended bolt `id` where a tool holds
    /// it back or the policy of a branch asks for an approval of it, whose command
    /// [`Waits`] then takes. None where it waits for neither.
    fn in_a_tool(&self, id: &str, title: &str, waits: &mut Waits) -> Option<Line> {
        let wait = self.waits.get(id)?;
        if let Some(note) = in_a_tool(&wait.on) {
            return Some(Line::waits(title, note));
        }
        let WaitsOn::Person {
            command: Some(command),
            made_by: Some(by @ MadeBy::Branch { branch, .. }),
            ..
        } = &wait.on
        else {
            return None;
        };
        let words = format!("Send this to {branch}? {title}");
        waits.yeses.push((words, command.clone()));
        let note = needs_approval(wait, by, self.now);
        Some(Line::new(State::Waits, title, note))
    }

    /// The line of `unit`, whose turn has come where `has_turn`, and what of
    /// it waits for the person, put into `waits`. None of a unit that ended.
    fn unit(&self, unit: &Unit, has_turn: bool, waits: &mut Waits) -> Option<Line> {
        let plan = self.plan();
        let title = title(unit);
        let bolt = unit.bolt.as_deref().and_then(|id| plan.bolt(id));
        let for_the_join = new_work::why_waits(self.standing, unit);
        Some(match unit.state {
            UnitState::Merged | UnitState::Dropped => return None,
            UnitState::Started => {
                let Some(stands) = self.stands.get(&unit.id) else {
                    return Some(Line::new(State::AtWork, &title, "at work"));
                };
                let line = if let Some(hold) = &stands.hold {
                    Line::held(&title, hold)
                } else if let Some(role) = &stands.role {
                    Line::asks(&title, role)
                } else if stands.is_sent_back && stands.is_for_a_person {
                    let words = "A merge came back".to_owned();
                    waits.merges.push((words, self.show(unit)));
                    Line::new(State::Failed, &title, "came back")
                } else if let Some(state) = &stands.state {
                    let words = "An agent does not go on".to_owned();
                    waits.questions.push((words, self.show(unit)));
                    Line::new(State::Waits, &title, state)
                } else if stands.is_for_a_person {
                    let words = "An agent asks a question".to_owned();
                    waits.questions.push((words, self.show(unit)));
                    Line::new(State::Waits, &title, "asks you")
                } else if stands.not_known.is_some() {
                    Line::waits(&title, NOT_KNOWN)
                } else if stands.is_under_test {
                    Line::new(State::AtWork, &title, "checks run")
                } else if let Some(line) = self.in_a_tool(&unit.id, &title, waits) {
                    line
                } else {
                    Line::new(State::AtWork, &title, "at work")
                };
                line.known(Some(stands))
            }
            UnitState::Queued if bolt.is_some_and(|bolt| !bolt.is_open()) => {
                let words = "A bolt landed without its unit".to_owned();
                waits.left.push((words, self.show(unit)));
                Line::new(State::Failed, &title, "its bolt landed without it")
            }
            UnitState::CameBack => {
                let words = "A unit came back".to_owned();
                waits.back.push((words, self.status()));
                Line::new(State::Failed, &title, "came back")
            }
            UnitState::Queued if bolt.is_some_and(|bolt| bolt.came_back) => {
                Line::new(State::Next, &title, "after its bolt")
            }
            UnitState::Queued if self.standing.waits_for_planning(unit) => {
                let (words, command) = goes_on(self.standing, unit, self.is_cloud);
                Line {
                    goes_on: Some((words, (self.on_drive)(&command))),
                    ..Line::new(State::Next, &title, WAITS_FOR_PLANNING)
                }
            }
            UnitState::Queued if is_for_boom(self.standing, unit) => {
                Line::new(State::Next, &title, WAITS_FOR_BOOM)
            }
            UnitState::Queued if for_the_join.is_some() => {
                Line::next(&title, &for_the_join.unwrap_or_default())
            }
            UnitState::Queued => match after(plan, unit) {
                Some(after) => Line::new(State::Next, &title, after),
                None if has_turn => Line::next(&title, "next"),
                None => Line::new(State::Next, &title, "later"),
            },
        })
    }

    /// The line of the open bolt `bolt` once its units have ended, and what
    /// of it waits for the person, put into `waits`.
    fn bolt(&self, bolt: &Bolt, waits: &mut Waits) -> Option<Line> {
        let plan = self.plan();
        let goal = &goal_of(bolt);
        if bolt.came_back {
            waits
                .back
                .push(("A bolt came back".to_owned(), self.status()));
        }
        if !plan.has_ended_units(&bolt.bolt) {
            return None;
        }
        if bolt.came_back {
            return Some(Line::new(State::Failed, goal, "came back"));
        }
        let stands = self.stands.get(&bolt.bolt);
        let of = |is: fn(&Stands) -> bool| stands.is_some_and(is);
        let first = units_of(plan, &bolt.bolt).into_iter().next()?;
        let head = head(plan, bolt, stands, self.landed);
        let line = if needs_a_yes(bolt, head) {
            let words = format!("Send this to main? {goal}");
            let yes = (self.on_drive)(&yes(plan, bolt, head, self.landed));
            waits.yeses.push((words, yes));
            let wait = self.waits.get(&bolt.bolt);
            let note = wait.and_then(|wait| match &wait.on {
                WaitsOn::Person {
                    made_by: Some(by), ..
                } => Some(needs_approval(wait, by, self.now)),
                _ => None,
            });
            let note = note.unwrap_or_else(|| "needs approval".to_owned());
            return Some(Line::new(State::Waits, goal, note));
        } else if let Some(hold) = stands.and_then(|stands| stands.hold.as_ref()) {
            Line::held(goal, hold)
        } else if of(|stands| stands.is_fix_asking) {
            let words = "An agent asks a question".to_owned();
            waits.questions.push((words, self.show(first)));
            Line::new(State::Waits, goal, "asks you")
        } else if let Some(state) = stands.and_then(|stands| stands.fix_state.as_ref()) {
            let words = "An agent does not go on".to_owned();
            waits.questions.push((words, self.show(first)));
            Line::new(State::Waits, goal, state)
        } else if let Some(hold) = stands.and_then(|stands| stands.fix_hold.as_ref()) {
            Line::held(goal, hold)
        } else if let Some(role) = stands.and_then(|stands| {
            let own = stands.role.as_ref();
            stands.fix_role.as_ref().or(own)
        }) {
            Line::asks(goal, role)
        } else if of(|stands| stands.not_known.is_some()) {
            Line::waits(goal, NOT_KNOWN)
        } else if of(|stands| stands.is_mended) {
            match self.in_a_tool(&bolt.bolt, goal, waits) {
                Some(line) => Line {
                    note: format!("came back, and its fix {}", line.note),
                    ..line
                },
                None => Line::new(State::AtWork, goal, "came back, and an agent mends it"),
            }
        } else if of(|stands| stands.is_sent_back || stands.is_for_a_person) {
            let words = "A merge came back".to_owned();
            waits.merges.push((words, self.show(first)));
            Line::new(State::Failed, goal, "came back")
        } else if of(|stands| stands.is_under_test) {
            Line::new(State::AtWork, goal, "checks run")
        } else if let Some(line) = self.in_a_tool(&bolt.bolt, goal, waits) {
            line
        } else {
            Line::next(goal, "goes to main next")
        };
        Some(line.known(stands))
    }

    /// Each proposal that waits, by the question of its sheet, with the
    /// command that approves it.
    fn proposals(&self) -> Vec<(String, String)> {
        let proposals = &self.standing.proposals;
        let yes = |id: &str| match start_of(self.standing, id) {
            Some(start) => format!("rollway approve {start}"),
            None => "rollway approve".to_owned(),
        };
        let waiting = proposals.iter().filter(|each| each.waits());
        let asked = waiting.map(|each| {
            let question = asked_of(self.standing, each);
            (question, (self.on_drive)(&yes(&each.proposal)))
        });
        asked.collect()
    }

    /// Each unit and each bolt that has waited for over ten minutes, the longest first, with
    /// each work that it waits for by its title.
    fn long(&self) -> Vec<LongWait> {
        let plan = self.plan();
        let titled = |named: &Named| {
            let found = match named.work {
                WorkType::Unit => plan.unit(&named.id).map(title),
                WorkType::Bolt => plan.bolt(&named.id).map(goal_of),
            };
            found.unwrap_or_else(|| named.name.clone())
        };
        let waits = long(plan, self.waits, self.now.at).into_iter();
        let waits = waits.map(|(piece, wait)| {
            let state = match wait.on {
                WaitsOn::Person { .. } => State::Waits,
                _ => State::Next,
            };
            let what = for_what(&wait.on, self.now, &titled);
            let since = since(&wait.since, self.now);
            LongWait {
                state,
                title: piece.title(),
                note: format!("{}, for {what}", since.unwrap_or_default()),
            }
        });
        waits.collect()
    }

    /// The repositories with a unit that was not dropped, the one whose open
    /// work was approved first before the others.
    fn repositories(&self) -> Vec<&str> {
        let units = self.plan().units.iter();
        let held: BTreeSet<&str> = units
            .filter(|unit| unit.state != UnitState::Dropped)
            .map(|unit| unit.repository.as_str())
            .collect();
        self.standing.repositories_in_order(&held)
    }

    /// The done units of `repository`, in the order in which they merged,
    /// each with where it landed.
    fn done(&self, repository: &str) -> Vec<(String, String)> {
        let plan = self.plan();
        let place = |unit: &Unit| {
            let mut landed = self.landed.iter();
            landed.position(|merge| merge.unit == unit.id)
        };
        let units = plan.units.iter();
        let mut done: Vec<&Unit> = units
            .filter(|unit| unit.state == UnitState::Merged && unit.repository == repository)
            .collect();
        done.sort_by_key(|unit| place(unit).unwrap_or(usize::MAX));
        let done = done.into_iter().map(|unit| {
            let bolt = unit.bolt.as_deref();
            let merge = bolt.and_then(|id| self.merged.iter().rev().find(|each| each.bolt == id));
            let place = match (bolt, merge) {
                (None, _) => "landed".to_owned(),
                (Some(_), Some(merge)) => format!("on {}", merge.branch),
                (Some(_), None) => "in its bolt".to_owned(),
            };
            (title(unit), place)
        });
        done.collect()
    }

    /// The acts passed over that are on no proposal: what each was on, by
    /// its title or its goal, with the rule's words.
    fn passed_over(&self) -> Vec<String> {
        let plan = self.plan();
        let acts = self.over.iter().filter(|act| !passed::on_a_proposal(act));
        let acts = acts.map(|act| {
            let unit = act.unit.as_deref().and_then(|id| plan.unit(id)).map(title);
            let bolt = act.bolt.as_deref().and_then(|id| plan.bolt(id));
            let on = unit.or_else(|| Some(goal_of(bolt?)));
            let words = without_ids(plan, &act.words);
            on.map_or(words.clone(), |on| format!("{on}: {words}"))
        });
        acts.collect()
    }
}

/// `words` of a rule with no id: each bolt and unit of `plan` by its name
/// alone, and any other id left out.
fn without_ids(plan: &Plan, words: &str) -> String {
    let bolts = plan.bolts.iter().map(|bolt| (&bolt.bolt, &bolt.name));
    let units = plan.units.iter().map(|unit| (&unit.id, &unit.name));
    let mut words = words.to_owned();
    for (id, name) in bolts.chain(units).filter(|(id, _)| !id.is_empty()) {
        words = words.replace(&format!("{id} ({name})"), name);
        words = words.replace(id.as_str(), name);
    }
    let is_id = |word: &str| {
        let word = word.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        word.len() >= 32 && word.chars().all(|c| c.is_ascii_hexdigit())
    };
    let kept: Vec<&str> = words.split(' ').filter(|word| !is_id(word)).collect();
    kept.join(" ")
}

impl Glance {
    pub(super) fn of(given: &Given<'_>) -> Glance {
        let plan = given.plan();
        let with_turn: BTreeSet<&str> = turns(given.standing)
            .into_iter()
            .map(|unit| unit.id.as_str())
            .collect();
        let named = given.repositories();
        let mut waits = Waits::default();
        let mut repositories = Vec::new();
        for repository in &named {
            let mut lines: Vec<Line> = Vec::new();
            let add = |lines: &mut Vec<Line>, units: Vec<&Unit>, waits: &mut Waits| {
                for unit in units {
                    let has_turn = with_turn.contains(unit.id.as_str());
                    lines.extend(given.unit(unit, has_turn, waits));
                }
            };
            let closed = plan.bolts.iter().filter(|bolt| !bolt.is_open());
            let closed = closed.filter(|bolt| bolt.repository == *repository);
            for bolt in line(plan, repository) {
                match given.bolt(bolt, &mut waits) {
                    Some(ended) => lines.push(ended),
                    None => add(&mut lines, units_of(plan, &bolt.bolt), &mut waits),
                }
            }
            for bolt in closed {
                add(&mut lines, left_in(plan, &bolt.bolt), &mut waits);
            }
            add(&mut lines, with_no_bolt(plan, Some(repository)), &mut waits);
            lines.sort_by_key(|line| line.need);
            repositories.push(Repository {
                name: short(repository, &named).to_owned(),
                lines,
                done: given.done(repository),
            });
        }
        let idle = given.idle.iter();
        let idle = idle.map(|words| (words.clone(), super::super::RESIDENT.to_owned()));
        let of = |state: UnitState| plan.units.iter().filter(|unit| unit.state == state).count();
        let started = plan.units.iter();
        let started = started.filter(|unit| unit.state == UnitState::Started);
        let (waiting, others): (Vec<&Unit>, Vec<&Unit>) =
            started.partition(|unit| given.waits.contains_key(&unit.id));
        let (unsaid, at_work): (Vec<&Unit>, Vec<&Unit>) = others.into_iter().partition(|unit| {
            let stands = given.stands.get(&unit.id);
            stands.is_some_and(|stands| stands.not_known.is_some())
        });
        Glance {
            done: of(UnitState::Merged),
            at_work: at_work.len(),
            waiting: waiting.len(),
            not_known: unsaid.len(),
            to_come: of(UnitState::Queued),
            came_back: of(UnitState::CameBack),
            is_slow: given.is_slow,
            joins: given.joins.clone(),
            held_back: given.held_back.clone(),
            waits: idle
                .chain(given.proposals())
                .chain(waits.yeses)
                .chain(waits.questions)
                .chain(waits.merges)
                .chain(waits.back)
                .chain(waits.left)
                .collect(),
            long: given.long(),
            repositories,
            over: given.passed_over(),
            show: (given.on_drive)("rollway show <name>"),
            show_done: (given.on_drive)(&format!("{PLAN} --done")),
            whole: (given.on_drive)("rollway --json plan"),
        }
    }

    /// The first line: `Your plan` and how much is done, at work, waiting, not known, to
    /// come and came back.
    fn first(&self) -> Heading {
        let counts = [
            (self.done, "done"),
            (self.at_work, "at work"),
            (self.waiting, "waiting"),
            (self.not_known, "not known"),
            (self.to_come, "to come"),
            (self.came_back, "came back"),
        ];
        let counts = counts.iter().filter(|(count, _)| *count > 0);
        let counts: Vec<String> = counts.map(|(count, of)| format!("{count} {of}")).collect();
        let first = Heading::new("Your plan");
        if counts.is_empty() {
            first
        } else {
            first.note(counts.join(", "))
        }
    }

    /// A page with the first line, and below it that the drive joins a cloud, that flume
    /// is slow and why the resident starts no run, each where it is so.
    fn begun(&self) -> Page {
        let mut page = Page::new();
        page.push(self.first());
        if let Some(words) = &self.joins {
            page.push(Words::new(Weight::Plain, words));
        }
        if self.is_slow {
            page.push(Words::new(Weight::Plain, SLOW_WORK));
        }
        if let Some(words) = &self.held_back {
            page.push(Words::new(Weight::Plain, words));
        }
        page
    }

    /// Whether a unit or a bolt is left, or something waits for the person.
    fn is_left(&self) -> bool {
        let mut repositories = self.repositories.iter();
        !self.waits.is_empty() || repositories.any(|each| !each.lines.is_empty())
    }

    /// The plan's page, for `look`, by which it finds what two lines hold.
    pub(super) fn page(&self, look: &weir_terminal::Look) -> Page {
        let mut page = self.begun();
        if !self.is_left() {
            page.blank();
            page.push(Words::new(Weight::Plain, "Nothing is left to do."));
        }
        if !self.waits.is_empty() {
            page.blank();
            let wait = match self.waits.len() {
                1 => "1 waits on you".to_owned(),
                more => format!("{more} wait on you"),
            };
            page.push(Item::new(State::Waits, wait).bold());
            for (words, command) in &self.waits {
                let label = if words.chars().count() >= LABEL {
                    format!("{words}  ")
                } else {
                    format!("{words:<LABEL$}")
                };
                page.push(pages::command(&label, command).inset(2));
            }
        }
        if !self.long.is_empty() {
            page.blank();
            page.push(Heading::new("Waits for over ten minutes"));
            for wait in &self.long {
                page.push(Item::new(wait.state, &wait.title).note(&wait.note).inset(2));
            }
        }
        for repository in &self.repositories {
            page.blank();
            page.push(repository.heading());
            for line in &repository.lines {
                page.push(Item::new(line.state, &line.title).note(&line.note).inset(2));
                let reason = line.reason.as_deref().unwrap_or_default();
                let two = first_two(reason, REASON, look);
                let reason = two.unwrap_or_else(|| with_no_empty_line(reason));
                pages::add(&mut page, Weight::Plain, REASON, &reason);
                if let Some((words, command)) = &line.goes_on {
                    let words = format!("{}: ", sentence(words));
                    page.push(pages::command(&words, command).inset(REASON));
                }
            }
        }
        if !self.over.is_empty() {
            page.blank();
            page.push(Heading::new("Passed over"));
            for act in &self.over {
                page.push(Words::new(Weight::Plain, act).inset(2));
            }
            page.push(pages::command("Who took each, and where: ", &self.whole).inset(2));
        }
        if let Some(last) = self.last() {
            page.blank();
            page.push(last);
        }
        page
    }

    /// The last line: the commands that show one unit, and the done ones.
    fn last(&self) -> Option<Command> {
        let (show, done) = (pages::pieces(&self.show), pages::pieces(&self.show_done));
        let started = self.at_work + self.waiting + self.not_known;
        let is_left = started + self.to_come + self.came_back > 0;
        match (is_left, self.done > 0) {
            (true, true) => {
                let one = Command::new("One unit: ", show);
                Some(one.and("   the done ones: ", done))
            }
            (true, false) => Some(Command::new("One unit: ", show)),
            (false, true) => Some(Command::new("The done ones: ", done)),
            (false, false) => None,
        }
    }

    /// The page of the done units alone.
    pub(super) fn done_page(&self) -> Page {
        let mut page = self.begun();
        if self.done == 0 {
            page.blank();
            page.push(Words::new(Weight::Plain, "No unit is done yet."));
        }
        let repositories = self.repositories.iter();
        for repository in repositories.filter(|each| !each.done.is_empty()) {
            page.blank();
            page.push(repository.heading());
            for (title, place) in &repository.done {
                page.push(Item::new(State::Done, title).note(place).inset(2));
            }
        }
        page
    }
}

impl Repository {
    fn heading(&self) -> Heading {
        let heading = Heading::new(&self.name);
        match self.done.len() {
            0 => heading,
            done => heading.note(format!("{done} done")),
        }
    }
}

#[cfg(test)]
mod tests;

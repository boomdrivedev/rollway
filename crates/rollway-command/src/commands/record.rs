//! What a person reads of a [`Change`]: [`Shown`], what its text gives beside
//! the fields of its JSON, and the two drawings of the two. In plain text
//! [`Change::plain`] is one part, which begins with one word of what happened
//! and which the look wraps at its width.
//! In a terminal with color [`Change::lines`] are the parts under the title of
//! the unit, and a [`Scroll`] puts them there: the title where the unit
//! changes, and the time of day where it does. Both take each fact from the
//! same values, and a fact that those do not hold is left out
//! (a-figure-a-tool-cannot-measure-is-absent-with-its-reason).
//!
//! [`Now`] is what the places of a follow do now, which the last line of a
//! terminal counts, and [`Works`] how much a run works on, its first line.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::{OffsetDateTime, UtcOffset};
use weir_terminal::{Command, Heading, Line, Page, State, Weight, Words};

use super::follow::{Change, Live, Told, What};
use super::time_of_day;
use crate::flume::{FailedChecks, OwnTask};
use crate::pages;

/// How many columns the look puts before what happened to a unit, so that a
/// command stands under the words of a record.
const UNDER: usize = 8;

/// What the text of a record gives beside the fields of its JSON.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shown {
    /// The title of the unit, or the goal of the bolt; empty where nobody
    /// knows it, and the name then stands.
    pub title: String,
    /// What stands above its records in a terminal, where that is no title.
    pub heading: Option<String>,
    /// When it happened, in RFC 3339.
    pub at: Option<String>,
    /// That an agent starts again.
    pub again: Option<Again>,
    /// Whom the question of an agent is for.
    pub asks: Option<Asks>,
    /// The checks that failed the unit, where sluice gives them.
    pub failed: Option<FailedChecks>,
}

/// Why an agent starts again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Again {
    GoesOn,
    /// The merge queue failed the unit. The number is that of the try, where
    /// flume gives it.
    Mends(Option<i64>),
}

/// Whom a question is for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Asks {
    You,
    /// The role that its agent named.
    Role(String),
}

/// A check that failed, in words, and whether sluice gives no reason for it.
type Failing = (String, bool);

/// `words` on one line.
fn one_line(words: &str) -> String {
    let words: Vec<&str> = words.split_whitespace().collect();
    words.join(" ")
}

/// `words` behind `lead` and a colon, or `lead` alone where there are none.
fn behind(lead: &str, words: &str) -> String {
    if words.is_empty() {
        lead.to_owned()
    } else {
        format!("{lead}: {words}")
    }
}

/// `seconds` as a person reads a length of time.
fn length(seconds: i64) -> String {
    let (hours, minutes, rest) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    match (hours, minutes, rest) {
        (0, 0, _) => format!("{rest} s"),
        (0, _, 0) => format!("{minutes} min"),
        (0, _, _) => format!("{minutes} min {rest} s"),
        (_, 0, _) => format!("{hours} h"),
        _ => format!("{hours} h {minutes} min"),
    }
}

/// The try of the number `number`, as `second try`.
fn try_words(number: i64) -> String {
    const WORDS: [&str; 10] = [
        "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
        "tenth",
    ];
    let at = usize::try_from(number - 1).ok();
    if let Some(word) = at.and_then(|at| WORDS.get(at)) {
        return format!("{word} try");
    }
    let end = match (number % 10, number % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{number}{end} try")
}

/// `claims`, each `<name>@<version>`, as a line names them: the first one's
/// name and how many more, or none for none.
pub(super) fn rules(claims: &[String]) -> Option<String> {
    let (first, more) = claims.split_first()?;
    let name = first.split_once('@').map_or(&**first, |(name, _)| name);
    Some(match more.len() {
        0 => format!("rule {name}"),
        more => format!("rules {name} and {more} more"),
    })
}

fn moment_of(at: Option<&str>) -> Option<OffsetDateTime> {
    OffsetDateTime::parse(at?, &Rfc3339).ok()
}

impl Change {
    /// What a person calls the unit.
    pub(super) fn title(&self) -> &str {
        if self.shown.title.is_empty() {
            &self.unit
        } else {
            &self.shown.title
        }
    }

    /// The record as a line of a run's file: its JSON, and what its text gives
    /// besides.
    pub(crate) fn line(&self) -> Value {
        let mut line = json!(self);
        line["shown"] = json!(self.shown);
        line
    }

    /// Whether it is of no unit, and its text is its words alone.
    fn is_of_no_unit(&self) -> bool {
        matches!(self.change, What::Slow | What::WentOn)
    }

    /// Its first word in plain text.
    fn word(&self) -> &str {
        match self.change {
            What::Started => "started",
            What::Stage | What::Wrote | What::Tasks | What::Done => {
                self.stage.as_deref().unwrap_or("works")
            }
            What::GoesOn => "goes on",
            What::MergeRequested => "merging",
            What::MergeCanceled => "taken back",
            What::UnderTest => "checks",
            What::SentBack => "sent back",
            What::Landed => "landed",
            What::Dropped => "dropped",
            What::CameBack => "came back",
            What::Waits => "waits",
            What::Held => "held",
            What::NotStarted => "not started",
            What::NotRecorded => "not recorded",
            What::NotRead => "not read",
            What::NotEnded => "not ended",
            What::NotGiven => "not given",
            What::Slow => "slow",
            What::WentOn => "went on",
            What::Amended => "amended",
            What::AmendmentWaits => "amendment waits",
            What::AmendmentRefused => "amendment refused",
            What::AmendmentNotKept => "amendment not kept",
        }
    }

    /// Its words on one line.
    fn told(&self) -> String {
        one_line(self.words.as_deref().unwrap_or_default())
    }

    /// What its agent does, by its stage, and what it was given.
    fn does(&self) -> String {
        let who = match self.agent.as_deref() {
            None => "Rollway",
            Some("claude") => "a Claude",
            Some(program) => program,
        };
        let given = self.given.as_ref().filter(|_| self.shown.again.is_none());
        let does = match (&self.shown.again, self.stage.as_deref()) {
            (Some(Again::GoesOn), _) => "goes on".to_owned(),
            (Some(Again::Mends(None)), _) => "mends it".to_owned(),
            (Some(Again::Mends(Some(number))), _) => format!("mends it, {}", try_words(*number)),
            _ if self.agent.is_none() => "works".to_owned(),
            _ if given.is_some_and(|given| !given.words) => "plans".to_owned(),
            (None, Some("propose" | "plan")) => "plans".to_owned(),
            (None, Some("code" | "apply")) => "writes".to_owned(),
            (None, _) => "works".to_owned(),
        };
        let with = given.map(|given| match (given.words, rules(&given.claims)) {
            (true, None) => ", with your words".to_owned(),
            (true, Some(rules)) => format!(", with your words and the {rules}"),
            (false, None) => String::new(),
            (false, Some(rules)) => format!(", with the {rules}"),
        });
        format!("{who} {does}{}", with.unwrap_or_default())
    }

    /// That its agent is done, with its commits and how long it took.
    fn done(&self) -> String {
        let count = self.commits.map(|commits| match commits {
            0 => "no commit".to_owned(),
            1 => "1 commit".to_owned(),
            more => format!("{more} commits"),
        });
        let began = moment_of(self.started_at.as_deref());
        let took = began
            .zip(moment_of(self.finished_at.as_deref()))
            .map(|(began, ended)| (ended - began).whole_seconds().max(0));
        let took = took.map(|took| format!("in {}", length(took)));
        let more: Vec<String> = count.into_iter().chain(took).collect();
        if more.is_empty() {
            "done".to_owned()
        } else {
            format!("done, {}", more.join(" "))
        }
    }

    /// Where it landed, and at which commit.
    fn landed(&self) -> String {
        let on = match self.branch.as_deref() {
            None | Some("") => None,
            Some(branch) if branch.starts_with("bolt/") => Some("on the bolt".to_owned()),
            Some(branch) => Some(format!("on {branch}")),
        };
        let commit = self.commit.as_deref();
        let commit = commit.map(|commit| commit.get(..7).unwrap_or(commit).to_owned());
        let parts: Vec<String> = on.into_iter().chain(commit).collect();
        if parts.is_empty() {
            self.told()
        } else {
            parts.join(", ")
        }
    }

    /// The question, and whom it is for; none where it waits for another
    /// move.
    fn asked(&self) -> Option<String> {
        let who = match self.shown.asks.as_ref()? {
            Asks::You => "you",
            Asks::Role(role) => role,
        };
        let words = self.told();
        Some(if words.is_empty() {
            format!("asks {who}")
        } else {
            format!("asks {who}: \"{words}\"")
        })
    }

    /// The command that the text gives: none that a role is to run.
    fn answered_by(&self) -> Option<&str> {
        let is_yours = !matches!(self.shown.asks, Some(Asks::Role(_)));
        self.command.as_deref().filter(|_| is_yours)
    }

    /// Each check that failed it, with why where sluice says so, and the
    /// command that shows what the others printed.
    fn failed(&self) -> Option<(Vec<Failing>, Option<String>)> {
        let failed = self.shown.failed.as_ref()?;
        let checks = failed.checks.iter().map(|each| {
            let line = format!("{} failed", each.check);
            let why = one_line(each.why.as_deref().unwrap_or_default());
            (behind(&line, &why), why.is_empty())
        });
        let checks: Vec<Failing> = checks.collect();
        let is_unsaid = checks.iter().any(|(_, is_unsaid)| *is_unsaid);
        let shows = is_unsaid.then(|| format!("sluice wait {}", failed.submission));
        (!checks.is_empty()).then_some((checks, shows))
    }

    /// What happened, as both drawings say it: none where the record has
    /// nothing but its words, or a drawing of its own.
    fn says(&self) -> Option<String> {
        Some(match self.change {
            What::Stage => self.does(),
            What::Wrote => behind("wrote", self.subject.as_deref().unwrap_or_default()),
            What::Tasks => match &self.tasks {
                Some(tally) => format!("{} of {} tasks done", tally.done, tally.total),
                None => self.told(),
            },
            What::Done => self.done(),
            What::MergeRequested => {
                let asked = "Sluice is asked to merge it";
                // That flume holds the ask by no number, where it does.
                match self.told().split_once("; ") {
                    Some((_, more)) => format!("{asked}; {more}"),
                    None => asked.to_owned(),
                }
            }
            What::MergeCanceled => "a new unit joined it, so it is not merged yet".to_owned(),
            What::UnderTest => "Sluice tests it".to_owned(),
            What::Held => self.hold.as_ref()?.line(),
            What::Waits => self.asked()?,
            _ => return None,
        })
    }

    /// The record in plain text: one part, which begins with its first word,
    /// the unit's title and what happened, and ends with the command that
    /// answers it. The look wraps it at its width, so a line past its first
    /// begins with any word.
    pub fn plain(&self) -> Page {
        if self.is_of_no_unit() {
            return pages::plain(self.words.as_deref().unwrap_or_default());
        }
        let mut command = self.answered_by().map(str::to_owned);
        let mut label = ": ";
        let drop = self.drop_command.as_deref();
        if let (Some(_), Some(_)) = (&command, drop) {
            label = "; try it again: ";
        }
        let happened = match (self.change, self.says()) {
            (What::Held, Some(says)) => {
                let says = says.strip_prefix("held").unwrap_or(&says);
                let says = says.trim_start_matches(", ");
                behind(says, &self.told())
            }
            (_, Some(says)) => says,
            (What::Started, None) => {
                let branch = self.branch.as_deref().unwrap_or_default();
                let from = (!branch.is_empty()).then(|| format!("from {branch}"));
                from.unwrap_or_default()
            }
            (What::Landed, None) => self.landed(),
            (What::SentBack, None) => match self.failed() {
                Some((checks, shows)) => {
                    if shows.is_some() {
                        (command, label) = (shows, "; why: ");
                    }
                    let checks: Vec<String> = checks.into_iter().map(|(line, _)| line).collect();
                    checks.join("; ")
                }
                None => self.told(),
            },
            _ => self.told(),
        };
        let happened = match self.known() {
            Some(known) if happened.is_empty() => known,
            Some(known) => format!("{happened} ({known})"),
            None => happened,
        };
        let mut text = format!("{:<9} {}", self.word(), self.title());
        if !happened.is_empty() {
            text.push_str(&format!("  {happened}"));
        }
        let mut page = match (command, drop) {
            (Some(command), Some(drop)) => {
                let command = pages::command(&format!("{text}{label}"), &command);
                pages::one(pages::or(command, " or drop it: ", drop))
            }
            (Some(command), None) => {
                pages::one(pages::command(&format!("{text}{label}"), &command))
            }
            (None, Some(drop)) => pages::one(pages::command(&format!("{text}; drop it: "), drop)),
            (None, None) => pages::one(Words::new(Weight::Plain, text)),
        };
        if let Some(before) = self.before() {
            page.push(Words::new(Weight::Plain, before).inset(10));
        }
        page
    }

    /// What it waited for before the hold on it, in words.
    fn before(&self) -> Option<String> {
        let before = self.hold.as_ref()?.before.as_deref()?;
        Some(format!("before the hold: {}", one_line(before)))
    }

    /// Adds to `page` what a terminal with color gives of the record under the
    /// unit's title, its first line behind `time`.
    pub fn lines(&self, page: &mut Page, time: &str) {
        let mut answers = "run: ";
        let (state, words) = match (self.change, self.says()) {
            _ if self.is_of_no_unit() => {
                page.push(Words::new(Weight::Plain, self.told()));
                return;
            }
            (What::Started, _) => return,
            (What::Wrote | What::Tasks, says) => {
                page.push(Line::words(time, says.unwrap_or_default()));
                return;
            }
            (What::SentBack, _) => {
                self.sent_back(page, time);
                return;
            }
            (What::Waits, Some(says)) => {
                answers = "answer: ";
                let is_yours = matches!(self.shown.asks, Some(Asks::You));
                (if is_yours { State::Waits } else { State::Next }, says)
            }
            (What::Waits, None) => (State::Waits, behind("waits for you", &self.told())),
            (What::Held, says) => (State::Next, says.unwrap_or_default()),
            (What::Done, says) => (State::Done, says.unwrap_or_default()),
            (What::MergeCanceled, says) => (State::Next, says.unwrap_or_default()),
            (_, Some(says)) => (State::AtWork, says),
            (What::Landed, None) => {
                let is_merged = self.branch.is_some() || self.commit.is_some();
                let landed = match (is_merged, self.landed()) {
                    (true, landed) => format!("landed {landed}"),
                    (false, words) => behind("landed", &words),
                };
                (State::Done, landed.trim_end().to_owned())
            }
            (What::GoesOn, None) => (State::AtWork, behind(self.word(), &self.told())),
            (What::Amended, None) => (State::Done, behind(self.word(), &self.told())),
            (What::AmendmentWaits, None) => (State::Next, behind(self.word(), &self.told())),
            (_, None) => (State::Failed, behind(self.word(), &self.told())),
        };
        page.push(Line::state(time, state, words));
        let reason = self.words.as_deref().filter(|_| self.hold.is_some());
        for line in reason.unwrap_or_default().lines() {
            if !line.trim().is_empty() {
                page.push(Line::words("", line.trim()));
            }
        }
        if let Some(before) = self.before() {
            page.push(Line::words("", before));
        }
        if self.drop_command.is_some() {
            answers = "try it again: ";
        }
        if let Some(command) = self.answered_by() {
            page.push(under(answers, command));
        }
        if let Some(drop) = &self.drop_command {
            page.push(under("drop it: ", drop));
        }
    }

    /// Adds a line for each check that failed it, and under the last one with
    /// no reason the command that shows what it printed; the words of the
    /// merge queue where sluice names no check.
    fn sent_back(&self, page: &mut Page, time: &str) {
        let Some((checks, shows)) = self.failed() else {
            let words = behind(self.word(), &self.told());
            page.push(Line::state(time, State::Failed, words));
            return;
        };
        let last = checks.iter().rposition(|(_, is_unsaid)| *is_unsaid);
        for (at, (line, _)) in checks.iter().enumerate() {
            page.push(Line::state(
                if at == 0 { time } else { "" },
                State::Failed,
                line,
            ));
            if let (Some(shows), true) = (&shows, last == Some(at)) {
                page.push(under("why: ", shows));
            }
        }
    }
}

/// `command` behind `label`, under the words of a record.
fn under(label: &str, command: &str) -> Command {
    Command::new(label, pages::pieces(command)).inset(UNDER)
}

/// The records of a run as a terminal with color gives them, one below the
/// other.
#[derive(Clone, Debug, Default)]
pub struct Scroll {
    offset: Option<UtcOffset>,
    /// The repository and the title of the unit of the last record.
    of: Option<(String, String)>,
    /// The time of day that stands last.
    time: String,
}

impl Scroll {
    /// The records on a clock at `offset`, or in UTC where the host gives
    /// none.
    pub fn at(offset: Option<UtcOffset>) -> Scroll {
        Scroll {
            offset,
            ..Scroll::default()
        }
    }

    /// The time of day of `at`, with no half of the day: a person reads it
    /// beside the others.
    fn time_of(&self, at: Option<&str>) -> String {
        let time = moment_of(at).map(|at| time_of_day(at, self.offset));
        let time = time.unwrap_or_default();
        let time = time.split(' ').next().unwrap_or_default();
        time.to_owned()
    }

    /// The page of `change`, the next record.
    pub fn page(&mut self, change: &Change) -> Page {
        let mut page = Page::new();
        if change.is_of_no_unit() {
            change.lines(&mut page, "");
            return page;
        }
        let time = self.time_of(change.shown.at.as_deref());
        let heading = change.shown.heading.as_deref();
        let of = heading.unwrap_or_else(|| change.title());
        let of = (change.repository.clone(), of.to_owned());
        if self.of.as_ref() != Some(&of) {
            page.blank();
            page.push(Line::title(&time, &of.1));
            self.time.clone_from(&time);
            self.of = Some(of);
        }
        let is_new = self.time != time;
        change.lines(&mut page, if is_new { &time } else { "" });
        if is_new && change.change != What::Started {
            self.time = time;
        }
        page
    }
}

/// How many units of the plan a run works on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Works {
    pub at_work: usize,
    pub to_come: usize,
}

impl Works {
    /// The first line of a run in a terminal, or none where no unit is left.
    pub fn page(&self) -> Option<Page> {
        let units = match self.at_work + self.to_come {
            0 => return None,
            1 => "1 unit".to_owned(),
            more => format!("{more} units"),
        };
        let note = counts(&[(self.at_work, "at work"), (self.to_come, "to come")]);
        let heading = Heading::new(format!("Rollway works on {units}"));
        Some(pages::one(heading.note(note.join(", "))))
    }
}

/// Each count of `counts` that is not 0, with what it counts.
fn counts(counts: &[(usize, &str)]) -> Vec<String> {
    let counts = counts.iter().filter(|(count, _)| *count > 0);
    counts.map(|(count, of)| format!("{count} {of}")).collect()
}

/// What an agent does while nothing new comes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Doing {
    pub unit: String,
    pub stage: String,
    pub began: Option<OffsetDateTime>,
    /// What it waits for that it started, or none where it works.
    pub waits: Option<OwnTask>,
}

/// What the places of a follow do now, as its last look found them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Now {
    pub doing: Vec<Doing>,
    /// How many ask the person, how many an agent, and how many are held.
    pub asks_you: usize,
    pub asks_an_agent: usize,
    pub on_hold: usize,
    /// Since when no agent works, or none where one does.
    pub idle_since: Option<OffsetDateTime>,
}

impl Now {
    /// Adds what a place does or waits for, as it was `told`.
    pub(super) fn adds(&mut self, told: &Told) {
        let (doing, waits) = told.goes();
        self.doing.extend(doing.cloned());
        let Some(waits) = waits else { return };
        if waits.change == What::Held {
            self.on_hold += 1;
        } else if matches!(waits.shown.asks, Some(Asks::Role(_))) {
            self.asks_an_agent += 1;
        } else {
            self.asks_you += 1;
        }
    }

    /// The last line of a terminal at the moment `now`: how many agents work,
    /// and for how long the longest, then what waits; none where nothing works
    /// and nothing waits. Where nobody knows since when one works, it says for
    /// how long this command has `watched`.
    pub(super) fn line(&self, now: OffsetDateTime, watched: Duration) -> Option<Live> {
        let since = |began: OffsetDateTime| Duration::try_from(now - began).unwrap_or_default();
        let wait = counts(&[
            (
                self.asks_you,
                if self.asks_you == 1 {
                    "asks you"
                } else {
                    "ask you"
                },
            ),
            (
                self.asks_an_agent,
                if self.asks_an_agent == 1 {
                    "asks an agent"
                } else {
                    "ask an agent"
                },
            ),
            (self.on_hold, "held"),
        ]);
        let more: String = wait.iter().map(|each| format!(", {each}")).collect();
        if let [Doing {
            waits: Some(own), ..
        }] = &self.doing[..]
        {
            let what = own.description.iter();
            let what: String = what.map(|what| format!(": {what}")).collect();
            let waits = "1 waits for what it started";
            return Some(match own.since {
                Some(began) => Live::new(waits, since(began), format!(" ago{what}{more}")),
                None => Live::new(format!("{waits}{what}, watched for"), watched, more),
            });
        }
        let first = self.doing.iter().filter_map(|each| each.began).min();
        Some(match (self.doing.len(), first) {
            (0, _) if wait.is_empty() => return None,
            (0, _) => {
                let idle = self.idle_since.map_or(watched, since);
                Live::new("nothing at work for", idle, more)
            }
            (count, Some(began)) => Live::new(format!("{count} at work for"), since(began), more),
            (count, None) => Live::new(format!("{count} at work, watched for"), watched, more),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_length_of_time() {
        for (seconds, expected) in [
            (0, "0 s"),
            (40, "40 s"),
            (60, "1 min"),
            (220, "3 min 40 s"),
            (3600, "1 h"),
            (3900, "1 h 5 min"),
        ] {
            assert_eq!(length(seconds), expected);
        }
    }

    #[test]
    fn the_word_of_a_try() {
        for (number, expected) in [
            (2, "second try"),
            (10, "tenth try"),
            (11, "11th try"),
            (21, "21st try"),
            (102, "102nd try"),
        ] {
            assert_eq!(try_words(number), expected);
        }
    }
}

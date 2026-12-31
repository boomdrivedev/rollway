//! What a follow reads of flume of the places that it follows, each in a
//! task of its own, so that a slow read of one place holds back neither
//! another place nor flume's launches and ends
//! (a-call-that-can-wait-never-holds-a-queue).
//!
//! A read asks for the place's one line, [`flume::line`], and for the head
//! of its branch in the host's clone. The whole status costs flume many
//! times as much, so it is asked only where the line gives something new to
//! say that the line has no words for: another stage or run, another state,
//! or a state in which the place can wait for a person. Else the status that
//! was read last stands, with the head and the tasks of now.
//!
//! A read counts as slow once it runs longer than the family's limit for a
//! try, and goes on: its answer is taken at the look after it came.
//!
//! A stage that a restart or a sign-out cut off is asked for again here too,
//! by the key that flume gives its question, so that one stop gives one retry
//! (rollway-has-a-resident-rollway-host). Each ask is a task of its own, which
//! no look waits for, and the place is read again before a second one
//! (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated). A
//! [`Retry`] is kept for as long as its question stands, and nowhere else: a
//! new follow finds all that it needs in flume's answers.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use rollway_rules::cut_off::{is_the_persons, Asked};
use tokio::task::JoinHandle;
use tokio::time::Instant;
use weir_bounded::{Halt, TRY_FOR};
use weir_resident::children::{Call, Ended, Run};

use super::follow::{Change, Followed};
use super::planned::Answered;
use super::Host;
use crate::commits;
use crate::flume::{self, CutOffStage, FailedChecks, Line, Place, Queued, Unlaunched, STATUS_FOR};
use crate::programs::Programs;
use crate::sluice;

/// How long a look waits for a read that it began: a flume that is not busy
/// answers within it, and the look then says what the read gave.
const GRACE: Duration = Duration::from_secs(2);

/// How long a place is not asked for again after a read that flume did not
/// answer, how long a whole status stands of a place whose line stays the
/// same and that can wait for a person, and how long after an ask for the
/// retry of a stage ended the next one begins.
const AGAIN: Duration = Duration::from_secs(30);

/// An ask for the end of a place, under way.
type Ending = (Answered, Halt, JoinHandle<Result<(), String>>);

/// The ends that a follow asks of flume for the places of answered planning
/// runs, each in a task of its own, as flume's status says which place it is.
pub(super) struct Endings {
    run: Arc<dyn Run>,
    under_way: Vec<Ending>,
    /// The ids of those that flume took.
    taken: BTreeSet<String>,
}

impl Drop for Endings {
    fn drop(&mut self) {
        self.under_way.iter().for_each(|(_, halt, _)| halt.halt());
    }
}

impl Endings {
    /// Asks for the end of each of `answered` that was not asked for, and
    /// gives each that flume refused, by its id, with why. One that flume did
    /// not answer in time is asked for again with the next pass.
    pub(super) async fn ask(&mut self, answered: Vec<Answered>) -> Vec<(String, Change)> {
        let mut grace = Duration::ZERO;
        for place in answered {
            let is_asked = self.taken.contains(&place.id)
                || self
                    .under_way
                    .iter()
                    .any(|(each, _, _)| each.id == place.id);
            if is_asked {
                continue;
            }
            grace = GRACE;
            let halt = Halt::default();
            let (run, until, ends) = (Arc::clone(&self.run), halt.clone(), place.clone());
            let task = tokio::task::spawn_blocking(move || ends.end(&*run, &until, STATUS_FOR));
            self.under_way.push((place, halt, task));
        }
        let mut left = Vec::new();
        for (place, halt, mut task) in std::mem::take(&mut self.under_way) {
            let Ok(ended) = tokio::time::timeout(grace, &mut task).await else {
                self.under_way.push((place, halt, task));
                continue;
            };
            match ended.unwrap_or_else(|error| Err(format!("the ask for it broke off: {error}"))) {
                Ok(()) => {
                    self.taken.insert(place.id);
                }
                Err(why) if flume::is_slow(&why) => {}
                Err(why) => left.push(place.left(&why)),
            }
        }
        left
    }

    /// Whether an ask waits for flume.
    pub(super) fn is_under_way(&self) -> bool {
        self.under_way
            .iter()
            .any(|(_, _, task)| !task.is_finished())
    }
}

/// The child call of a host, shared by the tasks that read.
struct Shared(Arc<dyn Run>);

impl Run for Shared {
    fn output(&self, call: Call, halt: &Halt) -> io::Result<Ended> {
        self.0.output(call, halt)
    }
}

/// The reads of a follow's places, by the name that the follow gives each,
/// and the retries of their stages that a stop cut off. Those under way end
/// with it.
pub(super) struct Reads {
    run: Arc<dyn Run>,
    places: BTreeMap<String, Reading>,
    retries: BTreeMap<String, Retry>,
}

/// The asks for the retry of a stage that a stop cut off, of one question.
struct Retry {
    question: CutOffStage,
    /// When the first ask began.
    since: Instant,
    refused_in_a_row: u32,
    /// flume's words where it refused the last ask that it answered with a
    /// refusal.
    refusal: Option<String>,
    under_way: Option<Asking>,
    rests_until: Option<Instant>,
    /// Why flume did not start the stage, once the question is left to the
    /// person.
    left: Option<String>,
}

/// An ask for a retry under way, which ends once nobody waits for it.
struct Asking {
    halt: Halt,
    task: JoinHandle<Result<(), Unlaunched>>,
}

impl Drop for Asking {
    fn drop(&mut self) {
        self.halt.halt();
    }
}

/// A stage that a stop cut off and that the run has flume start again.
pub(super) struct Again {
    pub(super) question: CutOffStage,
    /// Why flume did not start it, where the question is left to the person.
    pub(super) left: Option<String>,
}

/// What a look at a place finds.
pub(super) enum Found {
    /// The place, or none where flume holds none.
    Place {
        place: Option<Box<Place>>,
        /// Whether flume was slow to give it.
        is_late: bool,
    },
    /// flume refused the read in these words.
    Refused(String),
    /// Its read is under way.
    Nothing,
    /// flume is slow to answer, and nothing is new.
    Slow,
}

/// What is known of a place, and its read under way.
#[derive(Default)]
struct Reading {
    unit: Option<Followed>,
    /// The line at which `place` was read, and when.
    line: Option<(Line, Instant)>,
    place: Option<Place>,
    under_way: Option<UnderWay>,
    rests_until: Option<Instant>,
}

/// A read, which ends once nobody waits for it.
struct UnderWay {
    since: Instant,
    halt: Halt,
    task: JoinHandle<Result<Option<Given>, String>>,
}

impl Drop for UnderWay {
    fn drop(&mut self) {
        self.halt.halt();
    }
}

/// What a read gives of a place that flume holds.
struct Given {
    line: Line,
    head: Option<String>,
    /// Its whole status, or none where the one that was read last stands.
    place: Option<Place>,
}

impl Reads {
    /// The reads through the child call of `host`, which it shares from now
    /// on.
    pub(super) fn of(host: &mut Host) -> Reads {
        let run = std::mem::replace(&mut host.run, Box::new(Programs::new(None)));
        let run: Arc<dyn Run> = Arc::from(run);
        host.run = Box::new(Shared(Arc::clone(&run)));
        Reads {
            run,
            places: BTreeMap::new(),
            retries: BTreeMap::new(),
        }
    }

    /// The ends asked of the same flume.
    pub(super) fn endings(&self) -> Endings {
        Endings {
            run: Arc::clone(&self.run),
            under_way: Vec::new(),
            taken: BTreeSet::new(),
        }
    }

    /// Ends each read and each ask for a retry, and forgets each place, but
    /// those of the names for which `is` holds.
    pub(super) fn keep(&mut self, is: impl Fn(&str) -> bool) {
        self.places.retain(|name, _| is(name));
        self.retries.retain(|name, _| is(name));
    }

    /// Takes the answer to the ask for the retry of a stage of the place
    /// `name`, where one came, and forgets what was read of the place before
    /// it. It waits for none.
    pub(super) async fn hear(&mut self, name: &str) {
        let Some(retry) = self.retries.get_mut(name) else {
            return;
        };
        let has_ended = |asking: &mut Asking| asking.task.is_finished();
        let Some(mut asking) = retry.under_way.take_if(has_ended) else {
            return;
        };
        let answer = (&mut asking.task).await;
        let broke = |error| Err(format!("the ask for the retry broke off: {error}").into());
        retry.takes(answer.unwrap_or_else(broke));
        self.forget(name);
    }

    /// Has flume start the stage of `unit`, named `name`, again that a stop cut
    /// off, as `place` of `drive` was just read, and gives that stage; or none
    /// where the place waits for nothing of the kind. It waits for no answer.
    pub(super) fn start_again(
        &mut self,
        name: &str,
        unit: &Followed,
        drive: &str,
        place: &Place,
    ) -> Option<Again> {
        let Some(question) = place.cut_off() else {
            // flume can be at work on an ask still, whose place then shows no
            // question, so that ask goes on to its answer.
            let is_over = |retry: &mut Retry| retry.under_way.is_none();
            if self.retries.get_mut(name).is_some_and(is_over) {
                self.retries.remove(name);
            }
            return None;
        };
        let is_another = |retry: &Retry| retry.question != question;
        if self.retries.get(name).is_none_or(is_another) {
            let retry = Retry::of(question.clone());
            self.retries.insert(name.to_owned(), retry);
        }
        let retry = self.retries.get_mut(name)?;
        if retry.under_way.is_none() && !retry.rests() {
            retry.under_way = Some(retry.begin(&self.run, unit, drive, place));
        }
        Some(Again {
            question,
            left: retry.left(),
        })
    }

    /// Forgets the place `name`, which Rollway changed: what was read of it
    /// before says nothing of now.
    pub(super) fn forget(&mut self, name: &str) {
        self.places.remove(name);
    }

    /// The place `name` as it was read last.
    pub(super) fn last(&self, name: &str) -> Option<&Place> {
        self.places.get(name)?.place.as_ref()
    }

    /// Looks at the place `unit`, named `name`: begins its read where none
    /// is under way, and gives what came of it.
    pub(super) async fn look(&mut self, name: &str, unit: &Followed) -> Found {
        let run = &self.run;
        let reading = self.places.entry(name.to_owned()).or_default();
        if reading.unit.as_ref() != Some(unit) {
            *reading = Reading {
                unit: Some(unit.clone()),
                ..Reading::default()
            };
        }
        let mut grace = Duration::ZERO;
        let mut under_way = match reading.under_way.take() {
            Some(under_way) => under_way,
            None if reading.rests() => return Found::Slow,
            None => {
                grace = GRACE;
                reading.begin(run, unit)
            }
        };
        let Ok(ended) = tokio::time::timeout(grace, &mut under_way.task).await else {
            let is_slow = under_way.since.elapsed() >= TRY_FOR;
            reading.under_way = Some(under_way);
            return if is_slow { Found::Slow } else { Found::Nothing };
        };
        let is_late = under_way.since.elapsed() >= TRY_FOR;
        let given = ended.unwrap_or_else(|error| Err(format!("the read of it broke off: {error}")));
        match given {
            Ok(Some(given)) => Found::Place {
                place: reading.take(given).map(Box::new),
                is_late,
            },
            Ok(None) => {
                (reading.line, reading.place) = (None, None);
                Found::Place {
                    place: None,
                    is_late,
                }
            }
            Err(why) if flume::is_slow(&why) => {
                reading.rests_until = Some(Instant::now() + AGAIN);
                Found::Slow
            }
            Err(why) => Found::Refused(why),
        }
    }
}

impl Retry {
    fn of(question: CutOffStage) -> Retry {
        Retry {
            question,
            since: Instant::now(),
            refused_in_a_row: 0,
            refusal: None,
            under_way: None,
            rests_until: None,
            left: None,
        }
    }

    fn rests(&self) -> bool {
        self.rests_until.is_some_and(|until| Instant::now() < until)
    }

    /// Begins an ask in a task of its own: flume's store gives the key of the
    /// question, and the retry names it.
    fn begin(&self, run: &Arc<dyn Run>, unit: &Followed, drive: &str, place: &Place) -> Asking {
        let halt = Halt::default();
        let (run, until, drive) = (Arc::clone(run), halt.clone(), drive.to_owned());
        let (folder, name) = (unit.folder.clone(), unit.place.clone());
        let id = place.store_id.clone().or_else(|| unit.id.clone());
        let question = self.question.clone();
        let task = tokio::task::spawn_blocking(move || {
            let CutOffStage { stage, since, .. } = &question;
            let refused = |words: &str| Unlaunched {
                words: words.to_owned(),
                is_refusal: true,
            };
            let id = id.ok_or_else(|| refused("flume does not say which place of its store it is"));
            let key = flume::question(&*run, &until, &drive, &id?, stage, *since)?;
            let key = key.ok_or_else(|| refused("flume's store holds no question of this stage"));
            flume::retry(&*run, &until, &folder, &name, &key?)
        });
        #[cfg(test)]
        let task = {
            let late = super::follow::world::retry_late();
            tokio::spawn(async move {
                let answer = task.await.unwrap();
                tokio::time::sleep(late).await;
                answer
            })
        };
        Asking { halt, task }
    }

    /// Takes the answer to an ask. One that flume gave no answer to says
    /// nothing of the retry.
    fn takes(&mut self, answer: Result<(), Unlaunched>) {
        self.rests_until = Some(Instant::now() + AGAIN);
        match answer {
            Err(why) if why.is_refusal => {
                self.refused_in_a_row += 1;
                self.refusal = Some(why.words);
            }
            _ => self.refused_in_a_row = 0,
        }
    }

    /// Why flume did not start the stage, once the question is left to the
    /// person: the words of that moment from then on, so that they are said
    /// once.
    fn left(&mut self) -> Option<String> {
        let asked = Asked {
            refused_in_a_row: self.refused_in_a_row,
            for_: self.since.elapsed(),
        };
        if self.left.is_none() && is_the_persons(&asked) {
            self.left = Some(match &self.refusal {
                Some(words) => format!("Flume did not start it again: {words}"),
                None => "Flume gave no answer to the retry for 30 minutes".to_owned(),
            });
        }
        self.left.clone()
    }
}

impl Reading {
    fn rests(&self) -> bool {
        self.rests_until.is_some_and(|until| Instant::now() < until)
    }

    /// Begins the read of `unit` in a task of its own.
    fn begin(&self, run: &Arc<dyn Run>, unit: &Followed) -> UnderWay {
        let halt = Halt::default();
        let (run, unit, until) = (Arc::clone(run), unit.clone(), halt.clone());
        // The line says nothing of the branch's head, at which the merge of a
        // bolt that nobody asked for is asked for next.
        let is_unasked = self.place.as_ref().is_some_and(|place| {
            let given = place.submission.as_ref();
            place.is_unsubmitted() || given.is_some_and(|given| given.is_withdrawn())
        });
        let known = self.line.clone().filter(|_| !is_unasked);
        let known = known
            .filter(|(line, at)| line.goes_on() || at.elapsed() < AGAIN)
            .map(|(line, _)| line);
        let failed = self.place.as_ref().and_then(|place| place.failed.clone());
        let read =
            tokio::task::spawn_blocking(move || read(&*run, &until, &unit, known.as_ref(), failed));
        #[cfg(test)]
        let read = {
            let late = super::follow::world::late();
            tokio::spawn(async move {
                let given = read.await.unwrap();
                tokio::time::sleep(late).await;
                given
            })
        };
        UnderWay {
            since: Instant::now(),
            halt,
            task: read,
        }
    }

    /// Takes what a read gave, and gives the place as it is now.
    fn take(&mut self, given: Given) -> Option<Place> {
        let Given { line, head, place } = given;
        match place {
            Some(place) => {
                self.line = Some((line, Instant::now()));
                self.place = Some(place);
            }
            None => {
                let place = self.place.as_mut()?;
                place.head = head.or(place.head.take());
                if let Some(tasks) = line.tasks() {
                    place.tasks = tasks;
                }
                // The line does not say whether the agent waits for what it
                // started, so nothing says that it still does.
                if let Some(agent) = &mut place.agent {
                    agent.own_work.clear();
                }
            }
        }
        self.place.clone()
    }
}

/// Reads the place of `unit`, whose last status was read at the line
/// `known`; none where flume holds none. `failed` holds the checks of the
/// failed submission that sluice was asked for last, which it is asked for
/// once.
fn read(
    run: &dyn Run,
    halt: &Halt,
    unit: &Followed,
    known: Option<&Line>,
    failed: Option<FailedChecks>,
) -> Result<Option<Given>, String> {
    let (folder, place) = (&unit.folder, &unit.place);
    let Some(line) = flume::line(run, halt, STATUS_FOR, folder, place)? else {
        return Ok(None);
    };
    if known.is_some_and(|known| known.is_at_the_same(&line)) {
        let head = branch(place).and_then(|branch| commits::head(run, folder, &branch));
        return Ok(Some(Given {
            line,
            head,
            place: None,
        }));
    }
    let mut place = flume::status_within(run, halt, STATUS_FOR, folder, place)?;
    if let Some(place) = &mut place {
        place.failed = failed_of(run, halt, folder, place, failed);
    }
    Ok(place.map(|place| Given {
        line,
        head: None,
        place: Some(place),
    }))
}

/// The checks that failed the submission of `place`, or none where none
/// failed: those of `known`, where it is of that submission, else as sluice
/// gives them. It is of no check where sluice does not give any.
fn failed_of(
    run: &dyn Run,
    halt: &Halt,
    folder: &Path,
    place: &Place,
    known: Option<FailedChecks>,
) -> Option<FailedChecks> {
    let given = place.submission.as_ref()?;
    let (submission, queued) = given.queued()?;
    if !matches!(queued, Queued::Failed(_)) {
        return None;
    }
    if known
        .as_ref()
        .is_some_and(|known| known.submission == submission)
    {
        return known;
    }
    Some(FailedChecks {
        submission: submission.to_owned(),
        checks: sluice::failed(run, halt, folder, submission, given.target()),
    })
}

/// The branch of the place `place`, its name `<kind>--<name>` or its
/// location, whose folder has that name.
fn branch(place: &str) -> Option<String> {
    let (kind, name) = place.rsplit('/').next()?.split_once("--")?;
    Some(format!("{kind}/{name}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_branch_of_a_place() {
        for (place, expected) in [
            ("change--the-unit", Some("change/the-unit")),
            (
                "/places/fix--main--the-unit-1",
                Some("fix/main--the-unit-1"),
            ),
            ("tidy", None),
        ] {
            assert_eq!(branch(place).as_deref(), expected, "{place}");
        }
    }
}

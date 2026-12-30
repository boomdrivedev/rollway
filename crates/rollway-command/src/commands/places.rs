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

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use tokio::task::JoinHandle;
use tokio::time::Instant;
use weir_bounded::{Halt, TRY_FOR};
use weir_resident::children::{Call, Ended, Run};

use super::follow::{Change, Followed};
use super::planned::Answered;
use super::Host;
use crate::commits;
use crate::flume::{self, FailedChecks, Line, Place, Queued, STATUS_FOR};
use crate::programs::Programs;
use crate::sluice;

/// How long a look waits for a read that it began: a flume that is not busy
/// answers within it, and the look then says what the read gave.
const GRACE: Duration = Duration::from_secs(2);

/// How long a place is not asked for again after a read that flume did not
/// answer, and how long a whole status stands of a place whose line stays the
/// same and that can wait for a person.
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

/// The reads of a follow's places, by the name that the follow gives each.
/// Those under way end with it.
pub(super) struct Reads {
    run: Arc<dyn Run>,
    places: BTreeMap<String, Reading>,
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

    /// Ends each read, and forgets each place, but those of the names for
    /// which `is` holds.
    pub(super) fn keep(&mut self, is: impl Fn(&str) -> bool) {
        self.places.retain(|name, _| is(name));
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

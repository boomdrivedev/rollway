//! The base places of a drive's bolts: what Rollway knows of each from
//! flume's store, and what a pass asks of flume for them. A bolt's place
//! makes its branch before its first unit starts, and is merged into its
//! repository's branch once its units have ended
//! (a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended). What is
//! due of a bolt, and which of flume's records are of it, are the rules' to
//! say ([`rollway_rules::due`], [`rollway_rules::records`]).
//!
//! A bolt starts as a unit does: the plan holds its start, with the id of its
//! launch, before flume is asked for the place
//! (a-unit-starts-in-the-plan-before-its-launch-is-asked-for). A place is the
//! bolt's by that id alone, whatever its name, so one that a person launched by
//! hand is not (a-launch-belongs-to-the-unit-whose-start-names-its-id). A bolt
//! whose launch ended with nothing merged came back, in the plan too, and
//! has no place until a member's retry ([`super::back`]). A pass records the
//! branch as made once flume's store shows the place, by the number and the
//! time of the launch's own record there
//! (a-bolt-starts-at-its-yes-and-lands-once-its-units-have-ended).
//!
//! Rollway's store holds each ask for a bolt's merge by a number,
//! `v1.BoltMergeRequested`, and the cancel of one,
//! `v1.BoltMergeCancelRequested`, each before flume or the merge queue is
//! asked. Where the merge stands is flume's to say, so a pass
//! that stops at any point asks for nothing twice. The number of an ask is
//! the one past the newest that flume's store holds for the bolt's launch, or
//! that Rollway's store wrote before flume was asked.
//!
//! A drop of a bolt, and a policy that has it wait for an approval, take the
//! ask back too, and say whether that came in time ([`take_ask_back`]).

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Duration;

use livestore_schema::Event as _;
use rollway_rules::long_waits::{For, MadeBy, Since, Waits, WaitsOn};
use rollway_rules::records::{branch, has, Head, OfLaunch, Places, Said, Started};
use rollway_rules::{Bolt, BoltPlace, BoltStage, BoltState, Policy, Standing, Unit, UnitState};
use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use tokio::time::Instant;
use weir_bounded::{Halt, TRY_FOR};
use weir_resident::children::Run;
use weir_resident::store::DriveId;

use super::follow::{
    as_going_on, changes, flume_command, waits, Change, Followed, Hold, Told, What, SILENT,
};
use super::known::Known;
use super::places::Endings;
use super::record::Asks;
use super::run::{words_of, Clones};
use super::{command_on, goes_on, moment, next_command, Host, RUN, STATUS};
use crate::background::Folder;
use crate::commits;
use crate::events::v1::UnitAmendment;
use crate::events::{v1, Event};
use crate::flume::{self, Kept, Launch, MergeRequest, Place, Queued, Take, Unlaunched};
use crate::sheet::{lands_under, title_of, titled_goal};
use crate::sluice;
use crate::store::drive_store::{MergeAsk, MergedUnit, Reading, Runs};

/// The kind of a bolt's base place, which Rollway's own plugin holds.
const KIND: &str = "rollway/bolt";

/// Why an ask is flume's to do and no command's to take back.
const NO_NUMBER: &str =
    "flume holds the ask by no number, so no command of Rollway's takes it back";

/// Why a bolt whose units have ended waits for flume to say its head.
pub(super) const NO_HEAD: &str = "flume does not say yet at which commit its branch stands, so its merge is not asked for; the next pass looks again";

/// Why a bolt whose ask found the branch at another commit waits, while
/// flume's status still gives the commit of that ask.
pub(super) const LEFT_HEAD: &str = "flume found its branch at another commit than its status gives, so its merge is not asked for; the next pass looks again";

/// What is said of a head that flume names no landing and no take for: it
/// can be work by hand, or a take that a newer one hides.
const UNKNOWN_HEAD: &str = "flume does not say what put that commit there";

/// How long a follow sees a branch at one commit that flume names nothing for
/// before it asks a person: for a moment flume can hold a take of the base as
/// withdrawn and not know the one that follows it yet.
const LASTS: Duration = Duration::from_secs(60);

/// The same where flume's newest take of the base was withdrawn or refused:
/// flume can read the take that replaced it only some minutes later.
const LASTS_LEFT: Duration = Duration::from_secs(6 * 60);

/// How long a follow waits for the head of a bolt's branch, as long as it does
/// for a flume that is silent.
const NO_HEAD_FOR: Duration = SILENT;

/// How many times flume is asked to take an ask back until it says whether
/// that came in time, and how long lies between two.
const TRIES: u32 = 5;
const TRIES_EVERY: Duration = Duration::from_secs(2);

/// What Rollway knows of the bolts' places.
#[derive(Default)]
pub(super) struct Bolts {
    /// Whether flume's store was read from its start, as the launch of a
    /// bolt's place can be older than Rollway's position.
    pub(super) read: bool,
    /// Each place that flume's records give.
    pub(super) places: Places,
    /// The amendments that the place of each attempt that is over took, by the
    /// attempt's launch, since none is added to them.
    pub(super) over: BTreeMap<String, Vec<UnitAmendment>>,
    /// What flume's store says that each place took, once this pass read it, or
    /// why it did not read.
    pub(super) kept: Option<Result<Kept, String>>,
    /// The launches of the bolts whose place flume made for this command.
    made: BTreeSet<String>,
    /// Why flume refused the priority of a bolt's launch, until the pass
    /// says it.
    pub(super) no_priority: Option<String>,
    /// The launches of which the command said that flume's record gives no
    /// moment for the bolt's branch.
    no_moment: BTreeSet<String>,
    /// Why nothing more is done of a bolt in this pass, by its id.
    pub(super) refused: BTreeMap<String, Change>,
    /// The bolts whose merge this pass did not ask for since the head of the
    /// branch is not known, or moved: a later look at flume can give it.
    pub(super) headless: BTreeSet<String>,
    /// The manual bolts whose head can hold work that the plan does not know.
    unknown: BTreeSet<String>,
    /// The commit that flume names nothing for at which a follow finds the
    /// branch of a bolt, by the bolt's id, and since when.
    unnamed: BTreeMap<String, (String, Instant)>,
    /// Since when the merge of a bolt waits for the head of its branch, by the
    /// bolt's id, with what the last pass that judged it said.
    waiting: BTreeMap<String, (Instant, Change)>,
    /// The head and the take of the base that flume gave of each bolt whose
    /// units have ended when a pass judged it last, by the bolt's id.
    judged: BTreeMap<String, (Option<String>, Option<Take>)>,
    /// The bolts whose place this pass did not read, so that it says nothing
    /// new of their heads.
    unlooked: BTreeSet<String>,
    /// Each unit that merged, as Rollway's store holds it at this pass, or why
    /// that does not read; none where the units of no open bolt have ended.
    pub(super) merged: Option<Result<Vec<MergedUnit>, String>>,
    /// The submission of each bolt whose merge is asked for, by the bolt's
    /// id: its number in the merge queue, and the branch that it lands on.
    submissions: BTreeMap<String, (String, Option<String>)>,
    /// The places that a follow's looks found since the last pass, by the
    /// bolt's id, or none for a single pass, which reads each itself. No pass
    /// of a follow waits for flume's status of a bolt.
    pub(super) looked: Option<BTreeMap<String, Place>>,
    /// The ends that a follow asks for beside its passes, or none for a
    /// single pass, which waits for each.
    pub(super) endings: Option<Endings>,
    /// The launches that a member took back and that need nothing more: flume
    /// dropped the place that it made, or the landing was said.
    pub(super) settled: BTreeSet<String>,
}

/// What a person calls `bolt`: the title of its goal.
pub(super) fn goal_of(bolt: &Bolt) -> String {
    titled_goal(&bolt.goal).0.to_owned()
}

/// The title of the launch of `bolt`'s place, that of its goal, which its
/// landing then says.
fn launch_title(bolt: &Bolt) -> String {
    lands_under(&goal_of(bolt), &bolt.name)
}

/// What Rollway's store holds of the merge of a bolt.
#[derive(Clone, Copy, Default)]
pub(super) struct OfMerge<'a> {
    /// The launch that the bolt's start names, or none where it has not
    /// started.
    pub(super) launch: Option<&'a str>,
    /// The newest ask for it.
    pub(super) ask: Option<&'a MergeAsk>,
}

impl<'a> OfMerge<'a> {
    /// That of the bolt `bolt`, by its id.
    pub(super) fn of(runs: &'a Runs, bolt: &str) -> OfMerge<'a> {
        let started = runs.bolts.get(bolt);
        OfMerge {
            launch: started.and_then(|started| started.launch.as_deref()),
            ask: runs.merge_asks.get(bolt),
        }
    }

    /// Whether `place`, which flume gives by the bolt's name, can be the
    /// bolt's: no other launch than its start's made it.
    fn is_of(self, place: &Place) -> bool {
        let ids = place.launch_id.as_deref().zip(self.launch);
        ids.is_none_or(|(made_by, launch)| made_by == launch)
    }
}

/// The requests to merge that flume's store holds for a bolt's launch, each
/// by its number.
pub(super) struct Numbered {
    launch: String,
    held: Vec<MergeRequest>,
}

impl Numbered {
    /// Those of the launch `launch`, or none where flume knows no `flume
    /// merge`, and so holds no ask by a number.
    pub(super) fn of(run: &dyn Run, drive: &str, launch: &str) -> Result<Option<Numbered>, String> {
        let held = flume::merge_requests(run, drive)?;
        Ok(held.map(|mut held| {
            held.retain(|request| request.launch == launch);
            let launch = launch.to_owned();
            Numbered { launch, held }
        }))
    }

    /// Whether flume found the branch at another commit than `head`, at which
    /// `ask` asked for the merge last.
    pub(super) fn has_left(&self, ask: Option<&MergeAsk>, head: &str) -> bool {
        self.newest().zip(ask).is_some_and(|(newest, ask)| {
            newest.found_another_head()
                && newest.number == ask.number
                && ask.head.as_deref() == Some(head)
        })
    }

    fn newest(&self) -> Option<&MergeRequest> {
        self.held.iter().max_by_key(|request| request.number)
    }

    /// The newest, where flume still works for it.
    pub(super) fn standing(&self) -> Option<&MergeRequest> {
        self.newest().filter(|request| request.stands())
    }

    /// Whether the number of `ask` can be asked by no more: flume ended or
    /// canceled that request, or holds a newer one.
    fn is_spent(&self, ask: &MergeAsk) -> bool {
        self.newest().is_some_and(|newest| {
            newest.number > ask.number
                || newest.number == ask.number && (newest.canceled || !newest.stands())
        })
    }
}

/// The record that `bolt` changed by `change`.
pub(super) fn change_of(bolt: &Bolt, change: What) -> Change {
    Change::of(&bolt.repository, &branch(&bolt.name), change).titled(goal_of(bolt))
}

/// The record that `bolt` started by `started`.
pub(super) fn started_from(bolt: &Bolt, started: &Started) -> Change {
    Change {
        branch: Some(started.branch.clone()),
        ..change_of(bolt, What::Started)
    }
}

/// The command that drops `bolt`, on the drive `named` where the command that
/// prints it named one.
pub(super) fn drops(bolt: &Bolt, named: Option<&DriveId>) -> String {
    let (name, repository) = (&bolt.name, &bolt.repository);
    let command = format!("rollway drop --bolt {name} --repository {repository}");
    command_on(named, &command)
}

/// The place of `bolt` in its repository's clone, with no command that drops
/// the bolt.
fn followed(bolt: &Bolt, run: &dyn Run, clones: &mut Clones) -> Result<Followed, String> {
    Ok(Followed {
        repository: bolt.repository.clone(),
        name: branch(&bolt.name),
        title: goal_of(bolt),
        heading: None,
        place: flume::place_name(KIND, &bolt.name),
        id: None,
        folder: clones.folder(run, &bolt.repository)?,
        given: None,
        drop_command: None,
    })
}

/// Whether the base is being taken into the branch of a bolt's place `place`
/// and no ask for the bolt's merge stands. flume then says that the place
/// waits on the merge queue, and not that nobody asked.
fn is_taken_in_unasked(place: &Place) -> bool {
    let is_taking = place.take.as_ref().is_some_and(Take::is_under_way);
    let is_mended = place.fixes.iter().any(|fix| fix.ended == "live");
    let is_free = place.submission.as_ref().is_none_or(|given| {
        let queued = given.queued().map(|(_, queued)| queued);
        !given.is_withdrawn() && matches!(queued, None | Some(Queued::Failed(_)))
    });
    is_taking && !is_mended && is_free
}

/// Where the live place `place` of a bolt stands, by its request to the
/// merge queue.
///
/// That nobody asked comes first: the merge queue's newest request is still
/// the failed one once a fix of it has landed. flume says it itself, so an
/// ask that the merge queue has not taken yet is not made twice. A
/// submission that is withdrawn leaves the bolt unasked where `ask`, the
/// newest ask that Rollway's store holds, was taken back. One that a person
/// withdrew waits for the person.
fn stage(place: &Place, ask: Option<&MergeAsk>) -> BoltStage {
    if place.is_unsubmitted() || is_taken_in_unasked(place) {
        return BoltStage::BranchCreated;
    }
    let given = place.submission.as_ref();
    let is_withdrawn = given.is_some_and(|given| given.is_withdrawn());
    if is_withdrawn && ask.is_some_and(|ask| ask.is_canceled) {
        return BoltStage::BranchCreated;
    }
    match place.submission.as_ref().and_then(|given| given.queued()) {
        Some((_, Queued::Failed(_))) => BoltStage::MergeFailed,
        _ => BoltStage::MergeRequested,
    }
}

/// Whether nobody asked for the merge of what the bolt's place `place` of
/// `drive` holds now, by what the store holds `of` it: Rollway took the newest ask back,
/// or it never reached flume, as after a run that ended between the two
/// writes, or flume turned it away. An ask that never reached flume is made
/// again under its number, and one that flume turned away by the next. Or why
/// flume does not say which requests it holds.
pub(super) fn is_unasked(
    run: &dyn Run,
    drive: &str,
    place: &Place,
    of: OfMerge<'_>,
) -> Result<bool, String> {
    Ok(stage(place, of.ask) == BoltStage::BranchCreated || is_unqueued(run, drive, place, of)?)
}

/// Whether the newest ask `of` the merge of a bolt of `drive` put nothing
/// in the merge queue, so that the bolt's place `place` still shows an earlier
/// submission withdrawn: it never reached flume, or flume turned it away.
fn is_unqueued(run: &dyn Run, drive: &str, place: &Place, of: OfMerge<'_>) -> Result<bool, String> {
    let given = place.submission.as_ref();
    let is_withdrawn = given.is_some_and(|given| given.is_withdrawn());
    let ask = of.ask.filter(|ask| is_withdrawn && !ask.is_canceled);
    let Some((ask, launch)) = ask.zip(of.launch) else {
        return Ok(false);
    };
    let numbered = Numbered::of(run, drive, launch)?;
    Ok(numbered.is_some_and(|numbered| {
        let newest = numbered.newest();
        newest.is_none_or(|newest| {
            newest.number < ask.number || newest.number == ask.number && newest.is_turned_away()
        })
    }))
}

/// `place`, the place of a bolt, as a person reads it: one whose submission
/// was withdrawn and that waits for Rollway's own ask, as `is_unasked` says,
/// waits for no person.
pub(super) fn as_told(mut place: Place, is_unasked: bool) -> Place {
    let given = place.submission.as_ref();
    let is_withdrawn = given.is_some_and(|given| given.is_withdrawn());
    if is_unasked && is_withdrawn && place.hold().is_none() {
        place.waiting_on = None;
    }
    place
}

/// The head that the branch of `bolt` has now, by flume's records `places`
/// and its status `place` of the bolt's place, where `ask` is the newest ask
/// for the merge.
fn head_of(places: &Places, bolt: &Bolt, place: &Place, ask: Option<&MergeAsk>) -> Head {
    let take = place.take.as_ref();
    let said = Said {
        head: place.head.as_deref(),
        taken: take.and_then(|take| take.landed()),
        is_taking: take.is_some_and(|take| take.is_under_way()),
        asked: ask.and_then(|ask| ask.head.as_deref()),
    };
    places.head(bolt, &said)
}

/// The branch that the place of `bolt` was made from, by its start in `runs`.
fn base_of<'a>(runs: &'a Runs, bolt: &Bolt) -> &'a str {
    let started = runs.bolts.get(&bolt.bolt);
    started.map_or("its base", |started| &started.branch)
}

/// The head that the branch of `bolt` has now, for an approval that names
/// none, with what flume says of it, or why there is none to approve, with
/// what to do.
pub(super) fn head_to_approve(
    host: &Host,
    bolt: &Bolt,
    runs: &Runs,
) -> Result<(String, String), String> {
    let (run, drive) = (&*host.run, host.store.drive().as_str());
    let of = OfMerge::of(runs, &bolt.bolt);
    let (name, id) = (&bolt.name, &bolt.bolt);
    let not_known = |why: &str| {
        format!("the head of bolt {id} ({name}) is not known: {why}: give --artifact <commit>")
    };
    let mut places = Places::default();
    let read = flume::launches(run, drive, 0).map_err(|why| not_known(&why))?;
    places.take(&read.records);
    let live = of.launch.map(|launch| places.of_launch(launch));
    let Some(OfLaunch::Live(_)) = live else {
        return Err(not_known("flume holds no live place of it"));
    };
    let place = followed(bolt, run, &mut Clones::default())
        .and_then(|unit| flume::status(run, &unit.folder, &unit.place))
        .map_err(|why| not_known(&why))?;
    let place = place.filter(|place| of.is_of(place));
    let place =
        place.ok_or_else(|| not_known("flume holds no live place of it on this computer"))?;
    match head_of(&places, bolt, &place, of.ask) {
        Head::At(head) => Ok((head, "where its branch stands now".to_owned())),
        Head::Unknown(head) => {
            let from = format!("where its branch stands now, though {UNKNOWN_HEAD}");
            Ok((head, from))
        }
        Head::Taking => {
            let base = base_of(runs, bolt);
            Err(format!(
                "{base} is being taken into the branch of bolt {id} ({name}), which moves once that lands: approve the bolt after it"
            ))
        }
        Head::Unsaid => Err(not_known(
            "flume does not say yet at which commit its branch stands",
        )),
    }
}

/// The event `name` of the ask numbered `number` for the merge of `bolt`, whose
/// start names `launch`, with the fields `more`.
fn of_ask(
    name: &str,
    (bolt, launch): (&Bolt, &str),
    number: i64,
    at: &str,
    more: Value,
) -> Result<Event, String> {
    let mut args = json!({
        "bolt": bolt.bolt,
        "launch": launch,
        "request_number": number,
        "at": at,
    });
    if let (Some(args), Value::Object(more)) = (args.as_object_mut(), more) {
        args.extend(more);
    }
    Event::write(name, args).map_err(|why| why.to_string())
}

/// The ask for the merge `of` a bolt by the launch of its start, at `head`, where `ask` is the
/// newest that the store holds, as the store holds it from then on and as
/// its event; none where `ask` asks for that head already, and so is made
/// again under its number. One that flume ended, by a failure or a cancel,
/// is made by the next number, past each that either store holds.
pub(super) fn next_ask(
    of: (&Bolt, &str),
    ask: Option<&MergeAsk>,
    numbered: Option<&Numbered>,
    head: &str,
    at: &str,
) -> Result<Option<(MergeAsk, Event)>, String> {
    let is_open = |ask: &MergeAsk| {
        !ask.is_canceled && !numbered.is_some_and(|numbered| numbered.is_spent(ask))
    };
    if ask.is_some_and(|ask| is_open(ask) && ask.head.as_deref() == Some(head)) {
        return Ok(None);
    }
    let held = numbered.and_then(Numbered::newest);
    let last = held.map(|held| held.number).max(ask.map(|ask| ask.number));
    let next = MergeAsk {
        number: last.unwrap_or(0) + 1,
        head: Some(head.to_owned()),
        is_canceled: false,
    };
    let name = v1::BoltMergeRequested::NAME;
    let event = of_ask(name, of, next.number, at, json!({ "head": head }))?;
    Ok(Some((next, event)))
}

/// The cancel of `ask`, the newest ask for the merge `of` a bolt by the launch of its start, as
/// the store holds the ask from then on and as its event; none where it was
/// taken back already. It is of the request that stands in flume, where one
/// does. An ask that neither store holds is the first.
pub(super) fn cancel_of(
    of: (&Bolt, &str),
    ask: Option<&MergeAsk>,
    numbered: Option<&Numbered>,
    at: &str,
) -> Result<Option<(MergeAsk, Event)>, String> {
    let standing = numbered.and_then(Numbered::standing);
    let last = standing.map(|standing| standing.number);
    let number = last.max(ask.map(|ask| ask.number)).unwrap_or(1);
    let ask = ask.filter(|ask| ask.number == number);
    if ask.is_some_and(|ask| ask.is_canceled) {
        return Ok(None);
    }
    let canceled = MergeAsk {
        number,
        head: ask.and_then(|ask| ask.head.clone()),
        is_canceled: true,
    };
    let name = v1::BoltMergeCancelRequested::NAME;
    let event = of_ask(name, of, canceled.number, at, json!({}))?;
    Ok(Some((canceled, event)))
}

/// The record that the ask for the merge of `bolt` is taken back.
pub(super) fn taken_back(bolt: &Bolt) -> Change {
    let words = "a new unit joined it, so the ask for its merge is taken back";
    change_of(bolt, What::MergeCanceled).with_words(words)
}

impl Bolts {
    /// Forgets what the last pass was refused, so that this one asks again.
    pub(super) fn begin(&mut self) {
        self.refused.clear();
        self.headless.clear();
        self.unknown.clear();
        self.unlooked.clear();
        self.submissions.clear();
        self.kept = None;
    }

    /// Ends the pass for the bolts whose head is not known: each goes on
    /// waiting since it began to, and any other waits no more, but one whose
    /// place the pass did not read.
    pub(super) fn end(&mut self) {
        let (headless, unlooked) = (&self.headless, &self.unlooked);
        self.waiting
            .retain(|bolt, _| headless.contains(bolt) || unlooked.contains(bolt));
        for bolt in headless {
            let Some(said) = self.refused.get(bolt) else {
                continue;
            };
            let since = self.waiting.get(bolt).map(|(since, _)| *since);
            let since = since.unwrap_or_else(Instant::now);
            self.waiting.insert(bolt.clone(), (since, said.clone()));
        }
    }

    /// Takes what a look of a follow found of the bolt `bolt`: its place
    /// `place`, and whether nobody asked for its merge.
    pub(super) fn saw(&mut self, bolt: &str, place: &Place, is_unasked: bool) {
        // The commit from before a take says nothing of the one after it.
        if place.take.as_ref().is_some_and(Take::is_under_way) {
            self.unnamed.remove(bolt);
        }
        if !is_unasked {
            self.waiting.remove(bolt);
        }
    }

    /// Whether the last pass had the bolt `bolt` wait for the head of its
    /// branch, and flume gives in `place` what that pass judged, so that a pass
    /// now would say the same.
    pub(super) fn is_judged(&self, bolt: &str, place: &Place) -> bool {
        let judged = self.judged.get(bolt);
        self.headless.contains(bolt)
            && judged.is_some_and(|(head, take)| (head, take) == (&place.head, &place.take))
    }

    /// What was said last of the bolt `bolt`, where its merge waits for the
    /// head of its branch for so long that a follow waits no more.
    pub(super) fn overdue(&self, bolt: &str) -> Option<&Change> {
        let (since, said) = self.waiting.get(bolt)?;
        (since.elapsed() >= NO_HEAD_FOR).then_some(said)
    }

    /// What is known of the place of each open bolt of `standing` that has
    /// started, by the launch of its start in `runs`.
    pub(super) fn known(
        &mut self,
        host: &Host,
        standing: &Standing,
        runs: &Runs,
        clones: &mut Clones,
    ) -> Vec<BoltPlace> {
        let open = standing.plan.bolts.iter().filter(|bolt| bolt.is_open());
        let known = open.filter_map(|bolt| self.place(host, standing, runs, bolt, clones));
        let known = known.collect();
        // What no pass took says nothing of a later one.
        if let Some(looked) = &mut self.looked {
            looked.clear();
        }
        known
    }

    /// What is known of the place of `bolt`, or none where the bolt has not
    /// started or flume holds no launch of its start's id. flume is asked for the
    /// status of a place only where its merge can have been asked for: a unit
    /// of the bolt has merged and none runs.
    pub(super) fn place(
        &mut self,
        host: &Host,
        standing: &Standing,
        runs: &Runs,
        bolt: &Bolt,
        clones: &mut Clones,
    ) -> Option<BoltPlace> {
        let (run, drive) = (&*host.run, host.store.drive().as_str());
        let of = OfMerge::of(runs, &bolt.bolt);
        let launch = of.launch?;
        let mut head_commit = None;
        let stage = match self.places.of_launch(launch) {
            OfLaunch::NotHeld if self.made.contains(launch) => BoltStage::BranchCreated,
            OfLaunch::NotHeld => return None,
            OfLaunch::Landed { .. } => BoltStage::Merged,
            OfLaunch::CameBack { .. } | OfLaunch::Other { .. } => BoltStage::Dropped,
            OfLaunch::Live(_)
                if has(standing, bolt, UnitState::Started)
                    || !has(standing, bolt, UnitState::Merged) =>
            {
                BoltStage::BranchCreated
            }
            OfLaunch::Live(_) => {
                let read = match &mut self.looked {
                    Some(looked) => Ok(looked.remove(&bolt.bolt)),
                    None => followed(bolt, run, clones)
                        .and_then(|unit| flume::status(run, &unit.folder, &unit.place)),
                };
                match read.map(|place| place.filter(|place| of.is_of(place))) {
                    Ok(Some(place)) => {
                        let given = place.submission.as_ref();
                        if let Some((given, (id, _))) =
                            given.and_then(|given| Some((given, given.queued()?)))
                        {
                            let target = given.target().map(str::to_owned);
                            let submission = (id.to_owned(), target);
                            self.submissions.insert(bolt.bolt.clone(), submission);
                        }
                        let stage = match is_unasked(run, drive, &place, of) {
                            Ok(true) => BoltStage::BranchCreated,
                            Ok(false) => stage(&place, of.ask),
                            Err(why) => {
                                self.not_known(bolt, &why);
                                stage(&place, of.ask)
                            }
                        };
                        if stage == BoltStage::BranchCreated
                            && standing.plan.has_ended_units(&bolt.bolt)
                        {
                            let judged = (place.head.clone(), place.take.clone());
                            self.judged.insert(bolt.bolt.clone(), judged);
                            let head = head_of(&self.places, bolt, &place, of.ask);
                            let take = place.take.as_ref();
                            let is_left = take.is_some_and(|take| take.is_left());
                            head_commit = self.head_to_ask((host, runs), bolt, head, is_left);
                            let lacks = head_commit
                                .as_deref()
                                .and_then(|head| self.lacks(run, standing, bolt, head, clones));
                            if let Some(why) = lacks {
                                self.waits_for_head(bolt, &why);
                                head_commit = None;
                            }
                        }
                        if self.headless.contains(&bolt.bolt) {
                            BoltStage::MergeRequested
                        } else {
                            stage
                        }
                    }
                    // Its end is the next record of flume's store, or the
                    // next look finds where it stands.
                    Ok(None) => {
                        self.unlooked.insert(bolt.bolt.clone());
                        BoltStage::MergeRequested
                    }
                    Err(why) => {
                        self.unlooked.insert(bolt.bolt.clone());
                        self.not_known(bolt, &why);
                        BoltStage::MergeRequested
                    }
                }
            }
        };
        Some(BoltPlace {
            bolt: bolt.bolt.clone(),
            stage,
            head_commit,
        })
    }

    /// The place, by its id in flume's store, in which the start of `bolt` in
    /// `runs` has it live.
    pub(super) fn live(&self, runs: &Runs, bolt: &str) -> Option<&str> {
        match self.places.of_launch(OfMerge::of(runs, bolt).launch?) {
            OfLaunch::Live(place) => Some(place),
            _ => None,
        }
    }

    /// The commit of `head`, at which the merge of `bolt` is asked for or an
    /// approval is, or none where the bolt waits. A manual bolt's approver
    /// judges a head that flume names nothing for; of any other bolt nobody
    /// does, so it is not asked for. `is_left` is whether flume's newest take
    /// of the base came to nothing, so that a newer one can be on its way.
    fn head_to_ask(
        &mut self,
        (host, runs): (&Host, &Runs),
        bolt: &Bolt,
        head: Head,
        is_left: bool,
    ) -> Option<String> {
        if let Head::Unknown(head) = &head {
            let is_manual = bolt.policy == Some(Policy::Manual);
            let is_approved = bolt.approvals.iter().any(|yes| yes.artifact == *head);
            if !(is_manual && is_approved) {
                if let Some(why) = self.may_pass(host, bolt, head, is_left) {
                    self.waits_for_head(bolt, &why);
                    return None;
                }
            }
        } else {
            self.unnamed.remove(&bolt.bolt);
        }
        match head {
            Head::At(head) => Some(head),
            Head::Unknown(head) if bolt.policy == Some(Policy::Manual) => {
                self.unknown.insert(bolt.bolt.clone());
                Some(head)
            }
            Head::Unknown(head) => {
                let words = format!(
                    "its branch stands at {head}, and {UNKNOWN_HEAD}, so its merge is not asked for; look at that commit first, and where it belongs there, set the bolt to manual and approve it at that commit"
                );
                let (name, repository) = (&bolt.name, &bolt.repository);
                let manual = format!("rollway bolt policy {name} manual --repository {repository}");
                let change = Change {
                    command: Some(next_command(host, &manual)),
                    ..change_of(bolt, What::Waits).with_words(words)
                };
                self.refused.insert(bolt.bolt.clone(), change);
                None
            }
            Head::Taking => {
                let base = base_of(runs, bolt);
                let why = format!(
                    "{base} is being taken into its branch, so its merge is asked for after that; the next pass looks again"
                );
                self.waits_for_head(bolt, &why);
                None
            }
            Head::Unsaid => {
                self.waits_for_head(bolt, NO_HEAD);
                None
            }
        }
    }

    /// Why the merge of the auto bolt `bolt` of `standing` is not asked for at
    /// `head`, or none where that commit holds each landing of the bolt's
    /// units, as git says in the host's clone: a branch that was set back lacks
    /// some. A manual bolt's approver judges its head.
    fn lacks(
        &self,
        run: &dyn Run,
        standing: &Standing,
        bolt: &Bolt,
        head: &str,
        clones: &mut Clones,
    ) -> Option<String> {
        if bolt.policy == Some(Policy::Manual) {
            return None;
        }
        let waits = |why: String| {
            Some(format!(
                "its branch stands at {head}, {why}, so its merge is not asked for; the next pass looks again"
            ))
        };
        let not_known = |why: &str| {
            waits(format!(
                "and whether that holds the work of each unit is not known: {why}"
            ))
        };
        let merged = match &self.merged {
            Some(Ok(merged)) => merged,
            Some(Err(why)) => return not_known(why),
            None => return not_known("this pass did not read the units' landings"),
        };
        let folder = match clones.folder(run, &bolt.repository) {
            Ok(folder) => folder,
            Err(why) => return not_known(&why),
        };
        let units = standing.plan.units.iter().filter(|unit| {
            unit.bolt.as_ref() == Some(&bolt.bolt) && unit.state == UnitState::Merged
        });
        // One whose work was there already landed nothing.
        let landings: Vec<(&str, &str)> = units
            .filter_map(|unit| {
                let landing = merged.iter().rev().find(|each| each.unit == unit.id)?;
                Some((unit.name.as_str(), landing.revision.as_str()))
            })
            .collect();
        let commits: Vec<&str> = landings.iter().map(|(_, commit)| *commit).collect();
        if commits::holds(run, &folder, head, &commits) == Some(true) {
            return None;
        }
        let mut lacked = Vec::new();
        for (unit, commit) in landings {
            match commits::holds(run, &folder, head, &[commit]) {
                Some(true) => {}
                Some(false) => lacked.push(unit),
                None => {
                    return not_known(&format!(
                        "git does not say it of {unit}, which landed at {commit}"
                    ));
                }
            }
        }
        // git did not answer for all of them at once, and then did for each.
        if lacked.is_empty() {
            return None;
        }
        waits(format!("which lacks the work of {}", lacked.join(", ")))
    }

    /// Why `bolt` waits though its branch stands at `head`, which flume names
    /// nothing for, or none where a person is asked about it. A follow sees
    /// whether that lasts. A single pass cannot, so it waits only where flume
    /// may be about to read a newer take, as `is_left` says.
    fn may_pass(&mut self, host: &Host, bolt: &Bolt, head: &str, is_left: bool) -> Option<String> {
        let words = format!(
            "its branch stands at {head}, and {UNKNOWN_HEAD} yet, so its merge is not asked for"
        );
        if self.looked.is_none() {
            return is_left.then(|| {
                let otherwise =
                    "the next pass looks again, and where it lasts, this says what to do: ";
                format!("{words}; {}", goes_on(host, otherwise))
            });
        }
        let now = Instant::now();
        let since = self.unnamed.entry(bolt.bolt.clone());
        let since = since.or_insert_with(|| (head.to_owned(), now));
        if since.0 != head {
            *since = (head.to_owned(), now);
        }
        let lasts = if is_left { LASTS_LEFT } else { LASTS };
        (now.duration_since(since.1) < lasts).then(|| format!("{words}; the next pass looks again"))
    }

    /// Does nothing more of `bolt` in this pass, as the head of its branch is
    /// not known, for `why`.
    pub(super) fn waits_for_head(&mut self, bolt: &Bolt, why: &str) {
        let change = change_of(bolt, What::NotRead).with_words(why.to_owned());
        self.refused.insert(bolt.bolt.clone(), change);
        self.headless.insert(bolt.bolt.clone());
    }

    /// Does nothing more of `bolt` in this pass, as flume does not say where
    /// its merge stands because of `why`.
    pub(super) fn not_known(&mut self, bolt: &Bolt, why: &str) {
        let why = format!("flume does not say where its merge stands: {why}");
        let change = change_of(bolt, What::NotRead).with_words(why);
        self.refused.insert(bolt.bolt.clone(), change);
    }

    /// Asks flume for the place of `bolt` in its repository's clone at `folder`,
    /// by the launch and from the branch that its start `started` names, or says
    /// why flume did not take the launch. The launch makes the bolt's branch, or
    /// takes up the one at `take_up`.
    pub(super) fn start(
        &mut self,
        host: &Host,
        (bolt, started): (&Bolt, &Started),
        (folder, take_up): (PathBuf, Option<String>),
        recipient: Option<&str>,
    ) -> Result<Change, Unlaunched> {
        let launch = Launch {
            drive: host.store.drive().as_str().to_owned(),
            repository: folder,
            kind: KIND.to_owned(),
            name: bolt.name.clone(),
            title: Some(launch_title(bolt)),
            base: Some(started.branch.clone()),
            recipient: recipient.map(str::to_owned),
            take_up,
            id: started.launch.clone(),
            priority: host.priority,
            ..Launch::default()
        };
        let place = flume::launch(&*host.run, &launch)?;
        self.no_priority = self.no_priority.take().or(place.no_priority);
        self.made.extend(started.launch.clone());
        Ok(started_from(bolt, started))
    }

    /// Does nothing more of `bolt` in this pass, which has no place because of
    /// `why`.
    pub(super) fn not_started(&mut self, bolt: &Bolt, why: &str) {
        let change = change_of(bolt, What::NotStarted).with_words(why);
        self.refused.insert(bolt.bolt.clone(), change);
    }

    /// The event that the launch of the start of `bolt` made its branch, by that
    /// launch's own record in flume's store; none where the launch made no place
    /// or `runs` holds the event already, or why the record gives no moment that
    /// the event takes.
    pub(super) fn branch_made(
        &self,
        runs: &Runs,
        bolt: &Bolt,
        launch: &str,
    ) -> Result<Option<Event>, String> {
        if runs.branches.contains(launch) {
            return Ok(None);
        }
        let Some((number, at)) = self.places.made(launch)? else {
            return Ok(None);
        };
        let made = json!({
            "bolt": bolt.bolt,
            "launch": launch,
            "branch": branch(&bolt.name),
            "seq": number,
            "at": at,
        });
        let made = Event::write(v1::BoltBranchCreated::NAME, made);
        made.map(Some).map_err(|why| why.to_string())
    }

    /// The change that says that nothing records when the branch of `bolt` was
    /// made, because of `why`; none where the command said it of `launch` already.
    pub(super) fn no_moment(&mut self, bolt: &Bolt, launch: &str, why: &str) -> Option<Change> {
        let why = format!("Rollway's store does not hold when its branch was made: {why}");
        let is_new = self.no_moment.insert(launch.to_owned());
        is_new.then(|| change_of(bolt, What::NotRecorded).with_words(why))
    }

    /// Does nothing more of `bolt` in this pass, whose place ended, or whose
    /// launch flume refused, and whose end is not in the plan because of `why`.
    /// `drop` is the command that drops it, where no later pass records the end.
    pub(super) fn not_ended(&mut self, bolt: &Bolt, why: String, drop: Option<String>) {
        let change = Change {
            drop_command: drop,
            ..change_of(bolt, What::NotRecorded).with_words(why)
        };
        self.refused.insert(bolt.bolt.clone(), change);
    }

    /// Asks flume for the merge of `bolt` by `ask`, which Rollway's store
    /// holds: by its number and at its head, or, where flume takes no ask by
    /// a number, by a retry of the submission.
    pub(super) fn request_merge(
        &mut self,
        run: &dyn Run,
        (drive, bolt): (&str, &Bolt),
        ask: &MergeAsk,
        numbered: Option<&Numbered>,
        clones: &mut Clones,
    ) -> Option<Change> {
        let words = "each unit has ended, so Sluice is asked to merge it";
        let asked = match numbered {
            Some(Numbered { launch, .. }) => {
                let asked = flume::merge(run, drive, launch, ask.number, ask.head.as_deref());
                asked.and_then(|request| {
                    if request.found_another_head() {
                        self.headless.insert(bolt.bolt.clone());
                    }
                    match request.refusal() {
                        None => Ok(words.to_owned()),
                        Some(why) => Err(why.to_owned()),
                    }
                })
            }
            None => followed(bolt, run, clones)
                .and_then(|unit| flume::submit(run, &unit.folder, &unit.place))
                .map(|()| format!("{words}; {NO_NUMBER}")),
        };
        match asked {
            Ok(words) => Some(change_of(bolt, What::MergeRequested).with_words(words)),
            Err(why) => {
                let why = format!("flume did not take the ask for its merge: {why}");
                let change = change_of(bolt, What::Waits).with_words(why);
                self.refused.insert(bolt.bolt.clone(), change);
                None
            }
        }
    }

    /// Does nothing more of `bolt` in this pass, as Rollway's store did not
    /// take the ask for its merge, or its cancel, because of `why`.
    pub(super) fn not_recorded(&mut self, bolt: &Bolt, why: &str) {
        let why = format!(
            "Rollway's store does not hold the ask for its merge: {why}; the next pass tries again"
        );
        let change = change_of(bolt, What::NotRecorded).with_words(why);
        self.refused.insert(bolt.bolt.clone(), change);
    }

    /// Whether flume named the submission of `bolt` in this pass, so that
    /// the ask for its merge can be taken back.
    pub(super) fn is_submitted(&self, bolt: &Bolt) -> bool {
        self.submissions.contains_key(&bolt.bolt)
    }

    /// Has the submission of `bolt` taken out of the merge queue, whose
    /// newest ask `ask` was taken back in Rollway's store, and gives whether
    /// flume's store shows that it is out. Until it does, flume takes no
    /// launch on the bolt's branch. flume takes it out where a request by a
    /// number stands, and else the merge queue itself is asked.
    pub(super) fn take_back(
        &self,
        run: &dyn Run,
        (drive, bolt): (&str, &Bolt),
        ask: Option<&MergeAsk>,
        numbered: Option<&Numbered>,
        clones: &mut Clones,
    ) -> Result<bool, String> {
        let unit = followed(bolt, run, clones)?;
        let standing = numbered.and_then(|each| Some((&each.launch, each.standing()?)));
        if let Some((launch, standing)) = standing {
            flume::merge(run, drive, launch, standing.number, None)?;
        } else if let Some((id, target)) = self.submissions.get(&bolt.bolt) {
            sluice::withdraw(run, &unit.folder, id, target.as_deref())?;
        } else {
            return Ok(false);
        }
        // A follow's next look finds it.
        if self.looked.is_some() {
            return Ok(false);
        }
        let place = flume::status(run, &unit.folder, &unit.place)?;
        Ok(place.is_some_and(|place| stage(&place, ask) == BoltStage::BranchCreated))
    }

    /// Whether a pass can go further than the last one with the bolt `bolt`,
    /// whose newest ask `ask` is due to be taken back, now that flume gives
    /// its place as `place`: no submission holds its branch, the merge queue
    /// holds one that the last pass did not know, or that pass was refused.
    pub(super) fn is_freed(&self, bolt: &str, place: &Place, ask: Option<&MergeAsk>) -> bool {
        let queued = place.submission.as_ref().and_then(|given| given.queued());
        let known = self.submissions.get(bolt).map(|(id, _)| id.as_str());
        stage(place, ask) != BoltStage::MergeRequested
            || queued.is_some_and(|(id, _)| Some(id) != known)
            || self.refused.contains_key(bolt)
    }

    /// Whether flume's store holds the launch of the start of the bolt `bolt` in
    /// `runs` ended, so that the plan is still to hold how.
    pub(super) fn has_ended(&self, runs: &Runs, bolt: &str) -> bool {
        let launch = OfMerge::of(runs, bolt).launch;
        launch.is_some_and(|launch| {
            let of_launch = self.places.of_launch(launch);
            !matches!(of_launch, OfLaunch::NotHeld | OfLaunch::Live(_))
        })
    }

    /// The close of each open bolt of `standing` whose place landed, as the
    /// arguments of `v1.BoltClosed`, with the bolt. It landed on the branch from
    /// which its start in `runs` has it.
    pub(super) fn closes<'a>(&self, standing: &'a Standing, runs: &Runs) -> Vec<(&'a Bolt, Value)> {
        let open = standing.plan.bolts.iter().filter(|bolt| bolt.is_open());
        let closes = open.filter_map(|bolt| {
            let started = runs.bolts.get(&bolt.bolt)?;
            let OfLaunch::Landed { commit, end } =
                self.places.of_launch(started.launch.as_deref()?)
            else {
                return None;
            };
            let close = json!({
                "bolt": bolt.bolt, "branch": started.branch, "revision": commit, "at": end.ended_at,
            });
            Some((bolt, close))
        });
        closes.collect()
    }
}

/// What became of an ask for a bolt's merge that a command takes back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum TakenBack {
    InTime,
    /// The bolt merged first.
    TooLate,
    /// flume does not say yet which of the two it is.
    Unsure,
    /// The ask stands, for these words.
    Cannot(String),
}

impl TakenBack {
    /// What it means for the bolt, as a sentence with no end.
    pub(super) fn words(&self) -> String {
        match self {
            TakenBack::InTime => {
                "the ask for its merge was taken back in time, so it does not land by that ask"
                    .to_owned()
            }
            TakenBack::TooLate => {
                "its merge came before the ask for it was taken back, so it has landed".to_owned()
            }
            TakenBack::Unsure => "the ask for its merge is being taken back, and flume does not say yet whether that came in time".to_owned(),
            TakenBack::Cannot(why) => {
                format!("the ask for its merge stands, so it can still land: {why}")
            }
        }
    }

    /// The same as the field of a command's JSON.
    pub(super) fn json(&self) -> Value {
        let is_in_time = match self {
            TakenBack::InTime => Some(true),
            TakenBack::TooLate | TakenBack::Cannot(_) => Some(false),
            TakenBack::Unsure => None,
        };
        json!({"taken_back": is_in_time, "words": self.words()})
    }
}

/// Takes back the ask for the merge of `bolt`, for a command that has the
/// bolt land no more, or not yet, on a drive with no cloud: first in
/// Rollway's store and then in flume, which says whether it came in time.
/// None where no ask stands.
pub(super) async fn take_ask_back(host: &Host, bolt: &Bolt) -> Result<Option<TakenBack>, String> {
    let read = |reading: &Reading<'_>| Ok((reading.standing()?, reading.runs()?));
    let (standing, runs) = host.store.reading(read).await?;
    let of = OfMerge::of(&runs, &bolt.bolt);
    let Some(ask) = of.ask else {
        return Ok(None);
    };
    let Some(start) = of.launch else {
        // The place of a try that ended took its asks with it.
        if ask.is_canceled || !standing.bolt_tries(&bolt.bolt).is_empty() {
            return Ok(None);
        }
        return Err(format!(
            "the plan does not hold its start yet, so its place is not known; a run writes it: {}",
            next_command(host, RUN)
        ));
    };
    let (run, drive) = (&*host.run, host.store.drive().as_str());
    let mut places = Places::default();
    places.take(&flume::launches(run, drive, 0)?.records);
    match places.of_launch(start) {
        OfLaunch::Landed { .. } => return Ok(Some(TakenBack::TooLate)),
        OfLaunch::Live(_) => {}
        _ => return Ok(None),
    }
    let unit = followed(bolt, run, &mut Clones::default())?;
    let place = flume::status(run, &unit.folder, &unit.place)?;
    let Some(place) = place.filter(|place| of.is_of(place)) else {
        // It ended since the read of the records, which say how at the next.
        return Ok(Some(TakenBack::Unsure));
    };
    let numbered = Numbered::of(run, drive, start)?;
    let numbered = numbered.as_ref();
    let standing = numbered.and_then(|each| Some((&each.launch, each.standing()?)));
    let Some((launch, standing)) = standing else {
        let queued = place.submission.as_ref().and_then(|given| given.queued());
        let is_queued = queued.is_some_and(|(_, queued)| !matches!(queued, Queued::Failed(_)));
        let is_asked = is_queued && stage(&place, Some(ask)) == BoltStage::MergeRequested;
        let is_asked = is_asked && !place.submission.is_some_and(|given| given.is_withdrawn());
        return Ok(is_asked.then(|| TakenBack::Cannot(NO_NUMBER.to_owned())));
    };
    let at = moment((host.clock)());
    if let Some((_, event)) = cancel_of((bolt, start), Some(ask), numbered, &at)? {
        host.store.write_all(&[event]).await.map_err(words_of)?;
    }
    for tries in 0..TRIES {
        if tries > 0 {
            tokio::time::sleep(TRIES_EVERY).await;
        }
        let request = flume::merge(run, drive, launch, standing.number, None)?;
        match request.status() {
            Some("canceled") => return Ok(Some(TakenBack::InTime)),
            Some("merged") => return Ok(Some(TakenBack::TooLate)),
            _ => {}
        }
    }
    Ok(Some(TakenBack::Unsure))
}

/// What holds of the merge of `bolt` once its drop is refused after the ask
/// was `taken` back, by the plan as it stands now: where nothing has asked
/// again and the bolt is open, with the command that does.
pub(super) async fn after_refusal(host: &Host, bolt: &Bolt, taken: &TakenBack) -> String {
    if *taken != TakenBack::InTime {
        return taken.words();
    }
    let read = |reading: &Reading<'_>| Ok((reading.standing()?, reading.merge_asks()?));
    let (standing, asks) = match host.store.reading(read).await {
        Ok(read) => read,
        Err(why) => {
            let words = taken.words();
            return format!(
                "{words}; whether it was asked for again since is not known: {why}; see: {}",
                next_command(host, STATUS)
            );
        }
    };
    let is_asked = asks.get(&bolt.bolt).is_some_and(|ask| !ask.is_canceled);
    match standing.plan.bolt(&bolt.bolt).map(|bolt| bolt.state) {
        Some(BoltState::Closed) => {
            "the ask for it was taken back, and the bolt has landed all the same".to_owned()
        }
        Some(BoltState::Open) if is_asked => format!(
            "the ask for it was taken back, but it was asked for again since, so the bolt can still land; see: {}",
            next_command(host, STATUS)
        ),
        Some(BoltState::Open) => format!(
            "the ask for it was taken back, so the bolt stays in the plan and does not land by that ask; {}",
            goes_on(
                host,
                "a run asks for it again once it is due, and where none is at work: "
            )
        ),
        Some(BoltState::Dropped) | None => {
            "the ask for it was taken back, and the bolt is out of the plan already, so nothing asks for it again".to_owned()
        }
    }
}

/// What became of the ask for the merge of `bolt`, which was `taken` back
/// before the bolt left the plan: a pass that read the plan before can have
/// asked once more meanwhile, and that ask is taken back too.
pub(super) async fn take_later_ask_back(
    host: &Host,
    bolt: &Bolt,
    taken: Option<TakenBack>,
) -> Option<TakenBack> {
    let asks = host.store.reading(|reading| reading.merge_asks()).await;
    let has_later = match &asks {
        Ok(asks) => asks.get(&bolt.bolt).is_some_and(|ask| !ask.is_canceled),
        Err(_) => false,
    };
    if taken != Some(TakenBack::InTime) || !has_later {
        return taken;
    }
    match take_ask_back(host, bolt).await {
        Ok(later) => later.or(taken),
        Err(why) => Some(TakenBack::Cannot(why)),
    }
}

/// The record that the manual bolt `bolt` waits for an approval of its head
/// `head`, with the command that gives it. `bolts` says whether flume names
/// what left the branch there.
pub(super) fn approval_awaited(
    host: &Host,
    bolts: &Bolts,
    bolt: &Bolt,
    head: Option<&str>,
) -> Change {
    let mut words = "its units have merged, and it needs approval".to_owned();
    let head = head.unwrap_or("<commit>");
    if bolts.unknown.contains(&bolt.bolt) {
        words = format!("{words}: its branch stands at {head}, and {UNKNOWN_HEAD}, so look at it before you approve");
    }
    let yes = format!("rollway approve --bolt {} --artifact {head}", bolt.name);
    Change {
        words: Some(words),
        command: Some(next_command(host, &yes)),
        ..change_of(bolt, What::Waits)
    }
}

/// What a member reads of the place of the dropped `bolt`, which had started
/// by `runs`: the words, and the command that they name, which gives the place
/// up. None where the bolt had not started, or where flume holds no place that
/// the launch of its start made. Where flume does not say, the words say why.
pub(super) fn gives_up(host: &Host, bolt: &Bolt, runs: &Runs) -> Option<(String, String)> {
    let of = OfMerge::of(runs, &bolt.bolt);
    // A place of the bolt's name is another launch's where the bolt has none
    // (a-launch-belongs-to-the-unit-whose-start-names-its-id).
    of.launch?;
    let name = &bolt.name;
    let not_said = |why: &str, place: &str| {
        format!("flume does not say whether the place of bolt {name} still stands: {why}; {place}, give it up: ")
    };
    let unit = match followed(bolt, &*host.run, &mut Clones::default()) {
        Ok(unit) => unit,
        Err(why) => {
            let place = format!("where it does, in a clone of {}", bolt.repository);
            let command = format!("flume drop {}", flume::place_name(KIND, name));
            return Some((not_said(&why, &place), command));
        }
    };
    let command = unit.flume("drop", "");
    match flume::status(&*host.run, &unit.folder, &unit.place) {
        Ok(place) => place.filter(|place| of.is_of(place)).map(|_| {
            let words = format!("The place of bolt {name} still stands; give it up: ");
            (words, command)
        }),
        Err(why) => Some((not_said(&why, "where it does"), command)),
    }
}

/// The state of a place whose agent stopped, where flume gives no word of it.
const STOPPED: &str = "does not go on";

/// The state of a place that waits by `change`: none where that is a hold or
/// a question.
fn state_of(change: &Change) -> Option<String> {
    let is_question = change.shown.asks.is_some();
    (change.change == What::Waits && !is_question).then(|| STOPPED.to_owned())
}

/// Whether `change` says that somebody holds it.
fn is_hold(change: &Change) -> bool {
    change.change == What::Held
}

/// What a place waits for by `change`, since `since`: the end of its hold, the answer of
/// the role that its agent asks, or the person's answer or move. None of a change that
/// says no wait.
fn waits_by(change: &Change, since: Since) -> Option<Waits> {
    let on = match (change.change, &change.shown.asks) {
        (What::Held, _) => WaitsOn::Hold {
            by: change.hold.as_ref().and_then(|hold| hold.by.clone()),
        },
        (What::Waits, Some(Asks::Role(role))) => WaitsOn::Agent {
            role: role.clone(),
            act: For::Answer,
        },
        (What::Waits, asks) => WaitsOn::Person {
            act: if asks.is_some() {
                For::Answer
            } else {
                For::Move
            },
            command: change.command.clone(),
            made_by: None,
        },
        _ => return None,
    };
    Some(Waits { on, since })
}

/// Since when the hold of `change` stands, or none where it is no hold or does not say.
fn held_since(change: &Change) -> Option<OffsetDateTime> {
    let at = change.hold.as_ref()?.since_at.as_deref()?;
    OffsetDateTime::parse(at, &Rfc3339).ok()
}

/// The moment `at`, or that nobody gives it for the reason `why`.
pub(super) fn since_or(at: Option<OffsetDateTime>, why: &str) -> Since {
    at.map_or_else(|| Since::Unread(why.to_owned()), Since::At)
}

/// Why a place's wait has no beginning where flume gives the wait and no moment.
const NO_MOMENT: &str = "flume does not say since when";

/// Where flume says that a started unit stands, or a bolt whose units have
/// ended.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Stands {
    /// What a person is told of it: what it waits for from them, the hold on
    /// it, where its merge stands, or why flume refuses to say it.
    pub(super) said: Vec<Change>,
    /// The head of its branch, where flume gives it.
    pub(super) head: Option<String>,
    /// Whether its own place waits for the person: not where it is on hold,
    /// nor where its agent asks a role.
    pub(super) is_for_a_person: bool,
    /// The hold that covers the next move of its own place.
    pub(super) hold: Option<Change>,
    /// The role that its own agent asks.
    pub(super) role: Option<String>,
    /// The hold of a fix of it.
    pub(super) fix_hold: Option<Change>,
    /// The role that the agent of a fix of it asks.
    pub(super) fix_role: Option<String>,
    pub(super) is_under_test: bool,
    /// Whether the merge queue sent it back.
    pub(super) is_sent_back: bool,
    /// Whether the agent of a fix of it asks the person a question.
    pub(super) is_fix_asking: bool,
    /// The state of a fix of it that waits for the person and asks no
    /// question, as `state` has its own.
    pub(super) fix_state: Option<String>,
    /// Whether a fix of it is at work.
    pub(super) is_mended: bool,
    /// The state of a place that waits for the person and asks no question, in
    /// flume's word where it gave the one line alone.
    pub(super) state: Option<String>,
    /// Since when it is known, in words, where flume did not say it now.
    pub(super) known: Option<String>,
    /// What it waits for, and since when, or none where it waits for nothing that flume
    /// or sluice gives. Of a bolt it can be the wait of a fix.
    pub(super) wait: Option<Waits>,
    /// Whether `wait` is that of a fix of it.
    pub(super) is_fix_waiting: bool,
    /// Why it is not known where it stands, in flume's words, where no run recorded a
    /// wait of it.
    pub(super) not_known: Option<String>,
    /// Whether nobody has asked for its merge.
    pub(super) is_unasked: bool,
}

impl Stands {
    /// Of `place`, the place of `unit`.
    fn of(unit: &Followed, place: &Place) -> Stands {
        let queued = place.submission.as_ref().and_then(|given| given.queued());
        let queued = queued.map(|(_, queued)| queued);
        let waits = waits(unit, place);
        let hold = waits.clone().filter(is_hold);
        let role = match waits.as_ref().and_then(|waits| waits.shown.asks.as_ref()) {
            Some(Asks::Role(role)) => Some(role.clone()),
            _ => None,
        };
        Stands {
            said: Vec::new(),
            state: waits.as_ref().and_then(state_of),
            head: place.head.clone(),
            is_for_a_person: waits.is_some() && hold.is_none() && role.is_none(),
            wait: waits.as_ref().and_then(|waits| {
                let since = place.waiting_on.as_ref().and_then(|waiting| waiting.since);
                waits_by(waits, since_or(held_since(waits).or(since), NO_MOMENT))
            }),
            hold,
            role,
            is_under_test: queued == Some(Queued::UnderTest),
            is_sent_back: matches!(queued, Some(Queued::Failed(_))) && !place.is_unsubmitted(),
            ..Stands::default()
        }
    }

    /// By the last record `last` that a run said of the place.
    fn last(last: Change) -> Stands {
        let role = match &last.shown.asks {
            Some(Asks::Role(role)) => Some(role.clone()),
            _ => None,
        };
        let hold = Some(last.clone()).filter(is_hold);
        Stands {
            is_for_a_person: hold.is_none() && role.is_none(),
            hold,
            role,
            state: state_of(&last),
            known: last.known(),
            // A run records when it found a wait, and not when that began.
            wait: waits_by(
                &last,
                since_or(
                    held_since(&last),
                    "flume gave no answer, and the run that found the wait did not record since when",
                ),
            ),
            said: vec![last],
            ..Stands::default()
        }
    }

    /// Takes what is said of a fix of it. Its own hold comes before what a fix waits for,
    /// and of several fixes the one that the person is to answer comes first. While a fix
    /// works, the bolt waits for nothing but the role that its own agent asks.
    fn takes_fix(&mut self, fix: Stands) {
        self.is_mended = true;
        let is_for_a_person = |wait: &Option<Waits>| {
            let on = wait.as_ref().map(|wait| &wait.on);
            matches!(on, Some(WaitsOn::Person { .. }))
        };
        let is_first = !self.is_fix_waiting || is_for_a_person(&fix.wait);
        let is_taken = self.is_fix_waiting && is_for_a_person(&self.wait);
        if self.hold.is_none() && is_first && !is_taken {
            if fix.wait.is_some() {
                self.is_fix_waiting = true;
                self.wait = fix.wait;
            } else if self.role.is_none() && !self.is_fix_waiting {
                self.wait = None;
            }
        }
        if self.wait.is_some() {
            self.not_known = None;
        } else {
            self.not_known = self.not_known.take().or(fix.not_known);
        }
        self.is_fix_asking |= fix.is_for_a_person && fix.state.is_none();
        self.fix_state = self.fix_state.take().or(fix.state);
        self.said.extend(fix.said);
        self.fix_hold = self.fix_hold.take().or(fix.hold);
        self.fix_role = self.fix_role.take().or(fix.role);
        self.known = self.known.take().or(fix.known);
    }

    /// That flume refuses to say it, by the record `why`.
    fn unsaid(why: Change) -> Stands {
        Stands {
            not_known: why.words.clone(),
            said: vec![why],
            ..Stands::default()
        }
    }

    /// That flume has queued its agent for room, as `given`, its entry in the host's
    /// line, says, or for the reason `why` with no entry.
    fn for_room(given: Option<&flume::ForRoom>, why: &str) -> Stands {
        let on = WaitsOn::Room {
            room: given.and_then(|given| given.room.clone()),
            line: given.map(|given| given.line),
            until: given.and_then(|given| given.until),
        };
        let since = since_or(given.and_then(|given| given.since), why);
        Stands {
            wait: Some(Waits { on, since }),
            ..Stands::default()
        }
    }

    /// Whether flume refuses to say where it stands.
    pub(super) fn is_unsaid(&self) -> bool {
        let mut said = self.said.iter();
        said.any(|change| change.change == What::NotRead)
    }
}

/// What a slow flume did not answer a command that does not wait for it, and what sluice
/// answered it.
#[derive(Default)]
pub(super) struct Unanswered {
    /// A place's one line: nothing more is then asked.
    pub(super) line: bool,
    /// A place's whole status: no other is then asked for its words.
    pub(super) status: bool,
    /// The folder of the drive's run, whose file says what was last known.
    folder: Option<Folder>,
    /// That, once it was read.
    known: Option<Known>,
    /// The words of the last call that flume did not answer in time.
    why: Option<String>,
    /// What sluice gave of each branch that it was asked of, by the clone's folder and
    /// the branch, so that it is asked once.
    queues: BTreeMap<(PathBuf, String), Result<sluice::Queue, String>>,
}

impl Unanswered {
    pub(super) fn of(host: &Host) -> Unanswered {
        Unanswered {
            folder: host.store.run().ok(),
            ..Unanswered::default()
        }
    }

    fn known(&mut self) -> &Known {
        let folder = &self.folder;
        self.known
            .get_or_insert_with(|| folder.as_ref().map(Known::read).unwrap_or_default())
    }

    /// Where the place of `unit` of `repository` stood when a run last found
    /// that it waits or is held, or none. `reads` is the command that shows
    /// how it stands now.
    fn last(&mut self, repository: &str, unit: &str, reads: Option<String>) -> Option<Stands> {
        let known = self.known();
        let last = known.last(repository, unit, reads)?;
        Some(Stands {
            is_sent_back: known.is_sent_back(repository, unit),
            ..Stands::last(last)
        })
    }

    /// The same, or that it is not known where no run recorded a wait.
    fn last_known(&mut self, repository: &str, unit: &str, reads: Option<String>) -> Stands {
        let last = self.last(repository, unit, reads);
        last.unwrap_or_else(|| self.not_known())
    }

    /// That nobody knows where a place stands, in flume's words.
    fn not_known(&self) -> Stands {
        Stands {
            not_known: Some(self.words()),
            ..Stands::default()
        }
    }

    /// Flume's words of the call that it did not answer in time.
    fn words(&self) -> String {
        let why = self.why.clone();
        why.unwrap_or_else(|| "flume gave no answer in time".to_owned())
    }

    /// What `place`, that of `unit`, waits for where the merge queue holds its
    /// submission and does not test it yet: the approval that the policy of the branch
    /// asks, or the queue itself, since it was submitted. Sluice is asked of it once for
    /// each branch, and only here.
    fn in_queue(&mut self, run: &dyn Run, unit: &Followed, place: &Place) -> Option<Waits> {
        let submission = place.submission.as_ref()?;
        let (id, queued) = submission.queued()?;
        if queued != Queued::Waiting {
            return None;
        }
        let of_queue = |since: Since| {
            Some(Waits {
                on: WaitsOn::MergeQueue,
                since,
            })
        };
        let Some(branch) = submission.target().or(place.base.as_deref()) else {
            let why = "flume does not say to which branch it was submitted";
            return of_queue(Since::Unread(why.to_owned()));
        };
        let key = (unit.folder.clone(), branch.to_owned());
        let asked = self.queues.entry(key);
        let queue = match asked.or_insert_with(|| sluice::queue(run, &unit.folder, branch)) {
            Ok(queue) => queue,
            Err(why) => return of_queue(Since::Unread(why.clone())),
        };
        let at = queue.submitted.get(id).copied().flatten();
        let since = since_or(at, "sluice does not say when it was submitted");
        let Some(approvers) = queue.awaiting.get(id) else {
            return of_queue(since);
        };
        Some(Waits {
            on: WaitsOn::Person {
                act: For::Approval,
                command: None,
                made_by: Some(MadeBy::Branch {
                    branch: branch.to_owned(),
                    approvers: approvers.clone(),
                }),
            },
            since,
        })
    }

    /// Where `place`, that of `unit`, stands, with its wait for room or in the merge
    /// queue where it waits for nobody's act.
    fn stands(&mut self, run: &dyn Run, unit: &Followed, place: &Place) -> Stands {
        let stands = Stands::of(unit, place);
        if stands.wait.is_some() {
            return stands;
        }
        let wait = match &place.for_room {
            Some(given) => Stands::for_room(Some(given), NO_MOMENT).wait,
            None => self.in_queue(run, unit, place),
        };
        Stands { wait, ..stands }
    }

    /// [`Unanswered::last_known`] of the merge of `bolt`, with that of each fix of it.
    fn last_merge(&mut self, bolt: &Bolt) -> Stands {
        let own = self.last(&bolt.repository, &branch(&bolt.name), None);
        let fixes = self.known().of_fixes(&bolt.repository, &goal_of(bolt));
        if own.is_none() && fixes.is_empty() {
            return self.not_known();
        }
        let mut stands = own.unwrap_or_default();
        for fix in fixes {
            stands.takes_fix(Stands::last(fix));
        }
        stands
    }

    /// Whether a follow is at work on the drive. A single pass holds the lock too,
    /// and has no stage started again.
    fn is_followed(&self) -> bool {
        let folder = self.folder.as_ref();
        folder.is_some_and(|folder| folder.is_held() && folder.is_amid_a_run())
    }

    /// Whether `place`, that of `unit`, goes on by itself: a stop cut its stage
    /// off, and the follow at work has flume start that again. It does not once
    /// that follow said that this very question waits for the person
    /// (each-wait-names-whom-or-what-it-waits-on).
    fn goes_on(&mut self, unit: &Followed, place: &Place) -> bool {
        let Some(question) = place.cut_off() else {
            return false;
        };
        let (repository, name) = (&unit.repository, &unit.name);
        self.is_followed() && !self.known().waits_since(repository, name, question.since)
    }

    /// `place`, that of `unit`, as a person reads it: one that goes on by
    /// itself waits for nobody.
    fn as_read(&mut self, unit: &Followed, place: Place) -> Place {
        if self.goes_on(unit, &place) {
            as_going_on(place)
        } else {
            place
        }
    }

    /// Whether `unit`, of whose place flume gives the line `line` alone, goes
    /// on by itself: the follow at work said so last, and the line, which does
    /// not say what cut a stage off, names no hold and no question since.
    fn still_goes_on(&mut self, unit: &Followed, line: &flume::Line) -> bool {
        let is_another = line.is_held() || line.is_question();
        let (repository, name) = (&unit.repository, &unit.name);
        !is_another && self.is_followed() && self.known().goes_on(repository, name)
    }

    /// Whether flume was slow with a read.
    pub(super) fn is_any(&self) -> bool {
        self.line || self.status
    }
}

/// Where the started unit `unit` stands. Where flume does not answer in time,
/// which `unanswered` then says, it is what a run last knew, or not known.
pub(super) fn unit_stands(
    run: &dyn Run,
    unit: &Unit,
    clones: &mut Clones,
    unanswered: &mut Unanswered,
) -> Stands {
    if unanswered.line {
        return unanswered.last_known(&unit.repository, &unit.name, None);
    }
    let folder = match clones.folder(run, &unit.repository) {
        Ok(folder) => folder,
        Err(why) if flume::is_slow(&why) => {
            (unanswered.line, unanswered.why) = (true, Some(why));
            return unanswered.last_known(&unit.repository, &unit.name, None);
        }
        Err(why) => {
            let change = Change::of(&unit.repository, &unit.name, What::NotRead);
            return Stands::unsaid(change.with_words(why));
        }
    };
    place_stands(run, &followed_unit(unit, folder), unanswered)
}

/// The place of `unit` in its repository's clone at `folder`.
pub(super) fn followed_unit(unit: &Unit, folder: PathBuf) -> Followed {
    Followed {
        repository: unit.repository.clone(),
        name: unit.name.clone(),
        title: title_of(&unit.words, &unit.name),
        heading: None,
        place: flume::place_name(&unit.kind, &unit.name),
        id: None,
        folder,
        given: None,
        drop_command: None,
    }
}

/// The command by which flume drops the place `place`, `<kind>--<name>`, of
/// `repository`, in the host's clone of it, or with no clone named where flume
/// gives none.
pub(super) fn drops_place(
    run: &dyn Run,
    clones: &mut Clones,
    repository: &str,
    place: &str,
) -> String {
    match clones.folder(run, repository) {
        Ok(folder) => flume_command("drop", place, "", &folder),
        Err(_) => format!("flume drop {place}"),
    }
}

/// Where the place of `unit` stands. Where flume does not answer in time,
/// which `unanswered` then says, it is what a run last knew, or not known.
///
/// The place's one line says whether it can wait for a person or for room. Its whole
/// status, which gives the words and the line for room, is asked only then. Where flume
/// does not give them in time, and the line says that the place waits, the last words
/// known of it stand, or else the line's own. A place whose stage a stop cut
/// off is at work while a follow has flume start that again.
fn place_stands(run: &dyn Run, unit: &Followed, unanswered: &mut Unanswered) -> Stands {
    let reads = Some(unit.flume("status", ""));
    if unanswered.line {
        return unanswered.last_known(&unit.repository, &unit.name, reads);
    }
    let refused = |why: String| {
        let change = Change::of(&unit.repository, &unit.name, What::NotRead);
        Stands::unsaid(change.with_words(why))
    };
    let (folder, place) = (&unit.folder, &unit.place);
    let line = match flume::line(run, &Halt::default(), TRY_FOR, folder, place) {
        Ok(Some(line)) if !line.goes_on() || line.is_for_room() => line,
        Ok(_) => return Stands::default(),
        Err(why) if flume::is_slow(&why) => {
            (unanswered.line, unanswered.why) = (true, Some(why));
            return unanswered.last_known(&unit.repository, &unit.name, reads);
        }
        Err(why) => return refused(why),
    };
    if !unanswered.status {
        match flume::status(run, folder, place) {
            Ok(Some(place)) => {
                let place = unanswered.as_read(unit, place);
                let stands = unanswered.stands(run, unit, &place);
                if stands.wait.is_none() && line.is_for_room() {
                    return Stands::for_room(None, "flume's line for room does not hold it");
                }
                return Stands {
                    said: waits(unit, &place).into_iter().collect(),
                    ..stands
                };
            }
            Ok(None) => return Stands::default(),
            Err(why) if flume::is_slow(&why) => {
                (unanswered.status, unanswered.why) = (true, Some(why));
            }
            Err(why) if line.is_for_room() => return Stands::for_room(None, &why),
            Err(why) => return refused(why),
        }
    }
    if line.is_for_room() {
        return Stands::for_room(None, &unanswered.words());
    }
    if !line.waits() {
        return unanswered.not_known();
    }
    if unanswered.still_goes_on(unit, &line) {
        return Stands::default();
    }
    let last = unanswered.last(&unit.repository, &unit.name, reads.clone());
    let last = last.filter(|last| last.hold.is_some() == line.is_held());
    if let Some(last) = last {
        // The line has flume's own word for one that stopped.
        return Stands {
            state: last.state.as_ref().map(|_| line.state.clone()),
            ..last
        };
    }
    let since = Since::Unread(unanswered.words());
    if line.is_held() {
        // The line says neither who holds it nor until when.
        let held = Change {
            hold: Some(Hold::default()),
            ..Change::of(&unit.repository, &unit.name, What::Held)
        };
        return Stands {
            wait: waits_by(&held, since),
            said: vec![held.clone()],
            hold: Some(held),
            ..Stands::default()
        };
    }
    let words = format!("{}, whose words flume gives here", line.state);
    let mut waits = Change::of(&unit.repository, &unit.name, What::Waits).with_words(words);
    waits.command = reads;
    waits.shown.asks = line.is_question().then_some(Asks::You);
    Stands {
        state: (!line.is_question()).then(|| line.state.clone()),
        wait: waits_by(&waits, since),
        said: vec![waits],
        is_for_a_person: true,
        ..Stands::default()
    }
}

/// Where the merge of `bolt` stands, whose units have ended and of which the
/// store holds `of`, as flume's status of its place gives it, with what each live
/// fix of it waits for. Once flume was slow it is asked no more. Where flume does not answer in time,
/// which `unanswered` then says, it is what a run last knew, or not known.
pub(super) fn merge_stands(
    host: &Host,
    bolt: &Bolt,
    of: OfMerge<'_>,
    clones: &mut Clones,
    unanswered: &mut Unanswered,
) -> Stands {
    if unanswered.is_any() {
        return unanswered.last_merge(bolt);
    }
    let (run, drive) = (&*host.run, host.store.drive().as_str());
    let read = followed(bolt, run, clones).and_then(|unit| {
        let unit = Followed {
            drop_command: Some(drops(bolt, host.store.named())),
            ..unit
        };
        let place = flume::status(run, &unit.folder, &unit.place)?;
        let place = place.filter(|place| of.is_of(place));
        let told = |place: Place| {
            let is_unasked = is_unasked(run, drive, &place, of)?;
            Ok::<Place, String>(as_told(place, is_unasked))
        };
        Ok((unit, place.map(told).transpose()?))
    });
    let (unit, place) = match read {
        Ok((unit, Some(place))) => (unit, place),
        Ok((_, None)) => {
            return Stands {
                is_unasked: of.ask.is_none_or(|ask| ask.is_canceled),
                ..Stands::default()
            }
        }
        Err(why) if flume::is_slow(&why) => {
            (unanswered.status, unanswered.why) = (true, Some(why));
            return unanswered.last_merge(bolt);
        }
        Err(why) => {
            let change = change_of(bolt, What::NotRead).with_words(why);
            return Stands::unsaid(change);
        }
    };
    let place = unanswered.as_read(&unit, place);
    let mut stands = unanswered.stands(run, &unit, &place);
    stands.is_unasked = place.is_unsubmitted() || is_taken_in_unasked(&place);
    stands.said = changes(&mut Told::default(), &unit, &place, &[], (host.clock)());
    for fix in place.fixes.iter().filter(|fix| fix.ended == "live") {
        stands.takes_fix(place_stands(run, &unit.fix(fix), unanswered));
    }
    stands
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use proptest::prelude::*;
    use weir_bounded::Halt;
    use weir_resident::children::{Call, Ended};
    use weir_resident::kit::{self, Answer as Said, Scripted, Setup};

    use super::*;
    use crate::commands::run::tests::bolt;
    use crate::commands::support;

    proptest! {
        /// Whatever a bolt's goal says, flume takes the title of its launch:
        /// one line of 1 to 200 characters, the goal's own words from the
        /// first on, or the bolt's name in words where it says none.
        #[test]
        fn the_title_of_a_bolts_launch(goal in "([a-zé'-]{1,30}[.]?[ \n\t]{1,2}){0,40}") {
            let mut held = bolt(1, "the-bolt");
            held.goal = goal.clone();
            let title = launch_title(&held);
            let long = title.chars().count();
            prop_assert!((1..=200).contains(&long) && !title.contains(['\n', '\t']), "{title:?}");
            let goal = goal_of(&held);
            let words: Vec<&str> = goal.split_whitespace().collect();
            let given: Vec<&str> = title.split(' ').collect();
            if words.is_empty() {
                prop_assert_eq!(title, "the bolt");
            } else {
                prop_assert!(words.starts_with(&given), "{title:?}");
                let next = words.get(given.len()).map(|next| long + 1 + next.chars().count());
                prop_assert!(next.is_none_or(|next| next > 200), "{title:?}");
            }
        }
    }

    proptest! {
        /// Whatever paths a goal names and wherever they stand, the title of
        /// its launch names none, and no part of one.
        #[test]
        fn a_goal_that_names_paths(
            parts in prop::collection::vec(
                (
                    prop::sample::select(vec!["", "(", "`", "\"", "at:", "**"]),
                    prop::sample::select(vec![
                        "/Users/ada/plans", "/home/ada/plans/", "~/ada/plans.md", "~ada/plans",
                        "/tmp/ada", "file:///home/ada/plans", "Keep", "src/cart.rs",
                    ]),
                    prop::sample::select(vec![" ", "\n", ". ", ", ", "` "]),
                ),
                1..30,
            ),
        ) {
            let mut held = bolt(1, "the-bolt");
            held.goal = parts.iter().map(|(a, b, c)| format!("{a}{b}{c}")).collect();
            let title = launch_title(&held);
            prop_assert!(!weir_words::holds(&title, weir_words::Held::Path), "{title:?}");
            prop_assert!(!title.contains("ada") && !title.contains("plans"), "{title:?}");
        }
    }

    /// Each path in a goal gives way to `<path>`, and its other words stay.
    #[test]
    fn a_goal_with_a_path() {
        for (goal, title) in [
            ("Read /Users/ada/plans first.", "Read <path> first"),
            ("Move ~/ada/plans.md, then stop.", "Move <path>, then stop"),
            ("Keep src/cart.rs as it is.", "Keep src/cart.rs as it is"),
        ] {
            let mut held = bolt(1, "the-bolt");
            held.goal = goal.to_owned();
            assert_eq!(launch_title(&held), title);
        }
    }

    /// A bolt is called by the title that its goal opens with, and lands under
    /// it alone; where no empty line follows the first line, by the whole goal.
    #[test]
    fn a_goal_that_opens_with_a_title() {
        for (goal, title) in [
            (
                "Friends are greeted\n\nEach mail says hello.",
                "Friends are greeted",
            ),
            (
                "Friends are greeted.\n\nOne.\n\nTwo.",
                "Friends are greeted",
            ),
            (
                "Friends are greeted.\nEach mail says hello.",
                "Friends are greeted. Each mail says hello",
            ),
            ("Friends are greeted.", "Friends are greeted"),
        ] {
            let mut held = bolt(1, "the-bolt");
            held.goal = goal.to_owned();
            assert_eq!(launch_title(&held), title, "{goal:?}");
        }
    }

    /// A goal of one word longer than flume takes is cut in the word.
    #[test]
    fn a_goal_of_one_long_word() {
        let mut held = bolt(1, "the-bolt");
        held.goal = "é".repeat(201);
        assert_eq!(launch_title(&held), "é".repeat(200));
    }

    /// A bolt's launch is asked for once, by the id of its start. A flume that
    /// takes none refuses it, in its own words.
    #[test]
    fn a_bolts_launch_whose_id_flume_does_not_take() {
        struct Asked(Said, Arc<Mutex<Vec<Vec<String>>>>);
        impl Run for Asked {
            fn output(&self, call: Call, halt: &Halt) -> std::io::Result<Ended> {
                let arguments = call.command().get_args();
                let arguments = arguments.map(|each| each.to_str().unwrap().to_owned());
                let arguments: Vec<String> = arguments.collect();
                self.1.lock().unwrap().push(arguments.clone());
                let script = Scripted::default();
                let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
                script.script("flume", &arguments, self.0.clone());
                script.output(call, halt)
            }
        }
        let gives = "the attached drive d1, whose launches with an id come as its offers";
        let refusal = json!({"refused": {"refusal": {"reason": gives}}}).to_string();
        let knows_none = "error: unexpected argument '--id' found";
        for (refused, words) in [
            (Said::code(2).stderr(knows_none), knows_none),
            (Said::code(1).stdout(refusal), gives),
        ] {
            kit::run(Setup::default(), move |kit| async move {
                let mut host = support::host(&kit, "");
                let asked = Arc::<Mutex<Vec<Vec<String>>>>::default();
                host.run = Box::new(Asked(refused, Arc::clone(&asked)));
                let started = Started {
                    launch: Some("lch-1".into()),
                    place: None,
                    branch: "trunk".into(),
                };
                let of = (&bolt(1, "the-bolt"), &started);
                let mut bolts = Bolts::default();
                let why = bolts.start(&host, of, ("/clones/rollway".into(), None), None);
                let why = why.unwrap_err();
                assert!(why.is_refusal && why.words.contains(words), "{why:?}");
                let asked = asked.lock().unwrap();
                let [launch] = &asked[..] else {
                    panic!("{asked:?}")
                };
                for option in [["--id", "lch-1"], ["--base", "trunk"]] {
                    assert!(launch.windows(2).any(|pair| pair == option), "{launch:?}");
                }
            });
        }
    }

    /// While a fix of a bolt is live, flume can say that nobody asked for
    /// the merge: the bolt then does not count as unasked, or the same
    /// failed head is asked for again.
    #[test]
    fn a_bolt_with_a_live_fix_counts_as_asked() {
        let place = |ended: &str| -> Place {
            serde_json::from_value(json!({
                "submission": {"read": {"found": {"submission": {
                    "id": "3", "state": {"failed": {"words": "#3 failed on main."}},
                }}}},
                "fixes": [
                    {"name": "the-bolt-1", "place": "/places/1", "ended": "dropped"},
                    {"name": "the-bolt-2", "place": "/places/2", "ended": ended},
                ],
                "waiting_on": {"act": "retry", "why": "unsubmitted"},
            }))
            .unwrap()
        };
        assert_eq!(stage(&place("live"), None), BoltStage::MergeFailed);
        assert_eq!(stage(&place("landed"), None), BoltStage::BranchCreated);
    }

    /// A withdrawn submission leaves the bolt unasked where Rollway took its
    /// newest ask back. Where a person withdrew it, the ask is not made again,
    /// and how many submissions there were says nothing.
    #[test]
    fn a_bolt_whose_submission_is_withdrawn() {
        let place: Place = serde_json::from_value(json!({
            "launch_id": "lch-1",
            "submission": {
                "read": {"found": {"submission": {"id": "3", "state": "withdrawn"}}},
                "submits": 1, "verdict": "withdrawn",
            },
            "waiting_on": {"act": "retry", "why": "submission"},
        }))
        .unwrap();
        let is_unasked = |ask: Option<(i64, bool)>| {
            let ask = ask.map(|(number, is_canceled)| MergeAsk {
                number,
                head: None,
                is_canceled,
            });
            stage(&place, ask.as_ref()) == BoltStage::BranchCreated
        };
        assert!(is_unasked(Some((1, true))));
        assert!(!is_unasked(Some((1, false))));
        assert!(!is_unasked(Some((2, false))));
        assert!(!is_unasked(None));
    }

    /// The next ask goes by a number past each that either store holds,
    /// unless the newest still stands for the same head; and a cancel is of
    /// the request that stands.
    #[test]
    fn the_number_of_an_ask() {
        const LAUNCH: &str = "lch-6791e0ed211b1408b6d9da87523872c6";
        const HEAD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        const NEXT: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let bolt = bolt(1, "the-bolt");
        let of = (&bolt, LAUNCH);
        let numbered = |held: &[(i64, &str)]| Numbered {
            launch: LAUNCH.into(),
            held: serde_json::from_value(json!(held
                .iter()
                .map(|(number, status)| json!({
                    "launch": LAUNCH, "request_number": number,
                    "canceled": *status == "canceled", "statuses": [{"status": status}],
                }))
                .collect::<Vec<_>>()))
            .unwrap(),
        };
        let ask = |number, is_canceled| MergeAsk {
            number,
            head: Some(HEAD.into()),
            is_canceled,
        };
        let next = |ask: Option<MergeAsk>, held: &[(i64, &str)], head: &str| {
            let next = next_ask(
                of,
                ask.as_ref(),
                Some(&numbered(held)),
                head,
                "2026-12-12T10:00:00Z",
            );
            next.unwrap().map(|(next, event)| {
                assert_eq!(event.args()["request_number"], next.number);
                assert_eq!(event.args()["launch"], LAUNCH);
                next.number
            })
        };
        assert_eq!(next(None, &[], HEAD), Some(1));
        // Written, and flume was not asked, or has it.
        assert_eq!(next(Some(ask(1, false)), &[], HEAD), None);
        assert_eq!(next(Some(ask(1, false)), &[(1, "queued")], HEAD), None);
        assert_eq!(next(Some(ask(1, false)), &[(1, "blocked")], HEAD), None);
        assert_eq!(next(Some(ask(1, false)), &[(1, "queued")], NEXT), Some(2));
        for over in ["failed", "rejected", "head-changed", "canceled"] {
            assert_eq!(
                next(Some(ask(1, false)), &[(1, over)], HEAD),
                Some(2),
                "{over}"
            );
        }
        assert_eq!(next(Some(ask(1, true)), &[], HEAD), Some(2));
        // A person asked by flume's own command.
        assert_eq!(
            next(Some(ask(1, false)), &[(1, "failed"), (4, "failed")], HEAD),
            Some(5)
        );
        assert_eq!(next(None, &[(3, "canceled")], HEAD), Some(4));

        let cancel = |ask: Option<MergeAsk>, held: &[(i64, &str)]| {
            let cancel = cancel_of(
                of,
                ask.as_ref(),
                Some(&numbered(held)),
                "2026-12-12T10:00:00Z",
            );
            cancel.unwrap().map(|(canceled, _)| canceled.number)
        };
        assert_eq!(cancel(Some(ask(1, false)), &[(1, "queued")]), Some(1));
        assert_eq!(cancel(Some(ask(1, true)), &[(1, "queued")]), None);
        assert_eq!(cancel(Some(ask(1, true)), &[(2, "queued")]), Some(2));
    }

    /// A bolt whose head nothing names yet, and one whose ask was taken back for a drop
    /// that is refused, say what looks again: a resident that the person starts, or the one that runs.
    #[test]
    fn a_bolt_that_waits_while_the_resident_runs() {
        kit::run(Setup::default(), |kit| async move {
            let host = support::host(&kit, "");
            let made = [support::made_bolt(&support::id(0xb1), "the-bolt")];
            support::approved(&host, support::id(0xa1), &made, &[]).await;
            let bolt = host.store.read().await.unwrap().0.plan.bolts[0].clone();
            let itself = "Rollway goes on with it by itself. See it: rollway run --follow";
            for is_kept in [false, true] {
                let _resident = match is_kept {
                    true => Some(support::resident(&host).await),
                    false => None,
                };
                let passes = Bolts::default().may_pass(&host, &bolt, "4e1f0a2", true);
                let expected = if is_kept {
                    format!("so its merge is not asked for; {itself}")
                } else {
                    "so its merge is not asked for; the next pass looks again, and where it lasts, this says what to do: rollway host".to_owned()
                };
                let passes = passes.unwrap();
                assert!(passes.ends_with(&expected), "{passes}");

                let refused = after_refusal(&host, &bolt, &TakenBack::InTime).await;
                let expected = if is_kept {
                    format!("does not land by that ask; {itself}")
                } else {
                    "does not land by that ask; a run asks for it again once it is due, and where none is at work: rollway host".to_owned()
                };
                assert!(refused.ends_with(&expected), "{refused}");
            }
        });
    }
}

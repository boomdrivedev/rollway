// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(dead_code, missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
pub mod v1;
/// The number of each version of the schema, in order.
pub const VERSIONS: &[u32] = &[1];
/// The name `v<N>.<Name>` of each event or body, by version and
/// then by name.
pub const NAMES: &[&str] = &[
    "v1.BoltApproved",
    "v1.BoltBranchCreated",
    "v1.BoltClosed",
    "v1.BoltMergeCancelRequested",
    "v1.BoltMergeRequested",
    "v1.BoltMergeStatusChanged",
    "v1.BoltMoved",
    "v1.BoltOwnerRemoved",
    "v1.BoltOwnerSet",
    "v1.BoltPolicySet",
    "v1.ElaborationAnswered",
    "v1.ElaborationEnded",
    "v1.ElaborationProposed",
    "v1.ElaborationRenamed",
    "v1.ElaborationSignalsRead",
    "v1.ElaborationStarted",
    "v1.IntentJoined",
    "v1.IntentLeft",
    "v1.IntentOwnerSet",
    "v1.MilestoneReached",
    "v1.MilestoneTargetEnded",
    "v1.MilestonesChanged",
    "v1.ProposalAnswered",
    "v1.ProposalChanged",
    "v1.ProposalMade",
    "v1.ProposalPartAnswered",
    "v1.ProposalPartsSet",
    "v1.ProposalWithdrawn",
    "v1.RepositoriesPlanned",
    "v1.UnitAdded",
    "v1.UnitMerged",
    "v1.UnitStarted",
    "v1.UnitWaitsSet",
    "v1.WorkAttemptAmended",
    "v1.WorkAttemptFinished",
    "v1.WorkAttemptStarted",
    "v1.WorkRemoved",
    "v1.WorkRetryRequested",
];
/// The text of each version's files.
const SCHEMA: &[::weir_instance::Version<'static>] = &[v1::SCHEMA];
/// Holds `args` to the file of `name`, `v<N>.<Name>`, as weir's one
/// check does: every limit and format of the file, with the
/// version's own shared definitions, fetching nothing.
pub fn check(
    name: &str,
    args: &::serde_json::Value,
) -> ::std::result::Result<(), ::weir_instance::Refused> {
    ::weir_instance::check(SCHEMA, name, args)
}
/// Builds the checker of `name`, `v<N>.<Name>`, as weir's one check
/// builds it: it holds any number of values to the file and builds
/// nothing more. The caller keeps it. A name of no event is refused.
pub fn checker(
    name: &str,
) -> ::std::result::Result<::weir_instance::Checker, ::weir_instance::Refused> {
    ::weir_instance::checker(SCHEMA, name)
}
/// The name `v<N>.<Name>` of each event marked skippable, by
/// version and then by name: a reader that does not know one of
/// these events may pass over it. Every other event is critical,
/// and a reader that does not know it stops at it.
pub const SKIPPABLE: &[&str] = &[];
/// Each event of each version: `<Name>` in the lowest version that
/// holds `<Name>`, and `V<N><Name>` in each later version `<N>`.
#[derive(Clone, Debug)]
pub enum Event {
    BoltApproved(v1::BoltApproved),
    BoltBranchCreated(v1::BoltBranchCreated),
    BoltClosed(v1::BoltClosed),
    BoltMergeCancelRequested(v1::BoltMergeCancelRequested),
    BoltMergeRequested(v1::BoltMergeRequested),
    BoltMergeStatusChanged(v1::BoltMergeStatusChanged),
    BoltMoved(v1::BoltMoved),
    BoltOwnerRemoved(v1::BoltOwnerRemoved),
    BoltOwnerSet(v1::BoltOwnerSet),
    BoltPolicySet(v1::BoltPolicySet),
    ElaborationAnswered(v1::ElaborationAnswered),
    ElaborationEnded(v1::ElaborationEnded),
    ElaborationProposed(v1::ElaborationProposed),
    ElaborationRenamed(v1::ElaborationRenamed),
    ElaborationSignalsRead(v1::ElaborationSignalsRead),
    ElaborationStarted(v1::ElaborationStarted),
    IntentJoined(v1::IntentJoined),
    IntentLeft(v1::IntentLeft),
    IntentOwnerSet(v1::IntentOwnerSet),
    MilestoneReached(v1::MilestoneReached),
    MilestoneTargetEnded(v1::MilestoneTargetEnded),
    MilestonesChanged(v1::MilestonesChanged),
    ProposalAnswered(v1::ProposalAnswered),
    ProposalChanged(v1::ProposalChanged),
    ProposalMade(v1::ProposalMade),
    ProposalPartAnswered(v1::ProposalPartAnswered),
    ProposalPartsSet(v1::ProposalPartsSet),
    ProposalWithdrawn(v1::ProposalWithdrawn),
    RepositoriesPlanned(v1::RepositoriesPlanned),
    UnitAdded(v1::UnitAdded),
    UnitMerged(v1::UnitMerged),
    UnitStarted(v1::UnitStarted),
    UnitWaitsSet(v1::UnitWaitsSet),
    WorkAttemptAmended(v1::WorkAttemptAmended),
    WorkAttemptFinished(v1::WorkAttemptFinished),
    WorkAttemptStarted(v1::WorkAttemptStarted),
    WorkRemoved(v1::WorkRemoved),
    WorkRetryRequested(v1::WorkRetryRequested),
}
impl ::std::convert::From<v1::BoltApproved> for Event {
    fn from(event: v1::BoltApproved) -> Self {
        Event::BoltApproved(event)
    }
}
impl ::std::convert::From<v1::BoltBranchCreated> for Event {
    fn from(event: v1::BoltBranchCreated) -> Self {
        Event::BoltBranchCreated(event)
    }
}
impl ::std::convert::From<v1::BoltClosed> for Event {
    fn from(event: v1::BoltClosed) -> Self {
        Event::BoltClosed(event)
    }
}
impl ::std::convert::From<v1::BoltMergeCancelRequested> for Event {
    fn from(event: v1::BoltMergeCancelRequested) -> Self {
        Event::BoltMergeCancelRequested(event)
    }
}
impl ::std::convert::From<v1::BoltMergeRequested> for Event {
    fn from(event: v1::BoltMergeRequested) -> Self {
        Event::BoltMergeRequested(event)
    }
}
impl ::std::convert::From<v1::BoltMergeStatusChanged> for Event {
    fn from(event: v1::BoltMergeStatusChanged) -> Self {
        Event::BoltMergeStatusChanged(event)
    }
}
impl ::std::convert::From<v1::BoltMoved> for Event {
    fn from(event: v1::BoltMoved) -> Self {
        Event::BoltMoved(event)
    }
}
impl ::std::convert::From<v1::BoltOwnerRemoved> for Event {
    fn from(event: v1::BoltOwnerRemoved) -> Self {
        Event::BoltOwnerRemoved(event)
    }
}
impl ::std::convert::From<v1::BoltOwnerSet> for Event {
    fn from(event: v1::BoltOwnerSet) -> Self {
        Event::BoltOwnerSet(event)
    }
}
impl ::std::convert::From<v1::BoltPolicySet> for Event {
    fn from(event: v1::BoltPolicySet) -> Self {
        Event::BoltPolicySet(event)
    }
}
impl ::std::convert::From<v1::ElaborationAnswered> for Event {
    fn from(event: v1::ElaborationAnswered) -> Self {
        Event::ElaborationAnswered(event)
    }
}
impl ::std::convert::From<v1::ElaborationEnded> for Event {
    fn from(event: v1::ElaborationEnded) -> Self {
        Event::ElaborationEnded(event)
    }
}
impl ::std::convert::From<v1::ElaborationProposed> for Event {
    fn from(event: v1::ElaborationProposed) -> Self {
        Event::ElaborationProposed(event)
    }
}
impl ::std::convert::From<v1::ElaborationRenamed> for Event {
    fn from(event: v1::ElaborationRenamed) -> Self {
        Event::ElaborationRenamed(event)
    }
}
impl ::std::convert::From<v1::ElaborationSignalsRead> for Event {
    fn from(event: v1::ElaborationSignalsRead) -> Self {
        Event::ElaborationSignalsRead(event)
    }
}
impl ::std::convert::From<v1::ElaborationStarted> for Event {
    fn from(event: v1::ElaborationStarted) -> Self {
        Event::ElaborationStarted(event)
    }
}
impl ::std::convert::From<v1::IntentJoined> for Event {
    fn from(event: v1::IntentJoined) -> Self {
        Event::IntentJoined(event)
    }
}
impl ::std::convert::From<v1::IntentLeft> for Event {
    fn from(event: v1::IntentLeft) -> Self {
        Event::IntentLeft(event)
    }
}
impl ::std::convert::From<v1::IntentOwnerSet> for Event {
    fn from(event: v1::IntentOwnerSet) -> Self {
        Event::IntentOwnerSet(event)
    }
}
impl ::std::convert::From<v1::MilestoneReached> for Event {
    fn from(event: v1::MilestoneReached) -> Self {
        Event::MilestoneReached(event)
    }
}
impl ::std::convert::From<v1::MilestoneTargetEnded> for Event {
    fn from(event: v1::MilestoneTargetEnded) -> Self {
        Event::MilestoneTargetEnded(event)
    }
}
impl ::std::convert::From<v1::MilestonesChanged> for Event {
    fn from(event: v1::MilestonesChanged) -> Self {
        Event::MilestonesChanged(event)
    }
}
impl ::std::convert::From<v1::ProposalAnswered> for Event {
    fn from(event: v1::ProposalAnswered) -> Self {
        Event::ProposalAnswered(event)
    }
}
impl ::std::convert::From<v1::ProposalChanged> for Event {
    fn from(event: v1::ProposalChanged) -> Self {
        Event::ProposalChanged(event)
    }
}
impl ::std::convert::From<v1::ProposalMade> for Event {
    fn from(event: v1::ProposalMade) -> Self {
        Event::ProposalMade(event)
    }
}
impl ::std::convert::From<v1::ProposalPartAnswered> for Event {
    fn from(event: v1::ProposalPartAnswered) -> Self {
        Event::ProposalPartAnswered(event)
    }
}
impl ::std::convert::From<v1::ProposalPartsSet> for Event {
    fn from(event: v1::ProposalPartsSet) -> Self {
        Event::ProposalPartsSet(event)
    }
}
impl ::std::convert::From<v1::ProposalWithdrawn> for Event {
    fn from(event: v1::ProposalWithdrawn) -> Self {
        Event::ProposalWithdrawn(event)
    }
}
impl ::std::convert::From<v1::RepositoriesPlanned> for Event {
    fn from(event: v1::RepositoriesPlanned) -> Self {
        Event::RepositoriesPlanned(event)
    }
}
impl ::std::convert::From<v1::UnitAdded> for Event {
    fn from(event: v1::UnitAdded) -> Self {
        Event::UnitAdded(event)
    }
}
impl ::std::convert::From<v1::UnitMerged> for Event {
    fn from(event: v1::UnitMerged) -> Self {
        Event::UnitMerged(event)
    }
}
impl ::std::convert::From<v1::UnitStarted> for Event {
    fn from(event: v1::UnitStarted) -> Self {
        Event::UnitStarted(event)
    }
}
impl ::std::convert::From<v1::UnitWaitsSet> for Event {
    fn from(event: v1::UnitWaitsSet) -> Self {
        Event::UnitWaitsSet(event)
    }
}
impl ::std::convert::From<v1::WorkAttemptAmended> for Event {
    fn from(event: v1::WorkAttemptAmended) -> Self {
        Event::WorkAttemptAmended(event)
    }
}
impl ::std::convert::From<v1::WorkAttemptFinished> for Event {
    fn from(event: v1::WorkAttemptFinished) -> Self {
        Event::WorkAttemptFinished(event)
    }
}
impl ::std::convert::From<v1::WorkAttemptStarted> for Event {
    fn from(event: v1::WorkAttemptStarted) -> Self {
        Event::WorkAttemptStarted(event)
    }
}
impl ::std::convert::From<v1::WorkRemoved> for Event {
    fn from(event: v1::WorkRemoved) -> Self {
        Event::WorkRemoved(event)
    }
}
impl ::std::convert::From<v1::WorkRetryRequested> for Event {
    fn from(event: v1::WorkRetryRequested) -> Self {
        Event::WorkRetryRequested(event)
    }
}
impl Event {
    /// The name `v<N>.<Name>` of each event, by version and then by
    /// name.
    pub const NAMES: &'static [&'static str] = self::NAMES;
    /// The event's name, `v<N>.<Name>`.
    pub fn name(&self) -> &'static str {
        match self {
            Event::BoltApproved(_) => "v1.BoltApproved",
            Event::BoltBranchCreated(_) => "v1.BoltBranchCreated",
            Event::BoltClosed(_) => "v1.BoltClosed",
            Event::BoltMergeCancelRequested(_) => "v1.BoltMergeCancelRequested",
            Event::BoltMergeRequested(_) => "v1.BoltMergeRequested",
            Event::BoltMergeStatusChanged(_) => "v1.BoltMergeStatusChanged",
            Event::BoltMoved(_) => "v1.BoltMoved",
            Event::BoltOwnerRemoved(_) => "v1.BoltOwnerRemoved",
            Event::BoltOwnerSet(_) => "v1.BoltOwnerSet",
            Event::BoltPolicySet(_) => "v1.BoltPolicySet",
            Event::ElaborationAnswered(_) => "v1.ElaborationAnswered",
            Event::ElaborationEnded(_) => "v1.ElaborationEnded",
            Event::ElaborationProposed(_) => "v1.ElaborationProposed",
            Event::ElaborationRenamed(_) => "v1.ElaborationRenamed",
            Event::ElaborationSignalsRead(_) => "v1.ElaborationSignalsRead",
            Event::ElaborationStarted(_) => "v1.ElaborationStarted",
            Event::IntentJoined(_) => "v1.IntentJoined",
            Event::IntentLeft(_) => "v1.IntentLeft",
            Event::IntentOwnerSet(_) => "v1.IntentOwnerSet",
            Event::MilestoneReached(_) => "v1.MilestoneReached",
            Event::MilestoneTargetEnded(_) => "v1.MilestoneTargetEnded",
            Event::MilestonesChanged(_) => "v1.MilestonesChanged",
            Event::ProposalAnswered(_) => "v1.ProposalAnswered",
            Event::ProposalChanged(_) => "v1.ProposalChanged",
            Event::ProposalMade(_) => "v1.ProposalMade",
            Event::ProposalPartAnswered(_) => "v1.ProposalPartAnswered",
            Event::ProposalPartsSet(_) => "v1.ProposalPartsSet",
            Event::ProposalWithdrawn(_) => "v1.ProposalWithdrawn",
            Event::RepositoriesPlanned(_) => "v1.RepositoriesPlanned",
            Event::UnitAdded(_) => "v1.UnitAdded",
            Event::UnitMerged(_) => "v1.UnitMerged",
            Event::UnitStarted(_) => "v1.UnitStarted",
            Event::UnitWaitsSet(_) => "v1.UnitWaitsSet",
            Event::WorkAttemptAmended(_) => "v1.WorkAttemptAmended",
            Event::WorkAttemptFinished(_) => "v1.WorkAttemptFinished",
            Event::WorkAttemptStarted(_) => "v1.WorkAttemptStarted",
            Event::WorkRemoved(_) => "v1.WorkRemoved",
            Event::WorkRetryRequested(_) => "v1.WorkRetryRequested",
        }
    }
    /// The number of the event's version.
    pub fn version(&self) -> u32 {
        match self {
            Event::BoltApproved(_) => 1,
            Event::BoltBranchCreated(_) => 1,
            Event::BoltClosed(_) => 1,
            Event::BoltMergeCancelRequested(_) => 1,
            Event::BoltMergeRequested(_) => 1,
            Event::BoltMergeStatusChanged(_) => 1,
            Event::BoltMoved(_) => 1,
            Event::BoltOwnerRemoved(_) => 1,
            Event::BoltOwnerSet(_) => 1,
            Event::BoltPolicySet(_) => 1,
            Event::ElaborationAnswered(_) => 1,
            Event::ElaborationEnded(_) => 1,
            Event::ElaborationProposed(_) => 1,
            Event::ElaborationRenamed(_) => 1,
            Event::ElaborationSignalsRead(_) => 1,
            Event::ElaborationStarted(_) => 1,
            Event::IntentJoined(_) => 1,
            Event::IntentLeft(_) => 1,
            Event::IntentOwnerSet(_) => 1,
            Event::MilestoneReached(_) => 1,
            Event::MilestoneTargetEnded(_) => 1,
            Event::MilestonesChanged(_) => 1,
            Event::ProposalAnswered(_) => 1,
            Event::ProposalChanged(_) => 1,
            Event::ProposalMade(_) => 1,
            Event::ProposalPartAnswered(_) => 1,
            Event::ProposalPartsSet(_) => 1,
            Event::ProposalWithdrawn(_) => 1,
            Event::RepositoriesPlanned(_) => 1,
            Event::UnitAdded(_) => 1,
            Event::UnitMerged(_) => 1,
            Event::UnitStarted(_) => 1,
            Event::UnitWaitsSet(_) => 1,
            Event::WorkAttemptAmended(_) => 1,
            Event::WorkAttemptFinished(_) => 1,
            Event::WorkAttemptStarted(_) => 1,
            Event::WorkRemoved(_) => 1,
            Event::WorkRetryRequested(_) => 1,
        }
    }
    /// The event's arguments, the JSON its type writes: null where
    /// its type could not write it, which its check refuses.
    pub fn args(&self) -> ::serde_json::Value {
        let written = match self {
            Event::BoltApproved(event) => ::serde_json::to_value(event),
            Event::BoltBranchCreated(event) => ::serde_json::to_value(event),
            Event::BoltClosed(event) => ::serde_json::to_value(event),
            Event::BoltMergeCancelRequested(event) => ::serde_json::to_value(event),
            Event::BoltMergeRequested(event) => ::serde_json::to_value(event),
            Event::BoltMergeStatusChanged(event) => ::serde_json::to_value(event),
            Event::BoltMoved(event) => ::serde_json::to_value(event),
            Event::BoltOwnerRemoved(event) => ::serde_json::to_value(event),
            Event::BoltOwnerSet(event) => ::serde_json::to_value(event),
            Event::BoltPolicySet(event) => ::serde_json::to_value(event),
            Event::ElaborationAnswered(event) => ::serde_json::to_value(event),
            Event::ElaborationEnded(event) => ::serde_json::to_value(event),
            Event::ElaborationProposed(event) => ::serde_json::to_value(event),
            Event::ElaborationRenamed(event) => ::serde_json::to_value(event),
            Event::ElaborationSignalsRead(event) => ::serde_json::to_value(event),
            Event::ElaborationStarted(event) => ::serde_json::to_value(event),
            Event::IntentJoined(event) => ::serde_json::to_value(event),
            Event::IntentLeft(event) => ::serde_json::to_value(event),
            Event::IntentOwnerSet(event) => ::serde_json::to_value(event),
            Event::MilestoneReached(event) => ::serde_json::to_value(event),
            Event::MilestoneTargetEnded(event) => ::serde_json::to_value(event),
            Event::MilestonesChanged(event) => ::serde_json::to_value(event),
            Event::ProposalAnswered(event) => ::serde_json::to_value(event),
            Event::ProposalChanged(event) => ::serde_json::to_value(event),
            Event::ProposalMade(event) => ::serde_json::to_value(event),
            Event::ProposalPartAnswered(event) => ::serde_json::to_value(event),
            Event::ProposalPartsSet(event) => ::serde_json::to_value(event),
            Event::ProposalWithdrawn(event) => ::serde_json::to_value(event),
            Event::RepositoriesPlanned(event) => ::serde_json::to_value(event),
            Event::UnitAdded(event) => ::serde_json::to_value(event),
            Event::UnitMerged(event) => ::serde_json::to_value(event),
            Event::UnitStarted(event) => ::serde_json::to_value(event),
            Event::UnitWaitsSet(event) => ::serde_json::to_value(event),
            Event::WorkAttemptAmended(event) => ::serde_json::to_value(event),
            Event::WorkAttemptFinished(event) => ::serde_json::to_value(event),
            Event::WorkAttemptStarted(event) => ::serde_json::to_value(event),
            Event::WorkRemoved(event) => ::serde_json::to_value(event),
            Event::WorkRetryRequested(event) => ::serde_json::to_value(event),
        };
        written.unwrap_or(::serde_json::Value::Null)
    }
    /// Holds the event's arguments to its version. A writer makes its
    /// event from JSON with `write`, which refuses a property that the
    /// version lacks and names its place. It builds a checker for
    /// this one event: for many events, call `check_by`.
    pub fn check(&self) -> ::std::result::Result<(), ::weir_instance::Refused> {
        self::check(self.name(), &self.args())
    }
    /// `check`, by the checker of the event's name that `checkers`
    /// hold.
    pub fn check_by(
        &self,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<(), ::weir_instance::Refused> {
        checkers.checker(self.name())?.check(&self.args())
    }
    /// Reads the event of `name`, which a store gave, from its
    /// arguments: leaves out each property that the event's version
    /// lacks, at any depth, and holds the rest to the version. A
    /// name of no event is refused, and so are arguments whose rest
    /// the check refuses, as it refuses it. A writer makes its event
    /// with `write`, which refuses a property that this read would
    /// leave out. It builds a checker for this one event: for many
    /// events, call `read_by`.
    pub fn read(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let args = ::weir_instance::read(SCHEMA, name, args)?;
        Event::typed(name, args)
    }
    /// `read`, by the checker of `name` that `checkers` hold.
    pub fn read_by(
        name: &str,
        args: ::serde_json::Value,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let args = checkers.checker(name)?.read(args)?;
        Event::typed(name, args)
    }
    /// Makes the event of `name`, which a tool means to write, from
    /// its arguments. It refuses a property that the event's version
    /// lacks, at any depth, naming the place of each, and then what
    /// the check refuses. It writes nothing. It builds a checker for
    /// this one event: for many events, call `write_by`.
    pub fn write(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        ::weir_instance::write(SCHEMA, name, &args)?;
        Event::typed(name, args)
    }
    /// `write`, by the checker of `name` that `checkers` hold.
    pub fn write_by(
        name: &str,
        args: ::serde_json::Value,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        checkers.checker(name)?.write(&args)?;
        Event::typed(name, args)
    }
    /// The event of `name` from arguments that its version takes.
    fn typed(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let unread = || ::weir_instance::Refused::Unread {
            name: name.to_string(),
        };
        match name {
            "v1.BoltApproved" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltApproved)
                    .map_err(|_| unread())
            }
            "v1.BoltBranchCreated" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltBranchCreated)
                    .map_err(|_| unread())
            }
            "v1.BoltClosed" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltClosed)
                    .map_err(|_| unread())
            }
            "v1.BoltMergeCancelRequested" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltMergeCancelRequested)
                    .map_err(|_| unread())
            }
            "v1.BoltMergeRequested" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltMergeRequested)
                    .map_err(|_| unread())
            }
            "v1.BoltMergeStatusChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltMergeStatusChanged)
                    .map_err(|_| unread())
            }
            "v1.BoltMoved" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltMoved)
                    .map_err(|_| unread())
            }
            "v1.BoltOwnerRemoved" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltOwnerRemoved)
                    .map_err(|_| unread())
            }
            "v1.BoltOwnerSet" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltOwnerSet)
                    .map_err(|_| unread())
            }
            "v1.BoltPolicySet" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltPolicySet)
                    .map_err(|_| unread())
            }
            "v1.ElaborationAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::ElaborationAnswered)
                    .map_err(|_| unread())
            }
            "v1.ElaborationEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::ElaborationEnded)
                    .map_err(|_| unread())
            }
            "v1.ElaborationProposed" => {
                ::serde_json::from_value(args)
                    .map(Event::ElaborationProposed)
                    .map_err(|_| unread())
            }
            "v1.ElaborationRenamed" => {
                ::serde_json::from_value(args)
                    .map(Event::ElaborationRenamed)
                    .map_err(|_| unread())
            }
            "v1.ElaborationSignalsRead" => {
                ::serde_json::from_value(args)
                    .map(Event::ElaborationSignalsRead)
                    .map_err(|_| unread())
            }
            "v1.ElaborationStarted" => {
                ::serde_json::from_value(args)
                    .map(Event::ElaborationStarted)
                    .map_err(|_| unread())
            }
            "v1.IntentJoined" => {
                ::serde_json::from_value(args)
                    .map(Event::IntentJoined)
                    .map_err(|_| unread())
            }
            "v1.IntentLeft" => {
                ::serde_json::from_value(args)
                    .map(Event::IntentLeft)
                    .map_err(|_| unread())
            }
            "v1.IntentOwnerSet" => {
                ::serde_json::from_value(args)
                    .map(Event::IntentOwnerSet)
                    .map_err(|_| unread())
            }
            "v1.MilestoneReached" => {
                ::serde_json::from_value(args)
                    .map(Event::MilestoneReached)
                    .map_err(|_| unread())
            }
            "v1.MilestoneTargetEnded" => {
                ::serde_json::from_value(args)
                    .map(Event::MilestoneTargetEnded)
                    .map_err(|_| unread())
            }
            "v1.MilestonesChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::MilestonesChanged)
                    .map_err(|_| unread())
            }
            "v1.ProposalAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::ProposalAnswered)
                    .map_err(|_| unread())
            }
            "v1.ProposalChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::ProposalChanged)
                    .map_err(|_| unread())
            }
            "v1.ProposalMade" => {
                ::serde_json::from_value(args)
                    .map(Event::ProposalMade)
                    .map_err(|_| unread())
            }
            "v1.ProposalPartAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::ProposalPartAnswered)
                    .map_err(|_| unread())
            }
            "v1.ProposalPartsSet" => {
                ::serde_json::from_value(args)
                    .map(Event::ProposalPartsSet)
                    .map_err(|_| unread())
            }
            "v1.ProposalWithdrawn" => {
                ::serde_json::from_value(args)
                    .map(Event::ProposalWithdrawn)
                    .map_err(|_| unread())
            }
            "v1.RepositoriesPlanned" => {
                ::serde_json::from_value(args)
                    .map(Event::RepositoriesPlanned)
                    .map_err(|_| unread())
            }
            "v1.UnitAdded" => {
                ::serde_json::from_value(args)
                    .map(Event::UnitAdded)
                    .map_err(|_| unread())
            }
            "v1.UnitMerged" => {
                ::serde_json::from_value(args)
                    .map(Event::UnitMerged)
                    .map_err(|_| unread())
            }
            "v1.UnitStarted" => {
                ::serde_json::from_value(args)
                    .map(Event::UnitStarted)
                    .map_err(|_| unread())
            }
            "v1.UnitWaitsSet" => {
                ::serde_json::from_value(args)
                    .map(Event::UnitWaitsSet)
                    .map_err(|_| unread())
            }
            "v1.WorkAttemptAmended" => {
                ::serde_json::from_value(args)
                    .map(Event::WorkAttemptAmended)
                    .map_err(|_| unread())
            }
            "v1.WorkAttemptFinished" => {
                ::serde_json::from_value(args)
                    .map(Event::WorkAttemptFinished)
                    .map_err(|_| unread())
            }
            "v1.WorkAttemptStarted" => {
                ::serde_json::from_value(args)
                    .map(Event::WorkAttemptStarted)
                    .map_err(|_| unread())
            }
            "v1.WorkRemoved" => {
                ::serde_json::from_value(args)
                    .map(Event::WorkRemoved)
                    .map_err(|_| unread())
            }
            "v1.WorkRetryRequested" => {
                ::serde_json::from_value(args)
                    .map(Event::WorkRetryRequested)
                    .map_err(|_| unread())
            }
            _ => {
                Err(::weir_instance::Refused::Unknown {
                    name: name.to_string(),
                })
            }
        }
    }
    /// LiveStore's input of the event, only once it passes its check.
    /// It builds a checker for this one event: for many events, call
    /// `input_by`.
    pub fn input(
        &self,
    ) -> ::std::result::Result<
        ::livestore_schema::EventInput,
        ::weir_instance::Refused,
    > {
        self.check()?;
        Ok(self.unchecked())
    }
    /// `input`, by the checker of the event's name that `checkers`
    /// hold.
    pub fn input_by(
        &self,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<
        ::livestore_schema::EventInput,
        ::weir_instance::Refused,
    > {
        self.check_by(checkers)?;
        Ok(self.unchecked())
    }
    /// LiveStore's input of the event, which passed its check.
    fn unchecked(&self) -> ::livestore_schema::EventInput {
        match self {
            Event::BoltApproved(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BoltBranchCreated(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BoltClosed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BoltMergeCancelRequested(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BoltMergeRequested(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BoltMergeStatusChanged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BoltMoved(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BoltOwnerRemoved(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BoltOwnerSet(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BoltPolicySet(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ElaborationAnswered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ElaborationEnded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ElaborationProposed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ElaborationRenamed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ElaborationSignalsRead(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ElaborationStarted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::IntentJoined(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::IntentLeft(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::IntentOwnerSet(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MilestoneReached(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MilestoneTargetEnded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MilestonesChanged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ProposalAnswered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ProposalChanged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ProposalMade(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ProposalPartAnswered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ProposalPartsSet(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ProposalWithdrawn(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::RepositoriesPlanned(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::UnitAdded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::UnitMerged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::UnitStarted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::UnitWaitsSet(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::WorkAttemptAmended(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::WorkAttemptFinished(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::WorkAttemptStarted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::WorkRemoved(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::WorkRetryRequested(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
        }
    }
}
impl ::std::cmp::PartialEq for Event {
    fn eq(&self, other: &Self) -> bool {
        self.name() == other.name() && self.args() == other.args()
    }
}
impl ::std::cmp::Eq for Event {}
impl ::serde::Serialize for Event {
    fn serialize<S: ::serde::Serializer>(
        &self,
        serializer: S,
    ) -> ::std::result::Result<S::Ok, S::Error> {
        use ::serde::ser::SerializeStruct;
        let mut form = serializer.serialize_struct("Event", 2)?;
        form.serialize_field("name", self.name())?;
        form.serialize_field("args", &self.args())?;
        form.end()
    }
}
impl<'de> ::serde::Deserialize<'de> for Event {
    fn deserialize<D: ::serde::Deserializer<'de>>(
        deserializer: D,
    ) -> ::std::result::Result<Self, D::Error> {
        #[derive(::serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Form {
            name: ::std::string::String,
            args: ::serde_json::Value,
        }
        let form = Form::deserialize(deserializer)?;
        Event::read(&form.name, form.args).map_err(::serde::de::Error::custom)
    }
}

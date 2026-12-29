// Written by `weir schema gen` from versions 1, 2, 3, 4 and 5 of the store's schema. Do not edit it by hand.
#![allow(dead_code, missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
pub mod v1;
pub mod v2;
pub mod v3;
pub mod v4;
pub mod v5;
/// The number of each version of the schema, in order.
pub const VERSIONS: &[u32] = &[1, 2, 3, 4, 5];
/// The name `v<N>.<Name>` of each event or body, by version and
/// then by name.
pub const NAMES: &[&str] = &[
    "v1.BoltClosed",
    "v1.BoltHeld",
    "v1.BoltMoved",
    "v1.BoltReleased",
    "v1.ElaborationAnswered",
    "v1.ElaborationProposed",
    "v1.ProposalAnswered",
    "v1.ProposalChanged",
    "v1.ProposalMade",
    "v1.UnitAdded",
    "v1.UnitDropped",
    "v1.UnitMerged",
    "v1.UnitStarted",
    "v2.BoltApproved",
    "v2.BoltPolicySet",
    "v2.UnitDropped",
    "v2.UnitMerged",
    "v2.UnitStarted",
    "v3.RepositoriesPlanned",
    "v4.BoltOwned",
    "v5.BoltBranchCreated",
    "v5.BoltMergeCancelRequested",
    "v5.BoltMergeRequested",
    "v5.BoltMergeStatusChanged",
    "v5.BoltOwnerRemoved",
    "v5.BoltOwnerSet",
    "v5.BoltUnowned",
    "v5.PartAnswered",
    "v5.ProposalAnswered",
    "v5.ProposalChanged",
    "v5.ProposalPartAnswered",
    "v5.ProposalPartsSet",
    "v5.WorkAttemptFinished",
    "v5.WorkAttemptStarted",
    "v5.WorkRemoved",
    "v5.WorkRetryRequested",
];
/// The text of each version's files.
const SCHEMA: &[::weir_instance::Version<'static>] = &[
    v1::SCHEMA,
    v2::SCHEMA,
    v3::SCHEMA,
    v4::SCHEMA,
    v5::SCHEMA,
];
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
    BoltClosed(v1::BoltClosed),
    BoltHeld(v1::BoltHeld),
    BoltMoved(v1::BoltMoved),
    BoltReleased(v1::BoltReleased),
    ElaborationAnswered(v1::ElaborationAnswered),
    ElaborationProposed(v1::ElaborationProposed),
    ProposalAnswered(v1::ProposalAnswered),
    ProposalChanged(v1::ProposalChanged),
    ProposalMade(v1::ProposalMade),
    UnitAdded(v1::UnitAdded),
    UnitDropped(v1::UnitDropped),
    UnitMerged(v1::UnitMerged),
    UnitStarted(v1::UnitStarted),
    BoltApproved(v2::BoltApproved),
    BoltPolicySet(v2::BoltPolicySet),
    V2UnitDropped(v2::UnitDropped),
    V2UnitMerged(v2::UnitMerged),
    V2UnitStarted(v2::UnitStarted),
    RepositoriesPlanned(v3::RepositoriesPlanned),
    BoltOwned(v4::BoltOwned),
    BoltBranchCreated(v5::BoltBranchCreated),
    BoltMergeCancelRequested(v5::BoltMergeCancelRequested),
    BoltMergeRequested(v5::BoltMergeRequested),
    BoltMergeStatusChanged(v5::BoltMergeStatusChanged),
    BoltOwnerRemoved(v5::BoltOwnerRemoved),
    BoltOwnerSet(v5::BoltOwnerSet),
    BoltUnowned(v5::BoltUnowned),
    PartAnswered(v5::PartAnswered),
    V5ProposalAnswered(v5::ProposalAnswered),
    V5ProposalChanged(v5::ProposalChanged),
    ProposalPartAnswered(v5::ProposalPartAnswered),
    ProposalPartsSet(v5::ProposalPartsSet),
    WorkAttemptFinished(v5::WorkAttemptFinished),
    WorkAttemptStarted(v5::WorkAttemptStarted),
    WorkRemoved(v5::WorkRemoved),
    WorkRetryRequested(v5::WorkRetryRequested),
}
impl ::std::convert::From<v1::BoltClosed> for Event {
    fn from(event: v1::BoltClosed) -> Self {
        Event::BoltClosed(event)
    }
}
impl ::std::convert::From<v1::BoltHeld> for Event {
    fn from(event: v1::BoltHeld) -> Self {
        Event::BoltHeld(event)
    }
}
impl ::std::convert::From<v1::BoltMoved> for Event {
    fn from(event: v1::BoltMoved) -> Self {
        Event::BoltMoved(event)
    }
}
impl ::std::convert::From<v1::BoltReleased> for Event {
    fn from(event: v1::BoltReleased) -> Self {
        Event::BoltReleased(event)
    }
}
impl ::std::convert::From<v1::ElaborationAnswered> for Event {
    fn from(event: v1::ElaborationAnswered) -> Self {
        Event::ElaborationAnswered(event)
    }
}
impl ::std::convert::From<v1::ElaborationProposed> for Event {
    fn from(event: v1::ElaborationProposed) -> Self {
        Event::ElaborationProposed(event)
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
impl ::std::convert::From<v1::UnitAdded> for Event {
    fn from(event: v1::UnitAdded) -> Self {
        Event::UnitAdded(event)
    }
}
impl ::std::convert::From<v1::UnitDropped> for Event {
    fn from(event: v1::UnitDropped) -> Self {
        Event::UnitDropped(event)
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
impl ::std::convert::From<v2::BoltApproved> for Event {
    fn from(event: v2::BoltApproved) -> Self {
        Event::BoltApproved(event)
    }
}
impl ::std::convert::From<v2::BoltPolicySet> for Event {
    fn from(event: v2::BoltPolicySet) -> Self {
        Event::BoltPolicySet(event)
    }
}
impl ::std::convert::From<v2::UnitDropped> for Event {
    fn from(event: v2::UnitDropped) -> Self {
        Event::V2UnitDropped(event)
    }
}
impl ::std::convert::From<v2::UnitMerged> for Event {
    fn from(event: v2::UnitMerged) -> Self {
        Event::V2UnitMerged(event)
    }
}
impl ::std::convert::From<v2::UnitStarted> for Event {
    fn from(event: v2::UnitStarted) -> Self {
        Event::V2UnitStarted(event)
    }
}
impl ::std::convert::From<v3::RepositoriesPlanned> for Event {
    fn from(event: v3::RepositoriesPlanned) -> Self {
        Event::RepositoriesPlanned(event)
    }
}
impl ::std::convert::From<v4::BoltOwned> for Event {
    fn from(event: v4::BoltOwned) -> Self {
        Event::BoltOwned(event)
    }
}
impl ::std::convert::From<v5::BoltBranchCreated> for Event {
    fn from(event: v5::BoltBranchCreated) -> Self {
        Event::BoltBranchCreated(event)
    }
}
impl ::std::convert::From<v5::BoltMergeCancelRequested> for Event {
    fn from(event: v5::BoltMergeCancelRequested) -> Self {
        Event::BoltMergeCancelRequested(event)
    }
}
impl ::std::convert::From<v5::BoltMergeRequested> for Event {
    fn from(event: v5::BoltMergeRequested) -> Self {
        Event::BoltMergeRequested(event)
    }
}
impl ::std::convert::From<v5::BoltMergeStatusChanged> for Event {
    fn from(event: v5::BoltMergeStatusChanged) -> Self {
        Event::BoltMergeStatusChanged(event)
    }
}
impl ::std::convert::From<v5::BoltOwnerRemoved> for Event {
    fn from(event: v5::BoltOwnerRemoved) -> Self {
        Event::BoltOwnerRemoved(event)
    }
}
impl ::std::convert::From<v5::BoltOwnerSet> for Event {
    fn from(event: v5::BoltOwnerSet) -> Self {
        Event::BoltOwnerSet(event)
    }
}
impl ::std::convert::From<v5::BoltUnowned> for Event {
    fn from(event: v5::BoltUnowned) -> Self {
        Event::BoltUnowned(event)
    }
}
impl ::std::convert::From<v5::PartAnswered> for Event {
    fn from(event: v5::PartAnswered) -> Self {
        Event::PartAnswered(event)
    }
}
impl ::std::convert::From<v5::ProposalAnswered> for Event {
    fn from(event: v5::ProposalAnswered) -> Self {
        Event::V5ProposalAnswered(event)
    }
}
impl ::std::convert::From<v5::ProposalChanged> for Event {
    fn from(event: v5::ProposalChanged) -> Self {
        Event::V5ProposalChanged(event)
    }
}
impl ::std::convert::From<v5::ProposalPartAnswered> for Event {
    fn from(event: v5::ProposalPartAnswered) -> Self {
        Event::ProposalPartAnswered(event)
    }
}
impl ::std::convert::From<v5::ProposalPartsSet> for Event {
    fn from(event: v5::ProposalPartsSet) -> Self {
        Event::ProposalPartsSet(event)
    }
}
impl ::std::convert::From<v5::WorkAttemptFinished> for Event {
    fn from(event: v5::WorkAttemptFinished) -> Self {
        Event::WorkAttemptFinished(event)
    }
}
impl ::std::convert::From<v5::WorkAttemptStarted> for Event {
    fn from(event: v5::WorkAttemptStarted) -> Self {
        Event::WorkAttemptStarted(event)
    }
}
impl ::std::convert::From<v5::WorkRemoved> for Event {
    fn from(event: v5::WorkRemoved) -> Self {
        Event::WorkRemoved(event)
    }
}
impl ::std::convert::From<v5::WorkRetryRequested> for Event {
    fn from(event: v5::WorkRetryRequested) -> Self {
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
            Event::BoltClosed(_) => "v1.BoltClosed",
            Event::BoltHeld(_) => "v1.BoltHeld",
            Event::BoltMoved(_) => "v1.BoltMoved",
            Event::BoltReleased(_) => "v1.BoltReleased",
            Event::ElaborationAnswered(_) => "v1.ElaborationAnswered",
            Event::ElaborationProposed(_) => "v1.ElaborationProposed",
            Event::ProposalAnswered(_) => "v1.ProposalAnswered",
            Event::ProposalChanged(_) => "v1.ProposalChanged",
            Event::ProposalMade(_) => "v1.ProposalMade",
            Event::UnitAdded(_) => "v1.UnitAdded",
            Event::UnitDropped(_) => "v1.UnitDropped",
            Event::UnitMerged(_) => "v1.UnitMerged",
            Event::UnitStarted(_) => "v1.UnitStarted",
            Event::BoltApproved(_) => "v2.BoltApproved",
            Event::BoltPolicySet(_) => "v2.BoltPolicySet",
            Event::V2UnitDropped(_) => "v2.UnitDropped",
            Event::V2UnitMerged(_) => "v2.UnitMerged",
            Event::V2UnitStarted(_) => "v2.UnitStarted",
            Event::RepositoriesPlanned(_) => "v3.RepositoriesPlanned",
            Event::BoltOwned(_) => "v4.BoltOwned",
            Event::BoltBranchCreated(_) => "v5.BoltBranchCreated",
            Event::BoltMergeCancelRequested(_) => "v5.BoltMergeCancelRequested",
            Event::BoltMergeRequested(_) => "v5.BoltMergeRequested",
            Event::BoltMergeStatusChanged(_) => "v5.BoltMergeStatusChanged",
            Event::BoltOwnerRemoved(_) => "v5.BoltOwnerRemoved",
            Event::BoltOwnerSet(_) => "v5.BoltOwnerSet",
            Event::BoltUnowned(_) => "v5.BoltUnowned",
            Event::PartAnswered(_) => "v5.PartAnswered",
            Event::V5ProposalAnswered(_) => "v5.ProposalAnswered",
            Event::V5ProposalChanged(_) => "v5.ProposalChanged",
            Event::ProposalPartAnswered(_) => "v5.ProposalPartAnswered",
            Event::ProposalPartsSet(_) => "v5.ProposalPartsSet",
            Event::WorkAttemptFinished(_) => "v5.WorkAttemptFinished",
            Event::WorkAttemptStarted(_) => "v5.WorkAttemptStarted",
            Event::WorkRemoved(_) => "v5.WorkRemoved",
            Event::WorkRetryRequested(_) => "v5.WorkRetryRequested",
        }
    }
    /// The number of the event's version.
    pub fn version(&self) -> u32 {
        match self {
            Event::BoltClosed(_) => 1,
            Event::BoltHeld(_) => 1,
            Event::BoltMoved(_) => 1,
            Event::BoltReleased(_) => 1,
            Event::ElaborationAnswered(_) => 1,
            Event::ElaborationProposed(_) => 1,
            Event::ProposalAnswered(_) => 1,
            Event::ProposalChanged(_) => 1,
            Event::ProposalMade(_) => 1,
            Event::UnitAdded(_) => 1,
            Event::UnitDropped(_) => 1,
            Event::UnitMerged(_) => 1,
            Event::UnitStarted(_) => 1,
            Event::BoltApproved(_) => 2,
            Event::BoltPolicySet(_) => 2,
            Event::V2UnitDropped(_) => 2,
            Event::V2UnitMerged(_) => 2,
            Event::V2UnitStarted(_) => 2,
            Event::RepositoriesPlanned(_) => 3,
            Event::BoltOwned(_) => 4,
            Event::BoltBranchCreated(_) => 5,
            Event::BoltMergeCancelRequested(_) => 5,
            Event::BoltMergeRequested(_) => 5,
            Event::BoltMergeStatusChanged(_) => 5,
            Event::BoltOwnerRemoved(_) => 5,
            Event::BoltOwnerSet(_) => 5,
            Event::BoltUnowned(_) => 5,
            Event::PartAnswered(_) => 5,
            Event::V5ProposalAnswered(_) => 5,
            Event::V5ProposalChanged(_) => 5,
            Event::ProposalPartAnswered(_) => 5,
            Event::ProposalPartsSet(_) => 5,
            Event::WorkAttemptFinished(_) => 5,
            Event::WorkAttemptStarted(_) => 5,
            Event::WorkRemoved(_) => 5,
            Event::WorkRetryRequested(_) => 5,
        }
    }
    /// The event's arguments, the JSON its type writes: null where
    /// its type could not write it, which its check refuses.
    pub fn args(&self) -> ::serde_json::Value {
        let written = match self {
            Event::BoltClosed(event) => ::serde_json::to_value(event),
            Event::BoltHeld(event) => ::serde_json::to_value(event),
            Event::BoltMoved(event) => ::serde_json::to_value(event),
            Event::BoltReleased(event) => ::serde_json::to_value(event),
            Event::ElaborationAnswered(event) => ::serde_json::to_value(event),
            Event::ElaborationProposed(event) => ::serde_json::to_value(event),
            Event::ProposalAnswered(event) => ::serde_json::to_value(event),
            Event::ProposalChanged(event) => ::serde_json::to_value(event),
            Event::ProposalMade(event) => ::serde_json::to_value(event),
            Event::UnitAdded(event) => ::serde_json::to_value(event),
            Event::UnitDropped(event) => ::serde_json::to_value(event),
            Event::UnitMerged(event) => ::serde_json::to_value(event),
            Event::UnitStarted(event) => ::serde_json::to_value(event),
            Event::BoltApproved(event) => ::serde_json::to_value(event),
            Event::BoltPolicySet(event) => ::serde_json::to_value(event),
            Event::V2UnitDropped(event) => ::serde_json::to_value(event),
            Event::V2UnitMerged(event) => ::serde_json::to_value(event),
            Event::V2UnitStarted(event) => ::serde_json::to_value(event),
            Event::RepositoriesPlanned(event) => ::serde_json::to_value(event),
            Event::BoltOwned(event) => ::serde_json::to_value(event),
            Event::BoltBranchCreated(event) => ::serde_json::to_value(event),
            Event::BoltMergeCancelRequested(event) => ::serde_json::to_value(event),
            Event::BoltMergeRequested(event) => ::serde_json::to_value(event),
            Event::BoltMergeStatusChanged(event) => ::serde_json::to_value(event),
            Event::BoltOwnerRemoved(event) => ::serde_json::to_value(event),
            Event::BoltOwnerSet(event) => ::serde_json::to_value(event),
            Event::BoltUnowned(event) => ::serde_json::to_value(event),
            Event::PartAnswered(event) => ::serde_json::to_value(event),
            Event::V5ProposalAnswered(event) => ::serde_json::to_value(event),
            Event::V5ProposalChanged(event) => ::serde_json::to_value(event),
            Event::ProposalPartAnswered(event) => ::serde_json::to_value(event),
            Event::ProposalPartsSet(event) => ::serde_json::to_value(event),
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
            "v1.BoltClosed" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltClosed)
                    .map_err(|_| unread())
            }
            "v1.BoltHeld" => {
                ::serde_json::from_value(args).map(Event::BoltHeld).map_err(|_| unread())
            }
            "v1.BoltMoved" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltMoved)
                    .map_err(|_| unread())
            }
            "v1.BoltReleased" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltReleased)
                    .map_err(|_| unread())
            }
            "v1.ElaborationAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::ElaborationAnswered)
                    .map_err(|_| unread())
            }
            "v1.ElaborationProposed" => {
                ::serde_json::from_value(args)
                    .map(Event::ElaborationProposed)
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
            "v1.UnitAdded" => {
                ::serde_json::from_value(args)
                    .map(Event::UnitAdded)
                    .map_err(|_| unread())
            }
            "v1.UnitDropped" => {
                ::serde_json::from_value(args)
                    .map(Event::UnitDropped)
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
            "v2.BoltApproved" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltApproved)
                    .map_err(|_| unread())
            }
            "v2.BoltPolicySet" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltPolicySet)
                    .map_err(|_| unread())
            }
            "v2.UnitDropped" => {
                ::serde_json::from_value(args)
                    .map(Event::V2UnitDropped)
                    .map_err(|_| unread())
            }
            "v2.UnitMerged" => {
                ::serde_json::from_value(args)
                    .map(Event::V2UnitMerged)
                    .map_err(|_| unread())
            }
            "v2.UnitStarted" => {
                ::serde_json::from_value(args)
                    .map(Event::V2UnitStarted)
                    .map_err(|_| unread())
            }
            "v3.RepositoriesPlanned" => {
                ::serde_json::from_value(args)
                    .map(Event::RepositoriesPlanned)
                    .map_err(|_| unread())
            }
            "v4.BoltOwned" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltOwned)
                    .map_err(|_| unread())
            }
            "v5.BoltBranchCreated" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltBranchCreated)
                    .map_err(|_| unread())
            }
            "v5.BoltMergeCancelRequested" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltMergeCancelRequested)
                    .map_err(|_| unread())
            }
            "v5.BoltMergeRequested" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltMergeRequested)
                    .map_err(|_| unread())
            }
            "v5.BoltMergeStatusChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltMergeStatusChanged)
                    .map_err(|_| unread())
            }
            "v5.BoltOwnerRemoved" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltOwnerRemoved)
                    .map_err(|_| unread())
            }
            "v5.BoltOwnerSet" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltOwnerSet)
                    .map_err(|_| unread())
            }
            "v5.BoltUnowned" => {
                ::serde_json::from_value(args)
                    .map(Event::BoltUnowned)
                    .map_err(|_| unread())
            }
            "v5.PartAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::PartAnswered)
                    .map_err(|_| unread())
            }
            "v5.ProposalAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::V5ProposalAnswered)
                    .map_err(|_| unread())
            }
            "v5.ProposalChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::V5ProposalChanged)
                    .map_err(|_| unread())
            }
            "v5.ProposalPartAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::ProposalPartAnswered)
                    .map_err(|_| unread())
            }
            "v5.ProposalPartsSet" => {
                ::serde_json::from_value(args)
                    .map(Event::ProposalPartsSet)
                    .map_err(|_| unread())
            }
            "v5.WorkAttemptFinished" => {
                ::serde_json::from_value(args)
                    .map(Event::WorkAttemptFinished)
                    .map_err(|_| unread())
            }
            "v5.WorkAttemptStarted" => {
                ::serde_json::from_value(args)
                    .map(Event::WorkAttemptStarted)
                    .map_err(|_| unread())
            }
            "v5.WorkRemoved" => {
                ::serde_json::from_value(args)
                    .map(Event::WorkRemoved)
                    .map_err(|_| unread())
            }
            "v5.WorkRetryRequested" => {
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
            Event::BoltClosed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BoltHeld(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::BoltMoved(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BoltReleased(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ElaborationAnswered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ElaborationProposed(event) => {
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
            Event::UnitAdded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::UnitDropped(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::UnitMerged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::UnitStarted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BoltApproved(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BoltPolicySet(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V2UnitDropped(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V2UnitMerged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V2UnitStarted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::RepositoriesPlanned(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BoltOwned(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BoltBranchCreated(event) => {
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
            Event::BoltOwnerRemoved(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BoltOwnerSet(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BoltUnowned(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::PartAnswered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V5ProposalAnswered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V5ProposalChanged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ProposalPartAnswered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::ProposalPartsSet(event) => {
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

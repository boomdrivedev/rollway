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
    "v5.BoltUnowned",
    "v5.PartAnswered",
    "v5.ProposalPartsSet",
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
    BoltUnowned(v5::BoltUnowned),
    PartAnswered(v5::PartAnswered),
    ProposalPartsSet(v5::ProposalPartsSet),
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
impl ::std::convert::From<v5::ProposalPartsSet> for Event {
    fn from(event: v5::ProposalPartsSet) -> Self {
        Event::ProposalPartsSet(event)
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
            Event::BoltUnowned(_) => "v5.BoltUnowned",
            Event::PartAnswered(_) => "v5.PartAnswered",
            Event::ProposalPartsSet(_) => "v5.ProposalPartsSet",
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
            Event::BoltUnowned(_) => 5,
            Event::PartAnswered(_) => 5,
            Event::ProposalPartsSet(_) => 5,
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
            Event::BoltUnowned(event) => ::serde_json::to_value(event),
            Event::PartAnswered(event) => ::serde_json::to_value(event),
            Event::ProposalPartsSet(event) => ::serde_json::to_value(event),
        };
        written.unwrap_or(::serde_json::Value::Null)
    }
    /// Holds the event's arguments to its version.
    pub fn check(&self) -> ::std::result::Result<(), ::weir_instance::Refused> {
        self::check(self.name(), &self.args())
    }
    /// Reads the event of `name` from its arguments, only once they
    /// pass its check: a name of no event is refused, and so are
    /// arguments the check refuses, as it refuses them.
    pub fn read(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        self::check(name, &args)?;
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
            "v5.ProposalPartsSet" => {
                ::serde_json::from_value(args)
                    .map(Event::ProposalPartsSet)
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
    pub fn input(
        &self,
    ) -> ::std::result::Result<
        ::livestore_schema::EventInput,
        ::weir_instance::Refused,
    > {
        self.check()?;
        Ok(
            match self {
                Event::BoltClosed(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::BoltHeld(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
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
                Event::BoltUnowned(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::PartAnswered(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::ProposalPartsSet(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
            },
        )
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

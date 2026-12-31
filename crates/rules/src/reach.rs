//! What a command does next with the resident `rollway host` that answers it, or where
//! none answers: it uses it, has an older one end, waits for the next one, starts one,
//! or goes on by itself. It reads no clock and no version: its caller says which
//! resident is the older one, by weir's own comparison
//! (an-older-client-never-ends-a-newer-resident), and when the time of a wait is over.

/// What a command can do with a drive's plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// It only reads.
    Reads,
    /// It can change something.
    Changes,
    /// A process that Rollway started by itself. The resident's own run would else have
    /// its owner end, and end with it before the next one is there.
    Own,
}

/// What starts a resident again each time it ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keeper {
    /// The computer's service (the-service-manager-starts-each-resident).
    Service,
    /// Nothing does: a command or a person started it.
    Nobody,
}

/// The resident that answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answers {
    /// Whether it is one that the command's version takes over from.
    pub is_older: bool,
}

/// What a command knows at one moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facts {
    /// The resident that answers, or none.
    pub answers: Option<Answers>,
    /// Whether a command of the same version had one of that older version end within
    /// the last hour, and a service brought it back.
    pub was_brought_back: bool,
    pub part: Part,
    /// What kept the last resident of the computer.
    pub last_kept_by: Keeper,
    /// Whether a resident of the command's version may start.
    pub may_start: bool,
    /// What kept the resident that this command had end, or none where it had none end.
    pub had_end: Option<Keeper>,
    /// Whether this command started one.
    pub has_started: bool,
    /// Whether the time of the wait for the next one is over.
    pub is_over: bool,
}

/// What the command does next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// It goes on through the resident as it is.
    Use,
    AskToGiveWay,
    /// It looks again in a moment.
    Wait,
    Start,
    /// It goes on by itself.
    Alone(Reason),
}

/// Why a command goes on by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// There is nothing to say of it, since [`Part::Own`] has no person to tell.
    Quiet,
    /// None runs, and a command that only reads starts none.
    NoneRuns,
    /// The computer's service starts the resident, and none answers.
    NoneOfTheService,
    /// The service started none in the place of the one that the command had end.
    ServiceStartedNone,
    /// The command's version is older than the newest that has run.
    TooOld,
    /// The resident that the command started does not answer.
    DidNotComeUp,
}

/// The next step of a command that knows `facts`. It asks one resident to end at most,
/// and starts one at most.
pub fn next(facts: &Facts) -> Step {
    let is_own = facts.part == Part::Own;
    if let Some(Answers { is_older }) = facts.answers {
        let asked = facts.had_end.is_some() || facts.has_started || facts.was_brought_back;
        return if is_older && !is_own && !asked {
            Step::AskToGiveWay
        } else {
            Step::Use
        };
    }
    if is_own {
        return Step::Alone(Reason::Quiet);
    }
    let waits_else = |why| match facts.is_over {
        true => Step::Alone(why),
        false => Step::Wait,
    };
    if facts.had_end == Some(Keeper::Service) {
        return waits_else(Reason::ServiceStartedNone);
    }
    if facts.has_started {
        return waits_else(Reason::DidNotComeUp);
    }
    // Also where a service's resident came and went in the place of the one that this
    // command had end.
    if facts.last_kept_by == Keeper::Service {
        return Step::Alone(Reason::NoneOfTheService);
    }
    if !facts.may_start {
        return Step::Alone(Reason::TooOld);
    }
    if facts.part == Part::Reads && facts.had_end.is_none() {
        return Step::Alone(Reason::NoneRuns);
    }
    Step::Start
}

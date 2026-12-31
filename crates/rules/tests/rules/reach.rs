//! What a command does next with the resident, or where none answers.

use proptest::prelude::*;
use rollway_rules::reach::{next, Answers, Facts, Keeper, Part, Reason, Step};

const OLDER: Option<Answers> = Some(Answers { is_older: true });
const AS_NEW: Option<Answers> = Some(Answers { is_older: false });

/// A command of `part` that finds no resident on a computer where none ran.
fn none(part: Part) -> Facts {
    Facts {
        answers: None,
        was_brought_back: false,
        part,
        last_kept_by: Keeper::Nobody,
        may_start: true,
        had_end: None,
        has_started: false,
        is_over: false,
    }
}

/// A case's name, what differs in it from [`none`], and the step of each [`Part`].
type Case = (&'static str, fn(&mut Facts), [Step; 3]);

/// Each case of a command's way, with the step of a command that only reads, of one
/// that can change something and of a process that Rollway started by itself.
#[test]
fn each_case() {
    use Reason::*;
    use Step::*;
    let by = |facts: fn(&mut Facts)| {
        [Part::Reads, Part::Changes, Part::Own].map(|part| {
            let mut of = none(part);
            facts(&mut of);
            next(&of)
        })
    };
    let own = Alone(Quiet);
    let cases: [Case; 16] = [
        ("one that is not older", |f| f.answers = AS_NEW, [Use; 3]),
        (
            "an older one",
            |f| f.answers = OLDER,
            [AskToGiveWay, AskToGiveWay, Use],
        ),
        (
            "an older one that a service brought back",
            |f| (f.answers, f.was_brought_back) = (OLDER, true),
            [Use; 3],
        ),
        (
            "an older one after one that it had end",
            |f| (f.answers, f.had_end) = (OLDER, Some(Keeper::Service)),
            [Use; 3],
        ),
        (
            "an older one after one that it started",
            |f| (f.answers, f.has_started) = (OLDER, true),
            [Use; 3],
        ),
        ("none", |_| (), [Alone(NoneRuns), Start, own]),
        (
            "none, and a newer version has run",
            |f| f.may_start = false,
            [Alone(TooOld), Alone(TooOld), own],
        ),
        (
            "none beside a service",
            |f| f.last_kept_by = Keeper::Service,
            [Alone(NoneOfTheService), Alone(NoneOfTheService), own],
        ),
        (
            "none yet of the service, whose last it had end",
            |f| (f.had_end, f.last_kept_by) = (Some(Keeper::Service), Keeper::Service),
            [Wait, Wait, own],
        ),
        (
            "none of the service in time",
            |f| (f.had_end, f.is_over) = (Some(Keeper::Service), true),
            [Alone(ServiceStartedNone), Alone(ServiceStartedNone), own],
        ),
        (
            "none, as it had the last one end, which no service kept",
            |f| f.had_end = Some(Keeper::Nobody),
            [Start, Start, own],
        ),
        (
            "none, as it had one end, and a service's came and went since",
            |f| (f.had_end, f.last_kept_by) = (Some(Keeper::Nobody), Keeper::Service),
            [Alone(NoneOfTheService), Alone(NoneOfTheService), own],
        ),
        (
            "none, as it had one end, and a newer version came and went since",
            |f| (f.had_end, f.may_start) = (Some(Keeper::Nobody), false),
            [Alone(TooOld), Alone(TooOld), own],
        ),
        (
            "none yet of its own",
            |f| (f.had_end, f.has_started) = (Some(Keeper::Nobody), true),
            [Wait, Wait, own],
        ),
        (
            "none of its own in time",
            |f| (f.has_started, f.is_over) = (true, true),
            [Alone(DidNotComeUp), Alone(DidNotComeUp), own],
        ),
        (
            "one that it started",
            |f| (f.answers, f.has_started) = (AS_NEW, true),
            [Use; 3],
        ),
    ];
    for (name, facts, steps) in cases {
        assert_eq!(by(facts), steps, "{name}");
    }
}

fn facts() -> impl Strategy<Value = Facts> {
    let keeper = || prop_oneof![Just(Keeper::Service), Just(Keeper::Nobody)];
    let part = prop_oneof![Just(Part::Reads), Just(Part::Changes), Just(Part::Own)];
    let answers = proptest::option::of(any::<bool>().prop_map(|is_older| Answers { is_older }));
    let had_end = proptest::option::of(keeper());
    let rest = (any::<bool>(), any::<bool>(), any::<bool>(), any::<bool>());
    (answers, part, keeper(), had_end, rest).prop_map(
        |(answers, part, last_kept_by, had_end, rest)| {
            let (was_brought_back, may_start, has_started, is_over) = rest;
            Facts {
                answers,
                was_brought_back,
                part,
                last_kept_by,
                may_start,
                had_end,
                has_started,
                is_over,
            }
        },
    )
}

proptest! {
    /// Whatever a command knows, a process of Rollway's own asks, starts and waits for
    /// nothing, no command starts one where it had a service's end, one that only reads
    /// starts one only after it had one end, and none asks or starts a second time. Each
    /// but a process of Rollway's own has something to say where it goes on by itself.
    #[test]
    fn over_all_facts(facts in facts()) {
        let step = next(&facts);
        if facts.part == Part::Own {
            prop_assert!(matches!(step, Step::Use | Step::Alone(_)));
        } else {
            prop_assert_ne!(step, Step::Alone(Reason::Quiet));
        }
        if step == Step::Start {
            prop_assert_ne!(facts.had_end, Some(Keeper::Service));
            prop_assert!(facts.part != Part::Reads || facts.had_end.is_some());
            prop_assert!(!facts.has_started && facts.may_start && facts.answers.is_none());
        }
        if step == Step::AskToGiveWay {
            prop_assert!(facts.had_end.is_none() && !facts.was_brought_back);
        }
        if facts.is_over {
            prop_assert_ne!(step, Step::Wait);
        }
    }
}

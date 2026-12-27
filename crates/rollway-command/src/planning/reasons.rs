//! Why a planning run's plan is as it is, `planned.json`, and its words:
//! where each new piece goes, what becomes of each open bolt that the new
//! work touches, each rule that needs no work, what a member decides, and
//! what a rule lacks. The run says them, and so does the sheet that an ask
//! prints
//! (a-planning-run-gives-each-due-claim-work-or-says-why-it-needs-none).

use serde::{Deserialize, Serialize};

use super::change::{Becomes, PlanFile};
use super::find::Held;
use super::walk::record_name;

/// What `planned.json` holds.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Planned {
    /// The session's file, or none where no new work was due.
    pub new: Option<PlanFile>,
    /// Each piece that stays on another version of a due rule.
    pub held: Vec<Held>,
}

impl Planned {
    /// The reasons in words, a heading and then a line for each, or nothing
    /// where the run has none.
    pub fn words(&self) -> String {
        let (mut why, mut decide, mut unsaid) = (Vec::new(), Vec::new(), Vec::new());
        if let Some(PlanFile { work, plan }) = &self.new {
            for place in &plan.places {
                let into = place.bolt.as_ref().map_or_else(
                    || "in no bolt".to_owned(),
                    |bolt| format!("in the bolt {bolt}"),
                );
                why.push(format!("{} goes {into}: {}", place.piece, place.why.trim()));
            }
            for bolt in &plan.new_bolts {
                why.push(format!(
                    "the bolt {} is new: {}",
                    bolt.bolt,
                    bolt.why.trim()
                ));
            }
            for bolt in &plan.bolts {
                let (into, does) = match bolt.answer {
                    Becomes::Keep => (&mut why, "stays as it is"),
                    Becomes::Amend => (&mut why, "takes this work"),
                    Becomes::Split => (&mut decide, "could be split"),
                    Becomes::Cancel => (&mut decide, "could be cancelled"),
                };
                into.push(format!(
                    "the bolt {} {does}: {}",
                    bolt.bolt,
                    bolt.why.trim()
                ));
            }
            for beside in &plan.beside {
                why.push(format!(
                    "{} touch the same files: {}",
                    beside.bolts.join(" and "),
                    beside.why.trim()
                ));
            }
            for made in &work.made {
                why.push(format!(
                    "{} is made by {}: {}",
                    record_name(&made.rule),
                    made.by,
                    made.why.trim()
                ));
            }
            for none in &work.none {
                why.push(format!(
                    "{} needs no work: {}",
                    record_name(&none.rule),
                    none.why.trim()
                ));
            }
            for one in &work.missing {
                unsaid.push(format!(
                    "{}: {}",
                    record_name(&one.rule),
                    one.missing.trim()
                ));
            }
        }
        for held in &self.held {
            why.push(format!("{}: {}", record_name(&held.rule), held.why));
        }
        let mut words = String::new();
        for (heading, lines) in [
            ("Why the plan is so", why),
            ("For you to decide", decide),
            ("Not said in Boom yet", unsaid),
        ] {
            if lines.is_empty() {
                continue;
            }
            words.push_str(&format!("{heading}:\n"));
            for line in lines {
                words.push_str(&format!("  {line}\n"));
            }
        }
        words
    }
}

//! A task ends.
//!
//! Pattern: Command (in-memory) – the task applies the ending to itself; the outcome refuses a missing fact; who and when
//! come from the stamped command.

use fs_kernel_interfaces::object::Stamped;
use fs_kernel_types::BasicValue as _;
use serde_json::{Value, json};

use super::entry::TaskOutcome;
use super::facts::OutcomeFacts;
use super::facts::OutcomeProblem;
use crate::model::Task;

/// The vendor member that holds how a task ended (name, reason, where, who, when).
pub const OUTCOME_KEY: &str = "freesynergy.net:outcome";

/// What ending a task wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ended {
    /// The outcome name.
    pub outcome: String,
    /// The RFC 8984 word now in `progress`.
    pub word: String,
}

impl Task {
    /// End the task with `outcome`, told `facts`, by the sender of `by`.
    ///
    /// # Errors
    /// [`OutcomeProblem::Missing`] when `facts` lacks something the outcome needs; the task stays unchanged.
    pub fn end(
        &mut self,
        outcome: &TaskOutcome,
        facts: &OutcomeFacts,
        by: &Stamped,
    ) -> Result<Ended, OutcomeProblem> {
        outcome.check(facts)?;
        let now = by.at().to_rfc3339().unwrap_or_else(crate::now_utc);
        self.set_progress(outcome.progress(), &now);
        let name = outcome.name();
        self.set_vendor(
            OUTCOME_KEY,
            json!({
                "name": name.as_str(),
                "reason": facts.get("reason"),
                "where": facts.get("where"),
                "who": by.who().person().id.canonical(),
                "at": now,
            }),
        );
        Ok(Ended {
            outcome: name.as_str().to_owned(),
            word: outcome.word().to_owned(),
        })
    }

    /// The stored outcome name, if the task ended through [`Task::end`].
    #[must_use]
    pub fn outcome_name(&self) -> Option<String> {
        self.vendor(OUTCOME_KEY)?
            .get("name")
            .and_then(Value::as_str)
            .map(str::to_owned)
    }
}

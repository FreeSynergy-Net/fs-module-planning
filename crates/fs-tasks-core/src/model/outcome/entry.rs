//! One outcome.
//!
//! Pattern: Value Object (data entry) – loaded from the registry data, never built by hand; the task asks it, it answers.

use serde::Deserialize;

use super::facts::{OutcomeFacts, OutcomeProblem};
use super::name::TaskOutcomeName;
use crate::model::Progress;

/// How a task can end: its flags, the facts it needs, and the words other standards use for it.
#[derive(Clone, Debug, Deserialize)]
pub struct TaskOutcome {
    name: String,
    word: String,
    ends: bool,
    completes: bool,
    frees_dependents: bool,
    #[serde(default)]
    needs: Vec<String>,
    #[serde(default)]
    ical_status: Option<String>,
}

impl TaskOutcome {
    /// The name.
    #[must_use]
    pub fn name(&self) -> TaskOutcomeName {
        TaskOutcomeName::parse(&self.name)
            .unwrap_or_else(|| unreachable!("the registry checks the name when it loads"))
    }

    /// The RFC 8984 progress word written for it.
    #[must_use]
    pub fn progress(&self) -> Option<Progress> {
        Progress::parse(&self.word)
    }

    /// The progress word as text (for comparing with a stored word).
    #[must_use]
    pub fn word(&self) -> &str {
        &self.word
    }

    /// Does a task with this outcome count as finished?
    #[must_use]
    pub fn ends(&self) -> bool {
        self.ends
    }

    /// Does it count as completed work (the first of the two percents)?
    #[must_use]
    pub fn completes(&self) -> bool {
        self.completes
    }

    /// Is a task that waits for this one free to start?
    #[must_use]
    pub fn frees_dependents(&self) -> bool {
        self.frees_dependents
    }

    /// The iCalendar VTODO STATUS written for it, if one is set.
    #[must_use]
    pub fn ical_status(&self) -> Option<&str> {
        self.ical_status.as_deref()
    }

    /// Check `facts` against what this outcome needs.
    ///
    /// # Errors
    /// [`OutcomeProblem::Missing`] for the first needed fact that is absent or blank.
    pub fn check(&self, facts: &OutcomeFacts) -> Result<(), OutcomeProblem> {
        match self.needs.iter().find(|need| facts.get(need).is_none()) {
            Some(fact) => Err(OutcomeProblem::Missing {
                outcome: self.name.clone(),
                fact: fact.clone(),
            }),
            None => Ok(()),
        }
    }

    /// Is the entry usable (checked name, a known progress word)? The registry refuses a damaged entry when it loads.
    pub(super) fn is_sound(&self) -> bool {
        TaskOutcomeName::parse(&self.name).is_some() && self.progress().is_some()
    }
}

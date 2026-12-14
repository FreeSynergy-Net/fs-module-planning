//! What a person says about an ending.
//!
//! Pattern: Value Object – the reason and the station; WHO and WHEN are never here, the stamped command holds them
//! (a name in a payload is forgeable).

/// The facts a person gives when a task ends.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OutcomeFacts {
    /// Why (for `failed`: an RFC 7807 problem text).
    pub reason: Option<String>,
    /// Where it ended: the station (step, place) the task stopped at.
    pub place: Option<String>,
}

impl OutcomeFacts {
    /// The fact called `name` (`reason`, `where`), if given and not blank.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&str> {
        let text = match name {
            "reason" => self.reason.as_deref(),
            "where" => self.place.as_deref(),
            _ => None,
        };
        text.map(str::trim).filter(|t| !t.is_empty())
    }
}

/// Why an outcome was refused.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum OutcomeProblem {
    /// A fact the outcome needs is missing (`reason`, `where`).
    #[error("outcome {outcome} needs the fact {fact}")]
    Missing {
        /// The outcome.
        outcome: String,
        /// The missing fact.
        fact: String,
    },
    /// No such outcome in the registry.
    #[error("unknown outcome {0}")]
    Unknown(String),
}

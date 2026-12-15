//! What a person says about an ending.
//!
//! Pattern: Value Object – the reason and the station; WHO and WHEN are never here, the stamped command holds them
//! (a name in a payload is forgeable).

use super::words::{Reason, Station};

/// The facts a person gives when a task ends.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OutcomeFacts {
    /// Why (for `failed`: an RFC 7807 problem text).
    pub reason: Option<Reason>,
    /// Where it ended: the station (step, place) the task stopped at.
    pub place: Option<Station>,
}

impl OutcomeFacts {
    /// The fact called `name` (`reason`, `where`), if given.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&str> {
        match name {
            "reason" => self.reason.as_ref().map(Reason::as_str),
            "where" => self.place.as_ref().map(Station::as_str),
            _ => None,
        }
    }
}

/// Why an outcome was refused.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum OutcomeProblem {
    /// A fact the outcome needs is missing (`reason`, `where`).
    #[error("outcome {outcome} needs the fact {fact}")]
    Missing {
        /// The outcome.
        outcome: String,
        /// The missing fact.
        fact: String,
    },
    /// A fact is longer than the data allows.
    #[error("the fact {fact} is longer than {max_chars} characters")]
    TooLong {
        /// The fact (`reason`, `where`).
        fact: String,
        /// The bound of the data.
        max_chars: usize,
    },
    /// No such outcome in the registry.
    #[error("unknown outcome {0}")]
    Unknown(String),
}

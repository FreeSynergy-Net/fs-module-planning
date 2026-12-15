//! How long the facts of an ending may be.
//!
//! Pattern: Value Object read from data - the bound is a number in `data/outcomes.toml` (section `[facts]`), never in code
//! (CLAUDE.md 7a.10); a settings profile may replace it later.

use serde::Deserialize;

use super::facts::{OutcomeFacts, OutcomeProblem};
use super::words::{Reason, Station};

/// The bounds of the facts a person gives.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub struct FactLimits {
    /// The most characters of a reason or a station.
    pub max_chars: usize,
}

impl FactLimits {
    /// The facts for the texts a person typed: blank is no fact, a too long one is refused (and names which).
    ///
    /// # Errors
    /// [`OutcomeProblem::TooLong`] for a reason or a station beyond the bound.
    pub fn facts(&self, reason: &str, place: &str) -> Result<OutcomeFacts, OutcomeProblem> {
        let too_long = |fact: &str| OutcomeProblem::TooLong {
            fact: fact.to_owned(),
            max_chars: self.max_chars,
        };
        Ok(OutcomeFacts {
            reason: Reason::parse_within(reason, self.max_chars).map_err(|_| too_long("reason"))?,
            place: Station::parse_within(place, self.max_chars).map_err(|_| too_long("where"))?,
        })
    }
}

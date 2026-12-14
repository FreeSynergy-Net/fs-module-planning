//! The two percents.
//!
//! Pattern: Value Object – computed from the outcomes, never stored. (Not `Tally`: that is the vote counting of fs-lib-tally.)

use super::registry::TaskOutcomes;
use crate::model::Task;

/// How far a set of steps is: completed work and ended work, both over ALL steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Completion {
    all: usize,
    completed: usize,
    ended: usize,
}

impl Completion {
    /// Count `tasks` against `outcomes`.
    #[must_use]
    pub fn of(tasks: &[Task], outcomes: &TaskOutcomes) -> Self {
        let mut count = Self {
            all: tasks.len(),
            completed: 0,
            ended: 0,
        };
        for outcome in tasks.iter().filter_map(|t| outcomes.of(t)) {
            count.ended += 1;
            count.completed += usize::from(outcome.completes());
        }
        count
    }

    /// Percent completed (rounded down); 0 for no steps.
    #[must_use]
    pub fn complete_percent(&self) -> u8 {
        Self::percent(self.completed, self.all)
    }

    /// Percent ended (done, failed, cancelled, skipped alike), rounded down; 0 for no steps.
    #[must_use]
    pub fn ended_percent(&self) -> u8 {
        Self::percent(self.ended, self.all)
    }

    fn percent(part: usize, all: usize) -> u8 {
        if all == 0 {
            return 0;
        }
        u8::try_from(part * 100 / all).unwrap_or(100)
    }
}

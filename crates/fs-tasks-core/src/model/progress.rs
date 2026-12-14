//! How far a task is, as a person sets it.
//!
//! Pattern: Value Object – one of the five words of RFC 8984 section 5.2.5, parsed once at the edge; the task applies it to itself
//! ([`Task::set_progress`](super::task::Task::set_progress)). Deviation: none.

use super::task::Task;

/// A progress word of RFC 8984.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress(&'static str);

impl Progress {
    /// The five words, in the order of the RFC: the ONE list (validation, type description, state of a card and lanes use it).
    pub const WORDS: [&'static str; 5] = [
        "needs-action",
        "in-process",
        "completed",
        "failed",
        "cancelled",
    ];

    /// Done.
    pub const COMPLETED: Self = Self("completed");
    /// Not done (any more).
    pub const NEEDS_ACTION: Self = Self("needs-action");

    /// The progress `word` says; `None` for any other text.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        Self::WORDS.into_iter().find(|w| *w == word).map(Self)
    }

    /// The word as stored.
    #[must_use]
    pub fn word(self) -> &'static str {
        self.0
    }
}

impl Task {
    /// Take `progress` (`None` = none of its own, it follows the participants, section 5.2.5). A change stamps `progressUpdated`
    /// with `now` (a `UTCDateTime`); the same word again changes nothing.
    pub fn set_progress(&mut self, progress: Option<Progress>, now: &str) {
        let word = progress.map(Progress::word);
        if self.progress.as_deref() == word {
            return;
        }
        // A new word means the old ending no longer holds (`Task::end` writes its member again after this call).
        self.extra.remove(super::OUTCOME_KEY);
        self.progress = word.map(str::to_owned);
        self.progress_updated = word.map(|_| now.to_owned());
    }
}

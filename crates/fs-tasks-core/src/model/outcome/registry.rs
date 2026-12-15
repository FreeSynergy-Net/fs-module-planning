//! The registry of outcomes.
//!
//! Pattern: Registry – outcomes by name, loaded from data; the standard set ships as `data/outcomes.toml`.

use serde::Deserialize;

use super::entry::TaskOutcome;
use super::limits::FactLimits;
use crate::model::Task;

const STANDARD: &str = include_str!("../../../data/outcomes.toml");

#[derive(Deserialize)]
struct File {
    #[serde(default)]
    outcome: Vec<TaskOutcome>,
    facts: FactLimits,
}

/// All outcomes a task can end with, in the order of the data.
#[derive(Clone, Debug)]
pub struct TaskOutcomes {
    entries: Vec<TaskOutcome>,
    facts: FactLimits,
}

impl TaskOutcomes {
    /// The outcomes `toml` lists.
    ///
    /// # Errors
    /// The text is not the outcome data, an entry is damaged (name, progress word), a name is twice in it, or the fact bound is zero.
    pub fn from_toml(toml: &str) -> Result<Self, String> {
        let file: File = toml::from_str(toml).map_err(|e| e.to_string())?;
        if file.facts.max_chars == 0 {
            return Err("[facts] max_chars must be at least 1".to_owned());
        }
        let mut seen = std::collections::BTreeSet::new();
        for entry in &file.outcome {
            if !entry.is_sound() {
                return Err(format!("damaged outcome entry {}", entry.word()));
            }
            if !seen.insert(entry.name()) {
                return Err(format!("outcome {} twice", entry.name().as_str()));
            }
        }
        Ok(Self {
            entries: file.outcome,
            facts: file.facts,
        })
    }

    /// The standard four: done, failed, cancelled, skipped.
    #[must_use]
    pub fn standard() -> Self {
        Self::from_toml(STANDARD)
            .unwrap_or_else(|e| unreachable!("shipped outcome data is sound: {e}"))
    }

    /// The outcome called `name`.
    #[must_use]
    pub fn by_name(&self, name: &str) -> Option<&TaskOutcome> {
        self.entries.iter().find(|o| o.name().as_str() == name)
    }

    /// The first outcome that writes the progress `word` (how a task without a stored outcome name is read).
    #[must_use]
    pub fn by_word(&self, word: &str) -> Option<&TaskOutcome> {
        self.entries.iter().find(|o| o.word() == word)
    }

    /// How `task` ended: its stored outcome, but only while the progress word still says what that outcome wrote (a task
    /// reopened or changed by an import no longer counts as ended with its old outcome); else the first outcome of the
    /// progress word. `None` while it has not ended.
    #[must_use]
    pub fn of(&self, task: &Task) -> Option<&TaskOutcome> {
        let word = task.effective_progress();
        let stored = task
            .outcome_name()
            .and_then(|n| self.by_name(&n))
            .filter(|o| o.word() == word);
        stored.or_else(|| self.by_word(word)).filter(|o| o.ends())
    }

    /// The bounds of the facts a person gives (the section `[facts]` of the data).
    #[must_use]
    pub fn fact_limits(&self) -> FactLimits {
        self.facts
    }

    /// Every entry.
    pub fn iter(&self) -> impl Iterator<Item = &TaskOutcome> {
        self.entries.iter()
    }
}

impl Default for TaskOutcomes {
    fn default() -> Self {
        Self::standard()
    }
}

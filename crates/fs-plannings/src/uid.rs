//! The identity of a task as the natives see it: one checked word, parsed once at the module's edge.
//!
//! Pattern: Value object (a checked newtype). The module's edge makes it from the id of the task object; every function of the crate takes this type and
//! never a bare string, so an empty, over-long or unprintable id cannot travel through a plan.

use std::fmt;

/// The most bytes of a task id.
pub const TASK_UID_MAX: usize = 256;

/// The id of a task: not empty, at most [`TASK_UID_MAX`] bytes, no control character.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TaskUid(String);

/// Why a text is no task id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UidProblem {
    /// The text is empty.
    Empty,
    /// The text is longer than [`TASK_UID_MAX`] bytes.
    TooLong,
    /// The text holds a control character.
    Control,
}

impl TaskUid {
    /// Checks `text` and makes the id.
    ///
    /// # Errors
    /// [`UidProblem`].
    pub fn parse(text: &str) -> Result<Self, UidProblem> {
        if text.is_empty() {
            Err(UidProblem::Empty)
        } else if text.len() > TASK_UID_MAX {
            Err(UidProblem::TooLong)
        } else if text.chars().any(char::is_control) {
            Err(UidProblem::Control)
        } else {
            Ok(Self(text.to_owned()))
        }
    }

    /// The id as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TaskUid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

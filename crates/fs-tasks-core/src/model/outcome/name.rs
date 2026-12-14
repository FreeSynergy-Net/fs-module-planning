//! The name of an outcome.
//!
//! Pattern: Value Object – a checked lower-case word (`done`, `skipped`), parsed once at the edge; the key of the registry.

/// The longest outcome name.
const MAX: usize = 32;

/// The name of one outcome (`a-z`, `0-9`, `-`; starts with a letter).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TaskOutcomeName(String);

impl TaskOutcomeName {
    /// The name `text` says; `None` when it is not a lower-case word of at most 32 characters.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let mut chars = text.chars();
        let first = chars.next()?;
        let ok = first.is_ascii_lowercase()
            && text.len() <= MAX
            && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        ok.then(|| Self(text.to_owned()))
    }

    /// The name as stored.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

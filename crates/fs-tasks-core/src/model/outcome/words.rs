//! The two things a person says about an ending, as values: why, and where.
//!
//! Pattern: Value Object (parse, don't validate) - a blank text is no reason and no station, so the value cannot be blank
//! once it exists; the caller turns the text at the edge, once.

/// A reason or station longer than the bound of the data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooLong {
    /// The most characters the data allows.
    pub max_chars: usize,
}

macro_rules! said {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct $name(String);

        impl $name {
            /// The value of `text` (trimmed); `None` when there is nothing in it.
            #[must_use]
            pub fn parse(text: &str) -> Option<Self> {
                let text = text.trim();
                (!text.is_empty()).then(|| Self(text.to_owned()))
            }

            /// The value of `text` (trimmed) when it is at most `max_chars` characters; `Ok(None)` when there is nothing in it.
            ///
            /// # Errors
            /// [`TooLong`] when the trimmed text is longer than `max_chars`.
            pub fn parse_within(text: &str, max_chars: usize) -> Result<Option<Self>, TooLong> {
                let value = Self::parse(text);
                match value {
                    Some(v) if v.0.chars().count() > max_chars => Err(TooLong { max_chars }),
                    other => Ok(other),
                }
            }

            /// The words.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
    };
}

said!(
    /// Why a task ended so (for `failed`: an RFC 7807 problem text). Never blank.
    Reason
);
said!(
    /// Where it ended: the station (step, place) the task stopped at. Never blank.
    Station
);

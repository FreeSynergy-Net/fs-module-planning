//! The two things a person says about an ending, as values: why, and where.
//!
//! Pattern: Value Object (parse, don't validate) - a blank text is no reason and no station, so the value cannot be blank
//! once it exists; the caller turns the text at the edge, once.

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

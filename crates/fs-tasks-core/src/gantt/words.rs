//! Pattern: Adapter (the closed enums of the plan to the words of the contract) - the spelling is derived from the name of
//! the variant, so no word of the vocabulary is written twice; whether the contract lists it is checked where the value is made.

use crate::plan::{Doubt, EdgeKind};

/// The words of the plan, spelled as the contract spells them.
pub(super) struct Words;

impl Words {
    /// The doubt as a word: `NoDuration` is `no-duration`.
    pub(super) fn doubt(doubt: Doubt) -> String {
        let mut word = String::new();
        for (n, c) in format!("{doubt:?}").chars().enumerate() {
            if c.is_ascii_uppercase() && n > 0 {
                word.push('-');
            }
            word.push(c.to_ascii_lowercase());
        }
        word
    }

    /// The tie as its RFC 9253 word: `FinishToStart` is `FINISHTOSTART`.
    pub(super) fn relation(kind: EdgeKind) -> String {
        format!("{kind:?}").to_ascii_uppercase()
    }
}

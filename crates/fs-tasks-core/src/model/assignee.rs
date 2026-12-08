//! Someone who can be in charge of a task.
//!
//! Pattern: Value Object – a reference to a person (an IRI, [`check_assignee`]), parsed once at the edge; never a free text and
//! never a name (the name is the answer of whoever owns the person). Deviation: none.

use super::actor::check_assignee;

/// The reference to one person in charge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Assignee(String);

impl Assignee {
    /// The person `iri` refers to.
    ///
    /// # Errors
    /// Why `iri` is no reference.
    pub fn parse(iri: &str) -> Result<Self, String> {
        let iri = iri.trim();
        check_assignee(iri)?;
        Ok(Self(iri.to_owned()))
    }

    /// The reference as stored.
    #[must_use]
    pub fn iri(&self) -> &str {
        &self.0
    }
}

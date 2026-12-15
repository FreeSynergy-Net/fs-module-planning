//! Task outcomes as data: how a task ended, why, and where.
//!
//! Pattern: Registry of Value Objects – one data entry per outcome, read by ONE piece of code; a new outcome is a new
//! entry, never a new `match` arm (CUT-tasks-views-sync T2). Deviation: none.

mod completion;
mod end;
mod entry;
mod facts;
mod limits;
mod name;
mod registry;
mod words;

pub use completion::Completion;
pub use end::{Ended, OUTCOME_KEY};
pub use entry::TaskOutcome;
pub use facts::{OutcomeFacts, OutcomeProblem};
pub use limits::FactLimits;
pub use name::TaskOutcomeName;
pub use registry::TaskOutcomes;
pub use words::{Reason, Station, TooLong};

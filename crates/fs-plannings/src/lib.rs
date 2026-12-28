//! `fs-plannings`: the natives of the plannings module. Pure functions over values handed in: no store, no clock, no dependency.
//!
//! * [`Instant`] and [`Span`]: a moment and a signed length of time in whole milliseconds; every sum is checked, so no date can overflow.
//! * [`Edge`], [`EdgeKind`], [`Relation`], [`Dependency`], [`edges_of`]: the dependency graph in the direction of RFC 9253 (predecessor to successor).
//! * [`cycles`], [`path_closing_cycle`]: the cycles of a graph and the way a new edge would close one.
//! * [`schedule`]: earliest and latest times and the slack; [`critical_path`]: what has no room to move.
//! * [`plan_of`] and [`chart_of`]: the plan of a set of tasks with what could not be placed, and the rows, marks and links the `gantt` block shows.
//! * [`readiness_of`]: which task may start and what the others wait for.
//!
//! The values come from the objects of the task module; turning an object field into an `Instant` or a `Span` is the module's edge, not this crate's.
//!
//! Pattern: Facade (declarations and re-exports only). Deviation: none.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod chart;
mod critical;
mod cycles;
mod edge;
mod plan;
mod readiness;
mod schedule;
mod time;
mod topology;
mod uid;

pub use chart::{Chart, Label, Link, Mark, Row, chart_of};
pub use critical::{CriticalPath, critical_path};
pub use cycles::{cycles, path_closing_cycle};
pub use edge::{Dependency, Edge, EdgeKind, Relation, Stage, edges_of};
pub use plan::{Doubt, Entry, Plan, plan_of};
pub use readiness::{DuplicateUid, End, Readiness, Standing, Start, readiness_of};
pub use schedule::{Item, Planned, ScheduleError, schedule};
pub use time::{Instant, Span};
pub use uid::{TASK_UID_MAX, TaskUid, UidProblem};

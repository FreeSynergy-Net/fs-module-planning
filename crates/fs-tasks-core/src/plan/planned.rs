//! The plan of a set of tasks: what a Gantt view draws, from the tasks themselves.
//!
//! Pattern: Adapter (a [`Task`] to the [`Item`] of the scheduler) + Facade (`plan_of`: edges, schedule, critical path in
//! one call). Pure; nothing is stored. Nothing is guessed and nothing is dropped silently: a task with no or an unreadable `estimatedDuration` has length zero and a
//! doubt, a start that cannot be placed is a doubt, and a task with no start that no placed task leads to is unplaced.

use std::collections::BTreeSet;

use chrono::Duration;

use super::critical::{CriticalPath, critical_path};
use super::graph::edges_of;
use super::schedule::{Item, Planned, ScheduleError, schedule};
use crate::model::{Task, parse_gap};
use crate::time::{Zone, parse_local};

/// The planned times of a set of tasks, with what could not be placed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TaskPlan {
    /// Start, end and slack of every placed task, in the order of the plan.
    pub planned: Vec<Planned>,
    /// The tasks with no slack and the ties that hold them.
    pub critical: CriticalPath,
    /// The tasks (`uid`s, sorted) with no start and no placed predecessor: shown as such, never guessed.
    pub unplaced: Vec<String>,
    /// What was zeroed or dropped on the way, per task (`uid`), so nothing is silent: a view draws "length unknown" or names
    /// the broken data. In the order of `tasks`; a task with nothing to doubt is not listed.
    pub doubts: Vec<(String, Doubt)>,
}

/// What is wrong or missing in the data of one task, so a view can say it instead of drawing a guess.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Doubt {
    /// The task has no `estimatedDuration`: its length is unknown (it is planned with length zero).
    NoDuration,
    /// Its `estimatedDuration` cannot be read (planned with length zero).
    UnreadableDuration,
    /// Its `timeZone` is not a known zone (its start is not placed).
    UnreadableZone,
    /// Its `start` is not a local date-time (not placed).
    UnreadableStart,
    /// Its start floats (no `timeZone`) and no viewer zone was given (not placed).
    FloatingStart,
}

impl Doubt {
    /// The word of the doubt, as a view names it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::NoDuration => "no-duration",
            Self::UnreadableDuration => "unreadable-duration",
            Self::UnreadableZone => "unreadable-zone",
            Self::UnreadableStart => "unreadable-start",
            Self::FloatingStart => "floating-start",
        }
    }
}

/// The zone a start counts in: the task's own, or the viewer's for a floating time.
fn zone_of(task: &Task, viewer: Option<&Zone>) -> Result<Zone, Doubt> {
    match task.time_zone.as_deref() {
        Some(name) => Zone::parse(name).map_err(|_| Doubt::UnreadableZone),
        None => viewer.cloned().ok_or(Doubt::FloatingStart),
    }
}

/// The scheduler's view of one task: its `estimatedDuration` (zero when it has none or an unreadable one) and its own
/// `start`, placed in its `timeZone`, or in `viewer` when the time floats. What had to be given up is in the doubts.
#[must_use]
pub fn item_of(task: &Task, viewer: Option<&Zone>) -> (Item, Vec<Doubt>) {
    let mut doubts = Vec::new();
    let duration = match task.estimated_duration.as_deref() {
        None => {
            doubts.push(Doubt::NoDuration);
            Duration::zero()
        }
        Some(text) => parse_gap(text).unwrap_or_else(|_| {
            doubts.push(Doubt::UnreadableDuration);
            Duration::zero()
        }),
    };
    let fixed_start = task.start.as_deref().and_then(|text| {
        let placed = parse_local(text)
            .map_err(|_| Doubt::UnreadableStart)
            .and_then(|local| zone_of(task, viewer).map(|zone| zone.to_utc(local)));
        placed.map_err(|d| doubts.push(d)).ok()
    });
    let item = Item {
        uid: task.uid.clone(),
        duration,
        fixed_start,
    };
    (item, doubts)
}

/// Plan `tasks`: their dependency ties, the schedule and the critical path.
///
/// # Errors
/// The [`ScheduleError`] of the scheduler (a dependency cycle, or dates out of range).
pub fn plan_of(tasks: &[Task], viewer: Option<&Zone>) -> Result<TaskPlan, ScheduleError> {
    let mut items = Vec::with_capacity(tasks.len());
    let mut doubts = Vec::new();
    for task in tasks {
        let (item, found) = item_of(task, viewer);
        items.push(item);
        doubts.extend(found.into_iter().map(|d| (task.uid.clone(), d)));
    }
    let edges = edges_of(tasks);
    let planned = schedule(&items, &edges)?;
    let critical = critical_path(&planned, &edges);
    let placed: BTreeSet<&str> = planned.iter().map(|p| p.uid.as_str()).collect();
    let mut unplaced: Vec<String> = tasks
        .iter()
        .filter(|t| !placed.contains(t.uid.as_str()))
        .map(|t| t.uid.clone())
        .collect();
    unplaced.sort();
    Ok(TaskPlan {
        planned,
        critical,
        unplaced,
        doubts,
    })
}

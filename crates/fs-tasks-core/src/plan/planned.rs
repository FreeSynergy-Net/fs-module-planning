//! The plan of a set of tasks: what a Gantt view draws, from the tasks themselves.
//!
//! Pattern: Adapter (a [`Task`] to the [`Item`] of the scheduler) + Facade (`plan_of`: edges, schedule, critical path in
//! one call). Pure; nothing is stored. Nothing is guessed: a task with no `estimatedDuration` has length zero, and a task
//! with no start that no placed task leads to is listed as unplaced.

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
}

/// The scheduler's view of one task: its `estimatedDuration` (zero when it has none or an unreadable one) and its own
/// `start`, placed in its `timeZone`, or in `viewer` when the time floats.
#[must_use]
pub fn item_of(task: &Task, viewer: Option<&Zone>) -> Item {
    let duration = task
        .estimated_duration
        .as_deref()
        .and_then(|d| parse_gap(d).ok())
        .unwrap_or_else(Duration::zero);
    let zone = match task.time_zone.as_deref() {
        Some(name) => Zone::parse(name).ok(),
        None => viewer.cloned(),
    };
    let fixed_start = task
        .start
        .as_deref()
        .and_then(|s| parse_local(s).ok())
        .zip(zone)
        .map(|(local, zone)| zone.to_utc(local));
    Item {
        uid: task.uid.clone(),
        duration,
        fixed_start,
    }
}

/// Plan `tasks`: their dependency ties, the schedule and the critical path.
///
/// # Errors
/// The [`ScheduleError`] of the scheduler (a dependency cycle, or dates out of range).
pub fn plan_of(tasks: &[Task], viewer: Option<&Zone>) -> Result<TaskPlan, ScheduleError> {
    let items: Vec<Item> = tasks.iter().map(|t| item_of(t, viewer)).collect();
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
    })
}

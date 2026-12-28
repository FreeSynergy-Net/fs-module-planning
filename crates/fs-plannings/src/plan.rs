//! The plan of a set of tasks: what a Gantt view draws, from the tasks the module handed in.
//!
//! Pattern: Facade (`plan_of`: edges, schedule and critical path in one call). Pure; nothing is stored. Nothing is guessed and nothing is dropped silently: a
//! task with no or an unreadable length has length zero and a doubt, a start that cannot be placed is a doubt, and a task with no start that no placed task
//! leads to is unplaced. Reading the task objects into [`Entry`]s (and finding those doubts) is the module's edge.

use std::collections::BTreeSet;

use crate::{
    CriticalPath, Dependency, Item, Planned, ScheduleError, TaskUid, critical_path, edges_of,
    schedule,
};

/// What is wrong or missing in the data of one task, so a view can say it instead of drawing a guess.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Doubt {
    /// The task has no length: it is planned with length zero.
    NoDuration,
    /// Its length cannot be read (planned with length zero).
    UnreadableDuration,
    /// Its time zone is not a known zone (its start is not placed).
    UnreadableZone,
    /// Its start is not a local date-time (not placed).
    UnreadableStart,
    /// Its start floats (no time zone) and no viewer zone was given (not placed).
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

/// One task as the module's edge read it: the scheduler's item and the doubts found on the way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The scheduler's view of the task.
    pub item: Item,
    /// What had to be given up to make the item.
    pub doubts: Vec<Doubt>,
}

/// The planned times of a set of tasks, with what could not be placed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// Start, end and slack of every placed task, in the order of the plan.
    pub planned: Vec<Planned>,
    /// The tasks with no slack and the ties that hold them.
    pub critical: CriticalPath,
    /// The tasks (`uid`s, sorted) with no start and no placed predecessor: shown as such, never guessed.
    pub unplaced: Vec<TaskUid>,
    /// What was zeroed or dropped on the way, per task (`uid`), in the order of `entries`; a task with nothing to doubt is not listed.
    pub doubts: Vec<(TaskUid, Doubt)>,
}

/// Plan `entries` under the dependency `rows`.
///
/// # Errors
/// The [`ScheduleError`] of the scheduler (a dependency cycle, or moments out of range).
pub fn plan_of(entries: &[Entry], rows: &[Dependency]) -> Result<Plan, ScheduleError> {
    let items: Vec<Item> = entries.iter().map(|e| e.item.clone()).collect();
    let doubts = entries
        .iter()
        .flat_map(|e| e.doubts.iter().map(|d| (e.item.uid.clone(), *d)))
        .collect();
    let edges = edges_of(rows);
    let planned = schedule(&items, &edges)?;
    let critical = critical_path(&planned, &edges);
    let placed: BTreeSet<&TaskUid> = planned.iter().map(|p| &p.uid).collect();
    let mut unplaced: Vec<TaskUid> = items
        .iter()
        .filter(|i| !placed.contains(&i.uid))
        .map(|i| i.uid.clone())
        .collect();
    unplaced.sort();
    Ok(Plan {
        planned,
        critical,
        unplaced,
        doubts,
    })
}

//! The critical path of a schedule: the tasks with no slack and the ties that hold them.
//!
//! Pattern: Value object computed by a pure function from the result of [`schedule`](crate::schedule) and the edges (nothing stored). A task is critical when
//! its slack is zero; a tie is critical when both of its tasks are critical and the tie itself fixes the successor (the successor's time is exactly what the
//! predecessor, the tie's kind and its gap give). A task with no slack that no critical tie reaches is still critical: it ends the plan on its own.

use std::collections::{BTreeMap, BTreeSet};

use crate::{Edge, Planned, TaskUid};

/// What has no room to move: tasks by `uid`, and the ties between them that hold the plan together.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CriticalPath {
    tasks: BTreeSet<TaskUid>,
    edges: Vec<Edge>,
}

impl CriticalPath {
    /// Is the task `uid` critical (no slack)?
    #[must_use]
    pub fn has_task(&self, uid: &TaskUid) -> bool {
        self.tasks.contains(uid)
    }

    /// Is this tie critical?
    #[must_use]
    pub fn has_edge(&self, edge: &Edge) -> bool {
        self.edges.contains(edge)
    }

    /// The critical tasks, by `uid`, sorted.
    pub fn tasks(&self) -> impl Iterator<Item = &TaskUid> {
        self.tasks.iter()
    }

    /// The critical ties.
    #[must_use]
    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }
}

/// The critical path of `planned` under `edges`. Edges that name a task not in `planned` are ignored.
#[must_use]
pub fn critical_path(planned: &[Planned], edges: &[Edge]) -> CriticalPath {
    let by_uid: BTreeMap<&TaskUid, &Planned> = planned.iter().map(|p| (&p.uid, p)).collect();
    let tasks: BTreeSet<TaskUid> = planned
        .iter()
        .filter(|p| p.slack.is_zero())
        .map(|p| p.uid.clone())
        .collect();
    let mut held: Vec<Edge> = edges
        .iter()
        .filter(|e| tasks.contains(&e.from) && tasks.contains(&e.to))
        .filter(|e| match (by_uid.get(&e.from), by_uid.get(&e.to)) {
            (Some(from), Some(to)) => fixes(e, from, to),
            _ => false,
        })
        .cloned()
        .collect();
    held.sort();
    held.dedup();
    CriticalPath { tasks, edges: held }
}

/// Does the tie put the successor exactly where it is?
fn fixes(edge: &Edge, from: &Planned, to: &Planned) -> bool {
    edge.kind
        .fixes((from.start, from.end), (to.start, to.end), edge.gap)
}

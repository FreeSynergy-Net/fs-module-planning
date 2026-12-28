//! A schedule from durations and edges: earliest and latest times and the slack.
//!
//! Pattern: Template method (a forward and a backward pass over the topological order). Pure; the times are computed, never stored. Calendar time only:
//! working days and holidays are not known here. The `gap` of an edge (lag or lead, RFC 9253) moves the successor's bound by that much; what each of the four
//! tie kinds means is decided once, in [`EdgeKind`].

use std::collections::BTreeMap;

use crate::topology::topological;
use crate::{Edge, Instant, Span, TaskUid, cycles};

/// One task as the schedule needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// The task's id.
    pub uid: TaskUid,
    /// How long it takes (zero for a milestone).
    pub duration: Span,
    /// A start the task is fixed to (its own `start`), if it has one.
    pub fixed_start: Option<Instant>,
}

/// The planned times of a task.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Planned {
    /// The task's id.
    pub uid: TaskUid,
    /// Earliest start.
    pub start: Instant,
    /// Earliest end (`start` + duration).
    pub end: Instant,
    /// How much the task may be late without moving the end of the plan (zero on the critical path).
    pub slack: Span,
}

/// Why no schedule was made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScheduleError {
    /// These tasks (sorted ids of the first group) are in a dependency cycle.
    Cycle(Vec<TaskUid>),
    /// The times and durations add up to a moment outside the range that can be represented.
    OutOfRange,
    /// Two items carry this id: the plan would silently keep one of them, so it is refused.
    DuplicateUid(TaskUid),
    /// This task would have to start before it can: the plan cannot be kept (a negative slack is never told as zero). With the lower-bound ties of RFC 9253
    /// the earliest plan is always feasible, so this is a guard that stays for the day a tie with an upper bound exists; it has no row of its own until then.
    Infeasible(TaskUid),
}

/// Plan `items` with `edges`. A task with no fixed start and no placed predecessor is not placed (it is left out of the result, not guessed). Edges that name
/// a task not in `items` are ignored.
///
/// # Errors
/// [`ScheduleError::DuplicateUid`] when two items share an id; [`ScheduleError::Cycle`] when the edges contain a cycle; [`ScheduleError::OutOfRange`] when
/// the sums leave the range of moments (no panic, whatever the durations are); [`ScheduleError::Infeasible`] when a task's latest start lies before its
/// earliest.
pub fn schedule(items: &[Item], edges: &[Edge]) -> Result<Vec<Planned>, ScheduleError> {
    let mut seen = std::collections::BTreeSet::new();
    for item in items {
        if !seen.insert(&item.uid) {
            return Err(ScheduleError::DuplicateUid(item.uid.clone()));
        }
    }
    if let Some(group) = cycles(edges).into_iter().next() {
        return Err(ScheduleError::Cycle(group));
    }
    plan(items, edges)
}

/// The forward and the backward pass.
fn plan(items: &[Item], edges: &[Edge]) -> Result<Vec<Planned>, ScheduleError> {
    let by_uid: BTreeMap<&TaskUid, &Item> = items.iter().map(|i| (&i.uid, i)).collect();
    let edges: Vec<&Edge> = edges
        .iter()
        .filter(|e| by_uid.contains_key(&e.from) && by_uid.contains_key(&e.to))
        .collect();
    let (into, out) = index(&edges);
    let order = topological(items, &into, &out);
    let early = forward(&order, &into, &by_uid).ok_or(ScheduleError::OutOfRange)?;
    let mut plan_end: Option<Instant> = None;
    for i in &order {
        if let Some(s) = early.get(&i.uid) {
            let end = s.checked_add(i.duration).ok_or(ScheduleError::OutOfRange)?;
            plan_end = Some(plan_end.map_or(end, |m| m.max(end)));
        }
    }
    let Some(plan_end) = plan_end else {
        return Ok(Vec::new());
    };
    let late =
        backward(&order, &out, &by_uid, &early, plan_end).ok_or(ScheduleError::OutOfRange)?;
    let mut out = Vec::new();
    for i in &order {
        let (Some(&start), Some(&latest)) = (early.get(&i.uid), late.get(&i.uid)) else {
            continue;
        };
        let slack = latest.since(start).ok_or(ScheduleError::OutOfRange)?;
        if slack.millis() < 0 {
            return Err(ScheduleError::Infeasible(i.uid.clone()));
        }
        out.push(Planned {
            uid: i.uid.clone(),
            start,
            end: start
                .checked_add(i.duration)
                .ok_or(ScheduleError::OutOfRange)?,
            slack,
        });
    }
    Ok(out)
}

/// Edges by the task they lead to and by the task they leave: built once, so no pass loops over all edges for every task.
fn index<'e>(edges: &[&'e Edge]) -> (Edges<'e>, Edges<'e>) {
    let mut into: Edges = BTreeMap::new();
    let mut out: Edges = BTreeMap::new();
    for &e in edges {
        into.entry(&e.to).or_default().push(e);
        out.entry(&e.from).or_default().push(e);
    }
    (into, out)
}

type Edges<'e> = BTreeMap<&'e TaskUid, Vec<&'e Edge>>;

/// Earliest start of every placed task.
fn forward<'a>(
    order: &[&'a Item],
    into: &Edges,
    by_uid: &BTreeMap<&TaskUid, &Item>,
) -> Option<BTreeMap<&'a TaskUid, Instant>> {
    let mut early: BTreeMap<&TaskUid, Instant> = BTreeMap::new();
    for item in order {
        let mut start = item.fixed_start;
        for e in into.get(&item.uid).into_iter().flatten() {
            let (Some(&p_start), Some(p)) = (early.get(&e.from), by_uid.get(&e.from)) else {
                continue;
            };
            let bound = e
                .kind
                .earliest_start(p_start, p.duration, item.duration, e.gap)?;
            start = Some(start.map_or(bound, |s| s.max(bound)));
        }
        if let Some(s) = start {
            early.insert(&item.uid, s);
        }
    }
    Some(early)
}

/// Latest start that keeps every successor and the end of the plan.
fn backward<'a>(
    order: &[&'a Item],
    out: &Edges,
    by_uid: &BTreeMap<&TaskUid, &Item>,
    early: &BTreeMap<&TaskUid, Instant>,
    plan_end: Instant,
) -> Option<BTreeMap<&'a TaskUid, Instant>> {
    let mut late: BTreeMap<&TaskUid, Instant> = BTreeMap::new();
    for item in order.iter().rev() {
        if !early.contains_key(&item.uid) {
            continue;
        }
        let mut latest = plan_end.checked_sub(item.duration)?;
        for e in out.get(&item.uid).into_iter().flatten() {
            let (Some(&s_late), Some(s)) = (late.get(&e.to), by_uid.get(&e.to)) else {
                continue;
            };
            let bound = e
                .kind
                .latest_start(s_late, s.duration, item.duration, e.gap)?;
            latest = latest.min(bound);
        }
        late.insert(&item.uid, latest);
    }
    Some(late)
}

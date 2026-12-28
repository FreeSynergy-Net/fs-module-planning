//! A schedule from durations and edges: earliest and latest times and the slack.
//!
//! Pattern: Template method (a forward and a backward pass over the topological order). Pure; the times are computed, never stored. Calendar time only:
//! working days and holidays are not known here. The `gap` of an edge (lag or lead, RFC 9253) moves the successor's bound by that much.

use std::collections::BTreeMap;

use crate::topology::topological;
use crate::{Edge, EdgeKind, Instant, Span, cycles};

/// One task as the schedule needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// The task's `uid`.
    pub uid: String,
    /// How long it takes (zero for a milestone).
    pub duration: Span,
    /// A start the task is fixed to (its own `start`), if it has one.
    pub fixed_start: Option<Instant>,
}

/// The planned times of a task.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Planned {
    /// The task's `uid`.
    pub uid: String,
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
    /// These tasks (sorted `uid`s of the first group) are in a dependency cycle.
    Cycle(Vec<String>),
    /// The times and durations add up to a moment outside the range that can be represented.
    OutOfRange,
}

/// Plan `items` with `edges`. A task with no fixed start and no placed predecessor is not placed (it is left out of the result, not guessed). Edges that name
/// a task not in `items` are ignored.
///
/// # Errors
/// [`ScheduleError::Cycle`] when the edges contain a cycle; [`ScheduleError::OutOfRange`] when the sums leave the range of moments (no panic, whatever the
/// durations are).
pub fn schedule(items: &[Item], edges: &[Edge]) -> Result<Vec<Planned>, ScheduleError> {
    if let Some(group) = cycles(edges).into_iter().next() {
        return Err(ScheduleError::Cycle(group));
    }
    plan(items, edges).ok_or(ScheduleError::OutOfRange)
}

fn plus(t: Instant, d: Span) -> Option<Instant> {
    t.checked_add(d)
}

fn minus(t: Instant, d: Span) -> Option<Instant> {
    t.checked_sub(d)
}

/// The forward and the backward pass; `None` if a moment overflows.
fn plan(items: &[Item], edges: &[Edge]) -> Option<Vec<Planned>> {
    let by_uid: BTreeMap<&str, &Item> = items.iter().map(|i| (i.uid.as_str(), i)).collect();
    let edges: Vec<&Edge> = edges
        .iter()
        .filter(|e| by_uid.contains_key(e.from.as_str()) && by_uid.contains_key(e.to.as_str()))
        .collect();
    let order = topological(items, &edges);
    let early = forward(&order, &edges, &by_uid)?;
    let mut plan_end: Option<Instant> = None;
    for i in &order {
        if let Some(s) = early.get(i.uid.as_str()) {
            let end = plus(*s, i.duration)?;
            plan_end = Some(plan_end.map_or(end, |m| m.max(end)));
        }
    }
    let Some(plan_end) = plan_end else {
        return Some(Vec::new());
    };
    let late = backward(&order, &edges, &by_uid, &early, plan_end)?;
    let mut out = Vec::new();
    for i in &order {
        let (Some(&start), Some(&latest)) = (early.get(i.uid.as_str()), late.get(i.uid.as_str()))
        else {
            continue;
        };
        out.push(Planned {
            uid: i.uid.clone(),
            start,
            end: plus(start, i.duration)?,
            slack: latest.since(start)?.at_least_zero(),
        });
    }
    Some(out)
}

/// Earliest start of every placed task.
fn forward<'a>(
    order: &[&'a Item],
    edges: &[&Edge],
    by_uid: &BTreeMap<&str, &Item>,
) -> Option<BTreeMap<&'a str, Instant>> {
    let mut early: BTreeMap<&str, Instant> = BTreeMap::new();
    for item in order {
        let mut start = item.fixed_start;
        for e in edges.iter().filter(|e| e.to == item.uid) {
            let (Some(&p_start), Some(p)) =
                (early.get(e.from.as_str()), by_uid.get(e.from.as_str()))
            else {
                continue;
            };
            let p_end = plus(p_start, p.duration)?;
            let base = match e.kind {
                EdgeKind::FinishToStart => p_end,
                EdgeKind::StartToStart => p_start,
                EdgeKind::FinishToFinish => minus(p_end, item.duration)?,
                EdgeKind::StartToFinish => minus(p_start, item.duration)?,
            };
            let bound = plus(base, e.gap)?;
            start = Some(start.map_or(bound, |s| s.max(bound)));
        }
        if let Some(s) = start {
            early.insert(item.uid.as_str(), s);
        }
    }
    Some(early)
}

/// Latest start that keeps every successor and the end of the plan.
fn backward<'a>(
    order: &[&'a Item],
    edges: &[&Edge],
    by_uid: &BTreeMap<&str, &Item>,
    early: &BTreeMap<&str, Instant>,
    plan_end: Instant,
) -> Option<BTreeMap<&'a str, Instant>> {
    let mut late: BTreeMap<&str, Instant> = BTreeMap::new();
    for item in order.iter().rev() {
        if !early.contains_key(item.uid.as_str()) {
            continue;
        }
        let mut latest = minus(plan_end, item.duration)?;
        for e in edges.iter().filter(|e| e.from == item.uid) {
            let (Some(&s_late), Some(s)) = (late.get(e.to.as_str()), by_uid.get(e.to.as_str()))
            else {
                continue;
            };
            let base = match e.kind {
                EdgeKind::FinishToStart => minus(s_late, item.duration)?,
                EdgeKind::StartToStart => s_late,
                EdgeKind::FinishToFinish => minus(plus(s_late, s.duration)?, item.duration)?,
                EdgeKind::StartToFinish => plus(s_late, s.duration)?,
            };
            latest = latest.min(minus(base, e.gap)?);
        }
        late.insert(item.uid.as_str(), latest);
    }
    Some(late)
}

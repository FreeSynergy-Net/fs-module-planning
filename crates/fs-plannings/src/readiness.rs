//! Is a task ready to start, or what is it waiting for?
//!
//! Pattern: Specification (one small rule per edge kind, combined in a fixed order of precedence). Pure: it reads the standings and the edges handed in and
//! nothing else. Which endings free the next task (the outcome entries of the task module) is decided at the module's edge and arrives as [`End`].

use std::collections::BTreeMap;

use crate::{Edge, EdgeKind, cycles};

/// Whether a task has begun.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    /// Not begun.
    NotStarted,
    /// In process.
    Started,
}

/// How a task ended, as far as the tasks that wait for it are concerned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// The ending frees the tasks that wait for it (completed).
    Frees,
    /// The ending stops them (cancelled, failed): a person decides.
    Stops,
}

/// A task as the readiness needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standing {
    /// The task's `uid`.
    pub uid: String,
    /// Whether it has begun.
    pub start: Start,
    /// How it ended, if it did.
    pub end: Option<End>,
}

/// The state of a task as far as its dependencies say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Readiness {
    /// Nothing keeps the task from starting.
    Ready,
    /// Waiting for these tasks (`uid`s); a person has nothing to decide, the order resolves it.
    Blocked(Vec<String>),
    /// A task it waits for ended with a stopping outcome: never freed automatically, a person decides.
    DependencyCancelled(Vec<String>),
    /// The task has ended: nothing is left to wait for.
    Done,
    /// A dependency names a task this set does not hold (`uid`s): shown, never guessed.
    Unknown(Vec<String>),
    /// The task is part of a dependency cycle (the `uid`s of the group, sorted).
    Conflict(Vec<String>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    NotStarted,
    Started,
    Completed,
    Stopped,
}

fn stage(standing: &Standing) -> Stage {
    match (standing.end, standing.start) {
        (Some(End::Frees), _) => Stage::Completed,
        (Some(End::Stops), _) => Stage::Stopped,
        (None, Start::Started) => Stage::Started,
        (None, Start::NotStarted) => Stage::NotStarted,
    }
}

/// Is a start-blocking tie of this kind free when its predecessor is at `stage`?
fn frees(kind: EdgeKind, stage: Stage) -> bool {
    match kind {
        EdgeKind::FinishToStart => stage == Stage::Completed,
        EdgeKind::StartToStart => matches!(stage, Stage::Started | Stage::Completed),
        EdgeKind::FinishToFinish | EdgeKind::StartToFinish => true,
    }
}

/// Readiness of every task of `standings` (by `uid`), judged against the same set under `edges`.
#[must_use]
pub fn readiness_of(standings: &[Standing], edges: &[Edge]) -> BTreeMap<String, Readiness> {
    let by_uid: BTreeMap<&str, &Standing> = standings.iter().map(|s| (s.uid.as_str(), s)).collect();
    let mut incoming: BTreeMap<&str, Vec<&Edge>> = BTreeMap::new();
    for edge in edges.iter().filter(|e| e.kind.blocks_start()) {
        incoming.entry(edge.to.as_str()).or_default().push(edge);
    }
    let in_cycle: BTreeMap<String, Vec<String>> = cycles(edges)
        .into_iter()
        .flat_map(|group| {
            group
                .iter()
                .cloned()
                .map(|m| (m, group.clone()))
                .collect::<Vec<_>>()
        })
        .collect();
    standings
        .iter()
        .map(|s| {
            let own = incoming.get(s.uid.as_str()).map_or(&[][..], Vec::as_slice);
            (s.uid.clone(), judge(s, own, &by_uid, &in_cycle))
        })
        .collect()
}

fn judge(
    task: &Standing,
    edges: &[&Edge],
    by_uid: &BTreeMap<&str, &Standing>,
    in_cycle: &BTreeMap<String, Vec<String>>,
) -> Readiness {
    if matches!(stage(task), Stage::Completed | Stage::Stopped) {
        return Readiness::Done;
    }
    if let Some(group) = in_cycle.get(&task.uid) {
        return Readiness::Conflict(group.clone());
    }
    let (mut waiting, mut stopped, mut missing) = (Vec::new(), Vec::new(), Vec::new());
    for edge in edges {
        let Some(pred) = by_uid.get(edge.from.as_str()) else {
            missing.push(edge.from.clone());
            continue;
        };
        let at = stage(pred);
        if at == Stage::Stopped {
            stopped.push(edge.from.clone());
        } else if !frees(edge.kind, at) {
            waiting.push(edge.from.clone());
        }
    }
    for list in [&mut waiting, &mut stopped, &mut missing] {
        list.sort();
        list.dedup();
    }
    if !stopped.is_empty() {
        Readiness::DependencyCancelled(stopped)
    } else if !waiting.is_empty() {
        Readiness::Blocked(waiting)
    } else if !missing.is_empty() {
        Readiness::Unknown(missing)
    } else {
        Readiness::Ready
    }
}

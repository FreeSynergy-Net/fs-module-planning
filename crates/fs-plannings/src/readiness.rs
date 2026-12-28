//! Is a task ready to start, or what is it waiting for?
//!
//! Pattern: Specification (one small rule per edge kind, combined in a fixed order of precedence). Pure: it reads the standings and the edges handed in and
//! nothing else. Which endings free the next task (the outcome entries of the task module) is decided at the module's edge and arrives as [`End`].

use std::collections::BTreeMap;

use crate::{Edge, EdgeKind, TaskUid, cycles};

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
    pub uid: TaskUid,
    /// Whether it has begun.
    pub start: Start,
    /// How it ended, if it did.
    pub end: Option<End>,
}

/// Two standings carry this id: the readiness would silently judge only one of them, so it is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DuplicateUid(pub TaskUid);

/// The state of a task as far as its dependencies say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Readiness {
    /// Nothing keeps the task from starting.
    Ready,
    /// Waiting for these tasks (`uid`s); a person has nothing to decide, the order resolves it.
    Blocked(Vec<TaskUid>),
    /// A task it waits for ended with a stopping outcome: never freed automatically, a person decides.
    DependencyCancelled(Vec<TaskUid>),
    /// The task has ended: nothing is left to wait for.
    Done,
    /// A dependency names a task this set does not hold (`uid`s): shown, never guessed.
    Unknown(Vec<TaskUid>),
    /// The task is part of a dependency cycle (the `uid`s of the group, sorted).
    Conflict(Vec<TaskUid>),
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

/// Readiness of every task of `standings` (by id), judged against the same set under `edges`.
///
/// # Errors
/// [`DuplicateUid`] when two standings carry one id.
pub fn readiness_of(
    standings: &[Standing],
    edges: &[Edge],
) -> Result<BTreeMap<TaskUid, Readiness>, DuplicateUid> {
    let mut seen = std::collections::BTreeSet::new();
    for s in standings {
        if !seen.insert(&s.uid) {
            return Err(DuplicateUid(s.uid.clone()));
        }
    }
    let by_uid: BTreeMap<&TaskUid, &Standing> = standings.iter().map(|s| (&s.uid, s)).collect();
    let mut incoming: BTreeMap<&TaskUid, Vec<&Edge>> = BTreeMap::new();
    for edge in edges.iter().filter(|e| e.kind.blocks_start()) {
        incoming.entry(&edge.to).or_default().push(edge);
    }
    let in_cycle: BTreeMap<TaskUid, Vec<TaskUid>> = cycles(edges)
        .into_iter()
        .flat_map(|group| {
            group
                .iter()
                .cloned()
                .map(|m| (m, group.clone()))
                .collect::<Vec<_>>()
        })
        .collect();
    Ok(standings
        .iter()
        .map(|s| {
            let own = incoming.get(&s.uid).map_or(&[][..], Vec::as_slice);
            (s.uid.clone(), judge(s, own, &by_uid, &in_cycle))
        })
        .collect())
}

fn judge(
    task: &Standing,
    edges: &[&Edge],
    by_uid: &BTreeMap<&TaskUid, &Standing>,
    in_cycle: &BTreeMap<TaskUid, Vec<TaskUid>>,
) -> Readiness {
    if matches!(stage(task), Stage::Completed | Stage::Stopped) {
        return Readiness::Done;
    }
    if let Some(group) = in_cycle.get(&task.uid) {
        return Readiness::Conflict(group.clone());
    }
    let (mut waiting, mut stopped, mut missing) = (Vec::new(), Vec::new(), Vec::new());
    for edge in edges {
        let Some(pred) = by_uid.get(&edge.from) else {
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

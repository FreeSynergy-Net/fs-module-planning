//! Edges between tasks, in the direction of RFC 9253.
//!
//! Pattern: Value object (`Edge`) + pure function. A temporal relation (`finishtostart` ...) is held by the predecessor and refers to the successor;
//! `depends-on` is held by the dependent task and refers to the one it depends on. An [`Edge`] is always `from` predecessor `to` successor, whichever way
//! it was written, so the rest of the code does not have to remember the difference.

use std::collections::BTreeSet;

use crate::Span;

/// How the successor is tied to its predecessor (the four temporal relations of RFC 9253; `depends-on` is a finish-to-start edge).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EdgeKind {
    /// The successor cannot start until the predecessor finishes.
    FinishToStart,
    /// The successor cannot finish until the predecessor finishes.
    FinishToFinish,
    /// The successor cannot start until the predecessor starts.
    StartToStart,
    /// The successor cannot finish until the predecessor starts.
    StartToFinish,
}

impl EdgeKind {
    /// Does the edge keep the successor from STARTING (and so make it blocked)?
    #[must_use]
    pub const fn blocks_start(self) -> bool {
        matches!(self, Self::FinishToStart | Self::StartToStart)
    }
}

/// A relation as a task holds it (the words of RFC 9253 `RELATION`; the others, `first`, `next`, `child`, `parent`, are no dependency).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    /// This task depends on the other one (finish to start, the other is the predecessor).
    DependsOn,
    /// This task is the predecessor, finish to start.
    FinishToStart,
    /// This task is the predecessor, finish to finish.
    FinishToFinish,
    /// This task is the predecessor, start to start.
    StartToStart,
    /// This task is the predecessor, start to finish.
    StartToFinish,
    /// A relation that is no dependency (order, child, parent).
    Other,
}

/// `from` (predecessor) to `to` (successor), by `uid`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Edge {
    /// The predecessor.
    pub from: String,
    /// The successor.
    pub to: String,
    /// The tie.
    pub kind: EdgeKind,
    /// Lag (positive) or lead (negative) between the predecessor and the successor (RFC 9253 `GAP`); zero for none.
    pub gap: Span,
}

/// One dependency row as the task module holds it: the holder, the other task, the relation the holder states and its gap.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    /// The task that holds the relation.
    pub holder: String,
    /// The task the relation refers to.
    pub other: String,
    /// The relation.
    pub relation: Relation,
    /// Lag or lead (RFC 9253 `GAP`).
    pub gap: Span,
}

impl Dependency {
    /// The edge this row means; `None` for a relation that is no dependency.
    #[must_use]
    pub fn edge(&self) -> Option<Edge> {
        let (from, to, kind) = match self.relation {
            Relation::DependsOn => (&self.other, &self.holder, EdgeKind::FinishToStart),
            Relation::FinishToStart => (&self.holder, &self.other, EdgeKind::FinishToStart),
            Relation::FinishToFinish => (&self.holder, &self.other, EdgeKind::FinishToFinish),
            Relation::StartToStart => (&self.holder, &self.other, EdgeKind::StartToStart),
            Relation::StartToFinish => (&self.holder, &self.other, EdgeKind::StartToFinish),
            Relation::Other => return None,
        };
        Some(Edge {
            from: from.clone(),
            to: to.clone(),
            kind,
            gap: self.gap,
        })
    }
}

/// All edges of `rows` (an edge named twice is kept once), in order.
#[must_use]
pub fn edges_of(rows: &[Dependency]) -> Vec<Edge> {
    let all: BTreeSet<Edge> = rows.iter().filter_map(Dependency::edge).collect();
    all.into_iter().collect()
}

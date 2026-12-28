//! Edges between tasks, in the direction of RFC 9253.
//!
//! Pattern: Value object (`Edge`) + pure function. A temporal relation (`finishtostart` ...) is held by the predecessor and refers to the successor;
//! `depends-on` is held by the dependent task and refers to the one it depends on. An [`Edge`] is always `from` predecessor `to` successor, whichever way
//! it was written, so the rest of the code does not have to remember the difference.

use std::collections::BTreeSet;

use crate::{Instant, Span, TaskUid};

/// How far a task is, as the ties need it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Not begun.
    NotStarted,
    /// In process.
    Started,
    /// Ended in a way that frees the tasks that wait for it.
    Completed,
    /// Ended in a way that stops them (a person decides).
    Stopped,
}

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

    /// Is the start of the successor free of this tie, when the predecessor is at `stage`? A finish-to-start tie is free when the predecessor is completed, a
    /// start-to-start tie when it has started (or is completed); the ties that do not block the start are always free.
    #[must_use]
    pub const fn frees_start(self, stage: Stage) -> bool {
        match self {
            Self::FinishToStart => matches!(stage, Stage::Completed),
            Self::StartToStart => matches!(stage, Stage::Started | Stage::Completed),
            Self::FinishToFinish | Self::StartToFinish => true,
        }
    }

    /// Does the tie hang on the END of the predecessor (else on its start)?
    const fn hangs_on_end(self) -> bool {
        matches!(self, Self::FinishToStart | Self::FinishToFinish)
    }

    /// Does the tie bind the END of the successor (else its start)?
    const fn binds_end(self) -> bool {
        matches!(self, Self::FinishToFinish | Self::StartToFinish)
    }

    /// The earliest the successor may START under this tie: the predecessor's point (its end or its start), the successor's own length when the tie binds its end,
    /// and the gap. `None` when a moment does not fit. The one place that decides the four kinds for the forward pass.
    #[must_use]
    pub fn earliest_start(
        self,
        pred_start: Instant,
        pred_length: Span,
        succ_length: Span,
        gap: Span,
    ) -> Option<Instant> {
        let point = if self.hangs_on_end() {
            pred_start.checked_add(pred_length)?
        } else {
            pred_start
        };
        let base = if self.binds_end() {
            point.checked_sub(succ_length)?
        } else {
            point
        };
        base.checked_add(gap)
    }

    /// The latest the predecessor may START so that the successor, at its own latest start, is kept: the same decision as [`Self::earliest_start`], backwards.
    #[must_use]
    pub fn latest_start(
        self,
        succ_latest: Instant,
        succ_length: Span,
        pred_length: Span,
        gap: Span,
    ) -> Option<Instant> {
        let point = if self.binds_end() {
            succ_latest.checked_add(succ_length)?
        } else {
            succ_latest
        };
        let base = if self.hangs_on_end() {
            point.checked_sub(pred_length)?
        } else {
            point
        };
        base.checked_sub(gap)
    }

    /// Does the tie put the successor exactly where it is? `pred` and `succ` are (start, end).
    #[must_use]
    pub fn fixes(self, pred: (Instant, Instant), succ: (Instant, Instant), gap: Span) -> bool {
        let given = if self.hangs_on_end() { pred.1 } else { pred.0 };
        let at = if self.binds_end() { succ.1 } else { succ.0 };
        given.checked_add(gap) == Some(at)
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
    pub from: TaskUid,
    /// The successor.
    pub to: TaskUid,
    /// The tie.
    pub kind: EdgeKind,
    /// Lag (positive) or lead (negative) between the predecessor and the successor (RFC 9253 `GAP`); zero for none.
    pub gap: Span,
}

/// One dependency row as the task module holds it: the holder, the other task, the relation the holder states and its gap.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    /// The task that holds the relation.
    pub holder: TaskUid,
    /// The task the relation refers to.
    pub other: TaskUid,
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

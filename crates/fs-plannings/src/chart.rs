//! The chart of a plan: rows, one mark per row, and the links between them, as plain values for the `gantt` block.
//!
//! Pattern: Builder (one pass over the plan: the rows, then the links). Pure: it draws nothing; the drawer of the engine reads these values. One row has
//! exactly ONE mark: the first doubt of the task wins, then unplaced, then a milestone (start equals end) or a bar.

use std::collections::{BTreeMap, BTreeSet};

use crate::{Dependency, Doubt, EdgeKind, Instant, Plan, Span, edges_of};

/// What the chart shows about one task besides the plan: its name and how far it is (0..=100).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label {
    /// The task's `uid`.
    pub uid: String,
    /// The text shown on the row.
    pub text: String,
    /// How far the task is, in percent (the module's edge decides what an outcome counts as).
    pub progress: u8,
}

/// The one mark of a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mark {
    /// Something is wrong or missing in the task's data: said, not drawn.
    Doubt(Doubt),
    /// The task could not be placed.
    Unplaced,
    /// A task of no length.
    Milestone {
        /// Where it stands.
        at: Instant,
        /// Whether it is on the critical path.
        critical: bool,
    },
    /// A task with a length.
    Bar {
        /// The start.
        start: Instant,
        /// The end.
        end: Instant,
        /// How late it may be without moving the plan.
        slack: Span,
        /// How far it is, in percent.
        progress: u8,
        /// Whether it is on the critical path.
        critical: bool,
    },
}

/// One line of the chart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The task's `uid`.
    pub uid: String,
    /// The text shown.
    pub text: String,
    /// The one mark.
    pub mark: Mark,
}

/// An arrow between two rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// The predecessor.
    pub from: String,
    /// The successor.
    pub to: String,
    /// The tie.
    pub kind: EdgeKind,
    /// Lag or lead.
    pub gap: Span,
    /// Whether the tie holds the plan together.
    pub critical: bool,
}

/// The chart of one plan.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Chart {
    /// The earliest start and the latest end of the placed tasks, if any is placed.
    pub span: Option<(Instant, Instant)>,
    /// The rows, in the order of the labels.
    pub rows: Vec<Row>,
    /// The links between rows that are both in the chart.
    pub links: Vec<Link>,
}

/// The chart of `plan` for the tasks named by `labels` (in the order they are drawn), with the dependency `rows`.
#[must_use]
pub fn chart_of(plan: &Plan, labels: &[Label], rows: &[Dependency]) -> Chart {
    let span = plan
        .planned
        .iter()
        .map(|p| p.start)
        .min()
        .zip(plan.planned.iter().map(|p| p.end).max());
    let mut doubts: BTreeMap<&str, Doubt> = BTreeMap::new();
    for (uid, doubt) in &plan.doubts {
        doubts.entry(uid.as_str()).or_insert(*doubt);
    }
    let unplaced: BTreeSet<&str> = plan.unplaced.iter().map(String::as_str).collect();
    let line = |label: &Label| {
        let uid = label.uid.as_str();
        let critical = plan.critical.has_task(uid);
        let mark = if let Some(&doubt) = doubts.get(uid) {
            Mark::Doubt(doubt)
        } else if unplaced.contains(uid) {
            Mark::Unplaced
        } else {
            match plan.planned.iter().find(|p| p.uid == uid) {
                None => Mark::Unplaced,
                Some(p) if p.start == p.end => Mark::Milestone {
                    at: p.start,
                    critical,
                },
                Some(p) => Mark::Bar {
                    start: p.start,
                    end: p.end,
                    slack: p.slack,
                    progress: label.progress,
                    critical,
                },
            }
        };
        Row {
            uid: label.uid.clone(),
            text: label.text.clone(),
            mark,
        }
    };
    let known: BTreeSet<&str> = labels.iter().map(|l| l.uid.as_str()).collect();
    let links = edges_of(rows)
        .into_iter()
        .filter(|e| known.contains(e.from.as_str()) && known.contains(e.to.as_str()))
        .map(|e| Link {
            critical: plan.critical.has_edge(&e),
            from: e.from,
            to: e.to,
            kind: e.kind,
            gap: e.gap,
        })
        .collect();
    Chart {
        span,
        rows: labels.iter().map(line).collect(),
        links,
    }
}

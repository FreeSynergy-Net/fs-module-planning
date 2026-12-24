//! The stored lanes of a board (its columns) as lane records: the stored fields as they are, and the computed ones (`before`, `after`,
//! `count`, `over-limit`, the note of a count that met a cycle) worked out for this read.
//!
//! Pattern: Projection (a stored record plus computed fields, never stored). The counts are asked through the handle of the READER
//! (`Reading::repo` is the handle of this connection), never through a handle of the module itself, so what a reader cannot see does not
//! count for them (today the owner sees all: no sight per person yet, see CHECKLIST).

use std::collections::BTreeMap;

use fs_kernel_types::BasicValue;
use fs_module_planning_tasks_core::model::{
    LaneCostField, LaneCount, LaneLimits, LaneRollup, Relation, parse_gap,
};
use fs_module_planning_tasks_core::{BoardEntry, Boards, TaskItems};

use crate::errors::rpc_error;
use crate::forms::Reading;
use crate::lanes::{Axis, Lane};

type Children = BTreeMap<String, Vec<String>>;
/// The estimate of every task read, in seconds (none = it has none).
type Seconds = BTreeMap<String, Option<i64>>;

/// The stored and the computed fields of one column lane.
pub(crate) struct StoredLane {
    pub(crate) color: Option<String>,
    pub(crate) after: Option<String>,
    pub(crate) before: Option<String>,
    pub(crate) limit: Option<u32>,
    pub(crate) count: LaneCount,
    /// The stored cost fields as canonical text, in the order of `LaneCostField::ALL`.
    pub(crate) costs: Vec<(&'static str, String)>,
    pub(crate) rollup: LaneRollup,
}

impl StoredLane {
    /// The fields of the lane kind that are not in every lane record (`catalog/forms.json`, type `Lane`); a field without a value is not sent.
    pub(crate) fn row(&self) -> Vec<(&'static str, String)> {
        let mut row = Vec::new();
        row.extend(self.color.clone().map(|c| ("color", c)));
        row.extend(self.after.clone().map(|a| ("after", a)));
        row.extend(self.before.clone().map(|b| ("before", b)));
        row.extend(self.limit.map(|l| ("limit", l.to_string())));
        row.push(("count", self.count.count.to_string()));
        let over = self.limit.is_some_and(|l| self.count.count > l as usize);
        row.push(("over-limit", over.to_string()));
        row.extend(self.costs.iter().cloned());
        row.extend(
            self.rollup
                .total
                .as_ref()
                .map(|t| ("rollup", t.canonical())),
        );
        let notes: Vec<&str> = [self.count.cycle.as_deref(), self.rollup.note.as_deref()]
            .into_iter()
            .flatten()
            .collect();
        (!notes.is_empty()).then(|| row.push(("note", notes.join("; "))));
        row
    }
}

impl Reading {
    /// The lanes of `entry`, one per column in the order of the keys, also the empty ones.
    pub(crate) async fn column_lanes(&self, entry: &BoardEntry) -> capnp::Result<Vec<Lane>> {
        let limits = LaneLimits::default();
        let layout = self.repo.board_layout(entry.id).await.map_err(rpc_error)?;
        let everyone: Vec<String> = layout
            .columns
            .iter()
            .flat_map(|c| c.cards.iter().cloned())
            .collect();
        let (children, seconds) = self.children_of(&everyone, &limits).await?;
        Ok(layout
            .columns
            .iter()
            .map(|c| {
                let (after, before) = entry.board.lane_neighbours(&c.column.id);
                let count = LaneCount::of(&c.cards, &children, &limits);
                let rollup = LaneRollup::of(
                    &count.members,
                    &seconds,
                    c.column.measure(LaneCostField::Multiplier).as_ref(),
                );
                let costs = LaneCostField::ALL
                    .into_iter()
                    .filter_map(|f| c.column.measure_text(f).map(|t| (f.name(), t)))
                    .collect();
                Lane {
                    id: c.column.id.clone(),
                    label: c.column.name.clone(),
                    axis: Axis::Column,
                    stored: Some(StoredLane {
                        color: c.column.color.clone(),
                        after: after.map(str::to_owned),
                        before: before.map(str::to_owned),
                        limit: c.column.wip_limit,
                        count,
                        costs,
                        rollup,
                    }),
                }
            })
            .collect())
    }

    /// For every task reached from `cards`: its subtasks (the `child` relations it holds). A chain deeper than the limit is cut here and
    /// reported by the count; a task met twice is read once, so a cycle ends.
    async fn children_of(
        &self,
        cards: &[String],
        limits: &LaneLimits,
    ) -> capnp::Result<(Children, Seconds)> {
        let mut map = BTreeMap::new();
        let mut seconds = BTreeMap::new();
        let mut frontier = cards.to_vec();
        let mut depth = 0;
        while !frontier.is_empty() && depth <= limits.depth + 1 {
            let mut next = Vec::new();
            for uid in frontier {
                if map.contains_key(&uid) {
                    continue;
                }
                let found = self.repo.get_by_uid(&uid).await.map_err(rpc_error)?;
                let kids: Vec<String> = found
                    .as_ref()
                    .map(|e| e.task.relations())
                    .into_iter()
                    .flatten()
                    .filter(|(_, r)| *r == Relation::Child)
                    .map(|(u, _)| u)
                    .collect();
                seconds.insert(
                    uid.clone(),
                    found
                        .as_ref()
                        .and_then(|e| e.task.estimated_duration.as_deref())
                        .and_then(|t| parse_gap(t).ok())
                        .map(|d| d.num_seconds()),
                );
                next.extend(kids.iter().cloned());
                map.insert(uid, kids);
            }
            frontier = next;
            depth += 1;
        }
        Ok((map, seconds))
    }
}

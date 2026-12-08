//! The due dates as records of the form `bars-in-time`: a calendar shows them beside its appointments. Read only.
//!
//! Pattern: Projection (the same tasks as the cards, on a time axis): `start` and `end` are the due time (a bar of no length, or the
//! one day), the lane is the board. A task without `due` is not a record. The form's commands are not mapped: nothing is offered.

use async_trait::async_trait;
use fs_tasks_core::{DueTime, TaskItems as _};

use crate::cards::shared;
use crate::errors::rpc_error;
use crate::forms::Reading;
use crate::list::Row;
use crate::projection::{Projection, is_key};

/// The values of a task a bar takes over: state, progress and colour.
const OF_THE_TASK: [&str; 3] = ["progress", "percentComplete", "color"];

/// `bars-in-time@1.1`.
pub(crate) struct Bars;

#[async_trait(?Send)]
impl Projection for Bars {
    fn serves(&self, key: &str) -> bool {
        is_key(key, "bars-in-time", &[1])
    }

    async fn records(
        &self,
        reading: &Reading,
        scope: &str,
        skip: usize,
        limit: usize,
    ) -> capnp::Result<(usize, Vec<Row>)> {
        let mut bars = Vec::new();
        for card in reading.unique_cards(scope).await? {
            let found = reading.repo.get_by_uid(&card.uid).await;
            let Some(entry) = found.map_err(rpc_error)? else {
                continue;
            };
            let task = &entry.task;
            let Some(due) = DueTime::of(task, reading.viewer.as_ref()) else {
                continue;
            };
            let mut row = vec![
                ("uid", card.uid),
                ("title", task.title.clone().unwrap_or_default()),
                ("start", due.to_string()),
                ("end", due.to_string()),
                ("all-day", due.is_all_day().to_string()),
                ("board", card.board),
            ];
            row.extend(
                shared(task)
                    .into_iter()
                    .filter(|(path, _)| OF_THE_TASK.contains(path)),
            );
            bars.push(row);
        }
        let total = bars.len();
        Ok((total, bars.into_iter().skip(skip).take(limit).collect()))
    }

    fn followed(&self) -> bool {
        true
    }
}

//! The boards as records of the form `rows@1.0.0` (type `Board`, scope `boards`): the list a frontend binds to show or choose a board.
//!
//! Pattern: Projection (a third source over the same data as the cards and the lanes: one record per board, by name). The scope word
//! `boards` belongs to the module (`FormSource.page`), so `rows@1.0.0` stays as it is. The record id is the id of the board: it is the
//! `record` of `board.rename` and `board.delete`, and a name or an id is what `task.create` takes as `board`.

use fs_module_planning_tasks_core::Boards;

use crate::errors::rpc_error;
use crate::forms::Reading;
use crate::list::Row;

/// The scope that selects the board list of `rows@1.0.0`.
pub(crate) const BOARDS: &str = "boards";

impl Reading {
    /// One page of the boards: the total and the rows from `skip`, at most `limit`, by the field names of the type `Board`.
    pub(crate) async fn board_rows(
        &self,
        skip: usize,
        limit: usize,
    ) -> capnp::Result<(usize, Vec<Row>)> {
        let boards = self.repo.boards().await.map_err(rpc_error)?;
        let rows = boards
            .iter()
            .enumerate()
            .skip(skip)
            .take(limit)
            .map(|(at, b)| {
                vec![
                    ("uid", b.id.to_string()),
                    ("label", b.board.name.clone()),
                    ("order", at.to_string()),
                ]
            })
            .collect();
        Ok((boards.len(), rows))
    }
}

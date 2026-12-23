//! The two commands that put lanes in order: `lane.add` and `lane.move`.
//!
//! Pattern: Command (one function per command over `Board`) over the one order key: an add or a move writes ONE key between the two
//! neighbours (`Board::insert_column`, `Board::move_column`), so no other lane is written and no link can dangle. `after` names the lane
//! the new place comes right behind (empty = first); never a number. The lane is the RECORD of `lane.move` (its id never also an
//! argument); `lane.add` is a command on the set (its record is empty) and answers the id of the new lane, made from its name.

use fs_module_planning_tasks_core::TaskRepo;
use fs_module_planning_tasks_core::model::{Column, LaneLimits};
use fs_rpc::Underway;

use crate::args::{Pairs, check_uid, take, take_neighbour, text_args};
use crate::lane_cmds::{change_board, lane_of};
use crate::write::{BAD_ARGS, Failure, REJECTED, Ran, boxed};

/// The arguments `lane.add` takes.
pub const LANE_ADD_ARGS: [&str; 3] = ["board", "name", "after"];
/// The arguments `lane.move` takes.
pub const LANE_MOVE_ARGS: [&str; 2] = ["board", "after"];

/// `lane.add`: a lane `name` on `board`, right after the lane `after` (none = first). The id is made from the name; one that exists
/// already is refused. `record` must be empty.
pub(crate) async fn add_lane(
    underway: &Underway,
    repo: &TaskRepo,
    record: &str,
    args: &Pairs,
) -> Result<Ran, Failure> {
    let mut got = text_args(args, &LANE_ADD_ARGS)?;
    if !record.is_empty() {
        return Err(boxed(BAD_ARGS, "`record` must be empty for lane.add", 400));
    }
    let (board, name) = (take(&mut got, "board")?, take(&mut got, "name")?);
    let after = take_neighbour(&mut got, "after");
    let id = Column::id_of(&name).ok_or_else(|| {
        boxed(
            BAD_ARGS,
            "`name` has no letter or digit to make an id from",
            400,
        )
    })?;
    change_board(underway, repo, &board, "lane-added", |stored| {
        let column = Column::new(&id, name.trim(), &[]);
        stored
            .insert_column(column, after.as_deref(), &LaneLimits::default())
            .map_err(|why| boxed(REJECTED, why, 422))?;
        Ok(id)
    })
    .await
}

/// `lane.move`: the lane `record` of `board` right after the lane `after` (none = first); only its own key is written.
pub(crate) async fn move_lane(
    underway: &Underway,
    repo: &TaskRepo,
    record: &str,
    args: &Pairs,
) -> Result<Ran, Failure> {
    let mut got = text_args(args, &LANE_MOVE_ARGS)?;
    check_uid(record)?;
    let board = take(&mut got, "board")?;
    let after = take_neighbour(&mut got, "after");
    change_board(underway, repo, &board, "lane-moved", |stored| {
        lane_of(stored, record, &board)?;
        stored
            .move_column(record, after.as_deref(), &LaneLimits::default())
            .map_err(|why| boxed(REJECTED, why, 422))?;
        Ok(record.to_owned())
    })
    .await
}

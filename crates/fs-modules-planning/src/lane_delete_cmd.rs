//! The command `lane.delete`: a lane is taken away from its board.
//!
//! Pattern: Command (one function over `Board::delete_lane`, one board write): the lane is the RECORD (its id never also an argument), the
//! board and the optional `move_to` are arguments. An empty lane goes; a lane that holds cards is refused without `move_to` with the COUNT
//! only (no card is named), and with `move_to` its cards move to the end of that lane, in the same order, in the same write. The other
//! lanes keep their order keys.

use fs_module_planning_tasks_core::model::LaneDeleteProblem;
use fs_module_planning_tasks_core::{Boards, TaskRepo};
use fs_rpc::Underway;

use crate::args::{Pairs, check_uid, take, take_neighbour, text_args};
use crate::write::{
    BAD_ARGS, Done, Failure, INTERNAL, REJECTED, Ran, UNKNOWN_RECORD, board_named, boxed,
    to_problem,
};

/// The arguments `lane.delete` takes.
pub const LANE_DELETE_ARGS: [&str; 2] = ["board", "move_to"];

#[allow(clippy::unnecessary_box_returns)] // the error type of the commands is boxed (a `Problem` is large), as `to_problem`
fn failure(problem: LaneDeleteProblem) -> Failure {
    match problem {
        LaneDeleteProblem::UnknownLane => boxed(UNKNOWN_RECORD, "no such lane on the board", 404),
        LaneDeleteProblem::LastLane => boxed(REJECTED, "a board keeps at least one lane", 422),
        LaneDeleteProblem::NotEmpty(count) => boxed(
            REJECTED,
            format!("the lane is not empty: {count} card(s); name a lane to move them to"),
            422,
        ),
        LaneDeleteProblem::UnknownTarget => {
            boxed(BAD_ARGS, "`move_to` is no lane of this board", 400)
        }
        LaneDeleteProblem::TargetIsTheLane => {
            boxed(BAD_ARGS, "`move_to` is the lane that is deleted", 400)
        }
    }
}

/// `lane.delete`: the lane `record` of `board`, its cards to `move_to` when it holds any.
pub(crate) async fn delete_lane(
    underway: &Underway,
    repo: &TaskRepo,
    record: &str,
    args: &Pairs,
) -> Result<Ran, Failure> {
    let mut got = text_args(args, &LANE_DELETE_ARGS)?;
    check_uid(record)?;
    let board = take(&mut got, "board")?;
    let move_to = take_neighbour(&mut got, "move_to");
    let boards = repo.boards().await.map_err(to_problem)?;
    let entry = board_named(&boards, &board)?.clone();
    let layout = repo.board_layout(entry.id).await.map_err(to_problem)?;
    let held: Vec<String> = layout
        .columns
        .iter()
        .find(|c| c.column.id == record)
        .map(|c| c.cards.clone())
        .unwrap_or_default();
    let (id, read) = (entry.id, entry.revision());
    let mut stored = entry.board;
    stored
        .delete_lane(record, move_to.as_deref(), &held)
        .map_err(failure)?;
    let repo = repo.clone();
    underway
        .run_to_end(async move { repo.board_edit(id, read, stored).await })
        .await
        .map_err(|e| boxed(INTERNAL, e.to_string(), 500))?
        .map_err(to_problem)?;
    Ok(Ran::Done(Done {
        record: record.to_owned(),
        text: "lane-deleted",
        head: None,
    }))
}
